use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};
use thiserror::Error;

static TMP_COUNTER: AtomicU64 = AtomicU64::new(0);

pub const CURRENT_SCHEMA_VERSION: u32 = 1;
pub const OVERRIDE_MIN: i8 = -3;
pub const OVERRIDE_MAX: i8 = 3;

#[derive(Debug, Error)]
pub enum StateError {
    #[error("erro de E/S ao acessar estado em {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("erro ao serializar state.json: {0}")]
    Serialize(#[from] serde_json::Error),
    #[error("perfil ativo '{0}' não encontrado em state.json")]
    MissingActiveProfile(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VoiceBase {
    Male,
    Female,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PresetId {
    BlueVoice,
    Clean,
    Broadcast,
    Clarity,
    Night,
}

impl PresetId {
    pub const fn all() -> [PresetId; 5] {
        [
            PresetId::BlueVoice,
            PresetId::Clean,
            PresetId::Broadcast,
            PresetId::Clarity,
            PresetId::Night,
        ]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NoiseReduction {
    Off,
    Light,
    Strong,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct PresetOverrides {
    /// `None` significa usar o nível de redução de ruído padrão do preset.
    pub noise_reduction: Option<NoiseReduction>,
    /// Ajuste de graves/corpo em `-3..=3`.
    pub warmth: i8,
    /// Ajuste de clareza/presença em `-3..=3`.
    pub clarity: i8,
}

impl PresetOverrides {
    pub fn clamped(&self) -> Self {
        Self {
            noise_reduction: self.noise_reduction,
            warmth: self.warmth.clamp(OVERRIDE_MIN, OVERRIDE_MAX),
            clarity: self.clarity.clamp(OVERRIDE_MIN, OVERRIDE_MAX),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceInfo {
    pub guid: String,
    pub friendly_name: String,
    pub hardware_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub voice_base: VoiceBase,
    pub preset: PresetId,
    pub preset_overrides: BTreeMap<PresetId, PresetOverrides>,
}

impl Profile {
    pub fn default_profile() -> Self {
        let mut preset_overrides = BTreeMap::new();
        for preset in PresetId::all() {
            preset_overrides.insert(preset, PresetOverrides::default());
        }

        Self {
            id: "default".to_string(),
            name: "Padrão".to_string(),
            voice_base: VoiceBase::Male,
            preset: PresetId::Broadcast,
            preset_overrides,
        }
    }

    pub fn current_overrides(&self) -> PresetOverrides {
        self.preset_overrides
            .get(&self.preset)
            .copied()
            .unwrap_or_default()
            .clamped()
    }

    pub fn set_current_overrides(&mut self, overrides: PresetOverrides) {
        self.preset_overrides
            .insert(self.preset, overrides.clamped());
    }

    pub fn reset_current_preset(&mut self) {
        self.preset_overrides
            .insert(self.preset, PresetOverrides::default());
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppState {
    pub schema_version: u32,
    pub enabled: bool,
    pub device: Option<DeviceInfo>,
    pub active_profile_id: String,
    pub profiles: Vec<Profile>,
}

impl Default for AppState {
    fn default() -> Self {
        let default_profile = Profile::default_profile();
        Self {
            schema_version: CURRENT_SCHEMA_VERSION,
            enabled: true,
            device: None,
            active_profile_id: default_profile.id.clone(),
            profiles: vec![default_profile],
        }
    }
}

impl AppState {
    pub fn active_profile(&self) -> &Profile {
        self.profiles
            .iter()
            .find(|p| p.id == self.active_profile_id)
            .or_else(|| self.profiles.first())
            .expect("AppState deve conter ao menos um perfil")
    }

    pub fn active_profile_mut(&mut self) -> &mut Profile {
        if self.profiles.is_empty() {
            let p = Profile::default_profile();
            self.active_profile_id = p.id.clone();
            self.profiles.push(p);
        }

        let target_id = self.active_profile_id.clone();
        if let Some(pos) = self.profiles.iter().position(|p| p.id == target_id) {
            &mut self.profiles[pos]
        } else {
            self.active_profile_id = self.profiles[0].id.clone();
            &mut self.profiles[0]
        }
    }

    /// Garante invariantes mínimas após desserialização (ex: perfil ativo existente e offsets em `-3..=3`).
    pub fn normalize(&mut self) {
        if self.profiles.is_empty() {
            let p = Profile::default_profile();
            self.active_profile_id = p.id.clone();
            self.profiles.push(p);
        }

        if !self
            .profiles
            .iter()
            .any(|p| p.id == self.active_profile_id)
        {
            self.active_profile_id = self.profiles[0].id.clone();
        }

        for profile in &mut self.profiles {
            for preset in PresetId::all() {
                let entry = profile
                    .preset_overrides
                    .entry(preset)
                    .or_insert_with(PresetOverrides::default);
                *entry = entry.clamped();
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadStateResult {
    pub state: AppState,
    pub recovered_from_corrupt: bool,
    pub backup_path: Option<PathBuf>,
}

pub fn load_state(path: &Path) -> Result<LoadStateResult, StateError> {
    if !path.exists() {
        return Ok(LoadStateResult {
            state: AppState::default(),
            recovered_from_corrupt: false,
            backup_path: None,
        });
    }

    let raw = fs::read_to_string(path).map_err(|source| StateError::Io {
        path: path.to_path_buf(),
        source,
    })?;

    match serde_json::from_str::<AppState>(&raw) {
        Ok(mut state) => {
            state.normalize();
            Ok(LoadStateResult {
                state,
                recovered_from_corrupt: false,
                backup_path: None,
            })
        }
        Err(_) => {
            let backup_path = backup_path_for(path);
            fs::copy(path, &backup_path).map_err(|source| StateError::Io {
                path: backup_path.clone(),
                source,
            })?;
            Ok(LoadStateResult {
                state: AppState::default(),
                recovered_from_corrupt: true,
                backup_path: Some(backup_path),
            })
        }
    }
}

pub fn save_state_atomic(path: &Path, state: &AppState) -> Result<(), StateError> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));

    fs::create_dir_all(parent).map_err(|source| StateError::Io {
        path: parent.to_path_buf(),
        source,
    })?;

    let mut normalized = state.clone();
    normalized.normalize();
    let json = serde_json::to_string_pretty(&normalized)?;

    // Mantém o arquivo temporário no mesmo diretório (mesma partição NTFS / ACL).
    let (mut file, tmp_path) = create_unique_temp_file(parent, path)?;

    let write_res = (|| -> std::io::Result<()> {
        file.write_all(json.as_bytes())?;
        file.write_all(b"\n")?;
        file.sync_all()?;
        Ok(())
    })();
    drop(file);

    if let Err(source) = write_res {
        let _ = fs::remove_file(&tmp_path);
        return Err(StateError::Io {
            path: tmp_path,
            source,
        });
    }

    if let Err(source) = fs::rename(&tmp_path, path) {
        let _ = fs::remove_file(&tmp_path);
        return Err(StateError::Io {
            path: path.to_path_buf(),
            source,
        });
    }

    Ok(())
}

fn create_unique_temp_file(parent: &Path, target: &Path) -> Result<(fs::File, PathBuf), StateError> {
    let base = target
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("state.json");
    let pid = std::process::id();

    for _ in 0..32 {
        let seq = TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let tmp_path = parent.join(format!("{base}.{pid}.{seq}.tmp"));
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp_path)
        {
            Ok(file) => return Ok((file, tmp_path)),
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(source) => {
                return Err(StateError::Io {
                    path: tmp_path,
                    source,
                });
            }
        }
    }

    Err(StateError::Io {
        path: parent.to_path_buf(),
        source: std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            "não foi possível criar arquivo temporário único",
        ),
    })
}

fn backup_path_for(path: &Path) -> PathBuf {
    let mut os = path.as_os_str().to_os_string();
    os.push(".bak");
    PathBuf::from(os)
}
