//! Video on Vector Web: the browser decodes. A muted `<video>` over the file's bytes plays
//! ahead of the clock and each new frame is drawn into a canvas at the size the clip shows,
//! handed on as the BGRA the native decoders give. Its sound plays through the audio engine.

use std::sync::mpsc::{Receiver, SyncSender, TryRecvError, TrySendError};
use std::sync::Arc;
use std::time::Duration;

use gpui::RenderImage;
use vector_media::audio_engine::AudioInput;
use wasm_bindgen::prelude::*;

use super::{Cmd, Frame, Info, Out, Target};

type Streamed = std::sync::Weak<crate::backend::stream::Stream<crate::backend::stream::Web>>;

#[wasm_bindgen(inline_js = r#"
function ready(el, event) {
    return new Promise((resolve, reject) => {
        const done = () => { el.removeEventListener(event, done); el.removeEventListener('error', fail); resolve(); };
        const fail = () => { el.removeEventListener(event, done); el.removeEventListener('error', fail); reject('Failed to load video'); };
        el.addEventListener(event, done);
        el.addEventListener('error', fail);
    });
}
// Copied out of the module's memory: a Blob refuses a view of shared memory.
export async function open(view, mime) {
    const url = URL.createObjectURL(new Blob([view.slice()], { type: mime }));
    const el = document.createElement('video');
    el.muted = true;
    el.playsInline = true;
    el.preload = 'auto';
    const loaded = ready(el, 'loadeddata');
    el.src = url;
    try { await loaded; } catch (e) { URL.revokeObjectURL(url); throw e; }
    return { el, url, canvas: null, ctx: null, ended: false };
}
// A stream's player reports what it holds, as the clock and the seek bar want it.
export async function openUrl(url, report) {
    const el = document.createElement('video');
    el.muted = true;
    el.playsInline = true;
    el.preload = 'auto';
    const tell = (waiting) => {
        // Closing fires events too, after the listener on the other side is gone.
        if (el.closed) return;
        const ranges = [], total = el.duration || 0;
        let ahead = null, complete = false;
        for (let i = 0; i < el.buffered.length; i++) {
            const a = el.buffered.start(i), b = el.buffered.end(i);
            if (total) ranges.push(a / total, b / total);
            if (a <= el.currentTime + 0.1 && b >= el.currentTime) {
                ahead = b - el.currentTime;
                complete = total > 0 && b >= total - 0.25;
            }
        }
        // The browser may stop buffering a paused element early: "enough" is enough.
        if (el.readyState === 4) ahead = 1e9;
        report(ahead, waiting ?? (!el.ended && el.readyState < 3), complete, new Float32Array(ranges));
    };
    for (const e of ['progress', 'canplay', 'canplaythrough', 'playing', 'seeked', 'timeupdate', 'suspend', 'loadeddata']) el.addEventListener(e, () => tell());
    for (const e of ['waiting', 'seeking', 'stalled']) el.addEventListener(e, () => tell(el.readyState < 3));
    const loaded = ready(el, 'loadeddata');
    el.src = url;
    let timer;
    try {
        await Promise.race([loaded, new Promise((_, reject) => { timer = setTimeout(() => reject('Timed out'), 45000); })]);
    } finally { clearTimeout(timer); }
    return { el, url: null, canvas: null, ctx: null, ended: false };
}
export function broken(h) { return !!h.el.error; }
// Without waiting for it: a stream's seek waits on the network, and a newer one may come.
export function seek_to(h, ms) { h.ended = false; h.el.currentTime = ms / 1000; }
export function settled(h) { return !h.el.seeking && h.el.readyState >= 2; }
// Width, height, milliseconds, and whether it carries sound where the browser says.
export function info(h) {
    const el = h.el;
    let sound = true;
    if (typeof el.mozHasAudio === 'boolean') sound = el.mozHasAudio;
    else if (el.audioTracks) sound = el.audioTracks.length > 0;
    return [el.videoWidth, el.videoHeight, Number.isFinite(el.duration) ? Math.round(el.duration * 1000) : 0, sound];
}
export async function seek(h, ms) {
    h.ended = false;
    const at = ms / 1000;
    if (Math.abs(h.el.currentTime - at) < 0.001 && h.el.readyState >= 2) return;
    const done = ready(h.el, 'seeked');
    h.el.currentTime = at;
    await done.catch(() => {});
}
export function grab(h, w, hgt) {
    if (!h.canvas || h.canvas.width !== w || h.canvas.height !== hgt) {
        h.canvas = new OffscreenCanvas(w, hgt);
        h.ctx = h.canvas.getContext('2d', { willReadFrequently: true });
    }
    h.ctx.drawImage(h.el, 0, 0, w, hgt);
    return h.ctx.getImageData(0, 0, w, hgt).data;
}
export function play(h) { if (h.el.paused && !h.ended) h.el.play().catch(() => {}); }
export function pause(h) { h.el.pause(); }
// The next frame's time once it is ready to draw, -1 at the end, or -2 with none yet.
export function next(h) {
    return new Promise((resolve) => {
        const el = h.el;
        let done = false, timer = 0;
        const finish = (v) => { if (!done) { done = true; clearTimeout(timer); el.removeEventListener('ended', ended); h.waiter = null; resolve(v); } };
        const ended = () => { h.ended = true; finish(-1); };
        el.addEventListener('ended', ended);
        if (el.ended) return ended();
        h.waiter = finish;
        timer = setTimeout(() => finish(-2), 200);
        if (!el.requestVideoFrameCallback) return void setTimeout(() => finish(Math.round(el.currentTime * 1000)), 16);
        // One callback in flight, whoever is waiting when it lands.
        if (!h.asked) h.asked = el.requestVideoFrameCallback((_, meta) => { h.asked = 0; h.waiter?.(Math.round(meta.mediaTime * 1000)); });
    });
}
export function close(h) {
    h.el.closed = true;
    h.el.pause();
    h.el.removeAttribute('src');
    h.el.load();
    if (h.url) URL.revokeObjectURL(h.url);
}
"#)]
extern "C" {
    #[wasm_bindgen(catch)]
    async fn open(view: &[u8], mime: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch, js_name = openUrl)]
    async fn open_url(url: &str, report: &JsValue) -> Result<JsValue, JsValue>;
    fn broken(h: &JsValue) -> bool;
    fn seek_to(h: &JsValue, ms: f64);
    fn settled(h: &JsValue) -> bool;
    fn info(h: &JsValue) -> js_sys::Array;
    async fn seek(h: &JsValue, ms: f64);
    fn grab(h: &JsValue, w: u32, hgt: u32) -> js_sys::Uint8ClampedArray;
    fn play(h: &JsValue);
    fn pause(h: &JsValue);
    async fn next(h: &JsValue) -> JsValue;
    fn close(h: &JsValue);
}

