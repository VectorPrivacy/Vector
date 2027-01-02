// Vector Web's storage, kept where the Tauri web build keeps it, so either build opens the
// other's accounts: SQLite databases in OPFS under its opfs-sahpool pool (`vector-web`), loose
// files under OPFS `files/`. OPFS's sync handles exist only in a worker, so this worker holds
// them; the page keeps each database in memory and sends its changed pages here. A page can
// be killed at any instruction, so a commit is recorded whole in `<name>-redo` before it
// touches the database, and replayed at the next start if it didn't finish.
//
// The pool's layout (sqlite-wasm-vfs sahpool): `vector-web/.opaque/<random>`, each file a 4 KiB
// header (the database's path, NUL-padded to 512 bytes, then its open flags as a big-endian
// u32) followed by the file itself. A slot with an empty path is free.
import { probeStorage, filesFor } from './storage.js';

const POOL = 'vector-web';
const HEADER = 4096;
const NAME_MAX = 512;
const MAIN_DB = 0x100;
const WAL = 0x80000;
const DELETE_ON_CLOSE = 0x8;
const PERSISTENT = 0x100 | 0x800 | 0x4000 | 0x80000;
const MIN_SLOTS = 48;

let opaque = null;
const byName = new Map();   // path -> sync handle
const free = [];            // sync handles with no path

function header(name, flags) {
    const h = new Uint8Array(NAME_MAX + 4);
    if (name) h.set(new TextEncoder().encode(name));
    new DataView(h.buffer).setUint32(NAME_MAX, flags);
    return h;
}

async function openPool() {
    const root = await navigator.storage.getDirectory();
    opaque = await (await root.getDirectoryHandle(POOL, { create: true })).getDirectoryHandle('.opaque', { create: true });
    const head = new Uint8Array(NAME_MAX + 4);
    for await (const [, handle] of opaque.entries()) {
        if (handle.kind !== 'file') continue;
        const sah = await handle.createSyncAccessHandle();
        head.fill(0);
        sah.read(head, { at: 0 });
        const flags = new DataView(head.buffer).getUint32(NAME_MAX);
        const end = head.indexOf(0);
        const name = new TextDecoder().decode(head.subarray(0, end < 0 ? NAME_MAX : end));
        if (!name || (flags & DELETE_ON_CLOSE) || !(flags & PERSISTENT)) {
            if (name) {
                sah.write(header('', 0), { at: 0 });
                sah.truncate(HEADER);
            }
            free.push(sah);
        } else {
            byName.set(name, sah);
        }
    }
    while (byName.size + free.length < MIN_SLOTS) await addSlot();
}

async function addSlot() {
    const name = Array.from(crypto.getRandomValues(new Uint8Array(8)), (b) => b.toString(16).padStart(2, '0')).join('');
    const sah = await (await opaque.getFileHandle(name, { create: true })).createSyncAccessHandle();
    sah.write(header('', 0), { at: 0 });
    sah.truncate(HEADER);
    sah.flush();
    free.push(sah);
}

function contents(sah) {
    const size = Math.max(0, sah.getSize() - HEADER);
    const bytes = new Uint8Array(size);
    sah.read(bytes, { at: HEADER });
    return bytes;
}

// SQLite's WAL checksum over `data` (a multiple of 8 bytes), continuing from `s`.
function walSum(data, bigEndian, s) {
    const view = new DataView(data.buffer, data.byteOffset, data.byteLength);
    let [s0, s1] = s;
    for (let i = 0; i < data.byteLength; i += 8) {
        s0 = (s0 + view.getUint32(i, !bigEndian) + s1) >>> 0;
        s1 = (s1 + view.getUint32(i + 4, !bigEndian) + s0) >>> 0;
    }
    return [s0, s1];
}

