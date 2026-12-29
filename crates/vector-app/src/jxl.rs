//! Outbound pictures as JPEG XL. A compressed photo is encoded lossy straight from its pixels; a
//! JPEG is repacked losslessly (libjxl keeps what it needs to rebuild the original file bit for
//! bit); a still PNG goes as lossless JPEG XL.
//! GPUI only: the Tauri client keeps sending JPEG until it migrates.

use crate::message::types::CachedCompressedImage;
use std::ffi::c_void;
use std::sync::Arc;

#[allow(non_camel_case_types)]
type JxlEncoderStatus = i32;
const SUCCESS: JxlEncoderStatus = 0;
const NEED_MORE_OUTPUT: JxlEncoderStatus = 2;
const EFFORT: i32 = 0;

unsafe extern "C" {
    fn JxlEncoderCreate(memory_manager: *const c_void) -> *mut c_void;
    fn JxlEncoderDestroy(enc: *mut c_void);
    fn JxlEncoderUseContainer(enc: *mut c_void, use_container: i32) -> JxlEncoderStatus;
    fn JxlEncoderStoreJPEGMetadata(enc: *mut c_void, store: i32) -> JxlEncoderStatus;
    fn JxlEncoderFrameSettingsCreate(enc: *mut c_void, source: *const c_void) -> *mut c_void;
    fn JxlEncoderFrameSettingsSetOption(settings: *mut c_void, option: i32, value: i64) -> JxlEncoderStatus;
    fn JxlEncoderAddJPEGFrame(settings: *const c_void, buffer: *const u8, size: usize) -> JxlEncoderStatus;
    fn JxlEncoderCloseInput(enc: *mut c_void);
    fn JxlEncoderProcessOutput(enc: *mut c_void, next_out: *mut *mut u8, avail_out: *mut usize) -> JxlEncoderStatus;
    fn JxlEncoderSetParallelRunner(enc: *mut c_void, runner: *const c_void, opaque: *mut c_void) -> JxlEncoderStatus;
    fn JxlThreadParallelRunner(
        opaque: *mut c_void,
        jpegxl_opaque: *mut c_void,
        init: *const c_void,
        func: *const c_void,
        start: u32,
        end: u32,
    ) -> i32;
    fn JxlThreadParallelRunnerCreate(memory_manager: *const c_void, num_worker_threads: usize) -> *mut c_void;
    fn JxlThreadParallelRunnerDestroy(runner_opaque: *mut c_void);
    fn JxlThreadParallelRunnerDefaultNumWorkerThreads() -> usize;
    fn JxlEncoderInitBasicInfo(info: *mut BasicInfo);
    fn JxlEncoderSetBasicInfo(enc: *mut c_void, info: *const BasicInfo) -> JxlEncoderStatus;
    fn JxlColorEncodingSetToSRGB(color: *mut ColorEncoding, is_gray: i32);
    fn JxlEncoderSetColorEncoding(enc: *mut c_void, color: *const ColorEncoding) -> JxlEncoderStatus;
    fn JxlEncoderSetFrameLossless(settings: *mut c_void, lossless: i32) -> JxlEncoderStatus;
    fn JxlEncoderSetFrameDistance(settings: *mut c_void, distance: f32) -> JxlEncoderStatus;
    fn JxlEncoderAddImageFrame(
        settings: *const c_void,
        format: *const PixelFormat,
        buffer: *const c_void,
        size: usize,
    ) -> JxlEncoderStatus;
}

/// `JxlBasicInfo`, field for field.
#[repr(C)]
struct BasicInfo {
    have_container: i32,
    xsize: u32,
    ysize: u32,
    bits_per_sample: u32,
    exponent_bits_per_sample: u32,
    intensity_target: f32,
    min_nits: f32,
    relative_to_max_display: i32,
    linear_below: f32,
    uses_original_profile: i32,
    have_preview: i32,
    have_animation: i32,
    orientation: i32,
    num_color_channels: u32,
    num_extra_channels: u32,
    alpha_bits: u32,
    alpha_exponent_bits: u32,
    alpha_premultiplied: i32,
    preview: [u32; 2],
    animation: [u32; 4],
    intrinsic_xsize: u32,
    intrinsic_ysize: u32,
    padding: [u8; 100],
}

