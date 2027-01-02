// The first script in every mini app document (the service worker puts it
// there). Two parts: a guard that keeps WebRTC out of reach, then the
// `window.webxdc` API, talking to Vector over a port the parent page hands over.

// ─── Guard ──────────────────────────────────────────────────────────────────
//
// WebRTC reaches the network past every CSP, so the app must never hold a
// working RTCPeerConnection. Deleting it here is only half: any child frame is a
// fresh window with its own copy, reachable through frames[i]. So no frame may
// ever exist. Frame elements can't be created or inserted, HTML strings reach
// the DOM only through a Trusted Types policy that disarms frame tags, and
// `javascript:` navigations (which would load a fresh window) are refused.
(() => {
    'use strict';
    // An app's own `<script src="webxdc.js">` runs this file a second time.
    if (Object.prototype.hasOwnProperty.call(window, '__vectorGuard')) return;
    Object.defineProperty(window, '__vectorGuard', { value: true });

    // Without Trusted Types the string paths can't be closed; refuse to run at all. Vector
    // says why in the app's window; the card drawn here is for when it can't.
    if (!window.trustedTypes || typeof window.trustedTypes.createPolicy !== 'function') {
        window.stop();
        const vector = `${location.protocol}//${location.host.replace(/^[a-z0-9-]+\.xdc\./, '')}`;
        try { window.parent.postMessage({ t: 'xdc-error', kind: 'browser' }, vector); } catch { /* no parent to tell */ }
        const say = () => {
            const root = document.documentElement;
            root.replaceChildren();
            const body = document.createElement('body');
            body.style.cssText = 'margin:0;min-height:100vh;display:flex;align-items:center;justify-content:center;padding:24px;box-sizing:border-box;background:#0a0a0a;font-family:Rubik,system-ui,-apple-system,sans-serif;text-align:center';
            const title = document.createElement('div');
            title.textContent = 'Your browser needs an update';
            title.style.cssText = 'color:#fff;font-size:18px;font-weight:600;margin-bottom:8px';
            const line = document.createElement('div');
            line.textContent = 'Mini apps run in the latest Firefox, Chrome and Safari.';
            line.style.cssText = 'color:#9a9a9a;font-size:14px;line-height:1.45;max-width:320px';
            const card = document.createElement('div');
            card.append(title, line);
            body.append(card);
            root.append(body);
        };
        if (document.documentElement) say(); else addEventListener('DOMContentLoaded', say);
        throw new Error('Trusted Types unavailable: mini app halted');
    }

    const FRAMES = ['iframe', 'frame', 'frameset', 'object', 'embed', 'fencedframe', 'portal'];
    const FRAME_NAMES = new Set(FRAMES);
    const FRAME_SELECTOR = FRAMES.join(',');
    const FRAME_TAG = new RegExp(`<(/?)([\\w.-]+:)?(${FRAMES.join('|')})(?=[\\s/>]|$)`, 'gi');

    const disarm = (s) => String(s).replace(FRAME_TAG, '<$1$2vector-blocked-$3');
    const isFrameName = (name) => FRAME_NAMES.has(String(name).split(':').pop().toLowerCase());
    const blocked = () => new DOMException('Frames are not available to mini apps', 'NotSupportedError');

    const lock = (obj, name, desc) => Object.defineProperty(obj, name, { ...desc, configurable: false });

    // A node about to enter the DOM: refuse it if it is, or holds, a frame.
    function refuseFrames(node) {
        if (!node || typeof node !== 'object') return;
        const t = node.nodeType;
        if (t === 1 && isFrameName(node.localName)) throw blocked();
        if ((t === 1 || t === 9 || t === 11) && typeof node.querySelector === 'function' && node.querySelector(FRAME_SELECTOR)) throw blocked();
    }

    // Documents parsed outside the policy (XHR, DOMParser results) lose their frames.
    function scrub(root) {
        if (!root || typeof root.getElementsByTagName !== 'function') return;
        for (const el of [...root.getElementsByTagName('*')]) if (isFrameName(el.localName)) el.remove();
    }

    // 1. WebRTC and the other ways to a fresh window are gone from this realm.
    const WINDOW_KILL = ['documentPictureInPicture', 'XSLTProcessor'];
    for (const name of [...Object.getOwnPropertyNames(window), ...WINDOW_KILL]) {
        if (!/^(webkit|moz)?RTC/.test(name) && !WINDOW_KILL.includes(name)) continue;
        try { delete window[name]; } catch { /* not configurable */ }
        try { lock(window, name, { value: undefined, writable: false, enumerable: false }); } catch { /* gone */ }
    }
    // Left configurable so an app may declare its own `open`: a locked global makes such a script
    // fail to load. The sandbox denies popups regardless.
    Object.defineProperty(window, 'open', { value: () => null, writable: true, enumerable: true, configurable: true });

    // 2. HTML strings become DOM only through this policy, and it is the only one allowed.
    window.trustedTypes.createPolicy('default', {
        createHTML: (s) => disarm(s),
        // A javascript: URL would run in, and may load, a window this guard never saw.
        createScript: (s, ...sink) => (sink.some((x) => /location|javascript|href/i.test(String(x))) ? null : s),
        createScriptURL: (s) => s,
    });

    // 3. Frame elements can't be made.
    const wrap = (proto, name, before) => {
        const d = proto && Object.getOwnPropertyDescriptor(proto, name);
        if (!d || typeof d.value !== 'function') return;
        const orig = d.value;
        lock(proto, name, { value: function (...args) { before(args, this); return orig.apply(this, args); }, writable: false, enumerable: d.enumerable });
    };
    const wrapSetter = (proto, name, before) => {
        const d = proto && Object.getOwnPropertyDescriptor(proto, name);
        if (!d || typeof d.set !== 'function') return;
        lock(proto, name, { get: d.get, set(v) { before([v], this); d.set.call(this, v); }, enumerable: d.enumerable });
    };

    wrap(Document.prototype, 'createElement', ([name]) => { if (isFrameName(name)) throw blocked(); });
    wrap(Document.prototype, 'createElementNS', ([, name]) => { if (isFrameName(name)) throw blocked(); });
    wrap(DOMImplementation.prototype, 'createDocument', ([, name]) => { if (name && isFrameName(name)) throw blocked(); });
    wrap(CustomElementRegistry.prototype, 'define', ([, , opts]) => { if (opts && opts.extends && isFrameName(opts.extends)) throw blocked(); });

    // 4. Nothing holding a frame can be inserted anywhere.
    const nodesIn = (args) => args.forEach(refuseFrames);
    for (const m of ['appendChild', 'insertBefore', 'replaceChild']) wrap(Node.prototype, m, nodesIn);
    for (const proto of [Element.prototype, Document.prototype, DocumentFragment.prototype]) {
        for (const m of ['append', 'prepend', 'replaceChildren', 'moveBefore']) wrap(proto, m, nodesIn);
    }
    for (const proto of [Element.prototype, CharacterData.prototype, DocumentType.prototype]) {
        for (const m of ['before', 'after', 'replaceWith']) wrap(proto, m, nodesIn);
    }
    wrap(Element.prototype, 'insertAdjacentElement', ([, el]) => refuseFrames(el));
    wrap(Range.prototype, 'insertNode', nodesIn);
    wrap(Range.prototype, 'surroundContents', nodesIn);
    wrap(HTMLSelectElement.prototype, 'add', nodesIn);
    wrap(window.HTMLOptionsCollection && HTMLOptionsCollection.prototype, 'add', nodesIn);
    wrapSetter(Document.prototype, 'body', nodesIn);
    for (const p of ['caption', 'tHead', 'tFoot']) wrapSetter(HTMLTableElement.prototype, p, nodesIn);

    // HTML handed to APIs outside Trusted Types' reach is disarmed the same way.
    wrap(Document.prototype, 'execCommand', (args) => { if (typeof args[2] === 'string') args[2] = disarm(args[2]); });
    for (const proto of [Element.prototype, window.ShadowRoot && ShadowRoot.prototype]) {
        wrap(proto, 'setHTML', (args) => { if (typeof args[0] === 'string') args[0] = disarm(args[0]); });
    }
    if (typeof Document.parseHTML === 'function') {
        const parse = Document.parseHTML;
        lock(Document, 'parseHTML', { value: (html, opts) => parse.call(Document, disarm(html), opts), writable: false });
    }
    for (const prop of ['responseXML', 'response']) {
        const d = Object.getOwnPropertyDescriptor(XMLHttpRequest.prototype, prop);
        if (d && d.get) lock(XMLHttpRequest.prototype, prop, { get() { const v = d.get.call(this); if (v instanceof Document) scrub(v); return v; }, enumerable: d.enumerable });
    }
    {
        const parse = DOMParser.prototype.parseFromString;
        lock(DOMParser.prototype, 'parseFromString', { value: function (...args) { const doc = parse.apply(this, args); scrub(doc); return doc; }, writable: false });
    }

    // Pasted or dropped markup is the user's input, and stays frameless too.
    for (const type of ['paste', 'drop', 'beforeinput']) {
        addEventListener(type, (e) => {
            const dt = e.clipboardData || e.dataTransfer;
            const html = dt && dt.getData && dt.getData('text/html');
            if (html && disarm(html) !== html) { e.preventDefault(); e.stopImmediatePropagation(); }
        }, true);
    }

    // A frame element, should one ever exist, opens onto nothing.
    for (const ctor of ['HTMLIFrameElement', 'HTMLFrameElement', 'HTMLObjectElement', 'HTMLEmbedElement', 'HTMLFencedFrameElement']) {
        const proto = window[ctor] && window[ctor].prototype;
        if (!proto) continue;
        for (const prop of ['contentWindow', 'contentDocument']) {
            if (Object.getOwnPropertyDescriptor(proto, prop)) lock(proto, prop, { get: () => null, enumerable: true });
        }
        if (proto.getSVGDocument) lock(proto, 'getSVGDocument', { value: () => null, writable: false });
    }

    // 5. Backstop: anything that slipped through is removed and reported.
    new MutationObserver((records) => {
        for (const r of records) {
            for (const n of r.addedNodes) {
                if (n.nodeType !== 1) continue;
                if (isFrameName(n.localName)) { n.remove(); console.warn('[webxdc] removed a frame'); } else scrub(n);
            }
        }
    }).observe(document, { childList: true, subtree: true });

})();

