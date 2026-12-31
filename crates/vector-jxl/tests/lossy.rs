//! Lossy pictures must decode in an independent decoder and come back close to what went in.

mod common;

use common::{Noise, decode, picture};
use vector_jxl::{Layout, encode_lossy, encode_lossy_fast, encode_lossy_transformed};

type Encode = fn(&[u8], u32, u32, f32, usize) -> Result<Vec<u8>, vector_jxl::Error>;

/// Encodes both ways, checks the thread count changes nothing, decodes, and returns the mean error
/// of the searched mode, which the fast one must stay near.
fn error(w: usize, h: usize, pixels: &[u8], distance: f32, what: &str) -> f64 {
    let error_of = |encode: Encode, what: &str| {
        let file = encode(pixels, w as u32, h as u32, distance, 1).expect("encodes");
        let threaded = encode(pixels, w as u32, h as u32, distance, 7).expect("encodes");
        assert_eq!(file, threaded, "{what}: output depends on the thread count");
        let (dw, dh, back) = decode(&file, Layout::Rgb);
        assert_eq!((dw, dh), (w, h), "{what}");
        let sum: u64 = back
            .iter()
            .zip(pixels)
            .map(|(&a, &b)| u64::from(a.abs_diff(b)))
            .sum();
        sum as f64 / pixels.len() as f64
    };
    let searched = error_of(encode_lossy_transformed, what);
    let fast = error_of(encode_lossy_fast, &format!("{what}, fast"));
    assert!(
        fast < searched * 1.5 + 1.0,
        "{what}: fast {fast} against {searched}"
    );
    searched
}

#[test]
fn every_shape_decodes() {
    let mut noise = Noise(0x2545_F491_4F6C_DD1D);
    let sides = [1, 7, 8, 9, 64, 255, 256, 257];
    for (i, &w) in sides.iter().enumerate() {
        for (j, &h) in sides.iter().enumerate() {
            let kind = (i * 3 + j) % 7;
            let pixels = picture(kind, w, h, 3, &mut noise);
            let what = format!("{w}x{h} kind {kind}");
            let e = error(w, h, &pixels, 1.0, &what);
            // Flat colour and ramps have nothing a transform can lose.
            if matches!(kind, 1..=2) {
                assert!(e < 1.5, "{what}: {e}");
            }
        }
    }
}

#[test]
fn smooth_pictures_stay_close() {
    let (w, h) = (640, 480);
    let pixels: Vec<u8> = (0..w * h)
        .flat_map(|i| {
            let (x, y) = ((i % w) as f32, (i / w) as f32);
            let wave = |a: f32, b: f32| (127.0 + 100.0 * (x / a).sin() * (y / b).cos()) as u8;
            [wave(31.0, 17.0), wave(23.0, 41.0), wave(53.0, 29.0)]
        })
        .collect();
    let near = error(w, h, &pixels, 0.5, "near");
    let far = error(w, h, &pixels, 3.0, "far");
    assert!(near < 2.0, "{near}");
    assert!(far < 6.0 && far > near, "{far} against {near}");
}

#[test]
fn a_picture_wider_than_an_lf_group_decodes() {
    let mut noise = Noise(3);
    for (w, h) in [(2049, 9), (9, 2049), (2100, 300)] {
        let pixels = picture(3, w, h, 3, &mut noise);
        let e = error(w, h, &pixels, 1.0, &format!("{w}x{h}"));
        assert!(e < 8.0, "{w}x{h}: {e}");
    }
}

/// Black sky over a soft glow: coded as drawn, with its DC predicted the self-correcting way.
#[test]
fn a_night_sky_across_lf_groups_stays_close() {
    let (w, h) = (2100, 400);
    let mut noise = Noise(5);
    let grain = picture(0, w, h, 3, &mut noise);
    let pixels: Vec<u8> = (0..w * h * 3)
        .map(|i| {
            let (x, y) = (i / 3 % w, i / 3 / w);
            match y < h / 3 {
                true => 0,
                false => (x / 16 + y / 4) as u8 + grain[i] % 6,
            }
        })
        .collect();
    let e = error(w, h, &pixels, 1.0, "night sky");
    assert!(e < 3.0, "{e}");
}

#[test]
fn extreme_distances_decode() {
    let mut noise = Noise(11);
    let pixels = picture(0, 300, 200, 3, &mut noise);
    for distance in [
        0.01,
        0.1,
        8.0,
        25.0,
        1000.0,
        0.0,
        -1.0,
        f32::INFINITY,
        f32::NAN,
    ] {
        error(300, 200, &pixels, distance, &format!("noise at {distance}"));
    }
}

/// Screens and lettering take the transforms inside a block: rules, dots, diagonals and
/// corners at every phase must all come back.
#[test]
fn drawn_pictures_stay_close() {
    let (w, h) = (512usize, 384usize);
    let mut noise = Noise(0xD1CE);
    let marks: Vec<u64> = (0..w / 8 * h / 8).map(|_| noise.next()).collect();
    let pixels: Vec<u8> = (0..w * h)
        .flat_map(|i| {
            let (x, y) = (i % w, i / w);
            let mark = marks[y / 8 * (w / 8) + x / 8];
            let (dx, dy, at) = (x % 8, y % 8, (mark >> 8) as usize % 8);
            let inked = match mark % 8 {
                0 => dx == at,
                1 => dy == at,
                2 => (dx + dy) % 8 == at,
                3 => dx < at && dy < at / 2 + 1,
                4 => dx >= at && dy >= 8 - at / 2 - 1,
                5 => (dx / 2 + dy / 2) % 2 == 0,
                6 => mark >> (16 + dy * 6 + dx.min(5)) & 1 == 1,
                _ => false,
            };
            if inked { [20, 30, 60] } else { [238, 236, 230] }
        })
        .collect();
    let near = error(w, h, &pixels, 0.5, "drawn, near");
    let far = error(w, h, &pixels, 2.0, "drawn, far");
    assert!(near < 4.0, "{near}");
    assert!(far < 12.0 && far > near, "{far} against {near}");
}

#[test]
fn a_screenshot_comes_back_exactly_where_that_is_smaller() {
    let (w, h) = (640usize, 480usize);
    // Lettering on flat panels.
    let pixels: Vec<u8> = (0..w * h)
        .flat_map(|i| {
            let (x, y) = (i % w, i / w);
            let ink = y % 64 >= 8 && y % 64 < 16 && (x / 3 * 7 + y / 64 * 11) % 5 < 2;
            if ink { [30, 30, 40] } else { [240, 240, 236] }
        })
        .collect();
    for encode in [encode_lossy as Encode, encode_lossy_fast] {
        let file = encode(&pixels, w as u32, h as u32, 1.0, 2).expect("encodes");
        assert_eq!(decode(&file, Layout::Rgb), (w, h, pixels.clone()));
    }
}

/// Rows of text at an even pitch must not slip past the check for a screenshot.
#[test]
fn evenly_spaced_text_is_still_a_screenshot() {
    let (w, h) = (640usize, 480usize);
    for pitch in [32, 40, 64] {
        let pixels: Vec<u8> = (0..w * h)
            .flat_map(|i| {
                let (x, y) = (i % w, i / w);
                let ink = y % pitch < 8 && (x / 3 * 7 + y / pitch * 11) % 5 < 2;
                if ink { [30, 30, 40] } else { [240, 240, 236] }
            })
            .collect();
        let file = encode_lossy_fast(&pixels, w as u32, h as u32, 1.35, 2).expect("encodes");
        assert_eq!(decode(&file, Layout::Rgb), (w, h, pixels), "pitch {pitch}");
    }
}
