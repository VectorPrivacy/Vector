//! `transcribe <model> <wav>...`: one tab-separated line per file: name, seconds of audio, best
//! milliseconds, text. The wavs are 16 kHz mono 16-bit.
//!
//! `CTX=acft` cuts the encoder's context to the audio's length, as the app does for ACFT models;
//! `CTX=<n>` fixes it. `THREADS`, `REPS`, `TRANSLATE=1` (into English),
//! `CPU=1` (no GPU), `LANG2` (else detected), `GGML=1`
//! (leave our kernels out), `FLASH=0` (no flash attention), `TIMES=1` (each token's alignment time).

use std::time::Instant;

use whisper_rs::{DtwMode, DtwModelPreset, DtwParameters, FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};

unsafe extern "C" {
    fn ggml_vector_set_kernels(kernels: *const vector_ai::ggml::Kernels);
}

fn env<T: std::str::FromStr>(name: &str) -> Option<T> {
    std::env::var(name).ok().and_then(|v| v.parse().ok())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if std::env::var_os("GGML").is_none()
        && let Some(kernels) = vector_ai::ggml::kernels()
    {
        // SAFETY: the table is static and laid out as the patch declares it.
        unsafe { ggml_vector_set_kernels(kernels) };
    }
    let mut context = WhisperContextParameters::default();
    // As the app loads it: flash attention, with token times from the alignment heads.
    let name = args[0].rsplit('/').next().unwrap_or(&args[0]).to_owned();
    let heads = [("tiny", DtwModelPreset::Tiny), ("base", DtwModelPreset::Base), ("small", DtwModelPreset::Small), ("medium", DtwModelPreset::Medium)]
        .into_iter()
        .find(|(size, _)| name.contains(size))
        .map(|(_, preset)| preset);
    context.flash_attn(env::<u8>("FLASH") != Some(0));
    let timed = heads.is_some();
    if let Some(model_preset) = heads {
        context.dtw_parameters(DtwParameters { mode: DtwMode::ModelPreset { model_preset }, ..Default::default() });
    }
    context.use_gpu(env::<u8>("CPU") != Some(1));
    let start = Instant::now();
    let model = WhisperContext::new_with_params(&args[0], context).unwrap();
    eprintln!("load {:.0} ms", start.elapsed().as_secs_f64() * 1e3);
    let mut state = model.create_state().unwrap();
    let threads: i32 = env("THREADS").unwrap_or(4);
    let language = std::env::var("LANG2").unwrap_or_else(|_| "auto".into());
    for path in &args[1..] {
        let wav = std::fs::read(path).unwrap();
        let data = wav.windows(4).position(|w| w == b"data").unwrap() + 8;
        let pcm: Vec<f32> = wav[data..].chunks_exact(2).map(|c| f32::from(i16::from_le_bytes([c[0], c[1]])) / 32768.0).collect();
        let (mut best, mut text) = (f64::MAX, String::new());
        for _ in 0..env("REPS").unwrap_or(1) {
            // A state keeps the last audio's encoding; a second run must encode again.
            let mut fresh;
            let state = if env::<u32>("REPS").unwrap_or(1) > 1 {
                fresh = model.create_state().unwrap();
                &mut fresh
            } else {
                &mut state
            };
            let mut p = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
            p.set_n_threads(threads);
            p.set_language(Some(&language));
            p.set_no_context(true);
            p.set_token_timestamps(timed);
            p.set_translate(std::env::var_os("TRANSLATE").is_some());
            p.set_print_progress(false);
            p.set_print_realtime(false);
            p.set_print_timestamps(false);
            if pcm.len() < 16000 * 5 {
                p.set_single_segment(true);
            }
            let cut = match std::env::var("CTX").ok().as_deref() {
                Some("acft") => Some((pcm.len() as f64 / 320.0).ceil() as i32 + 32),
                Some(n) => n.parse().ok(),
                None => None,
            };
            if let Some(n) = cut {
                p.set_audio_ctx(n.min(1500));
                p.set_suppress_blank(false);
            }
            let t = Instant::now();
            state.full(p, &pcm).unwrap();
            best = best.min(t.elapsed().as_secs_f64() * 1e3);
            text = state.as_iter().map(|s| s.to_string()).collect();
            if std::env::var_os("TIMES").is_some() {
                for segment in state.as_iter() {
                    for i in 0..segment.n_tokens() {
                        if let Some(token) = segment.get_token(i) {
                            text.push_str(&format!(" {}", token.token_data().t_dtw));
                        }
                    }
                }
            }
        }
        let name = path.rsplit('/').next().unwrap_or(path);
        println!("{name}\t{:.2}\t{best:.0}\t{}", pcm.len() as f64 / 16000.0, text.replace(['\t', '\n'], " ").trim());
    }
}
