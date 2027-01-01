//! Vector Web: the page plays, records and places calls, so the native engine's entry points
//! answer "not here" until the browser engine is wired behind them.

const UNAVAILABLE: &str = "not available on Vector Web yet"; // i18n-exempt: developer error

pub mod audio_engine {
    use std::sync::Arc;

    pub enum AudioInput {
        File(std::path::PathBuf),
        Held(Arc<dyn vector_core::media::MediaSource>),
    }

    impl AudioInput {
        pub fn resolve(path_or_ref: &str) -> Result<Self, String> {
            Ok(Self::File(path_or_ref.into()))
        }

        pub fn open(&self) -> Result<Box<dyn symphonia::core::io::MediaSource>, String> {
            use std::io::Read;
            match self {
                AudioInput::File(path) => Ok(Box::new(std::fs::File::open(path).map_err(|e| format!("open: {e}"))?)),
                AudioInput::Held(src) => {
                    let mut bytes = Vec::new();
                    vector_core::media::reader(src.clone()).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
                    Ok(Box::new(std::io::Cursor::new(bytes)))
                }
            }
        }

        pub fn is_remote(&self) -> bool {
            matches!(self, AudioInput::Held(src) if src.remote())
        }

        pub fn read_all(&self) -> Result<Vec<u8>, String> {
            use std::io::Read;
            let mut bytes = Vec::new();
            self.open()?.read_to_end(&mut bytes).map_err(|e| e.to_string())?;
            Ok(bytes)
        }

        pub fn extension(&self) -> Option<String> {
            match self {
                AudioInput::File(path) => path.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase),
                AudioInput::Held(src) => Some(vector_core::crypto::extension_from_mime(src.mime())).filter(|e| !e.is_empty()),
            }
        }
    }

    pub struct AudioLoadResult {
        pub id: u32,
        pub duration_ms: u64,
        pub waveform_fps: u8,
        pub bins: u8,
    }

    /// The page's players, one `<audio>` each over a blob of the bytes: the same engine
    /// v0.5.2 ran, so a page that plays there plays here. Main thread only.
    #[wasm_bindgen::prelude::wasm_bindgen(inline_js = r#"
