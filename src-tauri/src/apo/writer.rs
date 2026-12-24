use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::Duration;

use voicebox_core::config_gen::generate_bypass_config;

use super::registry::read_equalizer_apo_paths;
use super::EqualizerApoPaths;

static MIC_TMP_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Default)]
pub struct ApoFileWriter {
    last_sha256: Option<String>,
}

impl ApoFileWriter {
    pub fn write_mic_txt_atomic(
        &mut self,
        paths: &EqualizerApoPaths,
        content: &str,
        sha256: &str,
    ) -> Result<bool, String> {
        if self.last_sha256.as_deref() == Some(sha256) {
            return Ok(false);
        }

        write_file_via_sibling_tmp(paths, content)?;
        self.last_sha256 = Some(sha256.to_string());
        Ok(true)
    }

    pub fn invalidate_cache(&mut self) {
        self.last_sha256 = None;
    }
}

/// Grava `mic.txt` em pasta irmã fora de `config\` (`voicebox_tmp\`) na mesma partição NTFS
/// (evitando duplo reload do watcher e preservando a ACL `LOCAL SERVICE: Read`), e troca
/// atomicamente via `MoveFileExW` com retry contra `ERROR_SHARING_VIOLATION` / `ERROR_ACCESS_DENIED`.
fn write_file_via_sibling_tmp(paths: &EqualizerApoPaths, content: &str) -> Result<(), String> {
    let tmp_dir = paths.voicebox_tmp_dir();
    let target = paths.mic_txt();

    let pid = std::process::id();
    let seq = MIC_TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let tmp_path = tmp_dir.join(format!("mic.txt.{pid}.{seq}.tmp"));

    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp_path)
        .map_err(|e| format!("Falha ao criar arquivo temporário em {}: {e}", tmp_dir.display()))?;

    let write_res = (|| -> std::io::Result<()> {
        file.write_all(content.as_bytes())?;
        file.sync_all()?;
        Ok(())
    })();
    drop(file);

    if let Err(e) = write_res {
        let _ = fs::remove_file(&tmp_path);
        return Err(format!("Falha ao gravar arquivo temporário: {e}"));
    }

    if let Err(e) = move_replace_with_retry(&tmp_path, &target) {
        let _ = fs::remove_file(&tmp_path);
        return Err(e);
    }

    Ok(())
}

#[cfg(windows)]
fn move_replace_with_retry(src: &Path, dst: &Path) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{ERROR_ACCESS_DENIED, ERROR_SHARING_VIOLATION};
    use windows::Win32::Storage::FileSystem::{MoveFileExW, MOVEFILE_REPLACE_EXISTING};

    let src_w: Vec<u16> = src.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    let dst_w: Vec<u16> = dst.as_os_str().encode_wide().chain(std::iter::once(0)).collect();

    let mut last_err = String::new();
    for attempt in 0..5 {
        let res = unsafe {
            MoveFileExW(
                PCWSTR(src_w.as_ptr()),
                PCWSTR(dst_w.as_ptr()),
                MOVEFILE_REPLACE_EXISTING,
            )
        };
        if res.is_ok() {
            return Ok(());
        }

        let err = std::io::Error::last_os_error();
        let code = err.raw_os_error().unwrap_or(0) as u32;
        last_err = format!("MoveFileExW falhou (código {code}): {err}");

        if (code == ERROR_SHARING_VIOLATION.0 || code == ERROR_ACCESS_DENIED.0) && attempt < 4 {
            thread::sleep(Duration::from_millis(25));
            continue;
        }
        break;
    }

    Err(last_err)
}

#[cfg(not(windows))]
fn move_replace_with_retry(src: &Path, dst: &Path) -> Result<(), String> {
    fs::rename(src, dst).map_err(|e| format!("Falha ao renomear para {}: {e}", dst.display()))
}

/// Escreve Bypass no `mic.txt` (best-effort) ao sair explicitamente pela bandeja.
pub fn write_bypass_best_effort() {
    if let Some(paths) = read_equalizer_apo_paths() {
        let bypass = generate_bypass_config();
        let _ = write_file_via_sibling_tmp(&paths, &bypass.content);
    }
}