/// `JxlColorEncoding`, only ever filled by libjxl: room to spare, double-aligned.
#[repr(C, align(8))]
struct ColorEncoding([u8; 256]);

/// `JxlPixelFormat`.
#[repr(C)]
struct PixelFormat {
    num_channels: u32,
    data_type: i32,
    endianness: i32,
    align: usize,
}
const TYPE_UINT8: i32 = 2;

/// The encoder's memory. It works through well over 100 MB a photo, which macOS's malloc and glibc
/// would both hold on to: its large blocks are mapped, used again by whichever encoder asks next,
/// and all returned once none is running.
#[cfg(unix)]
mod pages {
    use std::ffi::c_void;
    use std::sync::{Mutex, MutexGuard};

    /// libjxl's `JxlMemoryManager`.
    #[repr(C)]
    pub struct Manager {
        opaque: *mut c_void,
        alloc: unsafe extern "C" fn(*mut c_void, usize) -> *mut c_void,
        free: unsafe extern "C" fn(*mut c_void, *mut c_void),
    }
    // SAFETY: plain function pointers; the opaque pointer is null and unused.
    unsafe impl Sync for Manager {}

    pub static MANAGER: Manager = Manager { opaque: std::ptr::null_mut(), alloc, free };

    /// Mapped from this size up; smaller blocks are malloc's.
    const MAPPED: usize = 64 << 10;
    /// Precedes each block: its mapped length, or 0 for malloc's. Keeps malloc's alignment.
    const HEAD: usize = 16;

    /// Mapped blocks the encoders have freed, as length and address, and how many are running.
    struct Freed {
        blocks: Vec<(usize, usize)>,
        running: usize,
    }
    static FREED: Mutex<Freed> = Mutex::new(Freed { blocks: Vec::new(), running: 0 });

    fn freed() -> MutexGuard<'static, Freed> {
        FREED.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Held by each encoder: the last one to finish returns everything to the system.
    pub struct Running(());

    impl Running {
        pub fn new() -> Self {
            freed().running += 1;
            Self(())
        }
    }

    impl Drop for Running {
        fn drop(&mut self) {
            let blocks = {
                let mut freed = freed();
                freed.running -= 1;
                if freed.running > 0 {
                    return;
                }
                std::mem::take(&mut freed.blocks)
            };
            for (len, at) in blocks {
                // SAFETY: mapped by `alloc` at this length, and freed by its encoder.
                unsafe { libc::munmap(at as *mut c_void, len) };
            }
        }
    }

    /// Encoders running, and freed blocks waiting for them.
    #[cfg(test)]
    pub fn held() -> (usize, usize) {
        let freed = freed();
        (freed.running, freed.blocks.len())
    }

    /// Rounded up to an eighth of its size's power of two, so blocks of nearly one size stand in
    /// for each other.
    fn class(len: usize) -> usize {
        len.next_multiple_of((len.next_power_of_two() / 16).max(16 << 10))
    }

    unsafe extern "C" fn alloc(_: *mut c_void, size: usize) -> *mut c_void {
        let Some(len) = size.checked_add(HEAD).filter(|len| *len <= isize::MAX as usize / 2) else {
            return std::ptr::null_mut();
        };
        // SAFETY: the block is at least HEAD long and nobody else's; its head is written once.
        unsafe {
            let (at, mapped) = if len >= MAPPED {
                let len = class(len);
                let kept = {
                    let mut freed = freed();
                    let i = freed.blocks.iter().rposition(|b| b.0 == len);
                    i.map(|i| freed.blocks.swap_remove(i).1 as *mut c_void)
                };
                let at = kept.unwrap_or_else(|| {
                    let (rw, anon) = (libc::PROT_READ | libc::PROT_WRITE, libc::MAP_PRIVATE | libc::MAP_ANON);
                    let at = libc::mmap(std::ptr::null_mut(), len, rw, anon, -1, 0);
                    if at == libc::MAP_FAILED { std::ptr::null_mut() } else { at }
                });
                (at, len)
            } else {
                (libc::malloc(len), 0)
            };
            if at.is_null() {
                return at;
            }
            at.cast::<usize>().write(mapped);
            at.byte_add(HEAD)
        }
    }

