//! The codecs Vector decodes audio files with: symphonia's, plus Opus through libopus (as calls
//! use), which symphonia demuxes from Ogg but cannot decode.

use std::sync::{LazyLock, Mutex};

use symphonia::core::audio::{AsAudioBufferRef, AudioBuffer, AudioBufferRef, Channels, Signal, SignalSpec};
use symphonia::core::codecs::{
    CodecDescriptor, CodecParameters, CodecRegistry, Decoder, DecoderOptions, FinalizeResult, CODEC_TYPE_OPUS,
};
use symphonia::core::errors::{decode_error, unsupported_error, Result};
use symphonia::core::formats::Packet;
use symphonia::core::support_codec;

static REGISTRY: LazyLock<CodecRegistry> = LazyLock::new(|| {
    let mut registry = CodecRegistry::new();
    symphonia::default::register_enabled_codecs(&mut registry);
    registry.register_all::<OpusDecoder>();
    registry
});

/// symphonia's codecs and Opus: every audio file decode goes through this, not `symphonia::default::get_codecs()`.
pub fn codecs() -> &'static CodecRegistry {
    &REGISTRY
}

/// 120 ms at 48 kHz: the longest an Opus packet decodes to.
const MAX_FRAME: usize = 5760;

/// The linear gain an OpusHead asks for, stored as Q7.8 decibels.
fn output_gain(head: Option<&[u8]>) -> f32 {
    match head {
        Some(h) if h.len() >= 19 && h.starts_with(b"OpusHead") => {
            10f32.powf(f32::from(i16::from_le_bytes([h[16], h[17]])) / (20.0 * 256.0))
        }
        _ => 1.0,
    }
}

struct OpusDecoder {
    params: CodecParameters,
    // libopus's decoder is Send but not Sync; symphonia's trait asks for both.
    decoder: Mutex<opus::Decoder>,
    channels: usize,
    /// The header's output gain, which RFC 7845 has every player apply.
    gain: f32,
    interleaved: Vec<f32>,
    buf: AudioBuffer<f32>,
}

impl Decoder for OpusDecoder {
    fn try_new(params: &CodecParameters, _options: &DecoderOptions) -> Result<Self> {
        let layout = params.channels.unwrap_or(Channels::FRONT_LEFT);
        let channels = layout.count();
        let mode = match channels {
            1 => opus::Channels::Mono,
            2 => opus::Channels::Stereo,
            _ => return unsupported_error("opus: more than two channels"),
        };
        let Ok(decoder) = opus::Decoder::new(48_000, mode) else {
            return unsupported_error("opus: decoder unavailable");
        };
        Ok(Self {
            params: params.clone(),
            decoder: Mutex::new(decoder),
            channels,
            gain: output_gain(params.extra_data.as_deref()),
            interleaved: vec![0.0; MAX_FRAME * channels],
            buf: AudioBuffer::new(MAX_FRAME as u64, SignalSpec::new(48_000, layout)),
        })
    }

    fn supported_codecs() -> &'static [CodecDescriptor] {
        &[support_codec!(CODEC_TYPE_OPUS, "opus", "Opus")]
    }

    fn reset(&mut self) {
        if let Ok(decoder) = self.decoder.get_mut() {
            let _ = decoder.reset_state();
        }
    }

    fn codec_params(&self) -> &CodecParameters {
        &self.params
    }

    fn decode(&mut self, packet: &Packet) -> Result<AudioBufferRef<'_>> {
        self.buf.clear();
        let decoded = match self.decoder.get_mut() {
            Ok(decoder) => decoder.decode_float(&packet.data, &mut self.interleaved, false),
            Err(_) => return decode_error("opus: decoder poisoned"),
        };
        let Ok(frames) = decoded else {
            return decode_error("opus: undecodable packet");
        };
        self.buf.render_reserved(Some(frames));
        for ch in 0..self.channels {
            for (i, sample) in self.buf.chan_mut(ch).iter_mut().enumerate() {
                *sample = self.interleaved[i * self.channels + ch] * self.gain;
            }
        }
        Ok(self.buf.as_audio_buffer_ref())
    }

    fn finalize(&mut self) -> FinalizeResult {
        FinalizeResult::default()
    }

    fn last_decoded(&self) -> AudioBufferRef<'_> {
        self.buf.as_audio_buffer_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio_engine::{probe_duration, AudioInput};
    use symphonia::core::io::MediaSourceStream;

    #[test]
    fn a_stereo_opus_file_keeps_its_sides_and_length() {
        // A second of stereo Ogg Opus: a tone on the left, nothing on the right.
        let bytes = include_bytes!("../../src/testdata/stereo-tone.opus");
        let stream = MediaSourceStream::new(Box::new(std::io::Cursor::new(&bytes[..])), Default::default());
        let mut format = symphonia::default::get_probe()
            .format(&Default::default(), stream, &Default::default(), &Default::default())
            .unwrap()
            .format;
        let mut decoder = codecs().make(&format.tracks()[0].codec_params, &Default::default()).unwrap();
        let (mut left, mut right, mut frames) = (0f32, 0f32, 0);
        while let Ok(packet) = format.next_packet() {
            let AudioBufferRef::F32(buf) = decoder.decode(&packet).unwrap() else { panic!("not f32") };
            assert_eq!(buf.spec().channels.count(), 2);
            left = buf.chan(0).iter().fold(left, |m, s| m.max(s.abs()));
            right = buf.chan(1).iter().fold(right, |m, s| m.max(s.abs()));
            frames += buf.frames();
        }
        assert!(left > 0.2 && right < 0.01, "left {left}, right {right}");
        assert!(frames >= 48_000, "{frames}");

        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../src/testdata/stereo-tone.opus");
        assert_eq!(probe_duration(&AudioInput::File(path)).unwrap(), 1000);
    }

    #[test]
    fn the_header_gain_is_read_as_q8_decibels() {
        let mut head = *b"OpusHead\x01\x02\x38\x01\x80\xbb\0\0\0\0\0";
        assert_eq!(output_gain(Some(&head)), 1.0);
        head[16..18].copy_from_slice(&(-6i16 * 256).to_le_bytes());
        assert!((output_gain(Some(&head)) - 0.501).abs() < 0.001);
        assert_eq!(output_gain(None), 1.0);
    }
}
