//! Tencent Hy-MT3 1.8B (Apache-2.0): one model for every pair of its 102 languages, run on the
//! ggml whisper.cpp already links. Slower than the Firefox models and far larger, so it is
//! offered only where a device proves fast enough, and only for directions it translates better.

mod batch;
mod bpe;
mod card;
mod langs;
mod memory;
mod ggml;
mod model;
mod network;
mod ops;
mod tiles;
pub mod service;

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

/// Set at quit: a translation stops at its next token and lets go of the model.
static STOP: AtomicBool = AtomicBool::new(false);

/// At quit: every Hy run stops, and none starts.
pub fn stop() {
    STOP.store(true, Ordering::Relaxed);
}

/// Hy models alive now, wherever they were loaded.
pub fn live_models() -> usize {
    model::live()
}

fn stopped() -> Result<(), String> {
    if STOP.load(Ordering::Relaxed) { Err("stopped".into()) } else { Ok(()) }
}

pub use langs::LANGUAGES;
pub use bpe::{Bpe, Pre};
pub use model::{Device, Model};
pub use memory::large_enough as best_fits;
pub use memory::has as gpu_has;

/// A graphics card's own memory, where there is one. Loads the driver.
pub fn card_memory() -> Option<usize> {
    model::discrete_gpu().then(model::gpu).flatten().map(|(_, _, total)| total)
}
pub use tiles::{DISK_ROOM, beside as kept_beside, claimed, path as tiles_path, quiet, sweep};

/// Whether the GPU has room to load [`BEST`] now.
pub fn best_room() -> bool {
    memory::room(false)
}

/// Vector's Q4_0 build of Tencent's model (Q4_0 runs KleidiAI's kernels on Android), pinned by
/// hash. Blossom servers are asked for it by that hash first.
pub const FILE: crate::catalog::File = crate::catalog::File {
    kind: crate::catalog::FileKind::Model,
    name: "Hy-MT3-1.8B-Q4_0.gguf",
    size: 1_076_850_784,
    sha256: "1262b7b2d59479efe3947cc696490825651d899f568e20383ba81b549d4d9be4",
    path: "VectorPrivacy/Hy-MT3-1.8B-GGUF/resolve/main/Hy-MT3-1.8B-Q4_0.gguf",
};

/// The 7B at three bits, for GPUs with room to spare: an imatrix quantisation of Tencent's
/// model, pinned by revision and hash.
pub const BEST: crate::catalog::File = crate::catalog::File {
    kind: crate::catalog::FileKind::Model,
    name: "Hy-MT3-7B-IQ3_XXS.gguf",
    size: 3_048_648_576,
    sha256: "a79addb428cfc71e0bc9802d02225b7ec7a7e543a7b6dfeebe848d88e646d44f",
    path: "VectorPrivacy/Hy-MT3-7B-GGUF/resolve/a4db54125aa150e691ff9187f086d41f34679588/Hy-MT3-7B-IQ3_XXS.gguf",
};

/// Where [`FILE`] or [`BEST`] is published.
pub fn url(file: &crate::catalog::File) -> String {
    format!("https://huggingface.co/{}", file.path)
}

/// Decode speed on this device, in tokens a second: loads the model once and runs
/// [`Hy::calibrate`].
pub fn measure(path: &Path, device: Device) -> Result<f32, String> {
    Hy::load_aside(path, device)?.calibrate()
}

/// Loads the model once on `device`, which leaves the file as that reads it, so the first message
/// doesn't wait on that.
pub fn prepare(path: &Path, device: Device) -> Result<(), String> {
    Hy::load(path, device).map(drop)
}

/// Directions the Firefox models translate as well as Hy (within 0.3 COMET on WMT24++), so the
/// instant one stands.
pub const FIREFOX_AS_GOOD: &[(&str, &str)] = &[("it", "en"), ("pl", "en")];

/// Whether Hy should translate `from` into `to` when the Firefox models can too.
pub fn better(from: &str, to: &str) -> bool {
    code(from).is_some() && code(to).is_some() && !FIREFOX_AS_GOOD.contains(&(from, to))
}

/// Whether Hy reads `lang` at all.
pub fn knows(lang: &str) -> bool {
    code(lang).is_some()
}

/// Decode speed, tokens a second, at which Hy is the default engine. A computer's processor is
/// held to less than a graphics card: 20 still answers a chat line in a fraction of a second.
pub fn recommended(device: Device, phone: bool) -> f32 {
    match device {
        Device::Cpu { .. } if !phone => 20.,
        _ => 30.,
    }
}

