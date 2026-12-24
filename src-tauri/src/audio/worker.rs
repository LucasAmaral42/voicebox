use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, SampleFormat, Stream, StreamConfig};

use super::{AudioCommand, VuAtomic};

#[derive(Default)]
struct RecordBuffer {
    samples: Vec<f32>,
    sample_rate: u32,
    max_samples: usize,
    recording: bool,
}

/// Thread dedicada que isola `cpal::Stream` (`!Send` no Windows WASAPI).
/// - Captura em **WASAPI Shared Mode** padrão (pós-APO, sem RAW e sem Exclusive).
/// - Dropa o stream imediatamente em `StopMeter` (janela fechada na bandeja).
/// - Reconecta automaticamente com backoff se o headset for desligado (`AUDCLNT_E_DEVICE_INVALIDATED`).
pub fn spawn_audio_worker(vu: Arc<VuAtomic>) -> Sender<AudioCommand> {
    let (tx, rx) = mpsc::channel::<AudioCommand>();

    thread::Builder::new()
        .name("voicebox-audio-worker".into())
        .spawn(move || {
            let mut wanted_meter = false;
            let mut preferred_name: Option<String> = None;
            let mut input_stream: Option<Stream> = None;
            let mut output_stream: Option<Stream> = None;
            let stream_dead = Arc::new(AtomicBool::new(false));
            let record_buf = Arc::new(Mutex::new(RecordBuffer::default()));
            let mut record_started_at: Option<Instant> = None;
            let mut record_max_secs: u8 = 6;
            let mut backoff_ms: u64 = 500;

            loop {
                match rx.recv_timeout(Duration::from_millis(100)) {
                    Ok(AudioCommand::StartMeter { device_name }) => {
                        let name_changed = device_name != preferred_name;
                        preferred_name = device_name;
                        wanted_meter = true;
                        if name_changed {
                            input_stream = None;
                            vu.stream_alive.store(false, Ordering::Relaxed);
                            backoff_ms = 500;
                        }
                    }
                    Ok(AudioCommand::StopMeter) => {
                        wanted_meter = false;
                        input_stream = None;
                        output_stream = None;
                        record_started_at = None;
                        if let Ok(mut buf) = record_buf.lock() {
                            buf.recording = false;
                            buf.samples.clear();
                        }
                        vu.stream_alive.store(false, Ordering::Relaxed);
                        vu.reset();
                    }
                    Ok(AudioCommand::StartRecord { max_seconds }) => {
                        output_stream = None;
                        record_max_secs = max_seconds.clamp(1, 10);
                        wanted_meter = true;
                        if input_stream.is_none() {
                            input_stream = try_open_input_stream(
                                preferred_name.as_deref(),
                                &vu,
                                &stream_dead,
                                &record_buf,
                            );
                            if input_stream.is_some() {
                                vu.stream_alive.store(true, Ordering::Relaxed);
                                backoff_ms = 500;
                            }
                        }
                        if let Ok(mut buf) = record_buf.lock() {
                            let sr = buf.sample_rate.max(48_000);
                            buf.samples.clear();
                            buf.max_samples = sr as usize * record_max_secs as usize;
                            buf.recording = true;
                        }
                        record_started_at = Some(Instant::now());
                    }
                    Ok(AudioCommand::StopTest) => {
                        if let Some(_started) = record_started_at.take() {
                            let snapshot = record_buf.lock().ok().and_then(|mut buf| {
                                buf.recording = false;
                                if buf.samples.len() >= buf.sample_rate as usize / 3 {
                                    Some((buf.samples.clone(), buf.sample_rate))
                                } else {
                                    None
                                }
                            });
                            if let Some((samples, src_sr)) = snapshot {
                                output_stream = try_open_loop_playback(samples, src_sr);
                            }
                        } else {
                            output_stream = None;
                        }
                    }
                    Ok(AudioCommand::Shutdown) | Err(RecvTimeoutError::Disconnected) => {
                        break;
                    }
                    Err(RecvTimeoutError::Timeout) => {}
                }

                // Se a gravação atingiu o tempo máximo, inicia playback em loop automaticamente.
                if let Some(started) = record_started_at {
                    if started.elapsed() >= Duration::from_secs(record_max_secs as u64) {
                        record_started_at = None;
                        let snapshot = record_buf.lock().ok().and_then(|mut buf| {
                            buf.recording = false;
                            if buf.samples.is_empty() {
                                None
                            } else {
                                Some((buf.samples.clone(), buf.sample_rate))
                            }
                        });
                        if let Some((samples, src_sr)) = snapshot {
                            output_stream = try_open_loop_playback(samples, src_sr);
                        }
                    }
                }

                // Recupera stream morto após desconexão do headset.
                if stream_dead.swap(false, Ordering::Relaxed) {
                    input_stream = None;
                    vu.stream_alive.store(false, Ordering::Relaxed);
                    vu.reset();
                }

                if wanted_meter && input_stream.is_none() {
                    if let Some(stream) = try_open_input_stream(
                        preferred_name.as_deref(),
                        &vu,
                        &stream_dead,
                        &record_buf,
                    ) {
                        input_stream = Some(stream);
                        vu.stream_alive.store(true, Ordering::Relaxed);
                        backoff_ms = 500;
                    } else {
                        thread::sleep(Duration::from_millis(backoff_ms));
                        backoff_ms = (backoff_ms * 2).min(2000);
                    }
                }
            }

            drop(input_stream);
            drop(output_stream);
            vu.stream_alive.store(false, Ordering::Relaxed);
            vu.reset();
        })
        .expect("falha ao iniciar thread de áudio");

    tx
}

