// Vector Web calls on GPUI: v0.5.2's two halves (web/calls.js in the page, web/calls-media.js
// in the worker) on one thread. The engine (crates/vector-app/media/src/web_calls.rs) owns the datagrams,
// the jitter buffer and the rate ladder; here the microphone and speaker run on AudioWorklets
// and Opus goes through WebCodecs. A browser starts audio only inside a tap, so placing or
// answering a call opens both there.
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
    let ctx = null, worklets = null, mic = null, preparing = null, graph = null, chimeBuf = null;
    /** WebKit's call output: a media element playing the speaker's stream. */
    let out = null;
    let call = null;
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
            if (graph || preparing || !ctx) return;
            ctx.close().catch(() => {});
            ctx = null;
            worklets = null;
        }, ms);
    }

    function stopGraph() {
        if (!graph) return;
        graph.mic?.port.postMessage({ stop: true });
        graph.spk.port.postMessage({ stop: true });
        for (const node of [graph.src, graph.mic, graph.sink, graph.spk]) node?.disconnect();
        graph = null;
    }

    async function holdScreen() {
        if (!graph || wakeLock || wakeAsking || document.visibilityState !== 'visible' || !navigator.wakeLock) return;
        wakeAsking = true;
        try {
            const lock = await navigator.wakeLock.request('screen');
            if (!graph) { lock.release().catch(() => {}); return; }
            wakeLock = lock;
            lock.addEventListener('release', () => { if (wakeLock === lock) wakeLock = null; });
        } catch (_) {
        } finally {
            wakeAsking = false;
        }
    }

    function keepAwake() {
        if (graph) return holdScreen();
        wakeLock?.release().catch(() => {});
        wakeLock = null;
    }

    /** Back in front: the system may have stopped the microphone and paused the audio meanwhile. */
    async function revive() {
        if (!graph) return;
        ctx?.resume().catch(() => {});
        if (out && out.player.paused) out.player.play().catch(() => {});
        if (reviving || !graph.src || mic?.getAudioTracks()[0]?.readyState !== 'ended') return;
        reviving = true;
        const began = era;
        try {
            const fresh = await navigator.mediaDevices.getUserMedia(constraints(settings));
            if (began !== era || !graph?.src) { fresh.getTracks().forEach((t) => t.stop()); return; }
            graph.src.disconnect();
            mic = fresh;
            graph.src = ctx.createMediaStreamSource(mic);
            graph.src.connect(graph.mic);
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
        if (graph) api?.away(hidden);
        if (hidden && graph) notePaused();
        if (!hidden) { holdScreen(); revive(); clearPaused(); }
    });

    /** Everything off: the microphone light goes out with the call. */
    function release() {
        era++;
        stopGraph();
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

    async function startGraph(voice) {
        try {
            try {
                await prepare();
            } catch (e) {
                // A voice call still plays without a microphone; a 1:1 call does not start.
                if (!voice || !supported()) throw e;
                context();
                worklets ??= ctx.audioWorklet.addModule('/web/calls-worklet.js');
                await worklets;
            }
            stopGraph();
            const toMic = new MessageChannel();
            let src = null, micNode = null, sink = null;
            if (mic) {
                src = ctx.createMediaStreamSource(mic);
                micNode = new AudioWorkletNode(ctx, 'vector-mic', { numberOfInputs: 1, numberOfOutputs: 1, outputChannelCount: [1], channelCount: 1, channelCountMode: 'explicit' });
                // A silent path to the output keeps the capture node pulled on every engine.
                sink = ctx.createGain();
                sink.gain.value = 0;
                src.connect(micNode);
                micNode.connect(sink);
                sink.connect(ctx.destination);
            }
            const spk = new AudioWorkletNode(ctx, 'vector-speaker', { numberOfInputs: 0, numberOfOutputs: 1, outputChannelCount: [2] });
            spk.connect(out?.playing ? out.dest : ctx.destination);
            const toSpk = new MessageChannel();
            micNode?.port.postMessage({ port: toMic.port1, rate: ctx.sampleRate }, [toMic.port1]);
            spk.port.postMessage({ port: toSpk.port1, rate: ctx.sampleRate }, [toSpk.port1]);
            graph = { src, mic: micNode, sink, spk };
            keepAwake();
            ports(micNode ? toMic.port2 : null, toSpk.port2);
        } catch (e) {
            api?.ready(typeof e === 'string' ? e : micMessage(e));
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
        if (!call) return;
        call.micGain = unit(s.mic_volume);
        call.speakerGain = unit(s.speaker_volume);
    }

    /** The engine's instructions, from `set_call_sink`. */
    function sink(op, json, bytes) {
        const p = json ? JSON.parse(json) : null;
        switch (op) {
            case 'start': begin(p); break;
            case 'stop': end(); release(); break;
            case 'rate':
                if (call) {
                    call.kbps = p.kbps;
                    call.fec = p.fec;
                    if (call.enc?.state === 'configured') configureEncoder(call.enc);
                }
                break;
            case 'volume': if (call) call.volume = p.volume; break;
            case 'settings': applySettings(p.settings); break;
            case 'ended': chime(); break;
            case 'voice-peer-gone': dropPeer(p.slot); break;
            case 'chime': voiceChime(p.cue); break;
        }
    }

    function begin(p) {
        end();
        if (typeof AudioEncoder !== 'function' || typeof AudioDecoder !== 'function') {
            api.ready("This browser can't encode call audio");
            return;
        }
        call = { kbps: p.kbps, fec: p.fec, volume: p.volume ?? 1, micGain: 1, speakerGain: 1, enc: null, dec: null, mic: null, spk: null, ts: 0, dts: 0, tx: 0, rx: 0, peak: 0, slots: [], decoding: [], last: null, voice: !!p.voice, peers: new Map() };
        applySettings(p.settings);
        startGraph(call.voice);
    }

    function end() {
        if (!call) return;
        const c = call;
        call = null;
        try { c.enc?.close(); } catch (_) {}
        try { c.dec?.close(); } catch (_) {}
        for (const peer of c.peers.values()) try { peer.dec?.close(); } catch (_) {}
        c.mic?.close();
        c.spk?.close();
    }

    function ports(micPort, spkPort) {
        if (!call) { micPort?.close(); spkPort.close(); return; }
        try {
            call.enc = makeEncoder();
            if (!call.voice) call.dec = makeDecoder();
        } catch (e) {
            api.ready(String(e?.message ?? e));
            return;
        }
        call.mic = micPort;
        call.spk = spkPort;
        // A voice call goes on without a microphone: heard by no one, hearing everyone.
        if (micPort) micPort.onmessage = ({ data }) => onMic(data);
        else api.setMic(false);
        spkPort.onmessage = ({ data }) => {
            if (data.starved) api.starved(data.starved);
            else pull(data.ahead ?? 0);
        };
        api.ready(undefined);
    }

    function configureEncoder(enc) {
        enc.configure({ codec: 'opus', sampleRate: RATE, numberOfChannels: 1, bitrate: call.kbps * 1000, opus: { frameDuration: FRAME_US, useinbandfec: true, packetlossperc: call.fec } });
    }

    function makeEncoder() {
        const enc = new AudioEncoder({
            output: (chunk) => {
                const bytes = new Uint8Array(chunk.byteLength);
                chunk.copyTo(bytes);
                call.tx++;
                api.frame(bytes, true);
            },
            error: (e) => {
                console.warn('[calls] encoder:', e?.message ?? e);
                if (call?.enc === enc) call.enc = null;
            },
        });
        configureEncoder(enc);
        return enc;
    }

    function makeDecoder() {
        const dec = new AudioDecoder({
            output: (data) => {
                const pcm = toStereo48k(data);
                data.close();
                const slot = call?.decoding.shift();
                if (!slot) return;
                call.last = pcm.slice();
                call.rx++;
                for (let i = 0; i < pcm.length; i++) call.peak = Math.max(call.peak, Math.abs(pcm[i]));
                slot.pcm = pcm;
                flush();
            },
            error: (e) => {
                console.warn('[calls] decoder:', e?.message ?? e);
                if (call?.dec !== dec) return;
                call.dec = null;
                for (const slot of call.decoding.splice(0)) slot.pcm = new Float32Array(OUT);
                flush();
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
        if (!call) return;
        if (call.micGain !== 1) for (let i = 0; i < pcm.length; i++) pcm[i] *= call.micGain;
        api.level(false, level(pcm));
        const enc = call.enc;
        // A frame goes out every 20 ms whatever happens here: the peer's liveness check counts them.
        if (!enc || enc.state !== 'configured' || enc.encodeQueueSize > 4) {
            api.frame(new Uint8Array(0), false);
            return;
        }
        const data = new AudioData({ format: 'f32-planar', sampleRate: RATE, numberOfFrames: pcm.length, numberOfChannels: 1, timestamp: call.ts, data: pcm });
        call.ts += FRAME_US;
        enc.encode(data);
        data.close();
    }

    /** The speaker's next frame, answered in the order asked even though decodes finish later. */
    function pull(ahead) {
        if (!call) return;
        if (call.voice) return voicePull(ahead);
        const r = api.pull(ahead);
        const slot = { pcm: null };
        call.slots.push(slot);
        switch (r?.k) {
            case 1:
                if (!call.dec) try { call.dec = makeDecoder(); } catch (_) {}
                if (call.dec) {
                    call.decoding.push(slot);
                    call.dec.decode(new EncodedAudioChunk({ type: 'key', timestamp: call.dts, data: r.d }));
                    call.dts += FRAME_US;
                } else {
                    slot.pcm = new Float32Array(OUT);
                }
                break;
            case 2: slot.pcm = new Float32Array(OUT); break;
            case 3: slot.pcm = conceal(r.run); break;
            default: slot.pcm = NONE;
        }
        flush();
    }

    /** WebCodecs offers no concealment: the first missing frame is the last one fading out. */
    function conceal(run) {
        const last = call.last;
        const out = new Float32Array(last?.length ?? OUT);
        if (!last || run > 1) return out;
        for (let i = 0; i < out.length; i++) out[i] = last[i] * (1 - (i >> 1) / (out.length >> 1));
        return out;
    }

    function peerOf(slot) {
        let peer = call.peers.get(slot);
        if (!peer) {
            peer = { slot, dec: null, dts: 0, decoding: [], last: null };
            call.peers.set(slot, peer);
        }
        return peer;
    }

    function dropPeer(slot) {
        const peer = call?.peers.get(slot);
        if (!peer) return;
        call.peers.delete(slot);
        try { peer.dec?.close(); } catch (_) {}
        for (const job of peer.decoding.splice(0)) done(job.slot);
    }

    function makePeerDecoder(peer) {
        const dec = new AudioDecoder({
            output: (data) => {
                const pcm = toStereo48k(data);
                data.close();
                peer.last = pcm;
                if (call) {
                    call.rx++;
                    for (let i = 0; i < pcm.length; i++) call.peak = Math.max(call.peak, Math.abs(pcm[i]));
                }
                api.voiceLevel(peer.slot, level(pcm));
                const job = peer.decoding.shift();
                if (!job) return;
                take(job.slot, peer.slot, pcm, job.gain);
                done(job.slot);
            },
            error: (e) => {
                console.warn('[voice] decoder:', e?.message ?? e);
                if (peer.dec !== dec) return;
                peer.dec = null;
                for (const job of peer.decoding.splice(0)) done(job.slot);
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

    function done(slot) {
        if (--slot.pending > 0) return;
        slot.pcm = slot.mix;
        flush();
    }

    /** The voice mix a slot plays. Placed frames go to the engine here, in play order. */
    function finish(slot) {
        let mix = slot.mix;
        if (slot.voices) {
            const all = new Float32Array(slot.voices.length * OUT);
            slot.voices.forEach((v, i) => all.set(v.pcm.length > OUT ? v.pcm.subarray(0, OUT) : v.pcm, i * OUT));
            mix = api.voicePlace(mix, Uint32Array.from(slot.voices, (v) => v.from), Float32Array.from(slot.voices, (v) => v.gain), all);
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

    function voicePull(ahead) {
        const r = api.voicePull(ahead);
        const slot = { pcm: null, mix: null, pending: 1 };
        call.slots.push(slot);
        if (!r || (!r.e.length && !r.quiet)) {
            slot.pcm = NONE;
            flush();
            return;
        }
        slot.mix = new Float32Array(OUT);
        slot.voices = r.scene ? [] : null;
        for (const x of r.e) {
            const peer = peerOf(x.s);
            if (x.k === 1) {
                if (!peer.dec) try { peer.dec = makePeerDecoder(peer); } catch (_) {}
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
        done(slot);
    }

    function flush() {
        const c = call;
        if (!c) return;
        while (c.slots.length && c.slots[0].pcm) {
            const slot = c.slots.shift();
            if (slot.pcm === NONE) { c.spk?.postMessage({}); continue; }
            const pcm = slot.mix ? finish(slot) : slot.pcm;
            if (!c.voice) api.level(true, level(pcm));
            const gain = c.speakerGain * c.volume;
            if (gain !== 1) for (let i = 0; i < pcm.length; i++) pcm[i] = Math.max(-1, Math.min(1, pcm[i] * gain));
            c.spk?.postMessage({ pcm, ch: 2 }, [pcm.buffer]);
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
        release() { end(); release(); },
        /** Frames sent and decoded, and the loudest sample heard: what a test checks a call by. */
        stats: () => call && { tx: call.tx, rx: call.rx, peak: call.peak },
    };
})();
