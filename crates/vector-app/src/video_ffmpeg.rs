//! The FFmpeg side of video: a demuxer over any reader, frames decoded and converted on their
//! own thread, and the tracks the audio engine cannot read.

use std::io::{Read, Seek, SeekFrom};
use std::sync::{Arc, OnceLock};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, SyncSender, TryRecvError, TrySendError};
use std::time::Duration;
use web_time::Instant;

use ffmpeg_next as ffmpeg;
use gpui::RenderImage;
use vector_media::audio_engine::AudioInput;

use super::{Cmd, Frame as Pixels, Info, Out, Target, pixels_in};
use crate::yuv;

/// Whether FFmpeg is up, for decoders outside this module.
pub fn ready() -> bool {
    init()
}

fn init() -> bool {
    static OK: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *OK.get_or_init(|| {
        let ok = ffmpeg::init().is_ok();
        ffmpeg::log::set_level(ffmpeg::log::Level::Fatal);
        // Without it only the hardware decoders are lost.
        #[cfg(target_os = "android")]
        if let Err(e) = super::encode::register_java_vm() {
            log::warn!("{e}");
        }
        ok
    })
}

trait ReadSeek: Read + Seek + Send {}
impl<T: Read + Seek + Send> ReadSeek for T {}

/// A demuxer over any reader: files and held media alike, through FFmpeg's custom IO.
struct Source {
    input: std::mem::ManuallyDrop<ffmpeg::format::context::Input>,
    io: *mut ffmpeg::ffi::AVIOContext,
    opaque: *mut Box<dyn ReadSeek>,
    /// Opened again for every seek (`MediaSource::seek_afresh`).
    afresh: bool,
}

// SAFETY: the context, its IO and the reader move together and are used by one thread at a time.
unsafe impl Send for Source {}

impl Drop for Source {
    fn drop(&mut self) {
        // SAFETY: the input closes first (it does not own a custom pb), then the pb and its
        // buffer, then the reader the pb pointed at.
        unsafe {
            std::mem::ManuallyDrop::drop(&mut self.input);
            if !self.io.is_null() {
                ffmpeg::ffi::av_freep(&mut (*self.io).buffer as *mut *mut u8 as *mut std::ffi::c_void);
                ffmpeg::ffi::avio_context_free(&mut self.io);
            }
            drop(Box::from_raw(self.opaque));
        }
    }
}

unsafe extern "C" fn io_read(opaque: *mut std::ffi::c_void, buf: *mut u8, size: i32) -> i32 {
    // SAFETY: FFmpeg hands back the reader it was given and a buffer of `size` bytes.
    let r = unsafe { &mut *(opaque as *mut Box<dyn ReadSeek>) };
    let out = unsafe { std::slice::from_raw_parts_mut(buf, size.max(0) as usize) };
    match r.read(out) {
        Ok(0) => ffmpeg::ffi::AVERROR_EOF,
        Ok(n) => n as i32,
        Err(_) => -5,
    }
}

unsafe extern "C" fn io_seek(opaque: *mut std::ffi::c_void, offset: i64, whence: i32) -> i64 {
    // SAFETY: as io_read.
    let r = unsafe { &mut *(opaque as *mut Box<dyn ReadSeek>) };
    if whence & ffmpeg::ffi::AVSEEK_SIZE as i32 != 0 {
        let Ok(here) = r.stream_position() else { return -1 };
        let size = r.seek(SeekFrom::End(0)).map_or(-1, |s| s as i64);
        let _ = r.seek(SeekFrom::Start(here));
        return size;
    }
    let to = match whence & !(ffmpeg::ffi::AVSEEK_FORCE as i32) {
        0 => SeekFrom::Start(offset.max(0) as u64),
        1 => SeekFrom::Current(offset),
        2 => SeekFrom::End(offset),
        _ => return -1,
    };
    r.seek(to).map_or(-1, |p| p as i64)
}

impl Source {
    /// Where the file's clock starts, when that is well past zero: a stream cut from a longer
    /// recording keeps its times, and positions count from its own beginning.
    fn start_us(&self) -> i64 {
        // SAFETY: the format context this Source owns.
        let t = unsafe { (*self.input.as_ptr()).start_time };
        if t != ffmpeg::ffi::AV_NOPTS_VALUE && t > 2_000_000 { t } else { 0 }
    }

    fn seek(&mut self, ms: u64) {
        if self.afresh {
            self.reopen();
        }
        let ts = (ms as i64) * 1000 + self.start_us();
        let _ = self.input.seek(ts, ..ts + 1);
    }

    /// A new demuxer on the same reader, with nothing indexed; the same streams stay discarded.
    fn reopen(&mut self) {
        let empty: Box<dyn ReadSeek> = Box::new(std::io::empty());
        // SAFETY: the reader the pb reads through, swapped out while nothing is reading.
        let mut reader = std::mem::replace(unsafe { &mut *self.opaque }, empty);
        if reader.seek(SeekFrom::Start(0)).is_err() {
            return;
        }
        let Some(mut new) = Source::open(reader) else { return };
        // SAFETY: both format contexts are owned here; only their streams' flags are touched.
        unsafe {
            let (old, fresh) = (self.input.as_mut_ptr(), new.input.as_mut_ptr());
            for i in 0..(*old).nb_streams.min((*fresh).nb_streams) as usize {
                (**(*fresh).streams.add(i)).discard = (**(*old).streams.add(i)).discard;
            }
        }
        new.afresh = true;
        *self = new;
    }

    fn open(reader: Box<dyn ReadSeek>) -> Option<Source> {
        if !init() {
            return None;
        }
        const BUF: usize = 64 * 1024;
        // SAFETY: each FFmpeg allocation is checked, and freed on the failure paths below or by
        // Drop once the Source owns it.
        unsafe {
            let opaque = Box::into_raw(Box::new(reader));
            let buf = ffmpeg::ffi::av_malloc(BUF) as *mut u8;
            if buf.is_null() {
                drop(Box::from_raw(opaque));
                return None;
            }
            let mut io = ffmpeg::ffi::avio_alloc_context(
                buf,
                BUF as i32,
                0,
                opaque as *mut std::ffi::c_void,
                Some(io_read),
                None,
                Some(io_seek),
            );
            if io.is_null() {
                ffmpeg::ffi::av_free(buf as *mut std::ffi::c_void);
                drop(Box::from_raw(opaque));
                return None;
            }
            let fail = |mut io: *mut ffmpeg::ffi::AVIOContext| {
                ffmpeg::ffi::av_freep(&mut (*io).buffer as *mut *mut u8 as *mut std::ffi::c_void);
                ffmpeg::ffi::avio_context_free(&mut io);
                drop(Box::from_raw(opaque));
            };
            let mut ctx = ffmpeg::ffi::avformat_alloc_context();
            if ctx.is_null() {
                fail(io);
                return None;
            }
            (*ctx).pb = io;
            (*ctx).flags |= ffmpeg::ffi::AVFMT_FLAG_CUSTOM_IO as i32;
            if ffmpeg::ffi::avformat_open_input(&mut ctx, std::ptr::null(), std::ptr::null(), std::ptr::null_mut()) < 0 {
                fail(io);
                return None;
            }
            if ffmpeg::ffi::avformat_find_stream_info(ctx, std::ptr::null_mut()) < 0 {
                ffmpeg::ffi::avformat_close_input(&mut ctx);
                fail(io);
                return None;
            }
            let input = ffmpeg::format::context::Input::wrap(ctx);
            io = (*ctx).pb;
            Some(Source { input: std::mem::ManuallyDrop::new(input), io, opaque, afresh: false })
        }
    }
}

/// Degrees clockwise the file asks the picture be turned.
fn rotation(stream: &ffmpeg::format::stream::Stream) -> u16 {
    // SAFETY: reads the stream's own side-data array.
    let deg = unsafe {
        let par = stream.parameters().as_ptr();
        let sd = ffmpeg::ffi::av_packet_side_data_get(
            (*par).coded_side_data,
            (*par).nb_coded_side_data,
            ffmpeg::ffi::AVPacketSideDataType::AV_PKT_DATA_DISPLAYMATRIX,
        );
        if sd.is_null() || (*sd).size < 36 {
            return 0;
        }
        ffmpeg::ffi::av_display_rotation_get((*sd).data as *const i32)
    };
    if !deg.is_finite() {
        return 0;
    }
    let cw = (-deg).rem_euclid(360.);
    (((cw / 90.).round() as u16) % 4) * 90
}

/// A decoded frame: FFmpeg's, or rav1d's for AV1 (FFmpeg's build carries no AV1 decoder).
enum Pic {
    Ff(ffmpeg::frame::Video),
    Av1(crate::av1::Picture),
    /// VideoToolbox's and its presentation time: 4:2:0 as decoded, or BGRA already at the size
    /// asked for where the GPU scales.
    #[cfg(target_os = "macos")]
    Vt(crate::vt::Buffer, i64, Look),
}

impl Pic {
    fn empty() -> Pic {
        Pic::Ff(ffmpeg::frame::Video::empty())
    }
}

