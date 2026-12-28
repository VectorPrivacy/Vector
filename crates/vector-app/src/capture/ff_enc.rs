//! H.264 on a Linux machine's graphics card, for overlay recordings and for calls: VA-API (Intel
//! and AMD) or NVENC (Nvidia), through FFmpeg. It loads their libraries as they are first asked
//! for, so a machine without them only finds no hardware.

use std::collections::VecDeque;
use std::ffi::{CStr, CString};
use std::os::raw::c_int;
use std::ptr::{self, NonNull};

use ffmpeg_next::ffi::*;

/// One finished access unit, in Annex B.
pub struct Out {
    pub au: Vec<u8>,
    pub ts_us: u64,
    pub key: bool,
}

/// A counted reference to one of FFmpeg's contexts.
pub struct Ref(pub NonNull<AVBufferRef>);

impl Drop for Ref {
    fn drop(&mut self) {
        let mut p = self.0.as_ptr();
        // SAFETY: owned here; FFmpeg counts across threads.
        unsafe { av_buffer_unref(&mut p) };
    }
}

pub struct Frame(pub NonNull<AVFrame>);

impl Frame {
    pub fn new() -> Option<Self> {
        // SAFETY: a frame of our own.
        NonNull::new(unsafe { av_frame_alloc() }).map(Self)
    }

    pub fn p(&self) -> *mut AVFrame {
        self.0.as_ptr()
    }
}

impl Drop for Frame {
    fn drop(&mut self) {
        let mut p = self.p();
        // SAFETY: owned here.
        unsafe { av_frame_free(&mut p) };
    }
}

pub struct Packet(pub NonNull<AVPacket>);

impl Packet {
    pub fn new() -> Option<Self> {
        // SAFETY: a packet of our own.
        NonNull::new(unsafe { av_packet_alloc() }).map(Self)
    }
}

impl Drop for Packet {
    fn drop(&mut self) {
        let mut p = self.0.as_ptr();
        // SAFETY: owned here.
        unsafe { av_packet_free(&mut p) };
    }
}

pub struct Context(pub NonNull<AVCodecContext>);

impl Context {
    pub fn new(codec: *const AVCodec) -> Option<Self> {
        // SAFETY: a context of our own for a codec FFmpeg named.
        NonNull::new(unsafe { avcodec_alloc_context3(codec) }).map(Self)
    }

    pub fn p(&self) -> *mut AVCodecContext {
        self.0.as_ptr()
    }

    /// An option of the codec's own; those a build lacks are left out.
    pub fn set(&self, key: &CStr, value: &CStr) {
        // SAFETY: a live, unopened context.
        unsafe { av_opt_set((*self.p()).priv_data, key.as_ptr(), value.as_ptr(), 0) };
    }
}

impl Drop for Context {
    fn drop(&mut self) {
        let mut p = self.p();
        // SAFETY: owned here.
        unsafe { avcodec_free_context(&mut p) };
    }
}

/// The machine's VA-API devices that open, integrated graphics usually first; or its Nvidia card.
pub fn devices(kind: AVHWDeviceType) -> impl Iterator<Item = Ref> {
    let nodes: Vec<Option<CString>> = if kind == AVHWDeviceType::AV_HWDEVICE_TYPE_VAAPI {
        (128..136).map(|n| format!("/dev/dri/renderD{n}")).filter(|p| std::path::Path::new(p).exists()).filter_map(|p| CString::new(p).ok()).map(Some).collect()
    } else if std::path::Path::new("/proc/driver/nvidia").exists() {
        vec![None]
    } else {
        Vec::new()
    };
    nodes.into_iter().filter_map(move |node| {
        let mut dev = ptr::null_mut();
        // SAFETY: opens a device by path (None: the first), its reference handed to us.
        let r = unsafe { av_hwdevice_ctx_create(&mut dev, kind, node.as_ref().map_or(ptr::null(), |n| n.as_ptr()), ptr::null_mut(), 0) };
        if r < 0 { None } else { NonNull::new(dev).map(Ref) }
    })
}

pub struct Encoder {
    ctx: Context,
    /// VA-API's own frames, which each picture is copied into; Nvidia's encoder takes ours.
    pool: Option<Ref>,
    nv12: Frame,
    packet: Packet,
    size: (usize, usize),
    kbps: u32,
    fps: u32,
    frame_us: i64,
    done: VecDeque<Out>,
}

// SAFETY: FFmpeg's contexts may move between threads; `&mut self` keeps them to one at a time.
unsafe impl Send for Encoder {}

