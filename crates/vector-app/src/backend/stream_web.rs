//! Vector Web's half of `stream`: a web video or sound played while it downloads. The browser's
//! own player reads `/__vector/stream/<id>`, `/sw.js` asks this page for the bytes a block at a
//! time, and a sealed attachment's block is opened and checked before it leaves here.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::marker::PhantomData;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex, MutexGuard, Weak};

use futures::StreamExt;
use wasm_bindgen::prelude::*;

const BLOCK: u64 = 256 * 1024;
/// One request's reach, and how far past a read the next is asked for.
const RUN: u64 = 1024 * 1024;
const AHEAD: u64 = 2 * 1024 * 1024;
/// Blocks kept for the player's second reader and its short seeks back.
const BUDGET: u64 = 16 * 1024 * 1024;
/// Smaller videos come whole, and are then cached.
const WORTH_STREAMING: u64 = 4 * 1024 * 1024;
const MAX_BYTES: u64 = 1024 * 1024 * 1024;
const ATTEMPTS: u32 = 3;

#[wasm_bindgen(inline_js = r#"
let listening = false;
function ask(port_target, message) {
    return new Promise((resolve) => {
        const channel = new MessageChannel();
        const timer = setTimeout(() => resolve(null), 2000);
        channel.port1.onmessage = (e) => { clearTimeout(timer); resolve(e.data); };
        port_target.postMessage(message, [channel.port2]);
    });
}
// A worker from before streaming doesn't answer: nothing is streamed until it is replaced.
export async function available() {
    const worker = navigator.serviceWorker?.controller;
    return !!worker && !!(await ask(worker, { type: 'vector-stream-ping' }));
}
export function listen(read) {
    if (listening) return;
    listening = true;
    navigator.serviceWorker.addEventListener('message', (e) => {
        const d = e.data, port = e.ports[0];
        if (d?.type !== 'vector-stream' || !port) return;
        read(d.id, d.at).then((r) => port.postMessage(r, [r.bytes.buffer]), () => port.postMessage({}));
    });
    navigator.serviceWorker.startMessages();
}
export function answer(bytes, total, mime) { return { bytes, total, mime }; }
export function id() { return crypto.randomUUID(); }
// Whether this browser's player takes it: it can't everywhere a worker answers.
export function playable(url) {
    return new Promise((resolve) => {
        const el = document.createElement('video');
        const done = (ok) => { clearTimeout(timer); el.removeAttribute('src'); el.load(); resolve(ok); };
        const timer = setTimeout(() => done(false), 20000);
        el.muted = true;
        el.preload = 'metadata';
        el.onloadedmetadata = () => done(true);
        el.onerror = () => done(false);
        el.src = url;
    });
}
"#)]
extern "C" {
    async fn available() -> JsValue;
    fn listen(read: &JsValue);
    fn answer(bytes: js_sys::Uint8Array, total: f64, mime: &str) -> JsValue;
    fn id() -> String;
    async fn playable(url: &str) -> JsValue;
}

pub enum Open {
    /// Not streamed here: download it the old way.
    NoRanges,
    Failed(String),
}

/// What a streamable attachment's message says of it.
pub struct Sealed {
    pub stream: vector_core::streamable::StreamRef,
    pub key: String,
    pub nonce: String,
    pub mime: Option<&'static str>,
}

/// Ranges of a web file, through the account's transport like any other media.
pub struct Web {
    url: String,
    client: vector_core::net::HttpClient,
}

impl Web {
    pub fn new(url: &str) -> Result<Self, String> {
        vector_core::net::validate_url_not_private(url).map_err(str::to_string)?;
        let client = vector_core::net::build_http_client_with_options(None, Some(vector_core::net::transfer_stall()), true)?;
        Ok(Self { url: url.to_string(), client })
    }

