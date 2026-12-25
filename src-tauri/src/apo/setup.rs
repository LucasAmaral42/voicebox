use std::fs;
use std::io::Read;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use voicebox_core::config_gen::{
    disable_factory_demo_in_config_txt, ensure_include_in_config_txt, generate_bypass_config,
    remove_include_from_config_txt, sha256_hex, DEFAULT_INCLUDE_REL,
};
use voicebox_core::vst_catalog::verify_sha256;

use super::registry::read_equalizer_apo_paths;
use super::vst_installer::install_missing_vsts;
use super::EqualizerApoPaths;

/// Instalador oficial do Equalizer APO 1.4.2 (64-bit) validado por SHA-256.
const EQUALIZER_APO_URL: &str =
    "https://sourceforge.net/projects/equalizerapo/files/1.4.2/EqualizerAPO-x64-1.4.2.exe/download";
const EQUALIZER_APO_SHA256: &str =
    "7403be7427bbe1936a40dded082829b6e217fc4f5990fee5cba501f0ae055afa";
const MAX_APO_INSTALLER_BYTES: usize = 32 * 1024 * 1024;

/// SID bem-conhecido de `NT AUTHORITY\LOCAL SERVICE` (independe do idioma do Windows).
pub const LOCAL_SERVICE_SID: &str = "S-1-5-19";

#[cfg(windows)]
pub fn current_user_sid_string() -> Result<String, String> {
    use windows::Win32::Foundation::{CloseHandle, LocalFree, HLOCAL};
    use windows::Win32::Security::Authorization::ConvertSidToStringSidW;
    use windows::Win32::Security::{
        GetTokenInformation, TokenUser, TOKEN_QUERY, TOKEN_USER,
    };
    use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

    unsafe {
        let mut token = windows::Win32::Foundation::HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token)
            .map_err(|e| format!("Falha ao abrir token do processo: {e}"))?;

        let mut needed: u32 = 0;
        let _ = GetTokenInformation(token, TokenUser, None, 0, &mut needed);
        if needed == 0 {
            let _ = CloseHandle(token);
            return Err("GetTokenInformation retornou tamanho zero.".into());
        }

        let mut buf = vec![0u8; needed as usize];
        let res = GetTokenInformation(
            token,
            TokenUser,
            Some(buf.as_mut_ptr().cast()),
            needed,
            &mut needed,
        );
        let _ = CloseHandle(token);
        res.map_err(|e| format!("Falha ao ler TokenUser: {e}"))?;

        let token_user = &*(buf.as_ptr().cast::<TOKEN_USER>());
        let mut sid_pwstr = windows::core::PWSTR::null();
        ConvertSidToStringSidW(token_user.User.Sid, &mut sid_pwstr)
            .map_err(|e| format!("Falha ao converter SID para string: {e}"))?;

        let mut len = 0usize;
        while *sid_pwstr.0.add(len) != 0 {
            len += 1;
        }
        let sid = String::from_utf16_lossy(std::slice::from_raw_parts(sid_pwstr.0, len));
        let _ = LocalFree(HLOCAL(sid_pwstr.0.cast()));
        Ok(sid)
    }
}

#[cfg(not(windows))]
pub fn current_user_sid_string() -> Result<String, String> {
    Err("SID do usuário está disponível apenas no Windows.".into())
}

