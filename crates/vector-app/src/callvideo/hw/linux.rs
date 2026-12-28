//! VA-API (Intel and AMD) and NVENC/NVDEC (Nvidia) behind call video, through FFmpeg. It loads
//! their libraries as they are first asked for, so a machine without them only finds no hardware.

use std::collections::VecDeque;
use std::ffi::{CStr, CString};
use std::os::raw::c_int;
use std::ptr::{self, NonNull};

use ffmpeg_next::ffi::*;
use vector_core::calls::h264::{Coded, Hardware, HardwareEncoders};
use vector_core::calls::wire::VideoKind;

use super::{Decoder, Shown, yuv};

pub const ENCODERS: Option<HardwareEncoders> = Some(HardwareEncoders { open, align: 2 });

/// A counted reference to one of FFmpeg's contexts.
struct Ref(NonNull<AVBufferRef>);

impl Drop for Ref {
    fn drop(&mut self) {
        let mut p = self.0.as_ptr();
        // SAFETY: owned here; FFmpeg counts across threads.
        unsafe { av_buffer_unref(&mut p) };
    }
}

struct Frame(NonNull<AVFrame>);

impl Frame {
    fn new() -> Option<Self> {
        // SAFETY: a frame of our own.
        NonNull::new(unsafe { av_frame_alloc() }).map(Self)
    }

