//! Voice messages as Ogg Opus: fullband mono, VBR, so silence is nearly free and speech gets the room.

pub const RATE: u32 = 48000;
const KBPS: i32 = 40;
const FRAME: usize = 960;

pub fn encode(samples: &[i16]) -> Result<Vec<u8>, String> {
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
    Ok(crate::ogg_opus::mux(&packets, RATE, FRAME, pre_skip, samples.len()))
}


#[cfg(test)]
mod tests {
    use super::*;

    fn speechlike(secs: usize) -> Vec<i16> {
        (0..RATE as usize * secs)
            .map(|i| {
                let t = i as f32 / RATE as f32;
                let env = (t * 3.0).sin().abs();
                ((220.0 * 6.283 * t).sin() * 0.5 + (1800.0 * 6.283 * t).sin() * 0.2) as f32 * env * 12000.0
            })
            .map(|v| v as i16)
            .collect()
    }

    #[test]
    fn a_recording_round_trips_through_ogg_opus_at_its_length() {
        use symphonia::core::formats::FormatOptions;
        use symphonia::core::io::MediaSourceStream;
        use symphonia::core::meta::MetadataOptions;
        use symphonia::core::codecs::DecoderOptions;
        let samples = speechlike(3);
        let file = encode(&samples).unwrap();
        assert!(file.len() < samples.len() * 2 / 8, "{} bytes", file.len());
        let ms = crate::ogg_opus::duration_ms(&file[..64], &file[file.len().saturating_sub(65_536)..]).unwrap();
        assert_eq!(ms, 3000);

        let mut format = symphonia::default::get_probe()
            .format(
                &symphonia::core::probe::Hint::new(),
                MediaSourceStream::new(Box::new(std::io::Cursor::new(file)), Default::default()),
                &FormatOptions::default(),
                &MetadataOptions::default(),
            )
            .unwrap()
            .format;
        let params = format.tracks()[0].codec_params.clone();
        let mut decoder = crate::audio_codecs::codecs().make(&params, &DecoderOptions::default()).unwrap();
        let skip = params.delay.unwrap_or(0) as usize;
        let mut out: Vec<f32> = Vec::new();
        while let Ok(packet) = format.next_packet() {
            let buf = decoder.decode(&packet).unwrap();
            let mut tmp = symphonia::core::audio::SampleBuffer::<f32>::new(buf.capacity() as u64, *buf.spec());
            tmp.copy_interleaved_ref(buf);
            out.extend_from_slice(tmp.samples());
        }
        let out = &out[skip.min(out.len())..];
        assert!(out.len() >= samples.len(), "{} < {}", out.len(), samples.len());
        let (mut dot, mut a, mut b) = (0f64, 0f64, 0f64);
        for (x, y) in samples.iter().zip(out) {
            let x = *x as f64 / 32768.0;
            dot += x * *y as f64;
            a += x * x;
            b += (*y as f64).powi(2);
        }
        assert!(dot / (a.sqrt() * b.sqrt()) > 0.95, "correlation {}", dot / (a.sqrt() * b.sqrt()));
    }
}
