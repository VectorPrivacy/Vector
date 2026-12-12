//! AVIF sequences (animated AVIF): the track's sample table read here, the samples decoded by
//! rav1d a frame at a time, its alpha track alongside. No FFmpeg involved.

use crate::av1;
use crate::heif::{Boxes, Cur};

/// A sample table can claim any number of samples.
const MAX_SAMPLES: usize = 1 << 17;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sample {
    pub offset: u64,
    pub len: u32,
    /// Its time on screen in ms.
    pub ms: u32,
}

#[derive(Debug, Default)]
pub struct Track {
    id: u32,
    handler: [u8; 4],
    /// The track this one is the alpha of (`tref/auxl`).
    aux_of: Option<u32>,
    pub size: (u32, u32),
    pub samples: Vec<Sample>,
    alpha: bool,
}

fn child<'a>(body: &'a [u8], kind: &[u8; 4]) -> Option<&'a [u8]> {
    Boxes(body).find(|(k, _)| k == kind).map(|(_, b)| b)
}

fn track(trak: &[u8]) -> Option<Track> {
    let mut t = Track::default();
    let mut c = Cur(child(trak, b"tkhd")?);
    let v = c.full()?;
    c.take(if v == 1 { 16 } else { 8 })?;
    t.id = c.u32()?;
    if let Some(tref) = child(trak, b"tref") {
        t.aux_of = Boxes(tref).find(|(k, _)| k == b"auxl").and_then(|(_, b)| Cur(b).u32());
    }
    let mdia = child(trak, b"mdia")?;
    let mut c = Cur(child(mdia, b"mdhd")?);
    let v = c.full()?;
    c.take(if v == 1 { 16 } else { 8 })?;
    let scale = c.u32()?;
    if scale == 0 {
        return None;
    }
    let mut c = Cur(child(mdia, b"hdlr")?);
    c.full()?;
    c.take(4)?;
    t.handler = c.take(4)?.try_into().ok()?;
    let stbl = child(child(mdia, b"minf")?, b"stbl")?;

    let mut c = Cur(child(stbl, b"stsd")?);
    c.full()?;
    c.u32()?;
    let (kind, entry) = Boxes(c.0).next()?;
    if &kind != b"av01" {
        return None;
    }
    let mut e = Cur(entry);
    e.take(6 + 2 + 16)?;
    t.size = (u32::from(e.u16()?), u32::from(e.u16()?));
    e.take(50)?;
    t.alpha = Boxes(e.0).any(|(k, b)| {
        &k == b"auxi" && {
            let mut c = Cur(b);
            c.full().is_some() && c.0.starts_with(b"urn:mpeg:mpegB:cicp:systems:auxiliary:alpha")
        }
    });

    let mut c = Cur(child(stbl, b"stsz")?);
    c.full()?;
    let fixed = c.u32()?;
    let count = c.u32()? as usize;
    if count == 0 || count > MAX_SAMPLES {
        return None;
    }
    let sizes: Vec<u32> = if fixed != 0 { vec![fixed; count] } else { (0..count).map(|_| c.u32()).collect::<Option<_>>()? };

    let mut c = Cur(child(stbl, b"stts")?);
    c.full()?;
    let mut deltas = Vec::with_capacity(count);
    for _ in 0..c.u32()? {
        let (n, d) = (c.u32()? as usize, c.u32()?);
        let ms = (u64::from(d) * 1000 / u64::from(scale)).min(u64::from(u32::MAX)) as u32;
        deltas.extend(std::iter::repeat_n(ms, n.min(count - deltas.len())));
        if deltas.len() == count {
            break;
        }
    }
    deltas.resize(count, deltas.last().copied().unwrap_or(100));

    let chunks: Vec<u64> = if let Some(b) = child(stbl, b"stco") {
        let mut c = Cur(b);
        c.full()?;
        let n = (c.u32()? as usize).min(MAX_SAMPLES);
        (0..n).map(|_| c.u32().map(u64::from)).collect::<Option<_>>()?
    } else {
        let mut c = Cur(child(stbl, b"co64")?);
        c.full()?;
        let n = (c.u32()? as usize).min(MAX_SAMPLES);
        (0..n).map(|_| c.u64()).collect::<Option<_>>()?
    };
    let mut c = Cur(child(stbl, b"stsc")?);
    c.full()?;
    let runs = (0..(c.u32()? as usize).min(MAX_SAMPLES))
        .map(|_| Some((c.u32()? as usize, c.u32()? as usize, c.u32()?)))
        .collect::<Option<Vec<_>>>()?;

    let mut samples = Vec::with_capacity(count);
    for (r, &(first, per, _)) in runs.iter().enumerate() {
        let last = runs.get(r + 1).map_or(chunks.len(), |n| n.0.saturating_sub(1));
        for chunk in first.saturating_sub(1)..last.min(chunks.len()) {
            let mut at = chunks[chunk];
            for _ in 0..per {
                let Some(&len) = sizes.get(samples.len()) else { break };
                samples.push(Sample { offset: at, len, ms: deltas[samples.len()] });
                at = at.checked_add(u64::from(len))?;
            }
        }
    }
    (samples.len() == count).then_some(())?;
    t.samples = samples;
    Some(t)
}

