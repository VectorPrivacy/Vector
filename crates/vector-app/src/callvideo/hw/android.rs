//! MediaCodec, through the NDK: the phone's own H.264 encoder and decoder, fed and read a buffer
//! at a time and never waited on.

use std::ffi::{CStr, c_char, c_void};
use std::ptr::{self, NonNull};

use vector_core::calls::h264::{Coded, Hardware, HardwareEncoders};
use vector_core::calls::wire::{MAX_VIDEO_FRAME, VideoKind};

use super::{Decoder, Shown, yuv};

/// 16: what every phone's encoder must take. Many shear or refuse anything between.
pub const ENCODERS: Option<HardwareEncoders> = Some(HardwareEncoders { open: open_encoder, align: 16 });

const AVC: &CStr = c"video/avc";
/// MediaCodecInfo's colour formats: planar (I420), semi-planar (NV12), and either as the codec likes.
const I420: i32 = 19;
const NV12: i32 = 21;
const FLEXIBLE: i32 = 0x7F42_0888;
const CONFIGURE_ENCODE: u32 = 1;
const FLAG_KEY: u32 = 1;
const FLAG_CONFIG: u32 = 2;
const TRY_AGAIN: isize = -1;
const FORMAT_CHANGED: isize = -2;
const BUFFERS_CHANGED: isize = -3;

#[repr(C)]
#[derive(Default)]
struct BufferInfo {
    offset: i32,
    size: i32,
    time_us: i64,
    flags: u32,
}

#[link(name = "mediandk")]
unsafe extern "C" {
    fn AMediaCodec_createEncoderByType(mime: *const c_char) -> *mut c_void;
    fn AMediaCodec_createDecoderByType(mime: *const c_char) -> *mut c_void;
    fn AMediaCodec_delete(codec: *mut c_void) -> i32;
    fn AMediaCodec_configure(codec: *mut c_void, format: *const c_void, surface: *mut c_void, crypto: *mut c_void, flags: u32) -> i32;
    fn AMediaCodec_start(codec: *mut c_void) -> i32;
    fn AMediaCodec_stop(codec: *mut c_void) -> i32;
    fn AMediaCodec_setParameters(codec: *mut c_void, params: *const c_void) -> i32;
    fn AMediaCodec_dequeueInputBuffer(codec: *mut c_void, wait_us: i64) -> isize;
    fn AMediaCodec_getInputBuffer(codec: *mut c_void, index: usize, size: *mut usize) -> *mut u8;
    fn AMediaCodec_queueInputBuffer(codec: *mut c_void, index: usize, offset: libc::off_t, size: usize, time_us: u64, flags: u32) -> i32;
    fn AMediaCodec_dequeueOutputBuffer(codec: *mut c_void, info: *mut BufferInfo, wait_us: i64) -> isize;
    fn AMediaCodec_getOutputBuffer(codec: *mut c_void, index: usize, size: *mut usize) -> *mut u8;
    fn AMediaCodec_releaseOutputBuffer(codec: *mut c_void, index: usize, render: bool) -> i32;
    fn AMediaCodec_getOutputFormat(codec: *mut c_void) -> *mut c_void;
    fn AMediaFormat_new() -> *mut c_void;
    fn AMediaFormat_delete(format: *mut c_void) -> i32;
    fn AMediaFormat_setInt32(format: *mut c_void, name: *const c_char, value: i32);
    fn AMediaFormat_getInt32(format: *mut c_void, name: *const c_char, value: *mut i32) -> bool;
    fn AMediaFormat_setString(format: *mut c_void, name: *const c_char, value: *const c_char);
}

/// A function Android 9 brought; phones start at 8.
fn since_9(name: &CStr) -> Option<NonNull<c_void>> {
    // SAFETY: a lookup by name in a library this one links.
    NonNull::new(unsafe { libc::dlsym(libc::RTLD_DEFAULT, name.as_ptr()) })
}

struct Format(NonNull<c_void>);