    unsafe extern "C" fn free(_: *mut c_void, block: *mut c_void) {
        if block.is_null() {
            return;
        }
        // SAFETY: libjxl hands back only what `alloc` returned, so its head precedes it.
        unsafe {
            let at = block.byte_sub(HEAD);
            match at.cast::<usize>().read() {
                0 => libc::free(at),
                len => freed().blocks.push((len, at as usize)),
            }
        }
    }
}

struct Encoder {
    enc: *mut c_void,
    runner: *mut c_void,
    #[cfg(unix)]
    _running: pages::Running,
}

impl Drop for Encoder {
    fn drop(&mut self) {
        // SAFETY: both were created by libjxl and are used by nothing after this.
        unsafe {
            JxlEncoderDestroy(self.enc);
            if !self.runner.is_null() {
                JxlThreadParallelRunnerDestroy(self.runner);
            }
        }
    }
}

impl Encoder {
    fn new() -> Option<Self> {
        // SAFETY: plain libjxl calls; the encoder and runner are owned by the returned value.
        unsafe {
            #[cfg(unix)]
            let (memory, _running) = (std::ptr::from_ref(&pages::MANAGER).cast(), pages::Running::new());
            #[cfg(not(unix))]
            let memory = std::ptr::null();
            let enc = JxlEncoderCreate(memory);
            if enc.is_null() {
                return None;
            }
            let threads = JxlThreadParallelRunnerDefaultNumWorkerThreads().min(4);
            let e = Encoder {
                enc,
                runner: JxlThreadParallelRunnerCreate(std::ptr::null(), threads),
                #[cfg(unix)]
                _running,
            };
            if !e.runner.is_null() {
                JxlEncoderSetParallelRunner(e.enc, JxlThreadParallelRunner as *const c_void, e.runner);
            }
            Some(e)
        }
    }

    fn settings(&self, effort: i64) -> Option<*mut c_void> {
        // SAFETY: the encoder is live; libjxl owns the settings it hands back.
        unsafe {
            let settings = JxlEncoderFrameSettingsCreate(self.enc, std::ptr::null());
            (!settings.is_null()).then(|| {
                JxlEncoderFrameSettingsSetOption(settings, EFFORT, effort);
                settings
            })
        }
    }

    /// Closes the input and collects the encoded file.
    fn finish(self, hint: usize) -> Option<Vec<u8>> {
        // SAFETY: each call writes only within `out`'s length, which grows between calls.
        unsafe {
            JxlEncoderCloseInput(self.enc);
            let mut out = vec![0u8; hint.max(4096)];
            let mut written = 0usize;
            loop {
                let mut next = out.as_mut_ptr().add(written);
                let mut avail = out.len() - written;
                let status = JxlEncoderProcessOutput(self.enc, &mut next, &mut avail);
                written = out.len() - avail;
                match status {
                    SUCCESS => break,
                    NEED_MORE_OUTPUT => out.resize(out.len() * 2, 0),
                    _ => return None,
                }
            }
            out.truncate(written);
            Some(out)
        }
    }
}

/// A JPEG as JPEG XL that reconstructs it exactly. None if libjxl refuses it.
pub fn repack_jpeg(jpeg: &[u8]) -> Option<Vec<u8>> {
    let e = Encoder::new()?;
    // SAFETY: plain libjxl calls on a live encoder; `jpeg` outlives the call that reads it.
    unsafe {
        if JxlEncoderUseContainer(e.enc, 1) != SUCCESS || JxlEncoderStoreJPEGMetadata(e.enc, 1) != SUCCESS {
            return None;
        }
        let settings = e.settings(7)?;
        if JxlEncoderAddJPEGFrame(settings, jpeg.as_ptr(), jpeg.len()) != SUCCESS {
            return None;
        }
    }
    e.finish(jpeg.len() / 2)
}

