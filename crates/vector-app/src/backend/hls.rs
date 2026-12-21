//! An fMP4 HLS playlist read as one seekable MP4, so the ordinary streaming player plays it.
//!
//! Segment sizes are unknown until fetched, so each gets a fixed-size slot: the segment, then a
//! `free` box over the rest. A `sidx` built from the playlist's durations lets the demuxer seek
//! straight to a slot without reading the ones before it.

use std::sync::Mutex;

use vector_core::net::{HttpClient, Resp};

/// Room for one segment (10 s at 720p60 runs about 4 MB).
const SLOT: u64 = 12 << 20;
const PAD_CHUNK: u64 = 256 << 10;
/// Enough of the first segment to hold its first fragment header.
const PROBE: u64 = 64 << 10;
const MAX_SEGMENTS: usize = 20_000;

pub struct Hls {
    head: Vec<u8>,
    segments: Vec<String>,
    sizes: Mutex<Vec<Option<u64>>>,
    pub duration_ms: u64,
}

struct Playlist {
    init: String,
    /// Segment URLs and their seconds.
    segments: Vec<(String, f64)>,
}

/// Whether `url` names a playlist.
pub fn is_playlist(url: &str) -> bool {
    url.split(['?', '#']).next().is_some_and(|p| p.ends_with(".m3u8"))
}

fn join(base: &str, rel: &str) -> Result<String, String> {
    let url = reqwest::Url::parse(base).and_then(|b| b.join(rel)).map_err(|e| e.to_string())?;
    vector_core::net::validate_url_not_private(url.as_str()).map_err(str::to_string)?;
    if url.scheme() != "https" {
        return Err("HLS: not https".into()); // i18n-exempt: developer error
    }
    Ok(url.into())
}

/// The variant of a master playlist to play: the tallest up to 720 lines, else the shortest.
fn variant<'a>(master: &'a str) -> Option<&'a str> {
    let mut found: Vec<(u32, &'a str)> = Vec::new();
    let mut height = None;
    for line in master.lines().map(str::trim) {
        if let Some(attrs) = line.strip_prefix("#EXT-X-STREAM-INF:") { // i18n-exempt: HLS playlist tag
            let h = attrs.split("RESOLUTION=").nth(1).and_then(|r| r.split(',').next()).and_then(|r| r.split_once('x')).and_then(|(_, h)| h.parse().ok()); // i18n-exempt: HLS playlist tag
            height = Some(h.unwrap_or(0));
        } else if !line.is_empty() && !line.starts_with('#') && let Some(h) = height.take() {
            // Audio-only renditions have no resolution.
            if h > 0 {
                found.push((h, line));
            }
        }
    }
    found.sort_by_key(|(h, _)| *h);
    found.iter().rev().find(|(h, _)| *h <= 720).or(found.first()).map(|(_, u)| *u)
}

fn parse(base: &str, text: &str) -> Result<Playlist, String> {
    let (mut init, mut segments, mut secs) = (None, Vec::new(), None);
    for line in text.lines().map(str::trim) {
        if let Some(attrs) = line.strip_prefix("#EXT-X-MAP:") { // i18n-exempt: HLS playlist tag
            let uri = attrs.split("URI=\"").nth(1).and_then(|u| u.split('"').next()).ok_or("HLS: no init")?; // i18n-exempt: developer error
            if attrs.contains("BYTERANGE") {
                return Err("HLS: byte ranges".into()); // i18n-exempt: developer error
            }
            init = Some(join(base, uri)?);
        } else if line.starts_with("#EXT-X-BYTERANGE") || (line.starts_with("#EXT-X-KEY:") && !line.contains("METHOD=NONE")) { // i18n-exempt: HLS playlist tag
            return Err("HLS: byte ranges or encryption".into()); // i18n-exempt: developer error
        } else if let Some(d) = line.strip_prefix("#EXTINF:") {
            secs = d.split(',').next().and_then(|d| d.parse::<f64>().ok());
        } else if !line.is_empty() && !line.starts_with('#') {
            segments.push((join(base, line)?, secs.take().ok_or("HLS: segment with no duration")?)); // i18n-exempt: developer error
            if segments.len() > MAX_SEGMENTS {
                return Err("HLS: too long".into()); // i18n-exempt: developer error
            }
        }
    }
    // MPEG-TS playlists have no init segment and are not read.
    let init = init.ok_or("HLS: not fragmented MP4")?; // i18n-exempt: developer error
    if segments.is_empty() {
        return Err("HLS: empty".into()); // i18n-exempt: developer error
    }
    Ok(Playlist { init, segments })
}

