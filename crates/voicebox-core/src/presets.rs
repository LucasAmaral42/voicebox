use crate::state::{NoiseReduction, PresetId, PresetOverrides, VoiceBase};

pub const RNNOISE_REQUIRED_SAMPLE_RATE_HZ: u32 = 48_000;
/// Fração conservadora da taxa de amostragem para evitar filtros acima do limite de Nyquist.
pub const NYQUIST_SAFE_RATIO: f32 = 0.45;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EqFilterType {
    Peak,
    HighShelf,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EqBand {
    pub filter_type: EqFilterType,
    pub fc_hz: f32,
    pub gain_db: f32,
    pub q: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RnnoiseConfig {
    pub vad_threshold: f32,
    pub vad_grace_period_ms: f32,
    pub vad_retroactive_grace_ms: f32,
    pub stereo: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReaGateParams {
    pub thresh_db: f32,
    pub hold_ms: f32,
    pub attack_ms: f32,
    pub release_ms: f32,
    pub pre_open_ms: f32,
    pub hipass_hz: f32,
    pub hysteresis_db: f32,
    pub rms_ms: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReaCompParams {
    pub threshold_db: f32,
    pub ratio: f32,
    pub attack_ms: f32,
    pub release_ms: f32,
    pub knee_db: f32,
    pub rms_ms: f32,
    pub makeup_db: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedDspChain {
    pub voice_base: VoiceBase,
    pub preset: PresetId,
    pub sample_rate_hz: u32,
    pub channels: u16,
    pub effective_noise_reduction: NoiseReduction,
    pub hpf_hz: f32,
    pub rnnoise: Option<RnnoiseConfig>,
    pub rnnoise_blocked_by_sample_rate: bool,
    pub gate: ReaGateParams,
    pub eq_bands: Vec<EqBand>,
    pub omitted_nyquist_bands: Vec<f32>,
    pub preamp_db: f32,
    pub comp: ReaCompParams,
    pub limiter_ceiling_db: f32,
}

struct PresetSpec {
    default_noise_reduction: NoiseReduction,
    hpf_hz: f32,
    body_gain_db: f32,
    mud_gain_db: f32,
    nasal_gain_db: f32,
    presence_gain_db: f32,
    sibilance_gain_db: f32,
    air_gain_db: f32,
    preamp_db: f32,
    comp: ReaCompParams,
    limiter_ceiling_db: f32,
}

struct VoiceBands {
    body_hz: f32,
    body_q: f32,
    mud_hz: f32,
    mud_q: f32,
    nasal_hz: f32,
    nasal_q: f32,
    presence_hz: f32,
    presence_q: f32,
    sibilance_hz: f32,
    sibilance_q: f32,
    air_hz: f32,
    air_q: f32,
}

fn voice_bands(voice_base: VoiceBase) -> VoiceBands {
    match voice_base {
        VoiceBase::Male => VoiceBands {
            body_hz: 120.0,
            body_q: 0.85,
            mud_hz: 500.0,
            mud_q: 1.10,
            nasal_hz: 1300.0,
            nasal_q: 1.50,
            presence_hz: 3500.0,
            presence_q: 1.20,
            sibilance_hz: 6200.0,
            sibilance_q: 3.00,
            air_hz: 8500.0,
            air_q: 0.71,
        },
        VoiceBase::Female => VoiceBands {
            body_hz: 210.0,
            body_q: 0.95,
            mud_hz: 520.0,
            mud_q: 1.10,
            nasal_hz: 1400.0,
            nasal_q: 1.50,
            presence_hz: 3800.0,
            presence_q: 1.30,
            sibilance_hz: 7500.0,
            sibilance_q: 3.00,
            air_hz: 9500.0,
            air_q: 0.71,
        },
    }
}

fn preset_spec(voice_base: VoiceBase, preset: PresetId) -> PresetSpec {
    match (voice_base, preset) {
        // === Base Voz Masculina (calibrada p/ tirar som de lata/distante de headsets) ===
        (VoiceBase::Male, PresetId::BlueVoice) => PresetSpec {
            // Replicação 1-para-1 do Logitech G HUB "Emissor 1" (G733 Blue VO!CE):
            // HPF 61 Hz (De-Popper) -> RNNoise (-16 dB) -> Gate -35 dB
            // -> Voice EQ exato: 160 Hz +11.5 dB (Q 2.5), 900 Hz -5.0 dB (Q 1.0), 4550 Hz +13.0 dB (Q 1.5)
            // -> De-Esser -3.0 dB @ 6800 Hz -> Compressor (picos) -> Makeup +3.5 dB -> LoudMax -1.0 dB ISP.
            default_noise_reduction: NoiseReduction::Strong,
            hpf_hz: 61.0,
            body_gain_db: 11.5,
            mud_gain_db: -5.0,
            nasal_gain_db: 0.0,
            presence_gain_db: 13.0,
            sibilance_gain_db: -3.0,
            air_gain_db: 0.0,
            preamp_db: 0.0,
            comp: ReaCompParams {
                threshold_db: -16.0,
                ratio: 3.0,
                attack_ms: 4.0,
                release_ms: 120.0,
                knee_db: 4.0,
                rms_ms: 5.0,
                makeup_db: 3.5,
            },
            limiter_ceiling_db: -1.0,
        },
        (VoiceBase::Male, PresetId::Clean) => PresetSpec {
            default_noise_reduction: NoiseReduction::Light,
            hpf_hz: 80.0,
            body_gain_db: 3.5,
            mud_gain_db: -3.5,
            nasal_gain_db: -2.0,
            presence_gain_db: 2.5,
            sibilance_gain_db: -1.5,
            air_gain_db: 3.0,
            preamp_db: 1.0,
            comp: ReaCompParams {
                threshold_db: -20.0,
                ratio: 2.8,
                attack_ms: 10.0,
                release_ms: 100.0,
                knee_db: 6.0,
                rms_ms: 5.0,
                makeup_db: 4.5,
            },
            limiter_ceiling_db: -1.0,
        },
        (VoiceBase::Male, PresetId::Broadcast) => PresetSpec {
            default_noise_reduction: NoiseReduction::Light,
            hpf_hz: 75.0,
            body_gain_db: 6.5,
            mud_gain_db: -5.0,
            nasal_gain_db: -3.0,
            presence_gain_db: 4.0,
            sibilance_gain_db: -2.5,
            air_gain_db: 4.5,
            preamp_db: 2.0,
            comp: ReaCompParams {
                threshold_db: -22.0,
                ratio: 3.8,
                attack_ms: 8.0,
                release_ms: 90.0,
                knee_db: 6.0,
                rms_ms: 5.0,
                makeup_db: 6.5,
            },
            limiter_ceiling_db: -0.5,
        },
        (VoiceBase::Male, PresetId::Clarity) => PresetSpec {
            default_noise_reduction: NoiseReduction::Light,
            hpf_hz: 100.0,
            body_gain_db: 2.5,
            mud_gain_db: -5.0,
            nasal_gain_db: -2.0,
            presence_gain_db: 5.5,
            sibilance_gain_db: -2.0,
            air_gain_db: 5.0,
            preamp_db: 1.5,
            comp: ReaCompParams {
                threshold_db: -20.0,
                ratio: 3.2,
                attack_ms: 6.0,
                release_ms: 85.0,
                knee_db: 5.0,
                rms_ms: 5.0,
                makeup_db: 5.5,
            },
            limiter_ceiling_db: -1.0,
        },
        (VoiceBase::Male, PresetId::Night) => PresetSpec {
            default_noise_reduction: NoiseReduction::Strong,
            hpf_hz: 85.0,
            body_gain_db: 5.0,
            mud_gain_db: -4.5,
            nasal_gain_db: -2.5,
            presence_gain_db: 4.0,
            sibilance_gain_db: -2.0,
            air_gain_db: 3.5,
            preamp_db: 3.5,
            comp: ReaCompParams {
                threshold_db: -26.0,
                ratio: 4.5,
                attack_ms: 6.0,
                release_ms: 120.0,
                knee_db: 6.0,
                rms_ms: 5.0,
                makeup_db: 8.0,
            },
            limiter_ceiling_db: -1.0,
        },

        // === Base Voz Feminina ===
        (VoiceBase::Female, PresetId::BlueVoice) => PresetSpec {
            default_noise_reduction: NoiseReduction::Strong,
            hpf_hz: 80.0,
            body_gain_db: 9.5,
            mud_gain_db: -4.5,
            nasal_gain_db: 0.0,
            presence_gain_db: 11.5,
            sibilance_gain_db: -3.5,
            air_gain_db: 0.0,
            preamp_db: 0.0,
            comp: ReaCompParams {
                threshold_db: -16.0,
                ratio: 2.8,
                attack_ms: 4.0,
                release_ms: 120.0,
                knee_db: 4.0,
                rms_ms: 5.0,
                makeup_db: 3.5,
            },
            limiter_ceiling_db: -1.0,
        },
        (VoiceBase::Female, PresetId::Clean) => PresetSpec {
            default_noise_reduction: NoiseReduction::Light,
            hpf_hz: 105.0,
            body_gain_db: 3.0,
            mud_gain_db: -3.5,
            nasal_gain_db: -2.0,
            presence_gain_db: 2.5,
            sibilance_gain_db: -1.5,
            air_gain_db: 3.5,
            preamp_db: 1.0,
            comp: ReaCompParams {
                threshold_db: -20.0,
                ratio: 2.5,
                attack_ms: 10.0,
                release_ms: 100.0,
                knee_db: 6.0,
                rms_ms: 5.0,
                makeup_db: 4.5,
            },
            limiter_ceiling_db: -1.0,
        },
        (VoiceBase::Female, PresetId::Broadcast) => PresetSpec {
            default_noise_reduction: NoiseReduction::Light,
            hpf_hz: 105.0,
            body_gain_db: 5.5,
            mud_gain_db: -4.5,
            nasal_gain_db: -2.5,
            presence_gain_db: 3.5,
            sibilance_gain_db: -2.5,
            air_gain_db: 4.5,
            preamp_db: 2.0,
            comp: ReaCompParams {
                threshold_db: -22.0,
                ratio: 3.5,
                attack_ms: 8.0,
                release_ms: 95.0,
                knee_db: 6.0,
                rms_ms: 5.0,
                makeup_db: 6.0,
            },
            limiter_ceiling_db: -0.5,
        },
        (VoiceBase::Female, PresetId::Clarity) => PresetSpec {
            default_noise_reduction: NoiseReduction::Light,
            hpf_hz: 125.0,
            body_gain_db: 2.0,
            mud_gain_db: -4.5,
            nasal_gain_db: -2.0,
            presence_gain_db: 5.0,
            sibilance_gain_db: -2.0,
            air_gain_db: 5.0,
            preamp_db: 1.5,
            comp: ReaCompParams {
                threshold_db: -20.0,
                ratio: 3.0,
                attack_ms: 6.0,
                release_ms: 85.0,
                knee_db: 5.0,
                rms_ms: 5.0,
                makeup_db: 5.5,
            },
            limiter_ceiling_db: -1.0,
        },
        (VoiceBase::Female, PresetId::Night) => PresetSpec {
            default_noise_reduction: NoiseReduction::Strong,
            hpf_hz: 115.0,
            body_gain_db: 4.5,
            mud_gain_db: -4.0,
            nasal_gain_db: -2.5,
            presence_gain_db: 3.5,
            sibilance_gain_db: -2.0,
            air_gain_db: 4.0,
            preamp_db: 3.5,
            comp: ReaCompParams {
                threshold_db: -26.0,
                ratio: 4.0,
                attack_ms: 6.0,
                release_ms: 120.0,
                knee_db: 6.0,
                rms_ms: 5.0,
                makeup_db: 7.5,
            },
            limiter_ceiling_db: -1.0,
        },
    }
}

fn gate_for_noise_reduction(level: NoiseReduction) -> ReaGateParams {
    let (thresh_db, hold_ms, release_ms) = match level {
        NoiseReduction::Off => (-56.0, 250.0, 200.0),
        NoiseReduction::Light => (-48.0, 200.0, 150.0),
        NoiseReduction::Strong => (-42.0, 180.0, 120.0),
    };

    ReaGateParams {
        thresh_db,
        hold_ms,
        attack_ms: 5.0,
        release_ms,
        pre_open_ms: 5.0,
        hipass_hz: 90.0,
        hysteresis_db: -4.0,
        rms_ms: 5.0,
    }
}

pub fn resolve_dsp_chain(
    voice_base: VoiceBase,
    preset: PresetId,
    overrides: &PresetOverrides,
    sample_rate_hz: u32,
    channels: u16,
) -> ResolvedDspChain {
    let clamped = overrides.clamped();
    let spec = preset_spec(voice_base, preset);
    let bands = if preset == PresetId::BlueVoice {
        // Frequências e Q exatos do Logitech G HUB "Emissor 1" (print do G733):
        // Baixo 160 Hz (Q 2.5), Méd 900 Hz (Q 1.0), Alto 4550 Hz (Q 1.5) + De-Esser 6800 Hz.
        match voice_base {
            VoiceBase::Male => VoiceBands {
                body_hz: 160.0,
                body_q: 2.50,
                mud_hz: 900.0,
                mud_q: 1.00,
                nasal_hz: 1300.0,
                nasal_q: 1.50,
                presence_hz: 4550.0,
                presence_q: 1.50,
                sibilance_hz: 6800.0,
                sibilance_q: 3.00,
                air_hz: 9500.0,
                air_q: 0.71,
            },
            VoiceBase::Female => VoiceBands {
                body_hz: 210.0,
                body_q: 2.20,
                mud_hz: 900.0,
                mud_q: 1.00,
                nasal_hz: 1400.0,
                nasal_q: 1.50,
                presence_hz: 4550.0,
                presence_q: 1.50,
                sibilance_hz: 7500.0,
                sibilance_q: 3.00,
                air_hz: 10000.0,
                air_q: 0.71,
            },
        }
    } else {
        voice_bands(voice_base)
    };

    let effective_noise_reduction = clamped
        .noise_reduction
        .unwrap_or(spec.default_noise_reduction);

    let (rnnoise, rnnoise_blocked_by_sample_rate) = match effective_noise_reduction {
        NoiseReduction::Strong if sample_rate_hz == RNNOISE_REQUIRED_SAMPLE_RATE_HZ => (
            Some(RnnoiseConfig {
                vad_threshold: if preset == PresetId::BlueVoice { 70.0 } else { 80.0 },
                vad_grace_period_ms: 200.0,
                vad_retroactive_grace_ms: 0.0,
                stereo: channels >= 2,
            }),
            false,
        ),
        NoiseReduction::Strong => (None, true),
        NoiseReduction::Off | NoiseReduction::Light => (None, false),
    };

    let warmth_offset_db = clamped.warmth as f32 * 1.0;
    let presence_offset_db = clamped.clarity as f32 * 0.8;
    let air_offset_db = clamped.clarity as f32 * 0.5;

    let candidates = [
        EqBand {
            filter_type: EqFilterType::Peak,
            fc_hz: bands.body_hz,
            gain_db: spec.body_gain_db + warmth_offset_db,
            q: bands.body_q,
        },
        EqBand {
            filter_type: EqFilterType::Peak,
            fc_hz: bands.mud_hz,
            gain_db: spec.mud_gain_db,
            q: bands.mud_q,
        },
        EqBand {
            filter_type: EqFilterType::Peak,
            fc_hz: bands.nasal_hz,
            gain_db: spec.nasal_gain_db,
            q: bands.nasal_q,
        },
        EqBand {
            filter_type: EqFilterType::Peak,
            fc_hz: bands.presence_hz,
            gain_db: spec.presence_gain_db + presence_offset_db,
            q: bands.presence_q,
        },
        EqBand {
            filter_type: EqFilterType::Peak,
            fc_hz: bands.sibilance_hz,
            gain_db: spec.sibilance_gain_db,
            q: bands.sibilance_q,
        },
        EqBand {
            filter_type: EqFilterType::HighShelf,
            fc_hz: bands.air_hz,
            gain_db: spec.air_gain_db + air_offset_db,
            q: bands.air_q,
        },
    ];

    let max_safe_fc = NYQUIST_SAFE_RATIO * sample_rate_hz as f32;
    let mut eq_bands = Vec::with_capacity(candidates.len());
    let mut omitted_nyquist_bands = Vec::new();

    for band in candidates {
        if band.fc_hz >= max_safe_fc {
            omitted_nyquist_bands.push(band.fc_hz);
        } else if band.gain_db.abs() >= 0.05 {
            eq_bands.push(band);
        }
    }

    let mut gate = gate_for_noise_reduction(effective_noise_reduction);
    if preset == PresetId::BlueVoice && effective_noise_reduction != NoiseReduction::Off {
        // Expansor/Gate do Emissor 1 no Logitech G HUB: -35 dB
        gate.thresh_db = -35.0;
    }

    ResolvedDspChain {
        voice_base,
        preset,
        sample_rate_hz,
        channels,
        effective_noise_reduction,
        hpf_hz: spec.hpf_hz,
        rnnoise,
        rnnoise_blocked_by_sample_rate,
        gate,
        eq_bands,
        omitted_nyquist_bands,
        preamp_db: spec.preamp_db,
        comp: spec.comp,
        limiter_ceiling_db: spec.limiter_ceiling_db,
    }
}
