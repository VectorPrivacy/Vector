//! Video compression for sending: any common phone or web video in, H.264 Main + AAC MP4 out,
//! at most 720p and 30 fps, through the platform's hardware H.264 encoder. FFmpeg is a selective static
//! build (scripts/build-ffmpeg.sh); rare containers and codecs are not compiled in, and frames
//! scale through the photo path's SIMD resizer rather than swscale.

use ffmpeg_next as ffmpeg;
use ffmpeg::{codec, encoder, format, frame, media, software, Dictionary, Packet, Rational, Rescale};
use format::Pixel;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

const AUDIO_RATE: i32 = 48_000;
/// Weak decoders (Android Go and the like) stall above Main@3.1, which tops out at 720p30.
const MAX_FPS: i32 = 30;
const PROFILE_MAIN: &str = "77";
const LEVEL_3_1: &str = "31";
/// The least the video is given, in bits per pixel per frame, against a source that misreports.
const MIN_BITS_PER_PIXEL: f64 = 0.02;
/// Below this share of the source's size an encode is worth running.
const WORTH_IT: f64 = 0.95;

/// How hard a video is squeezed. The bitrate follows the source's own, so a lean clip is never
/// inflated: hardware encoders spend whatever they are given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Quality {
    Small,
    Balanced,
    High,
}

impl Quality {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "small" => Some(Self::Small),
            "balanced" => Some(Self::Balanced),
            "high" => Some(Self::High),
            _ => None,
        }
    }

    /// The box the frame fits in, either way round.
    fn bounds(self) -> (u32, u32) {
        match self {
            Self::Small => (960, 540),
            _ => (1280, 720),
        }
    }

    /// The share of the source's bitrate kept, before scaling for fewer pixels and frames.
    fn share(self) -> f64 {
        match self {
            Self::Small => 0.6,
            Self::Balanced => 0.7,
            Self::High => 0.85,
        }
    }

    /// The most the video gets, in bits per second, for a frame that fills the box.
    fn ceiling(self) -> f64 {
        match self {
            Self::Small => 900_000.0,
            Self::Balanced => 1_500_000.0,
            Self::High => 2_200_000.0,
        }
    }

    fn audio_bit_rate(self) -> usize {
        match self {
            Self::Small => 64_000,
            Self::Balanced => 96_000,
            Self::High => 128_000,
        }
    }
}

/// Hardware H.264 encoders, the platform's first. `mpeg4` is FFmpeg's own encoder, compiled
/// in only by a test build (FFMPEG_TEST_ENCODER=1) so the pipeline can run without hardware.
const ENCODERS: &[&str] = &["h264_videotoolbox", "h264_mediacodec", "h264_mf", "mpeg4"];

#[derive(Debug, Clone, serde::Serialize)]
pub struct VideoInfo {
    pub width: u32,
    pub height: u32,
    pub duration_ms: u64,
}

fn err(context: &str) -> impl Fn(ffmpeg::Error) -> String + '_ {
    move |e| format!("{context}: {e}")
}

fn init() -> Result<(), String> {
    static INIT: std::sync::OnceLock<Result<(), String>> = std::sync::OnceLock::new();
    INIT.get_or_init(|| {
        ffmpeg::init().map_err(err("ffmpeg init"))?;
        ffmpeg::log::set_level(ffmpeg::log::Level::Error);
        #[cfg(target_os = "android")]
        register_java_vm()?;
        Ok(())
    })
    .clone()
}

/// MediaCodec is a Java API: FFmpeg reaches it through the app's JavaVM.
#[cfg(target_os = "android")]
pub(super) fn register_java_vm() -> Result<(), String> {
    // Declared here: the bindings leave libavcodec/jni.h out.
    unsafe extern "C" {
        fn av_jni_set_java_vm(vm: *mut std::ffi::c_void, log_ctx: *mut std::ffi::c_void) -> std::ffi::c_int;
    }
    if !crate::android::utils::context_registered() {
        return Err("video: Android context not registered".into());
    }
    let vm = ndk_context::android_context().vm();
    // SAFETY: the JavaVM outlives the process's use of FFmpeg.
    if unsafe { av_jni_set_java_vm(vm, std::ptr::null_mut()) } < 0 {
        return Err("video: FFmpeg refused the JavaVM".into());
    }
    Ok(())
}

/// The first encoder this build and device provide.
fn video_encoder() -> Option<ffmpeg::Codec> {
    ENCODERS.iter().find_map(|name| encoder::find_by_name(name))
}