/// The boxes directly inside `b`, as (type, body).
fn boxes(b: &[u8]) -> impl Iterator<Item = (&[u8], &[u8])> {
    let mut at = 0;
    std::iter::from_fn(move || {
        let head = b.get(at..at + 8)?;
        let mut size = u32::from_be_bytes(head[..4].try_into().ok()?) as u64;
        let mut skip = 8;
        if size == 1 {
            size = u64::from_be_bytes(b.get(at + 8..at + 16)?.try_into().ok()?);
            skip = 16;
        }
        if size < skip as u64 {
            return None;
        }
        // A box cut off by the end of what was read still gives what it has.
        let end = (at as u64).saturating_add(size).min(b.len() as u64) as usize;
        let body = b.get(at + skip..end)?;
        at = end;
        Some((&head[4..8], body))
    })
}

fn find<'a>(b: &'a [u8], path: &[&[u8; 4]]) -> Option<&'a [u8]> {
    path.iter().try_fold(b, |b, name| boxes(b).find(|(t, _)| *t == &name[..]).map(|(_, body)| body))
}

fn be32(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

/// Each track of the first fragment, with its decode time.
fn first_fragment(segment: &[u8]) -> Vec<(u32, u64)> {
    let Some(moof) = find(segment, &[b"moof"]) else { return Vec::new() };
    boxes(moof)
        .filter(|(t, _)| *t == b"traf")
        .filter_map(|(_, traf)| {
            let track = be32(find(traf, &[b"tfhd"])?, 4)?;
            let tfdt = find(traf, &[b"tfdt"])?;
            let time = match tfdt.first()? {
                0 => be32(tfdt, 4)? as u64,
                _ => u64::from_be_bytes(tfdt.get(4..12)?.try_into().ok()?),
            };
            Some((track, time))
        })
        .collect()
}

/// `track`'s ticks per second, from the init segment.
fn timescale(init: &[u8], track: u32) -> Option<u32> {
    let moov = find(init, &[b"moov"])?;
    boxes(moov).filter(|(t, _)| *t == b"trak").find_map(|(_, trak)| {
        let tkhd = find(trak, &[b"tkhd"])?;
        let id = be32(tkhd, if tkhd.first()? == &0 { 12 } else { 20 })?;
        let mdhd = find(trak, &[b"mdia", b"mdhd"])?;
        (id == track).then(|| be32(mdhd, if mdhd.first()? == &0 { 12 } else { 20 }))?
    })
}

/// The init segment's `ftyp` and `moov`, then an index of the slots per track: FFmpeg seeks a
/// track no `sidx` names by reading every fragment before the target.
fn head(init: &[u8], tracks: &[(u32, u32, u64)], secs: &[f64]) -> Vec<u8> {
    let size = 40 + secs.len() as u64 * 12;
    let mut out = Vec::with_capacity(init.len() + tracks.len() * size as usize);
    out.extend_from_slice(init);
    for (k, &(track, rate, start)) in tracks.iter().enumerate() {
        out.extend((size as u32).to_be_bytes());
        out.extend_from_slice(b"sidx");
        out.extend(0x0100_0000u32.to_be_bytes());
        out.extend(track.to_be_bytes());
        out.extend(rate.to_be_bytes());
        out.extend(start.to_be_bytes());
        // Each index counts from its own end; the slots start after the last one.
        out.extend(((tracks.len() - 1 - k) as u64 * size).to_be_bytes());
        out.extend(0u16.to_be_bytes());
        out.extend((secs.len() as u16).to_be_bytes());
        for s in secs {
            out.extend((SLOT as u32).to_be_bytes());
            out.extend(((s * rate as f64).round() as u32).to_be_bytes());
            // Starts with a keyframe.
            out.extend(0x9000_0000u32.to_be_bytes());
        }
    }
    out
}

async fn request(client: &HttpClient, url: &str, range: Option<String>) -> Result<Resp, String> {
    let mut req = vector_core::net::proxied_request(client, reqwest::Method::GET, url).await;
    if let Some(r) = range {
        req = req.header(reqwest::header::RANGE, r);
    }
    let resp = req.send().await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("HLS: {}", resp.status())); // i18n-exempt: developer error
    }
    Ok(resp)
}

async fn text(client: &HttpClient, url: &str) -> Result<String, String> {
    request(client, url, None).await?.text().await.map_err(|e| e.to_string())
}

/// A ranged answer's bytes and the whole segment's length.
async fn part(client: &HttpClient, url: &str, range: String) -> Result<(Vec<u8>, u64), String> {
    let resp = request(client, url, Some(range)).await?;
    let total = resp
        .headers()
        .get(reqwest::header::CONTENT_RANGE)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.rsplit('/').next())
        .and_then(|t| t.parse().ok())
        .filter(|_| resp.status() == reqwest::StatusCode::PARTIAL_CONTENT)
        .ok_or("HLS: no ranges")?; // i18n-exempt: developer error
    Ok((resp.bytes().await.map_err(|e| e.to_string())?.into(), total))
}