const FPS = 30, BINS = 64, FFT = 1024;
const players = new Map();
let next = 1, sink = null, decoder = null;
export function set_sink(f) { sink = f; }
function fft(re, im) {
    const n = re.length;
    for (let i = 1, j = 0; i < n; i++) {
        let bit = n >> 1;
        for (; j & bit; bit >>= 1) j ^= bit;
        j ^= bit;
        if (i < j) { [re[i], re[j]] = [re[j], re[i]]; [im[i], im[j]] = [im[j], im[i]]; }
    }
    for (let len = 2; len <= n; len <<= 1) {
        const ang = (-2 * Math.PI) / len, wr = Math.cos(ang), wi = Math.sin(ang);
        for (let i = 0; i < n; i += len) {
            let cr = 1, ci = 0;
            for (let k = 0; k < len / 2; k++) {
                const a = i + k, b = a + len / 2;
                const tr = re[b] * cr - im[b] * ci, ti = re[b] * ci + im[b] * cr;
                re[b] = re[a] - tr; im[b] = im[a] - ti;
                re[a] += tr; im[a] += ti;
                [cr, ci] = [cr * wr - ci * wi, cr * wi + ci * wr];
            }
        }
    }
}
// Log-spaced bands from 60 Hz to 12 kHz, 0-255 over an 80 dB range: the desktop's bars.
function waveform(buffer) {
    const sr = buffer.sampleRate, mono = new Float32Array(buffer.length);
    for (let c = 0; c < buffer.numberOfChannels; c++) {
        const d = buffer.getChannelData(c);
        for (let i = 0; i < d.length; i++) mono[i] += d[i] / buffer.numberOfChannels;
    }
    const edges = Array.from({ length: BINS + 1 }, (_, i) => Math.min(FFT / 2, Math.max(1, Math.round((60 * Math.pow(12000 / 60, i / BINS)) / (sr / FFT)))));
    const hop = sr / FPS, frames = Math.max(1, Math.floor(mono.length / hop));
    const out = new Uint8Array(frames * BINS), re = new Float64Array(FFT), im = new Float64Array(FFT);
    for (let f = 0; f < frames; f++) {
        const start = Math.floor(f * hop);
        for (let i = 0; i < FFT; i++) {
            re[i] = (mono[start + i] || 0) * (0.5 - 0.5 * Math.cos((2 * Math.PI * i) / (FFT - 1)));
            im[i] = 0;
        }
        fft(re, im);
        for (let b = 0; b < BINS; b++) {
            let peak = 0;
            for (let k = edges[b]; k <= Math.max(edges[b], edges[b + 1] - 1); k++) peak = Math.max(peak, Math.hypot(re[k], im[k]));
            const db = 20 * Math.log10(peak / (FFT / 4) + 1e-9);
            out[f * BINS + b] = Math.max(0, Math.min(255, Math.round(((db + 80) / 80) * 255)));
        }
    }
    let bin = '';
    for (let i = 0; i < out.length; i += 0x8000) bin += String.fromCharCode(...out.subarray(i, i + 0x8000));
    return btoa(bin);
}
async function analyse(id, bytes) {
    try {
        // Offline: a live context would hold an audio session, which on iOS pauses other apps.
        decoder ??= new OfflineAudioContext(1, 1, 44100);
        const buffer = await decoder.decodeAudioData(bytes.buffer);
        if (!players.has(id)) return;
        sink?.('audio_duration', JSON.stringify({ id, duration_ms: Math.round(buffer.duration * 1000) }));
        sink?.('audio_waveform', JSON.stringify({ id, waveform: waveform(buffer), waveform_fps: FPS, bins: BINS }));
    } catch {}
}
function element(url) {
    return new Promise((resolve, reject) => {
        const el = new Audio();
        el.preload = 'metadata';
        el.onloadedmetadata = () => resolve(el);
        el.onerror = () => reject('Failed to load audio');
        el.src = url;
    });
}
const ms = (el) => Math.round(((el.currentTime || 0) * 1000) / (el.playbackRate || 1));
const duration = (el) => (Number.isFinite(el.duration) ? Math.round(el.duration * 1000) : 0);
// Ogg Opus where the browser cannot play it: demuxed here and decoded by WebCodecs into a WAV.
const isOgg = (b) => b.length > 36 && b[0] === 0x4f && b[1] === 0x67 && b[2] === 0x67 && b[3] === 0x53;
async function opusToWav(b) {
    const packets = [];
    let at = 0, head = null, carry = [];
    while (at + 27 <= b.length && b[at] === 0x4f) {
        const n = b[at + 26];
        let body = at + 27 + n;
        for (let i = 0; i < n; i++) {
            const len = b[at + 27 + i];
            carry.push(b.subarray(body, body + len));
            body += len;
            if (len < 255) {
                const out = new Uint8Array(carry.reduce((a, c) => a + c.length, 0));
                let o = 0;
                for (const c of carry) { out.set(c, o); o += c.length; }
                carry = [];
                packets.push(out);
            }
        }
        at = body;
    }
    head = packets[0];
    if (!head || String.fromCharCode(...head.subarray(0, 8)) !== 'OpusHead') throw 'not opus';
    const channels = head[9], preSkip = head[10] | (head[11] << 8);
    const pcm = [];
    const dec = new AudioDecoder({ output: (d) => {
        const f = new Float32Array(d.numberOfFrames * channels);
        for (let c = 0; c < channels; c++) {
            const plane = new Float32Array(d.numberOfFrames);
            d.copyTo(plane, { planeIndex: c, format: 'f32-planar' });
            for (let i = 0; i < plane.length; i++) f[i * channels + c] = plane[i];
        }
        pcm.push(f);
        d.close();
    }, error: () => {} });
    dec.configure({ codec: 'opus', sampleRate: 48000, numberOfChannels: channels, description: head });
    packets.slice(2).forEach((p, i) => dec.decode(new EncodedAudioChunk({ type: 'key', timestamp: i * 20000, data: p })));
    await dec.flush();
    dec.close();
    const all = new Float32Array(pcm.reduce((a, c) => a + c.length, 0));
    let o = 0;
    for (const c of pcm) { all.set(c, o); o += c.length; }
    const body = all.subarray(preSkip * channels);
    const wav = new DataView(new ArrayBuffer(44 + body.length * 2));
    const tag = (at, t) => [...t].forEach((ch, i) => wav.setUint8(at + i, ch.charCodeAt(0)));
    tag(0, 'RIFF'); wav.setUint32(4, 36 + body.length * 2, true); tag(8, 'WAVEfmt ');
    wav.setUint32(16, 16, true); wav.setUint16(20, 1, true); wav.setUint16(22, channels, true);
    wav.setUint32(24, 48000, true); wav.setUint32(28, 48000 * channels * 2, true);
    wav.setUint16(32, channels * 2, true); wav.setUint16(34, 16, true); tag(36, 'data'); wav.setUint32(40, body.length * 2, true);
    for (let i = 0; i < body.length; i++) wav.setInt16(44 + i * 2, Math.max(-1, Math.min(1, body[i])) * 32767, true);
    return new Uint8Array(wav.buffer);
}
let oggOpus = null;
async function playable(bytes, mime) {
    if (!isOgg(bytes)) return [bytes, mime];
    // A .opus file's own type is one some browsers refuse for the Ogg it is.
    mime = 'audio/ogg';
    if (typeof AudioDecoder !== 'function') return [bytes, mime];
    oggOpus ??= new Audio().canPlayType('audio/ogg; codecs=opus') !== '';
    if (oggOpus) return [bytes, mime];
    try { return [await opusToWav(bytes), 'audio/wav']; } catch { return [bytes, mime]; }
}
// Copied out of the module's memory: a Blob refuses a view of shared memory.
export async function load(view, mime, waves) {
    let bytes;
    [bytes, mime] = await playable(view.slice(), mime);
    const url = URL.createObjectURL(new Blob([bytes], { type: mime }));
    let el;
    try { el = await element(url); } catch (e) { URL.revokeObjectURL(url); throw e; }
    el.preload = 'auto';
    const id = next++;
    players.set(id, { el, url, used: performance.now() });
    el.onended = () => sink?.('audio_ended', JSON.stringify({ id }));
    if (waves) analyse(id, bytes);
    return [id, duration(el)];
}
export async function load_url(url) {
    const el = await element(url);
    el.preload = 'auto';
    const id = next++;
    players.set(id, { el, url, used: performance.now() });
    el.onended = () => sink?.('audio_ended', JSON.stringify({ id }));
    return [id, duration(el)];
}
export async function probe_url(url) {
    try {
        const el = await element(url);
        const ms = duration(el);
        el.removeAttribute('src');
        el.load();
        return ms;
    } catch { return 0; }
}
export async function probe(view, mime) {
    let bytes;
    [bytes, mime] = await playable(view.slice(), mime);
    const url = URL.createObjectURL(new Blob([bytes], { type: mime }));
    try { return duration(await element(url)); } catch { return 0; } finally { URL.revokeObjectURL(url); }
}
export function play(id) {
    const p = players.get(id);
    if (!p) return -1;
    p.used = performance.now();
    p.el.play().catch(() => {});
    return ms(p.el);
}
export function pause(id) {
    const p = players.get(id);
    if (!p) return -1;
    p.el.pause();
    return ms(p.el);
}
export function position(id) { const p = players.get(id); return p ? ms(p.el) : -1; }
// Positions are the track's at its rate, as the desktop's stretched tracks count them.
export function seek(id, at) { const p = players.get(id); if (p) p.el.currentTime = (at * p.el.playbackRate) / 1000; }
export function rate(id, r) {
    const p = players.get(id);
    if (!p) return;
    p.el.preservesPitch = true;
    p.el.playbackRate = r;
}
export function volume(id, v) { const p = players.get(id); if (p) p.el.volume = Math.max(0, Math.min(1, v)); }
export function stop(id) {
    const p = players.get(id);
    if (!p) return;
    p.el.pause();
    p.el.removeAttribute('src');
    p.el.load();
    URL.revokeObjectURL(p.url);
    players.delete(id);
}
export function stop_all() { for (const id of [...players.keys()]) stop(id); }
// Paused players a minute idle hold their whole file for nothing: a play loads them again.
export function evict_idle() {
    let n = 0;
    const now = performance.now();
    for (const [id, p] of players) if (p.el.paused && now - p.used > 60000) { stop(id); n++; }
    return n;
}
"#)]
    extern "C" {
        #[wasm_bindgen(js_name = set_sink)]
        fn js_set_sink(f: &wasm_bindgen::JsValue);
        #[wasm_bindgen(catch, js_name = load)]
        async fn js_load(view: &[u8], mime: &str, waves: bool) -> Result<wasm_bindgen::JsValue, wasm_bindgen::JsValue>;
        #[wasm_bindgen(js_name = rate)]
        fn js_rate(id: u32, r: f32);
        #[wasm_bindgen(catch, js_name = load_url)]
        async fn js_load_url(url: &str) -> Result<wasm_bindgen::JsValue, wasm_bindgen::JsValue>;
        #[wasm_bindgen(js_name = probe_url)]
        async fn js_probe_url(url: &str) -> wasm_bindgen::JsValue;
        #[wasm_bindgen(js_name = probe)]
        async fn js_probe(view: &[u8], mime: &str) -> wasm_bindgen::JsValue;
        #[wasm_bindgen(js_name = play)]
        fn js_play(id: u32) -> f64;
        #[wasm_bindgen(js_name = pause)]
        fn js_pause(id: u32) -> f64;
        #[wasm_bindgen(js_name = position)]
        fn js_position(id: u32) -> f64;
        #[wasm_bindgen(js_name = seek)]
        fn js_seek(id: u32, at: f64);
        #[wasm_bindgen(js_name = volume)]
        fn js_volume(id: u32, v: f32);
        #[wasm_bindgen(js_name = stop)]
        fn js_stop(id: u32);
        #[wasm_bindgen(js_name = stop_all)]
        fn js_stop_all();
        #[wasm_bindgen(js_name = evict_idle)]
        fn js_evict_idle() -> u32;
    }


    const FPS: u8 = 30;
    const BINS: u8 = 64;

    /// Where the players' `audio_*` events go: set once, from the main thread.
    pub fn set_sink(sink: fn(&str, serde_json::Value)) {
        let f = wasm_bindgen::closure::Closure::<dyn Fn(String, String)>::new(move |name: String, json: String| {
            if let Ok(v) = serde_json::from_str(&json) {
                sink(&name, v);
            }
        });
        js_set_sink(f.as_ref());
        f.forget();
    }

    fn mime_of(input: &AudioInput) -> String {
        match input {
            AudioInput::Held(src) => src.mime().to_string(),
            AudioInput::File(_) => input
                .extension()
                .map(|e| vector_core::crypto::mime_from_extension(&e).to_string())
                .unwrap_or_default(),
        }
    }

    fn url_of(input: &AudioInput) -> Option<&str> {
        match input {
            AudioInput::Held(src) => src.url(),
            AudioInput::File(_) => None,
        }
    }

    fn found(at: f64) -> Result<u64, String> {
        if at < 0. { Err(super::UNAVAILABLE.into()) } else { Ok(at as u64) }
    }

    pub struct AudioEngine;

    static ENGINE: AudioEngine = AudioEngine;

    impl AudioEngine {
        pub fn init() {}

        pub fn get() -> Result<&'static AudioEngine, String> {
            Ok(&ENGINE)
        }

        /// Load `input` into a player: its bytes must already be in memory.
        pub async fn load(&self, input: &AudioInput) -> Result<AudioLoadResult, String> {
            match url_of(input) {
                Some(url) => self.open_url(url).await,
                None => self.load_bytes(input.read_all()?, &mime_of(input)).await,
            }
        }

        /// A video's sound: no waveform, which would decode the whole file again.
        pub async fn load_track(&self, input: &AudioInput) -> Result<u32, String> {
            match url_of(input) {
                Some(url) => self.open_url(url).await,
                None => self.open(input.read_all()?, &mime_of(input), false).await,
            }
            .map(|r| r.id)
        }

        pub async fn load_bytes(&self, bytes: Vec<u8>, mime: &str) -> Result<AudioLoadResult, String> {
            self.open(bytes, mime, true).await
        }

        /// How fast `id` plays, its pitch kept; positions stay in its own time at that rate.
        pub fn set_rate(&self, id: u32, rate: f32) {
            js_rate(id, rate);
        }

        async fn open(&self, bytes: Vec<u8>, mime: &str, waves: bool) -> Result<AudioLoadResult, String> {
            Self::loaded(js_load(&bytes, mime, waves).await)
        }

        /// A stream: no waveform, which would need all of it.
        async fn open_url(&self, url: &str) -> Result<AudioLoadResult, String> {
            Self::loaded(js_load_url(url).await)
        }

        fn loaded(r: Result<wasm_bindgen::JsValue, wasm_bindgen::JsValue>) -> Result<AudioLoadResult, String> {
            let r = r.map_err(|e| e.as_string().unwrap_or_else(|| "Failed to load audio".into()))?; // i18n-exempt: developer error
            let r = js_sys::Array::from(&r);
            Ok(AudioLoadResult {
                id: r.get(0).as_f64().unwrap_or(0.) as u32,
                duration_ms: r.get(1).as_f64().unwrap_or(0.) as u64,
                waveform_fps: FPS,
                bins: BINS,
            })
        }

        pub fn stop(&self, id: u32) -> Result<(), String> {
            js_stop(id);
            Ok(())
        }

        pub fn stop_all(&self) -> Result<(), String> {
            js_stop_all();
            Ok(())
        }

        pub fn gain(&self) -> f32 {
            1.0
        }

        pub fn set_gain(&self, _g: f32) {}

        pub fn evict_idle(&self) -> usize {
            js_evict_idle() as usize
        }

        pub fn load_from_file(&self, _input: &AudioInput) -> Result<AudioLoadResult, String> {
            Err(super::UNAVAILABLE.into())
        }

        pub fn load_from_samples(&self, _samples: Vec<f32>, _sample_rate: u32) -> Result<AudioLoadResult, String> {
            Err(super::UNAVAILABLE.into())
        }

        pub fn play(&self, id: u32) -> Result<u64, String> {
            found(js_play(id))
        }

        pub fn pause(&self, id: u32) -> Result<u64, String> {
            found(js_pause(id))
        }

        pub fn seek(&self, id: u32, position_ms: u64) -> Result<(), String> {
            js_seek(id, position_ms as f64);
            Ok(())
        }

        pub fn set_volume(&self, id: u32, volume: f32) -> Result<(), String> {
            js_volume(id, volume);
            Ok(())
        }

        pub fn play_oneshot(&self, _samples: Vec<f32>, _sample_rate: u32) -> Result<(), String> {
            Err(super::UNAVAILABLE.into())
        }

        pub fn get_position(&self, id: u32) -> Result<u64, String> {
            found(js_position(id))
        }
    }

    /// The length a player would report for `input`, read from its bytes in memory.
    pub async fn probe(input: &AudioInput) -> u64 {
        if let Some(url) = url_of(input) {
            return js_probe_url(url).await.as_f64().unwrap_or(0.) as u64;
        }
        let Ok(bytes) = input.read_all() else { return 0 };
        js_probe(&bytes, &mime_of(input)).await.as_f64().unwrap_or(0.) as u64
    }

    pub fn probe_duration(_input: &AudioInput) -> Result<u64, String> {
        Err(super::UNAVAILABLE.into())
    }
}

