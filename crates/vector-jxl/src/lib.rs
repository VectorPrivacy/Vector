//! A JPEG XL (ISO/IEC 18181) encoder with no dependencies.
//!
//! Lossless 8-bit RGB and RGBA, and lossy 8-bit RGB.

#![deny(unsafe_code)]

mod ans;
mod bits;
mod container;
mod dense;
mod entropy;
mod frame;
mod par;
mod simd;
mod tree;
mod vardct;
mod weighted;

pub use container::with_exif;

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
    check(pixels, width, height, layout)?;
    Ok(dense::encode(
        pixels,
        width as usize,
        height as usize,
        layout,
        threads.max(1),
    ))
}

/// Encodes 8-bit sRGB pixels, three bytes each, as a lossy JPEG XL codestream on up to `threads`
/// threads. `distance` is the butteraugli distance aimed for: 1 is near what the eye can tell apart.
/// The output does not depend on the thread count.
pub fn encode_lossy(
    rgb: &[u8],
    width: u32,
    height: u32,
    distance: f32,
    threads: usize,
) -> Result<Vec<u8>, Error> {
    check(rgb, width, height, Layout::Rgb)?;
    Ok(vardct::encode(
        rgb,
        width as usize,
        height as usize,
        distance,
        threads.max(1),
    ))
}

/// Whether [`encode_lossy`] does as well on these pixels as libjxl at effort 7: true of camera
/// photos. Screenshots, drawings and lettering have flat areas and hard edges that call for
/// transforms it does not have, so send those elsewhere.
pub fn suits_lossy(rgb: &[u8], width: u32, height: u32) -> bool {
    let stride = width as usize * 3;
    if check(rgb, width, height, Layout::Rgb).is_err() || width < 8 || height < 8 {
        return false;
    }
    let (across, down) = (width as usize / 8, height as usize / 8);
    // Blocks of one colour, and blocks where neighbours jump most of the way from black to white.
    let (mut flat, mut hard) = (0usize, 0usize);
    for band in rgb.chunks_exact(8 * stride).take(down) {
        for x in 0..across {
            let row = |y: usize| &band[y * stride + x * 24..][..24];
            let first = row(0);
            let mut one_colour = true;
            let mut step = 0;
            for y in 0..8 {
                let row = row(y);
                one_colour &= row.as_chunks::<3>().0.iter().all(|p| p == &first[..3]);
                for i in 0..7 {
                    step = step.max(row[i * 3 + 1].abs_diff(row[i * 3 + 4]));
                }
            }
            flat += usize::from(one_colour);
            hard += usize::from(step > 160);
        }
    }
    let blocks = across * down;
    flat * 20 <= blocks && hard * 100 <= blocks * 3
}

fn check(pixels: &[u8], width: u32, height: u32, layout: Layout) -> Result<(), Error> {
    if width == 0 || height == 0 || width > MAX_SIDE || height > MAX_SIDE {
        return Err(Error::Dimensions);
    }
    let len = (width as usize)
        .checked_mul(height as usize)
        .and_then(|n| n.checked_mul(layout.channels()));
    if len != Some(pixels.len()) {
        return Err(Error::Length);
    }
    Ok(())
}