/// How a device fared in [`Hy::calibrate`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fit {
    Recommended,
    /// Usable, with a few seconds a message.
    Slower,
    No,
}

impl Fit {
    pub fn of(tokens_per_sec: f32, device: Device, phone: bool) -> Fit {
        if tokens_per_sec >= recommended(device, phone) {
            Fit::Recommended
        } else if tokens_per_sec >= 8. {
            Fit::Slower
        } else {
            Fit::No
        }
    }
}

/// Threads for Hy on the CPU: two cores left to the UI on desktops, a phone's big cores.
pub fn cpu_threads(phone: bool) -> usize {
    let n = vector_ai::cpu::cores();
    if phone { n.min(4) } else { n.saturating_sub(2).clamp(2, 8) }
}

/// Free GPU memory Hy needs: weights, cache and working space, with room to spare.
const GPU_FREE: usize = 2 << 30;

/// Whether the device has the memory for Hy at all.
fn enough_memory(memory_mb: u64, phone: bool) -> bool {
    // A desktop sold with 8 GB reports less: firmware and built-in graphics keep some.
    memory_mb >= if phone { 6 * 1024 } else { 7 * 1024 }
}

/// Whether the processor has the instructions Hy needs to keep up.
fn fast_cpu() -> bool {
    vector_ai::cpu::avx2_fma() || vector_ai::cpu::dotprod()
}

/// The devices Hy may run on here, a GPU first, for [`measure`] to choose between once the
/// model is fetched; none where it would be too slow or short of memory.
pub fn devices(memory_mb: u64, phone: bool) -> Vec<Device> {
    let cpu = Device::Cpu { threads: cpu_threads(phone) };
    let mut out = Vec::new();
    if !enough_memory(memory_mb, phone) {
        return out;
    }
    // Apple's GPU shares memory with the CPU and beats it: measured 183 vs 135 tok/s.
    if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        out.push(Device::Gpu);
        return out;
    }
    if model::gpu().is_some_and(|(_, free, _)| free >= GPU_FREE) {
        out.push(Device::Gpu);
    }
    if fast_cpu() {
        out.push(cpu);
    }
    out
}

/// Whether [`devices`] has any. The processor answers first: asking after a GPU loads its driver,
/// tens of milliseconds and megabytes.
pub fn runs(memory_mb: u64, phone: bool) -> bool {
    enough_memory(memory_mb, phone) && (fast_cpu() || !devices(memory_mb, phone).is_empty())
}

/// GPU memory a discrete or integrated GPU needs before Hy is fetched unasked.
const GPU_DEFAULT_TOTAL: usize = 4 << 30;

/// Whether this device is worth fetching Hy for unasked: a desktop with a processor or a large
/// enough GPU that Hy may run on. The speed measured after the download still decides whether it
/// stays and becomes the engine.
pub fn worth_fetching(memory_mb: u64, phone: bool) -> bool {
    if phone {
        return false;
    }
    if fast_cpu() && !cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        return enough_memory(memory_mb, phone);
    }
    let devices = devices(memory_mb, phone);
    devices.iter().any(|d| matches!(d, Device::Cpu { .. }))
        || devices.contains(&Device::Gpu)
            && (cfg!(all(target_os = "macos", target_arch = "aarch64")) || model::gpu().is_some_and(|(_, _, total)| total >= GPU_DEFAULT_TOTAL))
}

/// Where Hy would run here before anything is measured, if it may run at all.
pub fn candidate(memory_mb: u64, phone: bool) -> Option<Device> {
    devices(memory_mb, phone).first().copied()
}

/// Vector's codes where Hy's differ. Hy's plain `kk` and `mn` are the scripts written in China;
/// Vector's are the Cyrillic ones most people write and the detector learned.
const RENAMED: &[(&str, &str)] =
    &[("zh-Hans", "zh"), ("zh-Hant", "zh-TR"), ("kk", "kk-Cyrl"), ("kk-Arab", "kk"), ("mn", "mn-Cyrl"), ("mn-Mong", "mn")];

/// Hy-MT3's code for one of Vector's, if it has the language.
pub fn code(lang: &str) -> Option<&'static str> {
    let l = RENAMED.iter().find(|(ours, _)| *ours == lang).map_or(lang, |(_, hy)| hy);
    LANGUAGES.iter().find(|(c, _, _)| *c == l).map(|(c, _, _)| *c)
}