    /// Bytes `start..end`, and the whole file's size where the host lets a page read it.
    async fn ranged(&self, start: u64, end: u64) -> Result<(vector_core::net::Resp, Option<u64>), Open> {
        let resp = vector_core::net::proxied_request(&self.client, reqwest::Method::GET, &self.url)
            .await
            .header(reqwest::header::RANGE, format!("bytes={start}-{}", end - 1))
            .send()
            .await
            .map_err(|e| Open::Failed(e.to_string()))?;
        match resp.status() {
            reqwest::StatusCode::PARTIAL_CONTENT => {
                let total = resp
                    .headers()
                    .get(reqwest::header::CONTENT_RANGE)
                    .and_then(|v| v.to_str().ok())
                    .and_then(|v| v.rsplit('/').next())
                    .and_then(|t| t.parse().ok());
                Ok((resp, total))
            }
            s if s.is_success() => Err(Open::NoRanges),
            s => Err(Open::Failed(crate::t::embed_video_host_status(s.to_string()).to_string())),
        }
    }
}

#[derive(Default)]
struct State {
    /// Plaintext blocks and when each was last read.
    blocks: BTreeMap<u64, (Arc<Vec<u8>>, u64)>,
    pending: BTreeSet<u64>,
    clock: u64,
    error: Option<String>,
    status: Status,
}

/// What the player element reports of itself.
#[derive(Default)]
struct Status {
    ahead: Option<f64>,
    starving: bool,
    complete: bool,
    buffered: Vec<(f32, f32)>,
}

pub struct Stream<R> {
    id: String,
    url: String,
    len: u64,
    mime: &'static str,
    block: u64,
    source: Web,
    seal: Option<vector_core::streamable::Verifier>,
    state: Mutex<State>,
    arrived: Arc<tokio::sync::Notify>,
    rev: AtomicU64,
    _ranges: PhantomData<R>,
}

thread_local! {
    static OPEN: RefCell<HashMap<String, Weak<Stream<Web>>>> = RefCell::default();
}

fn kind(head: &[u8]) -> Option<&'static str> {
    if head.len() >= 12 && &head[4..8] == b"ftyp" {
        Some(match &head[8..12] {
            b"qt  " => "video/quicktime", // i18n-exempt: MP4 brand
            _ => "video/mp4",
        })
    } else if head.starts_with(&[0x1A, 0x45, 0xDF, 0xA3]) {
        Some("video/webm")
    } else {
        None
    }
}

async fn whole(resp: vector_core::net::Resp) -> Result<Vec<u8>, Open> {
    resp.bytes().await.map(|b| b.into()).map_err(|e| Open::Failed(e.to_string()))
}

/// A video named by an event. One with a promised hash is only playable once all of it has been
/// checked, so it is never streamed.
pub async fn open(source: Web, expected: Option<String>) -> Result<Arc<Stream<Web>>, Open> {
    if expected.is_some() || !available().await.is_truthy() {
        return Err(Open::NoRanges);
    }
    let (resp, total) = source.ranged(0, BLOCK).await?;
    let Some(total) = total.filter(|t| (WORTH_STREAMING..=MAX_BYTES).contains(t)) else {
        return Err(Open::NoRanges);
    };
    let first = whole(resp).await?;
    let mime = kind(&first).ok_or_else(|| Open::Failed(crate::t::embed_video_not_video().into()))?;
    if first.len() as u64 != BLOCK {
        return Err(Open::Failed(crate::t::embed_video_short_range().into()));
    }
    start(source, total, mime, BLOCK, None, vec![first]).await
}

/// A streamable attachment: its head and index first, so a bad index never plays a byte.
pub async fn open_sealed(source: Web, sealed: Sealed) -> Result<Arc<Stream<Web>>, Open> {
    if !available().await.is_truthy() {
        return Err(Open::NoRanges);
    }
    let head = sealed.stream.end().max(BLOCK).div_ceil(BLOCK) * BLOCK;
    let (resp, total) = source.ranged(0, head).await?;
    let mut plain = whole(resp).await?;
    vector_core::streamable::decrypt_at_hex(&sealed.key, &sealed.nonce, 0, &mut plain).map_err(Open::Failed)?;
    let verifier = vector_core::streamable::Verifier::from_head(&sealed.stream, &plain, &sealed.key, &sealed.nonce).map_err(Open::Failed)?;
    // The blob is the plaintext and GCM's 16-byte tag: anything else is not this file.
    if total.is_some_and(|t| t != verifier.len() + 16) {
        return Err(Open::Failed(crate::t::embed_video_fingerprint().into()));
    }
    let mime = sealed.mime.or_else(|| kind(&plain)).ok_or_else(|| Open::Failed(crate::t::embed_video_not_video().into()))?;
    let (len, block, duration) = (verifier.len(), verifier.chunk_size(), verifier.index().duration_ms);
    // Only the blocks `from_head` checked are kept.
    plain.truncate(len as usize);
    let checked = plain.chunks(block as usize).filter(|c| c.len() as u64 == block || plain.len() as u64 == len).map(<[u8]>::to_vec).collect();
    let s = start(source, len, mime, block, Some(verifier), checked).await?;
    if duration > 0 {
        s.set_duration(duration);
    }
    Ok(s)
}

