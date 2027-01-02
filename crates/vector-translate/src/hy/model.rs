//! Hunyuan-dense: what a file says of it, its vocabulary, and what each sequence's attention
//! cache holds. The network runs on [`Network`] on the processor, on [`Ggml`] elsewhere.

use std::hash::{Hash as _, Hasher as _};
use std::path::Path;
use std::sync::Arc;

use vector_ai::gguf::Gguf;

use super::bpe::{Bpe, Pre};
use super::card;
use super::ggml::Ggml;
use super::network::Network;
use super::{memory, tiles};

/// The card Hy may run on. A phone's processor beats its graphics.
pub fn gpu() -> Option<vector_ai::gpu::Memory> {
    (!cfg!(target_os = "android")).then(vector_ai::gpu::memory).flatten()
}

/// Models alive now: ggml's Metal teardown at exit aborts while any of their buffers live.
static LIVE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

pub fn live() -> usize {
    LIVE.load(std::sync::atomic::Ordering::Acquire)
}

/// Tokens of context the cache holds: a long message and its translation.
pub const N_CTX: usize = 2048;

#[derive(Clone, Copy, Debug)]
pub struct HParams {
    pub n_embd: i64,
    pub n_layer: usize,
    pub n_head: i64,
    pub n_head_kv: i64,
    pub head_dim: i64,
    pub n_vocab: i64,
    pub eps: f32,
    pub rope_base: f32,
    pub n_ctx_train: i32,
}

/// What the cache holds after an instruction, which is the same for every message in its
/// direction. Kept when the model is unloaded, as it is small and slow to work out again.
struct Prefix {
    model: u64,
    tokens: Vec<u32>,
    /// Each layer's K then V.
    kv: Vec<u8>,
}

/// The latest used last. About 1.5 MB each for the 1.8B.
static PREFIXES: std::sync::Mutex<Vec<Prefix>> = std::sync::Mutex::new(Vec::new());
const PREFIXES_KEPT: usize = 8;

fn prefixes() -> std::sync::MutexGuard<'static, Vec<Prefix>> {
    PREFIXES.lock().unwrap_or_else(|e| e.into_inner())
}

/// The context of each sequence decoded beside the first; a longer prompt waits for that one.
pub const BATCH_CTX: usize = 512;

/// Where the model runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Device {
    Cpu { threads: usize },
    Gpu,
}

enum Engine {
    Ggml(Box<Ggml>),
    Ours(Box<Network>),
    Card(Box<card::Network>),
}

impl Engine {
    fn slots(&self) -> usize {
        match self {
            Engine::Ggml(e) => e.slots(),
            Engine::Ours(e) => e.slots(),
            Engine::Card(e) => e.slots(),
        }
    }

    fn capacity(&self, slot: usize) -> usize {
        match self {
            Engine::Ggml(e) => e.capacity(slot),
            Engine::Ours(e) => e.capacity(slot),
            Engine::Card(e) => e.capacity(slot),
        }
    }

    fn add_slot(&mut self, len: usize) -> Result<(), String> {
        match self {
            Engine::Ggml(e) => e.add_slot(len),
            Engine::Ours(e) => {
                e.add_slot(len);
                Ok(())
            }
            Engine::Card(e) => e.add_slot(len),
        }
    }

    fn kept(&mut self, slot: usize, n: usize) -> Vec<&mut [u8]> {
        match self {
            Engine::Ggml(e) => e.kept(slot, n),
            Engine::Ours(e) => e.kept(slot, n),
            // Only the processor's caches are kept and recalled.
            Engine::Card(_) => unreachable!("a card's cache stays on it"),
        }
    }
}

