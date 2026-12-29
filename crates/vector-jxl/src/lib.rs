//! A JPEG XL (ISO/IEC 18181) encoder with no dependencies.
//!
//! Lossless 8-bit RGB and RGBA, and lossy 8-bit RGB, each with a fast mode.

#![deny(unsafe_code)]

mod ans;
mod bits;
mod container;
mod dense;
mod entropy;
mod fast;
mod frame;
mod par;
mod simd;
mod tree;
mod vardct;
mod weighted;

pub use container::with_exif;
pub use par::{Spread, set_spread};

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

/// As [`encode_lossless`], many times faster for a larger file.
pub fn encode_lossless_fast(
    pixels: &[u8],
    width: u32,
    height: u32,
    layout: Layout,
    threads: usize,
) -> Result<Vec<u8>, Error> {
    check(pixels, width, height, layout)?;
    Ok(fast::encode(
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
    let style = if photographic(rgb, width as usize, height as usize) {
        vardct::Style::Photo
    } else {
        vardct::Style::Drawn
    };
    Ok(vardct::encode(
        rgb,
        width as usize,
        height as usize,
        distance,
        style,
        threads.max(1),
    ))
}

/// As [`encode_lossy`], several times faster, with no search for the best way to code anything.
pub fn encode_lossy_fast(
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
        vardct::Style::Fast,
        threads.max(1),
    ))
}

/// Whether these pixels look like a camera photo. Screenshots, drawings and lettering have flat
/// areas or hard edges, and are coded with settings of their own.
pub fn photographic(rgb: &[u8], width: usize, height: usize) -> bool {
    let stride = width * 3;
    if width < 8 || height < 8 {
        return false;
    }
    let (across, down) = (width / 8, height / 8);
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

#[cfg(test)]
mod tests {
    use super::photographic;

    #[test]
    fn only_grainy_soft_pictures_count_as_photos() {
        let (w, h) = (320usize, 240usize);
        let of = |f: &dyn Fn(usize, usize) -> u8| -> Vec<u8> {
            (0..w * h).flat_map(|i| [f(i % w, i / w); 3]).collect()
        };
        let grain = |x: usize, y: usize| (x.wrapping_mul(2_654_435_761) ^ y * 40_503) >> 13;
        let photo = of(&|x, y| (x / 2 + y / 3 + grain(x, y) % 24) as u8);
        assert!(photographic(&photo, w, h));
        assert!(!photographic(&of(&|_, _| 240), w, h), "a blank page");
        let lettered = of(&|x, y| {
            if y < 40 && x % 6 < 2 {
                255
            } else {
                (x + y * 3) as u8 % 90
            }
        });
        assert!(!photographic(&lettered, w, h), "lettering over a picture");
    }
}