pub mod voice {
    use std::sync::Mutex;

    use wasm_bindgen::prelude::*;

    pub use super::audio_engine::AudioLoadResult;

    /// The desktop's voice-message rate and bitrate, so both send the same file.
    const RATE: u32 = 48000;
    const FRAME: usize = 960;
    const KBPS: u32 = 64;

    pub struct PendingRecording {
        pub samples: Vec<i16>,
        pub source_id: u32,
    }

    impl PendingRecording {
        /// Ogg Opus through WebCodecs, else a WAV where the browser has no Opus encoder.
        pub async fn encode(&self) -> Result<(Vec<u8>, &'static str), String> {
            let floats: Vec<f32> = self.samples.iter().map(|&s| s as f32 / 32768.).collect();
            let encoded = js_encode(js_sys::Float32Array::from(&floats[..]), RATE, KBPS * 1000).await;
            let Some(out) = encoded.ok().filter(|v| !v.is_null() && !v.is_undefined()) else {
                return Ok((wav(&self.samples, RATE)?, "wav"));
            };
            let out = js_sys::Array::from(&out);
            let pre_skip = out.get(0).as_f64().unwrap_or(0.) as u16;
            let packets: Vec<Vec<u8>> = out.iter().skip(1).map(|p| js_sys::Uint8Array::from(p).to_vec()).collect();
            if packets.is_empty() {
                return Ok((wav(&self.samples, RATE)?, "wav"));
            }
            Ok(crate::voice_opus::pack(&packets, pre_skip, self.samples.len()))
        }
    }

