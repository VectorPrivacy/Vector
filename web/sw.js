// Vector Web: serves the backend's files to the page, as asset:// does on desktop.
// `convertFileSrc(path)` yields `/vfs<path>`; the file lives in OPFS under `files<path>`.
// These bytes are other people's: every response is sandboxed, and only passive
// types render; anything else downloads.
importScripts('/bells.js');

const PREFIX = '/vfs/';

const TYPES = {
    png: 'image/png', jpg: 'image/jpeg', jpeg: 'image/jpeg', gif: 'image/gif', webp: 'image/webp',
    avif: 'image/avif', svg: 'image/svg+xml', bmp: 'image/bmp', ico: 'image/x-icon',
    mp4: 'video/mp4', webm: 'video/webm', mov: 'video/quicktime', mkv: 'video/x-matroska',
    mp3: 'audio/mpeg', m4a: 'audio/mp4', aac: 'audio/aac', ogg: 'audio/ogg', opus: 'audio/ogg',
    wav: 'audio/wav', flac: 'audio/flac', weba: 'audio/webm',
    txt: 'text/plain; charset=utf-8',
};

const SANDBOX = {
    'Content-Security-Policy': "sandbox; default-src 'none'; img-src 'self' data:; media-src 'self'; style-src 'unsafe-inline'",
    'X-Content-Type-Options': 'nosniff',
    'Cache-Control': 'no-cache',
};

// The UI's own icons and fonts, cache-first: WebKit ignores stale-while-revalidate, so once
// their max-age ran out every launch waited on the server before they painted. The name
// carries a hash of their contents (build-web.mjs), so a deploy that changes one replaces it.
const ASSETS = 'vector-assets-dev';
const ASSET_DIRS = ['/icons/', '/fonts/'];

self.addEventListener('install', () => self.skipWaiting());
self.addEventListener('activate', (e) => e.waitUntil((async () => {
    for (const key of await caches.keys()) {
        if (key.startsWith('vector-assets-') && key !== ASSETS) await caches.delete(key);
    }
    await self.clients.claim();
})()));

async function cachedAsset(request) {
    const cache = await caches.open(ASSETS);
    const hit = await cache.match(request, { ignoreSearch: true });
    if (hit) return hit;
    const res = await fetch(request);
    if (res.ok) await cache.put(request, res.clone());
    return res;
}

// Directory handles by path: a burst of files from one folder (a chat's avatars) walks
// OPFS once. A folder removed since is found stale on use, and walked again.
const dirs = new Map();

async function dirOf(parts) {
    const key = parts.join('/');
    let dir = dirs.get(key);
    if (!dir) {
        dir = parts.length
            ? await (await dirOf(parts.slice(0, -1))).getDirectoryHandle(parts[parts.length - 1])
            : await (await navigator.storage.getDirectory()).getDirectoryHandle('files');
        dirs.set(key, dir);
    }
    return dir;
}

async function openFile(path) {
    const parts = path.split('/').filter(Boolean);
    const name = parts.pop();
    try {
        return await (await (await dirOf(parts)).getFileHandle(name)).getFile();
    } catch {
        dirs.clear();
        return (await (await dirOf(parts)).getFileHandle(name)).getFile();
    }
}

async function serve(request, path) {
    let file;
    try { file = await openFile(path); } catch { return new Response('Not found', { status: 404, headers: SANDBOX }); }
    const ext = path.split('.').pop().toLowerCase();
    const type = TYPES[ext];
    const headers = { ...SANDBOX, 'Content-Type': type || 'application/octet-stream', 'Accept-Ranges': 'bytes' };
    if (!type) headers['Content-Disposition'] = 'attachment';
    const range = request.headers.get('Range');
    const m = range && /bytes=(\d*)-(\d*)/.exec(range);
    if (m) {
        const size = file.size;
        let start = m[1] === '' ? size - Number(m[2]) : Number(m[1]);
        let end = m[1] !== '' && m[2] !== '' ? Number(m[2]) : size - 1;
        start = Math.max(0, start);
        end = Math.min(end, size - 1);
        if (start > end) return new Response(null, { status: 416, headers: { ...SANDBOX, 'Content-Range': `bytes */${size}` } });
        return new Response(file.slice(start, end + 1), {
            status: 206,
            headers: { ...headers, 'Content-Range': `bytes ${start}-${end}/${size}`, 'Content-Length': String(end - start + 1) },
        });
    }
    return new Response(file, { headers: { ...headers, 'Content-Length': String(file.size) } });
}

