//! Cuts a video to a range. A start on a keyframe copies the pictures as they are; any other
//! encodes the whole range with one encoder, since a track whose decoder settings change part
//! way through does not play everywhere. Nothing outside the range is written, so no player
//! can bring it back.

use std::path::Path;

use ffmpeg_next as ffmpeg;
use ffmpeg::{Rational, Rescale, codec, format, media};
use openh264::encoder::{BitRate, Complexity, Encoder, EncoderConfig, FrameRate, QpRange, RateControlMode, UsageType, VuiConfig};
use openh264::formats::YUVSlices;
use openh264::{OpenH264API, Timestamp};

/// Microseconds: the unit every time in this module is in.
pub type Micros = i64;
const US: Rational = Rational(1, 1_000_000);

/// What an editor needs to know of a clip before cutting it.
#[derive(Clone, Debug, Default)]
pub struct Index {
    /// Every picture's time from the first, in order.
    pub frames: Vec<Micros>,
    /// Where the last picture leaves the screen.
    pub duration: Micros,
}

impl Index {
    /// The picture on screen at `at`.
    pub fn frame_at(&self, at: Micros) -> usize {
        self.frames.partition_point(|&t| t <= at).saturating_sub(1)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Cancelled,
    /// A source this can't cut, or a file that would not be written.
    Failed(String),
}

impl<E: std::fmt::Display> From<E> for Error {
    fn from(e: E) -> Self {
        Error::Failed(e.to_string())
    }
}

#[derive(Debug)]
pub struct Cut {
    /// Pictures encoded again; a cut is all one or all the other.
    pub encoded: usize,
    pub copied: usize,
}

/// One video packet as the first pass sees it.
struct Seen {
    pts: i64,
    idr: bool,
}

struct Source {
    input: format::context::Input,
    video: usize,
    audio: Vec<usize>,
    tb: Rational,
    /// The first picture's time, in `tb`.
    origin: i64,
    /// Video packets in decode order.
    seen: Vec<Seen>,
    /// How long the last picture holds, in `tb`.
    tail: i64,
    /// Where the sound ends, on the file's own clock.
    heard: Micros,
    avc: Option<Avc>,
}

/// An H.264 stream's `avcC`, as far as cutting needs it.
struct Avc {
    /// The bytes each NAL unit's length takes.
    length: usize,
    /// One sequence and one picture parameter set: a stream every player follows.
    plain: bool,
}

impl Avc {
    fn parse(d: &[u8]) -> Option<Avc> {
        if d.len() < 7 || d[0] != 1 {
            return None;
        }
        let length = usize::from(d[4] & 3) + 1;
        let sps = usize::from(d[5] & 0x1f);
        let mut at = 6;
        for _ in 0..sps {
            at += 2 + usize::from(u16::from_be_bytes([*d.get(at)?, *d.get(at + 1)?]));
        }
        Some(Avc { length, plain: sps == 1 && *d.get(at)? == 1 })
    }

    fn has_idr(&self, mut packet: &[u8]) -> bool {
        while packet.len() > self.length {
            let len = packet[..self.length].iter().fold(0usize, |n, &b| n << 8 | usize::from(b));
            let Some(nal) = packet.get(self.length..self.length + len) else { break };
            if nal.first().is_some_and(|b| b & 0x1f == 5) {
                return true;
            }
            packet = &packet[self.length + len..];
        }
        false
    }
}

fn extradata(params: &codec::Parameters) -> &[u8] {
    // SAFETY: the parameters own their extradata for as long as they're borrowed.
    unsafe {
        let p = &*params.as_ptr();
        if p.extradata.is_null() || p.extradata_size <= 0 { &[] } else { std::slice::from_raw_parts(p.extradata, p.extradata_size as usize) }
    }
}

impl Source {
    fn open(path: &Path) -> Result<Source, Error> {
        if !crate::video::ffmpeg_ready() {
            return Err(Error::Failed("FFmpeg is unavailable".into())); // i18n-exempt: developer error
        }
        let mut input = format::input(path)?;
        let stream = input.streams().best(media::Type::Video).ok_or(Error::Failed("no video".into()))?; // i18n-exempt: developer error
        let (video, tb) = (stream.index(), stream.time_base());
        let params = stream.parameters();
        let avc = (params.id() == codec::Id::H264).then(|| Avc::parse(extradata(&params))).flatten();
        let audio = input.streams().filter(|s| s.parameters().medium() == media::Type::Audio).map(|s| s.index()).collect();
        let mut seen = Vec::new();
        let mut tail = 0;
        let mut newest = i64::MIN;
        let mut heard = 0;
        for (s, p) in input.packets() {
            if s.index() != video {
                if s.parameters().medium() == media::Type::Audio
                    && let Some(pts) = p.pts()
                {
                    heard = heard.max((pts + p.duration()).rescale(s.time_base(), US));
                }
                continue;
            }
            let Some(pts) = p.pts().or(p.dts()) else { continue };
            let idr = avc.as_ref().map_or(p.is_key(), |a| p.data().is_some_and(|d| a.has_idr(d)));
            if pts > newest {
                newest = pts;
                tail = p.duration().max(0);
            }
            seen.push(Seen { pts, idr });
        }
        let origin = seen.iter().map(|s| s.pts).min().ok_or(Error::Failed("no pictures".into()))?; // i18n-exempt: developer error
        if tail == 0 {
            // No stated length: the last picture holds as long as the one before it did.
            let before = seen.iter().map(|s| s.pts).filter(|&t| t < newest).max();
            tail = before.map_or(1, |b| newest - b);
        }
        Ok(Source { input, video, audio, tb, origin, seen, tail, heard, avc })
    }

