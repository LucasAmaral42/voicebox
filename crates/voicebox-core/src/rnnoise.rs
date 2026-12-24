use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use thiserror::Error;

const JUCE_XML_MAGIC: &[u8; 4] = b"VC2!";

#[derive(Debug, Error, PartialEq, Eq)]
pub enum RnnoiseError {
    #[error("base64 inválido no ChunkData do RNNoise: {0}")]
    InvalidBase64(String),
    #[error("cabeçalho JUCE VC2! ausente ou truncado")]
    InvalidHeader,
    #[error("tamanho XML ({declared}) incompatível com buffer ({available})")]
    LengthMismatch { declared: usize, available: usize },
    #[error("terminador NUL ausente após payload XML")]
    MissingNullTerminator,
    #[error("payload XML não é UTF-8 válido: {0}")]
    InvalidUtf8(String),
}

/// Codifica parâmetros do plugin `werman/noise-suppression-for-voice` no formato
/// binário determinístico `copyXmlToBinary` do JUCE (`VC2!` + len LE + XML + `\0`).
pub fn encode_rnnoise_chunk(
    vad_threshold: f32,
    vad_grace_period_ms: f32,
    vad_retroactive_grace_ms: f32,
) -> String {
    let xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?> <RNNoise><PARAM id=\"vad_grace_period\" value=\"{vad_grace_period_ms:.1}\"/><PARAM id=\"vad_retroactive_grace_period\" value=\"{vad_retroactive_grace_ms:.1}\"/><PARAM id=\"vad_threshold\" value=\"{vad_threshold:.1}\"/></RNNoise>"
    );

    let xml_bytes = xml.as_bytes();
    let mut buf = Vec::with_capacity(4 + 4 + xml_bytes.len() + 1);
    buf.extend_from_slice(JUCE_XML_MAGIC);
    buf.extend_from_slice(&(xml_bytes.len() as u32).to_le_bytes());
    buf.extend_from_slice(xml_bytes);
    buf.push(0u8);

    STANDARD.encode(buf)
}

/// Decodifica e valida um `ChunkData` JUCE `VC2!` gerado para o RNNoise.
pub fn decode_rnnoise_chunk(b64: &str) -> Result<String, RnnoiseError> {
    let bytes = STANDARD
        .decode(b64)
        .map_err(|e| RnnoiseError::InvalidBase64(e.to_string()))?;

    if bytes.len() < 9 || &bytes[0..4] != JUCE_XML_MAGIC {
        return Err(RnnoiseError::InvalidHeader);
    }

    let len_bytes: [u8; 4] = bytes[4..8]
        .try_into()
        .map_err(|_| RnnoiseError::InvalidHeader)?;
    let declared = u32::from_le_bytes(len_bytes) as usize;
    let payload_end = 8 + declared;

    if bytes.len() != payload_end + 1 {
        return Err(RnnoiseError::LengthMismatch {
            declared,
            available: bytes.len().saturating_sub(8),
        });
    }

    if bytes[payload_end] != 0 {
        return Err(RnnoiseError::MissingNullTerminator);
    }

    let xml = std::str::from_utf8(&bytes[8..payload_end])
        .map_err(|e| RnnoiseError::InvalidUtf8(e.to_string()))?;

    Ok(xml.to_string())
}