impl Format {
    fn new(ints: &[(&CStr, i32)]) -> Option<Self> {
        // SAFETY: a format of our own.
        let f = Self(NonNull::new(unsafe { AMediaFormat_new() })?);
        ints.iter().for_each(|&(k, v)| f.set(k, v));
        Some(f)
    }

    fn video((w, h): (usize, usize), ints: &[(&CStr, i32)]) -> Option<Self> {
        let f = Self::new(ints)?;
        // SAFETY: a live format; it copies the string.
        unsafe { AMediaFormat_setString(f.0.as_ptr(), c"mime".as_ptr(), AVC.as_ptr()) };
        f.set(c"width", w as i32);
        f.set(c"height", h as i32);
        Some(f)
    }

    fn set(&self, key: &CStr, value: i32) {
        // SAFETY: a live format; it copies the key.
        unsafe { AMediaFormat_setInt32(self.0.as_ptr(), key.as_ptr(), value) }
    }

    fn get(&self, key: &CStr) -> Option<i32> {
        let mut v = 0;
        // SAFETY: a live format, reading into `v`.
        unsafe { AMediaFormat_getInt32(self.0.as_ptr(), key.as_ptr(), &mut v) }.then_some(v)
    }
}

impl Drop for Format {
    fn drop(&mut self) {
        // SAFETY: owned here.
        unsafe { AMediaFormat_delete(self.0.as_ptr()) };
    }
}

/// Where a 4:2:0 picture's planes lie in a codec's buffer.
#[derive(Clone, Copy, Debug)]
struct Layout {
    interleaved: bool,
    stride: usize,
    rows: usize,
}

impl Layout {
    /// None for a layout that isn't plain 4:2:0 (tiled, or 10 bits deep).
    fn of(format: Option<Format>, asked: i32, (w, h): (usize, usize)) -> Option<Self> {
        let get = |key| format.as_ref().and_then(|f| f.get(key)).filter(|&v| v > 0);
        let interleaved = match get(c"color-format").filter(|&c| c != FLEXIBLE).unwrap_or(asked) {
            I420 => false,
            NV12 => true,
            _ => return None,
        };
        let stride = get(c"stride").map_or(w, |v| v as usize).max(w);
        let rows = get(c"slice-height").map_or(h, |v| v as usize).max(h);
        Some(Self { interleaved, stride, rows })
    }

    /// Where each chroma plane starts and how it strides; V is a byte on from U when interleaved.
    fn chroma(&self) -> ([usize; 2], usize) {
        let luma = self.stride * self.rows;
        if self.interleaved {
            ([luma, luma + 1], self.stride)
        } else {
            let cs = self.stride.div_ceil(2);
            ([luma, luma + cs * self.rows.div_ceil(2)], cs)
        }
    }

    /// Bytes a picture of `w` x `h` reaches to.
    fn len(&self, (w, h): (usize, usize)) -> usize {
        let ([_, v], cs) = self.chroma();
        let last = if self.interleaved { w / 2 * 2 - 1 } else { w / 2 };
        v + cs * (h / 2).saturating_sub(1) + last
    }
}

/// One started codec.
struct Codec(NonNull<c_void>);

// SAFETY: MediaCodec may be driven from any thread, one at a time; `&mut self` sees to that.
unsafe impl Send for Codec {}

impl Codec {
    fn start(encode: bool, format: &Format) -> Option<Self> {
        // SAFETY: a codec of our own, deleted on drop whichever step fails.
        unsafe {
            let made = if encode { AMediaCodec_createEncoderByType(AVC.as_ptr()) } else { AMediaCodec_createDecoderByType(AVC.as_ptr()) };
            let codec = Self(NonNull::new(made)?);
            if codec.software() {
                return None;
            }
            let flags = if encode { CONFIGURE_ENCODE } else { 0 };
            if AMediaCodec_configure(codec.0.as_ptr(), format.0.as_ptr(), ptr::null_mut(), ptr::null_mut(), flags) != 0
                || AMediaCodec_start(codec.0.as_ptr()) != 0
            {
                return None;
            }
            Some(codec)
        }
    }

