// Vector Web calls on GPUI: v0.5.2's two halves (web/calls.js in the page, web/calls-media.js
// in the worker) on one thread. The engine (crates/vector-app/media/src/web_calls.rs) owns the datagrams,
// the jitter buffer and the rate ladder; here the microphone and speaker run on AudioWorklets
// and Opus goes through WebCodecs. A browser starts audio only inside a tap, so placing or
// answering a call opens both there. A call and a game's voice run side by side: one microphone,
// encoded once for both, and a speaker each.
(() => {
    'use strict';
    const RATE = 48000;
    const FRAME_US = 20000;
    /** A played frame's length: 960 stereo frames, interleaved left then right. */
    const OUT = 960 * 2;
    /** A slot the speaker asked for that has nothing yet. */
    const NONE = new Float32Array(0);
    const CHIME_WAIT_MS = 1500;

    /** The engine's entry points, handed over by Rust. */
    let api = null;
    let settings = null;
    let ctx = null, worklets = null, mic = null, preparing = null, chimeBuf = null;
    /** WebKit's call output: a media element playing the speaker's stream. */
    let out = null;
    /** The calls sounding now by the engine's line: 0 a 1:1 call, others a voice call each. */
    const lines = new Map();
    /** The microphone's path, and the one encoder every line's peers are sent from. */
    let capture = null, enc = null;
    let micGain = 1, speakerGain = 1, ts = 0, tx = 0, rx = 0, peak = 0;
    let wakeLock = null, wakeAsking = false, closing = 0, reviving = false;
    /** Counts releases: a microphone that opens after one belongs to no call. */
    let era = 0;
    let decodeChannels = 1;
    if (typeof AudioDecoder === 'function') {
        AudioDecoder.isConfigSupported({ codec: 'opus', sampleRate: RATE, numberOfChannels: 2 })
            .then((r) => { if (r.supported) decodeChannels = 2; }, () => {});
    }
    // An iPhone or iPad pauses a web app's microphone whenever it leaves the screen.
    const pausesHidden = CSS.supports('-webkit-touch-callout', 'none');
    let registration = null;
    navigator.serviceWorker?.ready.then((r) => { registration = r; }, () => {});

    const supported = () =>
        typeof AudioEncoder === 'function' && typeof AudioDecoder === 'function'
        && typeof AudioWorkletNode === 'function' && !!navigator.mediaDevices?.getUserMedia;

    function constraints(s) {
        return { audio: { echoCancellation: s?.echo_cancel ?? true, noiseSuppression: s?.noise_suppress ?? true, autoGainControl: s?.auto_gain ?? true, channelCount: 1 } };
    }

    function micMessage(e) {
        if (e?.name === 'NotAllowedError' || e?.name === 'SecurityError') return 'MIC_DENIED';
        if (e?.name === 'NotFoundError') return 'No microphone was found';
        return String(e?.message ?? e);
    }

    function level(pcm) {
        let sum = 0;
        for (let i = 0; i < pcm.length; i++) sum += pcm[i] * pcm[i];
        const rms = Math.sqrt(sum / Math.max(1, pcm.length));
        return rms > 0 ? Math.min(1, Math.max(0, (20 * Math.log10(rms) + 60) / 60)) : 0;
    }

    const unit = (v) => (Number.isFinite(v) ? Math.min(1, Math.max(0, v)) : 1);

    // ── The page's half: context, microphone, worklets, wake lock ──

    /** Synchronous up to the context's start, which must happen inside the tap. */
    function context() {
        clearTimeout(closing);
        if (!ctx || ctx.state === 'closed') {
            ctx = new AudioContext({ sampleRate: RATE, latencyHint: 'interactive' });
            worklets = null;
        }
        ctx.resume().catch(() => {});
        return ctx;
    }

    /** WebKit ducks Web Audio's own output while the microphone is open, but plays a
     *  MediaStream through the capture's voice processing, as a WebRTC call does. */
    function output(c) {
        if (out || !('audioSession' in navigator)) return;
        const dest = c.createMediaStreamDestination();
        const player = new Audio();
        player.srcObject = dest.stream;
        out = { dest, player, playing: false };
        const o = out;
        player.play().then(() => { o.playing = true; }, () => {});
    }

    function prepare() {
        if (!supported()) return Promise.reject("Calls aren't supported in this browser");
        const c = context();
        output(c);
        worklets ??= c.audioWorklet.addModule('/web/calls-worklet.js');
        const began = era;
        preparing ??= (async () => {
            if (!mic) {
                const stream = await navigator.mediaDevices.getUserMedia(constraints(settings));
                if (began !== era || mic) stream.getTracks().forEach((t) => t.stop());
                else mic = stream;
            }
            if (began !== era) throw new Error('The call ended');
            await worklets;
        })().catch((e) => {
            if (began === era) preparing = null;
            throw micMessage(e);
        });
        return preparing;
    }

    function closeSoon(ms) {
        clearTimeout(closing);
        closing = setTimeout(() => {
            if (lines.size || preparing || !ctx) return;
            ctx.close().catch(() => {});
            ctx = null;
            worklets = null;
        }, ms);
    }

    /** One microphone path for every line. */
    function startCapture() {
        const ch = new MessageChannel();
        const src = ctx.createMediaStreamSource(mic);
        const node = new AudioWorkletNode(ctx, 'vector-mic', { numberOfInputs: 1, numberOfOutputs: 1, outputChannelCount: [1], channelCount: 1, channelCountMode: 'explicit' });
        // A silent path to the output keeps the capture node pulled on every engine.
        const sink = ctx.createGain();
        sink.gain.value = 0;
        src.connect(node);
        node.connect(sink);
        sink.connect(ctx.destination);
        node.port.postMessage({ port: ch.port1, rate: ctx.sampleRate }, [ch.port1]);
        ch.port2.onmessage = ({ data }) => onMic(data);
        capture = { src, node, sink, port: ch.port2 };
        // A line opened without a microphone is heard from now.
        api?.setMic(true);
    }

    function stopCapture() {
        if (!capture) return;
        capture.port.close();
        capture.node.port.postMessage({ stop: true });
        for (const node of [capture.src, capture.node, capture.sink]) node.disconnect();
        capture = null;
        try { enc?.close(); } catch (_) {}
        enc = null;
    }

    async function holdScreen() {
        if (!lines.size || wakeLock || wakeAsking || document.visibilityState !== 'visible' || !navigator.wakeLock) return;
        wakeAsking = true;
        try {
            const lock = await navigator.wakeLock.request('screen');
            if (!lines.size) { lock.release().catch(() => {}); return; }
            wakeLock = lock;
            lock.addEventListener('release', () => { if (wakeLock === lock) wakeLock = null; });
        } catch (_) {
        } finally {
            wakeAsking = false;
        }
    }

    function keepAwake() {
        if (lines.size) return holdScreen();
        wakeLock?.release().catch(() => {});
        wakeLock = null;
    }

    /** Back in front: the system may have stopped the microphone and paused the audio meanwhile. */
    async function revive() {
        if (!lines.size) return;
        ctx?.resume().catch(() => {});
        if (out && out.player.paused) out.player.play().catch(() => {});
        if (reviving || !capture || mic?.getAudioTracks()[0]?.readyState !== 'ended') return;
        reviving = true;
        const began = era;
        try {
            const fresh = await navigator.mediaDevices.getUserMedia(constraints(settings));
            if (began !== era || !capture) { fresh.getTracks().forEach((t) => t.stop()); return; }
            capture.src.disconnect();
            mic = fresh;
            capture.src = ctx.createMediaStreamSource(mic);
            capture.src.connect(capture.node);
        } catch (_) {
        } finally {
            reviving = false;
        }
    }

    function notePaused() {
        if (!pausesHidden || !registration || globalThis.Notification?.permission !== 'granted') return;
        registration.showNotification('Call paused', { body: 'Open Vector to keep talking', tag: 'vector-call-paused', icon: '/icon-192.png' }).catch(() => {});
    }

    // iOS refuses to close one in its first 30 seconds, so once more after that.
    async function clearPaused(retry = true) {
        const shown = await registration?.getNotifications({ tag: 'vector-call-paused' }).catch(() => []) || [];
        for (const n of shown) try { n.close(); } catch {}
        if (shown.length && retry) setTimeout(() => clearPaused(false), 31000);
    }

    // Locking the phone or switching apps pauses this page: the peer is told to wait, not hang up.
    document.addEventListener('visibilitychange', () => {
        const hidden = document.visibilityState === 'hidden';
        if (lines.size) api?.away(hidden);
        if (hidden && lines.size) notePaused();
        if (!hidden) { holdScreen(); revive(); clearPaused(); }
    });

    /** Everything off: the microphone light goes out with the call. */
    function release() {
        era++;
        for (const id of [...lines.keys()]) end(id);
        stopCapture();
        if (out) {
            out.player.pause();
            out.player.srcObject = null;
            // WebKit keeps an element that has played in its audio session until a load fails.
            out.player.src = 'data:audio/wav;base64,AAAA';
            out = null;
        }
        mic?.getTracks().forEach((t) => t.stop());
        mic = null;
        preparing = null;
        ctx?.suspend().catch(() => {});
        closeSoon(CHIME_WAIT_MS);
        keepAwake();
        clearPaused();
    }

    /** A line's speaker, and the microphone if no line has it yet. */
    async function start(line) {
        try {
            try {
                await prepare();
            } catch (e) {
                // A voice call still plays without a microphone; a 1:1 call does not start.
                if (!line.voice || !supported()) throw e;
                context();
                worklets ??= ctx.audioWorklet.addModule('/web/calls-worklet.js');
                await worklets;
            }
            if (lines.get(line.id) !== line) return;
            if (mic && !capture) startCapture();
            const spk = new AudioWorkletNode(ctx, 'vector-speaker', { numberOfInputs: 0, numberOfOutputs: 1, outputChannelCount: [2] });
            spk.connect(out?.playing ? out.dest : ctx.destination);
            const ch = new MessageChannel();
            spk.port.postMessage({ port: ch.port1, rate: ctx.sampleRate }, [ch.port1]);
            line.spk = spk;
            line.port = ch.port2;
            if (!line.voice) line.dec = makeDecoder(line);
            if (capture && !enc) enc = makeEncoder();
            else retune();
            // A voice call goes on without a microphone: heard by no one, hearing everyone.
            if (!capture) api.setMic(false);
            line.port.onmessage = ({ data }) => {
                if (!data.starved) pull(line, data.ahead ?? 0);
                else if (!line.voice) api.starved(data.starved);
            };
            keepAwake();
            api.ready(line.id, undefined);
        } catch (e) {
            api?.ready(line.id, typeof e === 'string' ? e : micMessage(e));
        }
    }

    async function chime() {
        const c = ctx;
        if (!c) return;
        clearTimeout(closing);
        try {
            await c.resume();
            chimeBuf ??= await c.decodeAudioData(await (await fetch('/web/ended.wav')).arrayBuffer());
            const src = c.createBufferSource();
            src.buffer = chimeBuf;
            src.connect(c.destination);
            src.onended = () => closeSoon(0);
            src.start();
            closeSoon(chimeBuf.duration * 1000 + 1000);
        } catch (_) {
            closeSoon(0);
        }
    }

    /** A voice call's cues, the same two notes as desktop's: up for arrivals and unmuting. */
    const CHIMES = {
        joined: [523.25, 783.99, 120, 0.22], left: [783.99, 523.25, 120, 0.22],
        peer_joined: [659.25, 880.0, 90, 0.16], peer_left: [880.0, 659.25, 90, 0.16],
        unmuted: [740.0, 987.77, 45, 0.12], muted: [987.77, 740.0, 45, 0.12],
    };
    function voiceChime(cue) {
        const c = ctx;
        const note = CHIMES[cue];
        if (!c || !note || c.state !== 'running') return;
        const [a, b, ms, peak] = note;
        const len = ms / 1000;
        [a, b].forEach((freq, i) => {
            const at = c.currentTime + i * len;
            const osc = c.createOscillator();
            const gain = c.createGain();
            osc.frequency.value = freq;
            gain.gain.setValueAtTime(0, at);
            gain.gain.linearRampToValueAtTime(peak * (i ? 1 : 0.85), at + 0.005);
            gain.gain.exponentialRampToValueAtTime(0.0001, at + len);
            osc.connect(gain).connect(out?.playing ? out.dest : c.destination);
            osc.start(at);
            osc.stop(at + len);
        });
    }

    // ── The media half: Opus through WebCodecs between the worklets and the engine ──

    function applySettings(s) {
        if (!s) return;
        settings = s;
        mic?.getAudioTracks()[0]?.applyConstraints(constraints(s).audio).catch(() => {});
        micGain = unit(s.mic_volume);
        speakerGain = unit(s.speaker_volume);
    }

    /** The engine's instructions, from `set_call_sink`. */
    function sink(op, json, bytes) {
        const p = json ? JSON.parse(json) : null;
        switch (op) {
            case 'start': begin(p); break;
            case 'stop':
                end(p.line);
                if (!lines.size) release();
                break;
            case 'rate': {
                const line = lines.get(0);
                if (!line) break;
                line.kbps = p.kbps;
                line.fec = p.fec;
                retune();
                break;
            }
            case 'volume': {
                const line = lines.get(0);
                if (line) line.volume = p.volume;
                break;
            }
            case 'settings': applySettings(p.settings); break;
            case 'ended': chime(); break;
            case 'voice-peer-gone': for (const line of lines.values()) dropPeer(line, p.slot); break;
            case 'chime': voiceChime(p.cue); break;
        }
    }

    function begin(p) {
        end(p.line);
        if (typeof AudioEncoder !== 'function' || typeof AudioDecoder !== 'function') {
            api.ready(p.line, "This browser can't encode call audio");
            return;
        }
        if (!lines.size) tx = rx = peak = 0;
        const line = { id: p.line, voice: !!p.voice, kbps: p.kbps, fec: p.fec, volume: p.volume ?? 1, spk: null, port: null, dec: null, dts: 0, slots: [], decoding: [], last: null, peers: new Map() };
        lines.set(line.id, line);
        applySettings(p.settings);
        start(line);
    }

    function end(id) {
        const line = lines.get(id);
        if (!line) return;
        lines.delete(id);
        try { line.dec?.close(); } catch (_) {}
        for (const peer of line.peers.values()) try { peer.dec?.close(); } catch (_) {}
        line.port?.close();
        line.spk?.port.postMessage({ stop: true });
        line.spk?.disconnect();
        if (lines.size) retune();
        keepAwake();
    }

    /** One encoder serves every line, so it sends at the least any of them can carry. */
    function configureEncoder(enc) {
        const wanted = [...lines.values()];
        if (!wanted.length) return;
        const kbps = Math.min(...wanted.map((l) => l.kbps));
        const fec = Math.max(...wanted.map((l) => l.fec));
        enc.configure({ codec: 'opus', sampleRate: RATE, numberOfChannels: 1, bitrate: kbps * 1000, opus: { frameDuration: FRAME_US, useinbandfec: true, packetlossperc: fec } });
    }

    function retune() {
        if (enc?.state === 'configured') configureEncoder(enc);
    }

    function makeEncoder() {
        const made = new AudioEncoder({
            output: (chunk) => {
                const bytes = new Uint8Array(chunk.byteLength);
                chunk.copyTo(bytes);
                tx++;
                api.frame(bytes, true);
            },
            error: (e) => {
                console.warn('[calls] encoder:', e?.message ?? e);
                if (enc === made) enc = null;
            },
        });
        configureEncoder(made);
        return made;
    }

    function makeDecoder(line) {
        const dec = new AudioDecoder({
            output: (data) => {
                const pcm = toStereo48k(data);
                data.close();
                const slot = line.decoding.shift();
                if (!slot) return;
                line.last = pcm.slice();
                rx++;
                for (let i = 0; i < pcm.length; i++) peak = Math.max(peak, Math.abs(pcm[i]));
                slot.pcm = pcm;
                flush(line);
            },
            error: (e) => {
                console.warn('[calls] decoder:', e?.message ?? e);
                if (line.dec !== dec) return;
                line.dec = null;
                for (const slot of line.decoding.splice(0)) slot.pcm = new Float32Array(OUT);
                flush(line);
            },
        });
        dec.configure({ codec: 'opus', sampleRate: RATE, numberOfChannels: decodeChannels });
        return dec;
    }

    function plane(data, c) {
        const n = data.numberOfFrames;
        const out = new Float32Array(n);
        try {
            data.copyTo(out, { planeIndex: c, format: 'f32-planar' });
        } catch (_) {
            const interleaved = data.format === 'f32' || data.format === 's16';
            const stride = interleaved ? data.numberOfChannels : 1;
            const raw = data.format.startsWith('s16') ? new Int16Array(n * stride) : new Float32Array(n * stride);
            data.copyTo(raw, { planeIndex: interleaved ? 0 : c });
            const scale = raw instanceof Int16Array ? 1 / 32768 : 1;
            const at = interleaved ? c : 0;
            for (let i = 0; i < n; i++) out[i] = raw[i * stride + at] * scale;
        }
        return out;
    }

    /** Whatever layout and rate the decoder chose, as interleaved stereo at the call's rate. */
    function toStereo48k(data) {
        const n = data.numberOfFrames;
        const l = plane(data, 0);
        const r = data.numberOfChannels > 1 ? plane(data, 1) : l;
        const resample = data.sampleRate !== RATE && data.sampleRate > 0;
        const len = resample ? Math.round((n * RATE) / data.sampleRate) : n;
        const step = resample ? data.sampleRate / RATE : 1;
        const out = new Float32Array(len * 2);
        for (let i = 0; i < len; i++) {
            const t = i * step;
            const j = Math.min(n - 1, Math.floor(t));
            const k = Math.min(n - 1, j + 1);
            const f = t - j;
            out[i * 2] = l[j] + (l[k] - l[j]) * f;
            out[i * 2 + 1] = r[j] + (r[k] - r[j]) * f;
        }
        return out;
    }

    function onMic(pcm) {
        if (!lines.size) return;
        if (micGain !== 1) for (let i = 0; i < pcm.length; i++) pcm[i] *= micGain;
        api.level(false, level(pcm));
        // A frame goes out every 20 ms whatever happens here: the peer's liveness check counts them.
        if (!enc || enc.state !== 'configured' || enc.encodeQueueSize > 4) {
            api.frame(new Uint8Array(0), false);
            return;
        }
        const data = new AudioData({ format: 'f32-planar', sampleRate: RATE, numberOfFrames: pcm.length, numberOfChannels: 1, timestamp: ts, data: pcm });
        ts += FRAME_US;
        enc.encode(data);
        data.close();
    }

    /** The speaker's next frame, answered in the order asked even though decodes finish later. */
    function pull(line, ahead) {
        if (lines.get(line.id) !== line) return;
        if (line.voice) return voicePull(line, ahead);
        const r = api.pull(ahead);
        const slot = { pcm: null };
        line.slots.push(slot);
        switch (r?.k) {
            case 1:
                if (!line.dec) try { line.dec = makeDecoder(line); } catch (_) {}
                if (line.dec) {
                    line.decoding.push(slot);
                    line.dec.decode(new EncodedAudioChunk({ type: 'key', timestamp: line.dts, data: r.d }));
                    line.dts += FRAME_US;
                } else {
                    slot.pcm = new Float32Array(OUT);
                }
                break;
            case 2: slot.pcm = new Float32Array(OUT); break;
            case 3: slot.pcm = conceal(line, r.run); break;
            default: slot.pcm = NONE;
        }
        flush(line);
    }

    /** WebCodecs offers no concealment: the first missing frame is the last one fading out. */
    function conceal(line, run) {
        const last = line.last;
        const out = new Float32Array(last?.length ?? OUT);
        if (!last || run > 1) return out;
        for (let i = 0; i < out.length; i++) out[i] = last[i] * (1 - (i >> 1) / (out.length >> 1));
        return out;
    }

    function peerOf(line, slot) {
        let peer = line.peers.get(slot);
        if (!peer) {
            peer = { slot, dec: null, dts: 0, decoding: [], last: null };
            line.peers.set(slot, peer);
        }
        return peer;
    }

    function dropPeer(line, slot) {
        const peer = line.peers.get(slot);
        if (!peer) return;
        line.peers.delete(slot);
        try { peer.dec?.close(); } catch (_) {}
        for (const job of peer.decoding.splice(0)) done(line, job.slot);
    }

    function makePeerDecoder(line, peer) {
        const dec = new AudioDecoder({
            output: (data) => {
                const pcm = toStereo48k(data);
                data.close();
                peer.last = pcm;
                rx++;
                for (let i = 0; i < pcm.length; i++) peak = Math.max(peak, Math.abs(pcm[i]));
                api.voiceLevel(peer.slot, level(pcm));
                const job = peer.decoding.shift();
                if (!job) return;
                take(job.slot, peer.slot, pcm, job.gain);
                done(line, job.slot);
            },
            error: (e) => {
                console.warn('[voice] decoder:', e?.message ?? e);
                if (peer.dec !== dec) return;
                peer.dec = null;
                for (const job of peer.decoding.splice(0)) done(line, job.slot);
            },
        });
        dec.configure({ codec: 'opus', sampleRate: RATE, numberOfChannels: decodeChannels });
        return dec;
    }

    function mixInto(mix, pcm, gain) {
        const n = Math.min(mix.length, pcm.length);
        for (let i = 0; i < n; i++) mix[i] += pcm[i] * gain;
    }

    /** A decoded frame: mixed now, or kept for the engine to place. */
    function take(slot, from, pcm, gain) {
        if (slot.voices) slot.voices.push({ from, pcm, gain });
        else mixInto(slot.mix, pcm, gain);
    }

    function done(line, slot) {
        if (--slot.pending > 0) return;
        slot.pcm = slot.mix;
        flush(line);
    }

    /** The voice mix a slot plays. Placed frames go to the engine here, in play order. */
    function finish(line, slot) {
        let mix = slot.mix;
        if (slot.voices) {
            const all = new Float32Array(slot.voices.length * OUT);
            slot.voices.forEach((v, i) => all.set(v.pcm.length > OUT ? v.pcm.subarray(0, OUT) : v.pcm, i * OUT));
            mix = api.voicePlace(line.id, mix, Uint32Array.from(slot.voices, (v) => v.from), Float32Array.from(slot.voices, (v) => v.gain), all);
        }
        for (let i = 0; i < mix.length; i++) mix[i] = softClip(mix[i]);
        return mix;
    }

    /** Loud sums bend instead of breaking, as desktop's mixer does. */
    function softClip(x) {
        const knee = 0.8;
        const a = Math.abs(x);
        if (a <= knee) return x;
        return Math.sign(x) * (knee + (1 - knee) * Math.tanh((a - knee) / (1 - knee)));
    }

    function voicePull(line, ahead) {
        const r = api.voicePull(line.id, ahead);
        const slot = { pcm: null, mix: null, pending: 1 };
        line.slots.push(slot);
        if (!r || (!r.e.length && !r.quiet)) {
            slot.pcm = NONE;
            flush(line);
            return;
        }
        slot.mix = new Float32Array(OUT);
        slot.voices = r.scene ? [] : null;
        for (const x of r.e) {
            const peer = peerOf(line, x.s);
            if (x.k === 1) {
                if (!peer.dec) try { peer.dec = makePeerDecoder(line, peer); } catch (_) {}
                if (!peer.dec) continue;
                slot.pending++;
                peer.decoding.push({ slot, gain: x.g });
                peer.dec.decode(new EncodedAudioChunk({ type: 'key', timestamp: peer.dts, data: x.d }));
                peer.dts += FRAME_US;
            } else if (x.k === 3 && peer.last && x.run <= 1) {
                const last = peer.last;
                const faded = new Float32Array(OUT);
                for (let i = 0; i < OUT && i < last.length; i++) faded[i] = last[i] * (1 - (i >> 1) / (last.length >> 1));
                take(slot, x.s, faded, x.g);
            } else if (x.k === 4) {
                take(slot, x.s, new Float32Array(OUT), x.g);
            }
        }
        done(line, slot);
    }

    function flush(line) {
        if (lines.get(line.id) !== line) return;
        while (line.slots.length && line.slots[0].pcm) {
            const slot = line.slots.shift();
            if (slot.pcm === NONE) { line.port?.postMessage({}); continue; }
            const pcm = slot.mix ? finish(line, slot) : slot.pcm;
            if (!line.voice) api.level(true, level(pcm));
            const gain = speakerGain * line.volume;
            if (gain !== 1) for (let i = 0; i < pcm.length; i++) pcm[i] = Math.max(-1, Math.min(1, pcm[i] * gain));
            line.port?.postMessage({ pcm, ch: 2 }, [pcm.buffer]);
        }
    }

    globalThis.__vectorCalls = {
        supported,
        setApi(a) { api = a; },
        sink,
        /** Inside the tap: the context starts now, the microphone opens after. */
        prepare(json) {
            if (json) settings = JSON.parse(json);
            return prepare();
        },
        release,
        /** Frames sent and decoded, and the loudest sample heard: what a test checks a call by. */
        stats: () => (lines.size ? { tx, rx, peak } : null),
    };
})();
