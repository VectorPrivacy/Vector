//! Whisper speech to text on Vector's own inference engine, reading the ggml model files
//! whisper.cpp reads. The transcription rules are ported from whisper.cpp (MIT, see `LICENSE`).

mod cpu;
mod file;
mod full;
#[cfg(feature = "gpu")]
mod gpu;
mod mel;
mod model;
mod net;
mod sample;
mod timing;
mod vocab;
mod weights;

use std::path::Path;
use std::sync::Arc;

#[cfg(not(target_family = "wasm"))]
use vector_ai::block_on;

pub use full::{Params, Segment, State, Strategy, Transcript};
#[cfg(feature = "gpu")]
pub use gpu::Gpu;
pub use sample::TokenData;
pub use vocab::{LANGUAGES, language_id};

/// The attention heads that time each word, which differ per model.
pub mod heads {
    pub type Heads = &'static [(usize, usize)];
    pub const TINY: Heads = &[(2, 2), (3, 0), (3, 2), (3, 3), (3, 4), (3, 5)];
    pub const BASE: Heads = &[(3, 1), (4, 2), (4, 3), (4, 7), (5, 1), (5, 2), (5, 4), (5, 6)];
    pub const SMALL: Heads = &[(5, 3), (5, 9), (8, 0), (8, 4), (8, 7), (8, 8), (9, 0), (9, 7), (9, 9), (10, 5)];
    pub const MEDIUM: Heads = &[(13, 15), (15, 4), (15, 15), (16, 1), (20, 0), (23, 4)];
    pub const LARGE_V3: Heads = &[(7, 0), (10, 17), (12, 18), (13, 12), (16, 1), (17, 14), (19, 11), (21, 4), (24, 1), (25, 6)];
    pub const LARGE_V3_TURBO: Heads = &[(2, 4), (2, 11), (3, 3), (3, 6), (3, 11), (3, 14)];
}

#[derive(Debug)]
pub enum Error {
    /// The model file is damaged or of a kind this doesn't read.
    Model(&'static str),
    Io(std::io::Error),
    /// The decoder's cache had no room, or was handed a token outside the model.
    Cache,
    Input(&'static str),
    /// `Params::stop` asked for it.
    Aborted,
    /// The graphics card refused, or there is none.
    Gpu(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Model(why) => write!(f, "unreadable Whisper model: {why}"),
            Error::Io(e) => write!(f, "couldn't read the Whisper model: {e}"),
            Error::Cache => f.write_str("the decoder ran out of room"),
            Error::Input(why) => f.write_str(why),
            Error::Aborted => f.write_str("transcription stopped"),
            Error::Gpu(why) => write!(f, "the graphics card failed: {why}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Error {
        Error::Io(e)
    }
}

/// A loaded model, shared by every [`State`] made from it.
#[derive(Clone)]
pub struct Whisper {
    meta: Arc<model::Meta>,
    weights: Weights,
}

/// Where a model was loaded to.
#[derive(Clone)]
enum Weights {
    Cpu(Arc<model::Model<weights::Weight>>),
    #[cfg(feature = "gpu")]
    Gpu(Arc<gpu::Loaded>),
}

impl Whisper {
    /// Loads a model to run on the processor.
    pub fn open(path: impl AsRef<Path>) -> Result<Whisper, Error> {
        let map = map(path.as_ref())?;
        Whisper::read(&map, |taken| forget(&map, taken))
    }

    /// The weights are copied out, so `bytes` may be dropped afterwards.
    pub fn from_bytes(bytes: &[u8]) -> Result<Whisper, Error> {
        Whisper::read(bytes, |_| ())
    }

    /// `taken` hears of each tensor's bytes once they are copied out.
    fn read(bytes: &[u8], taken: impl Fn(&[u8])) -> Result<Whisper, Error> {
        let file = file::File::parse(bytes)?;
        let model = model::Model::new(&file, &mut |t: &file::Tensor, rows, cols| {
            let weight = weights::Weight::load(t, rows, cols)?;
            taken(t.data);
            Ok(weight)
        })?;
        Ok(Whisper { meta: Arc::new(model::Meta::new(&file)), weights: Weights::Cpu(Arc::new(model)) })
    }

    /// Loads a model onto the graphics card.
    #[cfg(feature = "gpu")]
    pub fn open_on(path: impl AsRef<Path>, gpu: &Gpu) -> Result<Whisper, Error> {
        let map = map(path.as_ref())?;
        Whisper::read_on(&map, gpu, |taken| forget(&map, taken))
    }

    #[cfg(feature = "gpu")]
    pub fn from_bytes_on(bytes: &[u8], gpu: &Gpu) -> Result<Whisper, Error> {
        Whisper::read_on(bytes, gpu, |_| ())
    }

    #[cfg(feature = "gpu")]
    fn read_on(bytes: &[u8], gpu: &Gpu, taken: impl Fn(&[u8])) -> Result<Whisper, Error> {
        let file = file::File::parse(bytes)?;
        let loaded = gpu::Loaded::new(gpu, &file, taken)?;
        Ok(Whisper { meta: Arc::new(model::Meta::new(&file)), weights: Weights::Gpu(Arc::new(loaded)) })
    }

    pub fn state(&self) -> State {
        let net = match &self.weights {
            Weights::Cpu(model) => net::Net::Cpu(Box::new(cpu::Cpu::new(model.clone()))),
            #[cfg(feature = "gpu")]
            Weights::Gpu(loaded) => net::Net::Gpu(Box::new(gpu::Engine::new(loaded.clone()))),
        };
        State::new(self.meta.clone(), net)
    }

    pub fn multilingual(&self) -> bool {
        self.meta.vocab.multilingual
    }

    /// The first token that isn't text.
    pub fn end_of_text(&self) -> u32 {
        self.meta.vocab.eot
    }

    /// A token's bytes, which for some is only part of a character.
    pub fn token_bytes(&self, id: u32) -> &[u8] {
        self.meta.vocab.bytes(id)
    }
}

/// The model file, mapped rather than read.
fn map(path: &Path) -> Result<memmap2::Mmap, Error> {
    let file = std::fs::File::open(path)?;
    // SAFETY: model files are only ever replaced whole, never rewritten in place.
    Ok(unsafe { memmap2::Mmap::map(&file)? })
}

/// Drops the pages behind a copied tensor, so a load holds the model once rather than twice.
fn forget(map: &memmap2::Mmap, taken: &[u8]) {
    #[cfg(unix)]
    {
        let at = taken.as_ptr() as usize - map.as_ptr() as usize;
        // SAFETY: a page of a read-only file mapping read again comes back from the file.
        let _ = unsafe { map.unchecked_advise_range(memmap2::UncheckedAdvice::DontNeed, at, taken.len()) };
    }
    #[cfg(not(unix))]
    let _ = (map, taken);
}
