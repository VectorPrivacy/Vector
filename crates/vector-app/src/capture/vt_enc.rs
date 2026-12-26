//! Instant replay's encoder on macOS: VideoToolbox's H.264, in hardware wherever the Mac has it.
//! BGRA goes in as it is; the session scales and converts on the GPU.

use std::ffi::c_void;
use std::ptr::{self, NonNull};
use std::sync::Mutex;

use objc2_core_foundation::{CFBoolean, CFDictionary, CFNumber, CFRetained, CFString, CFType};
use objc2_core_media::{
    CMFormatDescription, CMSampleBuffer, CMTime, CMTimeFlags, CMVideoFormatDescriptionGetH264ParameterSetAtIndex,
    kCMVideoCodecType_H264,
};
use objc2_core_video::{CVPixelBuffer, CVPixelBufferCreateWithBytes, kCVPixelFormatType_32BGRA};
use objc2_video_toolbox::{
    VTCompressionSession, VTEncodeInfoFlags, VTSessionSetProperty, kVTCompressionPropertyKey_AllowFrameReordering,
    kVTCompressionPropertyKey_AverageBitRate, kVTCompressionPropertyKey_ExpectedFrameRate,
    kVTCompressionPropertyKey_MaxKeyFrameIntervalDuration, kVTCompressionPropertyKey_ProfileLevel,
    kVTCompressionPropertyKey_RealTime, kVTEncodeFrameOptionKey_ForceKeyFrame, kVTProfileLevel_H264_High_AutoLevel,
};

/// Access units the session has handed back: Annex-B bytes and whether each is a keyframe.
type Outputs = Mutex<Vec<(Vec<u8>, bool)>>;

pub struct Encoder {
    session: CFRetained<VTCompressionSession>,
    out: Box<Outputs>,
    size: (usize, usize),
}

impl Encoder {
    /// None where VideoToolbox can't make one; the caller falls back to the software encoder.
    pub fn new(size: (usize, usize), kbps: u32, fps: u32, gop_secs: f32) -> Option<Encoder> {
        let out: Box<Outputs> = Box::default();
        let mut session: *mut VTCompressionSession = ptr::null_mut();
        // SAFETY: the refcon outlives the session, which is invalidated before `out` drops.
        let st = unsafe {
            VTCompressionSession::create(
                None,
                size.0 as i32,
                size.1 as i32,
                kCMVideoCodecType_H264,
                None,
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
        let gop = CFNumber::new_f64(f64::from(gop_secs));
        // SAFETY: VideoToolbox constants, valid for the process; each value outlives its call.
        unsafe {
            let s: &CFType = session.as_ref();
            let set = |k: &CFString, v: &CFType| VTSessionSetProperty(s, k, Some(v));
            set(kVTCompressionPropertyKey_RealTime, yes.as_ref());
            // The muxer writes no composition offsets: decode order must be display order.
            set(kVTCompressionPropertyKey_AllowFrameReordering, no.as_ref());
            set(kVTCompressionPropertyKey_ProfileLevel, kVTProfileLevel_H264_High_AutoLevel.as_ref());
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
            self.session.encode_frame(&pb, pts, unknown, props.as_deref().map(|d| d.as_opaque()), ptr::null_mut(), &mut flags)
        };
        drop(pb);
        if st != 0 {
            return None;
        }
        // SAFETY: a live session; returns once every frame given so far has come out.
        unsafe { self.session.complete_frames(pts) };
        let mut got = self.out.lock().ok()?;
        let mut is_key = None;
        for (au, k) in got.drain(..) {
            out.extend_from_slice(&au);
            is_key = Some(is_key.unwrap_or(false) || k);
        }
        is_key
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
    _: VTEncodeInfoFlags,
    sample: *mut CMSampleBuffer,
) {
    if status != 0 || sample.is_null() {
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
