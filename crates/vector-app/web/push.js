// Notify When Closed on the web: the browser's push subscription, the state /sw.js reads,
// and the Home Screen badge. Same keys and caches as the v0.5.2 web build, so a device's
// subscription and every ticket its contacts hold carry over.
(() => {
    const KEY = 'vector-push-device';
    const CACHE = 'vector-push';
    const STATE_URL = '/__vector/push/state';
    const BADGE_URL = '/__vector/push/badge';

    const standalone = matchMedia('(display-mode: standalone)').matches || navigator.standalone === true;
    const ios = /iP(hone|ad|od)/.test(navigator.platform) || (navigator.platform === 'MacIntel' && navigator.maxTouchPoints > 1);
    let reg = null;
    let vapid = null;

    const kept = () => { try { return JSON.parse(localStorage.getItem(KEY) || 'null'); } catch { return null; } };
    const keep = (d) => { try { d ? localStorage.setItem(KEY, JSON.stringify(d)) : localStorage.removeItem(KEY); } catch {} };
    const hex = (n) => [...crypto.getRandomValues(new Uint8Array(n))].map((b) => b.toString(16).padStart(2, '0')).join('');
    const b64url = (buf) => btoa(String.fromCharCode(...new Uint8Array(buf))).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
    const unb64url = (s) => Uint8Array.from(atob(s.replace(/-/g, '+').replace(/_/g, '/')), (c) => c.charCodeAt(0));

    function supported() {
        if (globalThis.__vectorPool?.level !== 'persistent') return 'unsupported';
        if (!('serviceWorker' in navigator)) return 'unsupported';
        // iOS only lets a Home Screen app receive pushes.
        if (!('PushManager' in window)) return ios && !standalone ? 'install' : 'unsupported';
        return 'ok';
    }

    // Made ahead of time: iOS only allows subscribe inside the tap, and an await spends it.
    async function prepare() {
        if (supported() !== 'ok') return;
        reg = await navigator.serviceWorker.ready.catch(() => null);
        const d = kept();
        if (d?.vapid && d?.vapidPublic) { vapid = { secret: d.vapid, public: d.vapidPublic }; return; }
        const pair = await crypto.subtle.generateKey({ name: 'ECDSA', namedCurve: 'P-256' }, true, ['sign', 'verify']);
        const jwk = await crypto.subtle.exportKey('jwk', pair.privateKey);
        vapid = { secret: jwk.d, public: b64url(await crypto.subtle.exportKey('raw', pair.publicKey)) };
    }
    let ready = null;
    const prepared = () => (ready ??= prepare().catch((e) => console.warn('[Push] prepare failed:', e)));

    function deviceFrom(sub, previous) {
        const json = sub.toJSON();
        const device = {
            id: previous?.endpoint === json.endpoint && previous?.id ? previous.id : hex(16),
            endpoint: json.endpoint,
            p256dh: json.keys.p256dh,
            auth: json.keys.auth,
            vapid: vapid.secret,
            vapidPublic: vapid.public,
            origin: location.origin,
        };
        keep(device);
        const { vapidPublic, ...forAccount } = device;
        return JSON.stringify(forAccount);
    }

    async function status() {
        const s = supported();
        if (s !== 'ok') return s;
        if (globalThis.Notification?.permission === 'denied') return 'denied';
        await prepared();
        const sub = await reg?.pushManager.getSubscription().catch(() => null);
        return sub && kept()?.endpoint === sub.endpoint ? 'on' : 'off';
    }

    // Called straight from the tap, so subscribe still holds its user activation.
    function enable() {
        if (!reg || !vapid) return Promise.reject('not ready');
        const key = unb64url(vapid.public);
        return reg.pushManager.subscribe({ userVisibleOnly: true, applicationServerKey: key }).then(
            (sub) => deviceFrom(sub, kept()),
            async (e) => {
                // A subscription made with another key blocks this one: drop it and retry.
                const old = await reg.pushManager.getSubscription().catch(() => null);
                if (!old) throw String(e?.message || e);
                await old.unsubscribe().catch(() => {});
                return deviceFrom(await reg.pushManager.subscribe({ userVisibleOnly: true, applicationServerKey: key }), null);
            },
        );
    }

    async function disable() {
        await prepared();
        const sub = await reg?.pushManager.getSubscription().catch(() => null);
        await sub?.unsubscribe().catch(() => {});
        keep(null);
    }

    async function forget() {
        if (supported() === 'ok') await disable();
        keep(null);
        await globalThis.caches?.delete(CACHE).catch(() => {});
        await keyStore('readwrite', (s) => s.delete('state')).catch(() => {});
    }

    // Safari never says when a subscription changes: re-made here when it went missing.
    async function sync() {
        if (supported() !== 'ok') return null;
        await prepared();
        const d = kept();
        if (!d || globalThis.Notification?.permission !== 'granted') return null;
        let sub = await reg?.pushManager.getSubscription().catch(() => null);
        sub ??= await reg?.pushManager.subscribe({ userVisibleOnly: true, applicationServerKey: unb64url(d.vapidPublic) }).catch(() => null);
        return sub ? deviceFrom(sub, d) : null;
    }

    // The state names contacts and opens Communities' pushes, so the disk holds it sealed: the
    // key stays in IndexedDB, usable by this origin's code and readable by nothing.
    function keyStore(mode, act) {
        return new Promise((resolve, reject) => {
            const open = indexedDB.open('vector-push', 1);
            open.onupgradeneeded = () => open.result.createObjectStore('keys');
            open.onerror = () => reject(open.error);
            open.onsuccess = () => {
                const db = open.result;
                const tx = db.transaction('keys', mode);
                const req = act(tx.objectStore('keys'));
                tx.oncomplete = () => { db.close(); resolve(req.result); };
                tx.onerror = tx.onabort = () => { db.close(); reject(tx.error); };
            };
        });
    }

    async function stateKey() {
        const held = await keyStore('readonly', (s) => s.get('state'));
        if (held) return held;
        const key = await crypto.subtle.generateKey({ name: 'AES-GCM', length: 256 }, false, ['encrypt', 'decrypt']);
        await keyStore('readwrite', (s) => s.put(key, 'state'));
        return key;
    }

    async function writeState(json) {
        try {
            const iv = crypto.getRandomValues(new Uint8Array(12));
            const sealed = await crypto.subtle.encrypt({ name: 'AES-GCM', iv }, await stateKey(), new TextEncoder().encode(json));
            await (await caches.open(CACHE)).put(STATE_URL, new Response(new Blob([iv, sealed]), { headers: { 'Content-Type': 'application/octet-stream' } }));
        } catch (e) { console.warn('[Push] state not written:', e); }
    }

    // The picture a notification shows, cut square and small enough to ride in the state.
    async function thumb(bytes) {
        const image = await createImageBitmap(new Blob([bytes]));
        const side = Math.min(image.width, image.height);
        const canvas = new OffscreenCanvas(96, 96);
        canvas.getContext('2d').drawImage(image, (image.width - side) / 2, (image.height - side) / 2, side, side, 0, 0, 96, 96);
        image.close();
        const blob = await canvas.convertToBlob({ type: 'image/webp', quality: 0.85 });
        return await new Promise((resolve, reject) => {
            const reader = new FileReader();
            reader.onload = () => resolve(reader.result);
            reader.onerror = () => reject(reader.error);
            reader.readAsDataURL(blob);
        });
    }

    async function put(url, body) {
        try { await (await caches.open(CACHE)).put(url, new Response(body, { headers: { 'Content-Type': 'application/json' } })); }
        catch (e) { console.warn('[Push] cache write failed:', e); }
    }

    // The unread total, as desktop's dock badge; /sw.js counts up from it while closed.
    function badge(n) {
        (n > 0 ? navigator.setAppBadge?.(n) : navigator.clearAppBadge?.())?.catch?.(() => {});
        put(BADGE_URL, String(n));
    }

    // iOS refuses to close a notification in its first 30 seconds, so once more after that.
    async function closeWhere(hit, retry = true) {
        const r = await navigator.serviceWorker?.getRegistration().catch(() => null);
        const shown = (await r?.getNotifications().catch(() => [])) || [];
        let any = false;
        for (const n of shown) if (hit(n.data)) { try { n.close(); } catch {} any = true; }
        if (any && retry) setTimeout(() => closeWhere(hit, false), 31000);
    }

    const hooks = { opened: null, hidden: null };
    navigator.serviceWorker?.addEventListener('message', (e) => {
        if (e.data?.type === 'vector-open-chat' && /^(npub1[0-9a-z]{58}|[0-9a-f]{64})$/.test(e.data.chat || '')) hooks.opened?.(e.data.chat);
    });
    // Names change while open; the worker reads them only after the page is gone.
    addEventListener('pagehide', () => hooks.hidden?.());
    document.addEventListener('visibilitychange', () => { if (document.visibilityState === 'hidden') hooks.hidden?.(); });

    globalThis.__vectorPush = {
        supported, status, enable, disable, forget, sync, badge, hooks,
        prepare: () => prepared(),
        phone: ios || /Android/.test(navigator.userAgent),
        writeState, thumb,
        closeChat: (chat) => closeWhere((d) => d?.chat === chat),
        closeCall: (id) => closeWhere((d) => d?.call === id),
        closeAll: () => closeWhere(() => true),
    };
})();