// The database as its last committed transaction left it: the WAL's valid, committed frames
// written over the main file. Null when the WAL holds nothing to fold in.
function foldWal(db, wal) {
    if (!wal || wal.length < 32) return null;
    const view = new DataView(wal.buffer, wal.byteOffset, wal.byteLength);
    const magic = view.getUint32(0);
    if (magic !== 0x377f0682 && magic !== 0x377f0683) return null;
    const bigEndian = magic === 0x377f0683;
    const pageSize = view.getUint32(8);
    const salt = [view.getUint32(16), view.getUint32(20)];
    let sum = walSum(wal.subarray(0, 24), bigEndian, [0, 0]);
    if (sum[0] !== view.getUint32(24) || sum[1] !== view.getUint32(28)) return null;
    let out = db;
    let pending = [];
    let size = 0;
    const put = (frames) => {
        for (const [page, from] of frames) {
            const end = page * pageSize;
            if (out.length < end) {
                const grown = new Uint8Array(end);
                grown.set(out);
                out = grown;
            }
            out.set(wal.subarray(from, from + pageSize), end - pageSize);
        }
    };
    for (let at = 32; at + 24 + pageSize <= wal.length; at += 24 + pageSize) {
        if (view.getUint32(at + 8) !== salt[0] || view.getUint32(at + 12) !== salt[1]) break;
        sum = walSum(wal.subarray(at, at + 8), bigEndian, sum);
        sum = walSum(wal.subarray(at + 24, at + 24 + pageSize), bigEndian, sum);
        if (sum[0] !== view.getUint32(at + 16) || sum[1] !== view.getUint32(at + 20)) break;
        pending.push([view.getUint32(at), at + 24]);
        const commit = view.getUint32(at + 4);
        if (commit) {
            if (out === db) out = db.slice();
            put(pending);
            pending = [];
            size = commit;
        }
    }
    return size ? out.slice(0, size * pageSize) : null;
}

function release(name) {
    const sah = byName.get(name);
    if (!sah) return;
    byName.delete(name);
    sah.write(header('', 0), { at: 0 });
    sah.truncate(HEADER);
    sah.flush();
    free.push(sah);
}

async function slotFor(name) {
    let sah = byName.get(name);
    if (sah) return sah;
    if (!free.length) await addSlot();
    sah = free.pop();
    sah.write(header(name, MAIN_DB), { at: 0 });
    byName.set(name, sah);
    return sah;
}

// A commit record: a mark written last, the database's new size, then each changed block.
const MARK = 0x56524431;
const RECORD_HEAD = 16;

function put(sah, bytes, at) {
    if (sah.write(bytes, { at }) !== bytes.byteLength) throw new Error('Browser storage is full');
}

function clearRecord(redo) {
    redo.truncate(HEADER);
    redo.flush();
}

function record(redo, size, blocks) {
    const head = new Uint8Array(RECORD_HEAD);
    const view = new DataView(head.buffer);
    view.setFloat64(4, size);
    view.setUint32(12, blocks.length);
    try {
        redo.truncate(HEADER);
        put(redo, head, HEADER);
        let at = HEADER + RECORD_HEAD;
        const entry = new Uint8Array(12);
        const entryView = new DataView(entry.buffer);
        for (const [offset, bytes] of blocks) {
            entryView.setFloat64(0, offset);
            entryView.setUint32(8, bytes.byteLength);
            put(redo, entry, at);
            put(redo, bytes, at + 12);
            at += 12 + bytes.byteLength;
        }
        redo.flush();
        view.setUint32(0, MARK);
        put(redo, head.subarray(0, 4), HEADER);
        redo.flush();
    } catch (e) {
        clearRecord(redo);
        throw e;
    }
}

// The recorded commit, or null when none was finished.
function recorded(redo) {
    const body = contents(redo);
    if (body.length < RECORD_HEAD) return null;
    const view = new DataView(body.buffer);
    if (view.getUint32(0) !== MARK) return null;
    const size = view.getFloat64(4);
    const blocks = [];
    let at = RECORD_HEAD;
    for (let i = view.getUint32(12); i > 0; i--) {
        if (at + 12 > body.length) return null;
        const offset = view.getFloat64(at);
        const end = at + 12 + view.getUint32(at + 8);
        if (end > body.length) return null;
        blocks.push([offset, body.subarray(at + 12, end)]);
        at = end;
    }
    return { size, blocks };
}

