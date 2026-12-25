use std::fs;
use std::path::PathBuf;

use voicebox_core::config_gen::{VstAvailability, DEFAULT_INCLUDE_REL};
use voicebox_core::state::DeviceInfo;

use super::{ApoHealthIssue, ApoHealthStatus, CaptureEndpointInfo, EqualizerApoPaths};

/// CLSIDs oficiais do Equalizer APO (Pre-Mix / Capture SFX e Post-Mix / EFX).
pub const EQUALIZER_APO_CLSIDS: &[&str] = &[
    "{EACD2258-FCAC-4FF4-B36D-419E924A6D79}",
    "{EC1CC9CE-FAED-4822-828A-82A81A6F018F}",
];
pub const DISABLE_SYSFX_KEY: &str = "{1da5d803-d492-4edd-8c23-e0c0ffee7f0e},5";

#[cfg(windows)]
pub fn read_equalizer_apo_paths() -> Option<EqualizerApoPaths> {
    use windows::core::w;
    use windows::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, HKEY, HKEY_LOCAL_MACHINE, KEY_READ,
    };

    unsafe {
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            w!(r"SOFTWARE\EqualizerAPO"),
            0,
            KEY_READ,
            &mut hkey,
        )
        .is_err()
        {
            return None;
        }

        let install_str = read_reg_sz(hkey, "InstallPath");
        let config_str = read_reg_sz(hkey, "ConfigPath");
        let _ = RegCloseKey(hkey);

        let install_path = install_str.map(PathBuf::from)?;
        let config_path = config_str
            .map(PathBuf::from)
            .unwrap_or_else(|| install_path.join("config"));

        Some(EqualizerApoPaths {
            install_path,
            config_path,
        })
    }
}

#[cfg(not(windows))]
pub fn read_equalizer_apo_paths() -> Option<EqualizerApoPaths> {
    None
}

pub fn probe_vst_availability(paths: &EqualizerApoPaths) -> VstAvailability {
    let dir = paths.vst_dir();
    VstAvailability {
        rnnoise_mono: dir.join("rnnoise_mono.dll").is_file(),
        rnnoise_stereo: dir.join("rnnoise_stereo.dll").is_file(),
        reagate: dir.join("reagate-standalone.dll").is_file(),
        reacomp: dir.join("reacomp-standalone.dll").is_file(),
        limiter_dll: if dir.join("LoudMax64.dll").is_file() {
            Some("LoudMax64.dll".to_string())
        } else {
            None
        },
        // TODO(Fase 1B): preencher ChunkData pré-capturado para teto -0.5/-1.0 dB após fixar DLL.
        limiter_chunk_b64: None,
        vst_dir: dir,
    }
}

pub fn config_has_voicebox_include(paths: &EqualizerApoPaths) -> bool {
    let Ok(raw) = fs::read_to_string(paths.config_txt()) else {
        return false;
    };
    let target = DEFAULT_INCLUDE_REL.to_ascii_lowercase();
    raw.lines().any(|line| {
        let trimmed = line.trim();
        let Some((k, v)) = trimmed.split_once(':') else {
            return false;
        };
        k.trim().eq_ignore_ascii_case("include")
            && v.trim().replace('/', "\\").to_ascii_lowercase() == target
    })
}

pub fn config_has_factory_demo(paths: &EqualizerApoPaths) -> bool {
    let Ok(raw) = fs::read_to_string(paths.config_txt()) else {
        return false;
    };
    raw.lines().any(|line| {
        let trimmed = line.trim();
        let Some((k, v)) = trimmed.split_once(':') else {
            return false;
        };
        k.trim().eq_ignore_ascii_case("include")
            && v.trim().eq_ignore_ascii_case("example.txt")
    })
}

