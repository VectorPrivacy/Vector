//! MediaCodec, through the NDK: the phone's own H.264 encoder and decoder, fed and read a buffer
//! at a time and never waited on.

use std::collections::VecDeque;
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
    fn AMediaFormat_getBuffer(format: *mut c_void, name: *const c_char, data: *mut *mut c_void, size: *mut usize) -> bool;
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

impl Format {
    fn buffer(&self, key: &CStr) -> Option<Vec<u8>> {
        let (mut at, mut n) = (ptr::null_mut(), 0);
        // SAFETY: a live format, which owns the bytes until it changes: they are copied out here.
        unsafe {
            let got = AMediaFormat_getBuffer(self.0.as_ptr(), key.as_ptr(), &mut at, &mut n);
            (got && !at.is_null()).then(|| std::slice::from_raw_parts(at.cast::<u8>(), n).to_vec())
        }
    }
}

impl Drop for Format {
    fn drop(&mut self) {
        // SAFETY: owned here.
        unsafe { AMediaFormat_delete(self.0.as_ptr()) };
    }
}

/// Where a 4:2:0 picture's planes lie in a codec's buffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Layout {
    stride: usize,
    /// Where U and V start, and how they stride.
    chroma: [usize; 2],
    chroma_stride: usize,
    /// U and V take turns, whichever is first.
    interleaved: bool,
    /// Bytes in the whole picture, padding and all.
    whole: usize,
}

impl Layout {
    /// None for a layout that isn't plain 4:2:0 (tiled, or 10 bits deep).
    fn of(format: Option<Format>, asked: i32, (w, h): (usize, usize)) -> Option<Self> {
        if let Some(l) = format.as_ref().and_then(|f| f.buffer(c"image-data")).and_then(|d| Self::described(&d, (w, h))) {
            return Some(l);
        }
        let get = |key| format.as_ref().and_then(|f| f.get(key)).filter(|&v| v > 0);
        let interleaved = match get(c"color-format").filter(|&c| c != FLEXIBLE).unwrap_or(asked) {
            I420 => false,
            NV12 => true,
            _ => return None,
        };
        let stride = get(c"stride").map_or(w, |v| v as usize).max(w);
        let rows = get(c"slice-height").map_or(h, |v| v as usize).max(h);
        let luma = stride * rows;
        let (chroma, chroma_stride) = if interleaved {
            ([luma, luma + 1], stride)
        } else {
            let cs = stride.div_ceil(2);
            ([luma, luma + cs * rows.div_ceil(2)], cs)
        };
        Some(Self { stride, chroma, chroma_stride, interleaved, whole: luma * 3 / 2 })
    }

    /// From a `MediaImage2`, the codec's own account of its planes. The colour format beside it
    /// may say no more than "flexible".
    fn described(data: &[u8], (w, h): (usize, usize)) -> Option<Self> {
        let mut words = data.chunks_exact(4).map(|c| u32::from_ne_bytes([c[0], c[1], c[2], c[3]]) as usize);
        let [kind, planes, _, _, depth, allocated] = std::array::from_fn(|_| words.next().unwrap_or(0));
        // YUV, three planes, 8 bits in 8.
        if [kind, planes, depth, allocated] != [1, 3, 8, 8] {
            return None;
        }
        // Each plane's offset, the steps to its next column and row, and how it is subsampled.
        let [y, u, v]: [[usize; 5]; 3] = std::array::from_fn(|_| std::array::from_fn(|_| words.next().unwrap_or(0)));
        let interleaved = u[1] == 2;
        let ok = y[0] == 0
            && [y[1], y[3], y[4]] == [1, 1, 1]
            && u[1..] == v[1..]
            && u[3..] == [2, 2]
            && matches!(u[1], 1 | 2)
            && (!interleaved || u[0].abs_diff(v[0]) == 1)
            && y[2] >= w
            && u[2] >= w / 2 * u[1]
            && u[0].min(v[0]) >= y[2] * h;
        let whole = u[0].min(v[0]) * 3 / 2;
        ok.then_some(Self { stride: y[2], chroma: [u[0], v[0]], chroma_stride: u[2], interleaved, whole })
    }

    /// Bytes a picture of `w` x `h` reaches to.
    fn len(&self, (w, h): (usize, usize)) -> usize {
        let last = if self.interleaved { w / 2 * 2 - 1 } else { w / 2 };
        self.chroma[0].max(self.chroma[1]) + self.chroma_stride * (h / 2).saturating_sub(1) + last
    }