/// Open the encoder with its per-platform options. Media Foundation defaults to Microsoft's
/// software encoder, so the GPU's is asked for first; `camera_record` keeps it from dropping
/// frames, and VBR spends the bitrate where the picture needs it. Profile and level are numeric:
/// VideoToolbox takes them as its own options, the rest through the codec context.
fn open_video_encoder(
    codec: ffmpeg::Codec,
    configured: impl Fn() -> Result<encoder::video::Video, String>,
) -> Result<encoder::video::Encoder, String> {
    let attempts: &[&[(&str, &str)]] = match codec.name() {
        "h264_mf" => &[
            &[("hw_encoding", "1"), ("rate_control", "u_vbr"), ("scenario", "camera_record")],
            &[("rate_control", "u_vbr"), ("scenario", "camera_record")],
        ],
        _ => &[&[]],
    };
    let mut last = String::new();
    for opts in attempts {
        let mut dict = Dictionary::new();
        dict.set("profile", PROFILE_MAIN);
        dict.set("level", LEVEL_3_1);
        for (k, v) in opts.iter() {
            dict.set(k, v);
        }
        match configured()?.open_as_with(codec, dict) {
            Ok(enc) => return Ok(enc),
            Err(e) => last = format!("open video encoder: {e}"),
        }
    }
    Err(last)
}

/// Whether this build can compress video at all.
pub fn available() -> bool {
    init().is_ok() && video_encoder().is_some()
}

/// Fit within the box (`long` x `short`, either orientation) keeping the aspect ratio, never
/// upscaling, even sides for 4:2:0.
fn output_size(w: u32, h: u32, (long, short): (u32, u32)) -> (u32, u32) {
    let scale = (f64::from(long) / f64::from(w.max(h))).min(f64::from(short) / f64::from(w.min(h))).min(1.0);
    let even = |v: u32| ((f64::from(v) * scale).round() as u32 & !1).max(2);
    (even(w), even(h))
}

/// The video bitrate for an output of `out_px` pixels at `out_fps`, from a source of `src_px`
/// at `src_fps` running at `src_bps` (0 when unknown). Bitrate grows slower than pixel rate, so
/// the source's is scaled by the ratio to the power 0.75.
fn video_bit_rate(q: Quality, src_bps: f64, (src_px, src_fps): (f64, f64), (out_px, out_fps): (f64, f64)) -> f64 {
    let (long, short) = q.bounds();
    let ceiling = q.ceiling() * out_px / f64::from(long * short);
    let floor = out_px * out_fps * MIN_BITS_PER_PIXEL;
    let relative = src_bps * q.share() * ((out_px * out_fps) / (src_px * src_fps)).powf(0.75);
    let target = if src_bps > 0.0 { relative.min(ceiling) } else { ceiling };
    target.max(floor)
}

/// The bitrate a stream's parameters record, 0 when they leave it out.
fn recorded_bit_rate(params: &codec::Parameters) -> f64 {
    // SAFETY: reads a plain field of the stream's own parameters.
    unsafe { (*params.as_ptr()).bit_rate.max(0) as f64 }
}

