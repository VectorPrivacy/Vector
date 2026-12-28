//! VideoToolbox's H.264 encoder, for instant replay and for calls. Replay's takes BGRA as it is,
//! the session scaling and converting on the GPU; a call's takes the I420 it already has.

use std::ffi::c_void;
use std::ptr::{self, NonNull};
use std::sync::Mutex;

use objc2_core_foundation::{CFBoolean, CFDictionary, CFNumber, CFRetained, CFString, CFType};
use objc2_core_media::{
    CMFormatDescription, CMSampleBuffer, CMTime, CMTimeFlags, CMVideoFormatDescriptionGetH264ParameterSetAtIndex,
    kCMVideoCodecType_H264,
};
use objc2_core_video::{
    CVPixelBuffer, CVPixelBufferCreate, CVPixelBufferCreateWithBytes, CVPixelBufferGetBaseAddressOfPlane,
    CVPixelBufferGetBytesPerRowOfPlane, CVPixelBufferLockBaseAddress, CVPixelBufferLockFlags, CVPixelBufferUnlockBaseAddress,
    kCVImageBufferColorPrimaries_SMPTE_C, kCVImageBufferTransferFunction_ITU_R_709_2, kCVImageBufferYCbCrMatrix_ITU_R_601_4,
    kCVPixelFormatType_32BGRA, kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange,
};
use objc2_video_toolbox::{
    VTCompressionSession, VTEncodeInfoFlags, VTSessionSetProperty, kVTCompressionPropertyKey_AllowFrameReordering,
    kVTCompressionPropertyKey_AverageBitRate, kVTCompressionPropertyKey_ColorPrimaries, kVTCompressionPropertyKey_ExpectedFrameRate,
    kVTCompressionPropertyKey_MaxKeyFrameIntervalDuration, kVTCompressionPropertyKey_ProfileLevel,
    kVTCompressionPropertyKey_RealTime, kVTCompressionPropertyKey_TransferFunction, kVTCompressionPropertyKey_YCbCrMatrix,
    kVTEncodeFrameOptionKey_ForceKeyFrame, kVTProfileLevel_H264_ConstrainedBaseline_AutoLevel, kVTProfileLevel_H264_High_AutoLevel,
    kVTVideoEncoderSpecification_EnableLowLatencyRateControl, kVTVideoEncoderSpecification_RequireHardwareAcceleratedVideoEncoder,
};

/// Access units the session has handed back: Annex-B bytes and whether each is a keyframe, and
/// empty for a picture its rate control dropped.
type Outputs = Mutex<Vec<(Vec<u8>, bool)>>;

pub struct Encoder {
    session: CFRetained<VTCompressionSession>,
    out: Box<Outputs>,
    size: (usize, usize),
}

// SAFETY: the session is only driven through `&mut self`; VideoToolbox synchronises its own threads.
unsafe impl Send for Encoder {}

impl Encoder {
    /// None where VideoToolbox can't make one; the caller falls back to the software encoder.
    pub fn new(size: (usize, usize), kbps: u32, fps: u32, gop_secs: f32) -> Option<Encoder> {
        Self::open(size, kbps, fps, Some(gop_secs))
    }

    /// A call's: hardware only (OpenH264 does better than VideoToolbox in software), a picture out
    /// for each in, keyframes only when asked, and the profile every peer's decoder takes. None
    /// where the Mac has no such encoder for this size.
    pub fn for_call(size: (usize, usize), kbps: u32, fps: u32) -> Option<Encoder> {
        Self::open(size, kbps, fps, None)
    }

