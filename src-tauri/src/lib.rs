pub mod apo;
pub mod audio;
pub mod commands;

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, RunEvent, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_autostart::MacosLauncher;
use voicebox_core::state::{load_state, PresetId};

use crate::apo::writer::{write_bypass_best_effort, ApoFileWriter};
use crate::audio::AudioHandle;
use crate::commands::ManagedApp;

fn resolve_state_path() -> PathBuf {
    if let Some(appdata) = std::env::var_os("APPDATA") {
        PathBuf::from(appdata).join("VoiceBox").join("state.json")
    } else {
        PathBuf::from("VoiceBox").join("state.json")
    }
}

pub fn open_or_recreate_main_window(app: &AppHandle) {
    if let Some(existing) = app.get_webview_window("main") {
        let _ = existing.unminimize();
        let _ = existing.show();
        let _ = existing.set_focus();
        return;
    }

    let builder = WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
        .title("VoiceBox")
        .inner_size(420.0, 790.0)
        .resizable(false)
        .maximizable(false)
        // Evita vazamento COM de `IDropTarget` ao destruir e recriar a WebView no Windows.
        .disable_drag_drop_handler();

    if builder.build().is_ok() {
        let managed = app.state::<ManagedApp>();
        let dev_name = managed
            .state
            .lock()
            .ok()
            .and_then(|s| s.device.as_ref().map(|d| d.friendly_name.clone()));
        managed.audio.start_meter(dev_name);
    }
}

fn handle_tray_menu_event(app: &AppHandle, id: &str) {
    let managed = app.state::<ManagedApp>();
    match id {
        "toggle_enabled" => {
            {
                let mut guard = managed.state.lock().expect("state mutex poisoned");
                guard.enabled = !guard.enabled;
            }
            let _ = managed.persist_state();
            let _ = managed.apply_current_config();
            managed.sync_tray_checks();
            let _ = app.emit("state-changed", ());
        }
        "preset_blue_voice" => apply_tray_preset(app, &managed, PresetId::BlueVoice),
        "preset_clean" => apply_tray_preset(app, &managed, PresetId::Clean),
        "preset_broadcast" => apply_tray_preset(app, &managed, PresetId::Broadcast),
        "preset_clarity" => apply_tray_preset(app, &managed, PresetId::Clarity),
        "preset_night" => apply_tray_preset(app, &managed, PresetId::Night),
        "open_window" => open_or_recreate_main_window(app),
        "quit_app" => {
            // Semântica decidida no ADR-004: Sair pela bandeja desliga o efeito (Bypass).
            write_bypass_best_effort();
            managed.audio.shutdown();
            managed.allow_exit.store(true, Ordering::SeqCst);
            app.exit(0);
        }
        _ => {}
    }
}

fn apply_tray_preset(app: &AppHandle, managed: &ManagedApp, preset: PresetId) {
    {
        let mut guard = managed.state.lock().expect("state mutex poisoned");
        guard.active_profile_mut().preset = preset;
    }
    let _ = managed.persist_state();
    let _ = managed.apply_current_config();
    managed.sync_tray_checks();
    let _ = app.emit("state-changed", ());
}

pub fn run() {
    let state_path = resolve_state_path();
    let initial_state = load_state(&state_path).map(|r| r.state).unwrap_or_default();
    let managed = ManagedApp {
        state_path,
        state: Mutex::new(initial_state),
        writer: Mutex::new(ApoFileWriter::default()),
        audio: AudioHandle::spawn(),
        allow_exit: AtomicBool::new(false),
        tray: Mutex::new(None),
    };

    let app = tauri::Builder::default()
        // `single-instance` DEVE ser o primeiro plugin registrado.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            open_or_recreate_main_window(app);
        }))
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec!["--minimized"]),
        ))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(managed)
        .invoke_handler(tauri::generate_handler![
            commands::get_app_state,
            commands::set_enabled,
            commands::set_voice_base,
            commands::set_preset,
            commands::set_preset_overrides,
            commands::reset_current_preset,
            commands::select_device,
            commands::start_voice_test_record,
            commands::stop_voice_test,
            commands::get_vu_level,
            commands::set_autostart,
            commands::copy_diagnostics,
            commands::check_updates,
            commands::install_update,
            commands::run_elevated_setup,
            commands::open_device_selector,
            commands::open_recording_settings,
        ])
        .on_window_event(|window, event| {
            if window.label() == "main" {
                if let WindowEvent::Destroyed = event {
                    // Encerra imediatamente o `cpal::Stream` ao fechar a janela para a bandeja
                    // (zero ícone laranja de microfone no Windows 11, zero drenagem de bateria).
                    window.app_handle().state::<ManagedApp>().audio.stop_meter();
                }
            }
        })
        .setup(|app| {
            let handle = app.handle();
            let menu = app.state::<ManagedApp>().build_tray_menu(handle)?;

            let mut tray_builder = TrayIconBuilder::with_id("voicebox-tray")
                .menu(&menu)
                .tooltip("VoiceBox")
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| {
                    handle_tray_menu_event(app, event.id().as_ref());
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        open_or_recreate_main_window(tray.app_handle());
                    }
                });

            if let Some(icon) = app.default_window_icon() {
                tray_builder = tray_builder.icon(icon.clone());
            }
            tray_builder.build(app)?;

            // Reaplica configuração salva ao iniciar (se APO estiver pronto).
            let _ = app.state::<ManagedApp>().apply_current_config();

            // Boot silencioso: com `--minimized`, não cria a WebView (zero msedgewebview2.exe).
            let minimized = std::env::args().any(|arg| arg == "--minimized");
            if !minimized {
                open_or_recreate_main_window(handle);
            }

            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("erro ao construir aplicação Tauri do VoiceBox");

    app.run(|app_handle, event| {
        if let RunEvent::ExitRequested { api, code, .. } = event {
            let allow = app_handle
                .state::<ManagedApp>()
                .allow_exit
                .load(Ordering::SeqCst);
            // Só impede saída quando a última janela foi fechada pelo usuário (`code.is_none()`).
            // Nunca bloqueia `app.exit(0)` (Sair da bandeja) nem o auto-updater!
            if code.is_none() && !allow {
                api.prevent_exit();
            }
        }
    });
}
