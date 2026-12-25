pub mod config_gen;
pub mod presets;
pub mod rnnoise;
pub mod state;
pub mod vst_catalog;

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEST_DIR_COUNTER: AtomicU64 = AtomicU64::new(0);

    struct TestDir(PathBuf);

    impl TestDir {
        fn new() -> Self {
            let pid = std::process::id();
            loop {
                let seq = TEST_DIR_COUNTER.fetch_add(1, Ordering::Relaxed);
                let path = std::env::temp_dir().join(format!("voicebox-test-{pid}-{seq}"));
                if fs::create_dir(&path).is_ok() {
                    return Self(path);
                }
            }
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    use crate::config_gen::{
        disable_factory_demo_in_config_txt, ensure_include_in_config_txt, generate_bypass_config,
        generate_mic_config, remove_include_from_config_txt, sha256_hex, BYPASS_CONTENT,
        DEFAULT_INCLUDE_REL, VstAvailability,
    };
    use crate::presets::{resolve_dsp_chain, EqFilterType};
    use crate::rnnoise::{decode_rnnoise_chunk, encode_rnnoise_chunk};
    use crate::state::{
        load_state, save_state_atomic, AppState, NoiseReduction, PresetId, PresetOverrides,
        VoiceBase,
    };
    use crate::vst_catalog::{
        artifact_is_installed, missing_artifacts, verify_sha256, OFFICIAL_VST_ARTIFACTS,
    };

    fn full_vst() -> VstAvailability {
        VstAvailability {
            vst_dir: PathBuf::from(r"C:\Program Files\EqualizerAPO\VSTPlugins\voicebox"),
            rnnoise_mono: true,
            rnnoise_stereo: true,
            reagate: true,
            reacomp: true,
            limiter_dll: Some("LoudMax64.dll".to_string()),
            limiter_chunk_b64: Some("MOCK_LIMITER_CHUNK".to_string()),
        }
    }

    // === state.rs ===

    #[test]
    fn state_roundtrip_and_per_preset_memory() {
        let dir = TestDir::new();
        let path = dir.path().join("state.json");

        let mut state = AppState::default();
        assert_eq!(state.schema_version, 1);
        assert_eq!(state.profiles.len(), 1);
        assert_eq!(state.active_profile().preset, PresetId::Broadcast);

        // Ajusta Broadcast com valores fora do range para validar clamping -3..=3.
        state.active_profile_mut().set_current_overrides(PresetOverrides {
            noise_reduction: Some(NoiseReduction::Strong),
            warmth: 9,
            clarity: -7,
        });
        assert_eq!(state.active_profile().current_overrides().warmth, 3);
        assert_eq!(state.active_profile().current_overrides().clarity, -3);

        // Troca para Clarity e faz ajuste independente.
        state.active_profile_mut().preset = PresetId::Clarity;
        state.active_profile_mut().set_current_overrides(PresetOverrides {
            noise_reduction: Some(NoiseReduction::Off),
            warmth: -1,
            clarity: 2,
        });

        // Volta para Broadcast e garante memória preservada.
        state.active_profile_mut().preset = PresetId::Broadcast;
        let bc = state.active_profile().current_overrides();
        assert_eq!(bc.noise_reduction, Some(NoiseReduction::Strong));
        assert_eq!(bc.warmth, 3);
        assert_eq!(bc.clarity, -3);

        save_state_atomic(&path, &state).unwrap();
        let loaded = load_state(&path).unwrap();
        assert!(!loaded.recovered_from_corrupt);
        assert_eq!(loaded.state, state);

        // Reset restaura apenas o preset atual.
        let mut s2 = loaded.state;
        s2.active_profile_mut().reset_current_preset();
        assert_eq!(
            s2.active_profile().current_overrides(),
            PresetOverrides::default()
        );
        s2.active_profile_mut().preset = PresetId::Clarity;
        assert_eq!(s2.active_profile().current_overrides().clarity, 2);
    }

    #[test]
    fn state_recovers_corrupt_json_with_backup() {
        let dir = TestDir::new();
        let path = dir.path().join("state.json");
        fs::write(&path, "{ invalid json !!!").unwrap();

        let loaded = load_state(&path).unwrap();
        assert!(loaded.recovered_from_corrupt);
        let bak = loaded.backup_path.expect("backup deveria existir");
        assert!(bak.exists());
        assert_eq!(fs::read_to_string(&bak).unwrap(), "{ invalid json !!!");
        assert_eq!(loaded.state, AppState::default());
    }

    // === rnnoise.rs ===

    #[test]
    fn rnnoise_chunk_encode_decode_roundtrip() {
        let encoded = encode_rnnoise_chunk(80.0, 200.0, 0.0);
        let xml = decode_rnnoise_chunk(&encoded).unwrap();
        assert!(xml.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?> <RNNoise>"));
        assert!(xml.contains("id=\"vad_grace_period\" value=\"200.0\""));
        assert!(xml.contains("id=\"vad_retroactive_grace_period\" value=\"0.0\""));
        assert!(xml.contains("id=\"vad_threshold\" value=\"80.0\""));
        assert!(xml.ends_with("</RNNoise>"));
    }

    // === presets.rs ===

    #[test]
    fn presets_male_vs_female_and_offsets() {
        let default_ov = PresetOverrides::default();
        let male = resolve_dsp_chain(VoiceBase::Male, PresetId::Broadcast, &default_ov, 48_000, 1);
        let female = resolve_dsp_chain(VoiceBase::Female, PresetId::Broadcast, &default_ov, 48_000, 1);

        assert_eq!(male.hpf_hz, 75.0);
        assert_eq!(female.hpf_hz, 105.0);
        assert_eq!(male.eq_bands[0].fc_hz, 120.0);
        assert_eq!(female.eq_bands[0].fc_hz, 210.0);

        // Light nunca liga RNNoise (seguro para ENC físico do QCY GT2).
        assert_eq!(male.effective_noise_reduction, NoiseReduction::Light);
        assert!(male.rnnoise.is_none());
        assert!(!male.rnnoise_blocked_by_sample_rate);

        // High-shelf sempre Q 0.71.
        let hs = male
            .eq_bands
            .iter()
            .find(|b| b.filter_type == EqFilterType::HighShelf)
            .unwrap();
        assert!((hs.q - 0.71).abs() < 1e-5);

        // Offsets warmth (+2 -> +2.0 dB no Corpo) e clarity (+2 -> +1.6 dB Presença, +1.0 dB Brilho).
        let ov = PresetOverrides {
            noise_reduction: None,
            warmth: 2,
            clarity: 2,
        };
        let tweaked = resolve_dsp_chain(VoiceBase::Male, PresetId::Broadcast, &ov, 48_000, 1);
        assert!((tweaked.eq_bands[0].gain_db - 8.5).abs() < 1e-4);
        assert!((tweaked.eq_bands[3].gain_db - 5.6).abs() < 1e-4);
        assert!((tweaked.eq_bands[5].gain_db - 5.5).abs() < 1e-4);
    }

    #[test]
    fn presets_rnnoise_mono_stereo_and_16khz_nyquist_guard() {
        let strong = PresetOverrides {
            noise_reduction: Some(NoiseReduction::Strong),
            warmth: 0,
            clarity: 0,
        };

        let mono_48k = resolve_dsp_chain(VoiceBase::Male, PresetId::Clean, &strong, 48_000, 1);
        assert!(!mono_48k.rnnoise_blocked_by_sample_rate);
        assert!(!mono_48k.rnnoise.unwrap().stereo);

        let stereo_48k = resolve_dsp_chain(VoiceBase::Male, PresetId::Clean, &strong, 48_000, 2);
        assert!(stereo_48k.rnnoise.unwrap().stereo);

        let low_16k = resolve_dsp_chain(VoiceBase::Female, PresetId::Broadcast, &strong, 16_000, 1);
        assert!(low_16k.rnnoise.is_none());
        assert!(low_16k.rnnoise_blocked_by_sample_rate);
        // 0.45 * 16000 = 7200 Hz -> 7500 Hz e 9500 Hz devem ser omitidos!
        assert!(low_16k.omitted_nyquist_bands.contains(&7500.0));
        assert!(low_16k.omitted_nyquist_bands.contains(&9500.0));
        assert!(low_16k.eq_bands.iter().all(|b| b.fc_hz < 7200.0));
    }

    // === config_gen.rs ===

    #[test]
    fn config_gen_enforces_exact_dsp_order_and_scope_reset() {
        let night = resolve_dsp_chain(
            VoiceBase::Male,
            PresetId::Night,
            &PresetOverrides::default(),
            48_000,
            1,
        );
        let gen = generate_mic_config(
            &night,
            "abcca318-826a-4902-93ca-09cb416531e3",
            &full_vst(),
            true,
        );
        let txt = &gen.content;

        let idx_device = txt.find("Device: {abcca318-826a-4902-93ca-09cb416531e3}").unwrap();
        let idx_stage = txt.find("Stage: capture").unwrap();
        let idx_hp = txt.find("Filter: ON HP Fc 85 Hz").unwrap();
        let idx_rn = txt.find("rnnoise_mono.dll").unwrap();
        let idx_gate = txt.find("reagate-standalone.dll").unwrap();
        let idx_eq_pk = txt.find("Filter: ON PK").unwrap();
        let idx_eq_hs = txt.find("Filter: ON HS Fc 8500 Hz Gain 3.5 dB Q 0.71").unwrap();
        let idx_preamp = txt.find("Preamp: 3.5 dB").unwrap();
        let idx_comp = txt.find("reacomp-standalone.dll").unwrap();
        let idx_makeup = txt.find("Preamp: 8.0 dB").unwrap();
        let idx_lim = txt.find("LoudMax64.dll").unwrap();
        let idx_dev_all = txt.find("Device: all").unwrap();
        let idx_stage_reset = txt.find("Stage: post-mix capture").unwrap();
        let idx_ch_all = txt.find("Channel: all").unwrap();

        assert!(idx_device < idx_stage);
        assert!(idx_stage < idx_hp);
        assert!(idx_hp < idx_rn);
        assert!(idx_rn < idx_gate);
        assert!(idx_gate < idx_eq_pk);
        assert!(idx_eq_pk < idx_eq_hs);
        assert!(idx_eq_hs < idx_preamp);
        assert!(idx_preamp < idx_comp);
        assert!(idx_comp < idx_makeup);
        assert!(idx_makeup < idx_lim);
        assert!(idx_lim < idx_dev_all);
        assert!(idx_dev_all < idx_stage_reset);
        assert!(idx_stage_reset < idx_ch_all);
        assert!(txt.contains("Ratio 0.035000"));

        assert!(verify_sha256(txt.as_bytes(), &gen.sha256_hex));
    }

    #[test]
    fn config_gen_bypass_and_config_txt_include_helpers() {
        let night = resolve_dsp_chain(
            VoiceBase::Male,
            PresetId::Night,
            &PresetOverrides::default(),
            48_000,
            1,
        );
        let bypassed = generate_mic_config(&night, "{123}", &full_vst(), false);
        assert_eq!(bypassed.content, BYPASS_CONTENT);
        assert_eq!(bypassed.sha256_hex, generate_bypass_config().sha256_hex);

        let original = "Preamp: -4 dB\nInclude: peace.txt\n";
        let with_inc = ensure_include_in_config_txt(original, DEFAULT_INCLUDE_REL);
        assert!(with_inc.starts_with(original));
        assert!(with_inc.ends_with("Include: voicebox\\mic.txt\n"));

        // Idempotente (mesmo variando case ou barra)
        let again = ensure_include_in_config_txt(&with_inc, "VOICEBOX/mic.txt");
        assert_eq!(again, with_inc);

        // Remoção cirúrgica preserva regras de fone
        let removed = remove_include_from_config_txt(&with_inc, DEFAULT_INCLUDE_REL);
        assert_eq!(removed, original);

        // Demo de fábrica do Equalizer APO (-6 dB + example.txt) é comentada com segurança
        let factory = "Preamp: -6 dB\nInclude: example.txt\nGraphicEQ: 25 0; 40 0; 63 0; 100 0; 160 0; 250 0; 400 0; 630 0; 1000 0; 1600 0; 2500 0; 4000 0; 6300 0; 10000 0; 16000 0\nInclude: voicebox\\mic.txt\n";
        let cleaned = disable_factory_demo_in_config_txt(factory);
        assert!(cleaned.contains("# [VoiceBox] Preamp: -6 dB"));
        assert!(cleaned.contains("# [VoiceBox] Include: example.txt"));
        assert!(cleaned.contains("Include: voicebox\\mic.txt"));
        assert!(!cleaned.lines().any(|l| l.trim() == "Preamp: -6 dB"));

        // Usuário que já customizou config.txt (sem example.txt) não tem seu Preamp alterado
        let custom = "Preamp: -6 dB\nInclude: peace.txt\n";
        assert_eq!(disable_factory_demo_in_config_txt(custom), custom);
    }

    // === vst_catalog.rs ===

    #[test]
    fn vst_catalog_has_valid_pinned_sha256_and_mappings() {
        assert_eq!(OFFICIAL_VST_ARTIFACTS.len(), 3);
        for artifact in OFFICIAL_VST_ARTIFACTS {
            assert!(
                artifact.download_url.starts_with("https://"),
                "URL não HTTPS em {}",
                artifact.id
            );
            assert_eq!(
                artifact.expected_sha256.len(),
                64,
                "SHA-256 inválido em {}",
                artifact.id
            );
            assert!(
                artifact
                    .expected_sha256
                    .chars()
                    .all(|c| c.is_ascii_hexdigit()),
                "SHA-256 não hexadecimal em {}",
                artifact.id
            );
            assert!(!artifact.files.is_empty());
        }

        assert!(verify_sha256(
            b"voicebox",
            &sha256_hex(b"voicebox").to_ascii_uppercase()
        ));
        assert!(!verify_sha256(b"voicebox-tampered", &sha256_hex(b"voicebox")));
    }

    #[test]
    fn vst_catalog_detects_missing_and_installed_artifacts() {
        let dir = std::env::temp_dir().join(format!(
            "voicebox_vst_catalog_test_{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        assert_eq!(missing_artifacts(&dir).len(), OFFICIAL_VST_ARTIFACTS.len());

        let loudmax = OFFICIAL_VST_ARTIFACTS
            .iter()
            .find(|a| a.id == "loudmax")
            .unwrap();
        assert!(!artifact_is_installed(&dir, loudmax));

        fs::write(dir.join("LoudMax64.dll"), b"stub").unwrap();
        assert!(artifact_is_installed(&dir, loudmax));
        assert_eq!(missing_artifacts(&dir).len(), OFFICIAL_VST_ARTIFACTS.len() - 1);

        let _ = fs::remove_dir_all(&dir);
    }
}
