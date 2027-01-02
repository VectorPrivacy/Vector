//! A clip's game audio to AAC-LC through AudioToolbox, at save.

use std::ffi::c_void;
use std::ptr;

use super::Aac;

#[repr(C)]
struct Asbd {
    sample_rate: f64,
    format_id: u32,
    format_flags: u32,
    bytes_per_packet: u32,
    frames_per_packet: u32,
    bytes_per_frame: u32,
    channels_per_frame: u32,
    bits_per_channel: u32,
    reserved: u32,
}

#[repr(C)]
struct AudioBuffer {
    channels: u32,
    size: u32,
    data: *mut c_void,
}

#[repr(C)]
struct AudioBufferList {
    count: u32,
    buffers: [AudioBuffer; 1],
}

#[repr(C)]
struct PacketDesc {
    start: i64,
    frames: u32,
    size: u32,
}

#[repr(C)]
struct PrimeInfo {
    leading: u32,
    trailing: u32,
}

type Converter = *mut c_void;
type Input = extern "C" fn(Converter, *mut u32, *mut AudioBufferList, *mut *mut PacketDesc, *mut c_void) -> i32;

#[link(name = "AudioToolbox", kind = "framework")]
unsafe extern "C" {
    fn AudioConverterNew(from: *const Asbd, to: *const Asbd, out: *mut Converter) -> i32;
    fn AudioConverterDispose(c: Converter) -> i32;
    fn AudioConverterSetProperty(c: Converter, id: u32, size: u32, data: *const c_void) -> i32;
    fn AudioConverterGetProperty(c: Converter, id: u32, size: *mut u32, data: *mut c_void) -> i32;
    fn AudioConverterFillComplexBuffer(c: Converter, input: Input, user: *mut c_void, packets: *mut u32, out: *mut AudioBufferList, descs: *mut PacketDesc) -> i32;
}

const LPCM: u32 = u32::from_be_bytes(*b"lpcm");
const AAC: u32 = u32::from_be_bytes(*b"aac "); // i18n-exempt: four-character code
const SIGNED_PACKED: u32 = 4 | 8;
const AAC_LC: u32 = 2;
const BIT_RATE: u32 = u32::from_be_bytes(*b"brat");
const PRIME_INFO: u32 = u32::from_be_bytes(*b"prim");

/// What the converter reads from: interleaved stereo, and how far it has read.
struct Feed<'a> {
    pcm: &'a [i16],
    at: usize,
}

extern "C" fn feed(_: Converter, packets: *mut u32, data: *mut AudioBufferList, _: *mut *mut PacketDesc, user: *mut c_void) -> i32 {
    // SAFETY: AudioToolbox passes back the `Feed` given to the fill call, alive for its length,
    // and buffers it owns for this callback.
    unsafe {
        let f = &mut *(user as *mut Feed);
        let left = (f.pcm.len() - f.at) / 2;
        let n = (*packets as usize).min(left);
        let b = &mut (*data).buffers[0];
        b.channels = 2;
        b.size = (n * 4) as u32;
        b.data = f.pcm[f.at..].as_ptr() as *mut c_void;
        f.at += n * 2;
        *packets = n as u32;
    }
    0
}

/// `pcm`, interleaved stereo at `rate`, as AAC-LC frames; None where AudioToolbox can't.
pub fn encode(pcm: &[i16], rate: u32, bps: u32) -> Option<Aac> {
    let from = Asbd {
        sample_rate: f64::from(rate),
        format_id: LPCM,
        format_flags: SIGNED_PACKED,
        bytes_per_packet: 4,
        frames_per_packet: 1,
        bytes_per_frame: 4,
        channels_per_frame: 2,
        bits_per_channel: 16,
        reserved: 0,
    };
    let to = Asbd {
        sample_rate: f64::from(rate),
        format_id: AAC,
        format_flags: AAC_LC,
        bytes_per_packet: 0,
        frames_per_packet: 1024,
        bytes_per_frame: 0,
        channels_per_frame: 2,
        bits_per_channel: 0,
        reserved: 0,
    };
    let mut conv: Converter = ptr::null_mut();
    // SAFETY: the converter is created and disposed here; every pointer outlives its call.
    unsafe {
        if AudioConverterNew(&from, &to, &mut conv) != 0 || conv.is_null() {
            return None;
        }
        AudioConverterSetProperty(conv, BIT_RATE, 4, &bps as *const u32 as *const c_void);
        let mut feed_state = Feed { pcm, at: 0 };
        let mut frames = Vec::with_capacity(pcm.len() / 2 / 1024 + 4);
        let mut buf = vec![0u8; 8192];
        loop {
            let mut packets = 1u32;
            let mut desc = PacketDesc { start: 0, frames: 0, size: 0 };
            let mut list = AudioBufferList { count: 1, buffers: [AudioBuffer { channels: 2, size: buf.len() as u32, data: buf.as_mut_ptr() as *mut c_void }] };
            let st = AudioConverterFillComplexBuffer(conv, feed, &mut feed_state as *mut Feed as *mut c_void, &mut packets, &mut list, &mut desc);
            if st != 0 || packets == 0 {
                break;
            }
            let len = (desc.size as usize).min(buf.len());
            frames.push(buf[..len].to_vec());
        }
        let mut prime = PrimeInfo { leading: 0, trailing: 0 };
        let mut size = std::mem::size_of::<PrimeInfo>() as u32;
        if AudioConverterGetProperty(conv, PRIME_INFO, &mut size, &mut prime as *mut PrimeInfo as *mut c_void) != 0 {
            prime.leading = 2112;
        }
        AudioConverterDispose(conv);
        (!frames.is_empty()).then_some(Aac { frames, priming: prime.leading })
    }
}