    /// `gop_secs` is replay's keyframe interval; None opens a call's encoder.
    fn open(size: (usize, usize), kbps: u32, fps: u32, gop_secs: Option<f32>) -> Option<Encoder> {
        let call = gop_secs.is_none();
        // SAFETY: VideoToolbox constants, valid for the process.
        let spec = call.then(|| unsafe {
            CFDictionary::<CFString, CFType>::from_slices(
                &[kVTVideoEncoderSpecification_RequireHardwareAcceleratedVideoEncoder, kVTVideoEncoderSpecification_EnableLowLatencyRateControl],
                &[CFBoolean::new(true).as_ref(), CFBoolean::new(true).as_ref()],
            )
        });
        let out: Box<Outputs> = Box::default();
        let mut session: *mut VTCompressionSession = ptr::null_mut();
        // SAFETY: the refcon outlives the session, which is invalidated before `out` drops.
        let st = unsafe {
            VTCompressionSession::create(
                None,
                size.0 as i32,
                size.1 as i32,
                kCMVideoCodecType_H264,
                spec.as_deref().map(|d| d.as_opaque()),
                None,
                None,
                Some(encoded),
                &*out as *const Outputs as *mut c_void,
                NonNull::from(&mut session),
            )
        };
        let session = (st == 0).then(|| NonNull::new(session)).flatten()?;
        // SAFETY: created above with a retain count of one, handed over here.
        let session = unsafe { CFRetained::from_raw(session) };
        let yes = CFBoolean::new(true);
        let no = CFBoolean::new(false);
        let rate = CFNumber::new_i32((kbps.max(100) * 1000) as i32);
        let fps_n = CFNumber::new_i32(fps.max(1) as i32);
        let gop = CFNumber::new_f64(f64::from(gop_secs.unwrap_or(24.0 * 3600.0)));
        // SAFETY: VideoToolbox constants, valid for the process; each value outlives its call.
        unsafe {
            let s: &CFType = session.as_ref();
            let set = |k: &CFString, v: &CFType| VTSessionSetProperty(s, k, Some(v));
            set(kVTCompressionPropertyKey_RealTime, yes.as_ref());
            // The muxer writes no composition offsets: decode order must be display order.
            set(kVTCompressionPropertyKey_AllowFrameReordering, no.as_ref());
            let profile = if call { kVTProfileLevel_H264_ConstrainedBaseline_AutoLevel } else { kVTProfileLevel_H264_High_AutoLevel };
            set(kVTCompressionPropertyKey_ProfileLevel, profile.as_ref());
            if call {
                // What OpenH264 writes: BT.601, so every peer reads the colours alike.
                set(kVTCompressionPropertyKey_YCbCrMatrix, kCVImageBufferYCbCrMatrix_ITU_R_601_4.as_ref());
                set(kVTCompressionPropertyKey_ColorPrimaries, kCVImageBufferColorPrimaries_SMPTE_C.as_ref());
                set(kVTCompressionPropertyKey_TransferFunction, kCVImageBufferTransferFunction_ITU_R_709_2.as_ref());
            }
            set(kVTCompressionPropertyKey_AverageBitRate, rate.as_ref());
            set(kVTCompressionPropertyKey_ExpectedFrameRate, fps_n.as_ref());
            set(kVTCompressionPropertyKey_MaxKeyFrameIntervalDuration, gop.as_ref());
            session.prepare_to_encode_frames();
        }
        Some(Encoder { session, out, size })
    }

    pub fn size(&self) -> (usize, usize) {
        self.size
    }

    /// A new bitrate and frame rate from the next picture on, with no new stream.
    pub fn set_rate(&mut self, kbps: u32, fps: u32) -> bool {
        let rate = CFNumber::new_i32((kbps.max(50) * 1000) as i32);
        let fps = CFNumber::new_i32(fps.max(1) as i32);
        // SAFETY: a live session and VideoToolbox constants; each value outlives its call.
        unsafe {
            let s: &CFType = self.session.as_ref();
            VTSessionSetProperty(s, kVTCompressionPropertyKey_AverageBitRate, Some(rate.as_ref())) == 0
                && VTSessionSetProperty(s, kVTCompressionPropertyKey_ExpectedFrameRate, Some(fps.as_ref())) == 0
        }
    }