fn find_input_device(preferred_name: Option<&str>) -> Option<Device> {
    let host = cpal::default_host();
    if let Some(pref) = preferred_name {
        let pref_lower = pref.to_ascii_lowercase();
        if let Ok(devs) = host.input_devices() {
            for dev in devs {
                if let Ok(name) = dev.name() {
                    if name.eq_ignore_ascii_case(pref)
                        || name.to_ascii_lowercase().contains(&pref_lower)
                    {
                        return Some(dev);
                    }
                }
            }
        }
    }
    host.default_input_device()
}

fn try_open_input_stream(
    preferred_name: Option<&str>,
    vu: &Arc<VuAtomic>,
    stream_dead: &Arc<AtomicBool>,
    record_buf: &Arc<Mutex<RecordBuffer>>,
) -> Option<Stream> {
    let device = find_input_device(preferred_name)?;
    let supported = device.default_input_config().ok()?;
    let config: StreamConfig = supported.clone().into();
    let channels = config.channels.max(1) as usize;
    let sample_rate = config.sample_rate.0;

    if let Ok(mut buf) = record_buf.lock() {
        buf.sample_rate = sample_rate;
    }

    let vu_cb = Arc::clone(vu);
    let rec_cb = Arc::clone(record_buf);
    let err_flag = Arc::clone(stream_dead);
    let err_fn = move |_err| {
        err_flag.store(true, Ordering::Relaxed);
    };

    let stream = match supported.sample_format() {
        SampleFormat::F32 => device.build_input_stream(
            &config,
            move |data: &[f32], _| {
                process_input_f32(data, channels, &vu_cb, &rec_cb);
            },
            err_fn,
            None,
        ),
        SampleFormat::I16 => device.build_input_stream(
            &config,
            move |data: &[i16], _| {
                process_input_i16(data, channels, &vu_cb, &rec_cb);
            },
            err_fn,
            None,
        ),
        _ => return None,
    }
    .ok()?;

    stream.play().ok()?;
    Some(stream)
}

fn process_input_f32(
    data: &[f32],
    channels: usize,
    vu: &Arc<VuAtomic>,
    record_buf: &Arc<Mutex<RecordBuffer>>,
) {
    if data.is_empty() {
        return;
    }

    let mut sum_sq = 0.0_f64;
    let mut peak = 0.0_f32;
    let frames = data.len() / channels;

    for frame in data.chunks_exact(channels) {
        let mono = frame.iter().copied().sum::<f32>() / channels as f32;
        let abs = mono.abs();
        if abs > peak {
            peak = abs;
        }
        sum_sq += (mono as f64) * (mono as f64);
    }

    let rms = if frames > 0 {
        (sum_sq / frames as f64).sqrt() as f32
    } else {
        0.0
    };
    let rms_db = 20.0 * rms.max(1e-3).log10();
    let peak_db = 20.0 * peak.max(1e-3).log10();
    vu.store(rms_db.clamp(-60.0, 0.0), peak_db.clamp(-60.0, 0.0), peak_db >= -0.5);

    if let Ok(mut buf) = record_buf.try_lock() {
        if buf.recording && buf.samples.len() < buf.max_samples {
            let remaining = buf.max_samples - buf.samples.len();
            for frame in data.chunks_exact(channels).take(remaining) {
                let mono = frame.iter().copied().sum::<f32>() / channels as f32;
                buf.samples.push(mono);
            }
        }
    }
}