pub fn is_mic_dir_writable(paths: &EqualizerApoPaths) -> bool {
    let tmp_dir = paths.voicebox_tmp_dir();
    let mic_dir = paths.voicebox_config_dir();
    if !tmp_dir.is_dir() || !mic_dir.is_dir() {
        return false;
    }
    let probe = tmp_dir.join(format!(".probe_{}", std::process::id()));
    match fs::write(&probe, b"ok") {
        Ok(()) => {
            let _ = fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

#[derive(Debug, Clone)]
pub struct ResolvedEndpoint<'a> {
    pub endpoint: Option<&'a CaptureEndpointInfo>,
    pub usb_port_changed: bool,
    pub auto_migrated: bool,
}

/// Resolve o endpoint selecionado: se o GUID salvo não estiver ativo, tenta localizar
/// o mesmo microfone físico por `hardware_id` (VID/PID) ou `friendly_name`.
pub fn resolve_selected_endpoint<'a>(
    saved: Option<&DeviceInfo>,
    endpoints: &'a [CaptureEndpointInfo],
) -> ResolvedEndpoint<'a> {
    if let Some(dev) = saved {
        if let Some(exact) = endpoints
            .iter()
            .find(|e| e.guid.eq_ignore_ascii_case(&dev.guid))
        {
            return ResolvedEndpoint {
                endpoint: Some(exact),
                usb_port_changed: false,
                auto_migrated: false,
            };
        }

        if let Some(hw) = dev.hardware_id.as_deref() {
            if let Some(by_hw) = endpoints.iter().find(|e| {
                e.hardware_id
                    .as_deref()
                    .map(|h| h.eq_ignore_ascii_case(hw))
                    .unwrap_or(false)
            }) {
                let apo_ok = by_hw.apo_installed && !by_hw.disable_sysfx;
                return ResolvedEndpoint {
                    endpoint: Some(by_hw),
                    usb_port_changed: !apo_ok,
                    auto_migrated: apo_ok,
                };
            }
        }

        if let Some(by_name) = endpoints
            .iter()
            .find(|e| e.friendly_name.eq_ignore_ascii_case(&dev.friendly_name))
        {
            let apo_ok = by_name.apo_installed && !by_name.disable_sysfx;
            return ResolvedEndpoint {
                endpoint: Some(by_name),
                usb_port_changed: !apo_ok,
                auto_migrated: apo_ok,
            };
        }
    }

    // Sem dispositivo salvo ainda: prefere HEROAD GT2 se conectado.
    let fallback = endpoints
        .iter()
        .find(|e| e.friendly_name.to_ascii_lowercase().contains("heroad"))
        .or_else(|| endpoints.first());

    ResolvedEndpoint {
        endpoint: fallback,
        usb_port_changed: false,
        auto_migrated: false,
    }
}

pub fn check_apo_health(
    paths: Option<&EqualizerApoPaths>,
    endpoint: Option<&CaptureEndpointInfo>,
    usb_port_changed: bool,
) -> ApoHealthStatus {
    let Some(paths) = paths else {
        return ApoHealthStatus {
            apo_installed: false,
            include_configured: false,
            vst_ready: false,
            mic_writable: false,
            issue: ApoHealthIssue::ApoMissing,
            message: Some("Equalizer APO não encontrado. Instale para ativar o VoiceBox.".into()),
        };
    };

    let include_configured = config_has_voicebox_include(paths);
    let vst = probe_vst_availability(paths);
    let vst_ready =
        vst.reagate && vst.reacomp && vst.rnnoise_mono && vst.limiter_dll.is_some();
    let mic_writable = is_mic_dir_writable(paths);

    if usb_port_changed {
        return ApoHealthStatus {
            apo_installed: true,
            include_configured,
            vst_ready,
            mic_writable,
            issue: ApoHealthIssue::UsbPortChanged,
            message: Some(
                "Microfone detectado em nova porta USB — re-vincule no Equalizer APO.".into(),
            ),
        };
    }

    if let Some(ep) = endpoint {
        if ep.disable_sysfx {
            return ApoHealthStatus {
                apo_installed: true,
                include_configured,
                vst_ready,
                mic_writable,
                issue: ApoHealthIssue::SysfxDisabled,
                message: Some(
                    "Aprimoramentos de Áudio estão desativados neste microfone no Windows.".into(),
                ),
            };
        }
        if !ep.apo_installed {
            return ApoHealthStatus {
                apo_installed: true,
                include_configured,
                vst_ready,
                mic_writable,
                issue: ApoHealthIssue::DeviceUnlinked,
                message: Some(
                    "Microfone ainda não está vinculado ao Equalizer APO (DeviceSelector).".into(),
                ),
            };
        }
    }

    if !include_configured || !mic_writable {
        return ApoHealthStatus {
            apo_installed: true,
            include_configured,
            vst_ready,
            mic_writable,
            issue: ApoHealthIssue::AclError,
            message: Some(
                "Permissão da pasta voicebox ou Include em config.txt precisa de reparo.".into(),
            ),
        };
    }

    if config_has_factory_demo(paths) {
        return ApoHealthStatus {
            apo_installed: true,
            include_configured,
            vst_ready,
            mic_writable,
            issue: ApoHealthIssue::AclError,
            message: Some(
                "Equalizer APO ainda tem -6 dB de fábrica em config.txt — clique em Reparar."
                    .into(),
            ),
        };
    }

    ApoHealthStatus {
        apo_installed: true,
        include_configured,
        vst_ready,
        mic_writable,
        issue: ApoHealthIssue::None,
        message: None,
    }
}