enum Dec {
    Ff(ffmpeg::decoder::Video),
    /// With the stream's coded size.
    Av1(crate::av1::Decoder, (u32, u32)),
    #[cfg(target_os = "macos")]
    Vt(Vt),
}

/// A hardware picture's display size and matrix, from the stream.
#[cfg(target_os = "macos")]
#[derive(Clone, Copy)]
struct Look {
    size: (u32, u32),
    bt709: bool,
    full: bool,
}

/// The hardware decoder, its pictures put back in presentation order: it hands them out in
/// decode order.
#[cfg(target_os = "macos")]
struct Vt {
    session: crate::vt::Session,
    size: (u32, u32),
    /// Pictures decoded and not yet out, by presentation time.
    held: std::collections::BTreeMap<i64, crate::vt::Buffer>,
    look: Look,
    /// How many a picture may wait behind: the stream's reorder depth.
    depth: usize,
}

struct Video {
    src: Source,
    index: usize,
    decoder: Dec,
    tb: f64,
    rot: u16,
    /// Packets before this time skip what nothing refers to.
    skip_below: i64,
}

impl Video {
    /// `threads`: 0 for FFmpeg's choice. A poster wants one: each frame thread holds its own buffers.
    fn open(reader: Box<dyn ReadSeek>, threads: usize) -> Option<(Video, Option<usize>)> {
        let src = Source::open(reader)?;
        let index = src.input.streams().best(ffmpeg::media::Type::Video)?.index();
        let audio = src.input.streams().best(ffmpeg::media::Type::Audio).map(|s| s.index());
        Some((Video::of(src, index, threads)?, audio))
    }

    fn of(src: Source, index: usize, threads: usize) -> Option<Video> {
        let stream = src.input.stream(index)?;
        let tb = f64::from(stream.time_base());
        let rot = rotation(&stream);
        let params = stream.parameters();
        let (pixels, fps) = (pixels(&stream), f64::from(stream.avg_frame_rate()));
        let threads = if threads > 0 { threads } else { playback_threads(pixels, fps) };
        let decoder = if params.id() == ffmpeg::codec::Id::AV1 {
            // SAFETY: the stream's codec parameters, read while `src` owns them.
            let size = unsafe { ((*params.as_ptr()).width.max(0) as u32, (*params.as_ptr()).height.max(0) as u32) };
            Dec::Av1(crate::av1::Decoder::new(threads, threads)?, size)
        } else {
            let mut ctx = ffmpeg::codec::context::Context::from_parameters(params).ok()?;
            ctx.set_threading(ffmpeg::threading::Config { kind: ffmpeg::threading::Type::Frame, count: threads });
            Dec::Ff(ctx.decoder().video().ok()?)
        };
        Some(Video { src, index, decoder, tb, rot, skip_below: i64::MIN })
    }

    fn size(&self) -> (u32, u32) {
        let (w, h) = match &self.decoder {
            Dec::Ff(d) => (d.width(), d.height()),
            Dec::Av1(_, size) => *size,
            #[cfg(target_os = "macos")]
            Dec::Vt(v) => v.size,
        };
        if self.rot % 180 == 90 { (h, w) } else { (w, h) }
    }

    fn pts(&self, f: &Pic) -> u64 {
        let t = match f {
            Pic::Ff(f) => f.timestamp(),
            Pic::Av1(p) => Some(p.timestamp()).filter(|&t| t != i64::MIN),
            #[cfg(target_os = "macos")]
            Pic::Vt(_, t, _) => Some(*t),
        };
        let start = self.src.start_us() as f64 / 1000.;
        t.map_or(0, |t| (t as f64 * self.tb * 1000. - start).max(0.) as u64)
    }

    /// A frame out of the decoder, if one is ready.
    fn receive(&mut self, frame: &mut Pic, eof: bool) -> bool {
        match &mut self.decoder {
            Dec::Ff(d) => {
                if !matches!(frame, Pic::Ff(_)) {
                    *frame = Pic::empty();
                }
                let Pic::Ff(f) = frame else { return false };
                d.receive_frame(f).is_ok()
            }
            Dec::Av1(d, _) => {
                let p = if eof { d.drain() } else { d.picture().ok().flatten() };
                p.map(|p| *frame = Pic::Av1(p)).is_some()
            }
            #[cfg(target_os = "macos")]
            Dec::Vt(v) => {
                if !eof && v.held.len() <= v.depth {
                    return false;
                }
                v.held.pop_first().map(|(t, b)| *frame = Pic::Vt(b, t, v.look)).is_some()
            }
        }
    }

    fn send_eof(&mut self) {
        if let Dec::Ff(d) = &mut self.decoder {
            let _ = d.send_eof();
        }
    }

    /// Reads on until a frame is out, or None at the end.
    fn next(&mut self, frame: &mut Pic, eof: &mut bool) -> Option<()> {
        loop {
            if self.receive(frame, *eof) {
                return Some(());
            }
            if *eof {
                return None;
            }
            // A full AV1 queue takes nothing more until a picture leaves.
            if let Dec::Av1(d, _) = &self.decoder
                && d.waiting()
            {
                continue;
            }
            let mut packet = ffmpeg::Packet::empty();
            match packet.read(&mut self.src.input) {
                Ok(()) if packet.stream() == self.index => match &mut self.decoder {
                    Dec::Ff(d) => {
                        // On the way to a target, pictures nothing refers to are not decoded.
                        let early = packet.pts().is_some_and(|p| p < self.skip_below);
                        // SAFETY: a decoding option of the context `d` owns, read per packet.
                        unsafe { (*d.as_mut_ptr()).skip_frame = if early { ffmpeg::ffi::AVDiscard::AVDISCARD_NONREF } else { ffmpeg::ffi::AVDiscard::AVDISCARD_DEFAULT } };
                        let _ = d.send_packet(&packet);
                    }
                    Dec::Av1(d, _) => {
                        if let Some(data) = packet.data() {
                            let _ = d.send_at(data, packet.pts().unwrap_or(i64::MIN));
                        }
                    }
                    #[cfg(target_os = "macos")]
                    Dec::Vt(v) => {
                        if let (Some(data), Some(pts)) = (packet.data(), packet.pts())
                            && let Some(b) = v.session.decode(data)
                        {
                            v.held.insert(pts, b);
                        }
                    }
                },
                Ok(()) => {}
                Err(_) => {
                    *eof = true;
                    self.send_eof();
                }
            }
        }
    }

    /// Whether no keyframe separates the two moments. Without an index, only when close.
    fn same_run(&self, a: u64, b: u64) -> bool {
        match (self.keyframe(a), self.keyframe(b)) {
            (Some(x), Some(y)) => x == y && a.abs_diff(b) < 30_000,
            _ => a.abs_diff(b) < 1000,
        }
    }

    /// Decodes every picture from `ms` on.
    fn exact_from(&mut self, ms: u64) {
        self.skip_below = ((ms as f64 / 1000. + self.src.start_us() as f64 / 1e6) / self.tb) as i64;
    }

    /// The index entry a seek to `ms` would start from.
    fn keyframe(&self, ms: u64) -> Option<i64> {
        let ts = ((ms as f64 / 1000. + self.src.start_us() as f64 / 1e6) / self.tb) as i64;
        let stream = self.src.input.stream(self.index)?;
        // SAFETY: the stream is the demuxer's own, and the entry is read before anything can grow the index.
        unsafe {
            let e = ffmpeg::ffi::avformat_index_get_entry_from_timestamp(stream.as_ptr() as *mut _, ts, ffmpeg::ffi::AVSEEK_FLAG_BACKWARD as i32);
            (!e.is_null()).then(|| (*e).timestamp)
        }
    }

    fn seek(&mut self, ms: u64) {
        self.src.seek(ms);
        match &mut self.decoder {
            Dec::Ff(d) => d.flush(),
            Dec::Av1(d, _) => d.flush(),
            #[cfg(target_os = "macos")]
            Dec::Vt(v) => v.held.clear(),
        }
    }

    /// Playback through the hardware decoder where it takes the stream. Its 4:2:0 pictures go
    /// through the same conversion as FFmpeg's, so they draw identically; `VECTOR_VT_VIDEO=gpu`
    /// has the GPU scale them to BGRA at `target` instead (the clip unturned only).
    #[cfg(target_os = "macos")]
    fn use_hardware(&mut self, target: (u32, u32)) {
        let mode = std::env::var("VECTOR_VT_VIDEO").unwrap_or_default();
        if mode != "0" {
            let _ = self.hardware((mode == "gpu" && self.rot == 0).then_some(target));
        }
    }

