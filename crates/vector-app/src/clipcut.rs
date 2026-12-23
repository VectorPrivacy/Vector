//! Cuts a video to a range without re-encoding it: whole pictures are copied from the first
//! IDR at or after the start, and only the pictures before that IDR are encoded again. Nothing
//! outside the range is written, so no player can bring it back.

use std::collections::VecDeque;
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
    /// Pictures encoded again; the rest were copied.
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

/// An H.264 stream's `avcC`.
#[derive(Clone)]
struct Avc {
    length: usize,
    sps: Vec<Vec<u8>>,
    pps: Vec<Vec<u8>>,
    /// The High-profile extension bytes, kept as they were.
    ext: Vec<u8>,
}

impl Avc {
    fn parse(d: &[u8]) -> Option<Avc> {
        if d.len() < 7 || d[0] != 1 {
            return None;
        }
        let length = usize::from(d[4] & 3) + 1;
        let mut at = 5;
        let mut sets = |mask: u8| -> Option<Vec<Vec<u8>>> {
            let n = *d.get(at)? & mask;
            at += 1;
            (0..n)
                .map(|_| {
                    let len = usize::from(u16::from_be_bytes([*d.get(at)?, *d.get(at + 1)?]));
                    let set = d.get(at + 2..at + 2 + len)?.to_vec();
                    at += 2 + len;
                    Some(set)
                })
                .collect()
        };
        let sps = sets(0x1f)?;
        let pps = sets(0xff)?;
        Some(Avc { length, sps, pps, ext: d[at..].to_vec() })
    }

    fn write(&self) -> Vec<u8> {
        let first = &self.sps[0];
        // The strictest level of any set, so no decoder sizes itself too small.
        let level = self.sps.iter().filter_map(|s| s.get(3)).copied().max().unwrap_or(0);
        let mut d = vec![1, first[1], first[2], level, 0xfc | (self.length as u8 - 1), 0xe0 | self.sps.len() as u8];
        for s in &self.sps {
            d.extend_from_slice(&(s.len() as u16).to_be_bytes());
            d.extend_from_slice(s);
        }
        d.push(self.pps.len() as u8);
        for p in &self.pps {
            d.extend_from_slice(&(p.len() as u16).to_be_bytes());
            d.extend_from_slice(p);
        }
        d.extend_from_slice(&self.ext);
        d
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
        let avc = (params.id() == codec::Id::H264).then(|| Avc::parse(extradata(&params))).flatten().filter(|a| !a.sps.is_empty() && !a.pps.is_empty());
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

    fn rewind(&mut self) -> Result<(), Error> {
        self.input.seek(i64::MIN / 2, ..i64::MAX / 2)?;
        Ok(())
    }
}

/// The clip's picture times. Blocking: reads the whole file.
pub fn index(path: &Path) -> Result<Index, Error> {
    Ok(Source::open(path)?.index())
}

/// An access unit encoded here, waiting to be written.
struct Encoded {
    data: Vec<u8>,
    /// From the cut's start, in the source's time base.
    pts: i64,
    key: bool,
}

struct Head {
    frames: VecDeque<Encoded>,
    sps: Vec<Vec<u8>>,
    pps: Vec<Vec<u8>>,
}

/// Writes `[from, to)` of `src` to `dst` as an MP4, the picture on screen at `from` opening it.
/// `dst` may be `src`: it is replaced only by a file that reads back whole. `progress` hears how far along it is, and stops it by returning false.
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
    // Where copying can start: the first IDR inside the range, when the stream is one this can
    // add pictures to.
    let (width, height, format) = picture_of(&source)?;
    let joinable = source.avc.is_some() && width % 2 == 0 && height % 2 == 0 && matches!(format, format::Pixel::YUV420P | format::Pixel::YUVJ420P);
    let copy_from = joinable
        .then(|| source.seen.iter().position(|s| s.idr && s.pts >= first && s.pts < end))
        .flatten()
        .filter(|&i| {
            // Copying stops at the first picture past the end, losing any shown before it but
            // stored after it. A few at the very end are fine; more, and everything is encoded.
            let rest = &source.seen[i..];
            let stop = rest.iter().position(|s| s.pts >= end).unwrap_or(rest.len());
            rest[stop..].iter().filter(|s| s.pts < end).all(|s| (end - s.pts).rescale(source.tb, US) <= 200_000)
        });
    let copy_pts = copy_from.map(|i| source.seen[i].pts);
    let encode_to = copy_pts.unwrap_or(end);