    fn index(&self) -> Index {
        let mut frames: Vec<Micros> = self.seen.iter().map(|s| (s.pts - self.origin).rescale(self.tb, US)).collect();
        frames.sort_unstable();
        let end = self.seen.iter().map(|s| s.pts).max().unwrap_or(0) + self.tail;
        let seen = (end - self.origin).rescale(self.tb, US);
        let heard = self.heard - self.origin.rescale(self.tb, US);
        // Sound running on over a last still picture is part of the clip; an encoder's
        // padding is not.
        Index { frames, duration: if heard - seen > 100_000 { heard } else { seen } }
    }

    fn parameters(&self, stream: usize) -> Result<codec::Parameters, Error> {
        Ok(self.input.stream(stream).ok_or(Error::Failed("stream gone".into()))?.parameters()) // i18n-exempt: developer error
    }

    fn rewind(&mut self) -> Result<(), Error> {
        self.input.seek(i64::MIN / 2, ..i64::MAX / 2)?;
        Ok(())
    }
}

/// The clip's picture times. Blocking: reads the whole file.
pub fn index(path: &Path) -> Result<Index, Error> {
    Ok(Source::open(path)?.index())
}

/// Writes `[from, to)` of `src` to `dst` as an MP4, the picture on screen at `from` opening it.
/// `dst` may be `src`: it is replaced only by a file that reads back whole. `progress` hears
/// how far along it is, and stops it by returning false.
pub fn cut(src: &Path, dst: &Path, from: Micros, to: Micros, mut progress: impl FnMut(f32) -> bool) -> Result<Cut, Error> {
    let mut source = Source::open(src)?;
    let index = source.index();
    let first = source.origin + from.clamp(0, index.duration).rescale(US, source.tb);
    // Already on screen at `first`: it was drawn before the cut began and shows from its start.
    let lead = source.origin + index.frames[index.frame_at(from)].rescale(US, source.tb);
    let end = source.origin + to.min(index.duration).rescale(US, source.tb);
    if end <= first {
        return Err(Error::Failed("nothing in the range".into())); // i18n-exempt: developer error
    }
    let copy_from = source.avc.as_ref().is_some_and(|a| a.plain).then(|| source.seen.iter().position(|s| s.idr && s.pts == first)).flatten().filter(|&i| {
        // Copying stops at the first picture past the end, losing any shown before it but
        // stored after it. A few at the very end are fine; more, and everything is encoded.
        let rest = &source.seen[i..];
        let stop = rest.iter().position(|s| s.pts >= end).unwrap_or(rest.len());
        rest[stop..].iter().filter(|s| s.pts < end).all(|s| (end - s.pts).rescale(source.tb, US) <= 200_000)
    });

    let part = dst.with_extension("mp4.part"); // i18n-exempt: file name
    if let Some(dir) = dst.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let length = (end - first).rescale(source.tb, US);
    let wrote = match copy_from {
        Some(i) => copy(&mut source, &part, first, end, i, &mut |f| progress(f * 0.8)).map(|copied| (0, copied)),
        None => {
            let mut wrote = Err(Error::Failed("no encoder".into())); // i18n-exempt: developer error
            // The hardware's first: one that won't open or gives out gives way to the next.
            for kind in encoders() {
                wrote = encode(&mut source, &part, lead, first, end, kind, &mut |f| progress(f * 0.8)).map(|n| (n, 0));
                match &wrote {
                    Err(Error::Failed(why)) => log::warn!("[trim] {}: {why}", kind.name()),
                    _ => break,
                }
            }
            wrote
        }
    };
    // Closed before the rename: Windows won't replace a file FFmpeg still holds open.
    drop(source);
    let done = wrote.and_then(|(encoded, copied)| {
        verify(&part, encoded + copied, length, &mut |f| progress(0.8 + f * 0.2))?;
        swap(&part, src, dst)?;
        Ok(Cut { encoded, copied })
    });
    if done.is_err() {
        let _ = std::fs::remove_file(&part);
    }
    done
}

/// The new file read back before it may replace anything: every picture present, its length
/// right, and all of it decodable, by the platform's own decoder too where there is one.
fn verify(path: &Path, pictures: usize, length: Micros, progress: &mut dyn FnMut(f32) -> bool) -> Result<(), Error> {
    let bad = |what: &str| Error::Failed(format!("the new file {what}")); // i18n-exempt: developer error
    let mut source = Source::open(path)?;
    if source.seen.len() != pictures {
        return Err(bad("is missing pictures")); // i18n-exempt: developer error
    }
    if (source.index().duration - length).abs() > 500_000 {
        return Err(bad("is the wrong length")); // i18n-exempt: developer error
    }
    let params = source.input.stream(source.video).ok_or_else(|| bad("has no video"))?.parameters(); // i18n-exempt: developer error
    #[cfg(target_os = "macos")]
    let mut apple = apple_decoder(&params);
    let mut ctx = codec::context::Context::from_parameters(params)?;
    ctx.set_threading(ffmpeg::threading::Config { kind: ffmpeg::threading::Type::Frame, count: 0 });
    let mut decoder = ctx.decoder().video()?;
    source.rewind()?;
    let (video, mut got, mut read) = (source.video, 0, 0);
    let mut frame = ffmpeg::frame::Video::empty();
    for (s, packet) in source.input.packets() {
        if s.index() != video {
            continue;
        }
        // A player built on the platform's decoder refuses files FFmpeg's reads happily.
        #[cfg(target_os = "macos")]
        if let Some(apple) = apple.as_mut()
            && packet.data().is_none_or(|d| apple.decode(d).is_none())
        {
            return Err(bad("does not play on this system")); // i18n-exempt: developer error
        }
        decoder.send_packet(&packet)?;
        while decoder.receive_frame(&mut frame).is_ok() {
            got += 1;
        }
        read += 1;
        if !progress(read as f32 / pictures.max(1) as f32) {
            return Err(Error::Cancelled);
        }
    }
    decoder.send_eof()?;
    while decoder.receive_frame(&mut frame).is_ok() {
        got += 1;
    }
    if got == pictures { Ok(()) } else { Err(bad("does not decode")) } // i18n-exempt: developer error
}

#[cfg(target_os = "macos")]
fn apple_decoder(params: &codec::Parameters) -> Option<crate::vt::Session> {
    if params.id() != codec::Id::H264 {
        return None;
    }
    // SAFETY: plain fields of the parameters.
    let (w, h) = unsafe { ((*params.as_ptr()).width, (*params.as_ptr()).height) };
    crate::vt::Session::new(crate::vt::Codec::H264, extradata(params), w.max(0) as u32, h.max(0) as u32)
}

/// `part` takes `dst`'s name, on disk before anything it replaces is gone.
fn swap(part: &Path, src: &Path, dst: &Path) -> Result<(), Error> {
    let file = std::fs::File::options().write(true).open(part)?;
    // A clip trimmed in place keeps its place among the captures, which sort by this.
    if src == dst
        && let Ok(at) = std::fs::metadata(src).and_then(|m| m.modified())
    {
        let _ = file.set_modified(at);
    }
    file.sync_all()?;
    drop(file);
    let mut tries = 0;
    loop {
        match std::fs::rename(part, dst) {
            Ok(()) => return Ok(()),
            // A preview's decoder may hold the old file a moment longer on Windows.
            Err(_) if tries < 20 => tries += 1,
            Err(e) => return Err(e.into()),
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

/// Which encoder makes the pictures.
#[derive(Clone, Copy)]
enum Kind {
    /// The system's, through FFmpeg, with its options.
    System(&'static str, &'static [(&'static str, &'static str)]),
    OpenH264,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Kind::System(name, _) => name,
            Kind::OpenH264 => "openh264", // i18n-exempt: an encoder's name
        }
    }
}

fn encoders() -> Vec<Kind> {
    let system = [
        Kind::System("h264_videotoolbox", &[("allow_sw", "1"), ("profile", "high")]), // i18n-exempt: encoder options
        Kind::System("h264_mediacodec", &[]), // i18n-exempt: an encoder's name
        Kind::System("h264_mf", &[("hw_encoding", "1")]), // i18n-exempt: encoder options
        Kind::System("h264_mf", &[]), // i18n-exempt: encoder options
    ];
    system.into_iter().filter(|k| ffmpeg::encoder::find_by_name(k.name()).is_some()).chain([Kind::OpenH264]).collect()
}

/// What the pictures of a cut are to be encoded as.
struct Shape {
    size: (usize, usize),
    fps: f32,
    bit_rate: u64,
    /// The source's parameters, for the colours the new pictures keep.
    colour: codec::Parameters,
    tb: Rational,
}

enum Coder {
    System(ffmpeg::encoder::video::Encoder, ffmpeg::frame::Video),
    Open(Encoder, (usize, usize), Rational),
}

/// A packet an encoder gave: the bytes, its time, and whether a player can start there.
struct Made {
    data: Vec<u8>,
    pts: i64,
    key: bool,
}

impl Coder {
    fn open(kind: Kind, shape: &Shape) -> Result<Coder, Error> {
        let (w, h) = shape.size;
        // SAFETY: plain fields of the source's parameters.
        let colour = unsafe { &*shape.colour.as_ptr() };
        let Kind::System(name, options) = kind else {
            return Ok(Coder::Open(open_encoder(shape.size, shape.fps, shape.bit_rate, vui_of(colour))?, shape.size, shape.tb));
        };
        let codec = ffmpeg::encoder::find_by_name(name).ok_or(Error::Failed("no encoder".into()))?; // i18n-exempt: developer error
        let mut enc = codec::context::Context::new_with_codec(codec).encoder().video()?;
        enc.set_width(w as u32);
        enc.set_height(h as u32);
        enc.set_format(format::Pixel::YUV420P);
        enc.set_time_base(shape.tb);
        enc.set_frame_rate(Some(Rational((shape.fps * 1000.) as i32, 1000)));
        enc.set_bit_rate(target_rate(shape.size, shape.fps, shape.bit_rate) as usize);
        enc.set_gop((shape.fps * 2.) as u32);
        enc.set_max_b_frames(0);
        enc.set_flags(codec::Flags::GLOBAL_HEADER);
        // SAFETY: plain fields of a context not yet open.
        unsafe {
            let c = enc.as_mut_ptr();
            (*c).color_range = colour.color_range;
            (*c).colorspace = colour.color_space;
            (*c).color_primaries = colour.color_primaries;
            (*c).color_trc = colour.color_trc;
            (*c).sample_aspect_ratio = colour.sample_aspect_ratio;
        }
        let mut set = ffmpeg::Dictionary::new();
        for (k, v) in options {
            set.set(k, v);
        }
        Ok(Coder::System(enc.open_with(set)?, ffmpeg::frame::Video::new(format::Pixel::YUV420P, w as u32, h as u32)))
    }

    /// One picture in, at `pts`; whatever that brought out. None ends the stream.
    fn push(&mut self, picture: Option<(&[Vec<u8>; 3], i64)>, out: &mut Vec<Made>) -> Result<(), Error> {
        match self {
            Coder::System(enc, frame) => {
                match picture {
                    Some((planes, pts)) => {
                        // SAFETY: the frame may still be held by the encoder; this gives it its own buffers.
                        if unsafe { ffmpeg::ffi::av_frame_make_writable(frame.as_mut_ptr()) } < 0 {
                            return Err(Error::Failed("out of memory".into())); // i18n-exempt: developer error
                        }
                        let width = frame.width() as usize;
                        for (i, plane) in planes.iter().enumerate() {
                            let (stride, row) = (frame.stride(i), if i == 0 { width } else { width / 2 });
                            for (to, from) in frame.data_mut(i).chunks_mut(stride).zip(plane.chunks(row)) {
                                to[..row].copy_from_slice(from);
                            }
                        }
                        frame.set_pts(Some(pts));
                        enc.send_frame(frame)?;
                    }
                    None => enc.send_eof()?,
                }
                let mut packet = ffmpeg::Packet::empty();
                while enc.receive_packet(&mut packet).is_ok() {
                    let (Some(data), Some(pts)) = (packet.data(), packet.pts()) else { continue };
                    out.push(Made { data: data.to_vec(), pts, key: packet.is_key() });
                }
            }
            Coder::Open(enc, size, tb) => {
                let Some((planes, pts)) = picture else { return Ok(()) };
                let (w, _) = *size;
                let yuv = YUVSlices::new((&planes[0], &planes[1], &planes[2]), *size, (w, w / 2, w / 2));
                let ms = pts.rescale(*tb, Rational(1, 1000));
                let bits = enc.encode_at(&yuv, Timestamp::from_millis(ms as u64))?;
                let mut data = Vec::new();
                bits.write_vec(&mut data);
                if data.is_empty() {
                    return Err(Error::Failed("the encoder skipped a picture".into())); // i18n-exempt: developer error
                }
                let key = matches!(bits.frame_type(), openh264::encoder::FrameType::IDR);
                out.push(Made { data, pts, key });
            }
        }
        Ok(())
    }

    /// The stream's parameters, once its first packet `data` is out.
    fn describe(&self, shape: &Shape, data: &[u8]) -> Result<codec::Parameters, Error> {
        if let Coder::System(enc, _) = self {
            let mut params = codec::Parameters::new();
            // SAFETY: an open encoder's context copied into parameters owned here.
            unsafe {
                if ffmpeg::ffi::avcodec_parameters_from_context(params.as_mut_ptr(), enc.as_ptr()) < 0 {
                    return Err(Error::Failed("the encoder has no parameters".into())); // i18n-exempt: developer error
                }
                (*params.as_mut_ptr()).codec_tag = 0;
            }
            return Ok(params);
        }
        let mut params = codec::Parameters::new();
        // SAFETY: fresh parameters owned here. The extradata is FFmpeg's allocation, padded as
        // it asks, and freed with them; the muxer reads the parameter sets out of it.
        unsafe {
            let (p, c) = (params.as_mut_ptr(), &*shape.colour.as_ptr());
            let buffer = ffmpeg::ffi::av_mallocz(data.len() + ffmpeg::ffi::AV_INPUT_BUFFER_PADDING_SIZE as usize) as *mut u8;
            if buffer.is_null() {
                return Err(Error::Failed("out of memory".into())); // i18n-exempt: developer error
            }
            std::ptr::copy_nonoverlapping(data.as_ptr(), buffer, data.len());
            (*p).extradata = buffer;
            (*p).extradata_size = data.len() as i32;
            (*p).codec_type = ffmpeg::ffi::AVMediaType::AVMEDIA_TYPE_VIDEO;
            (*p).codec_id = ffmpeg::ffi::AVCodecID::AV_CODEC_ID_H264;
            (*p).format = ffmpeg::ffi::AVPixelFormat::AV_PIX_FMT_YUV420P as i32;
            (*p).width = shape.size.0 as i32;
            (*p).height = shape.size.1 as i32;
            (*p).color_range = c.color_range;
            (*p).color_space = c.color_space;
            (*p).color_primaries = c.color_primaries;
            (*p).color_trc = c.color_trc;
            (*p).sample_aspect_ratio = c.sample_aspect_ratio;
        }
        Ok(params)
    }
}

/// A phone's video says which way up it goes beside its pictures, not in them.
fn keep_rotation(from: &codec::Parameters, to: &mut codec::Parameters) {
    // SAFETY: both parameter sets are alive and owned by the caller; side data is copied into
    // an allocation FFmpeg makes and frees with `to`.
    unsafe {
        let (src, dst) = (&*from.as_ptr(), to.as_mut_ptr());
        for i in 0..src.nb_coded_side_data.max(0) as usize {
            let side = &*src.coded_side_data.add(i);
            if side.type_ != ffmpeg::ffi::AVPacketSideDataType::AV_PKT_DATA_DISPLAYMATRIX {
                continue;
            }
            let new = ffmpeg::ffi::av_packet_side_data_new(&mut (*dst).coded_side_data, &mut (*dst).nb_coded_side_data, side.type_, side.size, 0);
            if !new.is_null() {
                std::ptr::copy_nonoverlapping(side.data, (*new).data, side.size);
            }
        }
    }
}

/// The new file: the video track and the source's sound.
struct Sink {
    out: format::context::Output,
    /// Each source stream taken and where it goes.
    streams: Vec<(usize, usize)>,
    tbs: Vec<Rational>,
}

impl Sink {
    fn create(path: &Path, source: &Source, video: codec::Parameters) -> Result<Sink, Error> {
        let mut out = format::output_as(path, "mp4")?;
        let mut streams = Vec::new();
        let sound = source.audio.iter().map(|&i| Ok((i, source.parameters(i)?)));
        for stream in std::iter::once(Ok::<_, Error>((source.video, video))).chain(sound) {
            let (index, params) = stream?;
            let mut s = out.add_stream(ffmpeg::encoder::find(codec::Id::None))?;
            s.set_parameters(params);
            // SAFETY: the new stream's own parameters; a zero tag lets the muxer name the codec.
            unsafe { (*(*s.as_mut_ptr()).codecpar).codec_tag = 0 };
            streams.push((index, s.index()));
        }
        let mut options = ffmpeg::Dictionary::new();
        // Edit lists are how a player is told to hide pictures; this file has none to hide.
        options.set("movflags", "+faststart+negative_cts_offsets"); // i18n-exempt: muxer option
        options.set("use_editlist", "0"); // i18n-exempt: muxer option
        out.write_header_with(options)?;
        let tbs = (0..streams.len()).map(|i| out.stream(i).map_or(US, |s| s.time_base())).collect();
        Ok(Sink { out, streams, tbs })
    }

    /// `packet`, timed in `tb` from the cut's start, to the track of the source's stream `from`.
    fn write(&mut self, mut packet: ffmpeg::Packet, from: usize, tb: Rational) -> Result<(), Error> {
        let Some(&(_, to)) = self.streams.iter().find(|(i, _)| *i == from) else { return Ok(()) };
        packet.rescale_ts(tb, self.tbs[to]);
        packet.set_stream(to);
        packet.set_position(-1);
        packet.write_interleaved(&mut self.out)?;
        Ok(())
    }
}

/// An audio packet moved to the cut's own clock; None outside the range. Whole packets only,
/// so none of the sound outside comes along.
fn kept(mut packet: ffmpeg::Packet, tb: Rational, from: Micros, to: Micros) -> Option<ffmpeg::Packet> {
    let pts = packet.pts()?;
    let at = pts.rescale(tb, US);
    if at < from || at + packet.duration().rescale(tb, US) > to {
        return None;
    }
    let shift = from.rescale(US, tb);
    packet.set_pts(Some(pts - shift));
    packet.set_dts(packet.dts().map(|d| d - shift));
    Some(packet)
}

/// Pictures `[first, end)` from the IDR at `start` in decode order, as they are.
fn copy(source: &mut Source, path: &Path, first: i64, end: i64, start: usize, progress: &mut dyn FnMut(f32) -> bool) -> Result<usize, Error> {
    let video = source.video;
    let mut sink = Sink::create(path, source, source.parameters(video)?)?;
    let source_tb = source.tb;
    let last = source.seen[start..].iter().map(|s| s.pts).take_while(|&t| t < end).max();
    let total = source.seen.len().max(1);
    let (from_time, end_time) = (first.rescale(source_tb, US), end.rescale(source_tb, US));
    let (mut number, mut copied, mut open) = (0usize, 0, true);
    source.rewind()?;
    for (s, mut packet) in source.input.packets() {
        let (index, tb) = (s.index(), s.time_base());
        if index != video {
            if let Some(packet) = kept(packet, tb, from_time, end_time) {
                sink.write(packet, index, tb)?;
            }
            continue;
        }
        let Some(pts) = packet.pts().or(packet.dts()) else { continue };
        let n = number;
        number += 1;
        if !progress(n as f32 / total as f32) {
            return Err(Error::Cancelled);
        }
        // The first picture past the end closes the copy: what follows may refer to it.
        open &= n < start || pts < end;
        if n < start || !open || pts < first {
            continue;
        }
        let dts = packet.dts().unwrap_or(pts);
        packet.set_pts(Some(pts - first));
        packet.set_dts(Some(dts - first));
        // The last picture holds exactly to the end of the cut.
        if Some(pts) == last || pts + packet.duration() > end {
            packet.set_duration(end - pts);
        }
        sink.write(packet, index, tb)?;
        copied += 1;
    }
    sink.out.write_trailer()?;
    Ok(copied)
}

/// Writes what an encoder gives as it comes: each picture holds until the next, so one is
/// kept back, and the file opens on the first, which tells what the stream is.
struct Pictures<'a> {
    path: &'a Path,
    shape: Shape,
    sink: Option<Sink>,
    last: Option<Made>,
    /// Sound read before the file could open.
    early: Vec<(ffmpeg::Packet, usize, Rational)>,
    written: usize,
}

impl Pictures<'_> {
    fn take(&mut self, source: &Source, coder: &Coder, made: Made) -> Result<(), Error> {
        if self.sink.is_none() {
            let mut params = coder.describe(&self.shape, &made.data)?;
            keep_rotation(&self.shape.colour, &mut params);
            let mut sink = Sink::create(self.path, source, params)?;
            for (packet, from, tb) in self.early.drain(..) {
                sink.write(packet, from, tb)?;
            }
            self.sink = Some(sink);
        }
        let next = made.pts;
        match self.last.replace(made) {
            Some(last) => self.put(source.video, last, next),
            None => Ok(()),
        }
    }