/// The colour track to show, and the alpha track that goes with it.
pub fn tracks(file: &[u8]) -> Option<(Track, Option<Track>)> {
    if !crate::heif::is_avif(file) {
        return None;
    }
    let moov = Boxes(file).find(|(k, _)| k == b"moov")?.1;
    let mut all: Vec<Track> = Boxes(moov).filter(|(k, _)| k == b"trak").filter_map(|(_, b)| track(b)).collect();
    let colour = all
        .iter()
        .enumerate()
        .filter(|(_, t)| !t.alpha && t.aux_of.is_none() && &t.handler != b"auxv")
        .max_by_key(|(_, t)| t.samples.len())?
        .0;
    let colour = all.swap_remove(colour);
    let alpha = all
        .into_iter()
        .find(|t| t.aux_of == Some(colour.id) && (t.alpha || &t.handler == b"auxv") && t.samples.len() == colour.samples.len());
    Some((colour, alpha))
}

/// Whether the file is an AVIF that carries a sequence.
pub fn sniff(file: &[u8]) -> bool {
    crate::heif::is_avif(file) && Boxes(file).any(|(k, _)| &k == b"moov")
}

/// One decoded frame: colour, and alpha where the file has it.
struct Shown {
    colour: av1::Picture,
    alpha: Option<av1::Picture>,
}

/// An AVIF sequence a frame at a time.
pub struct Sequence<B> {
    bytes: B,
    colour: Track,
    alpha: Option<Track>,
    dc: av1::Decoder,
    da: Option<av1::Decoder>,
    next: usize,
    shown: Option<Shown>,
    /// The first frame, decoded by `open` to learn the size, not yet handed out.
    primed: Option<u32>,
    size: (u32, u32),
}

fn slice(bytes: &[u8], s: Sample) -> Option<&[u8]> {
    let start = usize::try_from(s.offset).ok()?;
    bytes.get(start..start.checked_add(s.len as usize)?)
}

/// A frame's sample out of `dec`: one temporal unit gives one picture.
fn decode(dec: &mut av1::Decoder, data: &[u8]) -> Option<av1::Picture> {
    dec.send(data)?;
    loop {
        match dec.picture() {
            Ok(Some(p)) => return Some(p),
            Ok(None) if dec.waiting() => continue,
            Ok(None) => return dec.drain(),
            Err(()) => return None,
        }
    }
}

impl<B: AsRef<[u8]>> Sequence<B> {
    /// The sequence, its size and its frame count.
    pub fn open(bytes: B) -> Option<(Sequence<B>, u32, u32, usize)> {
        let (colour, alpha) = tracks(bytes.as_ref())?;
        let count = colour.samples.len();
        if count < 2 {
            return None;
        }
        // Pictures leave one at a time, as soon as their unit is in.
        let dc = av1::Decoder::new(2, 1)?;
        let da = match &alpha {
            Some(_) => Some(av1::Decoder::new(1, 1)?),
            None => None,
        };
        let mut seq = Sequence { bytes, colour, alpha, dc, da, next: 0, shown: None, primed: None, size: (0, 0) };
        // The sample entry's size may be absent or wrong; the first frame says what it is.
        seq.primed = Some(seq.step()?);
        let s = seq.shown.as_ref()?;
        seq.size = (s.colour.width() as u32, s.colour.height() as u32);
        if seq.size.0 == 0 || seq.size.1 == 0 || u64::from(seq.size.0) * u64::from(seq.size.1) > 64 << 20 {
            return None;
        }
        let (w, h) = seq.size;
        Some((seq, w, h, count))
    }

