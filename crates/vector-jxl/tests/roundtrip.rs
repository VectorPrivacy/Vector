//! Every picture must come back from an independent decoder exactly as it went in.

mod common;

use common::{Noise, decode, picture};
use vector_jxl::{Layout, encode_lossless, encode_lossless_fast, with_exif};

fn check(w: usize, h: usize, layout: Layout, pixels: &[u8], what: &str) {
    let channels = if layout == Layout::Rgb { 3 } else { 4 };
    assert_eq!(pixels.len(), w * h * channels);
    let file = encode_lossless(pixels, w as u32, h as u32, layout, 1).expect("encodes");
    let threaded = encode_lossless(pixels, w as u32, h as u32, layout, 7).expect("encodes");
    assert_eq!(file, threaded, "{what}: output depends on the thread count");
    let (dw, dh, back) = decode(&file, layout);
    assert_eq!((dw, dh), (w, h), "{what}");
    if back != pixels {
        let at = back.iter().zip(pixels).position(|(a, b)| a != b);
        panic!("{what}: first differing byte at {at:?}");
    }
    let fast = encode_lossless_fast(pixels, w as u32, h as u32, layout, 1).expect("encodes");
    let threaded = encode_lossless_fast(pixels, w as u32, h as u32, layout, 7).expect("encodes");
    assert_eq!(
        fast, threaded,
        "{what}: fast output depends on the thread count"
    );
    let (dw, dh, back) = decode(&fast, layout);
    assert_eq!((dw, dh), (w, h), "{what} fast");
    if back != pixels {
        let at = back.iter().zip(pixels).position(|(a, b)| a != b);
        panic!("{what} fast: first differing byte at {at:?}");
    }
    if let Some(file) = vector_jxl::encode_screen(pixels, w as u32, h as u32, layout, 1) {
        let threaded = vector_jxl::encode_screen(pixels, w as u32, h as u32, layout, 7).unwrap();
        assert_eq!(
            file, threaded,
            "{what}: screen output depends on the thread count"
        );
        let (dw, dh, back) = decode(&file, layout);
        assert_eq!((dw, dh), (w, h), "{what} screen");
        if back != pixels {
            let at = back.iter().zip(pixels).position(|(a, b)| a != b);
            panic!("{what} screen: first differing byte at {at:?}");
        }
    }
}

#[test]
fn every_shape_and_kind_comes_back_exactly() {
    let mut noise = Noise(0x9E37_79B9_7F4A_7C15);
    let sides = [1, 2, 3, 4, 5, 8, 17, 255, 256, 257, 513];
    for (i, &w) in sides.iter().enumerate() {
        for (j, &h) in sides.iter().enumerate() {
            let layout = if (i + j) % 2 == 0 {
                Layout::Rgb
            } else {
                Layout::Rgba
            };
            let channels = if layout == Layout::Rgb { 3 } else { 4 };
            let kind = (i * 3 + j) % 7;
            let pixels = picture(kind, w, h, channels, &mut noise);
            check(
                w,
                h,
                layout,
                &pixels,
                &format!("{w}x{h} {layout:?} kind {kind}"),
            );
        }
    }
}

#[test]
fn wide_tall_and_sampled_pictures_come_back_exactly() {
    let mut noise = Noise(7);
    // Past one 2048-pixel LF group each way, and large enough to be sampled.
    for (w, h) in [(2049, 3), (3, 2049), (1300, 900), (2100, 2100)] {
        for kind in [0, 2, 3, 4, 6] {
            if w * h > 2_000_000 && kind != 4 {
                continue;
            }
            let pixels = picture(kind, w, h, 3, &mut noise);
            check(w, h, Layout::Rgb, &pixels, &format!("{w}x{h} kind {kind}"));
        }
    }
}

#[test]
fn what_the_sample_never_saw_is_still_coded() {
    // Flat on every sampled row, noise on the rest.
    let (w, h) = (1200usize, 1000usize);
    let mut noise = Noise(99);
    let mut pixels = vec![40u8; w * h * 4];
    for y in 0..h {
        if y % 256 % 8 >= 2 {
            pixels[y * w * 4..(y + 1) * w * 4]
                .iter_mut()
                .for_each(|p| *p = noise.next() as u8);
        }
    }
    check(w, h, Layout::Rgba, &pixels, "unsampled noise");
}

#[test]
fn a_wrong_size_is_refused() {
    use vector_jxl::Error;
    assert_eq!(
        encode_lossless(&[], 0, 1, Layout::Rgb, 1),
        Err(Error::Dimensions)
    );
    assert_eq!(
        encode_lossless(&[0; 5], 1, 2, Layout::Rgb, 1),
        Err(Error::Length)
    );
    assert_eq!(
        encode_lossless(&[], vector_jxl::MAX_SIDE + 1, 1, Layout::Rgb, 1),
        Err(Error::Dimensions)
    );
}

#[test]
fn a_picture_boxed_with_its_exif_still_decodes() {
    let pixels = picture(3, 70, 40, 3, &mut Noise(5));
    let codestream = encode_lossless(&pixels, 70, 40, Layout::Rgb, 1).expect("encodes");
    let tiff = b"MM\0*\0\0\0\x08\0\0\0\0\0\0";
    let file = with_exif(&codestream, tiff);
    assert!(file.windows(tiff.len()).any(|w| w == tiff));
    assert_eq!(decode(&file, Layout::Rgb), (70, 40, pixels));
}

/// Flat panels and lettering in `colours` shades, as a screenshot has.
fn screenshot(w: usize, h: usize, channels: usize, colours: u32) -> Vec<u8> {
    let mut noise = Noise(u64::from(colours) + w as u64);
    let shade = |n: u32| {
        let v = (n % colours).wrapping_mul(2_654_435_761).to_le_bytes();
        [v[0], v[1], v[2], 255 - (n % colours) as u8 % 3]
    };
    let mut pixels: Vec<u8> = shade(0)[..channels].repeat(w * h);
    // A swatch of every shade, then words: the same few glyphs over and over.
    for i in 0..(colours as usize).min(w * h) {
        pixels[i * channels..][..channels].copy_from_slice(&shade(i as u32)[..channels]);
    }
    let glyphs: Vec<u64> = (0..16).map(|_| u64::from(noise.next() as u32)).collect();
    for row in (40..h.saturating_sub(8)).step_by(13) {
        for column in (3..w.saturating_sub(8)).step_by(9) {
            let glyph = glyphs[noise.next() as usize % glyphs.len()];
            for i in (0..64).filter(|i| glyph >> i & 1 == 1) {
                let at = ((row + i / 8) * w + column + i % 8) * channels;
                pixels[at..at + channels].copy_from_slice(&shade(1 + row as u32 % 7)[..channels]);
            }
        }
    }
    pixels
}

#[test]
fn screenshots_come_back_exactly() {
    // Each way the palette's size is written, one group and several, and runs past the longest copy.
    for (w, h, colours) in [
        (640, 480, 2),
        (640, 480, 300),
        (900, 700, 2000),
        (900, 700, 9000),
        (2050, 1030, 40),
        (1, 3000, 5),
        (3000, 1, 5),
        (1500, 1100, 1),
    ] {
        for layout in [Layout::Rgb, Layout::Rgba] {
            let channels = if layout == Layout::Rgb { 3 } else { 4 };
            let pixels = screenshot(w, h, channels, colours);
            let what = format!("{w}x{h} {layout:?} {colours} colours");
            assert!(
                vector_jxl::encode_screen(&pixels, w as u32, h as u32, layout, 1).is_some(),
                "{what}"
            );
            check(w, h, layout, &pixels, &what);
        }
    }
}