#[cfg(windows)]
pub fn enumerate_capture_endpoints() -> Result<Vec<CaptureEndpointInfo>, String> {
    use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
    use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
    use windows::Win32::Media::Audio::{
        eCapture, IAudioClient, IMMDeviceEnumerator, MMDeviceEnumerator, DEVICE_STATE_ACTIVE,
    };
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_ALL,
        COINIT_MULTITHREADED, STGM_READ,
    };

    struct ComGuard(bool);
    impl Drop for ComGuard {
        fn drop(&mut self) {
            if self.0 {
                unsafe { CoUninitialize() };
            }
        }
    }

    unsafe {
        let init_hr = CoInitializeEx(None, COINIT_MULTITHREADED);
        let _guard = ComGuard(init_hr.is_ok());

        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                .map_err(|e| format!("Falha ao criar IMMDeviceEnumerator: {e}"))?;

        let collection = enumerator
            .EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE)
            .map_err(|e| format!("Falha ao enumerar microfones: {e}"))?;

        let count = collection
            .GetCount()
            .map_err(|e| format!("Falha ao contar microfones: {e}"))?;

        let mut results = Vec::with_capacity(count as usize);

        for i in 0..count {
            let Ok(device) = collection.Item(i) else {
                continue;
            };

            let Ok(raw_id_pwstr) = device.GetId() else {
                continue;
            };
            let raw_id = pwstr_to_string(raw_id_pwstr);
            CoTaskMemFree(Some(raw_id_pwstr.0.cast()));

            // `{0.0.1.00000000}.{GUID}` -> `{GUID}`
            let guid = raw_id
                .rsplit('.')
                .next()
                .unwrap_or(&raw_id)
                .to_string();

            let friendly_name = device
                .OpenPropertyStore(STGM_READ)
                .ok()
                .and_then(|store| {
                    let prop = store.GetValue(&PKEY_Device_FriendlyName).ok()?;
                    propvariant_to_string(&prop)
                })
                .unwrap_or_else(|| guid.clone());

            let (sample_rate_hz, channels) = device
                .Activate::<IAudioClient>(CLSCTX_ALL, None)
                .ok()
                .and_then(|client| {
                    let fmt_ptr = client.GetMixFormat().ok()?;
                    let sr = (*fmt_ptr).nSamplesPerSec;
                    let ch = (*fmt_ptr).nChannels;
                    CoTaskMemFree(Some(fmt_ptr.cast()));
                    Some((sr, ch))
                })
                .unwrap_or((0, 0));

            let is_muted = device
                .Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None)
                .ok()
                .and_then(|vol| vol.GetMute().ok())
                .map(|b| b.as_bool())
                .unwrap_or(false);

            let (apo_installed, fx_disable_sysfx) = read_fx_properties(&guid);
            let props_disable_sysfx = read_properties_disable_sysfx(&guid);
            let disable_sysfx = fx_disable_sysfx || props_disable_sysfx;
            let hardware_id = read_hardware_id(&guid);

            results.push(CaptureEndpointInfo {
                guid,
                friendly_name,
                hardware_id,
                sample_rate_hz,
                channels,
                is_active: true,
                is_muted,
                apo_installed,
                disable_sysfx,
            });
        }

        Ok(results)
    }
}