async fn start(source: Web, len: u64, mime: &'static str, block: u64, seal: Option<vector_core::streamable::Verifier>, first: Vec<Vec<u8>>) -> Result<Arc<Stream<Web>>, Open> {
    let id = id();
    let mut state = State::default();
    for (i, b) in first.into_iter().enumerate() {
        state.blocks.insert(i as u64, (Arc::new(b), 0));
    }
    let s = Arc::new(Stream {
        url: format!("/__vector/stream/{id}"),
        id: id.clone(),
        len,
        mime,
        block,
        source,
        seal,
        state: Mutex::new(state),
        arrived: Arc::default(),
        rev: AtomicU64::new(0),
        _ranges: PhantomData,
    });
    OPEN.with_borrow_mut(|m| m.insert(id, Arc::downgrade(&s)));
    serve();
    if !playable(&s.url).await.is_truthy() {
        return Err(Open::NoRanges);
    }
    Ok(s)
}

/// Answer `/sw.js` for the streams open here.
fn serve() {
    thread_local! {
        static READ: Closure<dyn Fn(String, f64) -> js_sys::Promise> = Closure::new(|id: String, at: f64| {
            wasm_bindgen_futures::future_to_promise(async move {
                let s = OPEN.with_borrow(|m| m.get(&id).and_then(Weak::upgrade)).ok_or(JsValue::NULL)?;
                let weak = Arc::downgrade(&s);
                let (len, mime, block) = (s.len, s.mime, s.block);
                drop(s);
                let at = (at.max(0.) as u64).min(len.saturating_sub(1));
                let bytes = read(weak, at / block).await.map_err(|e| JsValue::from_str(&e))?;
                let from = (at % block) as usize;
                let part = bytes.get(from..).ok_or(JsValue::NULL)?;
                Ok(answer(js_sys::Uint8Array::from(part), len as f64, mime))
            })
        });
    }
    READ.with(|f| listen(f.as_ref()));
}

/// Block `i`, fetched if need be. The stream is held only between waits, so a player that lets
/// it go ends its reads.
async fn read(weak: Weak<Stream<Web>>, i: u64) -> Result<Arc<Vec<u8>>, String> {
    let gone = || crate::t::embed_video_stopped_loading().to_string();
    loop {
        let (notify, waiting) = {
            let s = weak.upgrade().ok_or_else(gone)?;
            let mut st = s.lock();
            let reach = (i + AHEAD / s.block).min(s.len.div_ceil(s.block));
            if let Some(next) = (i..reach).find(|k| !st.blocks.contains_key(k) && !st.pending.contains(k))
                && st.error.is_none()
            {
                s.run(&mut st, next);
            }
            st.clock += 1;
            let now = st.clock;
            if let Some((bytes, used)) = st.blocks.get_mut(&i) {
                *used = now;
                return Ok(bytes.clone());
            }
            if let Some(e) = &st.error {
                return Err(e.clone());
            }
            let notify = s.arrived.clone();
            let waiting = notify.clone().notified_owned();
            (notify, waiting)
        };
        // Registered at creation: a wake between the unlock and here is not lost.
        waiting.await;
        drop(notify);
    }
}