    /// Android's own software codec, which a phone without hardware falls back to: OpenH264
    /// serves a call better. Unnamed before Android 9, and then taken.
    fn software(&self) -> bool {
        type GetName = unsafe extern "C" fn(*mut c_void, *mut *mut c_char) -> i32;
        type ReleaseName = unsafe extern "C" fn(*mut c_void, *mut c_char);
        let (Some(get), Some(release)) = (since_9(c"AMediaCodec_getName"), since_9(c"AMediaCodec_releaseName")) else { return false };
        // SAFETY: the NDK's signatures for these names; the string is released once read.
        unsafe {
            let get = std::mem::transmute::<*mut c_void, GetName>(get.as_ptr());
            let release = std::mem::transmute::<*mut c_void, ReleaseName>(release.as_ptr());
            let mut name = ptr::null_mut();
            if get(self.0.as_ptr(), &mut name) != 0 || name.is_null() {
                return false;
            }
            let s = CStr::from_ptr(name).to_string_lossy().to_ascii_lowercase();
            release(self.0.as_ptr(), name);
            log::info!("[video] codec {s}");
            ["omx.google.", "c2.android.", "omx.ffmpeg."].iter().any(|p| s.starts_with(p)) && std::env::var("VECTOR_HW_VIDEO").as_deref() != Ok("any")
        }
    }

    fn input_format(&self) -> Option<Format> {
        type Get = unsafe extern "C" fn(*mut c_void) -> *mut c_void;
        let get = since_9(c"AMediaCodec_getInputFormat")?;
        // SAFETY: the NDK's signature for that name; the format is ours to delete.
        unsafe { NonNull::new(std::mem::transmute::<*mut c_void, Get>(get.as_ptr())(self.0.as_ptr())).map(Format) }
    }

    fn output_format(&self) -> Option<Format> {
        // SAFETY: a started codec; the format is ours to delete.
        NonNull::new(unsafe { AMediaCodec_getOutputFormat(self.0.as_ptr()) }).map(Format)
    }

    /// Fills a free input buffer: `fill` returns how much of it is the input, None to give up.
    /// Ok(false) when none came free within `wait_us`.
    fn feed(&mut self, wait_us: i64, ts_us: u64, fill: impl FnOnce(&mut [u8]) -> Option<usize>) -> Result<bool, String> {
        // SAFETY: a started codec; the buffer is ours from its dequeue until it is queued.
        unsafe {
            let codec = self.0.as_ptr();
            let i = AMediaCodec_dequeueInputBuffer(codec, wait_us);
            if i == TRY_AGAIN {
                return Ok(false);
            }
            let Ok(i) = usize::try_from(i) else { return Err(format!("no input buffer: {i}")) }; // i18n-exempt: developer error
            let mut cap = 0;
            let buf = AMediaCodec_getInputBuffer(codec, i, &mut cap);
            if buf.is_null() {
                return Err("a null input buffer".into()); // i18n-exempt: developer error
            }
            let n = fill(std::slice::from_raw_parts_mut(buf, cap)).ok_or("the input buffer is too small")?; // i18n-exempt: developer error
            match AMediaCodec_queueInputBuffer(codec, i, 0, n, ts_us, 0) {
                0 => Ok(true),
                e => Err(format!("input refused: {e}")), // i18n-exempt: developer error
            }
        }
    }

    /// The next output that is ready, read and handed back. `changed` hears of a new format first.
    fn next<T>(&mut self, mut changed: impl FnMut(&Self), read: impl FnOnce(&[u8], &BufferInfo) -> T) -> Result<Option<T>, String> {
        // SAFETY: a started codec; the buffer is ours from its dequeue until its release.
        unsafe {
            let codec = self.0.as_ptr();
            let mut info = BufferInfo::default();
            loop {
                match AMediaCodec_dequeueOutputBuffer(codec, &mut info, 0) {
                    TRY_AGAIN => return Ok(None),
                    FORMAT_CHANGED => changed(self),
                    BUFFERS_CHANGED => {}
                    i if i >= 0 => {
                        let i = i as usize;
                        let mut cap = 0;
                        let buf = AMediaCodec_getOutputBuffer(codec, i, &mut cap);
                        let at = info.offset.max(0) as usize;
                        let end = at + info.size.max(0) as usize;
                        let got = (!buf.is_null() && end <= cap).then(|| read(&std::slice::from_raw_parts(buf, cap)[at..end], &info));
                        AMediaCodec_releaseOutputBuffer(codec, i, false);
                        return got.map(Some).ok_or_else(|| "a bad output buffer".into()); // i18n-exempt: developer error
                    }
                    e => return Err(format!("output failed: {e}")), // i18n-exempt: developer error
                }
            }
        }
    }
}