/// Vector's codes for every language Hy reads.
pub fn languages() -> &'static [&'static str] {
    static ALL: std::sync::OnceLock<Vec<&'static str>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| {
        let mut v: Vec<&str> = LANGUAGES.iter().map(|(c, _, _)| RENAMED.iter().find(|(_, hy)| hy == c).map_or(*c, |(ours, _)| *ours)).collect();
        v.sort_unstable();
        v
    })
}

fn names(code: &str) -> Option<(&'static str, &'static str)> {
    LANGUAGES.iter().find(|(c, _, _)| *c == code).map(|(_, en, zh)| (*en, *zh))
}

/// Tencent's default translation prompt, in Chinese when Chinese is on either side, naming the
/// language translated from: left to guess, the model misreads short lines ("takk" as "call").
pub fn prompt(from: &str, to: &str, text: &str) -> Option<String> {
    worded(from, to, text, false)
}

/// [`prompt`], in Chinese whatever the pair when `chinese`: asked in English, the 7B often hands
/// Japanese back untranslated.
fn worded(from: &str, to: &str, text: &str, chinese: bool) -> Option<String> {
    let (from, to) = (code(from)?, code(to)?);
    let ((src_en, src_zh), (en, zh)) = (names(from)?, names(to)?);
    Some(if chinese || from.starts_with("zh") || to.starts_with("zh") {
        format!("将以下{src_zh}文本翻译为{zh}，注意只需要输出翻译后的结果，不要额外解释：\n\n{text}")
    } else {
        format!("Translate the following {src_en} text into {en}. Note that you should only output the translated result without any additional explanation:\n\n{text}")
    })
}

/// The 7B's second wording: it leaves the source unnamed, as naming it has the model paraphrase
/// some short Japanese lines in Japanese.
fn reworded(from: &str, to: &str, text: &str) -> Option<String> {
    code(from)?;
    let (_, zh) = names(code(to)?)?;
    Some(format!("把下面的文本翻译成{zh}，不要额外解释。\n\n{text}"))
}

/// Failures of the message itself, which no other model or device would change.
const TOO_LONG: &str = "message too long";
const UNSUPPORTED: &str = "language not supported";
/// Nothing may run for want of free memory: only the 7B is here, and it has no room.
pub(crate) const NO_ROOM: &str = "no free memory";

const REPEAT_PENALTY: f32 = 1.05;
const REPEAT_WINDOW: usize = 64;

pub struct Hy {
    model: Model,
    logits: Vec<f32>,
}

#[derive(Clone, Copy, Debug)]
pub struct Timing {
    pub prompt_tokens: usize,
    pub out_tokens: usize,
    pub prefill_ms: f64,
    pub decode_ms: f64,
}

impl Hy {
    pub fn load(path: &Path, device: Device) -> Result<Hy, String> {
        stopped()?;
        Ok(Hy { model: Model::load(path, device)?, logits: Vec::new() })
    }

    /// [`Hy::load`] for a device standing in for the one chosen: the file stays as that one
    /// reads it.
    pub fn load_aside(path: &Path, device: Device) -> Result<Hy, String> {
        stopped()?;
        Ok(Hy { model: Model::load_keeping(path, device, false)?, logits: Vec::new() })
    }

    pub fn model(&self) -> &Model {
        &self.model
    }

    /// Whether a backlog is worth decoding together here: the processor's memory is what a step
    /// waits on. The GPU path is unmeasured, and the 7B's caches too large.
    pub fn batches(&self) -> bool {
        matches!(self.model.device, Device::Cpu { .. }) && !self.model.is_7b()
    }

    /// `text` from `from` into `to`, greedy, as Tencent's recommended decoding without sampling.
    pub fn translate(&mut self, from: &str, to: &str, text: &str) -> Result<(String, Timing), String> {
        let chinese = self.model.is_7b();
        self.run(worded(from, to, text, chinese).ok_or(UNSUPPORTED)?)
    }