    /// Switches an unread stream to the hardware decoder where it takes it, and returns the one
    /// replaced; `scaled` has the GPU hand out BGRA at that size.
    #[cfg(target_os = "macos")]
    fn hardware(&mut self, scaled: Option<(u32, u32)>) -> Option<Dec> {
        let stream = self.src.input.stream(self.index)?;
        let params = stream.parameters();
        let codec = match params.id() {
            ffmpeg::codec::Id::H264 => crate::vt::Codec::H264,
            ffmpeg::codec::Id::HEVC => crate::vt::Codec::Hevc,
            ffmpeg::codec::Id::AV1 => crate::vt::Codec::Av1,
            _ => return None,
        };
        // SAFETY: the stream's codec parameters and extradata, read while `src` owns them.
        let (config, size, delay, look) = unsafe {
            let p = &*params.as_ptr();
            let config = if p.extradata.is_null() || p.extradata_size <= 0 {
                &[][..]
            } else {
                std::slice::from_raw_parts(p.extradata, p.extradata_size as usize)
            };
            use ffmpeg::ffi::AVColorSpace as S;
            let size = (p.width.max(0) as u32, p.height.max(0) as u32);
            let bt709 = match p.color_space {
                S::AVCOL_SPC_BT709 | S::AVCOL_SPC_BT2020_NCL | S::AVCOL_SPC_BT2020_CL => true,
                S::AVCOL_SPC_BT470BG | S::AVCOL_SPC_SMPTE170M => false,
                _ => size.1 >= 720,
            };
            let full = p.color_range == ffmpeg::ffi::AVColorRange::AVCOL_RANGE_JPEG;
            (config.to_vec(), size, p.video_delay.max(0) as usize, Look { size, bt709, full })
        };
        let session = match scaled {
            Some(to) => crate::vt::Session::scaled(codec, &config, size.0, size.1, to),
            None => crate::vt::Session::new(codec, &config, size.0, size.1),
        };
        let vt = Dec::Vt(Vt { session: session?, size, held: Default::default(), look, depth: delay.max(2) });
        Some(std::mem::replace(&mut self.decoder, vt))
    }
}

/// Below this a software decode is as cheap as opening MediaCodec, and starts sooner.
#[cfg(target_os = "android")]
const HARDWARE_PIXELS: u64 = 854 * 480;

#[cfg(target_os = "android")]
impl Video {
    /// Switches an unread stream to the phone's decoder where it takes it, and returns the one
    /// replaced. It hands out NV12 or 4:2:0 planes, converted as FFmpeg's own are.
    fn hardware(&mut self) -> Option<Dec> {
        let stream = self.src.input.stream(self.index)?;
        if pixels(&stream) <= HARDWARE_PIXELS {
            return None;
        }
        let params = stream.parameters();
        let name = match params.id() {
            ffmpeg::codec::Id::H264 => "h264_mediacodec",
            ffmpeg::codec::Id::HEVC => "hevc_mediacodec",
            ffmpeg::codec::Id::VP8 => "vp8_mediacodec",
            ffmpeg::codec::Id::VP9 => "vp9_mediacodec",
            _ => return None,
        };
        let codec = ffmpeg::codec::decoder::find_by_name(name)?;
        let ctx = ffmpeg::codec::context::Context::from_parameters(params).ok()?;
        let decoder = Dec::Ff(ctx.decoder().open_as(codec).ok()?.video().ok()?);
        Some(std::mem::replace(&mut self.decoder, decoder))
    }

    /// The hardware decoder, kept only if it gives a picture: some open and then refuse a stream.
    fn use_hardware(&mut self) {
        let Some(software) = self.hardware() else { return };
        let (mut frame, mut eof) = (Pic::empty(), false);
        if self.next(&mut frame, &mut eof).is_none() {
            log::info!("video: the hardware decoder gave nothing, decoding in software");
            self.decoder = software;
        }
        self.seek(0);
    }
}

/// A HEIF sequence's track a frame at a time, for the animation path: its delay first, its
/// pixels only for a frame that is kept.
pub struct Sequence {
    video: Video,
    eof: bool,
    at: Pic,
    ahead: Option<Pic>,
    /// A frame's length when the next one gives none: the track's own rate.
    each: u32,
    /// Whether the first frame asks for the hardware decoder.
    #[cfg(target_os = "macos")]
    hardware: bool,
}

impl Sequence {
    /// The track with the most frames, its size as shown, and how many frames it says it has.
    pub fn open(bytes: impl AsRef<[u8]> + Send + 'static) -> Option<(Sequence, u32, u32, usize)> {
        let src = Source::open(Box::new(std::io::Cursor::new(bytes)))?;
        let (index, count, rate) = src
            .input
            .streams()
            .filter(|s| s.parameters().medium() == ffmpeg::media::Type::Video)
            .map(|s| (s.index(), s.frames().max(0) as usize, f64::from(s.avg_frame_rate())))
            .max_by_key(|&(_, n, _)| n)?;
        if count < 2 {
            return None;
        }
        let threads = clip_threads(pixels(&src.input.stream(index)?), rate);
        let video = Video::of(src, index, threads)?;
        #[cfg(target_os = "macos")]
        let hardware = clip_hardware(&video);
        let (w, h) = video.size();
        let each = if rate > 0. { (1000. / rate).round().max(1.) as u32 } else { 100 };
        let seq = Sequence {
            video,
            eof: false,
            at: Pic::empty(),
            ahead: None,
            each,
            #[cfg(target_os = "macos")]
            hardware,
        };
        Some((seq, w, h, count))
    }

    fn decoded(&mut self) -> Option<Pic> {
        // At the first frame, not at `open`: many opens only ask the size.
        #[cfg(target_os = "macos")]
        if std::mem::take(&mut self.hardware)
            && let Some(software) = self.video.hardware(None)
        {
            let mut f = Pic::empty();
            if self.video.next(&mut f, &mut self.eof).is_some() {
                return Some(f);
            }
            self.video.decoder = software;
            self.video.seek(0);
            self.eof = false;
        }
        let mut f = Pic::empty();
        self.video.next(&mut f, &mut self.eof)?;
        Some(f)
    }

    /// The next frame's length in ms; None at the end.
    pub fn advance(&mut self) -> Option<u32> {
        let at = match self.ahead.take() {
            Some(f) => f,
            None => self.decoded()?,
        };
        self.ahead = self.decoded();
        let delay = match &self.ahead {
            Some(next) => self.video.pts(next).saturating_sub(self.video.pts(&at)) as u32,
            None => 0,
        };
        self.at = at;
        Some(if delay == 0 { self.each } else { delay })
    }

    /// The frame `advance` reached, as straight BGRA at its shown size or `to`.
    pub fn take(&mut self, to: Option<(u32, u32)>) -> image::RgbaImage {
        let size = to.unwrap_or_else(|| self.video.size());
        convert(&self.at, size, self.video.rot).unwrap_or_else(|| image::RgbaImage::new(size.0.max(1), size.1.max(1)))
    }
}

/// A short clip decodes in software until its frames are large: below this one software thread
/// plays it for the same CPU, and opening a hardware session delays the first frame. `VECTOR_VT_CLIPS=0/1` forces either.
#[cfg(target_os = "macos")]
fn clip_hardware(v: &Video) -> bool {
    const FROM: u64 = 1920 * 1080;
    let codec = v.src.input.stream(v.index).map(|s| s.parameters().id());
    let (w, h) = v.size();
    matches!(codec, Some(ffmpeg::codec::Id::AV1 | ffmpeg::codec::Id::H264))
        && match std::env::var("VECTOR_VT_CLIPS").as_deref() {
            Ok("0") => false,
            Ok("1") => true,
            _ => u64::from(w) * u64::from(h) >= FROM,
        }
}

/// A frame's pixels as coded.
fn pixels(stream: &ffmpeg::format::stream::Stream) -> u64 {
    let params = stream.parameters();
    // SAFETY: the stream's codec parameters, alive while `params` is.
    unsafe { (*params.as_ptr()).width.max(0) as u64 * (*params.as_ptr()).height.max(0) as u64 }
}

/// One thread where it keeps up, as handing frames between threads costs more CPU and memory:
/// the pixels a second a slow phone's core decodes and converts.
fn clip_threads(pixels: u64, fps: f64) -> usize {
    if pixels as f64 * fps <= 30e6 { 1 } else { 2 }
}

/// Each frame thread holds frames of its own: FFmpeg's default of one per core costs ~80 MB a
/// 1080p clip, and two keep up with 1080p30.
fn playback_threads(pixels: u64, fps: f64) -> usize {
    if pixels > 1920 * 1088 || fps > 31. { 4 } else { 2 }
}

/// What a picture's taps are worked out for: its size, the size drawn, its range.
#[cfg(target_os = "macos")]
type TapsFor = (usize, usize, (u32, u32), bool);

