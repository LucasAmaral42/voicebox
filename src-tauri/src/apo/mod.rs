pub mod registry;
pub mod setup;
pub mod vst_installer;
pub mod writer;

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EqualizerApoPaths {
    pub install_path: PathBuf,
    pub config_path: PathBuf,
}

impl EqualizerApoPaths {
    pub fn config_txt(&self) -> PathBuf {
        self.config_path.join("config.txt")
    }

    pub fn voicebox_config_dir(&self) -> PathBuf {
        self.config_path.join("voicebox")
    }

    pub fn mic_txt(&self) -> PathBuf {
        self.voicebox_config_dir().join("mic.txt")
    }

    /// Pasta irmã fora de `config\` na mesma partição NTFS para evitar duplo reload do watcher.
    pub fn voicebox_tmp_dir(&self) -> PathBuf {
        self.install_path.join("voicebox_tmp")
    }

    pub fn vst_dir(&self) -> PathBuf {
        self.install_path.join("VSTPlugins").join("voicebox")
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaptureEndpointInfo {
    pub guid: String,
    pub friendly_name: String,
    pub hardware_id: Option<String>,
    pub sample_rate_hz: u32,
    pub channels: u16,
    pub is_active: bool,
    pub is_muted: bool,
    pub apo_installed: bool,
    pub disable_sysfx: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApoHealthIssue {
    None,
    ApoMissing,
    DeviceUnlinked,
    SysfxDisabled,
    AclError,
    UsbPortChanged,
    SampleRateMismatch,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApoHealthStatus {
    pub apo_installed: bool,
    pub include_configured: bool,
    pub vst_ready: bool,
    pub mic_writable: bool,
    pub issue: ApoHealthIssue,
    pub message: Option<String>,
}
