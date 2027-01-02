//! The ZIP subset Vector speaks: stored and deflate, ZIP64 included.
//!
//! Archives arrive from strangers, so there is deliberately no extract-to-disk call: entries are
//! only ever bytes in memory, bounded by the caller. Encryption and other methods are refused.

mod read;
mod write;

pub use read::{Entry, EntryReader, ZipArchive};
pub use write::{Options, ZipWriter};

#[derive(Debug)]
pub enum Error {
    Io(std::io::Error),
    /// The bytes are not an archive this reader accepts.
    Invalid(&'static str),
    Unsupported(&'static str),
    NotFound,
    /// The entry inflates past what the caller allowed.
    TooLarge,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Io(e) => e.fmt(f),
            Error::Invalid(why) => write!(f, "invalid zip: {why}"),
            Error::Unsupported(what) => write!(f, "unsupported zip: {what}"),
            Error::NotFound => f.write_str("no such file in the zip"),
            Error::TooLarge => f.write_str("zip entry is too large"),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e)
    }
}

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Method {
    #[default]
    Stored,
    Deflated,
}

const LOCAL_SIG: u32 = 0x0403_4b50;
const CENTRAL_SIG: u32 = 0x0201_4b50;
const END_SIG: u32 = 0x0605_4b50;
const END64_SIG: u32 = 0x0606_4b50;
const LOCATOR64_SIG: u32 = 0x0706_4b50;
const LOCAL_LEN: u64 = 30;
const CENTRAL_LEN: usize = 46;
const END_LEN: usize = 22;
const END64_LEN: usize = 56;
const LOCATOR64_LEN: u64 = 20;
const EXTRA_ZIP64: u16 = 0x0001;
const FLAG_ENCRYPTED: u16 = 1;
const FLAG_UTF8: u16 = 1 << 11;

#[cfg(test)]
mod tests;