pub struct Model {
    pub hp: HParams,
    pub bpe: Bpe,
    pub bos: u32,
    pub eos: u32,
    pub special_from: u32,
    /// Opens the user's turn, after `bos`, in models that mark it.
    user: Option<u32>,
    assistant: u32,
    engine: Engine,
    /// The tokens whose keys and values each sequence's cache holds, in order.
    held: Vec<Vec<u32>>,
    pub device: Device,
    pub weight_bytes: usize,
    /// The weights it reads in place from the file rather than a copy.
    pub mapped: bool,
    /// Which weights these are, for what outlives the model.
    id: u64,
}

impl Model {
    pub fn load(path: &Path, device: Device) -> Result<Model, String> {
        Model::load_keeping(path, device, true)
    }

    /// [`Model::load`]; `keep` lets the weights be kept on disk as `device` reads them.
    pub fn load_keeping(path: &Path, device: Device, keep: bool) -> Result<Model, String> {
        let asked = device;
        let device = if device == Device::Gpu && gpu().is_none() { Device::Cpu { threads: super::cpu_threads(false) } } else { device };
        // A graphics card away for now finds the file as it reads it when it is back.
        let keep = keep && device == asked;
        let order = if device == Device::Gpu { None } else { tiles::own() };
        if matches!(device, Device::Cpu { .. }) && !memory::holds(path) {
            return Err("short of memory".into());
        }
        let map = Arc::new(tiles::open(path, order, keep)?);
        let (gg, _) = tiles::read(&map)?;
        // Counted from before the first GPU allocation, so a quit waits on a load under way.
        LIVE.fetch_add(1, std::sync::atomic::Ordering::AcqRel);
        let model = Self::from_gguf(&gg, &map, order, device, path, keep);
        if model.is_err() {
            LIVE.fetch_sub(1, std::sync::atomic::Ordering::AcqRel);
        }
        let mut model = model?;
        let mut id = std::hash::DefaultHasher::new();
        (path, std::fs::metadata(path).and_then(|m| m.modified()).ok()).hash(&mut id);
        model.id = id.finish();
        Ok(model)
    }