/// Compress `input` to an MP4 at `output`, or `Ok(None)` without writing when the result could
/// not come out meaningfully smaller. `progress` gets the fraction done; setting `cancel` stops
/// at the next packet with an error.
pub fn compress(input: &Path, output: &Path, quality: Quality, cancel: &AtomicBool, mut progress: impl FnMut(f32)) -> Result<Option<VideoInfo>, String> {
    init()?;
    if cancel.load(Ordering::Relaxed) {
        return Err("video compression cancelled".into());
    }
    let mut ictx = format::input(&input).map_err(err("open video"))?;
    let vin = ictx.streams().best(media::Type::Video).ok_or("no video stream")?;
    let vin_index = vin.index();
    let vin_tb = vin.time_base();
    let src_fps = [vin.avg_frame_rate(), vin.rate()].into_iter().find(|r| r.numerator() > 0 && r.denominator() > 0).unwrap_or(Rational(30, 1));
    let fps = if f64::from(src_fps) > f64::from(MAX_FPS) { Rational(MAX_FPS, 1) } else { src_fps };
    let vin_bps = recorded_bit_rate(&vin.parameters());
    let mut decoder = {
        let mut ctx = codec::context::Context::from_parameters(vin.parameters()).map_err(err("video decoder"))?;
        // Frame threads on every core; the count follows the machine.
        ctx.set_threading(codec::threading::Config { kind: codec::threading::Type::Frame, ..Default::default() });
        ctx.decoder().video().map_err(err("video decoder"))?
    };
    let display_matrix = display_matrix(&vin);
    let ain = ictx.streams().best(media::Type::Audio).map(|s| (s.index(), s.time_base(), s.parameters()));
    let total_us = ictx.duration().max(1) as f64;
    let ain_bps = ain.as_ref().map_or(0.0, |(_, _, p)| recorded_bit_rate(p));
    // A container that records only its total: the video is what the audio leaves.
    let vin_bps = if vin_bps > 0.0 { vin_bps } else { (ictx.bit_rate() as f64 - ain_bps).max(0.0) };

    let (w, h) = output_size(decoder.width(), decoder.height(), quality.bounds());
    let fps_f = f64::from(fps.numerator()) / f64::from(fps.denominator());
    let video_bps = video_bit_rate(
        quality,
        vin_bps,
        (f64::from(decoder.width() * decoder.height()), f64::from(src_fps)),
        (f64::from(w * h), fps_f),
    );
    let copy_audio = ain.as_ref().is_some_and(|(_, _, p)| p.id() == codec::Id::AAC && ain_bps > 0.0 && ain_bps <= quality.audio_bit_rate() as f64);
    let audio_bps = match &ain {
        None => 0.0,
        Some(_) if copy_audio => ain_bps,
        Some(_) => quality.audio_bit_rate() as f64,
    };
    if vin_bps > 0.0 && video_bps + audio_bps >= (vin_bps + ain_bps) * WORTH_IT {
        return Ok(None);
    }
    let mut octx = format::output(&output).map_err(err("create output"))?;
    let global_header = octx.format().flags().contains(format::Flags::GLOBAL_HEADER);

    // Video: decode, scale, encode.
    let vcodec = video_encoder().ok_or("no video encoder on this device")?;
    let pix = vcodec
        .video()
        .ok()
        .and_then(|v| v.formats())
        .and_then(|mut f| f.find(|p| matches!(p, Pixel::YUV420P | Pixel::NV12)))
        .unwrap_or(Pixel::YUV420P);
    let enc_tb = fps.invert();
    let configured = || -> Result<encoder::video::Video, String> {
        let mut venc = codec::context::Context::new_with_codec(vcodec).encoder().video().map_err(err("video encoder"))?;
        venc.set_width(w);
        venc.set_height(h);
        venc.set_format(pix);
        // One tick a frame: encoders' rate control budgets per tick. Variable-rate sources land
        // on the nearest tick.
        venc.set_time_base(enc_tb);
        venc.set_frame_rate(Some(fps));
        venc.set_aspect_ratio(decoder.aspect_ratio());
        // Scaling keeps the samples' meaning, so the output carries the source's colour tags.
        venc.set_color_range(decoder.color_range());
        venc.set_colorspace(decoder.color_space());
        venc.set_color_primaries(decoder.color_primaries());
        venc.set_color_transfer_characteristic(decoder.color_transfer_characteristic());
        venc.set_bit_rate(video_bps as usize);
        venc.set_gop((fps_f * 2.0).round().max(1.0) as u32);
        if global_header {
            venc.set_flags(codec::Flags::GLOBAL_HEADER);
        }
        Ok(venc)
    };
    let mut venc = open_video_encoder(vcodec, configured)?;
    let vout_index = {
        let mut ost = octx.add_stream(vcodec).map_err(err("video stream"))?;
        ost.set_parameters(&venc);
        if let Some(m) = &display_matrix {
            set_display_matrix(&mut ost, m);
        }
        ost.index()
    };

    // Audio: copied when it is lean AAC already, else re-encoded to AAC at the preset.
    let mut audio = match ain {
        Some((index, tb, params)) if copy_audio => {
            let mut ost = octx.add_stream(encoder::find(codec::Id::None)).map_err(err("audio stream"))?;
            ost.set_parameters(params);
            // SAFETY: a zero tag lets the MP4 muxer choose the right one for AAC.
            unsafe { (*ost.parameters().as_mut_ptr()).codec_tag = 0 };
            Some(Audio::Copy { index, tb, out: ost.index() })
        }
        Some((index, tb, params)) => Some(Audio::encoder(&mut octx, index, tb, params, quality.audio_bit_rate(), global_header)?),
        None => None,
    };

    let mut mux_opts = Dictionary::new();
    // Index up front: the receiver can start playing before the whole file arrives.
    mux_opts.set("movflags", "+faststart");
    octx.write_header_with(mux_opts).map_err(err("write header"))?;
    let vout_tb = octx.stream(vout_index).ok_or("video stream")?.time_base();

    let mut last_progress = 0.0f32;
    let mut decoded = frame::Video::empty();
    let mut last_pts: Option<i64> = None;
    for (stream, mut packet) in ictx.packets() {
        if cancel.load(Ordering::Relaxed) || crate::shared::cancel::check().is_err() {
            return Err("video compression cancelled".into());
        }
        let si = stream.index();
        if si == vin_index {
            decoder.send_packet(&packet).map_err(err("decode video"))?;
            drain_video(&mut decoder, &mut venc, &mut decoded, (w, h, pix), (vin_tb, enc_tb), &mut last_pts, vout_index, vout_tb, &mut octx)?;
            if let Some(ts) = packet.pts() {
                let done = (ts as f64 * f64::from(vin_tb) * 1e6 / total_us).clamp(0.0, 1.0) as f32;
                if done - last_progress >= 0.01 {
                    last_progress = done;
                    progress(done);
                }
            }
        } else if let Some(a) = audio.as_mut().filter(|a| a.index() == si) {
            match a {
                Audio::Copy { tb, out, .. } => {
                    let out_tb = octx.stream(*out).ok_or("audio stream")?.time_base();
                    packet.rescale_ts(*tb, out_tb);
                    packet.set_position(-1);
                    packet.set_stream(*out);
                    packet.write_interleaved(&mut octx).map_err(err("write audio"))?;
                }
                Audio::Encode(t) => t.packet(&packet, &mut octx)?,
            }
        }
    }
    decoder.send_eof().map_err(err("decode video"))?;
    drain_video(&mut decoder, &mut venc, &mut decoded, (w, h, pix), (vin_tb, enc_tb), &mut last_pts, vout_index, vout_tb, &mut octx)?;
    venc.send_eof().map_err(err("encode video"))?;
    write_encoded(&mut venc, enc_tb, vout_index, vout_tb, &mut octx)?;
    if let Some(Audio::Encode(t)) = audio.as_mut() {
        t.finish(&mut octx)?;
    }
    octx.write_trailer().map_err(err("write trailer"))?;
    progress(1.0);
    Ok(Some(VideoInfo { width: w, height: h, duration_ms: (total_us / 1000.0) as u64 }))
}