/// A hardware picture handed on whole, with the taps that convert it at `target`; the taps are
/// worked out once per picture size and range.
#[cfg(target_os = "macos")]
fn gpu_frame(
    b: &crate::vt::Buffer,
    look: &Look,
    target: (u32, u32),
    rot: u16,
    cache: &mut Option<(TapsFor, Option<yuv::GpuTaps>)>,
) -> Option<Pixels> {
    let (depth, full) = b.layout()?;
    let full = full || look.full;
    let pb = b.pixel_buffer();
    let w = objc2_core_video::CVPixelBufferGetWidth(pb).min(look.size.0 as usize);
    let h = objc2_core_video::CVPixelBufferGetHeight(pb).min(look.size.1 as usize);
    let key = (w, h, target, full);
    if cache.as_ref().is_none_or(|(k, _)| *k != key) {
        *cache = Some((key, yuv::gpu_taps(w, h, target.0 as usize, target.1 as usize, rot, full, look.bt709)));
    }
    let t = cache.as_ref()?.1.as_ref()?;
    Some(Pixels::Yuv(gpui::YuvFrame {
        buffer: b.retained(),
        width: target.0,
        height: target.1,
        ten_bit: depth != 8,
        matrix: t.matrix,
        y_off: t.y_off,
        cols: t.cols.clone(),
        rows: t.rows.clone(),
    }))
}

fn convert(f: &Pic, target: (u32, u32), rot: u16) -> Option<image::RgbaImage> {
    let f = match f {
        Pic::Ff(f) => f,
        Pic::Av1(p) => return to_image(&p.yuv()?, target, rot),
        #[cfg(target_os = "macos")]
        Pic::Vt(b, _, look) => {
            let Some(l) = crate::vt::Locked::new(b.clone()) else {
                let (w, h) = (target.0 as usize, target.1 as usize);
                let mut out = super::frame_buffer(w * h * 4);
                return b.copy_bgra(w, h, &mut out).then(|| image::RgbaImage::from_raw(target.0, target.1, out)).flatten();
            };
            let plane = |i: usize| yuv::Plane { data: l.plane(i), stride: l.stride(i) };
            let y = yuv::Yuv {
                w: l.width.min(look.size.0 as usize),
                h: l.height.min(look.size.1 as usize),
                y: plane(0),
                u: plane(1),
                v: None,
                shift: (1, 1),
                depth: if l.depth == 8 { yuv::Depth::U8 } else { yuv::Depth::High },
                full_range: l.full || look.full,
                bt709: look.bt709,
            };
            return to_image(&y, target, rot);
        }
    };
    use ffmpeg::format::Pixel as P;
    let (shift, depth, nv, full) = match f.format() {
        P::YUV420P => ((1, 1), yuv::Depth::U8, false, false),
        P::YUVJ420P => ((1, 1), yuv::Depth::U8, false, true),
        P::YUV422P => ((1, 0), yuv::Depth::U8, false, false),
        P::YUVJ422P => ((1, 0), yuv::Depth::U8, false, true),
        P::YUV444P => ((0, 0), yuv::Depth::U8, false, false),
        P::YUVJ444P => ((0, 0), yuv::Depth::U8, false, true),
        P::NV12 => ((1, 1), yuv::Depth::U8, true, false),
        P::YUV420P10LE => ((1, 1), yuv::Depth::Low(10), false, false),
        P::YUV422P10LE => ((1, 0), yuv::Depth::Low(10), false, false),
        P::YUV444P10LE => ((0, 0), yuv::Depth::Low(10), false, false),
        P::YUV420P12LE => ((1, 1), yuv::Depth::Low(12), false, false),
        P::P010LE => ((1, 1), yuv::Depth::High, true, false),
        _ => return None,
    };
    let full = full || f.color_range() == ffmpeg::color::Range::JPEG;
    let bt709 = match f.color_space() {
        ffmpeg::color::Space::BT709 | ffmpeg::color::Space::BT2020NCL | ffmpeg::color::Space::BT2020CL => true,
        ffmpeg::color::Space::BT470BG | ffmpeg::color::Space::SMPTE170M => false,
        _ => f.height() >= 720,
    };
    let plane = |i: usize| yuv::Plane { data: f.data(i), stride: f.stride(i) };
    let y = yuv::Yuv {
        w: f.width() as usize,
        h: f.height() as usize,
        y: plane(0),
        u: plane(1),
        v: (!nv).then(|| plane(2)),
        shift,
        depth,
        full_range: full,
        bt709,
    };
    to_image(&y, target, rot)
}

fn to_image(y: &yuv::Yuv, target: (u32, u32), rot: u16) -> Option<image::RgbaImage> {
    let (ow, oh) = (target.0 as usize, target.1 as usize);
    let mut out = super::frame_buffer(ow * oh * 4);
    yuv::convert(y, ow, oh, rot, &mut out);
    image::RgbaImage::from_raw(target.0, target.1, out)
}

fn seeks_afresh(input: &AudioInput) -> bool {
    matches!(input, AudioInput::Held(s) if s.seek_afresh())
}

/// `within`: the box, in device pixels, its poster is made for. `at`: the moment the poster shows.
pub fn probe(input: AudioInput, within: (f32, f32), at: u64) -> Option<Info> {
    let afresh = seeks_afresh(&input);
    probe_reader(Box::new(Reader(input.open().ok()?)), within, at, afresh)
}

pub fn probe_bytes(bytes: std::sync::Arc<Vec<u8>>, within: (f32, f32)) -> Option<Info> {
    struct Shared(std::sync::Arc<Vec<u8>>);
    impl AsRef<[u8]> for Shared {
        fn as_ref(&self) -> &[u8] {
            &self.0
        }
    }
    probe_reader(Box::new(std::io::Cursor::new(Shared(bytes))), within, 0, false)
}

fn probe_reader(reader: Box<dyn ReadSeek>, within: (f32, f32), at: u64, afresh: bool) -> Option<Info> {
    let _trim = crate::trim::OnDrop;
    // Reaching a moment decodes from the keyframe before it.
    let (mut v, audio) = Video::open(reader, if at > 0 { 0 } else { 1 })?;
    v.src.afresh = afresh;
    let (w, h) = v.size();
    if w == 0 || h == 0 {
        return None;
    }
    let mut duration = v.src.input.duration().max(0) as u64 / 1000;
    if duration == 0
        && let Some(s) = v.src.input.stream(v.index)
    {
        duration = (s.duration().max(0) as f64 * v.tb * 1000.) as u64;
    }
    let mut frame = Pic::empty();
    let mut eof = false;
    if at > 0 {
        v.exact_from(at.saturating_sub(SKIP_MARGIN_MS));
        v.seek(at);
        // The last picture at or before `at`, or the first after it.
        let mut later = Pic::empty();
        let mut got = false;
        while v.next(&mut later, &mut eof).is_some() {
            let past = v.pts(&later) > at;
            if past && got {
                break;
            }
            std::mem::swap(&mut frame, &mut later);
            got = true;
            if past {
                break;
            }
        }
        if !got {
            v.exact_from(0);
            v.seek(0);
            eof = false;
            v.next(&mut frame, &mut eof)?;
        }
    } else {
        v.next(&mut frame, &mut eof)?;
    }
    let image = convert(&frame, pixels_in(within, w, h), v.rot)?;
    Some(Info {
        w,
        h,
        duration,
        audio: audio.is_some(),
        poster: Some(Arc::new(RenderImage::new(vec![image::Frame::new(image)]))),
    })
}