fn process_input_i16(
    data: &[i16],
    channels: usize,
    vu: &Arc<VuAtomic>,
    record_buf: &Arc<Mutex<RecordBuffer>>,
) {
    if data.is_empty() {
        return;
    }

    const SCALE: f32 = 1.0 / 32768.0;
    let mut sum_sq = 0.0_f64;
    let mut peak = 0.0_f32;
    let frames = data.len() / channels;

    for frame in data.chunks_exact(channels) {
        let mono = frame.iter().map(|&s| s as f32 * SCALE).sum::<f32>() / channels as f32;
        let abs = mono.abs();
        if abs > peak {
            peak = abs;
        }
        sum_sq += (mono as f64) * (mono as f64);
    }

    let rms = if frames > 0 {
        (sum_sq / frames as f64).sqrt() as f32
    } else {
        0.0
    };
    let rms_db = 20.0 * rms.max(1e-3).log10();
    let peak_db = 20.0 * peak.max(1e-3).log10();
    vu.store(rms_db.clamp(-60.0, 0.0), peak_db.clamp(-60.0, 0.0), peak_db >= -0.5);

    if let Ok(mut buf) = record_buf.try_lock() {
        if buf.recording && buf.samples.len() < buf.max_samples {
            let remaining = buf.max_samples - buf.samples.len();
            for frame in data.chunks_exact(channels).take(remaining) {
                let mono =
                    frame.iter().map(|&s| s as f32 * SCALE).sum::<f32>() / channels as f32;
                buf.samples.push(mono);
            }
        }
    }
}

/// Reproduz áudio mono gravado em loop, com resample linear e upmix mono -> L/R
/// (zerando canais surround extras em fones 7.1 virtuais como THX Spatial Audio).
fn try_open_loop_playback(mono_samples: Vec<f32>, src_sr: u32) -> Option<Stream> {
    if mono_samples.is_empty() {
        return None;
    }

    let host = cpal::default_host();
    let device = host.default_output_device()?;
    let supported = device.default_output_config().ok()?;
    let config: StreamConfig = supported.clone().into();
    let out_ch = config.channels.max(1) as usize;
    let out_sr = config.sample_rate.0.max(1);

    let resampled = if src_sr == 0 || src_sr == out_sr {
        mono_samples
    } else {
        linear_resample(&mono_samples, src_sr, out_sr)
    };
    let len = resampled.len();
    let mut cursor = 0usize;

    let stream = match supported.sample_format() {
        SampleFormat::F32 => device.build_output_stream(
            &config,
            move |out: &mut [f32], _| {
                for frame in out.chunks_mut(out_ch) {
                    let s = resampled[cursor];
                    cursor = (cursor + 1) % len;
                    for (ch_idx, slot) in frame.iter_mut().enumerate() {
                        *slot = if ch_idx < 2 { s } else { 0.0 };
                    }
                }
            },
            |_err| {},
            None,
        ),
        SampleFormat::I16 => device.build_output_stream(
            &config,
            move |out: &mut [i16], _| {
                for frame in out.chunks_mut(out_ch) {
                    let s = (resampled[cursor].clamp(-1.0, 1.0) * 32767.0) as i16;
                    cursor = (cursor + 1) % len;
                    for (ch_idx, slot) in frame.iter_mut().enumerate() {
                        *slot = if ch_idx < 2 { s } else { 0 };
                    }
                }
            },
            |_err| {},
            None,
        ),
        _ => return None,
    }
    .ok()?;

    stream.play().ok()?;
    Some(stream)
}

fn linear_resample(input: &[f32], src_sr: u32, dst_sr: u32) -> Vec<f32> {
    if input.len() < 2 {
        return input.to_vec();
    }
    let ratio = src_sr as f64 / dst_sr as f64;
    let out_len = ((input.len() as f64) / ratio).round().max(1.0) as usize;
    let mut out = Vec::with_capacity(out_len);
    for i in 0..out_len {
        let pos = i as f64 * ratio;
        let idx = (pos.floor() as usize).min(input.len() - 1);
        let next = (idx + 1).min(input.len() - 1);
        let frac = (pos - idx as f64) as f32;
        out.push(input[idx] * (1.0 - frac) + input[next] * frac);
    }
    out
}
