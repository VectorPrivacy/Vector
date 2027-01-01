// Community pushes in the service worker: opens one with the keys this browser keeps, and
// proves who wrote it. The same reading as `vector_push::bell::member::read`; the format is
// postcard. `scripts/test-web-bells.mjs` holds it to one the Rust side wrote.
(() => {
    const utf8 = new TextEncoder();
    const hex = (b) => [...new Uint8Array(b)].map((x) => x.toString(16).padStart(2, '0')).join('');
    const unhex = (h) => Uint8Array.from(h.match(/../g) || [], (x) => parseInt(x, 16));
    const unb64url = (s) => Uint8Array.from(atob(s.replace(/-/g, '+').replace(/_/g, '/')), (c) => c.charCodeAt(0));
    const cat = (...parts) => {
        const out = new Uint8Array(parts.reduce((n, p) => n + p.length, 0));
        let at = 0;
        for (const p of parts) { out.set(p, at); at += p.length; }
        return out;
    };
    const same = (a, b) => a.length === b.length && a.every((x, i) => x === b[i]);
    const sha = async (...parts) => new Uint8Array(await crypto.subtle.digest('SHA-256', cat(...parts)));
    const u32 = (n) => new Uint8Array([n >>> 24, n >>> 16, n >>> 8, n]);
    const labelled = (label, part) => { const l = utf8.encode(label); return sha(u32(l.length), l, u32(part.length), part); };

    // ── postcard ──
    class Reader {
        constructor(bytes) { this.b = bytes; this.at = 0; }
        take(n) {
            if (this.at + n > this.b.length) throw new Error('short');
            return this.b.slice(this.at, (this.at += n));
        }
        num() {
            let v = 0;
            for (let scale = 1; ; scale *= 128) {
                const x = this.take(1)[0];
                v += (x & 127) * scale;
                if (v > Number.MAX_SAFE_INTEGER) throw new Error('big');
                if (x < 128) return v;
            }
        }
        bytes() { return this.take(this.num()); }
        flag() {
            const x = this.take(1)[0];
            if (x > 1) throw new Error('flag');
            return x === 1;
        }
    }

    // ── secp256k1 ──
    const P = 2n ** 256n - 2n ** 32n - 977n;
    const N = 0xfffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364141n;
    const G = [0x79be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798n, 0x483ada7726a3c4655da4fbfc0e1108a8fd17b448a68554199c47d08ffb10d4b8n, 1n];
    const NONE = [0n, 1n, 0n];
    const big = (b) => BigInt('0x' + (hex(b) || '0'));
    const mod = (a) => ((a % P) + P) % P;
    function pow(b, e) {
        let r = 1n;
        for (b = mod(b); e; e >>= 1n) { if (e & 1n) r = r * b % P; b = b * b % P; }
        return r;
    }
    function double([x, y, z]) {
        if (!z) return NONE;
        const a = x * x % P, b = y * y % P, c = b * b % P;
        const d = mod(2n * ((x + b) ** 2n - a - c)), e = 3n * a % P, X = mod(e * e - 2n * d);
        return [X, mod(e * (d - X) - 8n * c), 2n * y * z % P];
    }
    function add(p, q) {
        if (!p[2]) return q;
        if (!q[2]) return p;
        const z1 = p[2] ** 2n % P, z2 = q[2] ** 2n % P, u1 = p[0] * z2 % P, u2 = q[0] * z1 % P;
        const s1 = p[1] * q[2] % P * z2 % P, s2 = q[1] * p[2] % P * z1 % P;
        if (u1 === u2) return s1 === s2 ? double(p) : NONE;
        const h = mod(u2 - u1), h2 = h * h % P, h3 = h * h2 % P, r = mod(s2 - s1), X = mod(r * r - h3 - 2n * u1 * h2);
        return [X, mod(r * (u1 * h2 - X) - s1 * h3), h * p[2] % P * q[2] % P];
    }
    /** The point with this x and the wanted parity, null when there is none. */
    function lift(x, odd) {
        if (x >= P) return null;
        const c = mod(x ** 3n + 7n);
        const y = pow(c, (P + 1n) / 4n);
        if (y * y % P !== c) return null;
        return [x, (y & 1n) === (odd ? 1n : 0n) ? y : P - y, 1n];
    }
    function affine(p) {
        const zi = pow(p[2], P - 2n), z2 = zi * zi % P;
        return [p[0] * z2 % P, p[1] * z2 % P * zi % P];
    }
    /** s·G + e·Q at once. */
    function both(s, e, Q) {
        const sum = add(G, Q);
        let R = NONE;
        for (let i = 255n; i >= 0n; i--) {
            R = double(R);
            const a = (s >> i) & 1n, b = (e >> i) & 1n;
            if (a && b) R = add(R, sum); else if (a) R = add(R, G); else if (b) R = add(R, Q);
        }
        return R;
    }

    /** BIP-340. */
    async function verify(key, msg, sig) {
        if (key.length !== 32 || sig.length !== 64) return false;
        const r = big(sig.slice(0, 32)), s = big(sig.slice(32)), A = lift(big(key), false);
        if (!A || r >= P || s >= N) return false;
        const tag = await sha(utf8.encode('BIP0340/challenge'));
        const e = big(await sha(tag, tag, sig.slice(0, 32), key, msg)) % N;
        const R = both(s, e, [A[0], P - A[1], 1n]);
        if (!R[2]) return false;
        const [x, y] = affine(R);
        return !(y & 1n) && x === r;
    }

    /** What libsecp256k1's ECDH answers: the hash of the shared point, compressed. */
    async function shared(secret, point) {
        if (point.length !== 33 || (point[0] !== 2 && point[0] !== 3)) return null;
        const Q = lift(big(point.slice(1)), point[0] === 3);
        if (!Q) return null;
        const [x, y] = affine(both(0n, big(secret), Q));
        return sha(new Uint8Array([y & 1n ? 3 : 2]), unhex(x.toString(16).padStart(64, '0')));
    }

    /** AES-256-GCM, the nonce in front. Null when it isn't sealed under `key`. */
    async function open(key, sealed) {
        try {
            const k = await crypto.subtle.importKey('raw', key, 'AES-GCM', false, ['decrypt']);
            return new Uint8Array(await crypto.subtle.decrypt({ name: 'AES-GCM', iv: sealed.slice(0, 12) }, k, sealed.slice(12)));
        } catch { return null; }
    }

    // ── A push ──
    function card(r) {
        return { npub: r.take(32), bell: r.bytes(), at: r.num(), sig: r.bytes() };
    }

    async function vouched(c) {
        const event = `[0,"${hex(c.npub)}",${c.at},30078,[["d","vector/bell"]],"${hex(c.bell)}"]`;
        return verify(c.npub, await sha(utf8.encode(event)), c.sig);
    }

    /** What a sealed note says, once its author's keys prove it. */
    async function said(plain, line, id, at) {
        const r = new Reader(plain);
        const s = { card: card(r), line: r.take(8), chan: r.take(8), everyone: r.flag(), at: r.num(), ring: r.take(16), id: r.take(16), kind: r.take(1)[0], text: new TextDecoder().decode(r.bytes()) };
        const signed = cat(plain.slice(0, r.at), new Uint8Array([0]));
        const sig = r.bytes();
        // Words tied to their line, ring and time can't be shown as another's, or again later.
        if (r.at !== plain.length || !same(s.line, line.slice(0, 8)) || !same(s.ring, id) || s.at !== at || s.card.bell.length !== 33) return null;
        const ok = await vouched(s.card) && await verify(s.card.bell.slice(1), await labelled('sig/said', signed), sig);
        return ok ? s : null;
    }

    /** `{ npub, channel, community, text, file, more }`, or null for one that isn't for here. */
    async function read(data, bells) {
        if (data?.vp !== 2 || typeof data.c !== 'string' || !bells) return null;
        const r = new Reader(unb64url(data.c));
        const hint = hex(r.take(8)), more = r.num(), id = r.take(16), at = r.num();
        const wrap = r.flag() ? [r.bytes(), r.bytes()] : null;
        r.take(1);
        const body = r.bytes();
        const line = bells.lines.find((l) => l.hint === hint);
        if (!line) return null;
        let keys = line.bodies.map(unhex);
        if (wrap) {
            const with_ = await shared(unhex(bells.secret), wrap[0]);
            const key = with_ && await open(with_, wrap[1]);
            keys = key ? [key] : [];
        }
        for (const key of keys) {
            const plain = await open(key, body);
            const s = plain && await said(plain, unhex(line.line), id, at);
            const channel = s && line.channels[hex(s.chan)];
            if (channel) return { npub: hex(s.card.npub), channel: channel.id, community: line.community, text: s.text, file: s.kind === 1, more };
        }
        return null;
    }

    const CHARSET = 'qpzry9x8gf2tvdw0s3jn54khce6mua7l';
    /** The public key an npub spells, as hex. */
    function npubHex(npub) {
        let bits = 0, n = 0;
        const out = [];
        for (const c of npub.slice(5, 57)) {
            bits = (bits << 5) | CHARSET.indexOf(c);
            n += 5;
            if (n >= 8) { n -= 8; out.push((bits >> n) & 255); bits &= (1 << n) - 1; }
        }
        return hex(out);
    }

    /** The notification for a push, as the app itself would word it. Null when it can't be read. */
    async function describe(data, state) {
        const b = await read(data, state?.bells);
        if (!b) return null;
        const place = state.bells.communities[b.community] || { name: 'Community', names: {} };
        // The pusher knows its author only by what they said; this browser knows better.
        if (place.quiet?.includes(b.npub)) return null;
        const name = place.names[b.npub] || 'Someone';
        let text = b.text.slice(0, 1000).replace(/\s+/g, ' ').trim().replace(/(?:@|nostr:)?(npub1[02-9ac-hj-np-z]{58})/gi, (all, npub) => {
            const known = place.names[npubHex(npub.toLowerCase())];
            return known ? `@${known}` : state.streamer ? '@•••••' : all;
        });
        if (b.more > 0) text = `${text} (+${b.more})`;
        const full = `${name} - ${place.name}`;
        const shown = {
            hide_content: { title: full, body: 'Sent a message' },
            hide_sender: { title: place.name, body: text },
            hide_all: { title: 'Vector', body: 'You received a message' },
        }[state.privacy] || { title: full, body: text };
        return { ...shown, chat: b.channel, community: b.community };
    }

    globalThis.__vectorBells = { read, describe };
})();