/// The decoder thread: frames ahead of the clock until the queue is full, a seek starting a new
/// generation so stale ones are known on arrival.
/// `gpu`: hardware pictures go out as they are, for the GPU to convert as it draws.
pub fn decode(input: AudioInput, target: Target, from: u64, cmds: Receiver<Cmd>, out: SyncSender<Out>, gpu: bool) -> Option<()> {
    let reader: Box<dyn ReadSeek> = Box::new(Reader(input.open().ok()?));
    let (mut v, _) = Video::open(reader, 0)?;
    v.src.afresh = seeks_afresh(&input);
    let size = std::cell::Cell::new(target.get());
    #[cfg(target_os = "macos")]
    v.use_hardware(size.get());
    #[cfg(target_os = "android")]
    v.use_hardware();
    let rot = v.rot;
    #[cfg(target_os = "macos")]
    let gpu = gpu && gpui::yuv_on_gpu() && std::env::var("VECTOR_VT_VIDEO").map_or(true, |m| m != "cpu");
    #[cfg(target_os = "macos")]
    let mut taps: Option<(TapsFor, Option<yuv::GpuTaps>)> = None;
    #[cfg(not(target_os = "macos"))]
    let _ = gpu;
    #[cfg_attr(not(target_os = "macos"), allow(unused_mut))]
    let mut image_of = |pic: &Pic| -> Option<Pixels> {
        #[cfg(target_os = "macos")]
        if let Pic::Vt(b, _, look) = pic
            && gpu
            && let Some(i) = gpu_frame(b, look, size.get(), rot, &mut taps)
        {
            return Some(i);
        }
        convert(pic, size.get(), rot).map(Pixels::Rgba)
    };
    // A hardware picture handed on whole weighs what the decoder's does, not what it draws at.
    #[cfg(target_os = "macos")]
    let whole = match &v.decoder {
        Dec::Vt(d) if gpu => Some(d.size.0 as usize * d.size.1 as usize * 3 / 2),
        _ => None,
    };
    #[cfg(not(target_os = "macos"))]
    let whole = None;
    let weight = |(w, h): (u32, u32)| whole.unwrap_or(w as usize * h as usize * 4);
    // The GPU scales in this mode, to the size its session opened with.
    #[cfg(target_os = "macos")]
    let fixed = std::env::var("VECTOR_VT_VIDEO").is_ok_and(|m| m == "gpu");
    #[cfg(not(target_os = "macos"))]
    let fixed = false;
    let mut at = Cursor { skip: from, ..Default::default() };
    let mut back = Back::new(&v, weight(size.get()));
    v.exact_from(from.saturating_sub(SKIP_MARGIN_MS));
    if from > 0 {
        v.seek(from);
    }
    let mut frame = Pic::empty();
    // The last picture before a seek's target: a recording of a still screen has no other
    // for as long as it stays still.
    let mut before = Pic::empty();
    loop {
        if !fixed && size.replace(target.get()) != size.get() {
            back.weigh(weight(size.get()));
        }
        let mut incoming = at.inbox.take();
        // Not read until a seek has a picture out, or a fast drag would only ever restart it.
        if at.pos.is_some() || at.idle {
            loop {
                match cmds.try_recv() {
                    Ok(Cmd::Stop) | Err(TryRecvError::Disconnected) => return Some(()),
                    Ok(c) => incoming = Some(c),
                    Err(TryRecvError::Empty) => break,
                }
            }
        }
        // A drag holds its picture once reached: what was set aside applies, else the next word.
        if at.idle && incoming.is_none() {
            incoming = match at.deferred.take() {
                Some(c) => Some(c),
                None => Some(cmds.recv().ok()?),
            };
        }
        match incoming {
            Some(Cmd::Stop) => return Some(()),
            // A held bar moved within its picture, or back onto one kept from the way there.
            Some(Cmd::Scrub(ms, g)) if at.idle && g == at.epoch && at.shown.is_some_and(|s| ms < at.until && (ms >= s || back.covers(ms))) => {
                at.skip = ms;
                if at.shown.is_some_and(|s| ms < s)
                    && let Some((pts, above, image)) = back.take(ms)
                {
                    match deliver(&out, &cmds, Out::Frame { epoch: g, pts, image }) {
                        Delivery::Sent => (at.shown, at.until) = (Some(pts), above),
                        Delivery::Instead(c) => at.inbox = Some(c),
                        Delivery::Gone => return Some(()),
                    }
                }
                match deliver(&out, &cmds, Out::Reached { epoch: g, ms }) {
                    Delivery::Sent => {}
                    Delivery::Instead(c) => at.inbox = Some(c),
                    Delivery::Gone => return Some(()),
                }
                continue;
            }
            Some(c) => at.apply(c, &mut v, &before, &mut back),
            None => {}
        }
        let got = if std::mem::take(&mut at.ahead) {
            true
        } else {
            let got = v.next(&mut frame, &mut at.eof).is_some();
            // A failed read leaves `frame` emptied.
            at.valid = got;
            if got {
                at.pos = Some(v.pts(&frame));
            }
            got
        };
        let pts = if got { v.pts(&frame) } else { 0 };
        let short = got && pts <= at.skip;
        if short {
            std::mem::swap(&mut frame, &mut before);
            at.held = true;
            at.valid = false;
            if back.from.is_some_and(|f| pts >= f) {
                back.push(pts, image_of(&before)?);
            }
            // Pictures on the way show only where they near the target, so dragging back
            // never flashes the keyframe.
            let nearer = at.shown.is_none_or(|s| pts.abs_diff(at.skip) < s.abs_diff(at.skip));
            if !at.scrubbing || !nearer || at.sent.elapsed() < PROGRESS_EVERY {
                continue;
            }
        }
        if at.scrubbing {
            let on_screen = if at.held { Some(&before) } else { got.then_some(&frame) };
            if let Some(pic) = on_screen
                && at.shown != Some(v.pts(pic))
            {
                let image = image_of(pic)?;
                let pts = v.pts(pic);
                match deliver(&out, &cmds, Out::Frame { epoch: at.epoch, pts, image }) {
                    Delivery::Sent => {
                        at.until = if at.held && got && !short { v.pts(&frame) } else { pts + 1 };
                        (at.shown, at.sent) = (Some(pts), Instant::now());
                    }
                    Delivery::Instead(c) => at.inbox = Some(c),
                    Delivery::Gone => return Some(()),
                }
            }
            if !short {
                match deliver(&out, &cmds, Out::Reached { epoch: at.epoch, ms: at.skip }) {
                    Delivery::Sent => {}
                    Delivery::Instead(c) => at.inbox = Some(c),
                    Delivery::Gone => return Some(()),
                }
                at.ahead = got;
                at.idle = true;
            }
            continue;
        }
        let shown = [std::mem::take(&mut at.held).then_some(&before), got.then_some(&frame)];
        let mut sought = None;
        for pic in shown.into_iter().flatten() {
            let image = image_of(pic)?;
            match deliver(&out, &cmds, Out::Frame { epoch: at.epoch, pts: v.pts(pic), image }) {
                Delivery::Sent => {}
                Delivery::Instead(c) => {
                    sought = Some(c);
                    break;
                }
                Delivery::Gone => return Some(()),
            }
        }
        if sought.is_none() && !got {
            if out.send(Out::End { epoch: at.epoch }).is_err() {
                return Some(());
            }
            sought = Some(cmds.recv().ok()?);
        }
        match sought {
            Some(Cmd::Stop) => return Some(()),
            Some(c) => at.apply(c, &mut v, &before, &mut back),
            None => {}
        }
    }
}

/// How far ahead of a target every picture is decoded again.
const SKIP_MARGIN_MS: u64 = 300;
/// What the pictures kept for dragging backwards may hold.
const BACK_BYTES: usize = 24 << 20;

/// The pictures just behind a drag's target, kept as they were decoded on the way there:
/// a slow drag backwards shows them without going back to the keyframe for each.
struct Back {
    kept: std::collections::VecDeque<(u64, Pixels)>,
    most: usize,
    /// A picture's length.
    each: u64,
    /// Keeping from here on the current catch-up.
    from: Option<u64>,
}

impl Back {
    fn new(v: &Video, weight: usize) -> Back {
        let fps = v.src.input.stream(v.index).map_or(0., |s| f64::from(s.avg_frame_rate()));
        let most = BACK_BYTES / weight.max(1);
        let each = if fps >= 1. { (1000. / fps) as u64 } else { 33 };
        Back { kept: Default::default(), most, each, from: None }
    }

    /// Its pictures weigh this much from now on.
    fn weigh(&mut self, weight: usize) {
        self.most = BACK_BYTES / weight.max(1);
        while self.kept.len() > self.most {
            self.kept.pop_front();
        }
    }

    fn clear(&mut self) {
        self.kept.clear();
        self.from = None;
    }

    /// Keeps what leads up to `ms`.
    fn lead_to(&mut self, ms: u64) {
        self.from = (self.most > 1).then(|| ms.saturating_sub(self.each * self.most as u64));
    }

    fn push(&mut self, pts: u64, image: Pixels) {
        if self.kept.len() >= self.most {
            self.kept.pop_front();
        }
        self.kept.push_back((pts, image));
    }

    fn covers(&self, ms: u64) -> bool {
        self.kept.front().is_some_and(|f| f.0 <= ms)
    }

    /// The picture on screen at `ms`, and the time of the one after it. What lies past it is
    /// dropped, so only ever ask further back.
    fn take(&mut self, ms: u64) -> Option<(u64, u64, Pixels)> {
        let mut above = ms + 1;
        while self.kept.back().is_some_and(|k| k.0 > ms) {
            above = self.kept.pop_back()?.0;
        }
        let (pts, image) = self.kept.pop_back()?;
        Some((pts, above, image))
    }
}

/// A drag shows a picture on the way to its target at most this often.
const PROGRESS_EVERY: Duration = Duration::from_millis(30);

/// Where the decoder thread stands.
struct Cursor {
    epoch: u32,
    /// The moment being decoded to.
    skip: u64,
    eof: bool,
    /// `before` holds the last picture at or before `skip`.
    held: bool,
    /// The newest picture decoded since the last seek.
    pos: Option<u64>,
    /// `frame` still holds that picture, and `ahead` that it is yet to be weighed.
    valid: bool,
    ahead: bool,
    scrubbing: bool,
    /// Holding a drag's picture, waiting for the next word.
    idle: bool,
    /// A command that arrived while a picture waited for room.
    inbox: Option<Cmd>,
    /// Set aside until the current target is reached.
    deferred: Option<Cmd>,
    /// The picture last sent to a drag, when the next one starts, and when it was sent.
    shown: Option<u64>,
    until: u64,
    sent: Instant,
}

impl Default for Cursor {
    fn default() -> Self {
        Cursor {
            epoch: 0,
            skip: 0,
            eof: false,
            held: false,
            pos: None,
            valid: false,
            ahead: false,
            scrubbing: false,
            idle: false,
            inbox: None,
            deferred: None,
            shown: None,
            until: 0,
            sent: Instant::now(),
        }
    }
}