#[cfg(not(windows))]
pub fn enumerate_capture_endpoints() -> Result<Vec<CaptureEndpointInfo>, String> {
    Ok(Vec::new())
}

#[cfg(windows)]
unsafe fn pwstr_to_string(ptr: windows::core::PWSTR) -> String {
    if ptr.is_null() {
        return String::new();
    }
    let mut len = 0usize;
    while *ptr.0.add(len) != 0 {
        len += 1;
    }
    let slice = std::slice::from_raw_parts(ptr.0, len);
    String::from_utf16_lossy(slice)
}

#[cfg(windows)]
unsafe fn propvariant_to_string(prop: &windows::core::PROPVARIANT) -> Option<String> {
    let s = prop.to_string();
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

#[cfg(windows)]
unsafe fn read_reg_sz(hkey: windows::Win32::System::Registry::HKEY, value_name: &str) -> Option<String> {
    use windows::core::PCWSTR;
    use windows::Win32::System::Registry::{RegQueryValueExW, REG_EXPAND_SZ, REG_SZ, REG_VALUE_TYPE};

    let wide_name: Vec<u16> = value_name.encode_utf16().chain(std::iter::once(0)).collect();
    let mut reg_type = REG_VALUE_TYPE::default();
    let mut size: u32 = 0;

    if RegQueryValueExW(
        hkey,
        PCWSTR(wide_name.as_ptr()),
        None,
        Some(&mut reg_type),
        None,
        Some(&mut size),
    )
    .is_err()
        || size == 0
    {
        return None;
    }

    if reg_type != REG_SZ && reg_type != REG_EXPAND_SZ {
        return None;
    }

    let mut buf = vec![0u8; size as usize];
    if RegQueryValueExW(
        hkey,
        PCWSTR(wide_name.as_ptr()),
        None,
        Some(&mut reg_type),
        Some(buf.as_mut_ptr()),
        Some(&mut size),
    )
    .is_err()
    {
        return None;
    }

    let u16s: Vec<u16> = buf
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&[a, b]| u16::from_le_bytes([a, b]))
        .collect();
    let end = u16s.iter().position(|&c| c == 0).unwrap_or(u16s.len());
    Some(String::from_utf16_lossy(&u16s[..end]))
}

#[cfg(windows)]
unsafe fn read_fx_properties(guid: &str) -> (bool, bool) {
    use windows::core::PCWSTR;
    use windows::Win32::System::Registry::{
        RegCloseKey, RegEnumValueW, RegOpenKeyExW, HKEY, HKEY_LOCAL_MACHINE, KEY_READ, REG_DWORD,
        REG_MULTI_SZ, REG_SZ,
    };

    let subkey = format!(
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\MMDevices\Audio\Capture\{guid}\FxProperties"
    );
    let wide_subkey: Vec<u16> = subkey.encode_utf16().chain(std::iter::once(0)).collect();

    let mut hkey = HKEY::default();
    if RegOpenKeyExW(
        HKEY_LOCAL_MACHINE,
        PCWSTR(wide_subkey.as_ptr()),
        0,
        KEY_READ,
        &mut hkey,
    )
    .is_err()
    {
        return (false, false);
    }

    let clsids_lower: Vec<String> = EQUALIZER_APO_CLSIDS
        .iter()
        .map(|c| c.to_ascii_lowercase())
        .collect();
    let mut apo_installed = false;
    let mut disable_sysfx = false;
    let mut index: u32 = 0;

    loop {
        let mut name_buf = vec![0u16; 256];
        let mut name_len = name_buf.len() as u32;
        let mut data_buf = vec![0u8; 1024];
        let mut data_len = data_buf.len() as u32;
        let mut val_type: u32 = 0;

        let status = RegEnumValueW(
            hkey,
            index,
            windows::core::PWSTR(name_buf.as_mut_ptr()),
            &mut name_len,
            None,
            Some(&mut val_type),
            Some(data_buf.as_mut_ptr()),
            Some(&mut data_len),
        );
        if status.is_err() {
            break;
        }
        index += 1;

        let val_name = String::from_utf16_lossy(&name_buf[..name_len as usize]);
        if val_name.eq_ignore_ascii_case(DISABLE_SYSFX_KEY)
            && val_type == REG_DWORD.0
            && data_len >= 4
        {
            let v = u32::from_le_bytes([data_buf[0], data_buf[1], data_buf[2], data_buf[3]]);
            disable_sysfx = v != 0;
        }

        if (val_type == REG_SZ.0 || val_type == REG_MULTI_SZ.0) && data_len >= 2 {
            let u16s: Vec<u16> = data_buf[..data_len as usize]
                .as_chunks::<2>()
                .0
                .iter()
                .map(|&[a, b]| u16::from_le_bytes([a, b]))
                .collect();
            for part in u16s.split(|&c| c == 0) {
                if part.is_empty() {
                    continue;
                }
                let s = String::from_utf16_lossy(part).to_ascii_lowercase();
                if clsids_lower.iter().any(|clsid| s.contains(clsid)) {
                    apo_installed = true;
                }
            }
        }
    }

    let _ = RegCloseKey(hkey);
    (apo_installed, disable_sysfx)
}