    fn p(&self) -> *mut AVFrame {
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

struct Packet(NonNull<AVPacket>);

impl Packet {
    fn new() -> Option<Self> {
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

struct Context(NonNull<AVCodecContext>);

impl Context {
    fn new(codec: *const AVCodec) -> Option<Self> {
        // SAFETY: a context of our own for a codec FFmpeg named.
        NonNull::new(unsafe { avcodec_alloc_context3(codec) }).map(Self)
    }

    fn p(&self) -> *mut AVCodecContext {
        self.0.as_ptr()
    }

    /// An option of the codec's own; those a build lacks are left out.
    fn set(&self, key: &CStr, value: &CStr) {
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
fn devices(kind: AVHWDeviceType) -> impl Iterator<Item = Ref> {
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

struct Encode {
    ctx: Context,
    /// VA-API's own frames, which each picture is copied into; Nvidia's encoder takes ours.
    pool: Option<Ref>,
    nv12: Frame,
    packet: Packet,
    size: (usize, usize),
    kbps: u32,
    frame_us: i64,
    done: VecDeque<(Vec<u8>, Coded)>,
}

// SAFETY: FFmpeg's contexts may move between threads; `&mut self` keeps them to one at a time.
unsafe impl Send for Encode {}

fn open(_: VideoKind, size: (usize, usize), kbps: u32, fps: u32) -> Option<Box<dyn Hardware>> {
    let vaapi = devices(AVHWDeviceType::AV_HWDEVICE_TYPE_VAAPI).flat_map(|d| {
        let d = std::rc::Rc::new(d);
        // Newer Intel graphics only encode through the low power path, older only without it.
        [c"0", c"1"].map(|low| (d.clone(), low))
    });
    let enc = vaapi
        .filter_map(|(d, low)| Encode::open(c"h264_vaapi", Some((&d, low)), size, kbps, fps))
        .next()
        .or_else(|| std::path::Path::new("/proc/driver/nvidia").exists().then(|| Encode::open(c"h264_nvenc", None, size, kbps, fps)).flatten())?;
    log::info!("[video] {}x{} encodes in hardware, {}", size.0, size.1, if enc.pool.is_some() { "VA-API" } else { "NVENC" }); // i18n-exempt: developer log
    Some(Box::new(enc))
}

impl Encode {
    fn open(name: &CStr, vaapi: Option<(&Ref, &CStr)>, (w, h): (usize, usize), kbps: u32, fps: u32) -> Option<Self> {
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
            (*c).gop_size = 1 << 20;
            (*c).max_b_frames = 0;
            (*c).colorspace = AVColorSpace::AVCOL_SPC_SMPTE170M;
            (*c).color_primaries = AVColorPrimaries::AVCOL_PRI_SMPTE170M;
            (*c).color_trc = AVColorTransferCharacteristic::AVCOL_TRC_SMPTE170M;
            (*c).color_range = AVColorRange::AVCOL_RANGE_MPEG;
            (*c).flags |= AV_CODEC_FLAG_LOW_DELAY as c_int;
            rate(c, kbps);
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
                    ctx.set(c"profile", c"constrained_baseline");
                    ctx.set(c"rc_mode", c"CBR");
                    ctx.set(c"async_depth", c"1");
                    ctx.set(c"low_power", low_power);
                    Some(pool)
                }
                None => {
                    ctx.set(c"profile", c"baseline");
                    ctx.set(c"preset", c"p3");
                    ctx.set(c"tune", c"ull");
                    ctx.set(c"rc", c"cbr");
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
            Some(Self { ctx, pool, nv12, packet: Packet::new()?, size: (w, h), kbps, frame_us: 1_000_000 / i64::from(fps.max(1)), done: VecDeque::new() })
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
                        self.done.push_back((au, Coded { ts_us: (*p).pts.max(0) as u64, key }));
                        av_packet_unref(p);
                    }
                    e if e == AVERROR(EAGAIN) => return Some(()),
                    _ => return None,
                }
            }
        }
    }
}

/// A constant rate, held within half a second.
unsafe fn rate(c: *mut AVCodecContext, kbps: u32) {
    let bps = i64::from(kbps) * 1000;
    // SAFETY: a live context, between pictures.
    unsafe {
        (*c).bit_rate = bps;
        (*c).rc_max_rate = bps;
        (*c).rc_buffer_size = (bps / 2) as c_int;
    }
}

impl Hardware for Encode {
    /// NVENC takes a rate as it runs. VA-API takes one only when it opens, which costs a keyframe:
    /// worth it for a real step, not for a nudge.
    fn set_rate(&mut self, kbps: u32, _: u32) -> bool {
        if self.pool.is_some() {
            return kbps.abs_diff(self.kbps) * 8 <= self.kbps;
        }
        // SAFETY: NVENC compares these with its own before each picture.
        unsafe { rate(self.ctx.p(), kbps) };
        self.kbps = kbps;
        true
    }

    fn push(&mut self, pic: &[u8], ts_us: u64, key: bool) -> Result<bool, ()> {
        // SAFETY: this encoder's own contexts.
        unsafe { self.send(pic, ts_us, key).and_then(|()| self.receive()) }.map(|()| true).ok_or(())
    }

    fn pull(&mut self, out: &mut Vec<u8>) -> Result<Option<Coded>, ()> {
        if self.done.is_empty() {
            // SAFETY: as in `push`.
            unsafe { self.receive() }.ok_or(())?;
        }
        Ok(self.done.pop_front().map(|(au, coded)| {
            if au.starts_with(&[0, 0, 1]) {
                out.push(0);
            }
            out.extend_from_slice(&au);
            coded
        }))
    }
}

struct Decode {
    ctx: Context,
    on_card: AVPixelFormat,
    frame: Frame,
    nv12: Frame,
    packet: Packet,
    size: (usize, usize),
    done: VecDeque<Shown>,
}

// SAFETY: as `Encode`.
unsafe impl Send for Decode {}

/// Takes the format the device decodes into. Refusing the rest makes a stream it can't take an
/// error, where FFmpeg would quietly decode it in software.
unsafe extern "C" fn on_card(c: *mut AVCodecContext, mut offered: *const AVPixelFormat) -> AVPixelFormat {
    // SAFETY: FFmpeg's own list, ended by NONE; `opaque` holds the format's number.
    unsafe {
        while *offered != AVPixelFormat::AV_PIX_FMT_NONE {
            if *offered as usize == (*c).opaque as usize {
                return *offered;
            }
            offered = offered.add(1);
        }
    }
    AVPixelFormat::AV_PIX_FMT_NONE
}

pub fn decoder(size: (usize, usize)) -> Option<Box<dyn Decoder>> {
    let vaapi = devices(AVHWDeviceType::AV_HWDEVICE_TYPE_VAAPI).map(|d| (d, AVPixelFormat::AV_PIX_FMT_VAAPI));
    let nvidia = std::iter::once_with(|| devices(AVHWDeviceType::AV_HWDEVICE_TYPE_CUDA).map(|d| (d, AVPixelFormat::AV_PIX_FMT_CUDA))).flatten();
    vaapi.chain(nvidia).find_map(|(d, format)| Decode::open(&d, format, size)).map(|d| Box::new(d) as Box<dyn Decoder>)
}

impl Decode {
    fn open(device: &Ref, format: AVPixelFormat, size: (usize, usize)) -> Option<Self> {
        // SAFETY: as in `Encode::open`.
        unsafe {
            let codec = avcodec_find_decoder(AVCodecID::AV_CODEC_ID_H264);
            if codec.is_null() || !takes(codec, format) {
                return None;
            }
            let ctx = Context::new(codec)?;
            let c = ctx.p();
            (*c).hw_device_ctx = av_buffer_ref(device.0.as_ptr());
            (*c).get_format = Some(on_card);
            (*c).opaque = format as usize as *mut _;
            (*c).pkt_timebase = AVRational { num: 1, den: 1_000_000 };
            (*c).flags |= AV_CODEC_FLAG_LOW_DELAY as c_int;
            // Threads would each hold a picture back.
            (*c).thread_count = 1;
            if avcodec_open2(c, codec, ptr::null_mut()) < 0 {
                return None;
            }
            Some(Self { ctx, on_card: format, frame: Frame::new()?, nv12: Frame::new()?, packet: Packet::new()?, size, done: VecDeque::new() })
        }
    }

    unsafe fn receive(&mut self) -> Result<(), String> {
        let (w, h) = self.size;
        let (f, sw) = (self.frame.p(), self.nv12.p());
        loop {
            // SAFETY: live frames, read within the size FFmpeg gives them.
            unsafe {
                match avcodec_receive_frame(self.ctx.p(), f) {
                    0 => {}
                    e if e == AVERROR(EAGAIN) => return Ok(()),
                    e => return Err(format!("no picture: {e}")), // i18n-exempt: developer error
                }
                if (*f).format != self.on_card as c_int {
                    return Err("decoded in software".into()); // i18n-exempt: developer error
                }
                av_frame_unref(sw);
                if av_hwframe_transfer_data(sw, f, 0) < 0 {
                    return Err("a picture stuck on the card".into()); // i18n-exempt: developer error
                }
                let (ys, cs) = ((*sw).linesize[0] as usize, (*sw).linesize[1] as usize);
                let fits = (*sw).width as usize >= w && (*sw).height as usize >= h && (*sw).linesize[0] as usize >= w;
                if (*sw).format != AVPixelFormat::AV_PIX_FMT_NV12 as c_int || !fits {
                    return Err("another shape of picture".into()); // i18n-exempt: developer error
                }
                let y = std::slice::from_raw_parts((*sw).data[0], ys * (h - 1) + w);
                let uv = std::slice::from_raw_parts((*sw).data[1], cs * (h / 2 - 1) + w);
                self.done.push_back(Shown { ts_us: (*f).pts.max(0) as u64, w, h, bgra: yuv::nv12_to_bgra(y, uv, (ys, cs), w, h) });
                av_frame_unref(f);
            }
        }
    }
}

/// Whether FFmpeg was built to decode with this device.
unsafe fn takes(codec: *const AVCodec, format: AVPixelFormat) -> bool {
    // SAFETY: FFmpeg's own table, ended by a null.
    unsafe { (0..).map(|i| avcodec_get_hw_config(codec, i)).take_while(|c| !c.is_null()).any(|c| (*c).pix_fmt == format) }
}

impl Decoder for Decode {
    fn push(&mut self, au: &[u8], ts_us: u64, _: bool) -> Result<(), String> {
        // SAFETY: a packet of our own, its bytes copied in with the padding FFmpeg asks for.
        unsafe {
            let p = self.packet.0.as_ptr();
            if av_new_packet(p, au.len() as c_int) < 0 {
                return Err("out of memory".into()); // i18n-exempt: developer error
            }
            ptr::copy_nonoverlapping(au.as_ptr(), (*p).data, au.len());
            (*p).pts = ts_us as i64;
            let r = avcodec_send_packet(self.ctx.p(), p);
            av_packet_unref(p);
            if r < 0 {
                return Err(format!("stream refused: {r}")); // i18n-exempt: developer error
            }
            self.receive()
        }
    }

    fn pull(&mut self) -> Result<Option<Shown>, String> {
        Ok(self.done.pop_front())
    }
}