impl Drop for Codec {
    fn drop(&mut self) {
        // SAFETY: owned here; stopping one that never started only reports an error.
        unsafe {
            AMediaCodec_stop(self.0.as_ptr());
            AMediaCodec_delete(self.0.as_ptr());
        }
    }
}

struct Encoder {
    codec: Codec,
    layout: Layout,
    size: (usize, usize),
    /// SPS and PPS, which come once on their own: every keyframe needs them in front.
    headers: Vec<u8>,
}

fn open_encoder(_: VideoKind, size: (usize, usize), kbps: u32, fps: u32) -> Option<Box<dyn Hardware>> {
    [NV12, I420].into_iter().find_map(|colour| {
        let format = Format::video(
            size,
            &[
                (c"color-format", colour),
                (c"bitrate", (kbps * 1000) as i32),
                (c"bitrate-mode", 2), // constant
                (c"frame-rate", fps as i32),
                (c"i-frame-interval", 24 * 3600),
                (c"max-bframes", 0),
                (c"latency", 1),
                (c"priority", 0), // real time
                (c"color-standard", 4), // BT.601, 525 lines
                (c"color-range", 2), // limited
                (c"color-transfer", 3), // SDR
            ],
        )?;
        let codec = Codec::start(true, &format)?;
        let layout = Layout::of(codec.input_format(), colour, size)?;
        log::info!("[video] {}x{} encodes in hardware, {layout:?}", size.0, size.1);
        Some(Box::new(Encoder { codec, layout, size, headers: Vec::new() }) as Box<dyn Hardware>)
    })
}

impl Encoder {
    fn fill(layout: Layout, (w, h): (usize, usize), pic: &[u8], buf: &mut [u8]) -> Option<usize> {
        if buf.len() < layout.len((w, h)) {
            return None;
        }
        let (luma, chroma) = pic.split_at(w * h);
        for (to, from) in buf.chunks_mut(layout.stride).zip(luma.chunks_exact(w)) {
            to[..w].copy_from_slice(from);
        }
        let (u, v) = chroma.split_at(w / 2 * (h / 2));
        let ([us, vs], cs) = layout.chroma();
        if layout.interleaved {
            for ((to, u), v) in buf[us..].chunks_mut(cs).zip(u.chunks_exact(w / 2)).zip(v.chunks_exact(w / 2)) {
                for ((to, &u), &v) in to[..w].chunks_exact_mut(2).zip(u).zip(v) {
                    to.copy_from_slice(&[u, v]);
                }
            }
        } else {
            for (at, plane) in [(us, u), (vs, v)] {
                for (to, from) in buf[at..].chunks_mut(cs).zip(plane.chunks_exact(w / 2)) {
                    to[..w / 2].copy_from_slice(from);
                }
            }
        }
        Some((layout.stride * layout.rows * 3 / 2).min(buf.len()))
    }

    fn set(&self, key: &CStr, value: i32) -> bool {
        // SAFETY: a started codec and a live format.
        Format::new(&[(key, value)]).is_some_and(|f| unsafe { AMediaCodec_setParameters(self.codec.0.as_ptr(), f.0.as_ptr()) } == 0)
    }
}

impl Hardware for Encoder {
    /// MediaCodec takes no new frame rate, and spreads its bitrate by the pictures' own times.
    fn set_rate(&mut self, kbps: u32, _: u32) -> bool {
        self.set(c"video-bitrate", (kbps * 1000) as i32)
    }

