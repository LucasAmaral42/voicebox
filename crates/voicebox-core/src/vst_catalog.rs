use std::path::Path;

use crate::config_gen::sha256_hex;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VstPackageKind {
    /// Arquivo `.zip` contendo as DLLs em caminhos conhecidos.
    Zip,
    /// Instalador NSIS silencioso (`/S /D=<dir>`) no Windows.
    NsisInstaller,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VstFileMapping {
    /// Caminho relativo dentro do ZIP (ou nome do arquivo a localizar na extração NSIS).
    pub archive_path: &'static str,
    /// Nome final da DLL dentro de `<EqualizerAPO>\VSTPlugins\voicebox\`.
    pub target_filename: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VstArtifact {
    pub id: &'static str,
    pub display_name: &'static str,
    pub version: &'static str,
    pub download_url: &'static str,
    pub source_url: &'static str,
    pub license: &'static str,
    /// SHA-256 oficial do pacote baixado, verificado antes de qualquer extração/execução.
    pub expected_sha256: &'static str,
    pub kind: VstPackageKind,
    pub files: &'static [VstFileMapping],
}

/// Fontes oficiais dos plugins VST2 64-bit baixados localmente pelo Setup Guiado
/// (nenhuma DLL proprietária é commitada ou embutida no instalador — ver ADR-003).
pub const OFFICIAL_VST_ARTIFACTS: &[VstArtifact] = &[
    VstArtifact {
        id: "reaplugs",
        display_name: "Cockos ReaPlugs (ReaGate + ReaComp)",
        version: "2.36-x64",
        download_url: "https://www.reaper.fm/reaplugs/reaplugs236_x64-install.exe",
        source_url: "https://www.reaper.fm/reaplugs/",
        license: "Freeware (download oficial no setup)",
        expected_sha256: "1654f1f78d746fc87a6f6d078a8f928ea61c7b49997b1f2c07dfc870f8fa6c10",
        kind: VstPackageKind::NsisInstaller,
        files: &[
            VstFileMapping {
                archive_path: "reagate-standalone.dll",
                target_filename: "reagate-standalone.dll",
            },
            VstFileMapping {
                archive_path: "reacomp-standalone.dll",
                target_filename: "reacomp-standalone.dll",
            },
        ],
    },
    VstArtifact {
        id: "rnnoise",
        display_name: "RNNoise (werman/noise-suppression-for-voice)",
        version: "1.22",
        download_url: "https://github.com/werman/noise-suppression-for-voice/releases/download/v1.22/win-rnnoise.zip",
        source_url: "https://github.com/werman/noise-suppression-for-voice/releases",
        license: "GPLv3 (download oficial no setup)",
        expected_sha256: "7fc1a031438c27cb5731bdd4b627cc890387752c26436fd7e7b29a9c67cc708e",
        kind: VstPackageKind::Zip,
        files: &[
            VstFileMapping {
                archive_path: "win-rnnoise/vst/rnnoise_mono.dll",
                target_filename: "rnnoise_mono.dll",
            },
            VstFileMapping {
                archive_path: "win-rnnoise/vst/rnnoise_stereo.dll",
                target_filename: "rnnoise_stereo.dll",
            },
        ],
    },
    VstArtifact {
        id: "loudmax",
        display_name: "LoudMax64 Limiter (Thomas Mundt)",
        version: "1.47",
        download_url: "https://www.dropbox.com/scl/fi/32w2qx7qtr8d14bzzrnwr/LoudMax_v1_47_WIN_VST2.zip?rlkey=8nnbs9speatvm40fy9iax69kb&st=a1rfyis9&dl=1",
        source_url: "https://loudmax.blogspot.com/",
        license: "Freeware (download oficial no setup)",
        expected_sha256: "11cec4559de5194260432d11949a9e32fc8bbe0b94227d9b555bbda04641910a",
        kind: VstPackageKind::Zip,
        files: &[VstFileMapping {
            archive_path: "LoudMax64.dll",
            target_filename: "LoudMax64.dll",
        }],
    },
];

pub fn verify_sha256(bytes: &[u8], expected_hex: &str) -> bool {
    let actual = sha256_hex(bytes);
    actual.eq_ignore_ascii_case(expected_hex.trim())
}

pub fn artifact_is_installed(vst_dir: &Path, artifact: &VstArtifact) -> bool {
    artifact
        .files
        .iter()
        .all(|f| vst_dir.join(f.target_filename).is_file())
}

pub fn missing_artifacts(vst_dir: &Path) -> Vec<&'static VstArtifact> {
    OFFICIAL_VST_ARTIFACTS
        .iter()
        .filter(|a| !artifact_is_installed(vst_dir, a))
        .collect()
}