    fn put(&mut self, video: usize, made: Made, until: i64) -> Result<(), Error> {
        let mut packet = ffmpeg::Packet::copy(&made.data);
        packet.set_pts(Some(made.pts));
        packet.set_dts(Some(made.pts));
        packet.set_duration(until - made.pts);
        if made.key {
            packet.set_flags(codec::packet::Flags::KEY);
        }
        self.written += 1;
        match &mut self.sink {
            Some(sink) => sink.write(packet, video, self.shape.tb),
            None => Ok(()),
        }
    }

    fn sound(&mut self, packet: ffmpeg::Packet, from: usize, tb: Rational) -> Result<(), Error> {
        match &mut self.sink {
            Some(sink) => sink.write(packet, from, tb),
            None => {
                self.early.push((packet, from, tb));
                Ok(())
            }
        }
    }

    fn finish(mut self, video: usize, until: i64) -> Result<usize, Error> {
        if let Some(last) = self.last.take() {
            self.put(video, last, until)?;
        }
        self.sink.as_mut().ok_or(Error::Failed("no pictures".into()))?.out.write_trailer()?; // i18n-exempt: developer error
        Ok(self.written)
    }
}

/// The picture at `lead` and those up to `end`, decoded from the keyframe before them and
/// encoded as one stream timed from `first`.
fn encode(source: &mut Source, path: &Path, lead: i64, first: i64, end: i64, kind: Kind, progress: &mut dyn FnMut(f32) -> bool) -> Result<usize, Error> {
    let stream = source.input.stream(source.video).ok_or(Error::Failed("no video".into()))?; // i18n-exempt: developer error
    let fps = f64::from(stream.avg_frame_rate());
    let fps = if fps.is_finite() && fps >= 1. { fps.min(240.) as f32 } else { 30. };
    let colour = source.parameters(source.video)?;
    // SAFETY: a plain field of the parameters.
    let bit_rate = unsafe { (*colour.as_ptr()).bit_rate.max(0) as u64 };
    let mut ctx = codec::context::Context::from_parameters(source.parameters(source.video)?)?;
    ctx.set_threading(ffmpeg::threading::Config { kind: ffmpeg::threading::Type::Frame, count: 0 });
    let mut decoder = ctx.decoder().video()?;
    let size = (decoder.width() as usize & !1, decoder.height() as usize & !1);
    let shape = Shape { size, fps, bit_rate, colour, tb: source.tb };
    let mut coder = Coder::open(kind, &shape)?;
    let mut pictures = Pictures { path, shape, sink: None, last: None, early: Vec::new(), written: 0 };

    // Seek may land late in a file with a sparse index: check, and start over if it did.
    let target = lead.rescale(source.tb, US);
    source.input.seek(target, ..target + 1)?;

    let total = source.seen.iter().filter(|s| s.pts >= lead && s.pts < end).count().max(1);
    let (video, tb) = (source.video, source.tb);
    let (from_time, end_time) = (first.rescale(tb, US), end.rescale(tb, US));
    let mut planes: [Vec<u8>; 3] = Default::default();
    let mut frame = ffmpeg::frame::Video::empty();
    let mut made = Vec::new();
    let (mut done, mut drained, mut taken) = (false, false, 0usize);
    // The source is read while the sink is made from it: packets come one at a time.
    let mut sound = Vec::new();
    loop {
        let next = source.input.packets().next().map(|(s, p)| (s.index(), s.time_base(), p));
        match next {
            Some((index, _, packet)) if index == video => {
                // Past the end only the sound is still to come.
                if done {
                    continue;
                }
                decoder.send_packet(&packet)?;
            }
            Some((index, stream_tb, packet)) => {
                if let Some(packet) = kept(packet, stream_tb, from_time, end_time) {
                    sound.push((packet, index, stream_tb));
                }
            }
            None => {
                if !done {
                    decoder.send_eof()?;
                }
                drained = true;
            }
        }
        while !done && decoder.receive_frame(&mut frame).is_ok() {
            let Some(pts) = frame.timestamp() else { continue };
            if pts >= end {
                done = true;
                break;
            }
            if pts < lead {
                continue;
            }
            to_i420(&frame, size.0, size.1, &mut planes)?;
            coder.push(Some((&planes, (pts - first).max(0))), &mut made)?;
            taken += 1;
            if !progress(taken as f32 / total as f32) {
                return Err(Error::Cancelled);
            }
        }
        for one in made.drain(..) {
            pictures.take(source, &coder, one)?;
        }
        for (packet, from, tb) in sound.drain(..) {
            pictures.sound(packet, from, tb)?;
        }
        if drained {
            break;
        }
    }
    coder.push(None, &mut made)?;
    for one in made.drain(..) {
        pictures.take(source, &coder, one)?;
    }
    let written = pictures.finish(video, end - first)?;
    if written < total || written != taken {
        return Err(Error::Failed(format!("encoded {written} of {total} pictures"))); // i18n-exempt: developer error
    }
    Ok(written)
}