    fn push(&mut self, pic: &[u8], ts_us: u64, key: bool) -> Result<bool, ()> {
        let (layout, size) = (self.layout, self.size);
        // Applies to the next picture queued.
        if key && !self.set(c"request-sync", 0) {
            return Err(());
        }
        self.codec.feed(5_000, ts_us, |buf| Self::fill(layout, size, pic, buf)).map_err(|e| log::warn!("[video] encoder: {e}"))
    }

    fn pull(&mut self, out: &mut Vec<u8>) -> Result<Option<Coded>, ()> {
        let from = out.len();
        loop {
            let headers = &mut self.headers;
            let got = self.codec.next(|_| {}, |au, info| {
                if info.flags & FLAG_CONFIG != 0 {
                    headers.clear();
                    headers.extend_from_slice(au);
                    return None;
                }
                let key = info.flags & FLAG_KEY != 0;
                if key && !crate::headers::annexb(au).take(3).any(|n| n[0] & 0x1F == 7) {
                    out.extend_from_slice(headers);
                }
                out.extend_from_slice(au);
                // Peers and our own tests expect the long start code first.
                if out[from..].starts_with(&[0, 0, 1]) {
                    out.insert(from, 0);
                }
                Some(Coded { ts_us: info.time_us.max(0) as u64, key })
            });
            match got.map_err(|e| log::warn!("[video] encoder: {e}"))? {
                Some(None) => {}
                Some(coded) => return Ok(coded),
                None => return Ok(None),
            }
        }
    }
}

struct Decode {
    codec: Codec,
    size: (usize, usize),
    layout: Option<Layout>,
}

pub fn decoder(size: (usize, usize)) -> Option<Box<dyn Decoder>> {
    let format = Format::video(
        size,
        &[
            (c"color-format", FLEXIBLE),
            (c"max-input-size", MAX_VIDEO_FRAME as i32),
            (c"low-latency", 1),
            (c"priority", 0), // real time
        ],
    )?;
    Some(Box::new(Decode { codec: Codec::start(false, &format)?, size, layout: None }))
}

impl Decoder for Decode {
    fn push(&mut self, au: &[u8], ts_us: u64, _: bool) -> Result<(), String> {
        let fed = self.codec.feed(10_000, ts_us, |buf| {
            buf.get_mut(..au.len())?.copy_from_slice(au);
            Some(au.len())
        })?;
        // A picture left out breaks every one after it.
        fed.then_some(()).ok_or_else(|| "it takes no more input".into()) // i18n-exempt: developer error
    }

    fn pull(&mut self) -> Result<Option<Shown>, String> {
        let (size @ (w, h), layout) = (self.size, &mut self.layout);
        let mut now = *layout;
        let read = |c: &Codec| Layout::of(c.output_format(), NV12, size);
        let seen = std::cell::Cell::new(None);
        // The format always arrives ahead of the first picture; some phones skip the notice.
        if now.is_none() {
            now = read(&self.codec);
        }
        let got = self.codec.next(
            |c| seen.set(Some(read(c))),
            |buf, info| {
                let l = seen.get().unwrap_or(now)?;
                if buf.len() < l.len(size) {
                    return None;
                }
                let ([us, vs], cs) = l.chroma();
                let bgra = if l.interleaved {
                    yuv::nv12_to_bgra(buf, &buf[us..], (l.stride, cs), w, h)
                } else {
                    yuv::to_bgra(buf, &buf[us..], &buf[vs..], (l.stride, cs), w, h)
                };
                Some(Shown { ts_us: info.time_us.max(0) as u64, w, h, bgra })
            },
        )?;
        if let Some(l) = seen.get() {
            log::info!("[video] decoder gives {l:?}");
            *layout = l;
        }
        match got {
            None => Ok(None),
            Some(Some(pic)) => {
                *layout = layout.or(now);
                Ok(Some(pic))
            }
            Some(None) => Err("a picture laid out in a way we can't read".into()), // i18n-exempt: developer error
        }
    }
}
