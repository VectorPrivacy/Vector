//! The independent decoder and the test pictures.

use jxl::api::{
    Event, JxlColorType, JxlDataFormat, JxlDecoder, JxlDecoderOptions, JxlOutputBuffer,
    JxlPixelFormat,
};
use vector_jxl::Layout;

pub fn decode(file: &[u8], layout: Layout) -> (usize, usize, Vec<u8>) {
    let mut decoder = JxlDecoder::new(JxlDecoderOptions::default());
    let mut rest = file;
    assert!(decoder.process(&mut rest, None, None).expect("header") == Event::BasicInfo);
    let info = decoder.basic_info().expect("info");
    let ((w, h), extra) = (info.size, info.extra_channels.len());
    let (color_type, channels) = match layout {
        Layout::Rgb => (JxlColorType::Rgb, 3),
        Layout::Rgba => (JxlColorType::Rgba, 4),
    };
    assert_eq!(extra, channels - 3);
    decoder
        .set_pixel_format(JxlPixelFormat {
            color_type,
            color_data_format: Some(JxlDataFormat::U8 { bit_depth: 8 }),
            extra_channel_format: vec![None; extra],
        })
        .expect("format");
    assert!(
        decoder
            .process(&mut rest, None, None)
            .expect("frame header")
            == Event::FrameHeader
    );
    let mut pixels = vec![0u8; w * h * channels];
    {
        let mut rows = [JxlOutputBuffer::new(&mut pixels, h, w * channels)];
        let event = decoder
            .process(&mut rest, Some(&mut rows), None)
            .expect("frame");
        assert!(matches!(event, Event::FrameComplete { .. }));
    }
    (w, h, pixels)
}

pub struct Noise(pub u64);

impl Noise {
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

/// Pictures that reach different parts of the coder: noise, flat colour, ramps, long and short
/// runs, the extremes of the colour transform.
pub fn picture(kind: usize, w: usize, h: usize, channels: usize, noise: &mut Noise) -> Vec<u8> {
    let mut out = Vec::with_capacity(w * h * channels);
    let mut held = 0;
    for y in 0..h {
        for x in 0..w {
            for c in 0..channels {
                out.push(match kind {
                    0 => noise.next() as u8,
                    1 => 0,
                    2 => 200 + c as u8,
                    3 => (x + y * 2 + c * 7) as u8,
                    4 => {
                        if noise.next() % 40 == 0 {
                            held = noise.next() as u8;
                        }
                        held
                    }
                    5 => [0, 255][(noise.next() % 2) as usize],
                    _ => (128 + x % 5 + (noise.next() % 4) as usize) as u8,
                });
            }
        }
    }
    out
}