/// Lança `voicebox.exe --elevated-setup --user-sid <SID>` via `ShellExecuteExW` (`runas`)
/// e aguarda término, tratando cancelamento do UAC (`ERROR_CANCELLED = 1223`).
#[cfg(windows)]
pub fn launch_elevated_setup() -> Result<(), String> {
    let user_sid = current_user_sid_string()?;
    let exe = std::env::current_exe().map_err(|e| format!("Falha ao obter current_exe: {e}"))?;
    let error_file = std::env::temp_dir().join(format!(
        "voicebox_setup_err_{}.txt",
        std::process::id()
    ));
    let _ = fs::remove_file(&error_file);
    let params = format!(
        "--elevated-setup --user-sid {user_sid} --error-file \"{}\"",
        error_file.display()
    );
    let res = shell_execute_runas_and_wait(&exe, &params);
    if let Err(generic_err) = res {
        if let Ok(detail) = fs::read_to_string(&error_file) {
            let _ = fs::remove_file(&error_file);
            let trimmed = detail.trim();
            if !trimmed.is_empty() {
                return Err(trimmed.to_string());
            }
        }
        return Err(generic_err);
    }
    let _ = fs::remove_file(&error_file);
    Ok(())
}

#[cfg(not(windows))]
pub fn launch_elevated_setup() -> Result<(), String> {
    Err("Setup elevado está disponível apenas no Windows.".into())
}

#[cfg(windows)]
pub fn open_device_selector() -> Result<(), String> {
    let paths = read_equalizer_apo_paths()
        .ok_or_else(|| "Equalizer APO não está instalado.".to_string())?;
    let candidate = paths.install_path.join("DeviceSelector.exe");
    let exe = if candidate.is_file() {
        candidate
    } else {
        paths.install_path.join("Configurator.exe")
    };
    if !exe.is_file() {
        return Err("DeviceSelector.exe / Configurator.exe não encontrado.".into());
    }
    shell_execute_runas_no_wait(&exe, "")
}

#[cfg(not(windows))]
pub fn open_device_selector() -> Result<(), String> {
    Err("DeviceSelector disponível apenas no Windows.".into())
}

#[cfg(windows)]
pub fn open_recording_settings() -> Result<(), String> {
    Command::new("rundll32.exe")
        .args(["shell32.dll,Control_RunDLL", "mmsys.cpl,,1"])
        .spawn()
        .map_err(|e| format!("Falha ao abrir propriedades de gravação: {e}"))?;
    Ok(())
}

#[cfg(not(windows))]
pub fn open_recording_settings() -> Result<(), String> {
    Ok(())
}

/// Executa o provisionamento administrativo completo (chamado antes do `single-instance` no `main()`):
/// 1. Baixa e instala o Equalizer APO 1.4.2 silenciosamente (`/S`) caso ainda não esteja instalado;
/// 2. Baixa e extrai os plugins VST2 oficiais (SHA-256 verificado);
/// 3. Configura ACLs seguras, remove o demo `-6 dB` de fábrica e registra `Include: voicebox\mic.txt`;
/// 4. Se acabou de instalar o Equalizer APO, abre o `DeviceSelector.exe` automaticamente.
pub fn run_elevated_setup_cli(user_sid: &str) -> Result<(), String> {
    let apo_was_missing = read_equalizer_apo_paths().is_none();
    let paths = ensure_equalizer_apo_installed()?;

    let voicebox_dir = paths.voicebox_config_dir();
    let tmp_dir = paths.voicebox_tmp_dir();
    let vst_dir = paths.vst_dir();

    fs::create_dir_all(&voicebox_dir)
        .map_err(|e| format!("Falha ao criar {}: {e}", voicebox_dir.display()))?;
    fs::create_dir_all(&tmp_dir)
        .map_err(|e| format!("Falha ao criar {}: {e}", tmp_dir.display()))?;
    fs::create_dir_all(&vst_dir)
        .map_err(|e| format!("Falha ao criar {}: {e}", vst_dir.display()))?;

    // Baixa, valida SHA-256 e extrai somente os plugins VST2 oficiais que ainda faltam.
    install_missing_vsts(&vst_dir)?;

    // Aplica ACLs estritamente por SID numérico (compatível com Windows PT-BR e contas padrão).
    let grant_local_service = format!("*{LOCAL_SERVICE_SID}:(OI)(CI)RX");
    let grant_user = format!("*{user_sid}:(OI)(CI)M");

    apply_icacls(&voicebox_dir, &[&grant_local_service, &grant_user])?;
    apply_icacls(&tmp_dir, &[&grant_local_service, &grant_user])?;
    apply_icacls(&vst_dir, &[&grant_local_service])?;

    // Comenta o demo de fábrica (-6 dB / example.txt) se ainda estiver intocado e anexa `Include: voicebox\mic.txt`.
    let config_txt = paths.config_txt();
    let existing = fs::read_to_string(&config_txt).unwrap_or_default();
    let without_demo = disable_factory_demo_in_config_txt(&existing);
    let updated = ensure_include_in_config_txt(&without_demo, DEFAULT_INCLUDE_REL);
    if updated != existing {
        fs::write(&config_txt, updated)
            .map_err(|e| format!("Falha ao atualizar config.txt: {e}"))?;
    }

    // Cria `mic.txt` inicial em modo Bypass se ainda não existir.
    let mic_txt = paths.mic_txt();
    if !mic_txt.exists() {
        let bypass = generate_bypass_config();
        fs::write(&mic_txt, bypass.content)
            .map_err(|e| format!("Falha ao criar mic.txt inicial: {e}"))?;
    }

    // Se o Equalizer APO acabou de ser instalado, abre o DeviceSelector (já elevado) para o usuário
    // apenas marcar o microfone dele em Capture devices e dar OK.
    if apo_was_missing {
        let ds = paths.install_path.join("DeviceSelector.exe");
        let exe = if ds.is_file() {
            ds
        } else {
            paths.install_path.join("Configurator.exe")
        };
        if exe.is_file() {
            let _ = Command::new(&exe).spawn();
        }
    }

    Ok(())
}