    let head = if encode_to > first {
        Some(encode(&mut source, lead, first, encode_to, &mut |f| progress(f * 0.8))?)
    } else {
        None
    };

    let part = dst.with_extension("mp4.part"); // i18n-exempt: file name
    if let Some(dir) = dst.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let wrote = write(&mut source, &part, first, end, copy_from, head, &mut |f| progress(0.8 + f * 0.15));
    let length = (end - first).rescale(source.tb, US);
    // Closed before the rename: Windows won't replace a file FFmpeg still holds open.
    drop(source);
    let done = wrote.and_then(|(encoded, copied)| {
        verify(&part, encoded, copied, length)?;
        if !progress(1.) {
            return Err(Error::Cancelled);
        }
        swap(&part, src, dst)?;
        Ok(Cut { encoded, copied })
    });
    if done.is_err() {
        let _ = std::fs::remove_file(&part);
    }
    done
}

/// The new file read back: every picture present, its length right, and the join decodable.
fn verify(path: &Path, encoded: usize, copied: usize, length: Micros) -> Result<(), Error> {
    let bad = |what: &str| Error::Failed(format!("the new file {what}")); // i18n-exempt: developer error
    let mut source = Source::open(path)?;
    if source.seen.len() != encoded + copied {
        return Err(bad("is missing pictures")); // i18n-exempt: developer error
    }
    if (source.index().duration - length).abs() > 500_000 {
        return Err(bad("is the wrong length")); // i18n-exempt: developer error
    }
    let params = source.input.stream(source.video).ok_or_else(|| bad("has no video"))?.parameters(); // i18n-exempt: developer error
    let mut decoder = codec::context::Context::from_parameters(params)?.decoder().video()?;
    source.rewind()?;
    // Past the encoded pictures into the copied ones, where the two have to agree.
    let want = (encoded + 8).min(encoded + copied);
    let (video, mut got) = (source.video, 0);
    let mut frame = ffmpeg::frame::Video::empty();
    for (s, packet) in source.input.packets() {
        if s.index() != video {
            continue;
        }
        decoder.send_packet(&packet)?;
        while decoder.receive_frame(&mut frame).is_ok() {
            got += 1;
        }
        if got >= want {
            return Ok(());
        }
    }
    decoder.send_eof()?;
    while decoder.receive_frame(&mut frame).is_ok() {
        got += 1;
    }
    if got >= want { Ok(()) } else { Err(bad("does not decode")) } // i18n-exempt: developer error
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

fn picture_of(source: &Source) -> Result<(u32, u32, format::Pixel), Error> {
    let params = source.input.stream(source.video).ok_or(Error::Failed("no video".into()))?.parameters(); // i18n-exempt: developer error
    let d = codec::context::Context::from_parameters(params)?.decoder().video()?;
    Ok((d.width(), d.height(), d.format()))
}

/// The picture at `lead` and those up to `end`, decoded from the keyframe before them and
/// encoded again, timed from `first`.
fn encode(source: &mut Source, lead: i64, first: i64, end: i64, progress: &mut dyn FnMut(f32) -> bool) -> Result<Head, Error> {
    let stream = source.input.stream(source.video).ok_or(Error::Failed("no video".into()))?; // i18n-exempt: developer error
    let fps = f64::from(stream.avg_frame_rate());
    let params = stream.parameters();
    // SAFETY: plain fields of the stream's parameters.
    let (bit_rate, vui) = unsafe {
        let p = &*params.as_ptr();
        (p.bit_rate.max(0) as u64, vui_of(p))
    };
    let mut ctx = codec::context::Context::from_parameters(params)?;
    ctx.set_threading(ffmpeg::threading::Config { kind: ffmpeg::threading::Type::Frame, count: 0 });
    let mut decoder = ctx.decoder().video()?;

    // Seek may land late in a file with a sparse index: check, and start over if it did.
    let target = lead.rescale(source.tb, US);
    source.input.seek(target, ..target + 1)?;

    let total = source.seen.iter().filter(|s| s.pts >= lead && s.pts < end).count().max(1);
    let fps = if fps.is_finite() && fps >= 1. { fps.min(240.) as f32 } else { 30. };
    let mut encoder: Option<Encoder> = None;
    let mut head = Head { frames: VecDeque::new(), sps: Vec::new(), pps: Vec::new() };
    let mut planes: [Vec<u8>; 3] = Default::default();
    let mut frame = ffmpeg::frame::Video::empty();
    let mut done = false;

    let mut take = |decoder: &mut ffmpeg::decoder::Video, head: &mut Head, done: &mut bool| -> Result<(), Error> {
        while !*done && decoder.receive_frame(&mut frame).is_ok() {
            let Some(pts) = frame.timestamp() else { continue };
            if pts >= end {
                *done = true;
                break;
            }
            if pts < lead {
                continue;
            }
            let (w, h) = (frame.width() as usize & !1, frame.height() as usize & !1);
            to_i420(&frame, w, h, &mut planes)?;
            let encoder = match &mut encoder {
                Some(e) => e,
                None => encoder.insert(open_encoder((w, h), fps, bit_rate, vui)?),
            };
            let yuv = YUVSlices::new((&planes[0], &planes[1], &planes[2]), (w, h), (w, w / 2, w / 2));
            let at = (pts - first).max(0).rescale(source.tb, US);
            let out = encoder.encode_at(&yuv, Timestamp::from_millis(at as u64 / 1000))?;
            let mut annex_b = Vec::new();
            out.write_vec(&mut annex_b);
            if annex_b.is_empty() {
                return Err(Error::Failed("the encoder skipped a picture".into())); // i18n-exempt: developer error
            }
            let mut data = Vec::with_capacity(annex_b.len() + 8);
            let mut key = false;
            for nal in nals(&annex_b) {
                match nal.first().map(|b| b & 0x1f) {
                    Some(7) => head.sps.push(nal.to_vec()),
                    Some(8) => head.pps.push(nal.to_vec()),
                    Some(kind @ (1 | 5)) => {
                        key |= kind == 5;
                        data.push(nal.to_vec());
                    }
                    _ => {}
                }
            }
            head.frames.push_back(Encoded { data: prefixed(&data), pts: (pts - first).max(0), key });
            if !progress(head.frames.len() as f32 / total as f32) {
                return Err(Error::Cancelled);
            }
        }
        Ok(())
    };

    let video = source.video;
    for (s, packet) in source.input.packets() {
        if s.index() != video {
            continue;
        }
        decoder.send_packet(&packet)?;
        take(&mut decoder, &mut head, &mut done)?;
        if done {
            break;
        }
    }
    if !done {
        decoder.send_eof()?;
        take(&mut decoder, &mut head, &mut done)?;
    }
    if head.frames.len() < total {
        return Err(Error::Failed(format!("decoded {} of {total} pictures", head.frames.len()))); // i18n-exempt: developer error
    }
    Ok(head)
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

fn open_encoder((w, h): (usize, usize), fps: f32, source_bps: u64, vui: VuiConfig) -> Result<Encoder, Error> {
    // Twice the source's rate, and never under what the picture size wants: these pictures
    // are a second generation.
    let floor = (w * h) as u64 * fps as u64 / 8;
    let bps = (source_bps * 2).max(floor).clamp(2_000_000, 120_000_000) as u32;
    let cfg = EncoderConfig::new()
        .bitrate(BitRate::from_bps(bps))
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

fn write(
    source: &mut Source,
    path: &Path,
    first: i64,
    end: i64,
    copy_from: Option<usize>,
    head: Option<Head>,
    progress: &mut dyn FnMut(f32) -> bool,
) -> Result<(usize, usize), Error> {
    let mut out = format::output_as(path, "mp4")?;
    let mut streams: Vec<(usize, usize)> = Vec::new();
    for index in std::iter::once(source.video).chain(source.audio.iter().copied()) {
        let params = source.input.stream(index).ok_or(Error::Failed("stream gone".into()))?.parameters(); // i18n-exempt: developer error
        let mut s = out.add_stream(ffmpeg::encoder::find(codec::Id::None))?;
        s.set_parameters(params);
        // SAFETY: the new stream's own parameters; a zero tag lets the muxer name the codec.
        unsafe { (*(*s.as_mut_ptr()).codecpar).codec_tag = 0 };
        streams.push((index, s.index()));
    }
    let video_out = streams[0].1;

    let mut avc = source.avc.clone();
    let mut queue: VecDeque<Encoded> = VecDeque::new();
    if let Some(mut head) = head {
        let joined = if copy_from.is_some() { avc.clone() } else { None };
        let (joined, frames) = join(joined, &mut head)?;
        set_h264(&mut out, video_out, &joined.write())?;
        avc = Some(joined);
        queue = frames;
    }

    let mut options = ffmpeg::Dictionary::new();
    // Edit lists are how a player is told to hide pictures; this file has none to hide.
    options.set("movflags", "+faststart+negative_cts_offsets"); // i18n-exempt: muxer option
    options.set("use_editlist", "0"); // i18n-exempt: muxer option
    out.write_header_with(options)?;

    let tbs: Vec<Rational> = (0..streams.len()).map(|i| out.stream(i).map_or(US, |s| s.time_base())).collect();
    // How far decode runs ahead of display where copying starts, which the encoded pictures
    // (never reordered) must keep to stay in order with the copied ones.
    let mut delay = 0;
    if let Some(i) = copy_from {
        source.rewind()?;
        let video = source.video;
        if let Some((_, p)) = source.input.packets().filter(|(s, _)| s.index() == video).nth(i) {
            delay = p.pts().zip(p.dts()).map_or(0, |(p, d)| p - d);
        }
    }
    let (encoded, mut copied) = (queue.len(), 0);
    let length = avc.as_ref().map_or(4, |a| a.length);
    let source_tb = source.tb;
    let pts_of: Vec<i64> = source.seen.iter().map(|s| s.pts).collect();
    let last = copy_from.and_then(|i| pts_of[i..].iter().copied().take_while(|&t| t < end).max());
    // Where the encoded pictures stop: the first copied one, or the end of the cut.
    let head_end = copy_from.map_or(end, |i| pts_of[i]) - first;

    let flush = |out: &mut format::context::Output, queue: &mut VecDeque<Encoded>, up_to: i64| -> Result<(), Error> {
        while queue.front().is_some_and(|f| f.pts - delay <= up_to) {
            let Some(f) = queue.pop_front() else { break };
            let mut p = ffmpeg::Packet::copy(&relength(&f.data, length));
            p.set_pts(Some(f.pts));
            p.set_dts(Some(f.pts - delay));
            p.set_duration(queue.front().map_or(head_end, |n| n.pts) - f.pts);
            if f.key {
                p.set_flags(codec::packet::Flags::KEY);
            }
            p.rescale_ts(source_tb, tbs[0]);
            p.set_stream(video_out);
            p.set_position(-1);
            p.write_interleaved(out)?;
        }
        Ok(())
    };

    source.rewind()?;
    let from_time = first.rescale(source.tb, US);
    let end_time = end.rescale(source.tb, US);
    let mut packet_no = 0usize;
    let mut tail_open = copy_from.is_some();
    let total = source.seen.len().max(1);
    let video = source.video;
    for (s, mut packet) in source.input.packets() {
        let tb = s.time_base();
        let Some(&(_, to)) = streams.iter().find(|(i, _)| *i == s.index()) else { continue };
        if s.index() == video {
            let Some(pts) = packet.pts().or(packet.dts()) else { continue };
            let n = packet_no;
            packet_no += 1;
            if !progress(n as f32 / total as f32) {
                return Err(Error::Cancelled);
            }
            if copy_from.is_none_or(|i| n < i) || !tail_open {
                continue;
            }
            // The first picture past the end closes the copy: what follows may refer to it.
            if pts >= end {
                tail_open = false;
                continue;
            }
            // A picture displayed before the copy's IDR belongs to the pictures encoded again.
            if pts < pts_of[copy_from.unwrap_or(0)] {
                continue;
            }
            let dts = packet.dts().unwrap_or(pts);
            flush(&mut out, &mut queue, dts - first)?;
            packet.set_pts(Some(pts - first));
            packet.set_dts(Some(dts - first));
            // The last picture holds exactly to the end of the cut.
            if Some(pts) == last || pts + packet.duration() > end {
                packet.set_duration(end - pts);
            }
            copied += 1;
        } else {
            let Some(pts) = packet.pts() else { continue };
            let at = pts.rescale(tb, US);
            // Whole audio packets only, so none of the sound outside the range comes along.
            if at < from_time || at + packet.duration().rescale(tb, US) > end_time {
                continue;
            }
            flush(&mut out, &mut queue, (at - from_time).rescale(US, source_tb))?;
            let shift = from_time.rescale(US, tb);
            packet.set_pts(Some(pts - shift));
            packet.set_dts(packet.dts().map(|d| d - shift));
        }
        packet.rescale_ts(tb, tbs[to]);
        packet.set_stream(to);
        packet.set_position(-1);
        packet.write_interleaved(&mut out)?;
    }
    flush(&mut out, &mut queue, i64::MAX)?;
    out.write_trailer()?;
    Ok((encoded, copied))
}

/// The encoded pictures made to share a track with the copied ones: their parameter sets take
/// numbers the source's don't use, so both sit in one `avcC` and every picture names its own.
fn join(source: Option<Avc>, head: &mut Head) -> Result<(Avc, VecDeque<Encoded>), Error> {
    let bad = || Error::Failed("unreadable parameter sets".into()); // i18n-exempt: developer error
    head.sps.dedup();
    head.pps.dedup();
    let (Some(sps), Some(pps)) = (head.sps.first().cloned(), head.pps.first().cloned()) else { return Err(bad()) };
    let frames = std::mem::take(&mut head.frames);
    let Some(mut avc) = source else {
        return Ok((Avc { length: 4, sps: vec![sps], pps: vec![pps], ext: Vec::new() }, frames));
    };
    let used_sps: Vec<u32> = avc.sps.iter().filter_map(|s| h264::sps_id(s)).collect();
    let used_pps: Vec<u32> = avc.pps.iter().filter_map(|p| h264::pps_id(p)).collect();
    let free_sps = (0..32).find(|i| !used_sps.contains(i)).ok_or_else(bad)?;
    let free_pps = (0..256).find(|i| !used_pps.contains(i)).ok_or_else(bad)?;
    let sps = h264::renumber_sps(&sps, free_sps).ok_or_else(bad)?;
    let pps = h264::renumber_pps(&pps, free_pps, free_sps).ok_or_else(bad)?;
    let frames = frames
        .into_iter()
        .map(|f| {
            let mut data = Vec::with_capacity(f.data.len() + 4);
            for nal in units(&f.data, 4) {
                let nal = h264::renumber_slice(nal, free_pps).ok_or_else(bad)?;
                data.extend_from_slice(&(nal.len() as u32).to_be_bytes());
                data.extend_from_slice(&nal);
            }
            Ok(Encoded { data, ..f })
        })
        .collect::<Result<_, Error>>()?;
    avc.sps.push(sps);
    avc.pps.push(pps);
    Ok((avc, frames))
}

fn set_h264(out: &mut format::context::Output, stream: usize, avcc: &[u8]) -> Result<(), Error> {
    let mut s = out.stream_mut(stream).ok_or(Error::Failed("stream gone".into()))?; // i18n-exempt: developer error
    // SAFETY: the stream's own parameters. The new extradata is FFmpeg's allocation, padded as
    // it asks, and freed with the parameters.
    unsafe {
        let p = (*s.as_mut_ptr()).codecpar;
        let data = ffmpeg::ffi::av_mallocz(avcc.len() + ffmpeg::ffi::AV_INPUT_BUFFER_PADDING_SIZE as usize) as *mut u8;
        if data.is_null() {
            return Err(Error::Failed("out of memory".into())); // i18n-exempt: developer error
        }
        std::ptr::copy_nonoverlapping(avcc.as_ptr(), data, avcc.len());
        ffmpeg::ffi::av_freep((&raw mut (*p).extradata).cast());
        (*p).extradata = data;
        (*p).extradata_size = avcc.len() as i32;
        (*p).codec_id = ffmpeg::ffi::AVCodecID::AV_CODEC_ID_H264;
        (*p).codec_tag = 0;
        (*p).format = ffmpeg::ffi::AVPixelFormat::AV_PIX_FMT_YUV420P as i32;
    }
    Ok(())
}

/// Each NAL unit of a length-prefixed access unit.
fn units(mut data: &[u8], length: usize) -> impl Iterator<Item = &[u8]> {
    std::iter::from_fn(move || {
        let head = data.get(..length)?;
        let len = head.iter().fold(0usize, |n, &b| n << 8 | usize::from(b));
        let nal = data.get(length..length + len)?;
        data = &data[length + len..];
        Some(nal)
    })
}

/// Four-byte lengths rewritten to the source's.
fn relength(data: &[u8], length: usize) -> std::borrow::Cow<'_, [u8]> {
    if length == 4 {
        return data.into();
    }
    let mut out = Vec::with_capacity(data.len());
    for nal in units(data, 4) {
        out.extend_from_slice(&(nal.len() as u32).to_be_bytes()[4 - length..]);
        out.extend_from_slice(nal);
    }
    out.into()
}

/// Each NAL unit behind its four-byte length.
fn prefixed(nals: &[Vec<u8>]) -> Vec<u8> {
    let mut out = Vec::new();
    for n in nals {
        out.extend_from_slice(&(n.len() as u32).to_be_bytes());
        out.extend_from_slice(n);
    }
    out
}

/// Annex-B NAL units.
fn nals(au: &[u8]) -> Vec<&[u8]> {
    let mut starts = Vec::new();
    let mut i = 0;
    while i + 3 <= au.len() {
        if au[i..i + 3] == [0, 0, 1] {
            starts.push(i + 3);
            i += 3;
        } else {
            i += 1;
        }
    }
    starts
        .iter()
        .enumerate()
        .map(|(n, &s)| {
            let mut end = starts.get(n + 1).map_or(au.len(), |next| next - 3);
            while end > s && au[end - 1] == 0 {
                end -= 1;
            }
            &au[s..end]
        })
        .collect()
}

/// The few H.264 syntax elements a parameter set's number appears in.
mod h264 {
    struct Bits<'a> {
        d: &'a [u8],
        at: usize,
    }

    impl Bits<'_> {
        fn bit(&mut self) -> Option<u8> {
            let b = (self.d.get(self.at / 8)? >> (7 - self.at % 8)) & 1;
            self.at += 1;
            Some(b)
        }

        /// An unsigned Exp-Golomb number.
        fn ue(&mut self) -> Option<u32> {
            let mut zeros = 0;
            while self.bit()? == 0 {
                zeros += 1;
                if zeros > 30 {
                    return None;
                }
            }
            let mut v = 1u32;
            for _ in 0..zeros {
                v = v << 1 | u32::from(self.bit()?);
            }
            Some(v - 1)
        }
    }

    #[derive(Default)]
    struct Out {
        d: Vec<u8>,
        bits: usize,
    }

    impl Out {
        fn bit(&mut self, b: u8) {
            if self.bits % 8 == 0 {
                self.d.push(0);
            }
            if let Some(last) = self.d.last_mut() {
                *last |= b << (7 - self.bits % 8);
            }
            self.bits += 1;
        }

        fn ue(&mut self, v: u32) {
            let v = v + 1;
            let n = 32 - v.leading_zeros();
            for _ in 1..n {
                self.bit(0);
            }
            for i in (0..n).rev() {
                self.bit((v >> i & 1) as u8);
            }
        }
    }

    /// The payload without the bytes that keep start codes out of it.
    fn unescape(nal: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(nal.len());
        let mut zeros = 0;
        for &b in nal {
            if zeros >= 2 && b == 3 {
                zeros = 0;
                continue;
            }
            zeros = if b == 0 { zeros + 1 } else { 0 };
            out.push(b);
        }
        out
    }

    fn escape(rbsp: &[u8], out: &mut Vec<u8>) {
        let mut zeros = 0;
        for &b in rbsp {
            if zeros >= 2 && b <= 3 {
                out.push(3);
                zeros = 0;
            }
            zeros = if b == 0 { zeros + 1 } else { 0 };
            out.push(b);
        }
    }

    /// `nal` with the header bits `edit` reads replaced by those it writes, and every bit
    /// after them, up to the stop bit, carried over.
    fn rewrite(nal: &[u8], edit: impl FnOnce(&mut Bits, &mut Out) -> Option<()>) -> Option<Vec<u8>> {
        let (&header, body) = nal.split_first()?;
        let rbsp = unescape(body);
        let last = rbsp.iter().rposition(|&b| b != 0)?;
        let stop = last * 8 + 7 - rbsp[last].trailing_zeros() as usize;
        let mut r = Bits { d: &rbsp, at: 0 };
        let mut w = Out::default();
        edit(&mut r, &mut w)?;
        while r.at < stop {
            w.bit(r.bit()?);
        }
        w.bit(1);
        let mut out = vec![header];
        escape(&w.d, &mut out);
        Some(out)
    }

    pub fn sps_id(sps: &[u8]) -> Option<u32> {
        let rbsp = unescape(sps.get(1..)?);
        Bits { d: &rbsp, at: 24 }.ue()
    }

    pub fn pps_id(pps: &[u8]) -> Option<u32> {
        let rbsp = unescape(pps.get(1..)?);
        Bits { d: &rbsp, at: 0 }.ue()
    }

    pub fn renumber_sps(sps: &[u8], id: u32) -> Option<Vec<u8>> {
        rewrite(sps, |r, w| {
            // profile_idc, the constraint flags, level_idc.
            for _ in 0..24 {
                w.bit(r.bit()?);
            }
            r.ue()?;
            w.ue(id);
            Some(())
        })
    }

    pub fn renumber_pps(pps: &[u8], id: u32, sps: u32) -> Option<Vec<u8>> {
        rewrite(pps, |r, w| {
            r.ue()?;
            r.ue()?;
            w.ue(id);
            w.ue(sps);
            // Arithmetic coding aligns the slice data to bytes, which renumbering would break.
            let cabac = r.bit()?;
            w.bit(cabac);
            (cabac == 0).then_some(())
        })
    }

    pub fn renumber_slice(slice: &[u8], pps: u32) -> Option<Vec<u8>> {
        rewrite(slice, |r, w| {
            // first_mb_in_slice, slice_type, then the picture parameter set's number.
            for _ in 0..2 {
                let v = r.ue()?;
                w.ue(v);
            }
            r.ue()?;
            w.ue(pps);
            Some(())
        })
    }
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
    fn a_start_between_keyframes_encodes_only_up_to_the_next_one() {
        check("mid", 75, 10_000, 140, 45);
    }

    #[test]
    fn a_start_on_a_keyframe_copies_everything() {
        check("key", 60, 0, 150, 0);
    }

    #[test]
    fn a_range_with_no_keyframe_is_encoded_whole() {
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
    fn renumbered_sets_read_back() {
        let mut enc = open_encoder((W, H), 30., 1_000_000, VuiConfig::bt709()).unwrap();
        let p = picture(1);
        let mut au = Vec::new();
        enc.encode_at(&YUVSlices::new((&p[0], &p[1], &p[2]), (W, H), (W, W / 2, W / 2)), Timestamp::ZERO).unwrap().write_vec(&mut au);
        let sps = nals(&au).into_iter().find(|n| n[0] & 0x1f == 7).unwrap();
        let pps = nals(&au).into_iter().find(|n| n[0] & 0x1f == 8).unwrap();
        for id in [0, 1, 7, 31] {
            assert_eq!(h264::sps_id(&h264::renumber_sps(sps, id).unwrap()), Some(id));
            assert_eq!(h264::pps_id(&h264::renumber_pps(pps, id, id).unwrap()), Some(id));
        }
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