    fn wav(samples: &[i16], rate: u32) -> Result<Vec<u8>, String> {
        let len = u32::try_from(samples.len() * 2).ok().filter(|&n| n <= u32::MAX - 36).ok_or("recording too long for WAV")?; // i18n-exempt: developer error
        let mut out = Vec::with_capacity(44 + len as usize);
        out.extend_from_slice(b"RIFF");
        out.extend_from_slice(&(36 + len).to_le_bytes());
        out.extend_from_slice(b"WAVEfmt ");
        out.extend_from_slice(&16u32.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&rate.to_le_bytes());
        out.extend_from_slice(&(rate * 2).to_le_bytes());
        out.extend_from_slice(&2u16.to_le_bytes());
        out.extend_from_slice(&16u16.to_le_bytes());
        out.extend_from_slice(b"data");
        out.extend_from_slice(&len.to_le_bytes());
        for s in samples {
            out.extend_from_slice(&s.to_le_bytes());
        }
        Ok(out)
    }

    /// Linear resampling: speech, where the rates are close and the band is narrow.
    fn resample(input: &[f32], from: u32, to: u32) -> Vec<f32> {
        if from == to || input.is_empty() {
            return input.to_vec();
        }
        let ratio = from as f64 / to as f64;
        let len = (input.len() as f64 / ratio) as usize;
        (0..len)
            .map(|i| {
                let pos = i as f64 * ratio;
                let (i0, t) = (pos as usize, (pos - pos.floor()) as f32);
                let a = input.get(i0).copied().unwrap_or(0.);
                let b = input.get(i0 + 1).copied().unwrap_or(a);
                a * (1. - t) + b * t
            })
            .collect()
    }

