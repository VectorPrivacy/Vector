//! One video link's life on the web: the same link protocol as the native worker, with the
//! page's WebCodecs doing the encoding and decoding. Runs on the page's thread, a tick at a time.

use std::collections::HashMap;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use web_time::Instant;

use bytes::Bytes;
use tokio::sync::mpsc;
use vector_core::calls::link::{FromLink, KIND_CONTROL, KIND_FRAME, KIND_PEER_FRAME, ToLink};
use vector_core::calls::wire::{VIDEO_HEADER_LEN, VIDEO_KEY, VIDEO_SCREEN, VideoCodec, VideoHeader, VideoKind};

use super::webjs;
use super::{In, Pic, Pictures, Wake};

const PEER_TAG_LEN: usize = 32;
const MAX_FRAME: usize = 1024 * 1024;
const KINDS: [VideoKind; 2] = [VideoKind::Camera, VideoKind::Screen];
/// A tick is short of a 120 Hz frame: decoded pictures reach the window within one.
const TICK: Duration = Duration::from_millis(6);

pub struct Worker {
    rx: Receiver<In>,
    link: mpsc::Receiver<Bytes>,
    to_core: mpsc::Sender<Bytes>,
    pics: Arc<Mutex<Pictures>>,
    wake: Wake,
    seq: [u32; 2],
    /// Peer tracks a decoder has a keyframe for, by slot.
    members: HashMap<(String, usize), ()>,
}

fn slot(member: &Option<String>, i: usize) -> String {
    match member {
        Some(m) => format!("{m}:{i}"),
        None => format!("p{i}"),
    }
}

impl Worker {
    pub fn new(rx: Receiver<In>, link: mpsc::Receiver<Bytes>, to_core: mpsc::Sender<Bytes>, pics: Arc<Mutex<Pictures>>, wake: Wake) -> Self {
        Self { rx, link, to_core, pics, wake, seq: [0; 2], members: HashMap::new() }
    }

    fn pics(&self) -> std::sync::MutexGuard<'_, Pictures> {
        self.pics.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn control(&self, msg: &FromLink) {
        let mut out = vec![KIND_CONTROL];
        if serde_json::to_writer(&mut out, msg).is_ok() {
            let _ = self.to_core.try_send(Bytes::from(out));
        }
    }