function apply(db, size, blocks) {
    for (const [offset, bytes] of blocks) put(db, bytes, HEADER + offset);
    db.truncate(HEADER + size);
    db.flush();
}

// Writes the commit left in `name`'s record, if any, into the database.
async function replay(name) {
    const redo = byName.get(`${name}-redo`);
    if (!redo) return;
    const commit = recorded(redo);
    if (commit) apply(await slotFor(name), commit.size, commit.blocks);
    if (redo.getSize() > HEADER) clearRecord(redo);
}

// Every database, as of its last commit, for the page to hold. A WAL is folded into its
// database and its slot freed: the page writes rollback-journal databases, which the old
// build opens as they are. A rollback journal left by a killed page goes along, for SQLite to
// play back: without it that database stays half written.
async function databases() {
    const out = [];
    for (const name of [...byName.keys()]) {
        if (name.endsWith('-redo')) await replay(name.slice(0, -'-redo'.length));
    }
    for (const [name, sah] of byName) {
        if (/-(wal|journal|shm|redo)$/.test(name)) continue;
        let bytes = contents(sah);
        const wal = byName.get(`${name}-wal`);
        const folded = wal ? foldWal(bytes, contents(wal)) : null;
        if (folded) bytes = folded;
        const walMode = bytes.length >= 20 && (bytes[18] !== 1 || bytes[19] !== 1);
        if (walMode) {
            bytes[18] = 1;
            bytes[19] = 1;
        }
        if (folded || walMode) {
            sah.write(bytes, { at: HEADER });
            sah.truncate(HEADER + bytes.length);
            sah.flush();
        }
        if (wal) release(`${name}-wal`);
        out.push({ name, bytes });
        const journal = byName.get(`${name}-journal`);
        // SQLite's own test of a journal worth playing: a header that wasn't zeroed.
        const undo = journal ? contents(journal) : null;
        if (undo?.length && undo[0]) out.push({ name: `${name}-journal`, bytes: undo, journal: true });
        else if (journal) release(`${name}-journal`);
    }
    for (const name of [...byName.keys()]) if (name.endsWith('-shm')) release(name);
    return out;
}

let files = null;

async function run(data) {
    switch (data.t) {
        case 'write': {
            // An earlier commit that failed part way is finished first.
            await replay(data.name);
            const db = await slotFor(data.name);
            const redo = await slotFor(`${data.name}-redo`);
            record(redo, data.size, data.blocks);
            apply(db, data.size, data.blocks);
            clearRecord(redo);
            return true;
        }
        case 'delete':
            release(data.name);
            // What a database leaves behind holds its pages too.
            release(`${data.name}-journal`);
            release(`${data.name}-redo`);
            return true;
        case 'rename': {
            await replay(data.name);
            release(`${data.name}-redo`);
            for (const suffix of ['', '-journal']) {
                const sah = byName.get(data.name + suffix);
                if (!sah) continue;
                release(data.to + suffix);
                sah.write(header(data.to + suffix, MAIN_DB), { at: 0 });
                sah.flush();
                byName.delete(data.name + suffix);
                byName.set(data.to + suffix, sah);
            }
            return true;
        }
        case 'file':
            return files[data.op](...data.args);
    }
}

const booted = (async () => {
    const level = await probeStorage();
    files = filesFor(level, (path) => postMessage({ t: 'file-changed', path }));
    if (level !== 'persistent') return { level, dbs: [] };
    await openPool();
    return { level, dbs: await databases() };
})();

booted.then(
    ({ level, dbs }) => postMessage({ t: 'ready', level, dbs }, dbs.map((d) => d.bytes.buffer)),
    (e) => postMessage({ t: 'fatal', error: String(e?.message ?? e) }),
);

onmessage = async ({ data }) => {
    try {
        await booted;
        const value = await run(data);
        const transfer = value instanceof Uint8Array ? [value.buffer] : [];
        postMessage({ t: 'result', id: data.id, ok: true, value }, transfer);
    } catch (e) {
        postMessage({ t: 'result', id: data.id, ok: false, error: String(e?.message ?? e) });
    }
};
