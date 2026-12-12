//! Hardware H.264, HEVC and AV1 decoding through VideoToolbox, into IOSurface-backed pixel
//! buffers a compositor layer can show as they are, or BGRA scaled on the GPU.

use std::ffi::c_void;
use std::ptr::{self, NonNull};
use std::sync::Mutex;
use std::time::Duration;
use web_time::Instant;

use objc2_core_foundation::{CFBoolean, CFData, CFDictionary, CFNumber, CFRetained, CFString, CFType, kCFAllocatorNull};
use objc2_core_media::{
    CMBlockBuffer, CMFormatDescription, CMSampleBuffer, CMTime, CMVideoFormatDescriptionCreate,
    kCMFormatDescriptionExtension_SampleDescriptionExtensionAtoms, kCMVideoCodecType_AV1, kCMVideoCodecType_H264,
    kCMVideoCodecType_HEVC,
};
use objc2_core_video::{
    CVImageBuffer, CVPixelBuffer, CVPixelBufferGetBaseAddressOfPlane, CVPixelBufferGetBytesPerRowOfPlane,
    CVPixelBufferGetHeight, CVPixelBufferGetHeightOfPlane, CVPixelBufferGetPixelFormatType, CVPixelBufferGetPlaneCount,
    CVPixelBufferGetWidth, CVPixelBufferLockBaseAddress, CVPixelBufferLockFlags, CVPixelBufferUnlockBaseAddress,
    kCVPixelBufferHeightKey, kCVPixelBufferIOSurfacePropertiesKey, kCVPixelBufferMetalCompatibilityKey,
    kCVPixelBufferWidthKey, kCVPixelFormatType_32BGRA, kCVPixelBufferPixelFormatTypeKey, kCVPixelFormatType_420YpCbCr8BiPlanarFullRange,
    kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange, kCVPixelFormatType_420YpCbCr10BiPlanarFullRange,
    kCVPixelFormatType_420YpCbCr10BiPlanarVideoRange,
};
use objc2_video_toolbox::{
    VTDecodeFrameFlags, VTDecodeInfoFlags, VTDecompressionOutputCallbackRecord, VTDecompressionSession,
    VTIsHardwareDecodeSupported, kVTVideoDecoderSpecification_RequireHardwareAcceleratedVideoDecoder,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Codec {
    H264,
    Hevc,
    Av1,
}

impl Codec {
    fn fourcc(self) -> u32 {
        match self {
            Codec::H264 => kCMVideoCodecType_H264,
            Codec::Hevc => kCMVideoCodecType_HEVC,
            Codec::Av1 => kCMVideoCodecType_AV1,
        }
    }

    /// Whether this Mac decodes it in hardware: AV1 only from M3 on.
    pub fn hardware(self) -> bool {
        // SAFETY: a plain query.
        unsafe { VTIsHardwareDecodeSupported(self.fourcc()) }
    }
}

/// Loads the decoders' frameworks, 12-15 ms on the first query, ahead of the first picture.
pub fn prewarm() {
    // spawn-detached: asks the OS about its decoders; no account state.
    let _ = crate::thread::Builder::new().name("vt-warm".into()).spawn(|| {
        Codec::Hevc.hardware();
        Codec::Av1.hardware();
    });
}

/// A decoded picture, retained.
#[derive(Clone)]
pub struct Buffer(CFRetained<CVPixelBuffer>);

// SAFETY: CoreVideo buffers are reference counted thread-safely, and only read once decoded.
unsafe impl Send for Buffer {}
unsafe impl Sync for Buffer {}

impl Buffer {
    pub fn pixel_buffer(&self) -> &CVPixelBuffer {
        &self.0
    }

    /// Bit depth and full range for the bi-planar 4:2:0 layouts asked of the decoder.
    pub fn layout(&self) -> Option<(u8, bool)> {
        let kind = CVPixelBufferGetPixelFormatType(self.pixel_buffer());
        KINDS.iter().find(|(k, _, _)| *k == kind).map(|&(_, d, f)| (d, f))
    }

    /// The retained buffer, for a renderer to read on the GPU.
    pub fn retained(&self) -> CFRetained<CVPixelBuffer> {
        self.0.clone()
    }

    /// A BGRA buffer's rows packed into `out`, `width` by `height`; false for any other shape.
    pub fn copy_bgra(&self, width: usize, height: usize, out: &mut [u8]) -> bool {
        let pb = self.pixel_buffer();
        if CVPixelBufferGetPixelFormatType(pb) != kCVPixelFormatType_32BGRA
            || CVPixelBufferGetWidth(pb) != width
            || CVPixelBufferGetHeight(pb) != height
            || out.len() < width * height * 4
        {
            return false;
        }
        // SAFETY: a live buffer, unlocked below.
        if unsafe { CVPixelBufferLockBaseAddress(pb, CVPixelBufferLockFlags::ReadOnly) } != 0 {
            return false;
        }
        let base = CVPixelBufferGetBaseAddressOfPlane(pb, 0);
        let base = if base.is_null() { objc2_core_video::CVPixelBufferGetBaseAddress(pb) } else { base };
        let stride = objc2_core_video::CVPixelBufferGetBytesPerRow(pb);
        if !base.is_null() {
            for y in 0..height {
                // SAFETY: row `y` of a mapped buffer `stride` bytes a row, `width * 4` of them pixels.
                let row = unsafe { std::slice::from_raw_parts((base as *const u8).add(y * stride), width * 4) };
                out[y * width * 4..(y + 1) * width * 4].copy_from_slice(row);
            }
        }
        // SAFETY: locked above.
        unsafe { CVPixelBufferUnlockBaseAddress(pb, CVPixelBufferLockFlags::ReadOnly) };
        !base.is_null()
    }
}

/// Decoded pictures by the index they were sent with.
type Outputs = Mutex<Vec<(usize, Option<Buffer>)>>;

pub struct Session {
    session: CFRetained<VTDecompressionSession>,
    format: CFRetained<CMFormatDescription>,
    out: Box<Outputs>,
}

// SAFETY: the session is only driven through `&mut self`; VideoToolbox synchronises its own threads.
unsafe impl Send for Session {}

type Key = (Codec, Box<[u8]>, u32, u32);

/// Idle sessions, newest last. Setting one up costs 2-15 ms, and a camera's photos share a format;
/// they hold no account data, so one pool serves the process.
static OPENED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static OPENED_MAX: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Decoder sessions opened since the last call, the largest picture among them in pixels, and
/// how many the pool holds now. For the memory census.
pub fn census_take() -> (u64, u64, usize) {
    use std::sync::atomic::Ordering::Relaxed;
    (OPENED.swap(0, Relaxed), OPENED_MAX.swap(0, Relaxed), POOL.lock().map_or(0, |p| p.len()))
}

static POOL: Mutex<Vec<(Key, Session, Instant)>> = Mutex::new(Vec::new());
/// Whether a thread is waiting to drop idle sessions; changed under `POOL`'s lock.
static REAPING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
const KEEP: usize = 2;
const IDLE: Duration = Duration::from_secs(10);

/// A session for one picture, back in the pool when dropped unless a frame failed in it.
pub struct Lease {
    key: Key,
    session: Option<Session>,
    failed: bool,
}

impl Lease {
    /// `config` is the `hvcC` or `av1C` box payload; None where the hardware cannot take it.
    pub fn new(codec: Codec, config: &[u8], width: u32, height: u32) -> Option<Lease> {
        let key: Key = (codec, config.into(), width, height);
        let pooled = POOL.lock().ok().and_then(|mut pool| {
            let at = pool.iter().rposition(|(k, _, _)| *k == key)?;
            Some(pool.remove(at).1)
        });
        let session = match pooled {
            Some(s) => s,
            None => Session::new(codec, config, width, height)?,
        };
        Some(Lease { key, session: Some(session), failed: false })
    }

    /// Several independent samples, sent together so the engine pipelines them, out in order.
    pub fn decode_all(&mut self, samples: &[&[u8]]) -> Vec<Option<Buffer>> {
        let Some(session) = self.session.as_mut() else { return samples.iter().map(|_| None).collect() };
        let got = session.decode_all(samples);
        self.failed |= got.iter().any(Option::is_none);
        got
    }
}

impl Drop for Lease {
    fn drop(&mut self) {
        let Some(session) = self.session.take().filter(|_| !self.failed) else { return };
        let Ok(mut pool) = POOL.lock() else { return };
        let (codec, w, h) = (self.key.0, self.key.2, self.key.3);
        pool.push(((codec, std::mem::take(&mut self.key.1), w, h), session, Instant::now()));
        // Invalidating waits on the engine, so the evicted session goes after the lock does.
        let evicted = (pool.len() > KEEP).then(|| pool.remove(0));
        if !REAPING.swap(true, std::sync::atomic::Ordering::Relaxed) {
            let reaper = crate::thread::Builder::new().name("vt-pool".into()).spawn(reap);
            if reaper.is_err() {
                REAPING.store(false, std::sync::atomic::Ordering::Relaxed);
            }
        }
        drop(pool);
        drop(evicted);
    }
}

/// Drops sessions idle for `IDLE`, until none are left.
fn reap() {
    loop {
        let (idle, wait) = {
            let Ok(mut pool) = POOL.lock() else { return };
            let (idle, live): (Vec<_>, Vec<_>) = pool.drain(..).partition(|(_, _, at)| at.elapsed() >= IDLE);
            *pool = live;
            match pool.iter().map(|(_, _, at)| *at).min() {
                Some(oldest) => (idle, Some(IDLE.saturating_sub(oldest.elapsed()))),
                None => {
                    REAPING.store(false, std::sync::atomic::Ordering::Relaxed);
                    (idle, None)
                }
            }
        };
        drop(idle);
        let Some(wait) = wait else { return };
        std::thread::sleep(wait + Duration::from_millis(50));
    }
}

unsafe extern "C-unwind" fn decoded( // i18n-exempt: an ABI name
    refcon: *mut c_void,
    frame: *mut c_void,
    status: i32,
    _: VTDecodeInfoFlags,
    image: *mut CVImageBuffer,
    _: CMTime,
    _: CMTime,
) {
    // SAFETY: `refcon` is the session's boxed outputs, alive until the session is invalidated.
    let out = unsafe { &*(refcon as *const Outputs) };
    // SAFETY: VideoToolbox lends the buffer for the call; retaining keeps it.
    let buf = (status == 0).then(|| NonNull::new(image)).flatten().map(|p| Buffer(unsafe { CFRetained::retain(p) }));
    if let Ok(mut o) = out.lock() {
        o.push((frame as usize, buf));
    }
}

/// The bi-planar 4:2:0 layouts read back: format, depth, full range.
const KINDS: [(u32, u8, bool); 4] = [
    (kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange, 8, false),
    (kCVPixelFormatType_420YpCbCr8BiPlanarFullRange, 8, true),
    (kCVPixelFormatType_420YpCbCr10BiPlanarVideoRange, 10, false),
    (kCVPixelFormatType_420YpCbCr10BiPlanarFullRange, 10, true),
];

/// 4:2:0 at 8 or 10 bits from the codec's configuration box, the one shape asked of the hardware.
fn plain_420(codec: Codec, config: &[u8]) -> bool {
    match codec {
        // avcC: version 1, then a 4:2:0 profile (Baseline, Main, Extended, High, High 10).
        Codec::H264 => config.len() > 6 && config[0] == 1 && matches!(config[1], 66 | 77 | 88 | 100 | 110),
        Codec::Hevc => config.len() > 18 && config[16] & 3 == 1 && matches!(config[17] & 7, 0 | 2) && config[17] & 7 == config[18] & 7,
        Codec::Av1 => config.len() > 2 && config[2] & 0x3C == 0x0C,
    }
}

impl Session {
    /// `config` is the `avcC`, `hvcC` or `av1C` box payload; None where the hardware cannot take it.
    pub fn new(codec: Codec, config: &[u8], width: u32, height: u32) -> Option<Session> {
        Self::open(codec, config, width, height, None)
    }

    /// As [`Session::new`], its pictures BGRA at `out`, scaled and converted by the GPU with the
    /// stream's own colour matrix and range.
    pub fn scaled(codec: Codec, config: &[u8], width: u32, height: u32, out: (u32, u32)) -> Option<Session> {
        Self::open(codec, config, width, height, Some(out))
    }

    fn open(codec: Codec, config: &[u8], width: u32, height: u32, bgra: Option<(u32, u32)>) -> Option<Session> {
        OPENED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        OPENED_MAX.fetch_max(width as u64 * height as u64, std::sync::atomic::Ordering::Relaxed);
        if !codec.hardware() || !plain_420(codec, config) || width == 0 || height == 0 {
            return None;
        }
        // SAFETY: CoreFoundation constants, valid for the process.
        let (atoms_key, hw_key, fmt_key, io_key, metal_key) = unsafe {
            (
                kCMFormatDescriptionExtension_SampleDescriptionExtensionAtoms,
                kVTVideoDecoderSpecification_RequireHardwareAcceleratedVideoDecoder,
                kCVPixelBufferPixelFormatTypeKey,
                kCVPixelBufferIOSurfacePropertiesKey,
                kCVPixelBufferMetalCompatibilityKey,
            )
        };
        let name = CFString::from_static_str(match codec {
            Codec::H264 => "avcC", // i18n-exempt: a box type
            Codec::Hevc => "hvcC", // i18n-exempt: a box type
            Codec::Av1 => "av1C",  // i18n-exempt: a box type
        });
        let data = CFData::from_bytes(config);
        let atoms = CFDictionary::<CFString, CFType>::from_slices(&[&name], &[data.as_ref()]);
        let ext = CFDictionary::<CFString, CFType>::from_slices(&[atoms_key], &[atoms.as_ref()]);
        let mut fmt: *const CMFormatDescription = ptr::null();
        // SAFETY: the dictionary outlives the call, which copies it; `fmt` receives an owned reference.
        let st = unsafe {
            CMVideoFormatDescriptionCreate(None, codec.fourcc(), width as i32, height as i32, Some(ext.as_opaque()), NonNull::from(&mut fmt))
        };
        let format = (st == 0).then(|| NonNull::new(fmt as *mut CMFormatDescription)).flatten()?;
        // SAFETY: created above with a retain count of one, handed over here.
        let format = unsafe { CFRetained::from_raw(format) };
        let spec = CFDictionary::<CFString, CFType>::from_slices(&[hw_key], &[CFBoolean::new(true).as_ref()]);
        // The stream's own layout, each range: the decoder picks the one it makes without converting.
        let kinds: Vec<CFRetained<CFNumber>> = KINDS.iter().map(|&(k, _, _)| CFNumber::new_i32(k as i32)).collect();
        let kinds = objc2_core_foundation::CFArray::<CFNumber>::from_retained_objects(&kinds);
        let none = CFDictionary::<CFString, CFType>::from_slices(&[], &[]);
        let attrs = match bgra {
            None => CFDictionary::<CFString, CFType>::from_slices(
                &[fmt_key, io_key, metal_key],
                &[kinds.as_ref(), none.as_ref(), CFBoolean::new(true).as_ref()],
            ),
            Some((w, h)) => {
                // SAFETY: CoreVideo constants, valid for the process.
                let (w_key, h_key) = unsafe { (kCVPixelBufferWidthKey, kCVPixelBufferHeightKey) };
                let (fmt, w, h) = (CFNumber::new_i32(kCVPixelFormatType_32BGRA as i32), CFNumber::new_i32(w as i32), CFNumber::new_i32(h as i32));
                CFDictionary::<CFString, CFType>::from_slices(
                    &[fmt_key, w_key, h_key, io_key],
                    &[fmt.as_ref(), w.as_ref(), h.as_ref(), none.as_ref()],
                )
            }
        };
        let out: Box<Outputs> = Box::default();
        let record = VTDecompressionOutputCallbackRecord {
            decompressionOutputCallback: Some(decoded),
            decompressionOutputRefCon: &*out as *const Outputs as *mut c_void,
        };
        let mut session: *mut VTDecompressionSession = ptr::null_mut();
        // SAFETY: every dictionary outlives the call; the refcon outlives the session (dropped after it).
        let st = unsafe {
            VTDecompressionSession::create(None, &format, Some(spec.as_opaque()), Some(attrs.as_opaque()), &record, NonNull::from(&mut session))
        };
        let session = (st == 0).then(|| NonNull::new(session)).flatten()?;
        // SAFETY: created above with a retain count of one, handed over here.
        let session = unsafe { CFRetained::from_raw(session) };
        Some(Session { session, format, out })
    }

    /// One sample, its picture once decoded.
    pub fn decode(&mut self, sample: &[u8]) -> Option<Buffer> {
        self.decode_all(&[sample]).pop().flatten()
    }

    fn decode_all(&mut self, samples: &[&[u8]]) -> Vec<Option<Buffer>> {
        if let Ok(mut o) = self.out.lock() {
            o.clear();
        }
        for (i, s) in samples.iter().enumerate() {
            let Some(sample) = self.sample(s) else { continue };
            let flags = if samples.len() > 1 { VTDecodeFrameFlags::Frame_EnableAsynchronousDecompression } else { VTDecodeFrameFlags(0) };
            // SAFETY: the sample's memory stays borrowed until the wait below returns.
            unsafe { self.session.decode_frame(&sample, flags, i as *mut c_void, ptr::null_mut()) };
        }
        // SAFETY: a live session.
        unsafe { self.session.wait_for_asynchronous_frames() };
        let mut got: Vec<Option<Buffer>> = (0..samples.len()).map(|_| None).collect();
        if let Ok(mut o) = self.out.lock() {
            for (i, b) in o.drain(..) {
                if let Some(slot) = got.get_mut(i) {
                    *slot = b;
                }
            }
        }
        got
    }

    /// A sample buffer over `data` without copying it.
    fn sample(&self, data: &[u8]) -> Option<CFRetained<CMSampleBuffer>> {
        if data.is_empty() {
            return None;
        }
        let mut block: *mut CMBlockBuffer = ptr::null_mut();
        // SAFETY: the null allocator never frees the borrowed memory; VideoToolbox only reads it.
        let st = unsafe {
            CMBlockBuffer::create_with_memory_block(
                None,
                data.as_ptr() as *mut c_void,
                data.len(),
                kCFAllocatorNull,
                ptr::null(),
                0,
                data.len(),
                0,
                NonNull::from(&mut block),
            )
        };
        // SAFETY: created with a retain count of one, handed over here.
        let block = unsafe { CFRetained::from_raw((st == 0).then(|| NonNull::new(block)).flatten()?) };
        let mut sample: *mut CMSampleBuffer = ptr::null_mut();
        let size = data.len();
        // SAFETY: the block and format outlive the call; one sample of `size` bytes, no timing.
        let st = unsafe {
            CMSampleBuffer::create_ready(None, Some(&block), Some(&self.format), 1, 0, ptr::null(), 1, &size, NonNull::from(&mut sample))
        };
        // SAFETY: as above.
        Some(unsafe { CFRetained::from_raw((st == 0).then(|| NonNull::new(sample)).flatten()?) })
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        // SAFETY: stops callbacks before the outputs they write to are freed.
        unsafe { self.session.invalidate() };
    }
}

/// A buffer's planes, mapped for reading while this lives.
pub struct Locked {
    buf: Buffer,
    pub width: usize,
    pub height: usize,
    pub depth: u8,
    pub full: bool,
}

impl Locked {
    /// None for any layout but the bi-planar 4:2:0 ones asked for.
    pub fn new(buf: Buffer) -> Option<Locked> {
        let pb = buf.pixel_buffer();
        let kind = CVPixelBufferGetPixelFormatType(pb);
        let (_, depth, full) = *KINDS.iter().find(|(k, _, _)| *k == kind)?;
        if CVPixelBufferGetPlaneCount(pb) != 2 {
            return None;
        }
        // SAFETY: a live buffer; unlocked on drop.
        if unsafe { CVPixelBufferLockBaseAddress(pb, CVPixelBufferLockFlags::ReadOnly) } != 0 {
            return None;
        }
        let (width, height) = (CVPixelBufferGetWidth(pb), CVPixelBufferGetHeight(pb));
        Some(Locked { buf, width, height, depth, full })
    }

    /// Plane 0 (luma) or 1 (interleaved CbCr) and its stride in bytes. 10-bit samples sit in the
    /// top bits of two little-endian bytes.
    pub fn plane(&self, i: usize) -> &[u8] {
        let pb = self.buf.pixel_buffer();
        let base = CVPixelBufferGetBaseAddressOfPlane(pb, i);
        let stride = CVPixelBufferGetBytesPerRowOfPlane(pb, i);
        let rows = CVPixelBufferGetHeightOfPlane(pb, i);
        if base.is_null() {
            return &[];
        }
        // SAFETY: the base address is mapped for `stride * rows` bytes while the lock holds.
        unsafe { std::slice::from_raw_parts(base as *const u8, stride * rows) }
    }

    pub fn stride(&self, i: usize) -> usize {
        CVPixelBufferGetBytesPerRowOfPlane(self.buf.pixel_buffer(), i)
    }
}

impl Drop for Locked {
    fn drop(&mut self) {
        // SAFETY: locked read-only in `new`.
        unsafe { CVPixelBufferUnlockBaseAddress(self.buf.pixel_buffer(), CVPixelBufferLockFlags::ReadOnly) };
    }
}