    pub async fn run(mut self) {
        let decode = vec!["h264".to_string(), "vp8".to_string()];
        self.control(&FromLink::Caps { encode: vec!["h264".into()], decode });
        self.pics().open = true;
        self.wake.ping();
        let mut next_stats = Instant::now() + Duration::from_secs(1);
        'outer: loop {
            loop {
                match self.rx.try_recv() {
                    Ok(In::LinkClosed | In::Close) | Err(TryRecvError::Disconnected) => break 'outer,
                    Ok(m) => self.on_in(m),
                    Err(TryRecvError::Empty) => break,
                }
            }
            loop {
                match self.link.try_recv() {
                    Ok(b) => self.on_link(&b),
                    Err(mpsc::error::TryRecvError::Disconnected) => break 'outer,
                    Err(mpsc::error::TryRecvError::Empty) => break,
                }
            }
            self.drain_page();
            if Instant::now() >= next_stats {
                next_stats = Instant::now() + Duration::from_secs(1);
                self.stats();
            }
            vector_core::rt::time::sleep(TICK).await;
        }
        for k in 0..2 {
            webjs::stop(k);
        }
        let mut guard = self.pics();
        let p = &mut *guard;
        p.open = false;
        for s in p.peer.iter_mut().chain(p.mine.iter_mut()) {
            if let Some(old) = s.take() {
                p.retired.push(old.image);
            }
        }
        p.retired.extend(p.members.drain().map(|(_, v)| v.image));
        drop(guard);
        self.wake.ping();
    }

    fn on_in(&mut self, m: In) {
        match m {
            In::Capture { kind, fps, kbps } => {
                self.seq[kind.index()] = 0;
                webjs::capture(kind.index() as u32, fps, kbps);
            }
            In::Stop(kind) => {
                webjs::stop(kind.index() as u32);
                let mut p = self.pics();
                if let Some(old) = p.mine[kind.index()].take() {
                    p.retired.push(old.image);
                }
                drop(p);
                self.wake.ping();
            }
            In::SourceLost(kind) => {
                self.pics().lost.push(kind);
                self.wake.ping();
            }
            In::Want(peer) => {
                self.members.insert(peer.clone(), ());
                self.control(&FromLink::LostFrom { peer: peer.0, kind: KINDS[peer.1] });
            }
            In::Unwant(key) => {
                webjs::drop_slot(&slot(&Some(key.0.clone()), key.1));
                self.members.remove(&key);
            }
            In::Frame { .. } | In::Link(_) | In::LinkClosed | In::Close => {}
        }
    }

    fn on_link(&mut self, msg: &[u8]) {
        match msg.first() {
            Some(&KIND_FRAME) => {
                let frame = &msg[1..];
                if frame.len() >= VIDEO_HEADER_LEN {
                    let i = usize::from(frame[12] & VIDEO_SCREEN != 0);
                    self.decode(None, i, frame);
                }
            }
            Some(&KIND_PEER_FRAME) => {
                let body = &msg[1..];
                if body.len() < PEER_TAG_LEN + VIDEO_HEADER_LEN {
                    return;
                }
                let i = usize::from(body[PEER_TAG_LEN + 12] & VIDEO_SCREEN != 0);
                let Ok(tag) = <&[u8; 32]>::try_from(&body[..PEER_TAG_LEN]) else { return };
                let hex = vector_core::simd::hex::bytes_to_hex_32(tag);
                if self.members.contains_key(&(hex.clone(), i)) {
                    self.decode(Some(hex), i, &body[PEER_TAG_LEN..]);
                }
            }
            Some(&KIND_CONTROL) => {
                let Ok(c) = serde_json::from_slice::<ToLink>(&msg[1..]) else { return };
                match c {
                    ToLink::Rate { kind, kbps, width, height, fps } => {
                        if kind == VideoKind::Screen {
                            super::screen::FPS.store(fps, std::sync::atomic::Ordering::Relaxed);
                        }
                        webjs::rate(kind.index() as u32, kbps, width, height, fps)
                    }
                    ToLink::Skip { kind } => webjs::skip(kind.index() as u32),
                    ToLink::Keyframe { kind } => webjs::key(kind.index() as u32),
                    ToLink::Peer { tracks } => {
                        let mut p = self.pics();
                        for k in KINDS {
                            if !tracks.has(k) {
                                webjs::drop_slot(&slot(&None, k.index()));
                                if let Some(old) = p.peer[k.index()].take() {
                                    p.retired.push(old.image);
                                }
                            }
                        }
                        drop(p);
                        self.wake.ping();
                    }
                    ToLink::Pause { on } => webjs::pause(on),
                    ToLink::Codec { codec } => webjs::h264(codec == VideoCodec::H264),
                }
            }
            _ => {}
        }
    }

    fn lost(&self, member: &Option<String>, i: usize) {
        match member {
            Some(peer) => self.control(&FromLink::LostFrom { peer: peer.clone(), kind: KINDS[i] }),
            None => self.control(&FromLink::Lost { kind: KINDS[i] }),
        }
    }

    fn decode(&mut self, member: Option<String>, i: usize, frame: &[u8]) {
        let Some(h) = VideoHeader::parse(frame) else { return };
        let key = h.flags & VIDEO_KEY != 0;
        let codec = match h.codec {
            VideoCodec::H264 => 0,
            VideoCodec::Vp8 => 1,
        };
        match webjs::decode(&slot(&member, i), codec, key, h.ts_us as f64, &frame[VIDEO_HEADER_LEN..]) {
            0 => {}
            1 => self.lost(&member, i),
            _ if key => self.control(&FromLink::Unsupported { codec: h.codec, peer: member }),
            _ => {}
        }
    }

    /// What the page made since the last tick: our encoded frames, pictures, lost decoders.
    fn drain_page(&mut self) {
        for e in webjs::take_encoded().iter() {
            let kind = webjs::num(&e, "kind") as usize;
            if kind > 1 {
                continue;
            }
            let data = webjs::bytes(&e, "data");
            if data.is_empty() || 1 + VIDEO_HEADER_LEN + data.len() > MAX_FRAME {
                continue;
            }
            let key = webjs::get(&e, "key").is_truthy();
            let mut buf = Vec::with_capacity(1 + VIDEO_HEADER_LEN + data.len());
            buf.push(KIND_FRAME);
            buf.resize(1 + VIDEO_HEADER_LEN, 0);
            buf.extend_from_slice(&data);
            let flags = if key { VIDEO_KEY } else { 0 } | if kind == 1 { VIDEO_SCREEN } else { 0 };
            let ts_us = webjs::num(&e, "ts") as u64;
            VideoHeader { seq: self.seq[kind], ts_us, flags, codec: VideoCodec::H264 }.write(&mut buf[1..1 + VIDEO_HEADER_LEN]);
            self.seq[kind] = self.seq[kind].wrapping_add(1);
            if self.to_core.try_send(Bytes::from(buf)).is_err() {
                // A frame the peer never gets breaks its chain: start the next one afresh.
                webjs::key(kind as u32);
            }
        }
        let shown = webjs::take_pictures();
        if shown.length() > 0 {
            let mut p = self.pics();
            for pic in shown.iter() {
                let (w, h) = (webjs::num(&pic, "w") as u32, webjs::num(&pic, "h") as u32);
                let mut px = webjs::bytes(&pic, "data");
                px.chunks_exact_mut(4).for_each(|q| q.swap(0, 2));
                let Some(new) = Pic::new(w, h, px) else { continue };
                let s = webjs::get(&pic, "slot").as_string().unwrap_or_default();
                let old = match s.as_str() {
                    "m0" => p.mine[0].replace(new),
                    "m1" => p.mine[1].replace(new),
                    "p0" => p.peer[0].replace(new),
                    "p1" => p.peer[1].replace(new),
                    other => {
                        let Some((m, i)) = other.rsplit_once(':') else { continue };
                        let key = (m.to_string(), i.parse().unwrap_or(0));
                        if !self.members.contains_key(&key) {
                            continue;
                        }
                        p.members.insert(key, new)
                    }
                };
                if let Some(old) = old {
                    p.retired.push(old.image);
                }
            }
            drop(p);
            self.wake.ping();
        }
        for s in webjs::take_lost().iter() {
            let s = s.as_string().unwrap_or_default();
            match s.as_str() {
                "p0" => self.lost(&None, 0),
                "p1" => self.lost(&None, 1),
                other => {
                    if let Some((m, i)) = other.rsplit_once(':') {
                        self.lost(&Some(m.to_string()), i.parse().unwrap_or(0));
                    }
                }
            }
        }
        let gone = webjs::take_lost_captures();
        if gone.length() > 0 {
            let mut p = self.pics();
            for k in gone.iter() {
                p.lost.push(KINDS[(k.as_f64().unwrap_or(0.) as usize).min(1)]);
            }
            drop(p);
            self.wake.ping();
        }
    }

    fn stats(&mut self) {
        let s = webjs::stats();
        let out = js_sys::Array::from(&webjs::get(&s, "out"));
        for (i, o) in out.iter().enumerate().take(2) {
            if o.is_null() || o.is_undefined() {
                continue;
            }
            let a = js_sys::Array::from(&o);
            let n = |j: u32| a.get(j).as_f64().unwrap_or(0.) as u32;
            self.control(&FromLink::Stats { kind: KINDS[i], fps: n(0), kbps: n(1) * 8 / 1000, width: n(2), height: n(3) });
        }
        let dec = js_sys::Array::from(&webjs::get(&s, "dec"));
        let fps = [dec.get(0).as_f64().unwrap_or(0.) as u32, dec.get(1).as_f64().unwrap_or(0.) as u32];
        let mut p = self.pics();
        if p.dec_fps != fps {
            p.dec_fps = fps;
            drop(p);
            self.wake.ping();
        }
    }
}