fn ensure_equalizer_apo_installed() -> Result<EqualizerApoPaths, String> {
    if let Some(paths) = read_equalizer_apo_paths() {
        return Ok(paths);
    }

    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(15))
        .timeout_read(Duration::from_secs(90))
        // SourceForge entrega o binário direto (em vez de página HTML) para agentes CLI.
        .user_agent("curl/8.5.0")
        .build();

    let resp = agent
        .get(EQUALIZER_APO_URL)
        .call()
        .map_err(|e| format!("Falha ao baixar Equalizer APO 1.4.2 (verifique sua internet): {e}"))?;

    let mut bytes = Vec::new();
    resp.into_reader()
        .take((MAX_APO_INSTALLER_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("Falha ao ler instalador do Equalizer APO: {e}"))?;

    if bytes.len() > MAX_APO_INSTALLER_BYTES {
        return Err("Instalador do Equalizer APO excedeu o limite de segurança (32 MB).".into());
    }

    if !verify_sha256(&bytes, EQUALIZER_APO_SHA256) {
        let got = sha256_hex(&bytes);
        return Err(format!(
            "Falha de integridade SHA-256 ao baixar Equalizer APO (recebido {got})."
        ));
    }

    let installer_path = std::env::temp_dir().join(format!(
        "voicebox_equalizer_apo_1.4.2_{}.exe",
        std::process::id()
    ));
    fs::write(&installer_path, &bytes)
        .map_err(|e| format!("Falha ao salvar instalador do Equalizer APO: {e}"))?;

    let status = Command::new(&installer_path)
        .arg("/S")
        .status()
        .map_err(|e| format!("Falha ao executar instalador do Equalizer APO: {e}"))?;
    let _ = fs::remove_file(&installer_path);

    if !status.success() {
        return Err(format!(
            "Instalador do Equalizer APO encerrou com código {:?}.",
            status.code()
        ));
    }

    read_equalizer_apo_paths().ok_or_else(|| {
        "Equalizer APO instalado, mas não localizado no Registro do Windows.".to_string()
    })
}