/// Where a virtual offset falls.
#[derive(Debug, PartialEq)]
enum Place {
    Head(u64),
    Slot(usize, u64),
    End,
}

fn place(at: u64, head: u64, slots: usize) -> Place {
    if at < head {
        return Place::Head(at);
    }
    let i = (at - head) / SLOT;
    if i < slots as u64 { Place::Slot(i as usize, (at - head) % SLOT) } else { Place::End }
}

/// The `free` box after a `size`-byte segment, as it reads from `local` within the slot.
fn padding(local: u64, size: u64, want: u64) -> Vec<u8> {
    let n = want.min(SLOT - local).min(PAD_CHUNK) as usize;
    let mut header = [0u8; 8];
    header[..4].copy_from_slice(&((SLOT - size) as u32).to_be_bytes());
    header[4..].copy_from_slice(b"free");
    let mut out = vec![0; n];
    for (i, b) in out.iter_mut().enumerate() {
        let k = local - size + i as u64;
        if k >= 8 {
            break;
        }
        *b = header[k as usize];
    }
    out
}

impl Hls {
    /// The playlist at `url` (a master's chosen variant), ready to read.
    pub async fn open(client: &HttpClient, url: &str) -> Result<Hls, String> {
        let mut at = url.to_string();
        let mut body = text(client, &at).await?;
        if let Some(v) = variant(&body) {
            at = join(&at, v)?;
            body = text(client, &at).await?;
        }
        let list = parse(&at, &body)?;
        let init = request(client, &list.init, None).await?.bytes().await.map_err(|e| e.to_string())?.to_vec();
        let (first, size) = part(client, &list.segments[0].0, format!("bytes=0-{}", PROBE - 1)).await?;
        let tracks = first_fragment(&first)
            .into_iter()
            .map(|(track, start)| Some((track, timescale(&init, track)?, start)))
            .collect::<Option<Vec<_>>>()
            .ok_or("HLS: no timescale")?; // i18n-exempt: developer error
        if tracks.is_empty() {
            return Err("HLS: no fragment".into()); // i18n-exempt: developer error
        }
        let secs: Vec<f64> = list.segments.iter().map(|s| s.1).collect();
        // A `sidx` counts its references in 16 bits.
        if secs.len() > u16::MAX as usize || size > SLOT - 8 {
            return Err("HLS: too large".into()); // i18n-exempt: developer error
        }
        let mut sizes = vec![None; secs.len()];
        sizes[0] = Some(size);
        Ok(Hls {
            head: head(&init, &tracks, &secs),
            duration_ms: (secs.iter().sum::<f64>() * 1000.) as u64,
            segments: list.segments.into_iter().map(|s| s.0).collect(),
            sizes: Mutex::new(sizes),
        })
    }

    pub fn len(&self) -> u64 {
        self.head.len() as u64 + self.segments.len() as u64 * SLOT
    }

    fn size(&self, i: usize) -> Option<u64> {
        self.sizes.lock().unwrap_or_else(|e| e.into_inner())[i]
    }

    fn learn(&self, i: usize, size: u64) -> Result<(), String> {
        if size > SLOT - 8 {
            return Err("HLS: segment too large".into()); // i18n-exempt: developer error
        }
        self.sizes.lock().unwrap_or_else(|e| e.into_inner())[i] = Some(size);
        Ok(())
    }

    /// The next piece from `at`, no longer than `want`; empty at the end. `open` holds a
    /// segment's response between calls so a run of reads is one request.
    #[cfg(not(target_family = "wasm"))]
    pub async fn next(&self, client: &HttpClient, at: u64, want: u64, open: &mut Option<(usize, u64, Resp)>) -> Result<Vec<u8>, String> {
        match place(at, self.head.len() as u64, self.segments.len()) {
            Place::Head(a) => Ok(self.head[a as usize..(a + want).min(self.head.len() as u64) as usize].to_vec()),
            Place::End => Ok(Vec::new()),
            Place::Slot(i, local) => {
                let size = match self.size(i) {
                    Some(s) => s,
                    None => {
                        let (_, s) = part(client, &self.segments[i], "bytes=0-0".into()).await?;
                        self.learn(i, s)?;
                        s
                    }
                };
                if local >= size {
                    return Ok(padding(local, size, want));
                }
                if !matches!(open, Some((s, pos, _)) if *s == i && *pos == local) {
                    let resp = request(client, &self.segments[i], Some(format!("bytes={local}-{}", size - 1))).await?;
                    if resp.status() != reqwest::StatusCode::PARTIAL_CONTENT {
                        return Err("HLS: no ranges".into()); // i18n-exempt: developer error
                    }
                    *open = Some((i, local, resp));
                }
                let Some((_, pos, resp)) = open.as_mut() else { return Err("HLS: closed".into()) }; // i18n-exempt: developer error
                let chunk = resp.chunk().await.map_err(|e| e.to_string())?.ok_or("HLS: short segment")?; // i18n-exempt: developer error
                let chunk = &chunk[..chunk.len().min((size - local) as usize)];
                *pos += chunk.len() as u64;
                Ok(chunk.to_vec())
            }
        }
    }

