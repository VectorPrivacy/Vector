//! A JPEG XL (ISO/IEC 18181) encoder with no dependencies.
//!
//! Lossless 8-bit RGB and RGBA, and lossy 8-bit RGB, each with a fast mode. Screenshots have a
//! coder of their own.

#![deny(unsafe_code)]

mod ans;
mod bits;
mod container;
mod dense;
mod entropy;
mod fast;
mod frame;
mod par;
mod screen;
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
    let (width, height, threads) = (width as usize, height as usize, threads.max(1));
    let survey = match layout {
        Layout::Rgb => Survey::of::<3>(pixels, width, height),
        Layout::Rgba => Survey::of::<4>(pixels, width, height),
    };
    let screen = screen::encode(
        pixels,
        width,
        height,
        layout,
        survey.photographic(),
        threads,
    );
    Ok(match screen {
        Some(out) if survey.settled_by(&out, width * height) => out,
        other => smaller(other, dense::encode(pixels, width, height, layout, threads)),
    })
}

fn smaller(screen: Option<Vec<u8>>, other: Vec<u8>) -> Vec<u8> {
    match screen {
        Some(screen) if screen.len() < other.len() => screen,
        _ => other,
    }
}

/// The screenshot coder alone, for tests: `None` if it does not suit the picture.
#[doc(hidden)]
pub fn encode_screen(
    pixels: &[u8],
    width: u32,
    height: u32,
    layout: Layout,
    threads: usize,
) -> Option<Vec<u8>> {
    check(pixels, width, height, layout).ok()?;
    let (width, height) = (width as usize, height as usize);
    screen::encode(pixels, width, height, layout, false, threads.max(1))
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

/// Past this distance a screenshot coded exactly is no longer smaller than one coded lossy.
const EXACT_DISTANCE: f32 = 2.0;

/// Encodes 8-bit sRGB pixels, three bytes each, as a lossy JPEG XL codestream on up to `threads`
/// threads. `distance` is the butteraugli distance aimed for: 1 is near what the eye can tell apart.
/// The output does not depend on the thread count.
///
/// Screenshots and drawings come out exact where that is the smaller of the two.
pub fn encode_lossy(
    rgb: &[u8],
    width: u32,
    height: u32,
    distance: f32,
    threads: usize,
) -> Result<Vec<u8>, Error> {
    check(rgb, width, height, Layout::Rgb)?;
    let (width, height, threads) = (width as usize, height as usize, threads.max(1));
    let survey = Survey::of::<3>(rgb, width, height);
    let lossy = || transformed(rgb, width, height, distance, &survey, threads);
    if survey.photographic() {
        return Ok(lossy());
    }
    let screen = screen::encode(rgb, width, height, Layout::Rgb, false, threads);
    Ok(match screen {
        Some(out) if distance <= EXACT_DISTANCE && survey.settled_by(&out, width * height) => out,
        other => smaller(other, lossy()),
    })
}

fn transformed(
    rgb: &[u8],
    width: usize,
    height: usize,
    distance: f32,
    survey: &Survey,
    threads: usize,
) -> Vec<u8> {
    let style = if survey.photographic() {
        vardct::Style::Photo
    } else {
        vardct::Style::Drawn
    };
    vardct::encode(rgb, width, height, distance, style, threads)
}

/// The lossy coder alone, for tests: [`encode_lossy`] without the screenshot coder.
#[doc(hidden)]
pub fn encode_lossy_transformed(
    rgb: &[u8],
    width: u32,
    height: u32,
    distance: f32,
    threads: usize,
) -> Result<Vec<u8>, Error> {
    check(rgb, width, height, Layout::Rgb)?;
    let (width, height) = (width as usize, height as usize);
    let survey = Survey::of::<3>(rgb, width, height);
    let threads = threads.max(1);
    Ok(transformed(rgb, width, height, distance, &survey, threads))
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
    let (width, height, threads) = (width as usize, height as usize, threads.max(1));
    // A screenshot coded exactly is several times smaller than this mode would make it.
    if distance <= EXACT_DISTANCE
        && may_be_mostly_flat(rgb, width, height)
        && let survey = Survey::of::<3>(rgb, width, height)
        && survey.mostly_flat()
        && let Some(out) = screen::encode(rgb, width, height, Layout::Rgb, false, threads)
        && survey.settled_by(&out, width * height)
    {
        return Ok(out);
    }
    Ok(vardct::encode(
        rgb,
        width,
        height,
        distance,
        vardct::Style::Fast,
        threads,
    ))
}

/// A glance at every fourth row of blocks, given up on as soon as a third of those seen are not
/// flat: a photograph is turned away without being read.
fn may_be_mostly_flat(rgb: &[u8], width: usize, height: usize) -> bool {
    let (across, stride) = (width / 8, width * 3);
    let (mut seen, mut busy) = (0usize, 0usize);
    for band in rgb.chunks_exact(8 * stride).step_by(4) {
        for x in 0..across {
            let row = |y: usize| &band[y * stride + x * 24..][..24];
            let one_colour = (0..8).all(|y| {
                row(y)
                    .as_chunks::<3>()
                    .0
                    .iter()
                    .all(|p| p == &band[x * 24..][..3])
            });
            busy += usize::from(!one_colour);
        }
        seen += across;
        if busy * 3 > seen {
            return false;
        }
    }
    seen > 0
}

/// Whether these pixels look like a camera photo. Screenshots, drawings and lettering have flat
/// areas or hard edges, and are coded with settings of their own.
pub fn photographic(rgb: &[u8], width: usize, height: usize) -> bool {
    Survey::of::<3>(rgb, width, height).photographic()
}

/// A picture's blocks of eight pixels a side, by what is in them.
struct Survey {
    blocks: usize,
    /// Blocks of one colour.
    flat: usize,
    /// Blocks where neighbours jump most of the way from black to white.
    hard: usize,
}

impl Survey {
    fn of<const N: usize>(pixels: &[u8], width: usize, height: usize) -> Self {
        let stride = width * N;
        let (across, down) = (width / 8, height / 8);
        let (mut flat, mut hard) = (0usize, 0usize);
        if across > 0 && down > 0 {
            for band in pixels.chunks_exact(8 * stride).take(down) {
                for x in 0..across {
                    let row = |y: usize| &band[y * stride + x * 8 * N..][..8 * N];
                    let first = row(0);
                    let mut one_colour = true;
                    let mut step = 0;
                    for y in 0..8 {
                        let row = row(y);
                        one_colour &= row.as_chunks::<N>().0.iter().all(|p| p == &first[..N]);
                        for i in 0..7 {
                            step = step.max(row[i * N + 1].abs_diff(row[i * N + N + 1]));
                        }
                    }
                    flat += usize::from(one_colour);
                    hard += usize::from(step > 160);
                }
            }
        }
        Self {
            blocks: across * down,
            flat,
            hard,
        }
    }

    fn photographic(&self) -> bool {
        self.blocks > 0 && self.flat * 20 <= self.blocks && self.hard * 100 <= self.blocks * 3
    }

    fn mostly_flat(&self) -> bool {
        self.blocks > 0 && self.flat * 4 >= self.blocks * 3
    }

    /// Whether a screen coding is so small that no other coder need be tried: under an eighth of a
    /// bit a pixel, on a picture mostly of flat colour.
    fn settled_by(&self, screen: &[u8], pixels: usize) -> bool {
        self.mostly_flat() && screen.len() <= pixels / 64
    }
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