/// 8-bit sRGB pixels (RGB or RGBA) as lossless JPEG XL.
pub fn lossless(pixels: &[u8], width: u32, height: u32, alpha: bool) -> Option<Vec<u8>> {
    let channels = if alpha { 4 } else { 3 };
    if pixels.len() != width as usize * height as usize * channels as usize {
        return None;
    }
    let e = Encoder::new()?;
    // SAFETY: the structs are libjxl's own layouts, initialised by libjxl before use; `pixels`
    // outlives the call that copies it.
    unsafe {
        let mut info = std::mem::MaybeUninit::<BasicInfo>::zeroed();
        JxlEncoderInitBasicInfo(info.as_mut_ptr());
        let mut info = info.assume_init();
        info.xsize = width;
        info.ysize = height;
        info.bits_per_sample = 8;
        info.uses_original_profile = 1;
        info.num_color_channels = 3;
        if alpha {
            info.num_extra_channels = 1;
            info.alpha_bits = 8;
        }
        if JxlEncoderSetBasicInfo(e.enc, &info) != SUCCESS {
            return None;
        }
        let mut color = ColorEncoding([0; 256]);
        JxlColorEncodingSetToSRGB(&mut color, 0);
        if JxlEncoderSetColorEncoding(e.enc, &color) != SUCCESS {
            return None;
        }
        // Effort 5: a 2560px screenshot in about 0.2 s; 7 costs half as much again for 3-4% more.
        let settings = e.settings(5)?;
        if JxlEncoderSetFrameLossless(settings, 1) != SUCCESS {
            return None;
        }
        let format = PixelFormat { num_channels: channels, data_type: TYPE_UINT8, endianness: 0, align: 0 };
        if JxlEncoderAddImageFrame(settings, &format, pixels.as_ptr().cast(), pixels.len()) != SUCCESS {
            return None;
        }
    }
    e.finish(pixels.len() / 8)
}

/// Butteraugli distance for compressed photo sends: the same median SSIMULACRA2 as JPEG q85 4:4:4
/// repacked, about 13% smaller.
const PHOTO_DISTANCE: f32 = 1.2;

/// 8-bit sRGB RGB pixels as lossy JPEG XL at [`PHOTO_DISTANCE`]. Camera photos go to the
/// in-house coder, several times quicker at the same size and quality.
pub fn photo(rgb: &[u8], width: u32, height: u32) -> Option<Vec<u8>> {
    if width == 0 || height == 0 || rgb.len() != width as usize * height as usize * 3 {
        return None;
    }
    if !vector_jxl::suits_lossy(rgb, width, height) {
        return photo_libjxl(rgb, width, height);
    }
    // Four is as far as libjxl goes here too: a send shouldn't take the whole machine.
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get().min(4));
    vector_jxl::encode_lossy(rgb, width, height, PHOTO_DISTANCE, threads).ok()
}