impl Cursor {
    fn apply(&mut self, cmd: Cmd, v: &mut Video, before: &Pic, back: &mut Back) {
        let (ms, epoch, scrubbing) = match cmd {
            Cmd::Seek(ms, g) => (ms, g, false),
            Cmd::Scrub(ms, g) => (ms, g, true),
            Cmd::Stop => return,
        };
        // Decoding on is cheaper than seeking when no keyframe lies between here and there.
        let low = if self.held { Some(v.pts(before)) } else { self.pos.filter(|_| self.valid) };
        let onward = match (low, self.pos) {
            (Some(low), Some(pos)) => ms >= low && (ms <= pos || v.same_run(pos, ms)),
            _ => self.pos.is_none() && ms == self.skip && !self.eof,
        };
        // Back within the run being decoded: finish it first, or a steady drag backwards
        // restarts for ever and shows nothing.
        if !onward && scrubbing && self.scrubbing && !self.idle && epoch == self.epoch && v.same_run(self.skip, ms) {
            self.deferred = Some(Cmd::Scrub(ms, epoch));
            return;
        }
        let backwards = scrubbing && self.shown.is_some_and(|s| ms < s) && epoch == self.epoch;
        if epoch != self.epoch || scrubbing != self.scrubbing {
            self.shown = None;
        }
        (self.epoch, self.skip, self.scrubbing, self.idle, self.deferred) = (epoch, ms, scrubbing, false, None);
        back.clear();
        if backwards {
            back.lead_to(ms);
        }
        // Every picture the bar could land on or keep is decoded.
        v.exact_from(back.from.unwrap_or(ms).min(ms.saturating_sub(SKIP_MARGIN_MS)));
        if onward {
            self.ahead = self.valid;
        } else {
            (self.eof, self.held, self.pos, self.valid, self.ahead) = (false, false, None, false, false);
            v.seek(ms);
        }
    }
}

enum Delivery {
    Sent,
    /// A newer command came while the queue was full.
    Instead(Cmd),
    Gone,
}

fn deliver(out: &SyncSender<Out>, cmds: &Receiver<Cmd>, mut msg: Out) -> Delivery {
    loop {
        match out.try_send(msg) {
            Ok(()) => return Delivery::Sent,
            Err(TrySendError::Disconnected(_)) => return Delivery::Gone,
            Err(TrySendError::Full(m)) => {
                msg = m;
                match cmds.recv_timeout(Duration::from_millis(5)) {
                    Ok(Cmd::Stop) | Err(RecvTimeoutError::Disconnected) => return Delivery::Gone,
                    Ok(c) => return Delivery::Instead(c),
                    Err(RecvTimeoutError::Timeout) => {}
                }
            }
        }
    }
}

/// `size` scaled by `k`, never up.
fn shrunk(size: (u32, u32), k: f32) -> (u32, u32) {
    let k = k.min(1.);
    (((size.0 as f32 * k).round() as u32).max(1), ((size.1 as f32 * k).round() as u32).max(1))
}

/// The first picture, fitted inside `max`.
pub fn poster_within(input: AudioInput, max: (u32, u32)) -> Option<Arc<RenderImage>> {
    let _trim = crate::trim::OnDrop;
    let (mut v, _) = Video::open(Box::new(Reader(input.open().ok()?)), 1)?;
    let (w, h) = v.size();
    let size = shrunk((w, h), (max.0 as f32 / w.max(1) as f32).min(max.1 as f32 / h.max(1) as f32));
    let mut frame = Pic::empty();
    v.next(&mut frame, &mut false)?;
    let image = convert(&frame, size, v.rot)?;
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(image)])))
}

/// Pictures for the times `at` (milliseconds, ascending), each just covering `size`, until
/// `each` says stop. Keyframes come first, as they cost one decode each; a slot whose keyframe
/// is over half a step early is then sent again with a nearer picture.
pub fn stills(open: &(dyn Fn() -> Option<AudioInput> + Sync), size: (u32, u32), at: &[u64], each: &(dyn Fn(usize, image::RgbaImage) -> bool + Sync)) -> Option<()> {
    let video = || -> Option<Video> {
        let (mut v, _) = Video::open(Box::new(Reader(open()?.open().ok()?)), 1)?;
        // Deblocking is invisible at this size.
        if let Dec::Ff(d) = &mut v.decoder {
            // SAFETY: a decoding option of the context `d` owns, set before it decodes.
            unsafe { (*d.as_mut_ptr()).skip_loop_filter = ffmpeg::ffi::AVDiscard::AVDISCARD_ALL };
        }
        Some(v)
    };
    let first = video()?;
    // Slots that decode from the same keyframe, which is one job.
    let mut runs: Vec<(Option<i64>, std::ops::Range<usize>)> = Vec::new();
    for (i, &ms) in at.iter().enumerate() {
        let key = first.keyframe(ms);
        match runs.last_mut() {
            Some((k, slots)) if key.is_some() && *k == key => slots.end = i + 1,
            _ => runs.push((key, i..i + 1)),
        }
    }
    let slack = at.windows(2).map(|w| w[1].saturating_sub(w[0])).min().unwrap_or(0) / 2;
    // Leaves most of the machine to whatever else is running, a game included.
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get() / 2).clamp(1, 3).min(runs.len().max(1));
    let stop = AtomicBool::new(false);
    let send = |i: usize, v: &Video, pic: &Pic| {
        let (w, h) = v.size();
        let size = shrunk((w, h), (size.0 as f32 / w.max(1) as f32).max(size.1 as f32 / h.max(1) as f32));
        if !convert(pic, size, v.rot).is_some_and(|image| each(i, image)) {
            stop.store(true, Ordering::Relaxed);
        }
    };
    // How late each run's keyframe picture is, for the second pass.
    let keyed: Vec<OnceLock<u64>> = runs.iter().map(|_| OnceLock::new()).collect();
    let pass = |first: Option<Video>, next: &AtomicUsize, refine: bool| {
        let _trim = crate::trim::OnDrop;
        let Some(mut v) = first.or_else(video) else { return };
        let (mut frame, mut before) = (Pic::empty(), Pic::empty());
        while !stop.load(Ordering::Relaxed) {
            let n = next.fetch_add(1, Ordering::Relaxed);
            let Some((_, slots)) = runs.get(n) else { break };
            if !refine {
                v.seek(at[slots.start]);
                if v.next(&mut frame, &mut false).is_none() {
                    continue;
                }
                let _ = keyed[n].set(v.pts(&frame));
                for i in slots.clone() {
                    send(i, &v, &frame);
                }
                continue;
            }
            let Some(&key) = keyed[n].get() else { continue };
            let late: Vec<usize> = slots.clone().filter(|&i| at[i] > key + slack).collect();
            let Some(&from) = late.first() else { continue };
            v.seek(at[from]);
            // `ahead`: `frame` holds a picture not yet passed.
            let (mut eof, mut held, mut ahead) = (false, false, false);
            for i in late {
                let ms = at[i];
                // On the way there, pictures nothing refers to are not decoded.
                v.exact_from(ms.saturating_sub(slack));
                loop {
                    if !ahead && v.next(&mut frame, &mut eof).is_none() {
                        if held {
                            send(i, &v, &before);
                        }
                        break;
                    }
                    ahead = true;
                    let pts = v.pts(&frame);
                    if pts > ms {
                        send(i, &v, if held { &before } else { &frame });
                        break;
                    }
                    if pts + slack >= ms {
                        send(i, &v, &frame);
                        break;
                    }
                    std::mem::swap(&mut frame, &mut before);
                    (held, ahead) = (true, false);
                }
                if stop.load(Ordering::Relaxed) {
                    break;
                }
            }
        }
    };
    let mut first = Some(first);
    for refine in [false, true] {
        let next = AtomicUsize::new(0);
        std::thread::scope(|s| {
            for _ in 1..workers {
                s.spawn(|| pass(None, &next, refine));
            }
            pass(first.take(), &next, refine);
        });
    }
    Some(())
}

/// A track FFmpeg reads that the engine's own decoders do not (Opus in WebM): whole, mono, up
/// to `max` samples.
pub fn decode_audio(input: &AudioInput, max: usize) -> Result<(Vec<f32>, u32), String> {
    let reader: Box<dyn ReadSeek> = Box::new(Reader(input.open()?));
    let mut src = Source::open(reader).ok_or("unreadable")?;
    let stream = src.input.streams().best(ffmpeg::media::Type::Audio).ok_or("no audio")?; // i18n-exempt: developer error
    let index = stream.index();
    let ctx = ffmpeg::codec::context::Context::from_parameters(stream.parameters()).map_err(|e| e.to_string())?;
    let mut dec = ctx.decoder().audio().map_err(|e| e.to_string())?;
    let mut samples = Vec::new();
    let mut frame = ffmpeg::frame::Audio::empty();
    let mut rate = 0;
    let mut drain = |dec: &mut ffmpeg::decoder::Audio, samples: &mut Vec<f32>, rate: &mut u32| {
        while dec.receive_frame(&mut frame).is_ok() {
            *rate = frame.rate();
            mono(&frame, samples);
        }
    };
    let mut packet = ffmpeg::Packet::empty();
    while samples.len() < max {
        match packet.read(&mut src.input) {
            Ok(()) if packet.stream() == index => {
                let _ = dec.send_packet(&packet);
                drain(&mut dec, &mut samples, &mut rate);
            }
            Ok(()) => {}
            Err(_) => break,
        }
    }
    if samples.len() < max {
        let _ = dec.send_eof();
        drain(&mut dec, &mut samples, &mut rate);
    }
    samples.truncate(max);
    if samples.is_empty() || rate == 0 {
        return Err("no audio".into()); // i18n-exempt: developer error
    }
    Ok((samples, rate))
}