    fn from_gguf(gg: &Gguf, map: &Arc<memmap2::Mmap>, order: Option<vector_ai::q4::Order>, device: Device, path: &Path, keep: bool) -> Result<Model, String> {
        let u32k = |k: &str| gg.u32(k).ok_or_else(|| format!("missing {k}"));
        let f32k = |k: &str| gg.f32(k).ok_or_else(|| format!("missing {k}"));
        if gg.str("general.architecture") != Some(b"hunyuan-dense") {
            return Err("not a Hunyuan dense model".into());
        }
        let a = "hunyuan-dense";
        let n_embd = u32k(&format!("{a}.embedding_length"))? as i64;
        let n_head = u32k(&format!("{a}.attention.head_count"))? as i64;
        let (Some(tokens), Some(merges)) = (gg.strings("tokenizer.ggml.tokens"), gg.strings("tokenizer.ggml.merges")) else {
            return Err("no tokenizer".into());
        };
        let tokens: Vec<Box<str>> = tokens.into_iter().map(|t| String::from_utf8_lossy(t).into()).collect();
        let merges: Vec<String> = merges.into_iter().map(|m| String::from_utf8_lossy(m).into_owned()).collect();
        let hp = HParams {
            n_embd,
            n_layer: u32k(&format!("{a}.block_count"))? as usize,
            n_head,
            n_head_kv: u32k(&format!("{a}.attention.head_count_kv"))? as i64,
            head_dim: u32k(&format!("{a}.attention.key_length")).map(|v| v as i64).unwrap_or(n_embd / n_head),
            n_vocab: tokens.len() as i64,
            eps: f32k(&format!("{a}.attention.layer_norm_rms_epsilon"))?,
            rope_base: f32k(&format!("{a}.rope.freq_base"))?,
            n_ctx_train: u32k(&format!("{a}.context_length"))? as i32,
        };
        let special = |name: &str| tokens.iter().position(|t| &**t == name).map(|i| i as u32);
        let bos = u32k("tokenizer.ggml.bos_token_id")?;
        let eos = u32k("tokenizer.ggml.eos_token_id")?;
        // The 7B has no user token: its turn is <|startoftext|> text <|extra_0|>.
        let user = special("<｜hy_User｜>");
        let assistant = special("<｜hy_Assistant｜>").or_else(|| special("<|extra_0|>")).ok_or("no assistant token")?;
        // Some 7B conversions name an ordinary token as its end; the turn's real end has a name.
        let eos = if user.is_none() { special("<|eos|>").unwrap_or(eos) } else { eos };
        let special_from = bos.min(user.unwrap_or(bos)).min(assistant).min(eos);
        let pre = gg.str("tokenizer.ggml.pre").and_then(|p| std::str::from_utf8(p).ok()).and_then(Pre::named);
        let pre = pre.ok_or("unknown pre-tokenizer")?;
        // The vocabulary's tables are built beside the weights being packed.
        let bpe = std::thread::spawn(move || Bpe::new(tokens, &merges.iter().map(String::as_str).collect::<Vec<_>>(), pre));

        // For comparing with ggml while it is still linked.
        let ggml = std::env::var_os("HY_GGML").is_some();
        let (engine, device, weight_bytes, mapped) = match device {
            Device::Cpu { threads } if !ggml && Network::reads(gg) => {
                let network = Network::load(gg, map, hp, threads.max(1))?;
                let bytes = network.weight_bytes;
                (Engine::Ours(Box::new(network)), device, bytes, true)
            }
            Device::Gpu if !ggml && card::Network::reads(gg) => {
                let network = card::Network::load(gg, map, hp)?;
                let bytes = network.weight_bytes;
                (Engine::Card(Box::new(network)), device, bytes, false)
            }
            _ => {
                let loaded = Ggml::load(gg, map, order, hp, device, path, keep)?;
                let (device, bytes, mapped) = (loaded.device, loaded.weight_bytes, loaded.mapped);
                (Engine::Ggml(Box::new(loaded)), device, bytes, mapped)
            }
        };
        let bpe = bpe.join().map_err(|_| "could not read the vocabulary")?;
        Ok(Model { hp, bpe, bos, eos, special_from, user, assistant, engine, held: vec![Vec::new()], device, weight_bytes, mapped, id: 0 })
    }

    /// Tencent's 7B, told apart by having no user token.
    pub fn is_7b(&self) -> bool {
        self.user.is_none()
    }

    /// `text` as the one user turn the model answers.
    pub fn prompt_ids(&self, text: &str) -> Vec<u32> {
        let mut ids = vec![self.bos];
        ids.extend(self.user);
        self.bpe.encode(text, &mut ids);
        ids.push(self.assistant);
        ids
    }

    pub fn reset(&mut self) {
        self.held[0].clear();
    }

    pub fn n_past(&self) -> usize {
        self.held[0].len()
    }

    /// How many sequences can be fed at once.
    pub fn slots(&self) -> usize {
        self.engine.slots()
    }

    /// Room for `n` sequences, those after the first [`BATCH_CTX`] long. Kept until the model is
    /// dropped.
    pub fn widen(&mut self, n: usize) -> Result<(), String> {
        while self.engine.slots() < n {
            self.engine.add_slot(BATCH_CTX)?;
            self.held.push(Vec::new());
        }
        Ok(())
    }

    /// Tokens sequence `slot` can hold.
    pub fn capacity(&self, slot: usize) -> usize {
        self.engine.capacity(slot)
    }

    /// Keeps the cache as far as it matches the start of `tokens` and returns how far that is.
    /// The last token is always fed again, for its logits.
    pub fn reuse(&mut self, tokens: &[u32]) -> usize {
        self.reuse_in(0, tokens)
    }

