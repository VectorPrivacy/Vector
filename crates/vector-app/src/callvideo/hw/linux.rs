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
use crate::capture::replay::ff_enc::{Context, Encoder, Frame, Packet, Ref, devices};

pub const ENCODERS: Option<HardwareEncoders> = Some(HardwareEncoders { open, align: 2 });

fn open(_: VideoKind, size: (usize, usize), kbps: u32, fps: u32) -> Option<Box<dyn Hardware>> {
    Some(Box::new(Encoder::new(size, kbps, fps, None)?))
}

impl Hardware for Encoder {
    fn set_rate(&mut self, kbps: u32, fps: u32) -> bool {
        Encoder::set_rate(self, super::shared_out(kbps, self.fps(), fps), kbps)
    }

    fn push(&mut self, pic: &[u8], ts_us: u64, key: bool) -> Result<bool, ()> {
        Encoder::push(self, pic, ts_us, key).map(|()| true).ok_or(())
    }

    fn pull(&mut self, out: &mut Vec<u8>) -> Result<Option<Coded>, ()> {
        Ok(Encoder::pull(self).ok_or(())?.map(|got| {
            if got.au.starts_with(&[0, 0, 1]) {
                out.push(0);
            }
            out.extend_from_slice(&got.au);
            Coded { ts_us: got.ts_us, key: got.key }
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

// SAFETY: FFmpeg's contexts may move between threads; `&mut self` keeps them to one at a time.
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