    #[wasm_bindgen(inline_js = r#"
let ctx = null, live = null;
// Inside the press: iOS starts an audio context only from a gesture.
export function prime() {
    try {
        ctx ??= new AudioContext();
        if (ctx.state !== 'running') ctx.resume().catch(() => {});
    } catch {}
}
export async function start() {
    // Absent where the browser keeps media from pages (Tor Browser) or outside a secure context.
    if (!navigator.mediaDevices?.getUserMedia) throw 'This browser keeps the microphone off for websites';
    let stream;
    try {
        stream = await navigator.mediaDevices.getUserMedia({ audio: { echoCancellation: true, noiseSuppression: true } });
    } catch (e) {
        if (e?.name === 'NotAllowedError' || e?.name === 'SecurityError') throw 'MIC_DENIED';
        if (e?.name === 'NotFoundError') throw 'No microphone was found';
        throw String(e?.message ?? e);
    }
    prime();
    const src = ctx.createMediaStreamSource(stream);
    const proc = ctx.createScriptProcessor(4096, 1, 1);
    const chunks = [];
    proc.onaudioprocess = (e) => chunks.push(new Float32Array(e.inputBuffer.getChannelData(0)));
    src.connect(proc);
    proc.connect(ctx.destination);
    live?.end();
    live = {
        chunks,
        end() {
            proc.disconnect();
            src.disconnect();
            stream.getTracks().forEach((t) => t.stop());
        },
    };
}
// The take, joined, and the rate it was captured at.
export function stop() {
    const r = live;
    if (!r) return null;
    live = null;
    r.end();
    const out = new Float32Array(r.chunks.reduce((n, c) => n + c.length, 0));
    let o = 0;
    for (const c of r.chunks) { out.set(c, o); o += c.length; }
    return [out, ctx.sampleRate];
}
export function cancel() { live?.end(); live = null; }
// [pre_skip, ...packets] for a mono take, or null where the browser cannot encode Opus.
export async function encode(samples, rate, bitrate) {
    if (typeof AudioEncoder !== 'function' || typeof AudioData !== 'function') return null;
    const config = { codec: 'opus', sampleRate: rate, numberOfChannels: 1, bitrate, bitrateMode: 'variable', opus: { application: 'audio', frameDuration: 20000 } };
    try {
        if (!(await AudioEncoder.isConfigSupported(config)).supported) return null;
        const packets = [];
        let preSkip = 312, failed = false;
        const enc = new AudioEncoder({
            output: (chunk, meta) => {
                const d = meta?.decoderConfig?.description;
                if (d && d.byteLength >= 12 && packets.length === 0) preSkip = new DataView(d.buffer ?? d, d.byteOffset ?? 0).getUint16(10, true);
                const b = new Uint8Array(chunk.byteLength);
                chunk.copyTo(b);
                packets.push(b);
            },
            error: () => { failed = true; },
        });
        enc.configure(config);
        // Trailing silence flushes the encoder's delay so the last words are whole.
        const padded = new Float32Array(samples.length + 960);
        padded.set(samples);
        for (let at = 0; at < padded.length; at += rate) {
            const part = padded.subarray(at, Math.min(at + rate, padded.length));
            enc.encode(new AudioData({ format: 'f32', sampleRate: rate, numberOfFrames: part.length, numberOfChannels: 1, timestamp: Math.round(at / rate * 1e6), data: part }));
        }
        await enc.flush();
        enc.close();
        return failed || !packets.length ? null : [preSkip, ...packets];
    } catch { return null; }
}
"#)]
    extern "C" {
        #[wasm_bindgen(js_name = prime)]
        fn js_prime();
        #[wasm_bindgen(catch, js_name = start)]
        async fn js_start() -> Result<JsValue, JsValue>;
        #[wasm_bindgen(js_name = stop)]
        fn js_stop() -> JsValue;
        #[wasm_bindgen(js_name = cancel)]
        fn js_cancel();
        #[wasm_bindgen(catch, js_name = encode)]
        async fn js_encode(samples: js_sys::Float32Array, rate: u32, bitrate: u32) -> Result<JsValue, JsValue>;
    }

    pub struct AudioRecorder {
        pending: Mutex<Option<PendingRecording>>,
    }

    static RECORDER: AudioRecorder = AudioRecorder { pending: Mutex::new(None) };

    impl AudioRecorder {
        pub fn global() -> &'static AudioRecorder {
            &RECORDER
        }

        /// Wake the page's audio from the press that starts a recording.
        pub fn prime(&self) {
            js_prime();
        }

        /// Start capturing; asks for the microphone the first time.
        pub async fn start_capture(&self) -> Result<(), String> {
            self.cancel();
            js_start().await.map(|_| ()).map_err(|e| e.as_string().unwrap_or_else(|| super::UNAVAILABLE.into()))
        }

        pub fn start(&self) -> Result<(), String> {
            Err(super::UNAVAILABLE.into())
        }

        pub fn cancel(&self) {
            js_cancel();
            let pending = self.pending.lock().unwrap_or_else(|e| e.into_inner()).take();
            if let (Some(p), Ok(e)) = (pending, super::audio_engine::AudioEngine::get()) {
                let _ = e.stop(p.source_id);
            }
        }

        /// Stop capturing and load the take for its preview.
        pub async fn finish(&self) -> Result<AudioLoadResult, String> {
            let take = js_stop();
            if take.is_null() {
                return Err("Not recording".into()); // i18n-exempt: developer error
            }
            let take = js_sys::Array::from(&take);
            let captured = js_sys::Float32Array::from(take.get(0)).to_vec();
            let rate = take.get(1).as_f64().unwrap_or(48000.) as u32;
            let samples: Vec<i16> = resample(&captured, rate, RATE)
                .into_iter()
                .map(|s| (s.clamp(-1., 1.) * 32767.) as i16)
                .collect();
            let loaded = super::audio_engine::AudioEngine::get()?.load_bytes(wav(&samples, RATE)?, "audio/wav").await?;
            *self.pending.lock().unwrap_or_else(|e| e.into_inner()) = Some(PendingRecording { samples, source_id: loaded.id });
            Ok(loaded)
        }

        pub fn stop(&self) -> Result<AudioLoadResult, String> {
            Err(super::UNAVAILABLE.into())
        }

        pub fn take_pending(&self) -> Option<PendingRecording> {
            self.pending.lock().unwrap_or_else(|e| e.into_inner()).take()
        }

        pub fn pending_for_whisper(&self) -> Result<Vec<f32>, String> {
            let pending = self.pending.lock().unwrap_or_else(|e| e.into_inner());
            let p = pending.as_ref().ok_or("No pending recording")?; // i18n-exempt: developer error
            let floats: Vec<f32> = p.samples.iter().map(|&s| s as f32 / 32768.).collect();
            Ok(resample(&floats, RATE, 16000))
        }
    }
}

/// Whisper in the page's workers (`web/whisper.js`), under the native module's names.
pub mod whisper {
    use std::sync::Mutex;
    use wasm_bindgen::prelude::*;

