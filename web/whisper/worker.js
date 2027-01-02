// Vector Web: Whisper in a worker of its own, on Vector's engine (crates/vector-app/web-whisper,
// bound here as engine.js). With WebGPU the model lives on the GPU; without it, on the
// processor, across workers of its own. Models are read from OPFS `whisper/`.
import init, { Engine, threads } from './engine.js';
import { RATE, checkLength, to16k, wavChannels } from './audio.js';
import { bestOf, summarize } from './results.js';

const MODEL_DIR = 'whisper';

const MAX_THREADS = 8;

let ready = null;
let engine = null;
let loaded = null;

// Anything thrown out of the module leaves it mid-call: the page starts a fresh worker.
const fatal = (e) => Object.assign(e instanceof Error ? e : new Error(String(e)), { fatal: true });

async function hasGpu() {
    try {
        const adapter = await navigator.gpu?.requestAdapter();
        return !!adapter?.features.has('shader-f16');
    } catch {
        return false;
    }
}

async function readModel(file) {
    const dir = await (await navigator.storage.getDirectory()).getDirectoryHandle(MODEL_DIR);
    const handle = await (await dir.getFileHandle(file)).createSyncAccessHandle();
    try {
        const bytes = new Uint8Array(handle.getSize());
        if (handle.read(bytes, { at: 0 }) !== bytes.length) throw new Error('The voice model could not be read');
        return bytes;
    } finally {
        handle.close();
    }
}

// The page is cross-origin isolated (the client needs it too), so workers can share memory.
async function start() {
    await init();
    threads(Math.min(MAX_THREADS, navigator.hardwareConcurrency || 4), (module, memory, job) => {
        new Worker(new URL('./thread.js', import.meta.url), { type: 'module' }).postMessage([module, memory, job]);
    });
}

function release() {
    engine?.free();
    engine = null;
    loaded = null;
}

async function useModel(file) {
    if (loaded === file) return engine;
    release();
    await (ready ??= start());
    const heads = /(^|[^a-z])(small|base)/.exec(file)?.[2] ?? '';
    try {
        engine = await Engine.load(await readModel(file), await hasGpu(), heads);
    } catch (e) {
        throw fatal(e);
    }
    loaded = file;
    return engine;
}

/** 16 kHz mono from what the page sent: a PCM16 WAV's bytes, or decoded samples at `rate`. */
function samplesOf({ wav, pcm, rate }) {
    if (wav) {
        const parsed = wavChannels(wav);
        if (!parsed) throw new Error('unsupported-wav');
        return to16k(parsed.channels, parsed.rate);
    }
    if (rate === RATE) {
        checkLength(pcm.length, rate);
        return pcm;
    }
    return to16k([pcm], rate);
}

async function transcribe(job) {
    const samples = samplesOf(job);
    const model = await useModel(job.file);
    // ACFT models were tuned to encode only the audio there is, not a padded 30 s window.
    const audioCtx = job.acft ? Math.min(1500, Math.ceil(samples.length / 320) + 32) : 0;
    return bestOf(async (beam, temperature) => {
        let heard;
        try {
            heard = JSON.parse(await model.pass(samples, beam, temperature, !!job.translate, audioCtx));
        } catch (e) {
            throw fatal(e);
        }
        return summarize(heard.segments, heard.lang, heard.language);
    });
}

async function forget({ file }) {
    if (loaded === file) release();
}

const jobs = { transcribe, forget };

// The engine takes one pass at a time.
let queue = Promise.resolve();
onmessage = ({ data }) => {
    queue = queue.then(async () => {
        try {
            postMessage({ t: 'result', id: data.id, ok: true, value: await jobs[data.t](data) });
        } catch (e) {
            postMessage({ t: 'result', id: data.id, ok: false, error: String(e?.message ?? e), fatal: !!e?.fatal });
        }
    });
};