    fn run(&mut self, p: String) -> Result<(String, Timing), String> {
        let m = &mut self.model;
        let mut sampler = Sampler::new(m.prompt_ids(&p), m.special_from, m.eos).ok_or(TOO_LONG)?;
        let t0 = Instant::now();
        // The instruction before the text repeats from message to message: keep its cache.
        let kept = m.reuse(&sampler.prompt);
        m.eval(&sampler.prompt[kept..], &mut self.logits)?;
        let prefill = t0.elapsed();
        let t1 = Instant::now();
        while let Some(next) = sampler.next(&mut self.logits) {
            stopped()?;
            m.eval(&[next], &mut self.logits)?;
        }
        let timing = Timing { prompt_tokens: sampler.prompt.len(), out_tokens: sampler.out.len(), prefill_ms: prefill.as_secs_f64() * 1e3, decode_ms: t1.elapsed().as_secs_f64() * 1e3 };
        Ok((sampler.text(m), timing))
    }

    /// Decode speed in tokens a second, from a short fixed run: what the device gate measures.
    pub fn calibrate(&mut self) -> Result<f32, String> {
        let m = &mut self.model;
        let ids = m.prompt_ids("Translate the following text into German:\n\nGood morning, how are you today?");
        // A GPU compiles shaders on first use, some for each size of input, and its driver keeps
        // them: the sizes messages take run once here, so none stalls on it later.
        if m.device == Device::Gpu {
            for n in [8, 32, 96, 256] {
                m.reset();
                m.eval(&ids.iter().copied().cycle().take(n).collect::<Vec<_>>(), &mut self.logits)?;
            }
        }
        m.reset();
        m.eval(&ids, &mut self.logits)?;
        // The first step alone also pages in whatever is read from the file.
        m.eval(&[argmax(&self.logits).min(m.special_from - 1)], &mut self.logits)?;
        let mut next = argmax(&self.logits).min(m.special_from - 1);
        // The fastest of three runs: a shader still compiling, or a card still at its idle clock,
        // says nothing of the speed messages will see.
        const STEPS: usize = 16;
        let mut best = f32::MAX;
        for _ in 0..3 {
            let t = Instant::now();
            for _ in 0..STEPS {
                stopped()?;
                m.eval(&[next], &mut self.logits)?;
                next = argmax(&self.logits).min(m.special_from - 1);
            }
            best = best.min(t.elapsed().as_secs_f32());
        }
        Ok(STEPS as f32 / best)
    }
}

/// What a translation needs of the model: one prompt answered, however it is run.
trait Ask {
    /// The 7B takes its requests in other words.
    fn seven_b(&self) -> bool;
    fn ask(&mut self, prompt: String) -> Result<String, String>;
}

impl Ask for Hy {
    fn seven_b(&self) -> bool {
        self.model.is_7b()
    }

    fn ask(&mut self, prompt: String) -> Result<String, String> {
        Ok(self.run(prompt)?.0)
    }
}

/// One answer as it is decoded: greedy, with Tencent's repetition penalty, until the turn ends or
/// its budget does.
struct Sampler {
    prompt: Vec<u32>,
    out: Vec<u32>,
    budget: usize,
    special_from: u32,
    eos: u32,
}

impl Sampler {
    /// `None` where the prompt leaves no room to answer.
    fn new(prompt: Vec<u32>, special_from: u32, eos: u32) -> Option<Sampler> {
        let budget = (model::N_CTX - prompt.len().min(model::N_CTX)).min(prompt.len() * 3 + 32);
        (budget >= 8).then_some(Sampler { prompt, out: Vec::new(), budget, special_from, eos })
    }

    /// Cache the whole exchange can take.
    fn room(&self) -> usize {
        self.prompt.len() + self.budget
    }

    /// The token to feed back, from the logits after the last one; `None` once the answer is done.
    fn next(&mut self, logits: &mut [f32]) -> Option<u32> {
        if self.out.len() == self.budget {
            return None;
        }
        for &t in self.prompt.iter().chain(&self.out).rev().take(REPEAT_WINDOW) {
            let l = &mut logits[t as usize];
            *l = if *l > 0.0 { *l / REPEAT_PENALTY } else { *l * REPEAT_PENALTY };
        }
        let next = argmax(logits);
        if next == self.eos || next >= self.special_from {
            return None;
        }
        self.out.push(next);
        Some(next)
    }

    fn text(&self, m: &Model) -> String {
        m.bpe.decode(&self.out, self.special_from).trim().to_string()
    }
}

fn argmax(v: &[f32]) -> u32 {
    let mut best = 0;
    for (i, &x) in v.iter().enumerate() {
        if x > v[best] {
            best = i;
        }
    }
    best as u32
}

#[cfg(test)]
mod tests;