#[cfg(windows)]
unsafe fn read_properties_disable_sysfx(guid: &str) -> bool {
    use windows::core::PCWSTR;
    use windows::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_LOCAL_MACHINE, KEY_READ,
        REG_DWORD, REG_VALUE_TYPE,
    };

    let subkey = format!(
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\MMDevices\Audio\Capture\{guid}\Properties"
    );
    let wide_subkey: Vec<u16> = subkey.encode_utf16().chain(std::iter::once(0)).collect();

    let mut hkey = HKEY::default();
    if RegOpenKeyExW(
        HKEY_LOCAL_MACHINE,
        PCWSTR(wide_subkey.as_ptr()),
        0,
        KEY_READ,
        &mut hkey,
    )
    .is_err()
    {
        return false;
    }

    let wide_name: Vec<u16> = DISABLE_SYSFX_KEY
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let mut val_type = REG_VALUE_TYPE::default();
    let mut data = [0u8; 4];
    let mut data_len = data.len() as u32;

    let disabled = RegQueryValueExW(
        hkey,
        PCWSTR(wide_name.as_ptr()),
        None,
        Some(&mut val_type),
        Some(data.as_mut_ptr()),
        Some(&mut data_len),
    )
    .is_ok()
        && val_type == REG_DWORD
        && data_len >= 4
        && u32::from_le_bytes(data) != 0;

    let _ = RegCloseKey(hkey);
    disabled
}

#[cfg(windows)]
unsafe fn read_hardware_id(guid: &str) -> Option<String> {
    use windows::core::PCWSTR;
    use windows::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, HKEY, HKEY_LOCAL_MACHINE, KEY_READ,
    };

    let subkey = format!(
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\MMDevices\Audio\Capture\{guid}\Properties"
    );
    let wide_subkey: Vec<u16> = subkey.encode_utf16().chain(std::iter::once(0)).collect();

    let mut hkey = HKEY::default();
    if RegOpenKeyExW(
        HKEY_LOCAL_MACHINE,
        PCWSTR(wide_subkey.as_ptr()),
        0,
        KEY_READ,
        &mut hkey,
    )
    .is_err()
    {
        return None;
    }

    // Chave independente de porta USB confirmada no HEROAD GT2 (`USB\VID_388E&PID_41B8&REV_0100&MI_00`).
    let val = read_reg_sz(hkey, "{80f111c3-b103-42e1-afb6-db7a6fa8be1f},0").or_else(|| {
        // Fallback: remove o sufixo de instância da porta em `{b3f8fa53-...},2`.
        let raw = read_reg_sz(hkey, "{b3f8fa53-0004-438e-9003-51a46e139bfc},2")?;
        let trimmed = raw.strip_prefix("{1}.").unwrap_or(&raw);
        let prefix = trimmed.rsplit_once('\\').map(|(p, _)| p).unwrap_or(trimmed);
        Some(prefix.to_string())
    });
    let _ = RegCloseKey(hkey);
    val
}