/// libjxl at effort 7, for the pictures the in-house coder does worse on.
fn photo_libjxl(rgb: &[u8], width: u32, height: u32) -> Option<Vec<u8>> {
    let e = Encoder::new()?;
    // SAFETY: the structs are libjxl's own layouts, initialised by libjxl before use; `rgb`
    // outlives the call that copies it.
    unsafe {
        let mut info = std::mem::MaybeUninit::<BasicInfo>::zeroed();
        JxlEncoderInitBasicInfo(info.as_mut_ptr());
        let mut info = info.assume_init();
        info.xsize = width;
        info.ysize = height;
        info.bits_per_sample = 8;
        info.uses_original_profile = 0;
        info.num_color_channels = 3;
        if JxlEncoderSetBasicInfo(e.enc, &info) != SUCCESS {
            return None;
        }
        let mut color = ColorEncoding([0; 256]);
        JxlColorEncodingSetToSRGB(&mut color, 0);
        if JxlEncoderSetColorEncoding(e.enc, &color) != SUCCESS {
            return None;
        }
        let settings = e.settings(7)?;
        if JxlEncoderSetFrameDistance(settings, PHOTO_DISTANCE) != SUCCESS {
            return None;
        }
        let format = PixelFormat { num_channels: 3, data_type: TYPE_UINT8, endianness: 0, align: 0 };
        if JxlEncoderAddImageFrame(settings, &format, rgb.as_ptr().cast(), rgb.len()) != SUCCESS {
            return None;
        }
    }
    e.finish(rgb.len() / 16)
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

/// The picture as it leaves this client: a JPEG or still PNG goes as its smaller, lossless JPEG XL.
pub fn outbound(mut pc: CachedCompressedImage) -> CachedCompressedImage {
    if pc.bytes.is_empty() {
        return pc;
    }
    let jxl = match pc.extension.as_str() {
        "jpg" | "jpeg" => repack_jpeg(&pc.bytes),
        "png" => from_png(&pc.bytes),
        _ => None,
    };
    if let Some(jxl) = jxl.filter(|j| j.len() < pc.bytes.len()) {
        pc.compressed_size = jxl.len() as u64;
        pc.bytes = Arc::new(jxl);
        pc.extension = "jxl".into();
    }
    pc
}

#[cfg(test)]
mod tests {
    #[cfg(unix)]
    #[test]
    fn encoders_share_their_memory_and_give_it_all_back() {
        let rgb: Vec<u8> = (0..640 * 480 * 3u32).map(|i| (i.wrapping_mul(2_654_435_761) >> 27) as u8 + (i / 9000) as u8).collect();
        let one = super::photo(&rgb, 640, 480).unwrap();
        std::thread::scope(|s| {
            for _ in 0..4 {
                s.spawn(|| assert!((0..3).all(|_| super::photo(&rgb, 640, 480).unwrap() == one)));
            }
        });
        // Other tests encode beside this one.
        let began = std::time::Instant::now();
        while super::pages::held() != (0, 0) {
            assert!(began.elapsed().as_secs() < 30, "still held: {:?}", super::pages::held());
            std::thread::yield_now();
        }
    }

    #[test]
    fn a_png_goes_lossless_with_its_alpha() {
        let img = image::RgbaImage::from_fn(300, 200, |x, y| image::Rgba([(x % 256) as u8, (y % 256) as u8, 40, ((x + y) % 256) as u8]));
        let jxl = super::lossless(img.as_raw(), 300, 200, true).expect("encodes");
        crate::jxldec::register();
        let back = image::ImageReader::new(std::io::Cursor::new(&jxl)).with_guessed_format().unwrap().decode().unwrap().to_rgba8();
        assert_eq!(back.as_raw(), img.as_raw());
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
        let repacked = super::repack_jpeg(&jpeg).unwrap();
        assert!(jxl.len() < repacked.len(), "{} >= {}", jxl.len(), repacked.len());
        crate::jxldec::register();
        let back = image::ImageReader::new(std::io::Cursor::new(&jxl)).with_guessed_format().unwrap().decode().unwrap().to_rgb8();
        assert_eq!(back.dimensions(), (w, h));
        let mse = back.as_raw().iter().zip(img.as_raw()).map(|(a, b)| (*a as f64 - *b as f64).powi(2)).sum::<f64>()
            / img.as_raw().len() as f64;
        let psnr = 10. * (255f64 * 255. / mse).log10();
        assert!(psnr > 34., "psnr {psnr:.1}");
        assert!(super::photo(img.as_raw(), w, h + 1).is_none());
    }

    #[test]
    fn a_jpeg_repacks_smaller_and_decodes_to_the_same_pixels() {
        let img = image::RgbImage::from_fn(320, 240, |x, y| image::Rgb([(x % 256) as u8, (y * 2 % 256) as u8, ((x ^ y) % 256) as u8]));
        let mut jpeg = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 85)
            .encode_image(&img)
            .unwrap();
        let jxl = super::repack_jpeg(&jpeg).expect("repacks");
        assert!(jxl.len() < jpeg.len(), "{} >= {}", jxl.len(), jpeg.len());
        crate::jxldec::register();
        let back = image::ImageReader::new(std::io::Cursor::new(&jxl)).with_guessed_format().unwrap().decode().unwrap().to_rgb8();
        let want = image::load_from_memory(&jpeg).unwrap().to_rgb8();
        assert_eq!(back.dimensions(), want.dimensions());
        let diffs: Vec<i32> = back.as_raw().iter().zip(want.as_raw()).map(|(a, b)| (*a as i32 - *b as i32).abs()).collect();
        let (max, mean) = (*diffs.iter().max().unwrap(), diffs.iter().sum::<i32>() as f64 / diffs.len() as f64);
        // Two decoders' IDCTs of the same coefficients: rounding is all that may differ.
        assert!(max <= 8 && mean < 1., "max {max}, mean {mean}");
    }
}
