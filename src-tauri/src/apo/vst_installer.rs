use std::fs;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};
use std::time::Duration;

use voicebox_core::config_gen::sha256_hex;
use voicebox_core::vst_catalog::{
    missing_artifacts, verify_sha256, VstArtifact, VstPackageKind,
};

/// Limite de segurança por pacote baixado (32 MB — o maior oficial é ~14 MB).
const MAX_PACKAGE_BYTES: usize = 32 * 1024 * 1024;

/// Baixa, valida SHA-256 e extrai somente os plugins VST2 oficiais que ainda não existem
/// em `vst_dir`. Nunca executa nem extrai nenhum pacote com hash divergente.
pub fn install_missing_vsts(vst_dir: &Path) -> Result<(), String> {
    fs::create_dir_all(vst_dir)
        .map_err(|e| format!("Falha ao criar pasta de VSTs {}: {e}", vst_dir.display()))?;

    let missing = missing_artifacts(vst_dir);
    if missing.is_empty() {
        return Ok(());
    }

    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(15))
        .timeout_read(Duration::from_secs(60))
        .user_agent("VoiceBox/0.1 (Windows; +https://github.com/LucasAmaral42/voicebox)")
        .build();

    for artifact in missing {
        let bytes = download_verified(&agent, artifact)?;
        match artifact.kind {
            VstPackageKind::Zip => extract_zip_artifact(&bytes, artifact, vst_dir)?,
            VstPackageKind::NsisInstaller => extract_nsis_artifact(&bytes, artifact, vst_dir)?,
        }
    }

    Ok(())
}