    /// The picture in `buf`, which reaches to `len`.
    fn bgra(&self, buf: &[u8], (w, h): (usize, usize)) -> Vec<u8> {
        let ([u, v], strides) = (self.chroma, (self.stride, self.chroma_stride));
        match self.interleaved {
            true if v > u => yuv::nv12_to_bgra(buf, &buf[u..], strides, w, h),
            true => yuv::nv21_to_bgra(buf, &buf[v..], strides, w, h),
            false => yuv::to_bgra(buf, &buf[u..], &buf[v..], strides, w, h),
        }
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
            let set = AMediaCodec_configure(codec.0.as_ptr(), format.0.as_ptr(), ptr::null_mut(), ptr::null_mut(), flags);
            let started = if set == 0 { AMediaCodec_start(codec.0.as_ptr()) } else { 0 };
            if (set, started) != (0, 0) {
                log::info!("[video] codec refused: configure {set}, start {started}");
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

    /// How output buffer `i` is laid out, which only Android 9 on says for one buffer.
    fn buffer_format(&self, i: usize) -> Option<Format> {
        type Get = unsafe extern "C" fn(*mut c_void, usize) -> *mut c_void;
        let Some(get) = since_9(c"AMediaCodec_getBufferFormat") else { return self.output_format() };
        // SAFETY: the NDK's signature for that name; the format is ours to delete.
        unsafe { NonNull::new(std::mem::transmute::<*mut c_void, Get>(get.as_ptr())(self.0.as_ptr(), i)).map(Format) }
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

    /// The next output that is ready, read (its index, bytes and particulars) and handed back.
    /// `changed` hears of a new format first.
    fn next<T>(&mut self, mut changed: impl FnMut(), read: impl FnOnce(&Self, usize, &[u8], &BufferInfo) -> T) -> Result<Option<T>, String> {
        // SAFETY: a started codec; the buffer is ours from its dequeue until its release.
        unsafe {
            let codec = self.0.as_ptr();
            let mut info = BufferInfo::default();
            loop {
                match AMediaCodec_dequeueOutputBuffer(codec, &mut info, 0) {
                    TRY_AGAIN => return Ok(None),
                    FORMAT_CHANGED => changed(),
                    BUFFERS_CHANGED => {}
                    i if i >= 0 => {
                        let i = i as usize;
                        let mut cap = 0;
                        let buf = AMediaCodec_getOutputBuffer(codec, i, &mut cap);
                        let at = info.offset.max(0) as usize;
                        let end = at + info.size.max(0) as usize;
                        let got = (!buf.is_null() && end <= cap).then(|| read(self, i, &std::slice::from_raw_parts(buf, cap)[at..end], &info));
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
    clock: Clock,
}

/// The times pictures are given to the encoder with. It lets each cost what its bitrate comes to
/// since the last, so after captures held back to pay for a big picture it would make one as big
/// again: a gap longer than a slow camera's is closed up.
struct Clock {
    fps: u32,
    /// The last picture's own time, and the one it was given.
    last: Option<(u64, u64)>,
    given: VecDeque<(u64, u64)>,
}

impl Clock {
    fn new(fps: u32) -> Self {
        Self { fps, last: None, given: VecDeque::new() }
    }

    fn give(&self, ts_us: u64) -> u64 {
        let most = 1_500_000 / u64::from(self.fps.max(1));
        self.last.map_or(ts_us, |(own, given)| given + ts_us.saturating_sub(own).clamp(1, most))
    }

    fn gave(&mut self, ts_us: u64, given: u64) {
        self.last = Some((ts_us, given));
        self.given.push_back((given, ts_us));
    }

    /// A finished picture's own time again.
    fn own(&mut self, given: u64) -> u64 {
        while self.given.front().is_some_and(|&(g, _)| g < given) {
            self.given.pop_front();
        }
        self.given.pop_front().map_or(given, |(_, own)| own)
    }
}

/// The least H.264 level that takes `size` at `fps`, as MediaCodecInfo names them.
fn level((w, h): (usize, usize), fps: u32) -> i32 {
    let blocks = w.div_ceil(16) * h.div_ceil(16);
    let rate = blocks * fps as usize;
    // Macroblocks a picture and a second: 3, 3.1, 3.2, 4, 4.2, 5, 5.1.
    [(1620, 40_500, 0x100), (3600, 108_000, 0x200), (5120, 216_000, 0x400), (8192, 245_760, 0x800), (8704, 522_240, 0x2000), (22_080, 589_824, 0x4000)]
        .into_iter()
        .find_map(|(most, a_second, level)| (blocks <= most && rate <= a_second).then_some(level))
        .unwrap_or(0x8000)
}

fn open_encoder(_: VideoKind, size: (usize, usize), kbps: u32, fps: u32) -> Option<Box<dyn Hardware>> {
    // Baseline, or OpenH264 at the other end runs out of room for its pictures.
    [NV12, I420].into_iter().find_map(|colour| {
        let format = Format::video(
            size,
            &[
                (c"profile", 1),
                (c"level", level(size, fps.max(30))),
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
        Some(Box::new(Encoder { codec, layout, size, headers: Vec::new(), clock: Clock::new(fps) }) as Box<dyn Hardware>)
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
        let ([us, vs], cs) = (layout.chroma, layout.chroma_stride);
        if layout.interleaved {
            let (first, second) = if us < vs { (u, v) } else { (v, u) };
            for ((to, a), b) in buf[us.min(vs)..].chunks_mut(cs).zip(first.chunks_exact(w / 2)).zip(second.chunks_exact(w / 2)) {
                for ((to, &a), &b) in to[..w].chunks_exact_mut(2).zip(a).zip(b) {
                    to.copy_from_slice(&[a, b]);
                }
            }
        } else {
            for (at, plane) in [(us, u), (vs, v)] {
                for (to, from) in buf[at..].chunks_mut(cs).zip(plane.chunks_exact(w / 2)) {
                    to[..w / 2].copy_from_slice(from);
                }
            }
        }
        Some(layout.whole.max(layout.len((w, h))).min(buf.len()))
    }

    fn set(&self, key: &CStr, value: i32) -> bool {
        // SAFETY: a started codec and a live format.
        Format::new(&[(key, value)]).is_some_and(|f| unsafe { AMediaCodec_setParameters(self.codec.0.as_ptr(), f.0.as_ptr()) } == 0)
    }
}

impl Hardware for Encoder {
    /// MediaCodec takes no new frame rate, and spreads its bitrate by the pictures' times.
    fn set_rate(&mut self, kbps: u32, fps: u32) -> bool {
        self.clock.fps = fps;
        self.set(c"video-bitrate", (kbps * 1000) as i32)
    }

    fn push(&mut self, pic: &[u8], ts_us: u64, key: bool) -> Result<bool, ()> {
        let (layout, size) = (self.layout, self.size);
        // Applies to the next picture queued.
        if key && !self.set(c"request-sync", 0) {
            return Err(());
        }
        let at = self.clock.give(ts_us);
        let fed = self.codec.feed(5_000, at, |buf| Self::fill(layout, size, pic, buf)).map_err(|e| log::warn!("[video] encoder: {e}"))?;
        if fed {
            self.clock.gave(ts_us, at);
        }
        Ok(fed)
    }

    fn pull(&mut self, out: &mut Vec<u8>) -> Result<Option<Coded>, ()> {
        let from = out.len();
        loop {
            let headers = &mut self.headers;
            let got = self.codec.next(|| {}, |_, _, au, info| {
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
                Some(coded) => return Ok(coded.map(|c| Coded { ts_us: self.clock.own(c.ts_us), ..c })),
                None => return Ok(None),
            }
        }
    }
}

struct Decode {
    codec: Codec,
    size: (usize, usize),
    layout: Option<Layout>,
    /// What the codec has no room for yet: some take in only a few before their first picture.
    waiting: VecDeque<(Vec<u8>, u64)>,
}

pub fn decoder(size: (usize, usize)) -> Option<Box<dyn Decoder>> {
    let asks = [
        (c"color-format", FLEXIBLE),
        (c"max-input-size", MAX_VIDEO_FRAME as i32),
        (c"priority", 0), // real time
        (c"low-latency", 1),
    ];
    // Android refuses the whole format where the codec has no low-latency mode.
    let codec = [&asks[..], &asks[..3], &asks[..1]].into_iter().find_map(|a| Codec::start(false, &Format::video(size, a)?))?;
    Some(Box::new(Decode { codec, size, layout: None, waiting: VecDeque::new() }))
}

impl Decode {
    /// Gives the codec what is waiting, in order, as far as it has room.
    fn feed(&mut self) -> Result<(), String> {
        while let Some((au, ts_us)) = self.waiting.front() {
            let fed = self.codec.feed(0, *ts_us, |buf| {
                buf.get_mut(..au.len())?.copy_from_slice(au);
                Some(au.len())
            })?;
            if !fed {
                break;
            }
            self.waiting.pop_front();
        }
        Ok(())
    }
}

impl Decoder for Decode {
    fn push(&mut self, au: &[u8], ts_us: u64, _: bool) -> Result<(), String> {
        self.waiting.push_back((au.to_vec(), ts_us));
        self.feed()
    }

    fn pull(&mut self) -> Result<Option<Shown>, String> {
        self.feed()?;
        let (size @ (w, h), was) = (self.size, self.layout);
        let changed = std::cell::Cell::new(false);
        let got = self.codec.next(
            || changed.set(true),
            |codec, i, buf, info| {
                let layout = was.filter(|_| !changed.get()).or_else(|| Layout::of(codec.buffer_format(i), NV12, size))?;
                (buf.len() >= layout.len(size)).then(|| (layout, Shown { ts_us: info.time_us.max(0) as u64, w, h, bgra: layout.bgra(buf, size) }))
            },
        )?;
        if changed.get() {
            self.layout = None;
        }
        match got {
            None => Ok(None),
            Some(Some((layout, pic))) => {
                if self.layout.replace(layout) != Some(layout) {
                    log::info!("[video] decoder gives {layout:?}");
                }
                Ok(Some(pic))
            }
            Some(None) => Err("a picture laid out in a way we can't read".into()), // i18n-exempt: developer error
        }
    }
}