// ─── Bridge ─────────────────────────────────────────────────────────────────
(() => {
    'use strict';
    if (window.webxdc) return;
    const META = __VECTOR_META__;

    let port = null;
    const portReady = new Promise((resolve) => {
        addEventListener('message', function take(e) {
            if (e.source !== window.parent || e.origin !== META.parent || e.data?.t !== 'xdc-port' || !e.ports[0]) return;
            removeEventListener('message', take);
            port = e.ports[0];
            port.onmessage = onPort;
            resolve(port);
        });
    });
    window.parent.postMessage({ t: 'xdc-hello' }, META.parent);

    // Safari keeps a frame's storage only for the session when the frame is another origin
    // than the page, however same-site, so Vector keeps a copy of this app's localStorage and
    // IndexedDB in its own storage: sent after changes, as the page hides, and when Vector asks.
    let store = null;
    try { store = window.localStorage; } catch { /* blocked */ }
    let saveTimer = 0;
    function save() {
        clearTimeout(saveTimer);
        saveTimer = 0;
        if (!store) return;
        const data = {};
        for (let i = 0; i < store.length; i++) {
            const key = store.key(i);
            data[key] = store.getItem(key);
        }
        portReady.then((p) => p.postMessage({ t: 'ls-save', data }));
    }
    if (store) {
        for (const name of ['setItem', 'removeItem', 'clear']) {
            const orig = Storage.prototype[name];
            Storage.prototype[name] = function (...args) {
                const result = orig.apply(this, args);
                if (this === store && !saveTimer) saveTimer = setTimeout(save, 250);
                return result;
            };
        }
    }

    // IndexedDB: every database whole (version, stores, indexes, records), a second after the
    // last write lands and at least every five seconds while writes keep coming. Safari lists
    // no databases to a frame like this one, so the ones this page opens are tracked too, and
    // Vector keeps any database the app left alone as it last had it.
    const idb = window.indexedDB || null;
    const openTx = window.IDBDatabase && IDBDatabase.prototype.transaction;
    const opened = new Set();
    const deleted = new Set();
    let idbTimer = 0;
    let idbDue = 0;
    let idbRunning = null;
    const settle = (req) => new Promise((resolve, reject) => {
        req.onsuccess = () => resolve(req.result);
        req.onerror = () => reject(req.error);
    });
    async function snapshotDb(name) {
        const db = await new Promise((resolve, reject) => {
            const req = idb.open(name);
            req.onsuccess = () => resolve(req.result);
            req.onerror = () => reject(req.error);
            // A database that didn't exist a moment ago: nothing to keep.
            req.onupgradeneeded = () => { req.transaction.abort(); };
        });
        db.onversionchange = () => db.close();
        try {
            const names = [...db.objectStoreNames];
            // Every read is asked for at once, so the transaction can't commit between them.
            const tx = names.length ? openTx.call(db, names, 'readonly') : null;
            const stores = await Promise.all(names.map((storeName) => {
                const s = tx.objectStore(storeName);
                const shape = {
                    name: storeName,
                    keyPath: s.keyPath,
                    autoIncrement: s.autoIncrement,
                    indexes: [...s.indexNames].map((n) => { const i = s.index(n); return { name: n, keyPath: i.keyPath, unique: i.unique, multiEntry: i.multiEntry }; }),
                };
                return Promise.all([settle(s.getAllKeys()), settle(s.getAll())]).then(([keys, values]) => ({ ...shape, keys, values }));
            }));
            return { name, version: db.version, stores };
        } finally {
            db.close();
        }
    }
    function saveIdb() {
        clearTimeout(idbTimer);
        idbTimer = 0;
        idbDue = 0;
        if (!idb) return Promise.resolve();
        // One at a time; a write during one is taken by the next.
        idbRunning = (idbRunning || Promise.resolve()).then(async () => {
            const names = new Set(opened);
            try { for (const info of await idb.databases()) if (info.name) names.add(info.name); } catch { /* unlisted */ }
            const dbs = [];
            for (const name of names) {
                try { dbs.push(await snapshotDb(name)); } catch { /* deleted or blocked meanwhile */ }
            }
            const p = await portReady;
            p.postMessage({ t: 'idb-save', data: { v: 1, dbs, deleted: [...deleted] } });
        }).catch(() => {});
        return idbRunning;
    }
    function idbChanged() {
        const now = Date.now();
        if (!idbDue) idbDue = now + 5000;
        clearTimeout(idbTimer);
        idbTimer = setTimeout(saveIdb, Math.max(0, Math.min(1000, idbDue - now)));
    }
    if (idb && openTx) {
        IDBDatabase.prototype.transaction = function (stores, mode, ...rest) {
            const tx = openTx.call(this, stores, mode, ...rest);
            if (mode === 'readwrite') tx.addEventListener('complete', idbChanged);
            return tx;
        };
        const openDb = IDBFactory.prototype.open;
        IDBFactory.prototype.open = function (name, ...rest) {
            const req = openDb.call(this, name, ...rest);
            req.addEventListener('success', () => { opened.add(String(name)); deleted.delete(String(name)); });
            return req;
        };
        const deleteDb = IDBFactory.prototype.deleteDatabase;
        IDBFactory.prototype.deleteDatabase = function (name, ...rest) {
            const req = deleteDb.call(this, name, ...rest);
            req.addEventListener('success', () => { opened.delete(String(name)); deleted.add(String(name)); idbChanged(); });
            return req;
        };
    }

    addEventListener('pagehide', () => { save(); saveIdb(); });
    document.addEventListener('visibilitychange', () => {
        if (document.visibilityState === 'hidden') { save(); saveIdb(); }
    });

    let channel = null;
    let listener = null;
    const queued = [];
    const pending = new Map();
    let nextCall = 1;
    let updateListener = null;
    let updateChannel = 0;
    const joins = [];

    function call(op, args) {
        const id = nextCall++;
        return new Promise((resolve, reject) => {
            pending.set(id, [resolve, reject]);
            portReady.then((p) => p.postMessage({ t: 'call', id, op, args: args || {} }));
        });
    }

    function deliverUpdates(list) {
        if (!updateListener || !Array.isArray(list)) return;
        for (const u of list) {
            try { updateListener(u); } catch (e) { console.error('[webxdc] update listener threw:', e); }
        }
    }

    function toBase64(bytes) {
        let s = '';
        for (let i = 0; i < bytes.length; i += 0x8000) s += String.fromCharCode.apply(null, bytes.subarray(i, i + 0x8000));
        return btoa(s);
    }

    function fileToBase64(file) {
        if (file.base64 !== undefined) return Promise.resolve(file.base64);
        if (file.plainText !== undefined) return Promise.resolve(toBase64(new TextEncoder().encode(file.plainText)));
        if (file.blob !== undefined) return file.blob.arrayBuffer().then((b) => toBase64(new Uint8Array(b)));
        return Promise.reject(new Error('sendToChat: file needs one of base64, plainText or blob'));
    }

    let voiceHeard = [];
    let voiceLast = null;
    function tellVoice({ t, ...state }) {
        voiceLast = state.joined ? state : null;
        for (const cb of voiceHeard) {
            try { cb(state); } catch (e) { console.error('[vector] voice listener threw:', e); }
        }
        if (!state.joined) voiceHeard = [];
    }

    function onPort({ data }) {
        if (data?.t === 'reply') {
            const p = pending.get(data.id);
            if (!p) return;
            pending.delete(data.id);
            p[data.ok ? 0 : 1](data.ok ? data.value : new Error(String(data.value)));
            return;
        }
        if (data?.t === 'updates') {
            if (data.channel === updateChannel) deliverUpdates(data.list);
            return;
        }
        if (data?.t === 'presence-join') {
            for (const cb of joins) {
                try { cb({ addr: data.addr }); } catch (e) { console.error('[vector] onJoin listener threw:', e); }
            }
            return;
        }
        if (data?.t === 'voice') {
            tellVoice(data);
            return;
        }
        if (data?.t === 'flush') {
            save();
            saveIdb().then(() => port.postMessage({ t: 'flushed' }));
            return;
        }
        if (data?.t !== 'rt-data' || !channel) return;
        if (listener) listener(data.data);
        else if (queued.length < 256) queued.push(data.data);
    }

    window.webxdc = {
        selfAddr: META.selfAddr,
        selfName: META.selfName,
        sendUpdateInterval: 1000,
        sendUpdateMaxSize: META.sendUpdateMaxSize,
        isAppSender: !!META.appSender,
        isBroadcast: !!META.broadcast,
        setUpdateListener(fn, serial) {
            updateListener = fn;
            updateChannel = nextCall++;
            return call('get_updates', { last_known_serial: serial || 0, channel: updateChannel })
                .then(deliverUpdates)
                .catch((e) => console.error('[webxdc] Failed to get updates:', e));
        },
        getAllUpdates() {
            console.warn('[webxdc] getAllUpdates() is deprecated; use setUpdateListener()');
            return call('get_updates', { last_known_serial: 0 });
        },
        sendUpdate(update) {
            call('send_update', { update }).catch((e) => console.error('[webxdc] sendUpdate failed:', e));
        },
        sendToChat(message) {
            if (!message || (!message.file && !message.text)) return Promise.reject(new Error('sendToChat: needs a file or text'));
            const file = message.file;
            const prepared = file ? fileToBase64(file).then((base64) => ({ name: file.name, base64 })) : Promise.resolve(null);
            return prepared
                .then((f) => call('send_to_chat', { text: message.text || null, subject: message.subject || null, html: message.html || null, file: f }))
                .then(() => {});
        },
        importFiles(filter) {
            filter = filter || {};
            return call('import_files', { extensions: filter.extensions || [], mime_types: filter.mimeTypes || [], multiple: !!filter.multiple })
                .then((files) => (files || []).map((f) => {
                    const bin = atob(f.base64);
                    const bytes = new Uint8Array(bin.length);
                    for (let i = 0; i < bin.length; i++) bytes[i] = bin.charCodeAt(i);
                    return new File([bytes], f.name, { type: f.mime || '' });
                }));
        },
        joinRealtimeChannel() {
            if (channel) return channel;
            portReady.then((p) => p.postMessage({ t: 'rt-join' }));
            channel = {
                setListener(fn) {
                    listener = fn;
                    while (listener && queued.length) listener(queued.shift());
                },
                send(data) {
                    if (!(data instanceof Uint8Array)) throw new TypeError('realtime data must be a Uint8Array');
                    if (data.byteLength > 128000) throw new RangeError('realtime data exceeds 128000 bytes');
                    const copy = data.slice();
                    portReady.then((p) => p.postMessage({ t: 'rt-send', data: copy }, [copy.buffer]));
                },
                leave() {
                    portReady.then((p) => p.postMessage({ t: 'rt-leave' }));
                    channel = null;
                    listener = null;
                    queued.length = 0;
                },
            };
            return channel;
        },
    };
    // Vector-only APIs, the desktop's `window.vector`: hosts that offer them say so in META, and
    // plain WebXDC hosts leave it undefined so apps feature-detect it.
    if (META.vector && !window.vector) {
        const presence = Object.freeze({
            set(o) {
                o = o || {};
                const party = o.party && typeof o.party === 'object' ? [o.party.size | 0, o.party.max | 0] : null;
                return call('presence_set', {
                    details: o.details == null ? null : String(o.details),
                    state: o.state == null ? null : String(o.state),
                    party,
                    start: typeof o.start === 'number' ? Math.floor(o.start) : null,
                    end: typeof o.end === 'number' ? Math.floor(o.end) : null,
                    joinable: o.joinable === 'public' ? 'public' : (o.joinable ? 'members' : null),
                });
            },
            clear() { return call('presence_clear'); },
            onJoin(cb) { if (typeof cb === 'function') joins.push(cb); },
        });
        const change = (c) => call('voice_change', { change: c });
        const party = Object.freeze({
            space(s) { return change({ op: 'space', space: s || {} }); },
            listener(l) { return change({ op: 'listener', listener: l }); },
            players(p) { return change({ op: 'players', players: p || {} }); },
            reach(r) { return change({ op: 'reach', reach: +r }); },
            onchange(cb) {
                if (typeof cb !== 'function') return;
                voiceHeard.push(cb);
                if (voiceLast) cb(voiceLast);
            },
            leave() { return call('voice_leave'); },
        });
        const voice = Object.freeze({
            join(o) { return call('voice_join', { unplaced: o?.unplaced === 'nowhere' ? 'nowhere' : null }).then(() => party); },
        });
        Object.defineProperty(window, 'vector', { value: Object.freeze({ version: 1, presence, voice }) });
    }
})();
