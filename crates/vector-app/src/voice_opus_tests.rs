use vector_media::voice_opus::{encode, RATE};

struct Noise(u32);
impl Noise {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.0 >> 16) as f32 / 32768.0 - 1.0
    }
}

const SEC: usize = RATE as usize;

/// A voiced stretch of `ms` at `level` (rms), with a decay over its last `tail_ms`.
fn speech(out: &mut Vec<i16>, noise: &mut Noise, ms: usize, level: f32, tail_ms: usize) {
    let n = ms * SEC / 1000;
    let tail = tail_ms * SEC / 1000;
    for i in 0..n {
        let t = i as f32 / RATE as f32;
        let env = if i + tail > n { (-3.0 * (i + tail - n) as f32 / tail as f32).exp() } else { 1.0 };
        let v = (140.0 * 6.283 * t).sin() + 0.6 * (900.0 * 6.283 * t).sin() + 0.3 * (2600.0 * 6.283 * t).sin();
        out.push((v * level * 0.75 * env + noise.next() * 60.0) as i16);
    }
}

#[test]
fn a_recording_round_trips_through_ogg_opus_at_its_length() {
    use symphonia::core::codecs::DecoderOptions;
    use symphonia::core::formats::FormatOptions;
    use symphonia::core::io::MediaSourceStream;
    use symphonia::core::meta::MetadataOptions;
    let mut noise = Noise(7);
    let mut samples = Vec::new();
    speech(&mut samples, &mut noise, 3000, 3000.0, 100);
    let (file, ext) = encode(&samples).unwrap();
    assert_eq!(ext, "ogg");
    assert!(file.len() < samples.len() * 2 / 8, "{} bytes", file.len());
    let ms = vector_media::ogg_opus::duration_ms(&file[..64], &file[file.len().saturating_sub(65_536)..]).unwrap();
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
    let mut decoder = vector_media::audio_codecs::codecs().make(&params, &DecoderOptions::default()).unwrap();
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
    let corr = dot / (a.sqrt() * b.sqrt());
    assert!(corr > 0.95, "correlation {corr}");
}

#[test]
fn a_long_note_is_an_mp4_that_lays_out_to_stream_and_decodes_whole() {
    use symphonia::core::codecs::DecoderOptions;
    use symphonia::core::formats::FormatOptions;
    use symphonia::core::io::MediaSourceStream;
    use symphonia::core::meta::MetadataOptions;
    let mut noise = Noise(11);
    let mut samples = Vec::new();
    speech(&mut samples, &mut noise, 310_000, 2500.0, 100);
    let (file, ext) = encode(&samples).unwrap();
    assert_eq!(ext, "m4a");
    println!("MP4 {} bytes for 310 s", file.len());

    let mut laid = std::io::Cursor::new(Vec::new());
    let p = vector_core::streamable::prepare(&mut std::io::Cursor::new(&file[..]), &mut laid, b"").unwrap().expect("streamable");
    assert_eq!(p.duration_ms, Some(310_000));

    let mut hint = symphonia::core::probe::Hint::new();
    hint.with_extension("m4a");
    let mut format = symphonia::default::get_probe()
        .format(
            &hint,
            MediaSourceStream::new(Box::new(std::io::Cursor::new(laid.into_inner())), Default::default()),
            &FormatOptions::default(),
            &MetadataOptions::default(),
        )
        .unwrap()
        .format;
    let params = format.tracks()[0].codec_params.clone();
    let mut decoder = vector_media::audio_codecs::codecs().make(&params, &DecoderOptions::default()).unwrap();
    let mut frames = 0usize;
    while let Ok(packet) = format.next_packet() {
        let buf = decoder.decode(&packet).unwrap();
        frames += buf.frames();
    }
    let pre = params.delay.unwrap_or(0) as usize;
    assert!(frames >= samples.len() + pre, "{frames} frames for {}", samples.len());
}
