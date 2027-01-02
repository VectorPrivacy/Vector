//! Outbound pictures as JPEG XL, by our own encoder: a compressed photo lossy from its pixels, a
//! still PNG lossless.

use crate::message::types::CachedCompressedImage;
use std::sync::Arc;
use vector_jxl::Layout;

#[cfg(target_family = "wasm")]
#[path = "jxlweb.rs"]
mod web;

/// Butteraugli distance for a compressed send: on camera photos, the same median SSIMULACRA2 as
/// JPEG q85 4:4:4 repacked, about 13% smaller.
const PHOTO_DISTANCE: f32 = 1.2;

/// The fast mode's distance for the same median SSIMULACRA2 as [`PHOTO_DISTANCE`].
const PHOTO_FAST_DISTANCE: f32 = 1.35;

/// Four at most: a send shouldn't take the whole machine.
fn threads() -> usize {
    #[cfg(not(target_family = "wasm"))]
    let cores = std::thread::available_parallelism();
    #[cfg(target_family = "wasm")]
    let cores = {
        web::install();
        wasm_thread::available_parallelism()
    };
    cores.map_or(1, |n| n.get().min(4))
}

/// 8-bit sRGB pixels, RGB or RGBA, as lossless JPEG XL.
pub fn lossless(pixels: &[u8], width: u32, height: u32, alpha: bool) -> Option<Vec<u8>> {
    let layout = if alpha { Layout::Rgba } else { Layout::Rgb };
    vector_jxl::encode_lossless(pixels, width, height, layout, threads()).ok()
}

/// 8-bit sRGB RGB pixels as lossy JPEG XL. Camera photos go the fast way; screenshots and drawings
/// come out well over a tenth bigger that way, so they are searched.
pub fn photo(rgb: &[u8], width: u32, height: u32) -> Option<Vec<u8>> {
    let pixels = width as usize * height as usize;
    let camera = rgb.len() == pixels * 3 && vector_jxl::photographic(rgb, width as usize, height as usize);
    if camera {
        vector_jxl::encode_lossy_fast(rgb, width, height, PHOTO_FAST_DISTANCE, threads()).ok()
    } else {
        vector_jxl::encode_lossy(rgb, width, height, PHOTO_DISTANCE, threads()).ok()
    }
}

/// `jxl` carrying the EXIF of `original`, its orientation set upright as the pixels already are.
pub fn with_exif(jxl: Vec<u8>, original: &[u8], extension: &str) -> Vec<u8> {
    use crate::shared::exif;
    match exif::exif_block(original, extension).and_then(|tiff| exif::rebuild(&tiff, 1)) {
        Some(block) => vector_jxl::with_exif(&jxl, &block),
        None => jxl,
    }
}

/// A still PNG with no metadata to keep, as lossless JPEG XL.
fn from_png(png: &[u8]) -> Option<Vec<u8>> {
    if vector_core::crypto::animated_format(png).is_some()
        || crate::shared::image::image_bytes_have_metadata(png, "png")
    {
        return None;
    }
    let img = image::load_from_memory_with_format(png, image::ImageFormat::Png).ok()?;
    let (w, h) = (img.width(), img.height());
    if img.color().has_alpha() {
        lossless(img.into_rgba8().as_raw(), w, h, true)
    } else {
        lossless(img.into_rgb8().as_raw(), w, h, false)
    }
}

/// The picture as it leaves this client: a still PNG goes as its smaller, lossless JPEG XL.
pub fn outbound(mut pc: CachedCompressedImage) -> CachedCompressedImage {
    if pc.bytes.is_empty() || pc.extension != "png" {
        return pc;
    }
    if let Some(jxl) = from_png(&pc.bytes).filter(|j| j.len() < pc.bytes.len()) {
        pc.compressed_size = jxl.len() as u64;
        pc.bytes = Arc::new(jxl);
        pc.extension = "jxl".into();
    }
    pc
}

#[cfg(test)]
mod tests {
    fn decoded(jxl: &[u8]) -> image::DynamicImage {
        crate::jxldec::register();
        image::ImageReader::new(std::io::Cursor::new(jxl)).with_guessed_format().unwrap().decode().unwrap()
    }

    #[test]
    fn a_png_goes_lossless_with_its_alpha() {
        let img = image::RgbaImage::from_fn(300, 200, |x, y| image::Rgba([(x % 256) as u8, (y % 256) as u8, 40, ((x + y) % 256) as u8]));
        let jxl = super::lossless(img.as_raw(), 300, 200, true).expect("encodes");
        assert_eq!(decoded(&jxl).to_rgba8().as_raw(), img.as_raw());
        let mut png = Vec::new();
        image::DynamicImage::ImageRgba8(img).write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).unwrap();
        assert!(super::from_png(&png).is_some_and(|j| j.len() < png.len()));
    }

    #[test]
    fn a_photo_goes_lossy_smaller_than_the_jpeg_it_replaces_and_close_to_its_pixels() {
        let (w, h) = (640u32, 480u32);
        let img = image::RgbImage::from_fn(w, h, |x, y| {
            let n = ((x.wrapping_mul(2_654_435_761) ^ y.wrapping_mul(40_503)) >> 13) as u8 % 24;
            image::Rgb([(x * 200 / w) as u8 + n, (y * 200 / h) as u8 + n, (((x + y) / 5) % 200) as u8 + n])
        });
        let jxl = super::photo(img.as_raw(), w, h).expect("encodes");
        let jpeg = crate::shared::image::encode_jpeg(img.as_raw(), w, h, 85).unwrap();
        assert!(jxl.len() < jpeg.len(), "{} >= {}", jxl.len(), jpeg.len());
        let back = decoded(&jxl).to_rgb8();
        assert_eq!(back.dimensions(), (w, h));
        let mse = back.as_raw().iter().zip(img.as_raw()).map(|(a, b)| (*a as f64 - *b as f64).powi(2)).sum::<f64>()
            / img.as_raw().len() as f64;
        let psnr = 10. * (255f64 * 255. / mse).log10();
        assert!(psnr > 34., "psnr {psnr:.1}");
        assert!(super::photo(img.as_raw(), w, h + 1).is_none());
    }

    #[test]
    fn kept_exif_travels_beside_the_picture() {
        let img = image::RgbImage::from_fn(96, 64, |x, y| image::Rgb([x as u8, y as u8, 90]));
        // A TIFF block with one entry, Orientation = 6, as a JPEG's APP1 would carry it.
        let tiff = b"II*\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0\x06\0\0\0\0\0\0\0";
        let mut jpeg = vec![0xFF, 0xD8, 0xFF, 0xE1, 0, (2 + 6 + tiff.len()) as u8];
        jpeg.extend_from_slice(b"Exif\0\0");
        jpeg.extend_from_slice(tiff);
        jpeg.extend_from_slice(&[0xFF, 0xD9]);
        jpeg.extend_from_slice(&[0xFF, 0xDA]);
        let plain = super::photo(img.as_raw(), 96, 64).unwrap();
        let kept = super::with_exif(plain.clone(), &jpeg, "jpg");
        assert!(kept.windows(4).any(|w| w == b"Exif"));
        let (a, b) = (decoded(&plain).to_rgb8(), decoded(&kept).to_rgb8());
        assert_eq!((a.dimensions(), a.as_raw()), (b.dimensions(), b.as_raw()));
        assert_eq!(super::with_exif(plain.clone(), b"not a photo", "jpg"), plain);
    }
}