#[allow(clippy::too_many_arguments)]
fn drain_video(
    decoder: &mut ffmpeg::decoder::Video,
    venc: &mut encoder::Video,
    decoded: &mut frame::Video,
    (w, h, pix): (u32, u32, format::Pixel),
    (in_tb, enc_tb): (Rational, Rational),
    last_pts: &mut Option<i64>,
    out_index: usize,
    out_tb: Rational,
    octx: &mut format::context::Output,
) -> Result<(), String> {
    while decoder.receive_frame(decoded).is_ok() {
        // One frame a tick: a frame landing on a tick already filled is dropped, which is how a
        // faster source comes down to the output rate.
        let pts = decoded.timestamp().map(|t| t.rescale(in_tb, enc_tb)).unwrap_or(last_pts.map_or(0, |p| p + 1));
        if last_pts.is_some_and(|p| pts <= p) {
            continue;
        }
        *last_pts = Some(pts);
        // A fresh frame each time: the encoder keeps references to frames it still holds.
        let mut scaled = scale_frame(decoded, w, h, pix)?;
        scaled.set_pts(Some(pts));
        scaled.set_kind(ffmpeg::picture::Type::None);
        scaled.set_color_range(decoded.color_range());
        scaled.set_color_space(decoded.color_space());
        scaled.set_color_primaries(decoded.color_primaries());
        scaled.set_color_transfer_characteristic(decoded.color_transfer_characteristic());
        venc.send_frame(&scaled).map_err(err("encode video"))?;
        write_encoded(venc, enc_tb, out_index, out_tb, octx)?;
    }
    Ok(())
}

/// Planar YUV the decoders here produce: 8- or 10-bit, 4:2:0, 4:2:2 or 4:4:4.
fn deep(format: Pixel) -> Option<bool> {
    match format {
        Pixel::YUV420P | Pixel::YUV422P | Pixel::YUV444P | Pixel::YUVJ420P | Pixel::YUVJ422P | Pixel::YUVJ444P => Some(false),
        Pixel::YUV420P10LE | Pixel::YUV422P10LE | Pixel::YUV444P10LE => Some(true),
        _ => None,
    }
}

