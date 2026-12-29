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