    /// One packed I420 picture of the session's own size, as `encode`.
    /// `Some(None)` is a picture its rate control dropped, None a session that has failed.
    pub fn encode_i420(&mut self, pic: &[u8], at_us: u64, key: bool, out: &mut Vec<u8>) -> Option<Option<bool>> {
        let (w, h) = self.size;
        let (cw, ch) = (w / 2, h / 2);
        if w == 0 || h == 0 || pic.len() < w * h + 2 * cw * ch {
            return None;
        }
        let mut pb: *mut CVPixelBuffer = ptr::null_mut();
        // SAFETY: CoreVideo allocates the planes; `pb` receives an owned reference.
        let st = unsafe {
            CVPixelBufferCreate(None, w, h, kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange, None, NonNull::from(&mut pb))
        };
        // SAFETY: created above with a retain count of one, handed over here.
        let pb = unsafe { CFRetained::from_raw((st == 0).then(|| NonNull::new(pb)).flatten()?) };
        // SAFETY: a live buffer, unlocked below.
        if unsafe { CVPixelBufferLockBaseAddress(&pb, CVPixelBufferLockFlags(0)) } != 0 {
            return None;
        }
        let (y, uv) = pic.split_at(w * h);
        let (u, v) = uv.split_at(cw * ch);
        let plane = |i: usize, rows: usize, width: usize| {
            let base = CVPixelBufferGetBaseAddressOfPlane(&pb, i).cast::<u8>();
            let stride = CVPixelBufferGetBytesPerRowOfPlane(&pb, i);
            // SAFETY: a locked plane of `rows` rows, `stride` bytes each.
            (!base.is_null() && stride >= width).then(|| (unsafe { std::slice::from_raw_parts_mut(base, stride * rows) }, stride))
        };
        let filled = (|| {
            let (luma, stride) = plane(0, h, w)?;
            for (to, from) in luma.chunks_mut(stride).zip(y.chunks_exact(w)) {
                to[..w].copy_from_slice(from);
            }
            let (chroma, stride) = plane(1, ch, cw * 2)?;
            for ((to, u), v) in chroma.chunks_mut(stride).zip(u.chunks_exact(cw)).zip(v.chunks_exact(cw)) {
                for ((to, &u), &v) in to.chunks_exact_mut(2).zip(u).zip(v) {
                    to[0] = u;
                    to[1] = v;
                }
            }
            Some(())
        })();
        // SAFETY: locked above.
        unsafe { CVPixelBufferUnlockBaseAddress(&pb, CVPixelBufferLockFlags(0)) };
        filled?;
        self.push(&pb, at_us, key, out)
    }

    /// One BGRA picture, taken over without a copy; appends its access unit to `out` and says
    /// whether it is a keyframe. None when the session dropped it.
    pub fn encode(&mut self, bgra: Vec<u8>, w: usize, h: usize, stride: usize, at_us: u64, key: bool, out: &mut Vec<u8>) -> Option<bool> {
        if bgra.len() < stride * h || w == 0 || h == 0 {
            return None;
        }
        let mut owned = std::mem::ManuallyDrop::new(bgra);
        let (base, len, cap) = (owned.as_mut_ptr(), owned.len(), owned.capacity());
        let keep = Box::into_raw(Box::new((len, cap)));
        let mut pb: *mut CVPixelBuffer = ptr::null_mut();
        // SAFETY: the pixels stay put until `release` rebuilds and frees the vector.
        let st = unsafe {
            CVPixelBufferCreateWithBytes(
                None,
                w,
                h,
                kCVPixelFormatType_32BGRA,
                NonNull::new(base.cast::<c_void>())?,
                stride,
                Some(release),
                keep.cast::<c_void>(),
                None,
                NonNull::from(&mut pb),
            )
        };
        let Some(pb) = (st == 0).then(|| NonNull::new(pb)).flatten() else {
            // SAFETY: creation failed, so `release` never runs: the vector is ours to free.
            unsafe {
                drop(Box::from_raw(keep));
                drop(Vec::from_raw_parts(base, len, cap));
            }
            return None;
        };
        // SAFETY: created above with a retain count of one, handed over here.
        let pb = unsafe { CFRetained::from_raw(pb) };
        self.push(&pb, at_us, key, out).flatten()
    }

    fn push(&mut self, pb: &CVPixelBuffer, at_us: u64, key: bool, out: &mut Vec<u8>) -> Option<Option<bool>> {
        let props = key.then(|| {
            // SAFETY: a VideoToolbox constant, valid for the process.
            let k = unsafe { kVTEncodeFrameOptionKey_ForceKeyFrame };
            CFDictionary::<CFString, CFType>::from_slices(&[k], &[CFBoolean::new(true).as_ref()])
        });
        // SAFETY: CoreMedia time arithmetic on plain values.
        let pts = unsafe { CMTime::new(at_us as i64, 1_000_000) };
        let unknown = CMTime { value: 0, timescale: 0, flags: CMTimeFlags(0), epoch: 0 };
        let mut flags = VTEncodeInfoFlags(0);
        // SAFETY: a live session and buffer; the dictionary outlives the call.
        let st = unsafe {
            self.session.encode_frame(pb, pts, unknown, props.as_deref().map(|d| d.as_opaque()), ptr::null_mut(), &mut flags)
        };
        if st != 0 {
            return None;
        }
        // SAFETY: a live session; returns once every frame given so far has come out.
        unsafe { self.session.complete_frames(pts) };
        let mut got = self.out.lock().ok()?;
        let mut made = None;
        for (au, k) in got.drain(..) {
            let key = made.get_or_insert(None);
            if !au.is_empty() {
                out.extend_from_slice(&au);
                *key = Some(key.unwrap_or(false) || k);
            }
        }
        made
    }
}