/// `src` as 8-bit 4:2:0 at `w` x `h`, each plane resized on its own through the SIMD resizer
/// the photo path uses, which also brings 4:2:2 and 4:4:4 chroma to 4:2:0. `NV12` output
/// interleaves the chroma planes.
fn scale_frame(src: &frame::Video, w: u32, h: u32, out_format: Pixel) -> Result<frame::Video, String> {
    let deep = deep(src.format()).ok_or_else(|| format!("unsupported pixel format {:?}", src.format()))?;
    let mut out = frame::Video::new(out_format, w, h);
    let (cw, ch) = (w.div_ceil(2), h.div_ceil(2));
    let mut chroma: Vec<image::GrayImage> = Vec::with_capacity(2);
    for plane in 0..3 {
        let (pw, ph) = (src.plane_width(plane), src.plane_height(plane));
        let (stride, data) = (src.stride(plane), src.data(plane));
        let mut packed = Vec::with_capacity(pw as usize * ph as usize);
        for row in data.chunks(stride).take(ph as usize) {
            if deep {
                // 10-bit samples round to 8 bits: the output is 8-bit H.264.
                packed.extend(row[..pw as usize * 2].chunks_exact(2).map(|s| ((u16::from_le_bytes([s[0], s[1]]) + 2) >> 2).min(255) as u8));
            } else {
                packed.extend_from_slice(&row[..pw as usize]);
            }
        }
        let img = image::GrayImage::from_raw(pw, ph, packed).ok_or("frame plane size")?;
        let (dw, dh) = if plane == 0 { (w, h) } else { (cw, ch) };
        let img = if (pw, ph) == (dw, dh) {
            img
        } else {
            crate::shared::image::resize_exact(&image::DynamicImage::ImageLuma8(img), dw, dh, image::imageops::FilterType::CatmullRom).into_luma8()
        };
        if plane == 0 || out_format == Pixel::YUV420P {
            let stride = out.stride(plane);
            for (dst, src) in out.data_mut(plane).chunks_mut(stride).zip(img.chunks(dw as usize)) {
                dst[..dw as usize].copy_from_slice(src);
            }
        } else {
            chroma.push(img);
        }
    }
    if let [u, v] = &chroma[..] {
        let stride = out.stride(1);
        for ((dst, u), v) in out.data_mut(1).chunks_mut(stride).zip(u.chunks(cw as usize)).zip(v.chunks(cw as usize)) {
            for (x, (&a, &b)) in u.iter().zip(v).enumerate() {
                dst[2 * x] = a;
                dst[2 * x + 1] = b;
            }
        }
    }
    Ok(out)
}

fn write_encoded(venc: &mut encoder::Video, in_tb: Rational, out_index: usize, out_tb: Rational, octx: &mut format::context::Output) -> Result<(), String> {
    let mut packet = Packet::empty();
    while venc.receive_packet(&mut packet).is_ok() {
        packet.set_stream(out_index);
        packet.rescale_ts(in_tb, out_tb);
        packet.write_interleaved(octx).map_err(err("write video"))?;
    }
    Ok(())
}

/// The rotation a phone records as stream side data rather than baking into the pixels.
fn display_matrix(stream: &format::stream::Stream) -> Option<Vec<u8>> {
    // SAFETY: reads the stream's own side-data array, copying the entry out.
    unsafe {
        let par = stream.parameters().as_ptr();
        let sd = ffmpeg::ffi::av_packet_side_data_get(
            (*par).coded_side_data,
            (*par).nb_coded_side_data,
            ffmpeg::ffi::AVPacketSideDataType::AV_PKT_DATA_DISPLAYMATRIX,
        );
        if sd.is_null() {
            return None;
        }
        Some(std::slice::from_raw_parts((*sd).data, (*sd).size).to_vec())
    }
}

fn set_display_matrix(stream: &mut format::stream::StreamMut, matrix: &[u8]) {
    // SAFETY: av_packet_side_data_new allocates `size` bytes owned by the codec parameters,
    // filled here before anything reads them.
    unsafe {
        let par = stream.parameters().as_mut_ptr();
        let sd = ffmpeg::ffi::av_packet_side_data_new(
            &mut (*par).coded_side_data,
            &mut (*par).nb_coded_side_data,
            ffmpeg::ffi::AVPacketSideDataType::AV_PKT_DATA_DISPLAYMATRIX,
            matrix.len(),
            0,
        );
        if !sd.is_null() {
            std::ptr::copy_nonoverlapping(matrix.as_ptr(), (*sd).data, matrix.len());
        }
    }
}

