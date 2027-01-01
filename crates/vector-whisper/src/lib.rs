//! Whisper speech to text on Vector's own inference engine, reading the ggml model files
//! whisper.cpp reads. The transcription rules are ported from whisper.cpp (MIT, see `LICENSE`).

mod cpu;
mod file;
mod full;
mod math;
mod mel;
mod model;
mod sample;
mod timing;
mod vocab;
mod weights;

use std::path::Path;
use std::sync::Arc;

pub use full::{Params, Segment, State, Strategy, Transcript};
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
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Model(why) => write!(f, "unreadable Whisper model: {why}"),
            Error::Io(e) => write!(f, "couldn't read the Whisper model: {e}"),
            Error::Cache => f.write_str("the decoder ran out of room"),
            Error::Input(why) => f.write_str(why),
            Error::Aborted => f.write_str("transcription stopped"),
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
    model: Arc<model::Model>,
}

impl Whisper {
    pub fn open(path: impl AsRef<Path>) -> Result<Whisper, Error> {
        let file = std::fs::File::open(path)?;
        // SAFETY: model files are only ever replaced whole, never rewritten in place.
        let map = unsafe { memmap2::Mmap::map(&file)? };
        Whisper::from_bytes(&map)
    }

    /// The weights are copied out, so `bytes` may be dropped afterwards.
    pub fn from_bytes(bytes: &[u8]) -> Result<Whisper, Error> {
        let model = model::Model::new(&file::File::parse(bytes)?)?;
        Ok(Whisper { model: Arc::new(model) })
    }

    pub fn state(&self) -> State {
        State::new(self.model.clone())
    }

    pub fn multilingual(&self) -> bool {
        self.model.vocab.multilingual
    }

    /// The first token that isn't text.
    pub fn end_of_text(&self) -> u32 {
        self.model.vocab.eot
    }

    /// A token's bytes, which for some is only part of a character.
    pub fn token_bytes(&self, id: u32) -> &[u8] {
        self.model.vocab.bytes(id)
    }
}