/// The VUI an encoded picture carries so it reads the same colours as the copied ones.
fn vui_of(p: &ffmpeg::ffi::AVCodecParameters) -> VuiConfig {
    use ffmpeg::ffi::{AVColorRange, AVColorSpace as S};
    let full = p.color_range == AVColorRange::AVCOL_RANGE_JPEG || p.format == ffmpeg::ffi::AVPixelFormat::AV_PIX_FMT_YUVJ420P as i32;
    let base = match p.color_space {
        S::AVCOL_SPC_BT709 => VuiConfig::bt709(),
        S::AVCOL_SPC_BT470BG | S::AVCOL_SPC_SMPTE170M => VuiConfig::bt601(),
        S::AVCOL_SPC_BT2020_NCL | S::AVCOL_SPC_BT2020_CL => VuiConfig::bt2020(),
        _ if p.height >= 720 => VuiConfig::bt709(),
        _ => VuiConfig::bt601(),
    };
    base.full_range(full)
}

/// The bit rate for a second generation of pictures: above the source's, and never under
/// what the picture size wants.
fn target_rate((w, h): (usize, usize), fps: f32, source_bps: u64) -> u32 {
    let floor = (w * h) as u64 * fps as u64 / 8;
    (source_bps * 3 / 2).max(floor).clamp(2_000_000, 120_000_000) as u32
}

