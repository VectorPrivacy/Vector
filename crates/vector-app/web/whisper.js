// Vector Web on GPUI: voice transcription. The client asks; Whisper runs in v0.5.2 Vector Web's
// workers (web/whisper/), which start on first use and stop once idle, freeing the model.
(() => {
    'use strict';

    // FUTO's ACFT models (Apache-2.0), as on Android, served by Vector Web's own host.
    const MODELS = {
        base: { file: 'base_acft_q8_0.bin', bytes: 81768602 },
        small: { file: 'small_acft_q8_0.bin', bytes: 264464624 },
    };
    const MODEL_DIR = 'whisper';
    const ENGINE_IDLE_MS = 3 * 60 * 1000;
    const FETCHER_IDLE_MS = 10 * 1000;
    const MAX_SECONDS = 20 * 60;

    const modelOf = (name) => {
        const model = MODELS[name];
        if (!model) throw new Error(`Unknown model: ${name}`);
        return model;
    };

    /** A worker started on first use and ended `idleMs` after its last job settles. */
    function lazyWorker(url, idleMs, onEvent) {
        let worker = null;
        let nextId = 1;
        let busy = 0;
        let idle = 0;
        const pending = new Map();

        function stop(error) {
            worker?.terminate();
            worker = null;
            for (const job of pending.values()) job.reject(error);
            pending.clear();
        }

        function spawn() {
            if (worker) return worker;
            worker = new Worker(url, { type: 'module' });
            worker.onmessage = ({ data }) => {
                if (data.t !== 'result') return onEvent?.(data);
                const job = pending.get(data.id);
                if (!job) return;
                pending.delete(data.id);
                if (data.ok) job.resolve(data.value);
                else job.reject(new Error(data.error));
                // A module that threw mid-call keeps nothing it held: the next job gets a fresh one.
                if (data.fatal) stop(new Error(data.error));
            };
            worker.onerror = (e) => stop(new Error(e.message || 'Voice transcription stopped'));
            return worker;
        }

        function run(t, args = {}, transfer = []) {
            clearTimeout(idle);
            busy++;
            return new Promise((resolve, reject) => {
                const id = nextId++;
                spawn().postMessage({ t, id, ...args }, transfer);
                pending.set(id, { resolve, reject });
            }).finally(() => {
                if (--busy === 0) idle = setTimeout(() => stop(new Error('Voice transcription went idle')), idleMs);
            });
        }

        return { run, stop, get running() { return !!worker; } };
    }

    let progress = null;
    const engine = lazyWorker('/web/whisper/worker.js', ENGINE_IDLE_MS);
    const fetcher = lazyWorker('/web/whisper/download-worker.js', FETCHER_IDLE_MS, (data) => {
        if (data.t === 'progress') {
            const { t, ...p } = data;
            progress?.(JSON.stringify(p));
        }
    });

    async function modelDir() {
        try {
            return await (await navigator.storage.getDirectory()).getDirectoryHandle(MODEL_DIR);
        } catch {
            return null;
        }
    }

    /** name → size of every file in the model folder, partial downloads included. */
    async function onDisk() {
        const files = new Map();
        const dir = await modelDir();
        if (!dir) return files;
        for await (const [name, handle] of dir.entries()) {
            if (handle.kind !== 'file') continue;
            try {
                files.set(name, (await handle.getFile()).size);
            } catch {
                // Open for reading or writing by a worker: a model mid-load is whole.
                files.set(name, Object.values(MODELS).find((m) => m.file === name)?.bytes ?? 0);
            }
        }
        return files;
    }

    const isWhole = (files, model) => files.get(model.file) === model.bytes;

    async function removeFile(name) {
        try {
            await (await modelDir())?.removeEntry(name);
            return true;
        } catch {
            return false;
        }
    }

    // One download per model, however many callers wait on it.
    const downloads = new Map();
    function ensureDownloaded(model) {
        if (downloads.has(model.file)) return downloads.get(model.file);
        const done = (async () => {
            if (isWhole(await onDisk(), model)) return;
            await fetcher.run('download', { file: model.file, url: `/models/whisper/${model.file}`, bytes: model.bytes });
        })().finally(() => downloads.delete(model.file));
        downloads.set(model.file, done);
        return done;
    }

    const isWav = (bytes) => {
        const v = new DataView(bytes);
        return bytes.byteLength >= 12 && v.getUint32(0) === 0x52494646 && v.getUint32(8) === 0x57415645;
    };

    /** Decoded by the browser, resampled to 16 kHz where it can, mixed to mono. */
    async function decoded(bytes) {
        let ctx;
        try {
            ctx = new OfflineAudioContext(1, 1, 16000);
        } catch {
            ctx = new OfflineAudioContext(1, 1, 44100);
        }
        const buffer = await ctx.decodeAudioData(bytes);
        if (!buffer.length) throw new Error('No audio to transcribe');
        if (buffer.duration > MAX_SECONDS) throw new Error('Voice message too long to transcribe');
        const pcm = new Float32Array(buffer.length);
        for (let c = 0; c < buffer.numberOfChannels; c++) {
            const ch = buffer.getChannelData(c);
            for (let i = 0; i < ch.length; i++) pcm[i] += ch[i] / buffer.numberOfChannels;
        }
        return { pcm, rate: buffer.sampleRate };
    }

    async function transcribeBytes(view, args) {
        // Copied out of the module's memory, which a worker can't be handed.
        const bytes = view.slice().buffer;
        // A PCM16 WAV, every Vector voice message, is read in the worker; anything else is
        // decoded here, where the browser's decoders are.
        if (isWav(bytes)) {
            const copy = bytes.slice(0);
            try {
                return await engine.run('transcribe', { ...args, wav: copy }, [copy]);
            } catch (e) {
                if (e.message !== 'unsupported-wav') throw e;
            }
        }
        const { pcm, rate } = await decoded(bytes);
        return engine.run('transcribe', { ...args, pcm, rate }, [pcm.buffer]);
    }

    addEventListener('vector-web-step-aside', () => {
        engine.stop(new Error('Vector is open in another tab'));
        fetcher.stop(new Error('Vector is open in another tab'));
    });

    globalThis.__vectorWhisper = {
        /** The models that are whole on disk, by name. */
        async downloaded() {
            const files = await onDisk();
            return Object.entries(MODELS).filter(([, m]) => isWhole(files, m)).map(([name]) => name);
        },
        setProgress(f) { progress = f; },
        download: (name) => ensureDownloaded(modelOf(name)),
        async cancel() {
            if (fetcher.running) await fetcher.run('cancel').catch(() => {});
        },
        async remove(name) {
            const model = modelOf(name);
            if (engine.running) await engine.run('forget', { file: model.file });
            return removeFile(model.file);
        },
        /** `bytes`: a voice message's file, or null with `pcm` already 16 kHz mono. */
        async transcribe(name, bytes, pcm, translate, acft) {
            const model = modelOf(name);
            await ensureDownloaded(model);
            const args = { file: model.file, translate, acft };
            const result = bytes
                ? await transcribeBytes(bytes, args)
                : await engine.run('transcribe', { ...args, pcm: pcm.slice(), rate: 16000 });
            return JSON.stringify(result);
        },
        /** Bucketed and capped by the browser; 0 when it won't say. */
        memory: () => (navigator.deviceMemory ? navigator.deviceMemory * 1024 : 0),
    };
})();