    /// Whisper writes a non-speech sound as `[Applause]`, `(banging)` or `*dog barks*`.
    pub fn is_sound_tag(text: &str) -> bool {
        let t = text.trim().trim_end_matches(['.', '!']);
        let wrapped = |open: char, close: char| t.len() > 2 && t.starts_with(open) && t.ends_with(close) && !t[1..t.len() - 1].contains([open, close]);
        wrapped('[', ']') || wrapped('(', ')') || wrapped('*', '*') || t.starts_with('♪') || t.starts_with('♫')
    }

    #[derive(serde::Deserialize, Clone)]
    pub struct TranscriptionSection {
        pub text: String,
        pub at: i64,
        pub confidence: f32,
        #[serde(default)]
        pub tokens: Vec<TimedText>,
    }

    #[derive(serde::Deserialize, Clone)]
    pub struct TimedText {
        pub text: String,
        pub at: i64,
    }

    #[derive(serde::Deserialize, Clone)]
    pub struct TranscriptionResult {
        pub sections: Vec<TranscriptionSection>,
        pub lang: String,
        pub language: String,
        pub confidence: f32,
    }

    pub struct WhisperModel {
        pub name: &'static str,
        pub display_name: &'static str,
        pub acft: bool,
        pub size: usize,
        pub ram_required: usize,
        pub supports_translate: bool,
    }

    /// Android's pair: the browser runs Whisper on a phone's budget.
    pub const MODELS: [WhisperModel; 2] = [
        WhisperModel { name: "base", display_name: "Good Quality - Fast", acft: true, size: 74, ram_required: 400, supports_translate: false },
        WhisperModel { name: "small", display_name: "Best Quality - Moderate", acft: true, size: 244, ram_required: 770, supports_translate: true },
    ];

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_namespace = __vectorWhisper, js_name = downloaded)]
        async fn js_downloaded() -> JsValue;
        #[wasm_bindgen(js_namespace = __vectorWhisper, js_name = setProgress)]
        fn js_set_progress(f: &js_sys::Function);
        #[wasm_bindgen(catch, js_namespace = __vectorWhisper, js_name = download)]
        async fn js_download(name: &str) -> Result<JsValue, JsValue>;
        #[wasm_bindgen(js_namespace = __vectorWhisper, js_name = cancel)]
        async fn js_cancel();
        #[wasm_bindgen(js_namespace = __vectorWhisper, js_name = remove)]
        async fn js_remove(name: &str) -> JsValue;
        #[wasm_bindgen(catch, js_namespace = __vectorWhisper, js_name = transcribe)]
        async fn js_transcribe(name: &str, bytes: Option<Vec<u8>>, pcm: Option<Vec<f32>>, translate: bool, acft: bool) -> Result<JsValue, JsValue>;
        #[wasm_bindgen(js_namespace = __vectorWhisper, js_name = memory)]
        fn js_memory() -> f64;
    }

    /// What the page holds whole, read once and kept as downloads and deletes change it.
    static DOWNLOADED: Mutex<Vec<String>> = Mutex::new(Vec::new());

    fn message(e: JsValue) -> String {
        e.dyn_ref::<js_sys::Error>().map(|e| String::from(e.message())).or_else(|| e.as_string()).unwrap_or_default()
    }

    /// Download progress arrives as the native `whisper_download_progress` event, through `sink`.
    pub async fn install(sink: fn(&str, serde_json::Value)) {
        let f = Closure::<dyn Fn(String)>::new(move |json: String| {
            if let Ok(v) = serde_json::from_str(&json) {
                sink("whisper_download_progress", v);
            }
        });
        js_set_progress(f.as_ref().unchecked_ref());
        f.forget();
        refresh().await;
    }

    async fn refresh() {
        let names: Vec<String> = names(js_downloaded().await);
        *DOWNLOADED.lock().unwrap_or_else(|e| e.into_inner()) = names;
    }

    fn names(v: JsValue) -> Vec<String> {
        js_sys::Array::from(&v).iter().filter_map(|n| n.as_string()).collect()
    }

    pub fn is_model_downloaded(model: &str) -> bool {
        DOWNLOADED.lock().unwrap_or_else(|e| e.into_inner()).iter().any(|m| m == model)
    }

    pub async fn download(model: &str) -> Result<(), String> {
        let r = js_download(model).await.map(|_| ()).map_err(message);
        refresh().await;
        r
    }

    pub async fn cancel_download() {
        js_cancel().await;
    }

    pub async fn delete(model: &str) -> bool {
        let gone = js_remove(model).await.as_bool().unwrap_or(false);
        refresh().await;
        gone
    }

    /// Megabytes, or 0 where the browser won't say.
    pub fn memory_mb() -> u64 {
        js_memory() as u64
    }

    /// The audio the page decodes: a file's bytes, or samples already 16 kHz mono.
    #[derive(Clone)]
    pub enum Audio {
        File(Vec<u8>),
        Pcm(Vec<f32>),
    }

    pub async fn transcribe(model: &str, translate: bool, audio: Audio) -> Result<TranscriptionResult, String> {
        let acft = MODELS.iter().any(|m| m.name == model && m.acft);
        let translate = translate && MODELS.iter().any(|m| m.name == model && m.supports_translate);
        let (bytes, pcm) = match audio {
            Audio::File(b) => (Some(b), None),
            Audio::Pcm(p) => (None, Some(p)),
        };
        let json = js_transcribe(model, bytes, pcm, translate, acft).await.map_err(message)?;
        refresh().await;
        serde_json::from_str(&json.as_string().unwrap_or_default()).map_err(|e| e.to_string())
    }
}

pub mod mic_access {
    pub const DENIED: &str = "MIC_DENIED";

    pub async fn ask() -> bool {
        false
    }

    /// The browser asks when the microphone is first opened; a refusal comes back as [`DENIED`].
    pub async fn require() -> Result<(), String> {
        Ok(())
    }

    pub fn open_settings() -> Result<(), String> {
        Err(super::UNAVAILABLE.into())
    }
}

pub mod audio_devices {
    use serde::{Deserialize, Serialize};