    pub fn reuse_in(&mut self, slot: usize, tokens: &[u32]) -> usize {
        // A GPU rounds a shorter batch differently. On Apple's, with the 1.8B (2048 wide), that
        // rewords a rare line without changing its sense; check any other before adding it.
        let checked = match self.device {
            Device::Cpu { .. } => true,
            Device::Gpu => cfg!(all(target_os = "macos", target_arch = "aarch64")) && self.hp.n_embd == 2048,
        };
        let held = &mut self.held[slot];
        let same = if checked { held.iter().zip(tokens).take_while(|(a, b)| a == b).count() } else { 0 };
        held.truncate(same.min(tokens.len().saturating_sub(1)));
        self.recall(slot, tokens);
        self.held[slot].len()
    }

    /// Fills a cache with the longest instruction known to open `tokens`, if that is further than
    /// it already reaches.
    fn recall(&mut self, slot: usize, tokens: &[u32]) {
        if !matches!(self.device, Device::Cpu { .. }) {
            return;
        }
        let mut known = prefixes();
        let reach = self.held[slot].len();
        let opens = |p: &Prefix| p.model == self.id && p.tokens.len() > reach && p.tokens.len() < tokens.len() && tokens.starts_with(&p.tokens);
        let Some(at) = known.iter().position(opens) else { return };
        let prefix = known.remove(at);
        let mut from = &prefix.kv[..];
        for to in self.engine.kept(slot, prefix.tokens.len()) {
            let (own, rest) = from.split_at(to.len());
            to.copy_from_slice(own);
            from = rest;
        }
        self.held[slot].clone_from(&prefix.tokens);
        known.push(prefix);
    }

    /// Keeps what a cache holds of its prompt's instruction, which ends at the first line break.
    fn remember(&mut self, slot: usize) {
        let held = &self.held[slot];
        let Some(n) = held.iter().position(|&t| self.bpe.breaks_line(t)).map(|at| at + 1) else { return };
        let mut known = prefixes();
        if known.iter().any(|p| p.model == self.id && p.tokens == held[..n]) {
            return;
        }
        if known.len() == PREFIXES_KEPT {
            known.remove(0);
        }
        let tokens = held[..n].to_vec();
        let kv = self.engine.kept(slot, n).into_iter().flat_map(|b| b.iter().copied()).collect();
        known.push(Prefix { model: self.id, tokens, kv });
    }

    /// Feeds `tokens` after what the cache holds and returns the next token's logits.
    pub fn eval(&mut self, tokens: &[u32], logits: &mut Vec<f32>) -> Result<(), String> {
        self.eval_batch(&[(0, tokens)], logits)
    }

    /// Feeds each sequence its tokens at once, so the weights are read once for all of them.
    /// `logits` gets a vocabulary's worth per sequence, in the order given, which must name each
    /// slot once.
    pub fn eval_batch(&mut self, seqs: &[(usize, &[u32])], logits: &mut Vec<f32>) -> Result<(), String> {
        let full = |&(slot, t): &(usize, &[u32])| t.is_empty() || self.held[slot].len() + t.len() > self.engine.capacity(slot);
        if seqs.is_empty() || seqs.iter().any(full) {
            return Err("message too long".into());
        }
        let placed: Vec<(usize, usize, &[u32])> = seqs.iter().map(|&(slot, t)| (slot, self.held[slot].len(), t)).collect();
        match &mut self.engine {
            Engine::Ggml(e) => e.eval(&placed, logits)?,
            Engine::Ours(e) => e.eval(&placed, logits)?,
            Engine::Card(e) => e.eval(&placed, logits)?,
        }
        for &(slot, tokens) in seqs {
            self.held[slot].extend_from_slice(tokens);
            // A single token is an answer's.
            if tokens.len() > 1 && matches!(self.device, Device::Cpu { .. }) {
                self.remember(slot);
            }
        }
        Ok(())
    }
}

impl Drop for Model {
    fn drop(&mut self) {
        LIVE.fetch_sub(1, std::sync::atomic::Ordering::AcqRel);
    }
}