/// A decoded frame's channels averaged, onto `out`.
fn mono(frame: &ffmpeg::frame::Audio, out: &mut Vec<f32>) {
    use ffmpeg::format::Sample;
    let n = frame.samples();
    let ch = (frame.channels() as usize).max(1);
    let planar = frame.is_planar();
    let get = |c: usize, i: usize| -> f32 {
        let (plane, at) = if planar { (c, i) } else { (0, i * ch + c) };
        let d = frame.data(plane);
        match frame.format() {
            Sample::F32(_) => f32::from_le_bytes(d[at * 4..at * 4 + 4].try_into().unwrap_or([0; 4])),
            Sample::I16(_) => i16::from_le_bytes([d[at * 2], d[at * 2 + 1]]) as f32 / 32768.,
            Sample::I32(_) => i32::from_le_bytes(d[at * 4..at * 4 + 4].try_into().unwrap_or([0; 4])) as f32 / 2147483648.,
            Sample::F64(_) => f64::from_le_bytes(d[at * 8..at * 8 + 8].try_into().unwrap_or([0; 8])) as f32,
            _ => 0.,
        }
    };
    out.reserve(n);
    for i in 0..n {
        let mut s = 0.;
        for c in 0..ch {
            s += get(c, i);
        }
        out.push(s / ch as f32);
    }
}

/// A clip's sound from any moment on, mono at its own rate, its other tracks never read.
pub struct AudioReader {
    src: Source,
    index: usize,
    dec: ffmpeg::decoder::Audio,
    frame: ffmpeg::frame::Audio,
    tb: f64,
    rate: u32,
    eof: bool,
}

impl AudioReader {
    pub fn open(input: &AudioInput) -> Result<Self, String> {
        let reader: Box<dyn ReadSeek> = Box::new(Reader(input.open()?));
        let mut src = Source::open(reader).ok_or("unreadable")?;
        src.afresh = seeks_afresh(input);
        let stream = src.input.streams().best(ffmpeg::media::Type::Audio).ok_or("no audio")?; // i18n-exempt: developer error
        let (index, tb) = (stream.index(), f64::from(stream.time_base()));
        let ctx = ffmpeg::codec::context::Context::from_parameters(stream.parameters()).map_err(|e| e.to_string())?;
        let dec = ctx.decoder().audio().map_err(|e| e.to_string())?;
        // A web video's picture would be downloaded only to be dropped.
        // SAFETY: the format context `src` owns, its streams only flagged.
        unsafe {
            let ctx = src.input.as_mut_ptr();
            for i in 0..(*ctx).nb_streams as usize {
                if i != index {
                    (**(*ctx).streams.add(i)).discard = ffmpeg::ffi::AVDiscard::AVDISCARD_ALL;
                }
            }
        }
        let mut r = AudioReader { src, index, dec, frame: ffmpeg::frame::Audio::empty(), tb, rate: 0, eof: false };
        // The decoder's own rate can be the core's (HE-AAC doubles it): the first frame's is the one heard.
        let mut first = Vec::new();
        r.rate = r.next(&mut first).and(Some(r.frame.rate())).filter(|&x| x > 0).ok_or("no audio")?; // i18n-exempt: developer error
        Ok(r)
    }

    pub fn rate(&self) -> u32 {
        self.rate
    }

    pub fn seek(&mut self, ms: u64) {
        self.src.seek(ms);
        self.dec.flush();
        self.eof = false;
    }

    /// The samples for `from..to` ms at the track's rate, silence where the file has none. Reading
    /// stops at the first frame past `to`, so a window costs its own length.
    pub fn window(&mut self, from: u64, to: u64) -> Vec<f32> {
        let rate = self.rate as f64;
        let (from_s, to_s) = (from as f64 / 1000., to as f64 / 1000.);
        self.seek(from);
        let mut raw = Vec::new();
        let mut begin = None;
        loop {
            let held = raw.len();
            let Some(ts) = self.next(&mut raw) else { break };
            let start = *begin.get_or_insert(ts.unwrap_or(from_s));
            let at = ts.unwrap_or(start + held as f64 / rate);
            if at >= to_s {
                break;
            }
        }
        let begin: f64 = begin.unwrap_or(from_s);
        let want = ((to_s - from_s) * rate) as usize;
        let mut out = Vec::with_capacity(want);
        // A file whose sound starts after `from` is silent until then.
        out.resize(((begin - from_s).max(0.) * rate) as usize, 0.);
        let skip = (((from_s - begin).max(0.)) * rate) as usize;
        out.extend(raw.iter().skip(skip).take(want.saturating_sub(out.len())));
        out.truncate(want);
        out
    }

    /// The next frame's samples onto `out`, with its time in seconds where it has one; None at the end.
    pub fn next(&mut self, out: &mut Vec<f32>) -> Option<Option<f64>> {
        loop {
            if self.dec.receive_frame(&mut self.frame).is_ok() {
                mono(&self.frame, out);
                let start = self.src.start_us() as f64 / 1e6;
                return Some(self.frame.timestamp().map(|t| t as f64 * self.tb - start));
            }
            if self.eof {
                return None;
            }
            let mut packet = ffmpeg::Packet::empty();
            match packet.read(&mut self.src.input) {
                Ok(()) if packet.stream() == self.index => {
                    let _ = self.dec.send_packet(&packet);
                }
                Ok(()) => {}
                Err(_) => {
                    self.eof = true;
                    let _ = self.dec.send_eof();
                }
            }
        }
    }
}

struct Reader(Box<dyn symphonia::core::io::MediaSource>);

impl Read for Reader {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.0.read(buf)
    }
}