impl Stream<Web> {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// One request for the run of missing blocks from `first`.
    fn run(self: &Arc<Self>, st: &mut State, first: u64) {
        let end = self.len.div_ceil(self.block).min(first + (RUN / self.block).max(1));
        let last = (first..end).take_while(|k| !st.blocks.contains_key(k) && !st.pending.contains(k)).last();
        let Some(last) = last else { return };
        st.pending.extend(first..=last);
        let weak = Arc::downgrade(self);
        // spawn-detached: fills one player's block cache; ends when the player lets it go.
        wasm_bindgen_futures::spawn_local(fetch(weak, first, last + 1));
    }

    fn keep(&self, i: u64, bytes: Vec<u8>) {
        let mut st = self.lock();
        st.clock += 1;
        let now = st.clock;
        st.pending.remove(&i);
        st.blocks.insert(i, (Arc::new(bytes), now));
        while st.blocks.len() as u64 * self.block > BUDGET {
            // The opening and the file's end (an index a player reads again) stay.
            let end = self.len.div_ceil(self.block) - 1;
            let Some(old) = st.blocks.iter().filter(|(k, _)| **k != 0 && **k != end).min_by_key(|(_, v)| v.1).map(|(k, _)| *k) else { break };
            st.blocks.remove(&old);
        }
        self.arrived.notify_waiters();
    }

    /// The page keeps no part file for a download to carry on from.
    pub fn stop_keeping(&self) {}

    /// The whole plaintext of a sealed file: what the player holds is used as it is, and only
    /// the rest is fetched. `step(done, total)` returning false stops it.
    pub async fn complete(self: &Arc<Self>, mut step: impl FnMut(u64, u64) -> bool) -> Result<Vec<u8>, String> {
        if self.seal.is_none() {
            return Err("not sealed".into()); // i18n-exempt: developer error
        }
        let weak = Arc::downgrade(self);
        let mut out = Vec::with_capacity(self.len as usize);
        for i in 0..self.len.div_ceil(self.block) {
            if !step(out.len() as u64, self.len) {
                return Err("stopped".into()); // i18n-exempt: developer error
            }
            out.extend_from_slice(&read(weak.clone(), i).await?);
        }
        step(out.len() as u64, self.len);
        Ok(out)
    }

    pub fn url(&self) -> &str {
        &self.url
    }

    /// The player's own account of itself: seconds buffered past the playhead, whether it is
    /// waiting, and what it holds as fractions of the clip.
    pub fn report(&self, ahead: Option<f64>, starving: bool, complete: bool, buffered: Vec<(f32, f32)>) {
        let mut st = self.lock();
        if st.status.buffered != buffered {
            self.rev.fetch_add(1, Relaxed);
        }
        st.status = Status { ahead, starving, complete, buffered };
    }

    pub fn fail(&self, why: String) {
        self.lock().error.get_or_insert(why);
        self.arrived.notify_waiters();
    }

    pub fn set_duration(&self, _ms: u64) {}

    pub fn segmented(&self) -> bool {
        false
    }

    pub fn playlist_ms(&self) -> Option<u64> {
        None
    }

    pub fn sought(&self) {
        let mut st = self.lock();
        st.status.ahead = None;
        st.status.complete = false;
    }

    pub fn rest(&self) {
        let mut st = self.lock();
        st.blocks.retain(|k, _| *k == 0);
    }

    pub fn ahead_secs(&self) -> Option<f64> {
        self.lock().status.ahead
    }

    pub fn complete_ahead(&self) -> bool {
        self.lock().status.complete
    }

    pub fn starving(&self) -> bool {
        self.lock().status.starving
    }

    pub fn held(&self) -> Vec<(f32, f32)> {
        self.lock().status.buffered.clone()
    }

    pub fn rev(&self) -> u64 {
        self.rev.load(Relaxed)
    }

    pub fn error(&self) -> Option<String> {
        self.lock().error.clone()
    }
}