type Report = Closure<dyn Fn(JsValue, bool, bool, js_sys::Float32Array)>;

/// The element, and for a stream what it tells the stream.
struct Clip(JsValue, Option<Report>);

impl Drop for Clip {
    fn drop(&mut self) {
        close(&self.0);
    }
}

fn mime(input: &AudioInput) -> String {
    match input {
        AudioInput::Held(src) => src.mime().to_string(),
        AudioInput::File(_) => String::new(),
    }
}

fn url_of(input: &AudioInput) -> Option<String> {
    match input {
        AudioInput::Held(src) => src.url().map(str::to_string),
        AudioInput::File(_) => None,
    }
}

async fn load(input: &AudioInput, stream: Option<&Streamed>) -> Option<Clip> {
    let Some(url) = url_of(input) else {
        let bytes = input.read_all().ok()?;
        return open(&bytes, &mime(input)).await.ok().map(|h| Clip(h, None));
    };
    let stream = stream.cloned();
    let report: Report = Closure::new(move |ahead: JsValue, waiting, complete, ranges: js_sys::Float32Array| {
        if let Some(s) = stream.as_ref().and_then(std::sync::Weak::upgrade) {
            let buffered = ranges.to_vec().chunks_exact(2).map(|r| (r[0], r[1])).collect();
            s.report(ahead.as_f64(), waiting, complete, buffered);
        }
    });
    match open_url(&url, report.as_ref()).await {
        Ok(h) => Some(Clip(h, Some(report))),
        Err(_) => None,
    }
}

/// The canvas's RGBA as the BGRA a frame carries.
fn frame(h: &JsValue, (w, hgt): (u32, u32)) -> Option<image::RgbaImage> {
    let mut px = grab(h, w, hgt).to_vec();
    for p in px.chunks_exact_mut(4) {
        p.swap(0, 2);
    }
    image::RgbaImage::from_raw(w, hgt, px)
}

