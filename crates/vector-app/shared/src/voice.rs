use cpal::traits::{DeviceTrait, StreamTrait};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};

use crate::audio;
use crate::audio_engine::{AudioEngine, AudioLoadResult};

pub(crate) static RECORDER: OnceLock<AudioRecorder> = OnceLock::new();

/// Trim leading and trailing silence from i16 audio samples.
/// Uses adaptive RMS threshold based on the recording's noise floor
/// with a 250ms padding buffer to avoid clipping trailing speech.
fn trim_silence_i16(samples: &[i16], sample_rate: u32) -> Vec<i16> {
    if samples.is_empty() {
        return Vec::new();
    }

    let chunk_size = (sample_rate as usize * 20) / 1000; // 20ms windows
    let pad_samples = (sample_rate as usize * 250) / 1000; // 250ms padding

    let rms = |chunk: &[i16]| -> f64 {
        let sum: f64 = chunk.iter().map(|&s| (s as f64) * (s as f64)).sum();
        (sum / chunk.len() as f64).sqrt()
    };

    // Single pass: compute RMS for every chunk, reuse for threshold + scanning
    let chunk_rms_vals: Vec<f64> = samples.chunks(chunk_size).map(rms).collect();

    // Adaptive threshold from the quietest 10% of chunks (noise floor)
    let mut sorted = chunk_rms_vals.clone();
    sorted.sort_unstable_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let bottom_10 = std::cmp::max(1, sorted.len() / 10);
    let noise_floor: f64 = sorted[..bottom_10].iter().sum::<f64>() / bottom_10 as f64;
    let threshold = (noise_floor * 3.0).clamp(80.0, 400.0);

    // Scan from the start to find first non-silent chunk
    let start_chunk = chunk_rms_vals.iter().position(|&v| v > threshold).unwrap_or(chunk_rms_vals.len());
    let start = start_chunk * chunk_size;

    // Scan from the end to find last non-silent chunk
    let end_chunk = chunk_rms_vals.iter().rposition(|&v| v > threshold).map(|i| i + 1).unwrap_or(0);
    let end = std::cmp::min(end_chunk * chunk_size, samples.len());

    // Apply padding (don't clip into speech)
    let start = start.saturating_sub(pad_samples);
    let end = std::cmp::min(end + pad_samples, samples.len());

    // Safety: don't produce empty output from a non-empty input
    if start >= end {
        return samples.to_vec();
    }

    let trimmed = &samples[start..end];
    let original_ms = samples.len() * 1000 / sample_rate as usize;
    let trimmed_ms = trimmed.len() * 1000 / sample_rate as usize;
    if original_ms != trimmed_ms {
        println!("[Voice] Trimmed silence: {}ms -> {}ms (removed {}ms)", original_ms, trimmed_ms, original_ms - trimmed_ms);
    }

    trimmed.to_vec()
}

// Opus's own rate: the recording is fullband, and nothing resamples again on encode.
const TARGET_SAMPLE_RATE: u32 = 48000;
/// Voice messages: VBR, so silence is nearly free and speech gets the room.
const OPUS_KBPS: i32 = 40;
const OPUS_FRAME: usize = 960;

/// Stashed recording data for send_recording command
pub struct PendingRecording {
    pub samples: Vec<i16>,   // i16 samples for WAV encoding on send
    pub source_id: u32,      // engine source ID for preview playback
}

impl PendingRecording {
    /// The recording as an Ogg Opus file.
    pub fn encode_opus(&self) -> Result<Vec<u8>, String> {
        encode_opus(&self.samples)
    }
}

fn encode_opus(samples: &[i16]) -> Result<Vec<u8>, String> {
    let mut enc = opus::Encoder::new(TARGET_SAMPLE_RATE, opus::Channels::Mono, opus::Application::Audio)
        .map_err(|e| format!("opus encoder: {e}"))?;
    enc.set_bitrate(opus::Bitrate::Bits(OPUS_KBPS * 1000)).map_err(|e| e.to_string())?;
    enc.set_vbr(true).map_err(|e| e.to_string())?;
    let pre_skip = enc.get_lookahead().map_err(|e| e.to_string())?.clamp(0, u16::MAX as i32) as u16;
    let mut packets = Vec::with_capacity(samples.len() / OPUS_FRAME + 2);
    let mut buf = [0u8; 1500];
    let mut frame = [0i16; OPUS_FRAME];
    // The lead-in flushes the encoder's delay, so the last real samples are not cut short.
    let tail = pre_skip as usize;
    let mut at = 0;
    while at < samples.len() + tail {
        let end = (at + OPUS_FRAME).min(samples.len());
        frame.fill(0);
        if at < end {
            frame[..end - at].copy_from_slice(&samples[at..end]);
        }
        let n = enc.encode(&frame, &mut buf).map_err(|e| format!("opus encode: {e}"))?;
        packets.push(buf[..n].to_vec());
        at += OPUS_FRAME;
    }
    Ok(crate::ogg_opus::mux(&packets, TARGET_SAMPLE_RATE, OPUS_FRAME, pre_skip, samples.len()))
}

