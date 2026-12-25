use std::fmt::Write as _;
use std::path::PathBuf;

use sha2::{Digest, Sha256};

use crate::presets::{EqFilterType, ReaCompParams, ReaGateParams, ResolvedDspChain};
use crate::rnnoise::encode_rnnoise_chunk;
use crate::state::{PresetId, VoiceBase};

pub const BYPASS_CONTENT: &str = "# VoiceBox — processamento desativado (Bypass)\n";
pub const DEFAULT_INCLUDE_REL: &str = r"voicebox\mic.txt";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VstAvailability {
    pub vst_dir: PathBuf,
    pub rnnoise_mono: bool,
    pub rnnoise_stereo: bool,
    pub reagate: bool,
    pub reacomp: bool,
    pub limiter_dll: Option<String>,
    pub limiter_chunk_b64: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeneratedConfig {
    pub content: String,
    pub sha256_hex: String,
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut out = String::with_capacity(digest.len() * 2);
    for b in digest {
        let _ = write!(out, "{b:02x}");
    }
    out
}

pub fn generate_bypass_config() -> GeneratedConfig {
    let content = BYPASS_CONTENT.to_string();
    let sha256_hex = sha256_hex(content.as_bytes());
    GeneratedConfig {
        content,
        sha256_hex,
    }
}

pub fn generate_mic_config(
    chain: &ResolvedDspChain,
    device_guid: &str,
    vst: &VstAvailability,
    enabled: bool,
) -> GeneratedConfig {
    if !enabled {
        return generate_bypass_config();
    }

    let guid = normalize_guid(device_guid);
    let voice_label = match chain.voice_base {
        VoiceBase::Male => "Masculina",
        VoiceBase::Female => "Feminina",
    };
    let preset_label = match chain.preset {
        PresetId::BlueVoice => "Blue VO!CE",
        PresetId::Clean => "Limpo",
        PresetId::Broadcast => "Broadcast",
        PresetId::Clarity => "Clareza",
        PresetId::Night => "Noite",
    };

    let mut out = String::with_capacity(1024);
    let _ = writeln!(
        out,
        "# Gerado automaticamente pelo VoiceBox — não editar manualmente"
    );
    let _ = writeln!(
        out,
        "# Base Vocal: {voice_label} | Preset: {preset_label} | {} Hz | {} ch",
        chain.sample_rate_hz, chain.channels
    );
    let _ = writeln!(out, "Device: {guid}");
    let _ = writeln!(out, "Stage: capture");
    out.push('\n');

    // 1. High-Pass nativo (0 ms — limpa graves antes de VAD e Gate)
    let _ = writeln!(
        out,
        "# 1. High-Pass nativo (0 ms — limpa graves antes de VAD e Gate)"
    );
    let _ = writeln!(out, "Filter: ON HP Fc {:.0} Hz", chain.hpf_hz);
    out.push('\n');

    // 2. RNNoise (somente se 48 kHz + Redução de Ruído == Forte + DLL disponível)
    let _ = writeln!(
        out,
        "# 2. RNNoise (opcional — exige 48000 Hz e Redução de Ruído = Forte)"
    );
    if let Some(rn) = chain.rnnoise {
        let dll_name = if rn.stereo && vst.rnnoise_stereo {
            Some("rnnoise_stereo.dll")
        } else if !rn.stereo && vst.rnnoise_mono {
            Some("rnnoise_mono.dll")
        } else {
            None
        };

        if let Some(name) = dll_name {
            let chunk = encode_rnnoise_chunk(
                rn.vad_threshold,
                rn.vad_grace_period_ms,
                rn.vad_retroactive_grace_ms,
            );
            let path = join_dll_path(&vst.vst_dir, name);
            let _ = writeln!(
                out,
                "VSTPlugin: Library \"{path}\" ChunkData \"{chunk}\""
            );
        }
    }
    out.push('\n');

    // 3. Noise Gate (opera sobre sinal ainda não amplificado)
    let _ = writeln!(
        out,
        "# 3. Noise Gate (opera sobre sinal ainda não amplificado)"
    );
    if vst.reagate {
        let path = join_dll_path(&vst.vst_dir, "reagate-standalone.dll");
        let _ = writeln!(
            out,
            "# TODO(Fase 1B): calibrar curva exata via sonda VST2"
        );
        let _ = writeln!(out, "{}", format_reagate_line(&path, &chain.gate));
    }
    out.push('\n');

    // 4. EQ Paramétrico nativo (0 ms — bandas >= 0.45 * sr já omitidas)
    let _ = writeln!(
        out,
        "# 4. EQ Paramétrico nativo (0 ms — bandas >= 0.45 * sample_rate omitidas)"
    );
    for band in &chain.eq_bands {
        match band.filter_type {
            EqFilterType::Peak => {
                let _ = writeln!(
                    out,
                    "Filter: ON PK Fc {:.0} Hz Gain {:.1} dB Q {:.2}",
                    band.fc_hz, band.gain_db, band.q
                );
            }
            EqFilterType::HighShelf => {
                let _ = writeln!(
                    out,
                    "Filter: ON HS Fc {:.0} Hz Gain {:.1} dB Q {:.2}",
                    band.fc_hz, band.gain_db, band.q
                );
            }
        }
    }
    out.push('\n');

    // 5. Compressor + Makeup Gain pós-compressor (traz a voz pra frente sem esmagar o detector)
    let _ = writeln!(out, "# 5. Compressor + Makeup Gain pós-compressor");
    if chain.preamp_db.abs() >= 0.05 {
        let _ = writeln!(out, "Preamp: {:.1} dB", chain.preamp_db);
    }
    if vst.reacomp {
        let path = join_dll_path(&vst.vst_dir, "reacomp-standalone.dll");
        let _ = writeln!(out, "{}", format_reacomp_line(&path, &chain.comp));
        if chain.comp.makeup_db.abs() >= 0.05 {
            let _ = writeln!(out, "Preamp: {:.1} dB", chain.comp.makeup_db);
        }
    }
    out.push('\n');

    // 6. Brickwall Limiter (LoudMax64 calibrado empiricamente — teto ISP seguro)
    let _ = writeln!(out, "# 6. Brickwall Limiter");
    if let Some(dll) = &vst.limiter_dll {
        let path = join_dll_path(&vst.vst_dir, dll);
        if let Some(chunk) = &vst.limiter_chunk_b64 {
            let _ = writeln!(
                out,
                "VSTPlugin: Library \"{path}\" ChunkData \"{chunk}\""
            );
        } else {
            let _ = writeln!(
                out,
                "{}",
                format_loudmax_line(&path, chain.limiter_ceiling_db)
            );
        }
    }
    out.push('\n');

    // Reset completo obrigatório para jamais vazar estado de captura para fones / THX
    let _ = writeln!(
        out,
        "# Restaura escopo COMPLETO para jamais afetar fones / THX / regras subsequentes"
    );
    let _ = writeln!(out, "Device: all");
    let _ = writeln!(out, "Stage: post-mix capture");
    let _ = writeln!(out, "Channel: all");

    let sha256_hex = sha256_hex(out.as_bytes());
    GeneratedConfig {
        content: out,
        sha256_hex,
    }
}

/// Comenta as 3 linhas de demonstração de fábrica do Equalizer APO (`Preamp: -6 dB`,
/// `Include: example.txt` e o `GraphicEQ:` zerado de 15 bandas) **somente** quando
/// `Include: example.txt` ainda está ativo no `config.txt`.
///
/// Isso evita que uma instalação limpa do Equalizer APO aplique `-6 dB` globais no microfone,
/// sem tocar em configurações personalizadas de quem já editou o `config.txt`.
pub fn disable_factory_demo_in_config_txt(existing: &str) -> String {
    let has_factory_example = existing.lines().any(|line| {
        parse_include_target(line)
            .map(|t| t == "example.txt")
            .unwrap_or(false)
    });

    if !has_factory_example {
        return existing.to_string();
    }

    const FACTORY_GRAPHIC_EQ: &str = "GraphicEQ: 25 0; 40 0; 63 0; 100 0; 160 0; 250 0; 400 0; 630 0; 1000 0; 1600 0; 2500 0; 4000 0; 6300 0; 10000 0; 16000 0";

    let mut out = String::with_capacity(existing.len() + 64);
    for line in existing.lines() {
        let trimmed = line.trim();
        let is_factory_line = trimmed.eq_ignore_ascii_case("Preamp: -6 dB")
            || parse_include_target(line)
                .map(|t| t == "example.txt")
                .unwrap_or(false)
            || trimmed.eq_ignore_ascii_case(FACTORY_GRAPHIC_EQ);

        if is_factory_line {
            let _ = writeln!(out, "# [VoiceBox] {trimmed}");
        } else {
            let _ = writeln!(out, "{line}");
        }
    }
    out
}

/// Adiciona `Include: <include_rel>` **ao final** do `config.txt` caso ainda não exista
/// (case-insensitive, ignorando espaços extras). Preserva o restante do arquivo intacto.
pub fn ensure_include_in_config_txt(existing: &str, include_rel: &str) -> String {
    let target_norm = include_rel.trim().replace('/', "\\").to_ascii_lowercase();
    let already_present = existing.lines().any(|line| {
        parse_include_target(line)
            .map(|t| t == target_norm)
            .unwrap_or(false)
    });

    if already_present {
        return existing.to_string();
    }

    let mut result = existing.to_string();
    if !result.is_empty() && !result.ends_with('\n') {
        result.push('\n');
    }
    let _ = writeln!(result, "Include: {}", include_rel.trim());
    result
}

/// Remove somente a linha `Include: <include_rel>` do `config.txt`, preservando todo o restante.
pub fn remove_include_from_config_txt(existing: &str, include_rel: &str) -> String {
    let target_norm = include_rel.trim().replace('/', "\\").to_ascii_lowercase();
    let mut kept = Vec::new();
    for line in existing.lines() {
        let is_target = parse_include_target(line)
            .map(|t| t == target_norm)
            .unwrap_or(false);
        if !is_target {
            kept.push(line);
        }
    }

    let mut out = kept.join("\n");
    if !out.is_empty() {
        out.push('\n');
    }
    out
}

fn parse_include_target(line: &str) -> Option<String> {
    let trimmed = line.trim();
    let (prefix, rest) = trimmed.split_once(':')?;
    if !prefix.trim().eq_ignore_ascii_case("include") {
        return None;
    }
    Some(rest.trim().replace('/', "\\").to_ascii_lowercase())
}

fn normalize_guid(guid: &str) -> String {
    let trimmed = guid.trim();
    if trimmed.starts_with('{') && trimmed.ends_with('}') {
        trimmed.to_string()
    } else {
        let inner = trimmed.trim_matches('{').trim_matches('}');
        format!("{{{inner}}}")
    }
}

fn join_dll_path(dir: &std::path::Path, dll_name: &str) -> String {
    let joined = dir.join(dll_name);
    joined.to_string_lossy().replace('/', "\\")
}

/// Mapeamento aproximado de dB -> ganho linear `0..1` (TODO Fase 1B: calibrar curva real do ReaGate).
fn db_to_linear_clamped(db: f32) -> f32 {
    10.0_f32.powf(db / 20.0).clamp(0.0, 1.0)
}

fn ms_to_norm(ms: f32, max_ms: f32) -> f32 {
    (ms / max_ms).clamp(0.0, 1.0)
}

fn format_reagate_line(dll_path: &str, gate: &ReaGateParams) -> String {
    // Calibrado empiricamente via VST2 effGetParamDisplay em reagate-standalone.dll:
    // Thresh = 10^(dB/20), Attack = ms/500, Release = ms/5000, Pre-open = ms/250, Hold = ms/1000.
    let thresh = db_to_linear_clamped(gate.thresh_db);
    let hold = ms_to_norm(gate.hold_ms, 1000.0);
    let hipass = (gate.hipass_hz / 20_000.0).clamp(0.0, 1.0);
    let pre_open = ms_to_norm(gate.pre_open_ms, 250.0);
    let attack = ms_to_norm(gate.attack_ms, 500.0);
    let release = ms_to_norm(gate.release_ms, 5000.0);
    let hysteresis = db_to_linear_clamped(gate.hysteresis_db);
    let rms = ms_to_norm(gate.rms_ms, 1000.0);

    format!(
        "VSTPlugin: Library \"{dll_path}\" SignIn 0 Thresh {thresh:.6} Hold {hold:.6} Hipass {hipass:.6} Pre-open {pre_open:.6} Attack {attack:.6} Release {release:.6} Lowpass 1 AudIn 0 Dry 3.16228e-8 Wet 1 Noise 3.16228e-8 Hystrsis {hysteresis:.6} PreviewF 0 \"RMS size\" {rms:.6} Usemidi 0 MidiNote 0.543307 MidiChan 0 InvrtWet 0"
    )
}

fn format_reacomp_line(dll_path: &str, comp: &ReaCompParams) -> String {
    // Calibrado empiricamente via VST2 effGetParamDisplay em reacomp-standalone.dll:
    // Thresh = 10^(dB/20), Ratio = (ratio - 1) / 100 (0.03 = 4.0:1), Attack = ms/500,
    // Release = ms/5000, Knee = dB/24, RMS = ms/1000, Wet = 1.0 (0 dB unity).
    let thresh = db_to_linear_clamped(comp.threshold_db);
    let ratio = ((comp.ratio - 1.0) / 100.0).clamp(0.0, 1.0);
    let attack = ms_to_norm(comp.attack_ms, 500.0);
    let release = ms_to_norm(comp.release_ms, 5000.0);
    let knee = (comp.knee_db / 24.0).clamp(0.0, 1.0);
    let rms = ms_to_norm(comp.rms_ms, 1000.0);
    format!(
        "VSTPlugin: Library \"{dll_path}\" Thresh {thresh:.6} Ratio {ratio:.6} Attack {attack:.6} Release {release:.6} Knee {knee:.6} \"RMS size\" {rms:.6} Dry 3.16228e-8 Wet 1.000000 AutoMkUp 0"
    )
}

fn format_loudmax_line(dll_path: &str, ceiling_db: f32) -> String {
    // Calibrado empiricamente via VST2 effGetParamDisplay em LoudMax64.dll:
    // Thresh e Output mapeiam -30.0 dB..0.0 dB linearmente em 0.0..1.0; ISP Detection >= 0.5 = ON.
    let norm = ((ceiling_db + 30.0) / 30.0).clamp(0.0, 1.0);
    format!(
        "VSTPlugin: Library \"{dll_path}\" Thresh {norm:.6} Output {norm:.6} \"Fader Link\" 0 \"ISP Detection\" 1"
    )
}
