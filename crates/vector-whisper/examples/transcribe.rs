//! Transcribes a 16-bit mono 16 kHz WAV, printing what `whisper-cli` would.
//!
//! `transcribe MODEL WAV [-l CODE] [-t N] [-bs N] [-bo N] [-ml N] [-sow] [-ac N] [-sns] [-nf]
//! [-tr] [-single] [-dtw tiny|base|small|medium|large.v3] [--tokens] [--repeat N] [--gpu]`

use std::time::Instant;

use vector_whisper::{Params, Strategy, Whisper, heads};

fn pcm(path: &str) -> Vec<f32> {
    let bytes = std::fs::read(path).expect("the WAV");
    let mut at = 12;
    while at + 8 <= bytes.len() {
        let len = u32::from_le_bytes(bytes[at + 4..at + 8].try_into().unwrap()) as usize;
        if &bytes[at..at + 4] == b"data" {
            let data = &bytes[at + 8..(at + 8 + len).min(bytes.len())];
            return data.chunks_exact(2).map(|s| f32::from(i16::from_le_bytes([s[0], s[1]])) / 32768.0).collect();
        }
        at += 8 + len + (len & 1);
    }
    panic!("no audio in {path}");
}

fn clock(cs: i64) -> String {
    let ms = cs * 10;
    format!("{:02}:{:02}:{:02}.{:03}", ms / 3_600_000, ms / 60_000 % 60, ms / 1000 % 60, ms % 1000)
}

#[cfg(feature = "gpu")]
fn on_card(model: &str) -> Whisper {
    let gpu = vector_whisper::Gpu::new().expect("a graphics card");
    eprintln!("on {}", gpu.name());
    Whisper::open_on(model, &gpu).expect("the model")
}

#[cfg(not(feature = "gpu"))]
fn on_card(_: &str) -> Whisper {
    panic!("build with --features gpu for --gpu")
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (model, wav) = (&args[0], &args[1]);
    let mut params = Params::default();
    let (mut beam, mut best_of, mut tokens, mut repeat, mut gpu) = (1usize, 1usize, false, 1usize, false);
    let mut rest = args[2..].iter();
    let mut language = None;
    while let Some(arg) = rest.next() {
        let mut value = || rest.next().expect("a value").clone();
        match arg.as_str() {
            "-l" => language = Some(value()),
            "-t" => params.threads = value().parse().unwrap(),
            "-bs" => beam = value().parse().unwrap(),
            "-bo" => best_of = value().parse().unwrap(),
            "-ml" => {
                params.max_len = value().parse().unwrap();
                params.token_timestamps = true;
            }
            "-sow" => params.split_on_word = true,
            "-ac" => params.audio_ctx = value().parse().unwrap(),
            "-sns" => params.suppress_non_speech = true,
            "-nf" => params.temperature_inc = 0.0,
            "-tr" => params.translate = true,
            "-single" => params.single_segment = true,
            "-noblank" => params.suppress_blank = false,
            "-dtw" => {
                params.align = Some(match value().as_str() {
                    "tiny" => heads::TINY,
                    "base" => heads::BASE,
                    "small" => heads::SMALL,
                    "medium" => heads::MEDIUM,
                    "large.v3" => heads::LARGE_V3,
                    other => panic!("no heads for {other}"),
                })
            }
            "--tokens" => {
                tokens = true;
                params.token_timestamps = true;
            }
            "--gpu" => gpu = true,
            "--repeat" => repeat = value().parse().unwrap(),
            other => panic!("unknown option {other}"),
        }
    }
    params.language = language.as_deref();
    params.strategy = if beam > 1 { Strategy::Beam { size: beam } } else { Strategy::Greedy { best_of } };

    let started = Instant::now();
    let whisper = if gpu { on_card(model) } else { Whisper::open(model).expect("the model") };
    let loaded = started.elapsed();
    let samples = pcm(wav);
    for _ in 0..repeat {
        let mut state = whisper.state();
        let started = Instant::now();
        let out = state.transcribe(&params, &samples).expect("a transcript");
        let took = started.elapsed();
        for s in &out.segments {
            println!("[{} --> {}]  {}", clock(s.start), clock(s.end), s.text());
            if tokens {
                for t in &s.tokens {
                    let hex: String = whisper.token_bytes(t.id).iter().map(|b| format!("{b:02x}")).collect();
                    println!("TOK {} {} {} {} {:.4} {hex}", t.id, t.t0, t.t1, t.t_dtw, t.p);
                }
            }
        }
        eprintln!("language {} load {:.0} ms, transcribe {:.0} ms", out.language, loaded.as_secs_f64() * 1e3, took.as_secs_f64() * 1e3);
    }
}