    /// Decodes the next frame; None at the end or at one that won't decode.
    fn step(&mut self) -> Option<u32> {
        let i = self.next;
        let s = *self.colour.samples.get(i)?;
        let bytes = self.bytes.as_ref();
        let colour = decode(&mut self.dc, slice(bytes, s)?)?;
        let alpha = match (&self.alpha, &mut self.da) {
            (Some(a), Some(d)) => decode(d, slice(bytes, a.samples[i])?),
            _ => None,
        };
        self.next += 1;
        self.shown = Some(Shown { colour, alpha });
        Some(s.ms)
    }

    /// The next frame's time on screen in ms; None at the end.
    pub fn advance(&mut self) -> Option<u32> {
        self.primed.take().or_else(|| self.step())
    }

    /// The frame `advance` reached as straight BGRA, at its own size or `to`.
    pub fn take(&mut self, to: Option<(u32, u32)>) -> image::RgbaImage {
        let (w, h) = to.unwrap_or(self.size);
        let (w, h) = (w.max(1), h.max(1));
        let mut out = vec![0u8; w as usize * h as usize * 4];
        if let Some(s) = &self.shown {
            to_bgra(&s.colour, s.alpha.as_ref(), w as usize, h as usize, &mut out);
        }
        image::RgbaImage::from_raw(w, h, out).unwrap_or_else(|| image::RgbaImage::new(w, h))
    }
}

/// `colour` (with `alpha`) as straight BGRA scaled to `w`×`h`.
fn to_bgra(colour: &av1::Picture, alpha: Option<&av1::Picture>, w: usize, h: usize, out: &mut [u8]) {
    let Some(y) = colour.yuv() else { return };
    crate::yuv::convert(&y, w, h, 0, out);
    let Some(a) = alpha.and_then(av1::Picture::yuv) else { return };
    let mut plane = vec![0u8; w * h * 4];
    let a = crate::yuv::Yuv { full_range: true, bt709: false, ..a };
    crate::yuv::convert(&a, w, h, 0, &mut plane);
    for (o, a) in out.chunks_exact_mut(4).zip(plane.chunks_exact(4)) {
        o[3] = a[1];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> Vec<u8> {
        std::fs::read(format!("{}/reference/media/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap()
    }

    #[test]
    fn an_animated_avif_plays_every_frame_with_its_alpha() {
        let bytes = fixture("anim.avif");
        assert!(sniff(&bytes) && !sniff(&fixture("photo.avif")));
        let (mut seq, w, h, n) = Sequence::open(bytes).unwrap();
        assert_eq!((w, h, n), (64, 64, 6));
        let colours = [[0, 0, 255], [0, 255, 0], [255, 0, 0], [0, 255, 255], [255, 255, 0], [255, 0, 255]];
        let near = |a: &[u8], b: &[u8]| a.iter().zip(b).all(|(a, b)| a.abs_diff(*b) <= 8);
        for (i, ms) in [40, 80, 120, 40, 80, 120].into_iter().enumerate() {
            assert_eq!(seq.advance(), Some(ms), "frame {i}");
            let f = seq.take(None);
            let at = |x: u32, y: u32| f.get_pixel(x, y).0;
            assert!(near(&at(16 + i as u32 * 6, 24)[..3], &colours[i]) && at(16 + i as u32 * 6, 24)[3] > 247, "frame {i}: {:?}", at(16 + i as u32 * 6, 24));
            assert!(at(60, 4)[3] < 8, "frame {i} corner {:?}", at(60, 4));
            assert!(at(30, 60)[3].abs_diff(128) <= 4, "frame {i} strip {:?}", at(30, 60));
        }
        assert_eq!(seq.advance(), None);
        let half = {
            let (mut s, ..) = Sequence::open(fixture("anim.avif")).unwrap();
            s.advance();
            s.take(Some((32, 32)))
        };
        assert_eq!(half.dimensions(), (32, 32));
    }

    #[test]
    fn an_animated_avif_decodes_as_an_animation() {
        let (img, w, h) = crate::media::decode(&fixture("anim.avif"), "avif", (512, 512)).unwrap();
        assert_eq!((w, h, img.frame_count()), (64, 64, 6));
        let (still, ..) = crate::media::decode_as(&fixture("anim.avif"), "avif", (512, 512), true).unwrap();
        assert_eq!(still.frame_count(), 1);
    }
}
