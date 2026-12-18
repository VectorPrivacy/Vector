//! Voice messages as Opus: fullband mono VBR, in Ogg, or in MP4 once long enough to stream.

pub const RATE: u32 = 48000;
const KBPS: i32 = 64;
const FRAME: usize = 960;

/// The file and its extension: Ogg, or MP4 once the note is long enough to stream.
#[cfg(not(target_family = "wasm"))]
pub fn encode(samples: &[i16]) -> Result<(Vec<u8>, &'static str), String> {
    let mut enc = opus::Encoder::new(RATE, opus::Channels::Mono, opus::Application::Audio)
        .map_err(|e| format!("opus encoder: {e}"))?;
    enc.set_bitrate(opus::Bitrate::Bits(KBPS * 1000)).map_err(|e| e.to_string())?;
    enc.set_vbr(true).map_err(|e| e.to_string())?;
    let pre_skip = enc.get_lookahead().map_err(|e| e.to_string())?.clamp(0, u16::MAX as i32) as u16;
    let mut packets = Vec::with_capacity(samples.len() / FRAME + 2);
    let mut buf = [0u8; 1500];
    let mut frame = [0i16; FRAME];
    // The lead-in flushes the encoder's delay, so the last real samples are not cut short.
    let tail = pre_skip as usize;
    let mut at = 0;
    while at < samples.len() + tail {
        let end = (at + FRAME).min(samples.len());
        frame.fill(0);
        if at < end {
            frame[..end - at].copy_from_slice(&samples[at..end]);
        }
        let n = enc.encode(&frame, &mut buf).map_err(|e| format!("opus encode: {e}"))?;
        packets.push(buf[..n].to_vec());
        at += FRAME;
    }
    Ok(pack(&packets, pre_skip, samples.len()))
}

/// Whether a note this long is laid out to stream, which needs the MP4 slot for the index.
pub fn streams(samples: usize) -> bool {
    samples as u64 * 1000 / RATE as u64 >= vector_core::streamable::THRESHOLD_MS
}

pub fn pack(packets: &[Vec<u8>], pre_skip: u16, samples: usize) -> (Vec<u8>, &'static str) {
    if streams(samples) {
        (crate::mp4_opus::mux(packets, RATE, FRAME, pre_skip, samples), "m4a")
    } else {
        (crate::ogg_opus::mux(packets, RATE, FRAME, pre_skip, samples), "ogg")
    }
}