    /// Exactly `start..end`, or up to the end of the file.
    #[cfg(not(target_family = "wasm"))]
    pub async fn read(&self, client: &HttpClient, start: u64, end: u64) -> Result<Vec<u8>, String> {
        let end = end.min(self.len());
        let mut out = Vec::with_capacity(end.saturating_sub(start) as usize);
        let mut open = None;
        while start + (out.len() as u64) < end {
            let at = start + out.len() as u64;
            let mut piece = self.next(client, at, end - at, &mut open).await?;
            if piece.is_empty() {
                break;
            }
            piece.truncate((end - at) as usize);
            out.append(&mut piece);
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_variant_is_the_tallest_up_to_720() {
        let m = "#EXTM3U\n#EXT-X-STREAM-INF:RESOLUTION=1920x1080\nhd\n#EXT-X-STREAM-INF:BANDWIDTH=1,RESOLUTION=1280x720,X=1\nmid\n#EXT-X-STREAM-INF:RESOLUTION=640x360\nlow\n#EXT-X-STREAM-INF:BANDWIDTH=9\naudio\n";
        assert_eq!(variant(m), Some("mid"));
        assert_eq!(variant("#EXTM3U\n#EXTINF:1,\na.mp4\n"), None);
    }

    #[test]
    fn a_playlist_needs_an_init_segment_and_resolves_relative_urls() {
        let p = parse("https://a.example/v/i.m3u8", "#EXT-X-MAP:URI=\"init.mp4\"\n#EXTINF:10.000,\n0.mp4\n#EXTINF:5.5,\n1.mp4\n").unwrap();
        assert_eq!(p.init, "https://a.example/v/init.mp4");
        assert_eq!(p.segments[1], ("https://a.example/v/1.mp4".to_string(), 5.5));
        assert!(parse("https://a.example/i.m3u8", "#EXTINF:10,\n0.ts\n").is_err());
    }

    #[test]
    fn offsets_fall_in_the_head_then_the_slots() {
        assert_eq!(place(0, 100, 2), Place::Head(0));
        assert_eq!(place(100, 100, 2), Place::Slot(0, 0));
        assert_eq!(place(100 + SLOT + 7, 100, 2), Place::Slot(1, 7));
        assert_eq!(place(100 + 2 * SLOT, 100, 2), Place::End);
    }

    #[test]
    fn a_slot_is_filled_out_by_a_free_box() {
        let pad = padding(1000, 1000, 16);
        assert_eq!(&pad[..4], &((SLOT - 1000) as u32).to_be_bytes());
        assert_eq!(&pad[4..8], b"free");
        assert_eq!(&pad[8..], &[0; 8]);
        assert_eq!(padding(1006, 1000, 4), b"ee\0\0");
        assert_eq!(padding(SLOT - 3, 1000, 100), [0; 3]);
    }

    #[test]
    fn the_index_counts_each_segment() {
        let h = head(b"init", &[(1, 1000, 64_000)], &[10., 2.5]);
        let sidx = find(&h[4..], &[b"sidx"]).unwrap();
        assert_eq!(be32(sidx, 4), Some(1));
        assert_eq!(be32(sidx, 16), Some(64_000));
        assert_eq!(&sidx[30..32], &2u16.to_be_bytes());
        assert_eq!(be32(sidx, 48), Some(2500));
    }

    #[test]
    fn every_track_gets_an_index_that_points_at_the_slots() {
        let h = head(b"init", &[(1, 90_000, 0), (2, 48_000, 960)], &[10., 2.5]);
        let idx: Vec<&[u8]> = boxes(&h[4..]).filter(|(t, _)| *t == b"sidx").map(|(_, b)| b).collect();
        assert_eq!(idx.len(), 2);
        let size = 8 + idx[0].len() as u64;
        // The first index's slots start past the second index; the second's right after it.
        assert_eq!(u64::from_be_bytes(idx[0][20..28].try_into().unwrap()), size);
        assert_eq!(u64::from_be_bytes(idx[1][20..28].try_into().unwrap()), 0);
        assert_eq!(be32(idx[1], 4), Some(2));
        assert_eq!(be32(idx[1], 48), Some(120_000));
        assert_eq!(h.len() as u64, 4 + 2 * size);
    }
}