/// The clip's size, length and the frame at `at`, made for a box `within` device pixels.
pub async fn probe(input: AudioInput, within: (f32, f32), at: u64) -> Option<Info> {
    let clip = load(&input, None).await?;
    let i = info(&clip.0);
    let (w, h) = (i.get(0).as_f64()? as u32, i.get(1).as_f64()? as u32);
    if w == 0 || h == 0 {
        return None;
    }
    if at > 0 {
        seek(&clip.0, at as f64).await;
    }
    let poster = frame(&clip.0, super::pixels_in(within, w, h)).map(|f| Arc::new(RenderImage::new(vec![image::Frame::new(f)])));
    Some(Info {
        w,
        h,
        duration: i.get(2).as_f64().unwrap_or(0.) as u64,
        audio: i.get(3).as_bool().unwrap_or(true),
        poster,
    })
}

/// Frames from `from` on, as the native decoders send them: a full queue holds the player.
pub async fn decode(input: AudioInput, stream: Option<Streamed>, target: Target, from: u64, cmds: Receiver<Cmd>, out: SyncSender<Out>) {
    let failed = || {
        if let Some(s) = stream.as_ref().and_then(std::sync::Weak::upgrade) {
            s.fail(crate::t::embed_video_stopped_loading().into());
        }
    };
    let Some(clip) = load(&input, stream.as_ref()).await else { return failed() };
    let h = &clip.0;
    let mut epoch = 0;
    let mut start = Some(from);
    let mut held = None;
    // A drag: each target shows once and holds.
    let mut scrubbing = false;
    loop {
        // Only the newest word counts.
        let mut got = held.take().map_or_else(|| cmds.try_recv(), Ok);
        loop {
            match got {
                Ok(Cmd::Seek(ms, e)) => (epoch, start, scrubbing) = (e, Some(ms), false),
                Ok(Cmd::Scrub(ms, e)) => (epoch, start, scrubbing) = (e, Some(ms), true),
                Ok(Cmd::Stop) | Err(TryRecvError::Disconnected) => return,
                Err(TryRecvError::Empty) => break,
            }
            got = cmds.try_recv();
        }
        if scrubbing && start.is_none() {
            vector_core::rt::time::sleep(Duration::from_millis(8)).await;
            continue;
        }
        let reached = start.filter(|_| scrubbing);
        let (pts, image) = if let Some(ms) = start.take() {
            pause(h);
            if clip.1.is_none() {
                seek(h, ms as f64).await;
            } else {
                seek_to(h, ms as f64);
                while !settled(h) && held.is_none() {
                    if broken(h) {
                        return failed();
                    }
                    match cmds.try_recv() {
                        Ok(c) => held = Some(c),
                        Err(TryRecvError::Disconnected) => return,
                        Err(TryRecvError::Empty) => vector_core::rt::time::sleep(Duration::from_millis(16)).await,
                    }
                }
                if held.is_some() {
                    continue;
                }
            }
            (ms, frame(h, target.get()))
        } else {
            play(h);
            let t = next(h).await.as_f64().unwrap_or(-1.);
            if t == -2. {
                if broken(h) {
                    return failed();
                }
                continue;
            }
            if t < 0. {
                if out.send(Out::End { epoch }).is_err() {
                    return;
                }
                // Ended: wait for a seek back or the end of the clip.
                loop {
                    match cmds.try_recv() {
                        Ok(c @ (Cmd::Seek(..) | Cmd::Scrub(..))) => {
                            held = Some(c);
                            break;
                        }
                        Ok(Cmd::Stop) | Err(TryRecvError::Disconnected) => return,
                        Err(TryRecvError::Empty) => vector_core::rt::time::sleep(Duration::from_millis(30)).await,
                    }
                }
                continue;
            }
            (t as u64, frame(h, target.get()))
        };
        let Some(image) = image else { continue };
        let mut item = Out::Frame { epoch, pts, image: Frame::Rgba(image) };
        loop {
            match out.try_send(item) {
                Ok(()) => break,
                Err(TrySendError::Disconnected(_)) => return,
                Err(TrySendError::Full(back)) => {
                    pause(h);
                    match cmds.try_recv() {
                        // A seek or stop: handled at the top, this frame is stale.
                        Ok(c) => {
                            held = Some(c);
                            break;
                        }
                        Err(TryRecvError::Disconnected) => return,
                        Err(TryRecvError::Empty) => {}
                    }
                    item = back;
                    vector_core::rt::time::sleep(Duration::from_millis(8)).await;
                }
            }
        }
        if let Some(ms) = reached {
            // A full queue drains within a draw; the bar polls until this arrives.
            while let Err(TrySendError::Full(_)) = out.try_send(Out::Reached { epoch, ms }) {
                vector_core::rt::time::sleep(Duration::from_millis(8)).await;
            }
        }
    }
}
