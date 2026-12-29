//! A JPEG XL (ISO/IEC 18181) encoder with no dependencies.
//!
//! So far: lossless 8-bit RGB and RGBA.

#![deny(unsafe_code)]

mod bits;
mod entropy;
mod frame;
mod modular;

/// Why a picture was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// A side is zero or longer than [`MAX_SIDE`].
    Dimensions,
    /// The pixel buffer is not `width * height * channels` long.
    Length,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Error::Dimensions => "picture sides must be 1 to 262144 pixels",
            Error::Length => "pixel buffer does not match the picture's size",
        })
    }
}

impl std::error::Error for Error {}

pub const MAX_SIDE: u32 = 1 << 18;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    Rgb,
    Rgba,
}

impl Layout {
    pub(crate) fn channels(self) -> usize {
        match self {
            Layout::Rgb => 3,
            Layout::Rgba => 4,
        }
    }
}

/// Encodes 8-bit sRGB pixels as a lossless JPEG XL codestream on up to `threads` threads.
/// The output does not depend on the thread count.
pub fn encode_lossless(
    pixels: &[u8],
    width: u32,
    height: u32,
    layout: Layout,
    threads: usize,
) -> Result<Vec<u8>, Error> {
    if width == 0 || height == 0 || width > MAX_SIDE || height > MAX_SIDE {
        return Err(Error::Dimensions);
    }
    let len = (width as usize)
        .checked_mul(height as usize)
        .and_then(|n| n.checked_mul(layout.channels()));
    if len != Some(pixels.len()) {
        return Err(Error::Length);
    }
    Ok(modular::encode(
        pixels,
        width as usize,
        height as usize,
        layout,
        threads.max(1),
    ))
}