    #[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
    pub struct DevicePrefs {
        pub input: Option<String>,
        pub output: Option<String>,
    }

    #[derive(Serialize, Clone, Debug, Default)]
    pub struct DeviceList {
        pub inputs: Vec<String>,
        pub outputs: Vec<String>,
        pub default_input: String,
        pub default_output: String,
        pub prefs: DevicePrefs,
    }

    pub fn prefs() -> DevicePrefs {
        DevicePrefs::default()
    }

    pub fn load() -> DevicePrefs {
        DevicePrefs::default()
    }

    pub fn set(_p: DevicePrefs) -> Result<(), String> {
        Ok(())
    }

    pub fn list() -> DeviceList {
        DeviceList::default()
    }
}

/// Link cards' players: the page is on a real origin, so the provider's embed is framed directly
/// (`web/miniapps.js` hosts it), with that origin for YouTube's widget protocol.
pub mod players {
    use wasm_bindgen::JsValue;

    pub async fn player_url(provider: String, id: String, start: Option<u32>) -> Result<String, String> {
        let youtube = match provider.as_str() {
            "youtube" if is_youtube_id(&id) => true,
            "soundcloud" if is_soundcloud_path(&id) => false,
            _ => return Err("Not a link Vector can play".into()), // i18n-exempt: as the desktop's player says it
        };
        let players_off = vector_core::db::scoped(async { vector_core::synced_prefs::load_settings().players_off }).await;
        // The frame loads outside `vector_core::transport`: a settled Clearnet only.
        if vector_core::transport::preference() != Some(vector_core::transport::Kind::Clearnet) {
            return Err("Video players are off while Vector uses Tor or I2P".into()); // i18n-exempt: as the desktop's player says it
        }
        if players_off {
            return Err("Video players are switched off in Settings".into()); // i18n-exempt: as the desktop's player says it
        }
        if !youtube {
            return Ok(format!(
                "https://w.soundcloud.com/player/?url=https%3A//soundcloud.com/{id}&auto_play=true&visual=false&hide_related=true&show_comments=false&show_reposts=false&show_teaser=false&color=%2359fcb3"
            ));
        }
        let origin = js_sys::Reflect::get(&js_sys::global(), &JsValue::from_str("location"))
            .and_then(|l| js_sys::Reflect::get(&l, &JsValue::from_str("origin")))
            .ok()
            .and_then(|o| o.as_string())
            .unwrap_or_default();
        let origin: String = js_sys::encode_uri_component(&origin).into();
        let start = start.filter(|s| *s > 0).map(|s| format!("&start={s}")).unwrap_or_default();
        Ok(format!("https://www.youtube-nocookie.com/embed/{id}?autoplay=1&playsinline=1&enablejsapi=1&origin={origin}{start}"))
    }

    fn is_youtube_id(id: &str) -> bool {
        id.len() == 11 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    }

    /// `artist/track` or `artist/sets/name`, either with a private link's `s-…` token after it.
    fn is_soundcloud_path(path: &str) -> bool {
        let slug = |s: &str| !s.is_empty() && s.len() <= 255 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
        let mut parts: Vec<&str> = path.split('/').collect();
        if parts.last().is_some_and(|p| p.starts_with("s-") && slug(p)) && parts.len() > 2 {
            parts.pop();
        }
        match parts.as_slice() {
            [artist, track] => slug(artist) && slug(track) && *track != "sets",
            [artist, "sets", name] => slug(artist) && slug(name),
            _ => false,
        }
    }
}

pub mod calls {
    /// The engine's platform holds the track's taker; this hands it links made in process.
    pub mod link {
        pub use vector_core::calls::platform::LinkConn;

        pub fn connect(conn: LinkConn) -> bool {
            crate::web_calls::connect_link(conn)
        }
    }

    /// The page's half (`web/calls.js`): microphone and speaker worklets, Opus through WebCodecs.
    pub mod page {
        use std::future::Future;

        use wasm_bindgen::closure::Closure;
        use wasm_bindgen::prelude::*;

        use crate::web_calls as engine;

        #[wasm_bindgen]
        extern "C" {
            #[wasm_bindgen(js_namespace = __vectorCalls, js_name = setApi)]
            fn set_api(api: &JsValue);
            #[wasm_bindgen(js_namespace = __vectorCalls, js_name = prepare)]
            fn js_prepare(settings: &str) -> js_sys::Promise;
            #[wasm_bindgen(js_namespace = __vectorCalls, js_name = release)]
            fn js_release();
        }

        fn put(obj: &js_sys::Object, name: &str, f: JsValue) {
            let _ = js_sys::Reflect::set(obj, &JsValue::from_str(name), &f);
        }

        /// Hands the page the engine's entry points and the engine the page's.
        pub(super) fn install() {
            let calls = js_sys::Reflect::get(&js_sys::global(), &JsValue::from_str("__vectorCalls")).unwrap_or(JsValue::UNDEFINED);
            if calls.is_undefined() {
                return;
            }
            let api = js_sys::Object::new();
            put(&api, "frame", Closure::<dyn Fn(js_sys::Uint8Array, bool)>::new(|b: js_sys::Uint8Array, ok| engine::call_audio_frame(&b.to_vec(), ok)).into_js_value());
            put(&api, "level", Closure::<dyn Fn(bool, f32)>::new(engine::call_audio_level).into_js_value());
            put(&api, "pull", Closure::<dyn Fn(u32) -> JsValue>::new(engine::call_audio_pull).into_js_value());
            put(&api, "ready", Closure::<dyn Fn(u32, JsValue)>::new(|line: u32, e: JsValue| engine::call_audio_ready(line, e.as_string())).into_js_value());
            put(&api, "starved", Closure::<dyn Fn(u32)>::new(engine::call_audio_starved).into_js_value());
            put(&api, "voiceLevel", Closure::<dyn Fn(u32, f32)>::new(engine::voice_audio_level).into_js_value());
            put(&api, "voicePull", Closure::<dyn Fn(u32, u32) -> JsValue>::new(engine::voice_audio_pull).into_js_value());
            put(&api, "voicePlace", Closure::<dyn Fn(u32, Vec<f32>, Vec<u32>, Vec<f32>, Vec<f32>) -> Vec<f32>>::new(engine::voice_audio_place).into_js_value());
            put(&api, "setMic", Closure::<dyn Fn(bool)>::new(engine::voice_set_mic).into_js_value());
            put(&api, "away", Closure::<dyn Fn(bool)>::new(away).into_js_value());
            set_api(&api);
            if let Ok(sink) = js_sys::Reflect::get(&calls, &JsValue::from_str("sink")) {
                engine::set_call_sink(sink.unchecked_into());
            }
        }