impl Encoder {
    /// The machine's best at `size`; `clip` is a recording's keyframe interval in seconds, None a
    /// call's encoder.
    pub fn new(size: (usize, usize), kbps: u32, fps: u32, clip: Option<f32>) -> Option<Self> {
        let vaapi = devices(AVHWDeviceType::AV_HWDEVICE_TYPE_VAAPI).flat_map(|d| {
            let d = std::rc::Rc::new(d);
            // Newer Intel graphics only encode through the low power path, older only without it.
            [c"0", c"1"].map(|low| (d.clone(), low))
        });
        let enc = vaapi
            .filter_map(|(d, low)| Self::open(c"h264_vaapi", Some((&d, low)), size, kbps, fps, clip))
            .next()
            .or_else(|| std::path::Path::new("/proc/driver/nvidia").exists().then(|| Self::open(c"h264_nvenc", None, size, kbps, fps, clip)).flatten())?;
        log::info!("[video] {}x{} encodes in hardware, {}", size.0, size.1, if enc.pool.is_some() { "VA-API" } else { "NVENC" }); // i18n-exempt: developer log
        Some(enc)
    }

    pub fn size(&self) -> (usize, usize) {
        self.size
    }

    /// The frame rate it opened at, and goes on sharing its bitrate out by.
    pub fn fps(&self) -> u32 {
        self.fps
    }

    /// `named` is the bitrate that comes to `kbps` at the frame rate it opened at. NVENC takes one
    /// as it runs. VA-API takes one only when it opens, which costs a keyframe: worth it for a real
    /// step, not for a nudge.
    pub fn set_rate(&mut self, named: u32, kbps: u32) -> bool {
        if self.pool.is_some() {
            return named.abs_diff(self.kbps) * 8 <= self.kbps;
        }
        // SAFETY: NVENC compares these with its own before each picture.
        unsafe { rate(self.ctx.p(), named, kbps, false) };
        self.kbps = named;
        true
    }

    /// One packed I420 picture in. None once the encoder has failed.
    pub fn push(&mut self, pic: &[u8], ts_us: u64, key: bool) -> Option<()> {
        // SAFETY: this encoder's own contexts.
        unsafe { self.send(pic, ts_us, key).and_then(|()| self.receive()) }
    }

    /// The next finished access unit. The outer None is a failed encoder's.
    pub fn pull(&mut self) -> Option<Option<Out>> {
        if self.done.is_empty() {
            // SAFETY: as in `push`.
            unsafe { self.receive() }?;
        }
        Some(self.done.pop_front())
    }

    fn open(name: &CStr, vaapi: Option<(&Ref, &CStr)>, (w, h): (usize, usize), kbps: u32, fps: u32, clip: Option<f32>) -> Option<Self> {
        // SAFETY: every pointer is a live context, frame or codec made here, freed by its owner.
        unsafe {
            let codec = avcodec_find_encoder_by_name(name.as_ptr());
            if codec.is_null() {
                return None;
            }
            let ctx = Context::new(codec)?;
            let c = ctx.p();
            (*c).width = w as c_int;
            (*c).height = h as c_int;
            (*c).time_base = AVRational { num: 1, den: 1_000_000 };
            (*c).framerate = AVRational { num: fps as c_int, den: 1 };
            (*c).pix_fmt = AVPixelFormat::AV_PIX_FMT_NV12;
            (*c).gop_size = clip.map_or(1 << 20, |s| (fps as f32 * s).round() as c_int);
            (*c).max_b_frames = 0;
            (*c).colorspace = AVColorSpace::AVCOL_SPC_SMPTE170M;
            (*c).color_primaries = AVColorPrimaries::AVCOL_PRI_SMPTE170M;
            (*c).color_trc = AVColorTransferCharacteristic::AVCOL_TRC_SMPTE170M;
            (*c).color_range = AVColorRange::AVCOL_RANGE_MPEG;
            (*c).flags |= AV_CODEC_FLAG_LOW_DELAY as c_int;
            rate(c, kbps, kbps, clip.is_some());
            let pool = match vaapi {
                Some((device, low_power)) => {
                    let pool = Ref(NonNull::new(av_hwframe_ctx_alloc(device.0.as_ptr()))?);
                    let f = (*pool.0.as_ptr()).data.cast::<AVHWFramesContext>();
                    (*f).format = AVPixelFormat::AV_PIX_FMT_VAAPI;
                    (*f).sw_format = AVPixelFormat::AV_PIX_FMT_NV12;
                    (*f).width = w as c_int;
                    (*f).height = h as c_int;
                    (*f).initial_pool_size = 8;
                    if av_hwframe_ctx_init(pool.0.as_ptr()) < 0 {
                        return None;
                    }
                    (*c).pix_fmt = AVPixelFormat::AV_PIX_FMT_VAAPI;
                    (*c).hw_frames_ctx = av_buffer_ref(pool.0.as_ptr());
                    ctx.set(c"profile", if clip.is_some() { c"high" } else { c"constrained_baseline" });
                    ctx.set(c"rc_mode", if clip.is_some() { c"VBR" } else { c"CBR" });
                    ctx.set(c"async_depth", c"1");
                    ctx.set(c"low_power", low_power);
                    Some(pool)
                }
                None => {
                    let [profile, preset, tune, rc] = if clip.is_some() { [c"high", c"p4", c"hq", c"vbr"] } else { [c"baseline", c"p3", c"ull", c"cbr"] };
                    ctx.set(c"profile", profile);
                    ctx.set(c"preset", preset);
                    ctx.set(c"tune", tune);
                    ctx.set(c"rc", rc);
                    ctx.set(c"delay", c"0");
                    ctx.set(c"zerolatency", c"1");
                    ctx.set(c"forced-idr", c"1");
                    None
                }
            };
            if avcodec_open2(c, codec, ptr::null_mut()) < 0 {
                return None;
            }
            let nv12 = Frame::new()?;
            let f = nv12.p();
            (*f).format = AVPixelFormat::AV_PIX_FMT_NV12 as c_int;
            (*f).width = w as c_int;
            (*f).height = h as c_int;
            if av_frame_get_buffer(f, 0) < 0 {
                return None;
            }
            Some(Self { ctx, pool, nv12, packet: Packet::new()?, size: (w, h), kbps, fps: fps.max(1), frame_us: 1_000_000 / i64::from(fps.max(1)), done: VecDeque::new() })
        }
    }

