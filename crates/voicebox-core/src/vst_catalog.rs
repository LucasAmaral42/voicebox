use crate::config_gen::sha256_hex;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VstArtifact {
    pub id: &'static str,
    pub display_name: &'static str,
    pub source_url: &'static str,
    pub license: &'static str,
    /// Preenchido após fixação e verificação dos binários oficiais na Fase 1B.
    pub expected_sha256: Option<&'static str>,
}

/// Fontes oficiais dos plugins VST2 64-bit baixados localmente pelo Setup Guiado
/// (nenhuma DLL proprietária é commitada ou embutida no instalador — ver ADR-003).
pub const OFFICIAL_VST_ARTIFACTS: &[VstArtifact] = &[
    VstArtifact {
        id: "reaplugs",
        display_name: "Cockos ReaPlugs (ReaGate + ReaComp)",
        source_url: "https://www.reaper.fm/reaplugs/",
        license: "Freeware (download oficial no setup)",
        expected_sha256: None,
    },
    VstArtifact {
        id: "rnnoise",
        display_name: "RNNoise (werman/noise-suppression-for-voice)",
        source_url: "https://github.com/werman/noise-suppression-for-voice/releases",
        license: "GPLv3 (download oficial no setup)",
        expected_sha256: None,
    },
    VstArtifact {
        id: "loudmax",
        display_name: "LoudMax64 Limiter (Thomas Mundt)",
        source_url: "https://loudmax.blogspot.com/",
        license: "Freeware (download oficial ou fallback MIT Airwindows)",
        expected_sha256: None,
    },
    VstArtifact {
        id: "airwindows_fallback",
        display_name: "Airwindows 64-bit Windows VST2 (fallback MIT)",
        source_url: "https://github.com/airwindows/airwindows/releases",
        license: "MIT",
        expected_sha256: None,
    },
];

pub fn verify_sha256(bytes: &[u8], expected_hex: &str) -> bool {
    let actual = sha256_hex(bytes);
    actual.eq_ignore_ascii_case(expected_hex.trim())
}