// A video or sound played while it downloads: the page that opened the stream holds its
// bytes (backend/stream_web.rs) and hands them over a block at a time.
const STREAM = '/__vector/stream/';
const OPEN_ENDED = 4 * 1024 * 1024;

function askPage(client, message) {
    return new Promise((resolve) => {
        const channel = new MessageChannel();
        const timer = setTimeout(() => resolve(null), 45000);
        channel.port1.onmessage = (e) => { clearTimeout(timer); resolve(e.data); };
        client.postMessage(message, [channel.port2]);
    });
}

async function serveStream(e, id) {
    const client = await self.clients.get(e.clientId);
    if (!client) return new Response('Not found', { status: 404, headers: SANDBOX });
    const ask = (at) => askPage(client, { type: 'vector-stream', id, at });
    const range = /bytes=(\d+)-(\d*)/.exec(e.request.headers.get('Range') || '');
    const start = range ? Number(range[1]) : 0;
    let chunk = await ask(start);
    if (!chunk?.bytes) return new Response('Not found', { status: 404, headers: SANDBOX });
    const { total, mime } = chunk;
    if (start >= total) return new Response(null, { status: 416, headers: { ...SANDBOX, 'Content-Range': `bytes */${total}` } });
    // An open-ended read is answered in part, so no one response outlives this worker.
    const end = !range ? total - 1 : Math.min(total - 1, range[2] ? Number(range[2]) : start + OPEN_ENDED - 1);
    let at = start;
    const body = new ReadableStream({
        async pull(out) {
            chunk ??= await ask(at);
            if (!chunk?.bytes) return out.error(new Error('stream ended'));
            const part = chunk.bytes.subarray(0, end + 1 - at);
            chunk = null;
            at += part.length;
            out.enqueue(part);
            if (at > end) out.close();
        },
    }, { highWaterMark: 0 });
    const headers = { ...SANDBOX, 'Cache-Control': 'no-store', 'Content-Type': /^(video|audio)\//.test(mime) ? mime : 'application/octet-stream', 'Accept-Ranges': 'bytes', 'Content-Length': String(end - start + 1) };
    if (range) headers['Content-Range'] = `bytes ${start}-${end}/${total}`;
    return new Response(body, { status: range ? 206 : 200, headers });
}

self.addEventListener('message', (e) => {
    if (e.data?.type === 'vector-stream-ping') e.ports[0]?.postMessage(true);
});

self.addEventListener('fetch', (e) => {
    const url = new URL(e.request.url);
    if (url.origin !== location.origin) return;
    if (url.pathname.startsWith(STREAM)) return e.respondWith(serveStream(e, url.pathname.slice(STREAM.length)));
    if (e.request.method === 'GET' && ASSET_DIRS.some((d) => url.pathname.startsWith(d))) return e.respondWith(cachedAsset(e.request));
    if (!url.pathname.startsWith(PREFIX)) return;
    let path;
    try { path = decodeURIComponent(url.pathname.slice(PREFIX.length - 1)); } catch { return; }
    if (path.split('/').includes('..')) return e.respondWith(new Response('Bad path', { status: 400 }));
    e.respondWith(serve(e.request, path));
});

// --- Notifications while Vector is closed (web/push.js, vector_core::push) ---------------
// A contact's Vector wrote the notification and encrypted it to this device; the browser
// has already decrypted it. It names the sender only by a handle this device issued, and
// carries a MAC made with that contact's key, so a sender can't pose as someone else. The
// name shown is always this device's own. iOS shows something for every push no matter
// what, so anything unverifiable becomes the generic notice rather than nothing.
const PUSH_CACHE = 'vector-push';
const PUSH_STATE = '/__vector/push/state';
const PUSH_BADGE = '/__vector/push/badge';
const WEBKIT = /AppleWebKit/.test(self.navigator.userAgent) && !/Chrome|Chromium|Edg|Android/.test(self.navigator.userAgent);

/** The key web/push.js seals the state under. */
function stateKey() {
    return new Promise((resolve, reject) => {
        const open = indexedDB.open('vector-push', 1);
        open.onupgradeneeded = () => open.result.createObjectStore('keys');
        open.onerror = () => reject(open.error);
        open.onsuccess = () => {
            const db = open.result;
            const req = db.transaction('keys').objectStore('keys').get('state');
            req.onsuccess = () => { db.close(); resolve(req.result); };
            req.onerror = () => { db.close(); reject(req.error); };
        };
    });
}

async function pushState() {
    try {
        const res = await (await caches.open(PUSH_CACHE)).match(PUSH_STATE);
        if (!res) return null;
        // An app from before it was sealed wrote JSON.
        if (res.headers.get('Content-Type')?.includes('json')) return await res.json();
        const kept = new Uint8Array(await res.arrayBuffer());
        const plain = await crypto.subtle.decrypt({ name: 'AES-GCM', iv: kept.slice(0, 12) }, await stateKey(), kept.slice(12));
        return JSON.parse(new TextDecoder().decode(plain));
    } catch { return null; }
}

const hexBytes = (h) => Uint8Array.from(h.match(/../g) || [], (b) => parseInt(b, 16));
const bytesHex = (b) => [...new Uint8Array(b)].map((x) => x.toString(16).padStart(2, '0')).join('');

async function verified(data, contact) {
    if (typeof data?.a !== 'string' || !/^[0-9a-f]{64}$/.test(contact?.mk || '')) return false;
    const key = await crypto.subtle.importKey('raw', hexBytes(contact.mk), { name: 'HMAC', hash: 'SHA-256' }, false, ['sign']);
    const text = `vector-push/1\n${data.h}\n${data.k}\n${data.m}\n${data.t}\n${data.x}`;
    const mac = bytesHex(await crypto.subtle.sign('HMAC', key, new TextEncoder().encode(text))).slice(0, 32);
    return mac === data.a;
}

/** What a call notice says, chosen here: a call's notice carries no text of the sender's. */
const CALLS = { call: 'Incoming call', video_call: 'Incoming video call', missed_call: 'Missed call' };

async function describe(data) {
    const state = await pushState();
    if (data?.vp === 2) return self.__vectorBells.describe(data, state);
    const contact = state?.contacts?.[data?.h];
    if (!contact || !(await verified(data, contact))) return null;
    const call = CALLS[data.k];
    if (call) {
        const named = state.privacy === 'hide_sender' || state.privacy === 'hide_all' ? 'Vector' : (contact.name || 'Vector');
        const icon = named === 'Vector' ? null : contact.icon;
        return { title: named, body: call, icon, chat: contact.npub, call: String(data.m || ''), kind: data.k };
    }
    let text = String(data.x || '').slice(0, 1000);
    // Streaming: nobody here can be checked for consent, so every mention is hidden.
    if (state.streamer) text = text.replace(/(?:@|nostr:)?(?:npub1|nprofile1)[02-9ac-hj-np-z]+/gi, '@•••••');
    const name = contact.name || 'New message';
    // A picture names the sender too, so it goes only where the name does.
    const icon = state.privacy === 'hide_sender' || state.privacy === 'hide_all' ? null : contact.icon;
    const shown = {
        full: { title: name, body: text },
        hide_content: { title: name, body: data.k === 'file' ? 'Sent you a file' : 'Sent you a message' },
        hide_sender: { title: 'New message', body: text },
        hide_all: { title: 'Vector', body: 'You received a message' },
    }[state.privacy] || { title: name, body: text };
    return { ...shown, icon, chat: contact.npub };
}

async function bumpBadge() {
    try {
        const cache = await caches.open(PUSH_CACHE);
        const res = await cache.match(PUSH_BADGE);
        const n = (res ? Number(await res.text()) || 0 : 0) + 1;
        await cache.put(PUSH_BADGE, new Response(String(n)));
        // During a declarative push WebKit can leave this promise pending: the event gives it
        // half a second, since a closed app's worker ends with the event.
        const set = self.navigator.setAppBadge?.(n)?.catch?.(() => {});
        await Promise.race([set, new Promise((resolve) => setTimeout(resolve, 500))]);
    } catch {}
}

/** Where in the app a chat opens, in the app's own link grammar. */
const placeOf = (at) => (!at?.chat ? '/' : at.community ? `/#go/c/${at.community}/${at.chat}` : `/#dm/${at.chat}`);

async function onPush(event) {
    // iOS 18.4+ parses the declarative message itself and hands over its proposal; other
    // browsers deliver the same JSON as data.
    let message = null;
    if (!event.notification) {
        try { message = event.data?.json(); } catch {}
    }
    const data = event.notification?.data ?? message?.notification?.data;
    let shown = null;
    try { shown = await describe(data); } catch {}
    // A window of ours in front already shows the message; only WebKit insists on a notice
    // (three pushes without one and it revokes the subscription), declarative or not.
    if (!event.notification && !WEBKIT) {
        const wins = await self.clients.matchAll({ type: 'window', includeUncontrolled: true });
        if (wins.some((w) => w.visibilityState === 'visible' && w.focused)) return;
    }
    const origin = self.location.origin;
    const title = shown?.title || 'Vector';
    const ringing = shown?.kind === 'call' || shown?.kind === 'video_call';
    const options = {
        body: shown?.body || 'New message',
        // A call's notices share a tag, so where tags replace, the missed call takes the ring's place.
        tag: shown?.call ? `call:${shown.call}` : shown?.chat ? `chat:${shown.chat}` : 'vector',
        icon: shown?.icon || '/icon-192.png',
        data: { chat: shown?.chat || null, community: shown?.community || null, call: ringing ? shown.call : null },
        navigate: `${origin}${placeOf(shown)}`,
    };
    if (ringing) {
        // A ring stays until it is answered, and buzzes like one where the system allows.
        options.requireInteraction = true;
        options.renotify = true;
        options.vibrate = [700, 400, 700, 400, 700, 400, 700];
    }
    if (shown?.kind === 'missed_call') {
        // iOS never replaces by tag: the ring is closed by hand.
        const rings = await self.registration.getNotifications().catch(() => []);
        for (const n of rings) if (n.data?.call && n.data.call === shown.call) n.close();
    }
    // Both inside the push event, which a closed app's worker doesn't outlive.
    await Promise.all([self.registration.showNotification(title, options), ringing ? null : bumpBadge()]);
}

self.addEventListener('push', (event) => event.waitUntil(onPush(event)));

self.addEventListener('notificationclick', (event) => {
    event.notification.close();
    const chat = event.notification.data?.chat || null;
    event.waitUntil((async () => {
        const wins = await self.clients.matchAll({ type: 'window', includeUncontrolled: true });
        if (wins.length) {
            const win = wins.find((w) => w.focused) || wins[0];
            await win.focus().catch(() => {});
            if (chat) win.postMessage({ type: 'vector-open-chat', chat });
            return;
        }
        await self.clients.openWindow(placeOf(event.notification.data));
    })());
});