    unsafe fn send(&mut self, pic: &[u8], ts_us: u64, key: bool) -> Option<()> {
        let (w, h) = self.size;
        let (luma, chroma) = pic.split_at(w * h);
        let (u, v) = chroma.split_at(w / 2 * (h / 2));
        // SAFETY: the frame has a buffer of its own of `size`, unshared once writable.
        unsafe {
            let f = self.nv12.p();
            if av_frame_make_writable(f) < 0 {
                return None;
            }
            for (y, row) in luma.chunks_exact(w).enumerate() {
                ptr::copy_nonoverlapping(row.as_ptr(), (*f).data[0].offset(y as isize * (*f).linesize[0] as isize), w);
            }
            for (y, (u, v)) in u.chunks_exact(w / 2).zip(v.chunks_exact(w / 2)).enumerate() {
                let to = std::slice::from_raw_parts_mut((*f).data[1].offset(y as isize * (*f).linesize[1] as isize), w);
                for ((to, &u), &v) in to.chunks_exact_mut(2).zip(u).zip(v) {
                    to.copy_from_slice(&[u, v]);
                }
            }
            let onto = match &self.pool {
                Some(pool) => {
                    let hw = Frame::new()?;
                    if av_hwframe_get_buffer(pool.0.as_ptr(), hw.p(), 0) < 0 || av_hwframe_transfer_data(hw.p(), f, 0) < 0 {
                        return None;
                    }
                    Some(hw)
                }
                None => None,
            };
            let f = onto.as_ref().map_or(f, Frame::p);
            (*f).pts = ts_us as i64;
            (*f).duration = self.frame_us;
            (*f).pict_type = if key { AVPictureType::AV_PICTURE_TYPE_I } else { AVPictureType::AV_PICTURE_TYPE_NONE };
            (avcodec_send_frame(self.ctx.p(), f) >= 0).then_some(())
        }
    }

    unsafe fn receive(&mut self) -> Option<()> {
        let p = self.packet.0.as_ptr();
        loop {
            // SAFETY: a live context and packet; its bytes are copied out before it is let go.
            unsafe {
                match avcodec_receive_packet(self.ctx.p(), p) {
                    0 => {
                        let au = std::slice::from_raw_parts((*p).data, (*p).size.max(0) as usize).to_vec();
                        let key = (*p).flags & AV_PKT_FLAG_KEY as c_int != 0;
                        self.done.push_back(Out { au, ts_us: (*p).pts.max(0) as u64, key });
                        av_packet_unref(p);
                    }
                    e if e == AVERROR(EAGAIN) => return Some(()),
                    _ => return None,
                }
            }
        }
    }
}

/// A call's rate, held within 200 ms: its link has no room for bursts. A recording's is an average
/// that busy moments may go half over.
unsafe fn rate(c: *mut AVCodecContext, named: u32, kbps: u32, clip: bool) {
    let (bps, buffer) = (i64::from(named) * 1000, i64::from(kbps) * 1000);
    // SAFETY: a live context, between pictures.
    unsafe {
        (*c).bit_rate = bps;
        (*c).rc_max_rate = if clip { bps * 3 / 2 } else { bps };
        (*c).rc_buffer_size = (if clip { buffer * 3 / 2 } else { buffer / 5 }) as c_int;
    }
}