fn open_encoder(size: (usize, usize), fps: f32, source_bps: u64, vui: VuiConfig) -> Result<Encoder, Error> {
    let cfg = EncoderConfig::new()
        .bitrate(BitRate::from_bps(target_rate(size, fps, source_bps)))
        .max_frame_rate(FrameRate::from_hz(fps))
        .rate_control_mode(RateControlMode::Quality)
        .qp(QpRange::new(10, 24))
        .skip_frames(false)
        .scene_change_detect(false)
        .usage_type(UsageType::CameraVideoRealTime)
        .complexity(Complexity::Medium)
        .vui(vui);
    Ok(Encoder::with_api_config(OpenH264API::from_source(), cfg)?)
}

/// The decoded planes as tight 8-bit I420 of the size asked.
fn to_i420(f: &ffmpeg::frame::Video, w: usize, h: usize, out: &mut [Vec<u8>; 3]) -> Result<(), Error> {
    use format::Pixel as P;
    let sizes = [(w, h), (w / 2, h / 2), (w / 2, h / 2)];
    for (o, (pw, ph)) in out.iter_mut().zip(sizes) {
        o.clear();
        o.reserve(pw * ph);
    }
    match f.format() {
        P::YUV420P | P::YUVJ420P => {
            for (i, (pw, ph)) in sizes.into_iter().enumerate() {
                for row in f.data(i).chunks(f.stride(i)).take(ph) {
                    out[i].extend_from_slice(&row[..pw]);
                }
            }
        }
        P::NV12 => {
            for row in f.data(0).chunks(f.stride(0)).take(h) {
                out[0].extend_from_slice(&row[..w]);
            }
            for row in f.data(1).chunks(f.stride(1)).take(h / 2) {
                for uv in row[..w].chunks_exact(2) {
                    out[1].push(uv[0]);
                    out[2].push(uv[1]);
                }
            }
        }
        P::YUV420P10LE => {
            for (i, (pw, ph)) in sizes.into_iter().enumerate() {
                for row in f.data(i).chunks(f.stride(i)).take(ph) {
                    out[i].extend(row[..pw * 2].chunks_exact(2).map(|p| (u16::from_le_bytes([p[0], p[1]]) >> 2).min(255) as u8));
                }
            }
        }
        other => return Err(Error::Failed(format!("unsupported picture format {other:?}"))), // i18n-exempt: developer error
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: usize = 320;
    const H: usize = 240;

    /// A picture that says which it is: eight blocks across the top, one bit each.
    fn picture(n: usize) -> [Vec<u8>; 3] {
        let mut y = vec![0u8; W * H];
        for row in 0..H {
            for x in 0..W {
                y[row * W + x] = if row < 40 { if n >> (x / 40) & 1 == 1 { 235 } else { 16 } } else { ((x + row + n * 3) % 200) as u8 + 20 };
            }
        }
        [y, vec![128; W * H / 4], vec![128; W * H / 4]]
    }

    /// A clip as instant replay writes one: 30 fps, an IDR every `gop` pictures.
    fn clip(dir: &Path, count: usize, gop: usize) -> std::path::PathBuf {
        clip_at(dir, &(0..count).map(|n| n as u64 * 1_000_000 / 30).collect::<Vec<_>>(), gop)
    }

    /// One with a picture at each of `times`.
    fn clip_at(dir: &Path, times: &[u64], gop: usize) -> std::path::PathBuf {
        clip_with(dir, times, gop, None)
    }

    fn clip_with(dir: &Path, times: &[u64], gop: usize, sound: Option<crate::capture::replay::Aac>) -> std::path::PathBuf {
        let mut enc = open_encoder((W, H), 30., 1_000_000, VuiConfig::bt601()).unwrap();
        let frames: Vec<(Vec<u8>, u64, bool)> = times
            .iter()
            .enumerate()
            .map(|(n, &at)| {
                if n % gop == 0 {
                    enc.force_intra_frame();
                }
                let p = picture(n);
                let out = enc.encode_at(&YUVSlices::new((&p[0], &p[1], &p[2]), (W, H), (W, W / 2, W / 2)), Timestamp::from_millis(at / 1000)).unwrap();
                let mut au = Vec::new();
                out.write_vec(&mut au);
                (au, at, n % gop == 0)
            })
            .collect();
        let path = dir.join("source.mp4");
        let mut bytes = Vec::new();
        crate::capture::replay::mux(&frames, (W, H), sound.as_ref(), &mut bytes).unwrap();
        std::fs::write(&path, bytes).unwrap();
        path
    }

    /// Which pictures a file shows, and when.
    fn shown(path: &Path) -> Vec<(usize, Micros)> {
        let mut input = format::input(path).unwrap();
        let s = input.streams().best(media::Type::Video).unwrap();
        let (i, tb) = (s.index(), s.time_base());
        let mut dec = codec::context::Context::from_parameters(s.parameters()).unwrap().decoder().video().unwrap();
        let mut frame = ffmpeg::frame::Video::empty();
        let mut out = Vec::new();
        let mut take = |dec: &mut ffmpeg::decoder::Video| {
            while dec.receive_frame(&mut frame).is_ok() {
                let row = &frame.data(0)[20 * frame.stride(0)..];
                let n = (0..8).filter(|b| row[b * 40 + 20] > 128).map(|b| 1 << b).sum();
                out.push((n, frame.timestamp().unwrap().rescale(tb, US)));
            }
        };
        for (s, p) in input.packets() {
            if s.index() == i {
                dec.send_packet(&p).unwrap();
                take(&mut dec);
            }
        }
        dec.send_eof().unwrap();
        take(&mut dec);
        out
    }

    fn scratch(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("vector-cut-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn frame_us(n: usize) -> Micros {
        n as Micros * 1_000_000 / 30
    }

    fn check(name: &str, from: usize, into: Micros, to: usize, encoded: usize) {
        let dir = scratch(name);
        let src = clip(&dir, 150, 60);
        let dst = dir.join("out.mp4");
        // `into` a picture: it still opens the cut, for what was left of it.
        let times = index(&src).unwrap();
        let end = times.frames.get(to).copied().unwrap_or(times.duration);
        let cut = cut(&src, &dst, times.frames[from] + into, end, |_| true).unwrap();
        assert_eq!((cut.encoded, cut.copied), (encoded, to - from - encoded));
        // One set of decoder settings for the whole track.
        let input = format::input(&dst).unwrap();
        let params = input.streams().best(media::Type::Video).unwrap().parameters();
        assert!(Avc::parse(extradata(&params)).unwrap().plain);
        let got = shown(&dst);
        assert_eq!(got.iter().map(|g| g.0).collect::<Vec<_>>(), (from..to).collect::<Vec<_>>());
        for (k, (_, at)) in got.iter().enumerate() {
            let want = (frame_us(k) - into).max(0);
            assert!((at - want).abs() < 200, "picture {k} at {at}");
        }
        let bytes = std::fs::read(&dst).unwrap();
        assert!(!bytes.windows(4).any(|w| w == b"elst"), "nothing is merely hidden");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_start_between_keyframes_encodes_the_whole_range() {
        check("mid", 75, 10_000, 140, 65);
    }

    #[test]
    fn a_start_on_a_keyframe_copies_everything() {
        check("key", 60, 0, 150, 0);
    }

    #[test]
    fn a_range_with_no_keyframe_is_encoded_too() {
        check("short", 70, 10_000, 100, 30);
    }

    #[test]
    fn a_stopped_cut_leaves_no_file() {
        let dir = scratch("stop");
        let src = clip(&dir, 90, 60);
        let dst = dir.join("out.mp4");
        assert_eq!(cut(&src, &dst, frame_us(10), frame_us(80), |_| false).unwrap_err(), Error::Cancelled);
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_still_screen_is_cut_at_the_very_times_asked() {
        let dir = tempfile::tempdir().unwrap();
        let path = clip_at(dir.path(), &[0, 12_000_000, 19_000_000], 30);
        // In place, as a recording is trimmed: between pictures at both ends.
        cut(&path, &path, 5_000_000, 16_000_000, |_| true).unwrap();
        let after = index(&path).unwrap();
        assert_eq!(after.frames.len(), 2);
        assert!((after.frames[1] - 7_000_000).abs() < 100, "{:?}", after.frames);
        assert!((after.duration - 11_000_000).abs() < 100, "{}", after.duration);
    }


    #[test]
    fn sound_outlasting_the_picture_stays_on_the_timeline() {
        let dir = tempfile::tempdir().unwrap();
        // Twenty seconds of sound, the last picture drawn at five.
        let sound = crate::capture::replay::Aac { frames: vec![vec![0; 8]; 938], priming: 0 };
        let path = clip_with(dir.path(), &[0, 1_000_000, 5_000_000], 30, Some(sound));
        assert!((index(&path).unwrap().duration - 20_000_000).abs() < 100_000);
        cut(&path, &path, 8_000_000, 18_000_000, |_| true).unwrap();
        let after = index(&path).unwrap();
        assert_eq!(after.frames.len(), 1);
        assert!((after.duration - 10_000_000).abs() < 100_000, "{}", after.duration);
    }

}