/// Blocks `first..end` from one request, each handed over as it completes.
async fn fetch(weak: Weak<Stream<Web>>, first: u64, end: u64) {
    let mut next = first;
    let mut why = String::new();
    for attempt in 1..=ATTEMPTS {
        let Some(s) = weak.upgrade() else { return };
        let (from, to) = (next * s.block, (end * s.block).min(s.len));
        let got = s.source.ranged(from, to).await;
        drop(s);
        match got {
            Ok((resp, _)) => {
                let mut body = resp.bytes_stream();
                let mut buf = Vec::new();
                while next < end {
                    let Some(s) = weak.upgrade() else { return };
                    let want = (s.len - next * s.block).min(s.block) as usize;
                    if buf.len() >= want {
                        let rest = buf.split_off(want);
                        let mut block = std::mem::replace(&mut buf, rest);
                        if let Some(Err(_)) = s.seal.as_ref().map(|v| v.open(next, &mut block)) {
                            // The bytes arrived and were wrong: asking again brings the same.
                            s.fail(crate::t::embed_video_fingerprint().into());
                            return release(&weak, next, end);
                        }
                        s.keep(next, block);
                        next += 1;
                        continue;
                    }
                    drop(s);
                    match body.next().await {
                        Some(Ok(piece)) => buf.extend_from_slice(&piece),
                        Some(Err(e)) => {
                            why = e.to_string();
                            break;
                        }
                        None => {
                            why = crate::t::embed_video_ended_early().into();
                            break;
                        }
                    }
                }
                if next == end {
                    return;
                }
            }
            Err(Open::NoRanges) => why = crate::t::embed_video_no_ranges().into(),
            Err(Open::Failed(e)) => why = e,
        }
        if attempt < ATTEMPTS {
            vector_core::rt::time::sleep(std::time::Duration::from_secs(u64::from(attempt))).await;
        }
    }
    if let Some(s) = weak.upgrade() {
        s.fail(why);
    }
    release(&weak, next, end);
}

fn release(weak: &Weak<Stream<Web>>, from: u64, end: u64) {
    let Some(s) = weak.upgrade() else { return };
    let mut st = s.lock();
    for k in from..end {
        st.pending.remove(&k);
    }
    s.arrived.notify_waiters();
}

impl<R> Drop for Stream<R> {
    fn drop(&mut self) {
        let _ = OPEN.try_with(|m| m.borrow_mut().remove(&self.id));
        self.arrived.notify_waiters();
    }
}

impl<R: Send + Sync> vector_core::media::MediaSource for Stream<R> {
    fn len(&self) -> u64 {
        self.len
    }

    fn mime(&self) -> &str {
        self.mime
    }

    fn remote(&self) -> bool {
        true
    }

    /// The page can't wait for the network: its player reads [`Self::url`] instead.
    fn read_at(&self, _offset: u64, _buf: &mut [u8]) -> std::io::Result<usize> {
        Err(std::io::ErrorKind::Unsupported.into())
    }

    fn url(&self) -> Option<&str> {
        Some(&self.url)
    }
}

/// A streamable attachment's stream, from its host or the first mirror that serves ranges. An
/// account that keeps media saves the file alongside, from the same blocks.
pub async fn open_attachment(chat: String, msg: String, att: vector_core::types::Attachment) -> Result<Arc<Stream<Web>>, String> {
    let (stream, _) = att.stream.as_deref().and_then(vector_core::streamable::parse_attachment_value).ok_or("no stream index")?; // i18n-exempt: developer error
    let mime = Some(vector_core::crypto::mime_from_extension(&att.extension)).filter(|m| *m != "application/octet-stream");
    let mut why = String::from(crate::t::embed_video_no_ranges());
    for url in att.all_urls().filter(|u| u.starts_with("https://")) {
        let sealed = Sealed { stream, key: att.key.clone(), nonce: att.nonce.clone(), mime };
        match open_sealed(Web::new(url)?, sealed).await {
            Ok(s) => {
                if vector_core::media::keep_media() {
                    let (id, playing) = (att.id.clone(), Some(s.clone()));
                    vector_core::db::spawn_bound(async move {
                        super::attachments::fetch(chat, msg, id, playing).await;
                    });
                }
                return Ok(s);
            }
            Err(Open::NoRanges) => {}
            Err(Open::Failed(e)) => {
                log::warn!("[stream] {url}: {e}");
                why = e;
            }
        }
    }
    Err(why)
}