impl Seek for Reader {
    fn seek(&mut self, pos: SeekFrom) -> std::io::Result<u64> {
        self.0.seek(pos)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::{Cmd, Out, QUEUE};

    fn info(path: &str) -> Option<Info> {
        probe(AudioInput::File(path.into()), (900., 700.), 0)
    }

    #[test]
    fn a_source_opened_afresh_for_each_seek_lands_where_asked() {
        struct Afresh(std::fs::File, u64);
        impl vector_core::media::MediaSource for Afresh {
            fn len(&self) -> u64 {
                self.1
            }
            fn mime(&self) -> &str {
                "video/mp4"
            }
            fn read_at(&self, offset: u64, buf: &mut [u8]) -> std::io::Result<usize> {
                let mut f = &self.0;
                f.seek(SeekFrom::Start(offset))?;
                f.read(buf)
            }
            fn seek_afresh(&self) -> bool {
                true
            }
        }
        let file = std::fs::File::open(concat!(env!("CARGO_MANIFEST_DIR"), "/reference/media/clip.mp4")).unwrap();
        let len = file.metadata().unwrap().len();
        let mut r = AudioReader::open(&AudioInput::Held(std::sync::Arc::new(Afresh(file, len)))).unwrap();
        for ms in [3000, 1000, 4000, 0] {
            r.seek(ms);
            let at = r.next(&mut Vec::new()).flatten().unwrap();
            assert!((at - ms as f64 / 1000.).abs() < 0.2, "{ms}: {at}");
        }
    }

    #[test]
    fn reads_the_fixture_clips() {
        for name in ["clip.mp4", "clip.mkv"] {
            let i = info(&format!("{}/reference/media/{name}", env!("CARGO_MANIFEST_DIR"))).expect(name);
            assert_eq!((i.w, i.h), (640, 360), "{name}");
            assert!(i.audio && (4900..=5100).contains(&i.duration), "{name}: {}", i.duration);
            let p = i.poster.expect("poster");
            assert_eq!((p.size(0).width.0, p.size(0).height.0), (640, 360), "{name}");
        }
    }

    #[test]
    fn a_video_is_sent_with_its_shown_size_and_a_preview_of_its_first_frame() {
        let path = format!("{}/reference/media/clip.mp4", env!("CARGO_MANIFEST_DIR"));
        let from_file = super::super::send_preview(path.as_ref()).expect("preview");
        assert_eq!((from_file.width, from_file.height), (640, 360));
        assert!(crate::media::decode_thumbhash(&from_file.thumbhash).is_some());
        let held = super::super::send_preview_of(std::sync::Arc::new(std::fs::read(&path).unwrap())).expect("preview");
        assert_eq!(held.thumbhash, from_file.thumbhash);
        assert!(super::super::send_preview_of(std::sync::Arc::new(b"not a video".to_vec())).is_none());
    }

    /// AV1 decodes through rav1d, whatever FFmpeg was built with: every frame, in order, and a
    /// seek lands where it was asked.
    #[test]
    fn av1_clips_play_and_seek() {
        for name in ["clip-av1.mp4", "clip-av1.webm"] {
            let path = format!("{}/reference/media/{name}", env!("CARGO_MANIFEST_DIR"));
            let i = info(&path).expect(name);
            assert_eq!((i.w, i.h), (160, 96), "{name}");
            assert!((1900..=2100).contains(&i.duration), "{name}: {}", i.duration);
            let (cmd, cmds) = std::sync::mpsc::channel();
            let (tx, rx) = std::sync::mpsc::sync_channel(QUEUE);
            let input = AudioInput::File(path.into());
            let t = crate::thread::spawn(move || decode(input, Target::new((80, 48)), 0, cmds, tx, false));
            let mut seen = Vec::new();
            loop {
                match rx.recv_timeout(Duration::from_secs(5)).expect("frame") {
                    Out::Frame { pts, image: super::super::Frame::Rgba(image), .. } => {
                        assert_eq!(image.dimensions(), (80, 48));
                        let px = image.get_pixel(40, 24).0;
                        assert!(px[3] == 255 && px[..3].iter().any(|&c| c > 20), "{name}: {px:?}");
                        seen.push(pts);
                    }
                    Out::Frame { .. } => unreachable!("asked for BGRA"),
                    Out::End { .. } => break,
                    Out::Reached { .. } => unreachable!("never dragged"),
                }
            }
            assert_eq!(seen.len(), 20, "{name}: {seen:?}");
            assert!(seen.windows(2).all(|w| w[1] > w[0]), "{name}: {seen:?}");
            cmd.send(Cmd::Seek(1000, 1)).unwrap();
            let pts = loop {
                match rx.recv_timeout(Duration::from_secs(5)).expect("frame") {
                    Out::Frame { epoch: 1, pts, .. } => break pts,
                    _ => {}
                }
            };
            assert!((960..=1040).contains(&pts), "{name}: {pts}");
            cmd.send(Cmd::Stop).unwrap();
            drop(rx);
            t.join().unwrap();
        }
    }

    #[test]
    fn small_clips_decode_on_one_thread() {
        assert_eq!(clip_threads(480 * 480, 25.), 1);
        assert_eq!(clip_threads(1280 * 720, 30.), 1);
        assert_eq!(clip_threads(1280 * 720, 60.), 2);
        assert_eq!(clip_threads(1920 * 1080, 30.), 2);
    }

    /// The same frames at the same times from either decoder, so a clip looks alike at any size.
    #[cfg(target_os = "macos")]
    #[test]
    fn clips_match_in_hardware_and_software() {
        for name in ["clip-av1.mp4", "clip.mp4"] {
            let bytes = std::fs::read(format!("{}/reference/media/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap();
            let frames = |hardware| {
                let (mut seq, ..) = Sequence::open(bytes.clone()).expect(name);
                seq.hardware = hardware;
                std::iter::from_fn(|| seq.advance().map(|ms| (ms, seq.take(None).into_raw()))).collect::<Vec<_>>()
            };
            let (hard, soft) = (frames(true), frames(false));
            assert!(soft.len() > 10 && hard.len() == soft.len(), "{name}: {} against {}", hard.len(), soft.len());
            for (i, (a, b)) in hard.iter().zip(&soft).enumerate() {
                assert!(a == b, "{name}: frame {i}");
            }
        }
    }

    #[test]
    fn decodes_ahead_and_seeks() {
        let input = AudioInput::File(concat!(env!("CARGO_MANIFEST_DIR"), "/reference/media/clip.mp4").into());
        let (cmd, cmds) = std::sync::mpsc::channel();
        let (tx, rx) = std::sync::mpsc::sync_channel(QUEUE);
        let t = crate::thread::spawn(move || decode(input, Target::new((320, 180)), 0, cmds, tx, false));
        let first = |rx: &Receiver<Out>, want: u32| loop {
            match rx.recv_timeout(Duration::from_secs(5)).expect("frame") {
                Out::Frame { epoch, pts, image: super::super::Frame::Rgba(image) } if epoch == want => break (pts, image.dimensions()),
                _ => {}
            }
        };
        let (pts, dims) = first(&rx, 0);
        assert_eq!((pts, dims), (0, (320, 180)));
        cmd.send(Cmd::Seek(3000, 1)).unwrap();
        let (pts, _) = first(&rx, 1);
        assert!((2960..=3040).contains(&pts), "{pts}");
        cmd.send(Cmd::Stop).unwrap();
        drop(rx);
        t.join().unwrap();
    }

    /// Videos as other people send them: the fixture clips with random bytes changed, through the
    /// poster, the player's decoder and both sound readers. `VIDFUZZ_DIR` adds seeds,
    /// `VIDFUZZ_ITERS` and `VIDFUZZ_SEED` run more, `VIDFUZZ_OUT` keeps what failed.
    #[test]
    fn no_damaged_video_panics() {
        let mut seeds: Vec<(Vec<u8>, String)> = ["clip.mp4", "turned.mov", "clip.mkv"]
            .iter()
            .map(|n| (std::fs::read(format!("{}/reference/media/{n}", env!("CARGO_MANIFEST_DIR"))).unwrap(), n.rsplit('.').next().unwrap().to_string()))
            .collect();
        if let Ok(dir) = std::env::var("VIDFUZZ_DIR") {
            for e in std::fs::read_dir(dir).unwrap().flatten() {
                let ext = e.path().extension().and_then(|x| x.to_str()).unwrap_or_default().to_ascii_lowercase();
                seeds.push((std::fs::read(e.path()).unwrap(), ext));
            }
        }
        let iters: usize = std::env::var("VIDFUZZ_ITERS").ok().and_then(|v| v.parse().ok()).unwrap_or(12);
        let mut seed: u64 = std::env::var("VIDFUZZ_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(0x5eed_f00d_cafe_d00d);
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        let dir = std::env::temp_dir().join(format!("vidfuzz-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut failed = Vec::new();
        for i in 0..iters {
            let (mut b, ext) = seeds[i % seeds.len()].clone();
            for _ in 0..1 + next() % 8 {
                let at = (next() % b.len() as u64) as usize;
                match next() % 6 {
                    0 => b[at] = next() as u8,
                    1 => b[at] = 0xff,
                    2 => b[at] = 0,
                    3 if next() % 4 == 0 => b.truncate(at.max(16)),
                    4 => b[at..].iter_mut().take(4).for_each(|x| *x = 0xff),
                    _ => b[at] ^= 1 << (next() % 8),
                }
            }
            let path = dir.join(format!("case.{ext}"));
            std::fs::write(&path, &b).unwrap();
            let input = AudioInput::File(path);
            let t = web_time::Instant::now();
            let ok = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let _ = probe(input.clone(), (450., 350.), 0);
                let (cmd, cmds) = std::sync::mpsc::channel();
                let (tx, rx) = std::sync::mpsc::sync_channel(QUEUE);
                let feed = input.clone();
                let player = crate::thread::spawn(move || decode(feed, Target::new((48, 32)), 0, cmds, tx, false));
                for n in 0..8 {
                    match rx.recv_timeout(Duration::from_secs(10)) {
                        Ok(Out::Frame { .. }) if n == 3 => {
                            let _ = cmd.send(Cmd::Seek(200, 1));
                        }
                        Ok(Out::Frame { .. }) => {}
                        _ => break,
                    }
                }
                let _ = cmd.send(Cmd::Stop);
                drop(rx);
                let played = player.join().is_ok();
                let _ = decode_audio(&input, 48_000 * 4);
                if let Ok(mut r) = AudioReader::open(&input) {
                    let mut out = Vec::new();
                    for n in 0..24 {
                        if n == 6 {
                            r.seek(150);
                        }
                        if r.next(&mut out).is_none() {
                            break;
                        }
                    }
                }
                played
            }))
            .unwrap_or(false);
            if !ok || t.elapsed() > Duration::from_secs(20) {
                eprintln!("case {i} ({ext}, {} bytes): {}", b.len(), if ok { "stalled" } else { "panicked" });
                failed.push((ext, b));
                if failed.len() >= 3 {
                    break;
                }
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
        if let Ok(out) = std::env::var("VIDFUZZ_OUT") {
            for (i, (ext, b)) in failed.iter().enumerate() {
                std::fs::write(format!("{out}/bad-{i}.{ext}"), b).unwrap();
            }
        }
        assert!(failed.is_empty(), "{} damaged videos panicked or stalled", failed.len());
    }

    /// `VIDEO_PROBE=a.webm:b.mov cargo test probe_files -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn probe_files() {
        for p in std::env::var("VIDEO_PROBE").unwrap_or_default().split(':').filter(|p| !p.is_empty()) {
            let i = info(p);
            println!("{p}: {:?}", i.map(|i| (i.w, i.h, i.duration, i.audio)));
            if let Ok((s, rate)) = decode_audio(&AudioInput::File(p.into()), usize::MAX) {
                println!("  audio {} samples at {rate}", s.len());
            }
        }
    }
}