/// Remove a linha `Include: voicebox\mic.txt` e limpa diretórios do VoiceBox (desinstalação real).
pub fn run_uninstall_cleanup_cli() -> Result<(), String> {
    if let Some(paths) = read_equalizer_apo_paths() {
        let config_txt = paths.config_txt();
        if config_txt.is_file() {
            if let Ok(existing) = fs::read_to_string(&config_txt) {
                let cleaned = remove_include_from_config_txt(&existing, DEFAULT_INCLUDE_REL);
                if cleaned != existing {
                    let _ = fs::write(&config_txt, cleaned);
                }
            }
        }
        let _ = fs::remove_dir_all(paths.voicebox_config_dir());
        let _ = fs::remove_dir_all(paths.voicebox_tmp_dir());
        let _ = fs::remove_dir_all(paths.vst_dir());
    }
    Ok(())
}

fn apply_icacls(dir: &Path, grants: &[&str]) -> Result<(), String> {
    let mut cmd = Command::new("icacls");
    cmd.arg(dir);
    for grant in grants {
        cmd.arg("/grant").arg(grant);
    }
    let output = cmd
        .output()
        .map_err(|e| format!("Falha ao executar icacls em {}: {e}", dir.display()))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("icacls falhou em {}: {stderr}", dir.display()));
    }
    Ok(())
}

#[cfg(windows)]
fn shell_execute_runas_and_wait(exe: &Path, params: &str) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    use windows::core::{w, PCWSTR};
    use windows::Win32::Foundation::{CloseHandle, ERROR_CANCELLED};
    use windows::Win32::System::Threading::{
        GetExitCodeProcess, WaitForSingleObject, INFINITE,
    };
    use windows::Win32::UI::Shell::{ShellExecuteExW, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW};
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let file_w: Vec<u16> = exe.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    let params_w: Vec<u16> = params.encode_utf16().chain(std::iter::once(0)).collect();

    let mut sei = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        lpVerb: w!("runas"),
        lpFile: PCWSTR(file_w.as_ptr()),
        lpParameters: PCWSTR(params_w.as_ptr()),
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };

    let res = unsafe { ShellExecuteExW(&mut sei) };
    if res.is_err() {
        let err = std::io::Error::last_os_error();
        if err.raw_os_error() == Some(ERROR_CANCELLED.0 as i32) {
            return Err("Permissão de Administrador cancelada pelo usuário.".into());
        }
        return Err(format!("Falha ao solicitar elevação UAC: {err}"));
    }

    if sei.hProcess.is_invalid() {
        return Err("Processo elevado não retornou handle válido.".into());
    }

    unsafe {
        WaitForSingleObject(sei.hProcess, INFINITE);
        let mut exit_code: u32 = 1;
        let ok = GetExitCodeProcess(sei.hProcess, &mut exit_code);
        let _ = CloseHandle(sei.hProcess);
        if ok.is_err() || exit_code != 0 {
            return Err(format!(
                "Setup elevado encerrou com erro (código {exit_code})."
            ));
        }
    }

    Ok(())
}

#[cfg(windows)]
fn shell_execute_runas_no_wait(exe: &Path, params: &str) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    use windows::core::{w, PCWSTR};
    use windows::Win32::Foundation::ERROR_CANCELLED;
    use windows::Win32::UI::Shell::{ShellExecuteExW, SHELLEXECUTEINFOW};
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let file_w: Vec<u16> = exe.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    let params_w: Vec<u16> = params.encode_utf16().chain(std::iter::once(0)).collect();

    let mut sei = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        lpVerb: w!("runas"),
        lpFile: PCWSTR(file_w.as_ptr()),
        lpParameters: PCWSTR(params_w.as_ptr()),
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };

    let res = unsafe { ShellExecuteExW(&mut sei) };
    if res.is_err() {
        let err = std::io::Error::last_os_error();
        if err.raw_os_error() == Some(ERROR_CANCELLED.0 as i32) {
            return Err("Permissão de Administrador cancelada pelo usuário.".into());
        }
        return Err(format!("Falha ao abrir {}: {err}", exe.display()));
    }
    Ok(())
}
