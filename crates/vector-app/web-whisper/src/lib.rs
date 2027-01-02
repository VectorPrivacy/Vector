//! What `web/whisper/worker.js` calls: one model, and one pass over a recording at a time. The
//! retries and the reading of a pass stay in `web/whisper/results.js`.

use serde::Serialize;
use vector_ai::pool::web::{Job, set_threads};
use vector_whisper::{Gpu, Params, State, Strategy, Whisper, heads, language_id};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

thread_local! {
    /// The worker's `(module, memory, job)`, which starts one of its own.
    static SPAWN: std::cell::RefCell<Option<js_sys::Function>> = const { std::cell::RefCell::new(None) };
}

fn spawn(job: Job) -> bool {
    SPAWN.with_borrow(|start| {
        let Some(start) = start else { return false };
        let job = Box::into_raw(Box::new(job)) as usize;
        let started = start.call3(&JsValue::NULL, &wasm_bindgen::module(), &wasm_bindgen::memory(), &job.into()).is_ok();
        if !started {
            // SAFETY: nothing took it.
            drop(unsafe { Box::from_raw(job as *mut Job) });
        }
        started
    })
}

/// Lets the processor path use `count` threads, this one included; `start` runs [`run_thread`]
/// in a new worker.
#[wasm_bindgen]
pub fn threads(count: usize, start: js_sys::Function) {
    SPAWN.set(Some(start));
    set_threads(count, spawn);
}

/// A thread's whole life, in the worker [`threads`] asked for.
#[wasm_bindgen(js_name = runThread)]
pub fn run_thread(job: usize) {
    // SAFETY: `spawn` leaked this one for this call.
    let job = unsafe { Box::from_raw(job as *mut Job) };
    (*job)();
}

#[wasm_bindgen]
pub struct Engine {
    model: Whisper,
    state: State,
    align: Option<heads::Heads>,
    on_gpu: bool,
}

#[derive(Serialize)]
struct Piece {
    text: String,
    at: i64,
}

#[derive(Serialize)]
struct Segment {
    text: String,
    /// Centiseconds.
    t0: i64,
    p: f32,
    tokens: Vec<Piece>,
}

#[derive(Serialize)]
struct Pass {
    segments: Vec<Segment>,
    /// Whisper's id for the language, -1 when it couldn't tell.
    lang: i32,
    language: &'static str,
}

fn error(e: impl std::fmt::Display) -> JsValue {
    js_sys::Error::new(&e.to_string()).into()
}

/// Back to the worker's event loop, which is when its own workers get to start.
async fn pause() {
    let promise = js_sys::Promise::new(&mut |resolve, _| {
        let set: js_sys::Function = js_sys::Reflect::get(&js_sys::global(), &"setTimeout".into())
            .expect("a worker has timers")
            .into();
        let _ = set.call2(&JsValue::NULL, &resolve, &4.into());
    });
    let _ = JsFuture::from(promise).await;
}

#[wasm_bindgen]
impl Engine {
    /// Reads a ggml model file; on the card when `gpu` and one will take it. `align` names the
    /// model whose alignment heads time each token.
    pub async fn load(bytes: Vec<u8>, gpu: bool, align: String) -> Result<Engine, JsValue> {
        console_error_panic_hook::set_once();
        let align = match align.as_str() {
            "base" => Some(heads::BASE),
            "small" => Some(heads::SMALL),
            _ => None,
        };
        let card = if gpu { Gpu::request().await.ok().filter(|card| !card.is_software()) } else { None };
        let loaded = card.and_then(|card| Whisper::from_bytes_on(&bytes, &card).ok());
        let on_gpu = loaded.is_some();
        let model = match loaded {
            Some(model) => model,
            None => {
                // Up before the first pass, which never yields; one that can't start is done without.
                let pool = vector_ai::pool::shared();
                for _ in 0..250 {
                    if pool.ready() {
                        break;
                    }
                    pause().await;
                }
                Whisper::from_bytes(&bytes).map_err(error)?
            }
        };
        let state = model.state();
        Ok(Engine { model, state, align, on_gpu })
    }

    #[wasm_bindgen(getter, js_name = onGpu)]
    pub fn on_gpu(&self) -> bool {
        self.on_gpu
    }

    /// One pass over 16 kHz mono `pcm`, greedy when `beam` is 0, as JSON. `audio_ctx` above 0
    /// encodes only that many frames, which only ACFT-tuned models tolerate.
    pub async fn pass(&mut self, pcm: Vec<f32>, beam: usize, temperature: f32, translate: bool, audio_ctx: usize) -> Result<String, JsValue> {
        let mut params = Params {
            // Every thread the worker was given: the default stops at four.
            threads: vector_ai::cpu::cores(),
            language: Some("auto"),
            translate,
            token_timestamps: true,
            max_len: 30,
            split_on_word: true,
            suppress_non_speech: true,
            single_segment: pcm.len() < 16000 * 5,
            align: self.align,
            audio_ctx,
            suppress_blank: audio_ctx == 0,
            ..Default::default()
        };
        if beam > 0 {
            params.strategy = Strategy::Beam { size: beam };
            params.temperature = temperature;
            params.temperature_inc = 0.0;
        }
        let heard = self.state.transcribe_async(&params, &pcm).await.map_err(error)?;
        let end = self.model.end_of_text();
        let segments = heard
            .segments
            .iter()
            .map(|s| {
                let p = if s.tokens.is_empty() { 0.0 } else { s.tokens.iter().map(|t| t.p).sum::<f32>() / s.tokens.len() as f32 };
                // A character split across tokens stays together, timed by its first.
                let (mut tokens, mut held, mut at) = (Vec::new(), Vec::new(), 0);
                for token in s.tokens.iter().filter(|t| t.id < end) {
                    if held.is_empty() {
                        at = if token.t_dtw >= 0 { token.t_dtw } else { token.t0 } * 10;
                    }
                    held.extend_from_slice(self.model.token_bytes(token.id));
                    if let Ok(text) = std::str::from_utf8(&held) {
                        tokens.push(Piece { text: text.to_string(), at });
                        held.clear();
                    }
                }
                if !held.is_empty() {
                    tokens.push(Piece { text: String::from_utf8_lossy(&held).into_owned(), at });
                }
                Segment { text: s.text().into_owned(), t0: s.start, p, tokens }
            })
            .collect();
        let lang = language_id(heard.language).map_or(-1, |id| id as i32);
        serde_json::to_string(&Pass { segments, lang, language: heard.language }).map_err(error)
    }
}