enum Audio {
    Copy { index: usize, tb: Rational, out: usize },
    Encode(Box<AudioTranscode>),
}

impl Audio {
    fn index(&self) -> usize {
        match self {
            Audio::Copy { index, .. } => *index,
            Audio::Encode(t) => t.index,
        }
    }

    fn encoder(octx: &mut format::context::Output, index: usize, tb: Rational, params: codec::Parameters, bit_rate: usize, global_header: bool) -> Result<Self, String> {
        let decoder = codec::context::Context::from_parameters(params).map_err(err("audio decoder"))?.decoder().audio().map_err(err("audio decoder"))?;
        let codec = encoder::find(codec::Id::AAC).ok_or("no AAC encoder")?;
        let mut enc = codec::context::Context::new_with_codec(codec).encoder().audio().map_err(err("audio encoder"))?;
        let layout = ffmpeg::ChannelLayout::STEREO;
        enc.set_rate(AUDIO_RATE);
        enc.set_channel_layout(layout);
        enc.set_format(format::Sample::F32(format::sample::Type::Planar));
        enc.set_bit_rate(bit_rate);
        enc.set_time_base(Rational(1, AUDIO_RATE));
        if global_header {
            enc.set_flags(codec::Flags::GLOBAL_HEADER);
        }
        let enc = enc.open_as(codec).map_err(err("open audio encoder"))?;
        let out = {
            let mut ost = octx.add_stream(codec).map_err(err("audio stream"))?;
            ost.set_parameters(&enc);
            ost.index()
        };
        let frame_size = (enc.frame_size() as usize).max(1024);
        Ok(Audio::Encode(Box::new(AudioTranscode {
            index,
            in_tb: tb,
            out,
            decoder,
            enc,
            resampler: None,
            fifo: [Vec::new(), Vec::new()],
            frame_size,
            next_pts: 0,
        })))
    }
}

/// Decode, resample to 48 kHz stereo float, and cut into the encoder's frame size.
struct AudioTranscode {
    index: usize,
    in_tb: Rational,
    out: usize,
    decoder: ffmpeg::decoder::Audio,
    enc: encoder::Audio,
    resampler: Option<software::resampling::Context>,
    fifo: [Vec<f32>; 2],
    frame_size: usize,
    next_pts: i64,
}

impl AudioTranscode {
    fn packet(&mut self, packet: &Packet, octx: &mut format::context::Output) -> Result<(), String> {
        let _ = self.in_tb;
        self.decoder.send_packet(packet).map_err(err("decode audio"))?;
        self.drain(octx, false)
    }

    fn finish(&mut self, octx: &mut format::context::Output) -> Result<(), String> {
        self.decoder.send_eof().map_err(err("decode audio"))?;
        self.drain(octx, true)?;
        self.enc.send_eof().map_err(err("encode audio"))?;
        self.write(octx)
    }

    fn drain(&mut self, octx: &mut format::context::Output, last: bool) -> Result<(), String> {
        let mut decoded = frame::Audio::empty();
        while self.decoder.receive_frame(&mut decoded).is_ok() {
            if self.resampler.is_none() {
                self.resampler = Some(
                    software::resampling::Context::get(
                        decoded.format(),
                        // Some files leave the layout unset; take the default for the count.
                        Some(decoded.channel_layout()).filter(|l| !l.is_empty()).unwrap_or_else(|| ffmpeg::ChannelLayout::default(i32::from(decoded.channels()))),
                        decoded.rate(),
                        format::Sample::F32(format::sample::Type::Planar),
                        ffmpeg::ChannelLayout::STEREO,
                        AUDIO_RATE as u32,
                    )
                    .map_err(err("resampler"))?,
                );
            }
            let mut out = frame::Audio::empty();
            if let Some(r) = self.resampler.as_mut() {
                r.run(&decoded, &mut out).map_err(err("resample"))?;
            }
            self.push(&out);
        }
        if last {
            if let Some(r) = self.resampler.as_mut() {
                let mut out = frame::Audio::empty();
                if r.flush(&mut out).is_ok() && out.samples() > 0 {
                    self.push(&out);
                }
            }
        }
        while self.fifo[0].len() >= self.frame_size || (last && !self.fifo[0].is_empty()) {
            let n = self.fifo[0].len().min(self.frame_size);
            let mut f = frame::Audio::new(format::Sample::F32(format::sample::Type::Planar), n, ffmpeg::ChannelLayout::STEREO);
            f.set_rate(AUDIO_RATE as u32);
            for (c, ch) in self.fifo.iter_mut().enumerate() {
                f.plane_mut::<f32>(c)[..n].copy_from_slice(&ch[..n]);
                ch.drain(..n);
            }
            f.set_pts(Some(self.next_pts));
            self.next_pts += n as i64;
            self.enc.send_frame(&f).map_err(err("encode audio"))?;
            self.write(octx)?;
        }
        Ok(())
    }

