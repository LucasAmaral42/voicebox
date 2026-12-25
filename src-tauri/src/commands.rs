use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::AppHandle;
use tauri::State;
use tauri_plugin_autostart::ManagerExt as AutostartManagerExt;
use tauri_plugin_updater::UpdaterExt as _;
use voicebox_core::config_gen::generate_mic_config;
use voicebox_core::presets::resolve_dsp_chain;
use voicebox_core::state::{
    save_state_atomic, AppState, DeviceInfo, PresetId, PresetOverrides, VoiceBase,
};

use crate::apo::registry::{
    check_apo_health, enumerate_capture_endpoints, probe_vst_availability,
    read_equalizer_apo_paths, resolve_selected_endpoint,
};
use crate::apo::setup::{
    launch_elevated_setup, open_device_selector as launch_device_selector,
    open_recording_settings as launch_recording_settings,
};
use crate::apo::writer::ApoFileWriter;
use crate::apo::{ApoHealthStatus, CaptureEndpointInfo};
use crate::audio::{AudioHandle, VuLevel};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateInfo {
    pub available: bool,
    pub version: String,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSnapshot {
    pub state: AppState,
    pub endpoints: Vec<CaptureEndpointInfo>,
    pub health: ApoHealthStatus,
    pub autostart_enabled: bool,
    pub app_version: String,
    pub update: Option<UpdateInfo>,
}

pub struct TrayHandles {
    pub enabled: CheckMenuItem<tauri::Wry>,
    pub blue_voice: CheckMenuItem<tauri::Wry>,
    pub clean: CheckMenuItem<tauri::Wry>,
    pub broadcast: CheckMenuItem<tauri::Wry>,
    pub clarity: CheckMenuItem<tauri::Wry>,
    pub night: CheckMenuItem<tauri::Wry>,
}

pub struct ManagedApp {
    pub state_path: PathBuf,
    pub state: Mutex<AppState>,
    pub writer: Mutex<ApoFileWriter>,
    pub audio: AudioHandle,
    pub allow_exit: AtomicBool,
    pub tray: Mutex<Option<TrayHandles>>,
}

impl ManagedApp {
    pub fn build_snapshot(&self, app: &AppHandle) -> AppSnapshot {
        let mut state_guard = self.state.lock().expect("state mutex poisoned");
        let endpoints = enumerate_capture_endpoints().unwrap_or_default();
        let resolved = resolve_selected_endpoint(state_guard.device.as_ref(), &endpoints);

        // Auto-migra GUID se mesmo microfone físico reapareceu em nova porta USB já com APO ativo,
        // ou salva o endpoint padrão na primeira abertura.
        if resolved.auto_migrated || state_guard.device.is_none() {
            if let Some(ep) = resolved.endpoint {
                state_guard.device = Some(DeviceInfo {
                    guid: ep.guid.clone(),
                    friendly_name: ep.friendly_name.clone(),
                    hardware_id: ep.hardware_id.clone(),
                });
                let _ = save_state_atomic(&self.state_path, &state_guard);
            }
        }

        let paths = read_equalizer_apo_paths();
        let health = check_apo_health(paths.as_ref(), resolved.endpoint, resolved.usb_port_changed);
        let autostart_enabled = app.autolaunch().is_enabled().unwrap_or(false);

        AppSnapshot {
            state: state_guard.clone(),
            endpoints,
            health,
            autostart_enabled,
            app_version: app.package_info().version.to_string(),
            update: None,
        }
    }

    pub fn sync_tray_checks(&self) {
        let (enabled, preset) = {
            let guard = self.state.lock().expect("state mutex poisoned");
            (guard.enabled, guard.active_profile().preset)
        };
        if let Ok(tray_guard) = self.tray.lock() {
            if let Some(tray) = tray_guard.as_ref() {
                let _ = tray.enabled.set_checked(enabled);
                let _ = tray.blue_voice.set_checked(preset == PresetId::BlueVoice);
                let _ = tray.clean.set_checked(preset == PresetId::Clean);
                let _ = tray.broadcast.set_checked(preset == PresetId::Broadcast);
                let _ = tray.clarity.set_checked(preset == PresetId::Clarity);
                let _ = tray.night.set_checked(preset == PresetId::Night);
            }
        }
    }

    pub fn apply_current_config(&self) -> Result<(), String> {
        let paths = match read_equalizer_apo_paths() {
            Some(p) => p,
            None => return Ok(()),
        };

        let (enabled, voice_base, preset, overrides, saved_device) = {
            let guard = self.state.lock().expect("state mutex poisoned");
            let profile = guard.active_profile();
            (
                guard.enabled,
                profile.voice_base,
                profile.preset,
                profile.current_overrides(),
                guard.device.clone(),
            )
        };

        let endpoints = enumerate_capture_endpoints().unwrap_or_default();
        let resolved = resolve_selected_endpoint(saved_device.as_ref(), &endpoints);

        let Some(ep) = resolved.endpoint else {
            return Ok(());
        };

        let vst = probe_vst_availability(&paths);
        let chain = resolve_dsp_chain(voice_base, preset, &overrides, ep.sample_rate_hz, ep.channels);
        let generated = generate_mic_config(&chain, &ep.guid, &vst, enabled);

        let mut writer = self.writer.lock().expect("writer mutex poisoned");
        let _ = writer.write_mic_txt_atomic(&paths, &generated.content, &generated.sha256_hex)?;
        Ok(())
    }

    pub fn persist_state(&self) -> Result<(), String> {
        let guard = self.state.lock().expect("state mutex poisoned");
        save_state_atomic(&self.state_path, &guard).map_err(|e| e.to_string())
    }

    pub fn build_tray_menu(&self, app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
        let (enabled, preset) = {
            let guard = self.state.lock().expect("state mutex poisoned");
            (guard.enabled, guard.active_profile().preset)
        };

        let item_enabled = CheckMenuItem::with_id(
            app,
            "toggle_enabled",
            "Processamento Ativo",
            true,
            enabled,
            None::<&str>,
        )?;
        let sep1 = PredefinedMenuItem::separator(app)?;
        let item_blue_voice = CheckMenuItem::with_id(
            app,
            "preset_blue_voice",
            "Blue VO!CE",
            true,
            preset == PresetId::BlueVoice,
            None::<&str>,
        )?;
        let item_clean = CheckMenuItem::with_id(
            app,
            "preset_clean",
            "Limpo",
            true,
            preset == PresetId::Clean,
            None::<&str>,
        )?;
        let item_broadcast = CheckMenuItem::with_id(
            app,
            "preset_broadcast",
            "Broadcast",
            true,
            preset == PresetId::Broadcast,
            None::<&str>,
        )?;
        let item_clarity = CheckMenuItem::with_id(
            app,
            "preset_clarity",
            "Clareza",
            true,
            preset == PresetId::Clarity,
            None::<&str>,
        )?;
        let item_night = CheckMenuItem::with_id(
            app,
            "preset_night",
            "Noite",
            true,
            preset == PresetId::Night,
            None::<&str>,
        )?;
        let sep2 = PredefinedMenuItem::separator(app)?;
        let item_open = MenuItem::with_id(app, "open_window", "Abrir VoiceBox", true, None::<&str>)?;
        let item_quit = MenuItem::with_id(
            app,
            "quit_app",
            "Sair (desliga efeito)",
            true,
            None::<&str>,
        )?;

        let menu = Menu::with_items(
            app,
            &[
                &item_enabled,
                &sep1,
                &item_blue_voice,
                &item_clean,
                &item_broadcast,
                &item_clarity,
                &item_night,
                &sep2,
                &item_open,
                &item_quit,
            ],
        )?;

        *self.tray.lock().expect("tray mutex poisoned") = Some(TrayHandles {
            enabled: item_enabled,
            blue_voice: item_blue_voice,
            clean: item_clean,
            broadcast: item_broadcast,
            clarity: item_clarity,
            night: item_night,
        });

        Ok(menu)
    }
}

#[tauri::command]
pub fn get_app_state(app: AppHandle, managed: State<'_, ManagedApp>) -> AppSnapshot {
    let snap = managed.build_snapshot(&app);
    managed.sync_tray_checks();
    if let Some(dev) = &snap.state.device {
        managed.audio.start_meter(Some(dev.friendly_name.clone()));
    } else {
        managed.audio.start_meter(None);
    }
    snap
}

#[tauri::command]
pub fn set_enabled(
    app: AppHandle,
    managed: State<'_, ManagedApp>,
    enabled: bool,
) -> Result<AppSnapshot, String> {
    {
        let mut guard = managed.state.lock().expect("state mutex poisoned");
        guard.enabled = enabled;
    }
    managed.persist_state()?;
    let _ = managed.apply_current_config();
    managed.sync_tray_checks();
    Ok(managed.build_snapshot(&app))
}

#[tauri::command]
pub fn set_voice_base(
    app: AppHandle,
    managed: State<'_, ManagedApp>,
    voice_base: VoiceBase,
) -> Result<AppSnapshot, String> {
    {
        let mut guard = managed.state.lock().expect("state mutex poisoned");
        guard.active_profile_mut().voice_base = voice_base;
    }
    managed.persist_state()?;
    let _ = managed.apply_current_config();
    Ok(managed.build_snapshot(&app))
}

#[tauri::command]
pub fn set_preset(
    app: AppHandle,
    managed: State<'_, ManagedApp>,
    preset: PresetId,
) -> Result<AppSnapshot, String> {
    {
        let mut guard = managed.state.lock().expect("state mutex poisoned");
        guard.active_profile_mut().preset = preset;
    }
    managed.persist_state()?;
    let _ = managed.apply_current_config();
    managed.sync_tray_checks();
    Ok(managed.build_snapshot(&app))
}

#[tauri::command]
pub fn set_preset_overrides(
    app: AppHandle,
    managed: State<'_, ManagedApp>,
    overrides: PresetOverrides,
) -> Result<AppSnapshot, String> {
    {
        let mut guard = managed.state.lock().expect("state mutex poisoned");
        guard.active_profile_mut().set_current_overrides(overrides);
    }
    managed.persist_state()?;
    let _ = managed.apply_current_config();
    Ok(managed.build_snapshot(&app))
}

#[tauri::command]
pub fn reset_current_preset(
    app: AppHandle,
    managed: State<'_, ManagedApp>,
) -> Result<AppSnapshot, String> {
    {
        let mut guard = managed.state.lock().expect("state mutex poisoned");
        guard.active_profile_mut().reset_current_preset();
    }
    managed.persist_state()?;
    let _ = managed.apply_current_config();
    Ok(managed.build_snapshot(&app))
}

#[tauri::command]
pub fn select_device(
    app: AppHandle,
    managed: State<'_, ManagedApp>,
    guid: String,
) -> Result<AppSnapshot, String> {
    let endpoints = enumerate_capture_endpoints().unwrap_or_default();
    let Some(ep) = endpoints
        .iter()
        .find(|e| e.guid.eq_ignore_ascii_case(&guid))
    else {
        return Err("Microfone selecionado não está ativo.".into());
    };

    {
        let mut guard = managed.state.lock().expect("state mutex poisoned");
        guard.device = Some(DeviceInfo {
            guid: ep.guid.clone(),
            friendly_name: ep.friendly_name.clone(),
            hardware_id: ep.hardware_id.clone(),
        });
    }
    managed.persist_state()?;
    managed.writer.lock().expect("writer mutex poisoned").invalidate_cache();
    let _ = managed.apply_current_config();
    managed.audio.start_meter(Some(ep.friendly_name.clone()));
    Ok(managed.build_snapshot(&app))
}

#[tauri::command]
pub fn start_voice_test_record(managed: State<'_, ManagedApp>) {
    managed.audio.start_record(6);
}

#[tauri::command]
pub fn stop_voice_test(managed: State<'_, ManagedApp>) {
    managed.audio.stop_test();
}

#[tauri::command]
pub fn get_vu_level(managed: State<'_, ManagedApp>) -> VuLevel {
    managed.audio.vu.load()
}

#[tauri::command]
pub fn set_autostart(app: AppHandle, enabled: bool) -> Result<bool, String> {
    let mgr = app.autolaunch();
    if enabled {
        mgr.enable().map_err(|e| e.to_string())?;
    } else {
        mgr.disable().map_err(|e| e.to_string())?;
    }
    mgr.is_enabled().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn copy_diagnostics(app: AppHandle, managed: State<'_, ManagedApp>) -> Result<String, String> {
    let snap = managed.build_snapshot(&app);
    let active = snap.state.device.as_ref().and_then(|d| {
        snap.endpoints
            .iter()
            .find(|e| e.guid.eq_ignore_ascii_case(&d.guid))
    });
    let report = format!(
        "VoiceBox v{}\nAtivo: {}\nMicrofone: {} ({} Hz, {} ch, mutado: {})\nAPO instalado: {}\nInclude configurado: {}\nVST pronto: {}\nPasta gravável: {}\nStatus: {:?}\nDetalhe: {}",
        snap.app_version,
        snap.state.enabled,
        active.map(|a| a.friendly_name.as_str()).unwrap_or("Nenhum"),
        active.map(|a| a.sample_rate_hz).unwrap_or(0),
        active.map(|a| a.channels).unwrap_or(0),
        active.map(|a| a.is_muted).unwrap_or(false),
        snap.health.apo_installed,
        snap.health.include_configured,
        snap.health.vst_ready,
        snap.health.mic_writable,
        snap.health.issue,
        snap.health.message.as_deref().unwrap_or("OK"),
    );

    #[cfg(windows)]
    {
        use std::io::Write;
        use std::process::{Command, Stdio};
        if let Ok(mut child) = Command::new("clip.exe").stdin(Stdio::piped()).spawn() {
            if let Some(mut stdin) = child.stdin.take() {
                let _ = stdin.write_all(report.as_bytes());
            }
            let _ = child.wait();
        }
    }

    Ok(report)
}

#[tauri::command]
pub async fn check_updates(app: AppHandle) -> Result<Option<UpdateInfo>, String> {
    let updater = app
        .updater()
        .map_err(|e| format!("Falha ao iniciar verificador de atualização: {e}"))?;
    match updater.check().await {
        Ok(Some(update)) => Ok(Some(UpdateInfo {
            available: true,
            version: update.version,
            notes: update.body,
        })),
        Ok(None) => Ok(None),
        Err(e) => Err(format!("Falha ao verificar atualizações: {e}")),
    }
}

#[tauri::command]
pub async fn install_update(app: AppHandle) -> Result<(), String> {
    let updater = app
        .updater()
        .map_err(|e| format!("Falha ao iniciar atualizador: {e}"))?;
    let Some(update) = updater
        .check()
        .await
        .map_err(|e| format!("Falha ao verificar atualização: {e}"))?
    else {
        return Ok(());
    };

    update
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(|e| format!("Falha ao baixar/instalar atualização: {e}"))?;

    app.restart();
}

#[tauri::command]
pub async fn run_elevated_setup(
    app: AppHandle,
    managed: State<'_, ManagedApp>,
) -> Result<AppSnapshot, String> {
    tauri::async_runtime::spawn_blocking(launch_elevated_setup)
        .await
        .map_err(|e| format!("Falha interna no setup elevado: {e}"))??;

    managed.writer.lock().expect("writer mutex poisoned").invalidate_cache();
    let _ = managed.apply_current_config();
    Ok(managed.build_snapshot(&app))
}

#[tauri::command]
pub fn open_device_selector() -> Result<(), String> {
    launch_device_selector()
}

#[tauri::command]
pub fn open_recording_settings() -> Result<(), String> {
    launch_recording_settings()
}