/// 16-bit mono PCM in a canonical 44-byte RIFF/WAVE header.
fn encode_wav_mono16(samples: &[i16], sample_rate: u32) -> Result<Vec<u8>, String> {
    let data_len = u32::try_from(samples.len() * 2)
        .ok()
        .filter(|&n| n <= u32::MAX - 36)
        .ok_or("recording too long for WAV")?;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // channels
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&(sample_rate * 2).to_le_bytes()); // byte rate
    out.extend_from_slice(&2u16.to_le_bytes()); // block align
    out.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    out.resize(44 + data_len as usize, 0);
    for (dst, s) in out[44..].chunks_exact_mut(2).zip(samples) {
        dst.copy_from_slice(&s.to_le_bytes());
    }
    Ok(out)
}

pub struct AudioRecorder {
    recording: Arc<AtomicBool>,
    samples: Arc<Mutex<Vec<i16>>>,
    device_sample_rate: Arc<Mutex<u32>>,
    stop_tx: Arc<Mutex<Option<mpsc::Sender<()>>>>,
    pending: Mutex<Option<PendingRecording>>,
}

impl AudioRecorder {
    pub fn global() -> &'static AudioRecorder {
        RECORDER.get_or_init(AudioRecorder::new)
    }

    fn new() -> Self {
        AudioRecorder {
            recording: Arc::new(AtomicBool::new(false)),
            samples: Arc::new(Mutex::new(Vec::new())),
            device_sample_rate: Arc::new(Mutex::new(48000)),
            stop_tx: Arc::new(Mutex::new(None)),
            pending: Mutex::new(None),
        }
    }

    pub fn start(&self) -> Result<(), String> {
        if self.recording.load(Ordering::SeqCst) {
            return Ok(());
        }

        let (tx, rx) = mpsc::channel();
        *self.stop_tx.lock().unwrap() = Some(tx);

        // cpal's AAudio host reads device params through `ndk_context`, which
        // panics unregistered (service-only process, or pre-registration) — and a
        // panic here can abort. Refuse with an error instead.
        #[cfg(target_os = "android")]
        if !crate::android::utils::context_registered() {
            return Err("Audio unavailable: Android context not registered".to_string());
        }

        // Every stream this recording opens converts to the FIRST device's rate, so a
        // microphone swap mid-note appends at the same rate instead of ending it.
        let base_rate = {
            let device = crate::audio_devices::resolve_input().ok_or("No input device found")?;
            device.default_input_config().map_err(|e| e.to_string())?.sample_rate().0
        };
        *self.device_sample_rate.lock().unwrap() = base_rate;

        let samples = Arc::clone(&self.samples);
        let recording = Arc::clone(&self.recording);
        self.recording.store(true, Ordering::SeqCst);

        let recording_flag = Arc::clone(&self.recording);
        std::thread::spawn(move || {
            let dead = Arc::new(AtomicBool::new(false));
            let open = |samples: &Arc<Mutex<Vec<i16>>>, recording: &Arc<AtomicBool>, dead: &Arc<AtomicBool>| -> Result<cpal::Stream, String> {
                let device = crate::audio_devices::resolve_input().ok_or("No input device found")?;
                let supported = device.default_input_config().map_err(|e| e.to_string())?;
                let rate = supported.sample_rate().0;
                let config: cpal::StreamConfig = supported.into();
                let channels = config.channels.max(1) as usize;
                let samples = Arc::clone(samples);
                let recording = Arc::clone(recording);
                let dead = Arc::clone(dead);
                let mut resampler = (rate != base_rate).then(|| crate::calls::resample::Resampler::new(rate, base_rate));
                let mut declick = crate::calls::declick::Declicker::new(base_rate);
                let mut mono: Vec<f32> = Vec::new();
                let mut out: Vec<f32> = Vec::new();
                let mut pcm: Vec<i16> = Vec::new();
                let stream = device
                    .build_input_stream(
                        &config,
                        move |data: &[f32], _: &_| {
                            if !recording.load(Ordering::SeqCst) {
                                return;
                            }
                            mono.clear();
                            mono.extend(data.chunks(channels).map(|c| c.iter().sum::<f32>() / channels as f32));
                            let block: &[f32] = match resampler.as_mut() {
                                Some(r) => { out.clear(); r.process(&mono, &mut out); &out }
                                None => &mono,
                            };
                            pcm.clear();
                            pcm.extend(block.iter().map(|s| (s.clamp(-1.0, 1.0) * 32767.0) as i16));
                            declick.process(&mut pcm);
                            if let Ok(mut guard) = samples.lock() {
                                guard.extend_from_slice(&pcm);
                            }
                        },
                        move |err| {
                            eprintln!("[Voice] input stream error: {err}");
                            dead.store(true, Ordering::SeqCst);
                        },
                        None,
                    )
                    .map_err(|e| format!("Failed to build input stream: {e}"))?;
                stream.play().map_err(|e| format!("Failed to start audio stream: {e}"))?;
                AudioEngine::input_opened();
                Ok(stream)
            };

            let mut stream = match open(&samples, &recording, &dead) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("[Voice] {e}");
                    recording_flag.store(false, Ordering::SeqCst);
                    return;
                }
            };
            let mut generation = AudioEngine::input_generation();
            loop {
                match rx.recv_timeout(std::time::Duration::from_millis(250)) {
                    Ok(()) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                }
                let gen = AudioEngine::input_generation();
                if dead.swap(false, Ordering::SeqCst) || gen != generation {
                    // The microphone changed or vanished: carry on with whichever is current.
                    generation = gen;
                    drop(stream);
                    let mut reopened = None;
                    for _ in 0..8 {
                        match open(&samples, &recording, &dead) {
                            Ok(s) => { reopened = Some(s); break; }
                            Err(_) => std::thread::sleep(std::time::Duration::from_millis(250)),
                        }
                    }
                    match reopened {
                        Some(s) => { stream = s; println!("[Voice] Recording moved to the current microphone"); }
                        None => {
                            eprintln!("[Voice] No microphone came back; keeping what was recorded");
                            recording_flag.store(false, Ordering::SeqCst);
                            return;
                        }
                    }
                }
            }
        });

        Ok(())
    }

    /// Cancel any in-progress recording, discarding the buffer. No-op if
    /// not recording. Used by `reset_session()` so a voice note in flight
    /// for account A doesn't bleed into account B's session.
    ///
    /// Also clears the `pending` slot — a recording that was *stopped*
    /// (and stashed for the user to send) survives the in-flight check
    /// otherwise, surfacing in account B's compose box after a swap.
    pub fn cancel(&self) {
        if self.recording.load(Ordering::SeqCst) {
            if let Some(tx) = self.stop_tx.lock().unwrap().take() {
                let _ = tx.send(());
            }
            self.recording.store(false, Ordering::SeqCst);
            if let Ok(mut samples) = self.samples.lock() {
                samples.clear();
            }
        }
        // Always clear pending — independent of whether we're currently
        // recording. A stopped-but-not-sent recording for account A must
        // not appear in account B.
        if let Ok(mut p) = self.pending.lock() {
            *p = None;
        }
    }

    /// Stop recording and load the result into the audio engine for preview.
    /// Returns AudioLoadResult with source ID and precomputed waveform.
    pub fn stop(&self) -> Result<AudioLoadResult, String> {
        if let Some(tx) = self.stop_tx.lock().unwrap().take() {
            let _ = tx.send(());
        }

        self.recording.store(false, Ordering::SeqCst);

        let resampled_samples = {
            let samples = self.samples.lock().map_err(|_| "Failed to get samples")?;

            if samples.is_empty() {
                return Err("No audio data recorded".to_string());
            }

            let device_sample_rate = *self.device_sample_rate.lock().unwrap();
            let resampled_samples = audio::resample_mono_i16(&samples, device_sample_rate, TARGET_SAMPLE_RATE)?;
            trim_silence_i16(&resampled_samples, TARGET_SAMPLE_RATE)
        };

        self.samples.lock().unwrap().clear();

        // Convert i16 samples to f32 for engine
        let f32_samples: Vec<f32> = resampled_samples.iter()
            .map(|&s| s as f32 / 32767.0)
            .collect();

        // Add to engine as paused source + precompute FFT waveform
        let result = AudioEngine::get()?.load_from_samples(f32_samples, TARGET_SAMPLE_RATE)?;

        // Stash i16 samples for WAV encoding on send
        *self.pending.lock().unwrap() = Some(PendingRecording {
            samples: resampled_samples,
            source_id: result.id,
        });

        Ok(result)
    }

    /// The pending recording as Whisper reads it, 16 kHz mono; it stays pending to be sent.
    #[cfg(feature = "whisper")]
    pub fn pending_for_whisper(&self) -> Result<Vec<f32>, String> {
        let samples = self.pending.lock().unwrap().as_ref().map(|p| p.samples.clone()).ok_or("No pending recording")?;
        let resampled = audio::resample_mono_i16(&samples, TARGET_SAMPLE_RATE, 16000)?;
        Ok(resampled.iter().map(|&s| s as f32 / 32768.0).collect())
    }

    /// Take the pending recording (consumes it). Used by send_recording command.
    pub fn take_pending(&self) -> Option<PendingRecording> {
        self.pending.lock().unwrap().take()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_is_a_canonical_16_bit_mono_file() {
        let wav = encode_wav_mono16(&[1, -2, i16::MAX], 22000).unwrap();
        assert_eq!(
            wav[..44],
            *b"RIFF\x2a\0\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0\xf0\x55\0\0\xe0\xab\0\0\x02\0\x10\0data\x06\0\0\0"
        );
        assert_eq!(wav[44..], [1, 0, 0xFE, 0xFF, 0xFF, 0x7F]);
    }
}