    fn push(&mut self, f: &frame::Audio) {
        let n = f.samples();
        for (c, ch) in self.fifo.iter_mut().enumerate() {
            ch.extend_from_slice(&f.plane::<f32>(c)[..n]);
        }
    }

    fn write(&mut self, octx: &mut format::context::Output) -> Result<(), String> {
        let out_tb = octx.stream(self.out).ok_or("audio stream")?.time_base();
        let mut packet = Packet::empty();
        while self.enc.receive_packet(&mut packet).is_ok() {
            packet.set_stream(self.out);
            packet.rescale_ts(Rational(1, AUDIO_RATE), out_tb);
            packet.write_interleaved(octx).map_err(err("write audio"))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output_fits_the_box_keeps_aspect_and_even_sides() {
        let hd = Quality::Balanced.bounds();
        assert_eq!(output_size(1920, 1080, hd), (1280, 720));
        assert_eq!(output_size(1080, 1920, hd), (720, 1280));
        assert_eq!(output_size(640, 360, hd), (640, 360));
        assert_eq!(output_size(1281, 721, hd), (1278, 720));
        assert_eq!(output_size(1080, 1080, hd), (720, 720));
        assert_eq!(output_size(3, 3, hd), (2, 2));
        assert_eq!(output_size(1080, 1920, Quality::Small.bounds()), (540, 960));
    }

    #[test]
    fn the_bitrate_follows_the_source_under_the_ceiling() {
        let px = |w: u32, h: u32| f64::from(w * h);
        // A lean 720p30 source keeps the preset's share of its own rate.
        let lean = video_bit_rate(Quality::Balanced, 1_000_000.0, (px(1280, 720), 30.0), (px(1280, 720), 30.0));
        assert!((lean - 700_000.0).abs() < 1.0);
        // A heavy 1080p60 source stops at the ceiling for the box it lands in.
        let heavy = video_bit_rate(Quality::Balanced, 20_000_000.0, (px(1920, 1080), 60.0), (px(1280, 720), 30.0));
        assert!((heavy - 1_500_000.0).abs() < 1.0);
        // Unknown source rate: the ceiling, scaled to the frame.
        let unknown = video_bit_rate(Quality::Small, 0.0, (px(480, 270), 30.0), (px(480, 270), 30.0));
        assert!((unknown - 225_000.0).abs() < 1.0);
        // Never below the floor.
        let starved = video_bit_rate(Quality::Small, 10_000.0, (px(640, 360), 30.0), (px(640, 360), 30.0));
        assert!((starved - px(640, 360) * 30.0 * MIN_BITS_PER_PIXEL).abs() < 1.0);
        // Each preset gives less than the one above it.
        let at = |q| video_bit_rate(q, 3_000_000.0, (px(1920, 1080), 30.0), (px(1920, 1080), 30.0));
        assert!(at(Quality::Small) < at(Quality::Balanced) && at(Quality::Balanced) < at(Quality::High));
    }

    struct Probe {
        dims: (u32, u32),
        fps: f64,
        profile: i32,
        duration_s: f64,
        audio: Option<codec::Id>,
        rotated: bool,
    }

    fn probe(path: &Path) -> Probe {
        let ictx = format::input(&path).unwrap();
        let v = ictx.streams().best(media::Type::Video).unwrap();
        let dec = codec::context::Context::from_parameters(v.parameters()).unwrap().decoder().video().unwrap();
        Probe {
            dims: (dec.width(), dec.height()),
            fps: f64::from(v.avg_frame_rate()),
            // SAFETY: reads a plain field of the stream's own parameters.
            profile: unsafe { (*v.parameters().as_ptr()).profile },
            duration_s: ictx.duration() as f64 / 1e6,
            audio: ictx.streams().best(media::Type::Audio).map(|a| a.parameters().id()),
            rotated: display_matrix(&v).is_some(),
        }
    }

    /// Every file in VIDEO_FIXTURES compresses at each preset to a playable Main-profile MP4 of
    /// at most 30 fps that keeps its length, orientation and sound, or is left alone. Needs an
    /// encoder: a hardware one, or a test build of FFmpeg.
    #[test]
    #[ignore = "needs VIDEO_FIXTURES and an FFmpeg with an encoder"]
    fn fixtures_compress_and_keep_their_length_rotation_and_sound() {
        let dir = std::path::PathBuf::from(std::env::var("VIDEO_FIXTURES").unwrap());
        let out_dir = tempfile::tempdir().unwrap();
        let mut paths: Vec<_> = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.path()).collect();
        paths.sort();
        for q in [Quality::Small, Quality::Balanced, Quality::High] {
        for p in &paths {
            let src = probe(p);
            let out = out_dir.path().join(format!("{q:?}-{}.mp4", p.file_stem().unwrap().to_string_lossy()));
            let t = std::time::Instant::now();
            let mut steps = Vec::new();
            let a = std::fs::metadata(p).unwrap().len();
            let Some(info) = compress(p, &out, q, &AtomicBool::new(false), |f| steps.push(f)).unwrap() else {
                println!("{q:?} {}: {} KB, left alone", p.display(), a / 1024);
                assert!(!out.exists(), "nothing written");
                continue;
            };
            let got = probe(&out);
            let b = std::fs::metadata(&out).unwrap().len();
            println!("{q:?} {}: {}x{}@{:.0} -> {}x{}@{:.0}, {} KB -> {} KB ({:.0}%), {:.0} ms", p.display(), src.dims.0, src.dims.1, src.fps, got.dims.0, got.dims.1, got.fps, a / 1024, b / 1024, b as f64 * 100.0 / a as f64, t.elapsed().as_secs_f64() * 1e3);
            assert_eq!(got.dims, output_size(src.dims.0, src.dims.1, q.bounds()));
            assert_eq!((info.width, info.height), got.dims);
            assert!(got.fps <= f64::from(MAX_FPS) + 0.5, "{} fps", got.fps);
            assert_eq!(got.profile, 77, "Main profile");
            assert!((got.duration_s - src.duration_s).abs() <= src.duration_s * 0.05 + 0.1, "{} s vs {} s", got.duration_s, src.duration_s);
            assert_eq!(got.audio.is_some(), src.audio.is_some(), "sound kept");
            assert!(got.audio.is_none_or(|id| id == codec::Id::AAC));
            assert_eq!(got.rotated, src.rotated, "orientation kept");
            assert!(steps.windows(2).all(|w| w[0] <= w[1]) && steps.last() == Some(&1.0), "progress runs to 1");
        }
        }
    }

    #[test]
    #[ignore = "needs VIDEO_FIXTURES and an FFmpeg with an encoder"]
    fn taking_a_video_back_stops_its_compression_midway() {
        let dir = std::path::PathBuf::from(std::env::var("VIDEO_FIXTURES").unwrap());
        let p = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.path()).next().unwrap();
        let out = tempfile::tempdir().unwrap();
        let flag = std::sync::Arc::new(AtomicBool::new(false));
        let mut reached = 0.0;
        let result = crate::shared::cancel::scoped(flag.clone(), || {
            compress(&p, &out.path().join("x.mp4"), Quality::Small, &AtomicBool::new(false), |f| {
                reached = f;
                flag.store(true, Ordering::Relaxed);
            })
        });
        assert!(result.is_err_and(|e| e.contains("cancelled")));
        assert!(reached < 0.5, "went on to {reached}");
    }

    #[test]
    #[ignore = "needs VIDEO_FIXTURES and an FFmpeg with an encoder"]
    fn a_cancelled_compression_stops_with_an_error() {
        let dir = std::path::PathBuf::from(std::env::var("VIDEO_FIXTURES").unwrap());
        let p = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.path()).next().unwrap();
        let out = tempfile::tempdir().unwrap();
        let cancel = AtomicBool::new(true);
        assert!(compress(&p, &out.path().join("x.mp4"), Quality::Small, &cancel, |_| {}).is_err());
    }
}