fn download_verified(agent: &ureq::Agent, artifact: &VstArtifact) -> Result<Vec<u8>, String> {
    let resp = agent.get(artifact.download_url).call().map_err(|e| {
        format!(
            "Falha ao baixar {} (verifique sua conexão com a internet): {e}",
            artifact.display_name
        )
    })?;

    let mut bytes = Vec::new();
    resp.into_reader()
        .take((MAX_PACKAGE_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("Falha ao ler download de {}: {e}", artifact.display_name))?;

    if bytes.len() > MAX_PACKAGE_BYTES {
        return Err(format!(
            "Download de {} excedeu o limite de segurança ({} MB).",
            artifact.display_name,
            MAX_PACKAGE_BYTES / (1024 * 1024)
        ));
    }

    if !verify_sha256(&bytes, artifact.expected_sha256) {
        let actual = sha256_hex(&bytes);
        return Err(format!(
            "Falha na verificação SHA-256 de {} (esperado {}, obtido {}). Instalação abortada por segurança.",
            artifact.display_name, artifact.expected_sha256, actual
        ));
    }

    Ok(bytes)
}

pub fn extract_zip_artifact(
    zip_bytes: &[u8],
    artifact: &VstArtifact,
    vst_dir: &Path,
) -> Result<(), String> {
    let cursor = Cursor::new(zip_bytes);
    let mut archive = zip::ZipArchive::new(cursor)
        .map_err(|e| format!("Arquivo ZIP inválido para {}: {e}", artifact.display_name))?;

    for mapping in artifact.files {
        let target_norm = mapping.archive_path.replace('\\', "/").to_ascii_lowercase();
        let mut found_index: Option<usize> = None;

        for idx in 0..archive.len() {
            let entry = archive
                .by_index(idx)
                .map_err(|e| format!("Erro ao inspecionar ZIP de {}: {e}", artifact.display_name))?;
            if entry.name().replace('\\', "/").to_ascii_lowercase() == target_norm {
                found_index = Some(idx);
                break;
            }
        }

        let idx = found_index.ok_or_else(|| {
            format!(
                "Arquivo '{}' não encontrado no ZIP oficial de {}.",
                mapping.archive_path, artifact.display_name
            )
        })?;

        let mut entry = archive
            .by_index(idx)
            .map_err(|e| format!("Erro ao abrir '{}' no ZIP: {e}", mapping.archive_path))?;

        let mut dll_bytes = Vec::with_capacity(entry.size() as usize);
        entry
            .read_to_end(&mut dll_bytes)
            .map_err(|e| format!("Erro ao extrair '{}': {e}", mapping.archive_path))?;

        write_dll_atomic(vst_dir, mapping.target_filename, &dll_bytes)?;
    }

    Ok(())
}

#[cfg(windows)]
fn extract_nsis_artifact(
    exe_bytes: &[u8],
    artifact: &VstArtifact,
    vst_dir: &Path,
) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    let stage_root = std::env::temp_dir().join(format!(
        "vb_{}_{}",
        artifact.id,
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&stage_root);
    let extract_dir = stage_root.join("out");
    fs::create_dir_all(&extract_dir)
        .map_err(|e| format!("Falha ao criar pasta temporária para {}: {e}", artifact.display_name))?;

    let installer_path = stage_root.join(format!("{}_installer.exe", artifact.id));
    fs::write(&installer_path, exe_bytes)
        .map_err(|e| format!("Falha ao gravar instalador temporário de {}: {e}", artifact.display_name))?;

    // Em instaladores NSIS, `/D=<dir>` DEVE ser o último argumento e SEM aspas ao redor.
    let status = Command::new(&installer_path)
        .arg("/S")
        .raw_arg(format!("/D={}", extract_dir.display()))
        .status()
        .map_err(|e| format!("Falha ao executar instalador silencioso de {}: {e}", artifact.display_name))?;

    if !status.success() {
        let _ = fs::remove_dir_all(&stage_root);
        return Err(format!(
            "Instalador de {} encerrou com erro (código {:?}).",
            artifact.display_name,
            status.code()
        ));
    }

    let result = (|| -> Result<(), String> {
        let mut search_roots = vec![extract_dir.clone()];
        if let Some(pf) = std::env::var_os("ProgramFiles") {
            let pf_path = PathBuf::from(pf);
            search_roots.push(pf_path.join("VSTPlugins").join("ReaPlugs"));
            search_roots.push(pf_path.join("VSTPlugins"));
        }

        for mapping in artifact.files {
            let found = search_roots
                .iter()
                .find_map(|root| find_file_recursive(root, mapping.archive_path))
                .ok_or_else(|| {
                    format!(
                        "DLL '{}' não encontrada após extração de {}.",
                        mapping.archive_path, artifact.display_name
                    )
                })?;
            let dll_bytes = fs::read(&found)
                .map_err(|e| format!("Falha ao ler '{}': {e}", found.display()))?;
            write_dll_atomic(vst_dir, mapping.target_filename, &dll_bytes)?;
        }
        Ok(())
    })();

    let _ = fs::remove_dir_all(&stage_root);
    result
}

#[cfg(not(windows))]
fn extract_nsis_artifact(
    _exe_bytes: &[u8],
    artifact: &VstArtifact,
    _vst_dir: &Path,
) -> Result<(), String> {
    Err(format!(
        "Extração NSIS de {} está disponível apenas no Windows.",
        artifact.display_name
    ))
}

fn write_dll_atomic(vst_dir: &Path, filename: &str, bytes: &[u8]) -> Result<(), String> {
    let tmp = vst_dir.join(format!(".{filename}.tmp"));
    let dst = vst_dir.join(filename);
    fs::write(&tmp, bytes).map_err(|e| format!("Falha ao gravar {}: {e}", tmp.display()))?;
    if dst.exists() {
        let _ = fs::remove_file(&dst);
    }
    fs::rename(&tmp, &dst).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        format!("Falha ao mover {} para {}: {e}", tmp.display(), dst.display())
    })?;
    Ok(())
}

#[allow(dead_code)]
fn find_file_recursive(dir: &Path, filename: &str) -> Option<PathBuf> {
    let entries = fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if let Some(found) = find_file_recursive(&path, filename) {
                return Some(found);
            }
        } else if path
            .file_name()
            .and_then(|n| n.to_str())
            .map(|n| n.eq_ignore_ascii_case(filename))
            .unwrap_or(false)
        {
            return Some(path);
        }
    }
    None
}