impl Drop for Encoder {
    fn drop(&mut self) {
        // SAFETY: stops callbacks before the outputs they write to are freed.
        unsafe { self.session.invalidate() };
    }
}

unsafe extern "C-unwind" fn release(refcon: *mut c_void, base: *const c_void) { // i18n-exempt: an ABI name
    // SAFETY: `refcon` is the boxed length and capacity of the vector at `base`, given once.
    unsafe {
        let (len, cap) = *Box::from_raw(refcon.cast::<(usize, usize)>());
        drop(Vec::from_raw_parts(base as *mut u8, len, cap));
    }
}

const START: [u8; 4] = [0, 0, 0, 1];

unsafe extern "C-unwind" fn encoded( // i18n-exempt: an ABI name
    refcon: *mut c_void,
    _frame: *mut c_void,
    status: i32,
    flags: VTEncodeInfoFlags,
    sample: *mut CMSampleBuffer,
) {
    if status != 0 {
        return;
    }
    if sample.is_null() || flags.0 & VTEncodeInfoFlags::FrameDropped.0 != 0 {
        // SAFETY: `refcon` is the encoder's boxed outputs, as below.
        if let Ok(mut o) = unsafe { &*(refcon as *const Outputs) }.lock() {
            o.push((Vec::new(), false));
        }
        return;
    }
    // SAFETY: `refcon` is the encoder's boxed outputs, alive until the session is invalidated;
    // VideoToolbox lends the sample for the call.
    let (out, sample) = unsafe { (&*(refcon as *const Outputs), &*sample) };
    // SAFETY: reads of a sample VideoToolbox made.
    let (Some(block), format) = (unsafe { sample.data_buffer() }, unsafe { sample.format_description() }) else { return };
    // SAFETY: as above.
    let len = unsafe { block.data_length() };
    let mut avcc = vec![0u8; len];
    let Some(dst) = NonNull::new(avcc.as_mut_ptr().cast::<c_void>()) else { return };
    // SAFETY: `avcc` holds `len` bytes.
    if len == 0 || unsafe { block.copy_data_bytes(0, len, dst) } != 0 {
        return;
    }
    let (sets, prefix) = format.as_deref().map_or((Vec::new(), 4), params);
    let mut au = Vec::with_capacity(len + 64);
    let mut key = false;
    let mut i = 0;
    while i + prefix <= avcc.len() {
        let n = avcc[i..i + prefix].iter().fold(0usize, |a, &b| a << 8 | usize::from(b));
        i += prefix;
        if n == 0 || i + n > avcc.len() {
            break;
        }
        let nal = &avcc[i..i + n];
        key |= nal[0] & 0x1f == 5;
        au.extend_from_slice(&START);
        au.extend_from_slice(nal);
        i += n;
    }
    if au.is_empty() {
        return;
    }
    if key {
        // Each keyframe opens with the parameter sets, ahead of its SEI, so a clip may start at any of them.
        let mut head = Vec::with_capacity(au.len() + sets.iter().map(|s| s.len() + 4).sum::<usize>());
        for s in &sets {
            head.extend_from_slice(&START);
            head.extend_from_slice(s);
        }
        head.extend_from_slice(&au);
        au = head;
    }
    if let Ok(mut o) = out.lock() {
        o.push((au, key));
    }
}

/// The format's SPS and PPS, and how many bytes prefix each NAL unit's length.
fn params(f: &CMFormatDescription) -> (Vec<Vec<u8>>, usize) {
    let mut count = 0usize;
    let mut prefix: std::ffi::c_int = 4;
    // SAFETY: counts only; null outputs are allowed.
    let st = unsafe { CMVideoFormatDescriptionGetH264ParameterSetAtIndex(f, 0, ptr::null_mut(), ptr::null_mut(), &mut count, &mut prefix) };
    if st != 0 {
        return (Vec::new(), 4);
    }
    let mut sets = Vec::with_capacity(count);
    for i in 0..count {
        let (mut p, mut n) = (ptr::null::<u8>(), 0usize);
        // SAFETY: the pointer is into `f`, which outlives this copy.
        let st = unsafe { CMVideoFormatDescriptionGetH264ParameterSetAtIndex(f, i, &mut p, &mut n, ptr::null_mut(), ptr::null_mut()) };
        if st == 0 && !p.is_null() && n > 0 {
            // SAFETY: CoreMedia reports `n` bytes at `p`.
            sets.push(unsafe { std::slice::from_raw_parts(p, n) }.to_vec());
        }
    }
    (sets, usize::try_from(prefix).ok().filter(|p| matches!(p, 1 | 2 | 4)).unwrap_or(4))
}