        /// Off screen: the peer is told to wait rather than hang up.
        fn away(hidden: bool) {
            // spawn-detached: an unbound UI call, the equivalent of a Tauri command.
            wasm_bindgen_futures::spawn_local(async move {
                if super::session::snapshot().is_some() {
                    let _ = vector_core::db::scoped(super::session::set_away(hidden)).await;
                }
                vector_core::db::scoped(async move { vector_core::calls::voice::set_away(hidden) }).await;
            });
        }

        /// Called inside the tap that places, answers or joins: the audio context starts now,
        /// the microphone opens after. A refusal comes back as `MIC_DENIED`.
        pub fn prepare() -> impl Future<Output = Result<(), String>> {
            let settings = serde_json::to_string(&vector_core::calls::settings::load()).unwrap_or_default();
            let ready = js_prepare(&settings);
            async move {
                wasm_bindgen_futures::JsFuture::from(ready)
                    .await
                    .map(|_| ())
                    .map_err(|e| e.as_string().unwrap_or_else(|| "The microphone did not start".into())) // i18n-exempt: developer error
            }
        }

        /// The microphone off, for a call that never connected. One that has the audio keeps it:
        /// a refused attempt to start another must not silence it.
        pub fn release() {
            if !vector_core::calls::session::audio_in_use() {
                js_release();
            }
        }
    }

    pub mod session {
        pub use vector_core::calls::session::*;

        pub fn install() {
            crate::web_calls::install();
            super::page::install();
        }

        pub async fn mic_test_start() -> Result<(), String> {
            Err(super::super::UNAVAILABLE.into())
        }

        pub fn mic_test_stop() {}

        pub fn mic_test_level() -> Option<f32> {
            None
        }
    }
}

/// Notifications through the browser: the service worker's where the page has one (an iOS Home
/// Screen app has no `Notification` constructor), else the page's own. Tagged by chat, so a
/// newer message from it replaces the older where the browser replaces by tag.
pub mod native_notify {
    use std::cell::RefCell;

    use wasm_bindgen::prelude::*;

    use crate::notification_data::NotificationData;

    #[wasm_bindgen(inline_js = r#"
const shown = new Map();
let clicked = null;
async function reg() {
    try { return await navigator.serviceWorker?.getRegistration(); } catch { return null; }
}
export function set_clicked(f) { clicked = f; }
export async function present(title, body, tag, chat, message, sender) {
    if (typeof Notification !== 'function' && !navigator.serviceWorker) return;
    if (globalThis.Notification?.permission !== 'granted') return;
    const data = { chat, message, sender };
    const r = await reg();
    if (r) {
        await r.showNotification(title, { body, tag, data, icon: '/icon-192.png' });
        return;
    }
    const n = new Notification(title, { body, tag, data, icon: '/icon-192.png' });
    n.onclick = () => { focus(); n.close(); clicked?.(chat, message); };
    shown.set(n, data);
    n.onclose = () => shown.delete(n);
}
// Closes what matches `key` in `field` ('chat', 'message', 'sender'), or everything for null.
export async function close(field, key) {
    const hit = (d) => field === null || d?.[field] === key;
    for (const [n, d] of shown) if (hit(d)) { n.close(); shown.delete(n); }
    const r = await reg();
    for (const n of (await r?.getNotifications().catch(() => [])) ?? []) if (hit(n.data)) n.close();
}
"#)]
    extern "C" {
        fn set_clicked(f: &Closure<dyn Fn(String, Option<String>)>);
        async fn present(title: &str, body: &str, tag: &str, chat: Option<String>, message: Option<String>, sender: Option<String>);
        async fn close(field: Option<String>, key: &str);
    }

    thread_local! {
        static CLICK: RefCell<Option<Closure<dyn Fn(String, Option<String>)>>> = const { RefCell::new(None) };
    }

    pub fn init<T>(_: &T) {
        CLICK.with(|c| {
            let f = Closure::<dyn Fn(String, Option<String>)>::new(|chat: String, message: Option<String>| {
                if let Some(h) = crate::notify_host::get() {
                    (h.open)(chat, message, None);
                }
            });
            set_clicked(&f);
            *c.borrow_mut() = Some(f);
        });
    }

    pub fn show(data: &NotificationData) -> Result<(), String> {
        let (title, body) = (data.title.clone(), data.body.clone());
        let tag = data.chat_id.clone().unwrap_or_else(|| "vector".into());
        let (chat, message, sender) = (data.chat_id.clone(), data.message_id.clone(), data.sender_npub.clone());
        wasm_bindgen_futures::spawn_local(async move { present(&title, &body, &tag, chat, message, sender).await });
        Ok(())
    }

    fn close_where(field: Option<&str>, key: &str) {
        let (field, key) = (field.map(str::to_string), key.to_string());
        wasm_bindgen_futures::spawn_local(async move { close(field, &key).await });
    }

    pub fn remove_chat(chat_id: &str) {
        close_where(Some("chat"), chat_id);
    }

    pub fn remove_message(message_id: &str) {
        close_where(Some("message"), message_id);
    }

    pub fn remove_sender(npub: &str) {
        close_where(Some("sender"), npub);
    }

    /// One account is on screen at a time: its going takes every notification with it.
    pub fn remove_account(_npub: &str) {
        close_where(None, "");
    }

    /// No reply field on a browser's notification.
    pub fn flush_pending_reply() {}
}
