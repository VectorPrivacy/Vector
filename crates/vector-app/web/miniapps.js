// Vector Web on GPUI: Mini App windows over the canvas. Each app runs in a sandboxed iframe on an
// origin of its own, `<partition>.xdc.<vector host>`, served by v0.5.2 Vector Web's host (`__vector/`,
// from web/xdc/); this side hands it the package and relays the webxdc bridge to the client.
(() => {
    'use strict';

    const CSS = `.xdc-window {
    position: fixed;
    width: 480px;
    height: 640px;
    min-width: 320px;
    min-height: 360px;
    max-width: calc(100vw - 16px);
    max-height: calc(100vh - 16px);
    display: flex;
    flex-direction: column;
    background: #0a0a0a;
    border: 1px solid rgba(255, 255, 255, 0.12);
    border-radius: 12px;
    box-shadow: 0 18px 48px rgba(0, 0, 0, 0.55);
    overflow: hidden;
    resize: both;
}
.xdc-window.xdc-max {
    inset: 0 !important;
    width: auto !important;
    height: auto !important;
    max-width: none;
    max-height: none;
    border-radius: 0;
    resize: none;
}
.xdc-bar {
    display: flex;
    align-items: center;
    gap: 8px;
    box-sizing: border-box;
    height: 37px;
    padding: 0 4px 0 10px;
    flex-shrink: 0;
    background: #141414;
    border-bottom: 1px solid rgba(255, 255, 255, 0.08);
    color: #e5e5e5;
    font: 600 13px system-ui, sans-serif;
    cursor: grab;
    user-select: none;
    touch-action: none;
}
.xdc-dragging .xdc-bar { cursor: grabbing; }
.xdc-dragging .xdc-frame { pointer-events: none; }
.xdc-icon { width: 20px; height: 20px; border-radius: 5px; object-fit: cover; }
.xdc-title { flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.xdc-btn {
    all: unset;
    box-sizing: border-box;
    display: grid;
    place-items: center;
    flex: 0 0 28px;
    width: 28px;
    height: 28px;
    border-radius: 6px;
    color: #bdbdbd;
    cursor: pointer;
}
.xdc-btn:hover { background: rgba(255, 255, 255, 0.08); color: #fff; }
.xdc-close:hover { background: #c0392b; }
.xdc-frame { flex: 1; width: 100%; border: 0; background: #0a0a0a; }

/* Why an app can't run, in place of the app: the popup's icon, title and line. */
.xdc-failure {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 8px;
    padding: 28px 24px;
    background: #0a0a0a;
    text-align: center;
    overflow-y: auto;
}
.xdc-failure img { width: 76px; height: 76px; margin-bottom: 6px; }
.xdc-failure h2 { margin: 0; font-size: 20px; line-height: 26px; }
.xdc-failure p {
    margin: 0;
    max-width: 320px;
    color: #9a9a9a;
    font-size: 14px;
    line-height: 1.45;
}
.xdc-failure .xdc-failure-detail {
    color: #5f5f5f;
    font-size: 12px;
    word-break: break-word;
}
.xdc-failure-close { margin-top: 14px; }
/* Full screen on touch devices and narrow screens: no frame, a floating exit chip. */
.xdc-window.xdc-immersive {
    inset: 0 !important;
    width: auto !important;
    height: auto !important;
    max-width: none;
    max-height: none;
    padding: env(safe-area-inset-top, 0px) env(safe-area-inset-right, 0px) env(safe-area-inset-bottom, 0px) env(safe-area-inset-left, 0px);
    border: 0;
    border-radius: 0;
    box-shadow: none;
    resize: none;
    background: #000;
}
.xdc-immersive .xdc-bar { display: none; }
.xdc-chip {
    all: unset;
    box-sizing: border-box;
    display: none;
    position: fixed;
    top: calc(env(safe-area-inset-top, 0px) + 14px);
    right: calc(env(safe-area-inset-right, 0px) + 12px);
    width: 44px;
    height: 44px;
    place-items: center;
    border-radius: 50%;
    background: rgba(14, 14, 16, 0.8);
    border: 1.5px solid rgba(89, 252, 179, 0.5);
    color: #fff;
    box-shadow: 0 3px 10px rgba(0, 0, 0, 0.45);
    opacity: 0.55;
    transition: opacity 0.25s ease, transform 0.12s ease;
    touch-action: none;
    -webkit-tap-highlight-color: transparent;
    -webkit-user-select: none;
    user-select: none;
    cursor: pointer;
    z-index: 1;
}
.xdc-chip svg { width: 16px; height: 16px; }
.xdc-toast {
    all: unset; box-sizing: border-box; position: absolute; z-index: 3; display: none; flex-direction: column; gap: 2px;
    top: max(12px, env(safe-area-inset-top)); left: 12px; right: 68px; padding: 10px 14px; border-radius: 16px;
    background: rgba(16, 18, 20, 0.95); border: 1.5px solid rgba(255, 255, 255, 0.15); color: #fff;
    font: 13px/1.3 system-ui, sans-serif; cursor: pointer; box-shadow: 0 6px 24px rgba(0, 0, 0, 0.5);
}
.xdc-immersive .xdc-toast { display: flex; }
.xdc-toast b { font-size: 14px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.xdc-toast span { color: #cfcfcf; display: -webkit-box; -webkit-line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; }
.xdc-toast i { font-style: normal; font-size: 11px; color: #59d68c; padding-top: 4px; }
.xdc-immersive .xdc-chip { display: grid; }
.xdc-chip.xdc-chip-active { opacity: 1; }
.xdc-chip:active { transform: scale(0.92); }
.xdc-chip:focus-visible { outline: 2px solid #59fcb3; outline-offset: 2px; }
.xdc-window { z-index: 1000; color: #e5e5e5; font: 14px system-ui, -apple-system, sans-serif; }
.xdc-failure-close { all: unset; margin-top: 14px; padding: 8px 18px; border-radius: 8px; background: #262626; color: #fff; cursor: pointer; }
.xdc-failure-close:hover { background: #333; }
/* A voice party's microphone, over the app's window: live or muted. */
.xdc-mic {
    position: absolute; z-index: 3; left: 10px; bottom: 10px; width: 10px; height: 10px; border-radius: 50%;
    background: #ff5c5c; box-shadow: 0 0 0 2px rgba(0, 0, 0, 0.6); pointer-events: none;
}
.xdc-mic.xdc-muted { background: #8a8a8e; }
.xdc-voice {
    position: absolute; z-index: 3; top: 44px; left: 50%; transform: translateX(-50%); display: flex; align-items: center;
    gap: 14px; max-width: calc(100% - 24px); padding: 8px 8px 8px 14px; border-radius: 14px; white-space: nowrap;
    background: rgba(16, 18, 20, 0.95); border: 1px solid rgba(255, 255, 255, 0.15); color: #fff;
    font: 13px/1.3 system-ui, sans-serif; box-shadow: 0 6px 24px rgba(0, 0, 0, 0.5);
}
.xdc-voice div { display: flex; flex-direction: column; min-width: 0; }
.xdc-voice span { color: #cfcfcf; }
.xdc-voice button { all: unset; padding: 9px 16px; border-radius: 10px; background: #59fcb3; color: #000; font-weight: 600; cursor: pointer; }
.xdc-voice button:focus-visible { outline: 2px solid #fff; outline-offset: 2px; }
/* The host's question over a running app, which can't reach it: it is outside the app's frame. */
.xdc-ask {
    position: absolute; inset: 0; z-index: 4; display: flex; align-items: center; justify-content: center;
    padding: 16px; background: rgba(0, 0, 0, 0.6);
}
.xdc-ask div { max-width: 340px; padding: 22px; border-radius: 14px; background: #161616; border: 1px solid rgba(255, 255, 255, 0.12); text-align: center; }
.xdc-ask h2 { margin: 0 0 8px; font-size: 17px; line-height: 22px; }
.xdc-ask p { margin: 0 0 18px; color: #9a9a9a; font-size: 14px; line-height: 1.45; }
.xdc-ask button { all: unset; box-sizing: border-box; margin: 0 4px; padding: 9px 20px; border-radius: 8px; background: #262626; color: #fff; cursor: pointer; }
.xdc-ask button.xdc-yes { background: #59fcb3; color: #000; font-weight: 600; }
.xdc-ask button:focus-visible { outline: 2px solid #59fcb3; outline-offset: 2px; }
`;

    // label -> { el, frame, origin, port, info, bytes, href }
    const windows = new Map();
    let zTop = 1000;
    let cascade = 0;
    let api = null;
    let copy = {};

    // The canvas draws whenever it asks to, seen or not. Under an app filling the page it gets two
    // frames a second: enough for what Vector does as it draws, and the rest is the app's.
    const raf = requestAnimationFrame.bind(globalThis);
    const held = [];
    let beat = 0;
    const covered = () => [...windows.values()].some((w) => !w.overlay && w.el.classList.contains('xdc-immersive'));
    function release() {
        clearTimeout(beat);
        beat = 0;
        for (const draw of held.splice(0)) raf(draw);
    }
    globalThis.requestAnimationFrame = (draw) => {
        if (!covered()) return raf(draw);
        held.push(draw);
        beat ||= setTimeout(release, 500);
        return 0;
    };

    const appOrigin = (partition) => `${location.protocol}//${partition}.xdc.${location.host}`;

    // Each app's localStorage and IndexedDB, kept in this page's own storage by partition:
    // Safari keeps an app frame's storage only for the session, its origin being another
    // than this page's however same-site, so the app's origin can come up empty.
    const KEPT_MAX = { local: 10_000_000, idb: 32_000_000 };
    let keptDb = null;
    function keptStore(name, mode, fn) {
        keptDb ||= new Promise((resolve, reject) => {
            const req = indexedDB.open('vector-xdc-kept', 2);
            req.onupgradeneeded = () => {
                for (const s of ['local', 'idb']) if (!req.result.objectStoreNames.contains(s)) req.result.createObjectStore(s);
            };
            req.onsuccess = () => resolve(req.result);
            req.onerror = () => reject(req.error);
        });
        return keptDb.then((db) => new Promise((resolve, reject) => {
            const tx = db.transaction(name, mode);
            const req = fn(tx.objectStore(name));
            tx.oncomplete = () => resolve(req.result);
            tx.onerror = () => reject(tx.error);
        }));
    }
    const keptGet = (name, partition) => keptStore(name, 'readonly', (s) => s.get(partition)).catch(() => null);

    // Roughly how many bytes a kept value holds, stopping once past `limit`.
    function sizeOf(value, limit) {
        let size = 0;
        const seen = new Set();
        const walk = (v) => {
            if (size > limit) return;
            if (typeof v === 'string') size += v.length * 2;
            else if (v === null || typeof v !== 'object') size += 8;
            else if (seen.has(v)) return;
            else if (v instanceof Blob) size += v.size;
            else if (ArrayBuffer.isView(v) || v instanceof ArrayBuffer) size += v.byteLength;
            else {
                seen.add(v);
                const items = v instanceof Map ? [...v.keys(), ...v.values()] : v instanceof Set ? [...v] : Object.values(v);
                for (const item of items) walk(item);
            }
        };
        walk(value);
        return size;
    }
    const keepable = {
        local: (d) => d && typeof d === 'object' && !Array.isArray(d) && Object.values(d).every((v) => typeof v === 'string'),
        idb: (d) => d?.v === 1 && Array.isArray(d.dbs),
    };
    async function keep(name, partition, data) {
        if (!keepable[name](data)) return;
        // A database the app didn't open this time is as Vector last kept it, unless deleted.
        if (name === 'idb') {
            const fresh = new Set(data.dbs.map((d) => d.name));
            const gone = new Set(Array.isArray(data.deleted) ? data.deleted : []);
            const prev = await keptGet('idb', partition);
            const kept = (prev?.dbs || []).filter((d) => !fresh.has(d.name) && !gone.has(d.name));
            data = { v: 1, dbs: [...data.dbs, ...kept] };
        }
        if (sizeOf(data, KEPT_MAX[name]) > KEPT_MAX[name]) return;
        await keptStore(name, 'readwrite', (s) => s.put(data, partition)).catch(() => {});
    }

    function focus(w) {
        w.el.style.zIndex = String(++zTop);
    }

    async function close(label) {
        const w = windows.get(label);
        if (!w) return;
        unpark(label, w);
        windows.delete(label);
        // Gone from sight at once; the frame stays a moment to hand over its last saves.
        w.el.style.visibility = 'hidden';
        w.el.style.pointerEvents = 'none';
        release();
        if (w.port) {
            await Promise.race([
                new Promise((resolve) => { w.flushed = resolve; w.port.postMessage({ t: 'flush' }); }),
                new Promise((resolve) => setTimeout(resolve, 2000)),
            ]);
        }
        try { w.port?.close(); } catch { /* already closed */ }
        w.el.remove();
        api?.closed(label);
    }

    // Vector's overlay is drawn on the canvas, which the app's frame covers: the window steps
    // out of sight, its page frozen as a hidden frame's is, until the overlay closes.
    function overlayOpen(label) {
        const w = windows.get(label);
        if (!w || w.overlay) return;
        w.overlay = true;
        w.toast?.remove();
        w.el.style.display = 'none';
        release();
        api?.overlay(label, true);
    }

    function overlayClosed(label) {
        const w = windows.get(label);
        if (!w?.overlay) return;
        w.overlay = false;
        w.el.style.display = '';
        focus(w);
    }

    // The overlay closed onto Vector: the window stays hidden, as under the overlay, until the
    // Now Playing Bar brings it back.
    function overlayParked(label) {
        const w = windows.get(label);
        if (!w?.overlay) return;
        w.parked = true;
        api?.parked(label, true);
    }

    function unpark(label, w) {
        if (!w.parked) return;
        w.parked = false;
        overlayClosed(label);
        api?.parked(label, false);
    }

    // A message notice over the app's window, as the desktop overlay draws one; a tap opens the
    // overlay on its chat.
    function toast(label, title, body) {
        const w = windows.get(label);
        if (!w || w.overlay || !immersive()) return;
        w.toast?.remove();
        const card = document.createElement('button');
        card.type = 'button';
        card.className = 'xdc-toast';
        const t = document.createElement('b');
        t.textContent = title;
        const b = document.createElement('span');
        b.textContent = body;
        const hint = document.createElement('i');
        hint.textContent = copy.reply;
        card.append(t, b, hint);
        card.onclick = () => { card.remove(); overlayOpen(label); };
        w.el.appendChild(card);
        w.toast = card;
        setTimeout(() => { if (w.toast === card) { card.remove(); w.toast = null; } }, 6000);
    }

    // A note over the app's window with an Unmute, which the app can't press. Gone by itself.
    function voiceCard(label, title, body, button) {
        const w = windows.get(label);
        if (!w || w.overlay) return;
        w.card?.remove();
        const card = document.createElement('div');
        card.className = 'xdc-voice';
        card.setAttribute('role', 'status');
        const words = document.createElement('div');
        const t = document.createElement('b');
        t.textContent = title;
        words.append(t);
        if (body) {
            const b = document.createElement('span');
            b.textContent = body;
            words.append(b);
        }
        const go = document.createElement('button');
        go.type = 'button';
        go.textContent = button;
        go.onclick = () => {
            card.remove();
            w.card = null;
            api?.voiceUnmute(label);
            w.frame.focus();
        };
        card.append(words, go);
        w.el.appendChild(card);
        w.card = card;
        setTimeout(() => { if (w.card === card) { card.remove(); w.card = null; } }, 10000);
    }

    /** 0 no party, 1 live, 2 muted. */
    function mic(label, state) {
        const w = windows.get(label);
        if (!w) return;
        if (!state) {
            w.mic?.remove();
            w.mic = null;
            return;
        }
        if (!w.mic) {
            w.mic = document.createElement('i');
            w.el.appendChild(w.mic);
        }
        w.mic.className = state === 2 ? 'xdc-mic xdc-muted' : 'xdc-mic';
    }

    // Asked over the app's window, where the app itself can't answer.
    function ask(label, title, text, yes, no) {
        const w = windows.get(label);
        if (!w) return api?.voiceAnswer(label, false);
        w.ask?.remove();
        const el = document.createElement('div');
        el.className = 'xdc-ask';
        el.setAttribute('role', 'dialog');
        const card = document.createElement('div');
        const h = document.createElement('h2');
        h.textContent = title;
        const p = document.createElement('p');
        p.textContent = text;
        card.append(h, p);
        // A yes waits a moment: the question can appear under a tap already on its way.
        const armed = performance.now() + 600;
        for (const [words, answer, cls] of [[no, false, ''], [yes, true, 'xdc-yes']]) {
            const b = document.createElement('button');
            b.type = 'button';
            b.className = cls;
            b.textContent = words;
            b.onclick = () => {
                if (answer && performance.now() < armed) return;
                el.remove();
                w.ask = null;
                api?.voiceAnswer(label, answer);
            };
            card.append(b);
        }
        el.append(card);
        w.el.appendChild(el);
        w.ask = el;
        // A locked pointer couldn't click it.
        document.exitPointerLock?.();
    }

    // Both title bar glyphs drawn on one 12px grid, so the buttons match.
    const SVG = 'http://www.w3.org/2000/svg';
    function icon(kind) {
        const svg = document.createElementNS(SVG, 'svg');
        svg.setAttribute('viewBox', '0 0 12 12');
        svg.setAttribute('width', '12');
        svg.setAttribute('height', '12');
        svg.setAttribute('aria-hidden', 'true');
        const shape = document.createElementNS(SVG, kind === 'max' ? 'rect' : 'path');
        if (kind === 'max') {
            for (const [k, v] of Object.entries({ x: 1.5, y: 1.5, width: 9, height: 9, rx: 1.5 })) shape.setAttribute(k, v);
        } else {
            shape.setAttribute('d', 'M2 2L10 10M10 2L2 10');
        }
        shape.setAttribute('fill', 'none');
        shape.setAttribute('stroke', 'currentColor');
        shape.setAttribute('stroke-width', '1.5');
        shape.setAttribute('stroke-linecap', 'round');
        svg.appendChild(shape);
        return svg;
    }

    function makeWindow(info, onClose = () => close(info.label), onChip = onClose) {
        if (!document.getElementById('xdc-style')) {
            const style = document.createElement('style');
            style.id = 'xdc-style';
            style.textContent = CSS;
            document.head.appendChild(style);
        }
        const el = document.createElement('div');
        el.className = 'xdc-window';
        const bar = document.createElement('div');
        bar.className = 'xdc-bar';
        if (info.icon_data) {
            const img = document.createElement('img');
            img.className = 'xdc-icon';
            img.src = info.icon_data;
            img.alt = '';
            bar.appendChild(img);
        }
        const title = document.createElement('span');
        title.className = 'xdc-title';
        title.textContent = info.name || copy.unnamed;
        bar.appendChild(title);
        const max = document.createElement('button');
        max.type = 'button';
        max.className = 'xdc-btn';
        max.title = copy.maximize;
        max.appendChild(icon('max'));
        const x = document.createElement('button');
        x.type = 'button';
        x.className = 'xdc-btn xdc-close';
        x.title = copy.close;
        x.appendChild(icon('close'));
        bar.append(max, x);

        const frame = document.createElement('iframe');
        frame.className = 'xdc-frame';
        frame.setAttribute('sandbox', 'allow-scripts allow-same-origin allow-pointer-lock allow-modals');
        frame.setAttribute('allow', info.allow || '');
        frame.setAttribute('referrerpolicy', 'no-referrer');
        frame.title = info.name || copy.unnamed;

        const chip = document.createElement('button');
        chip.type = 'button';
        chip.className = 'xdc-chip';
        chip.setAttribute('aria-label', onChip === onClose ? copy.exit : copy.overlay);
        if (onChip === onClose) chip.appendChild(icon('close'));
        else chip.textContent = 'V';

        el.append(bar, frame, chip);
        const offset = (cascade++ % 6) * 28;
        el.style.left = `${Math.max(8, (innerWidth - 480) / 2 + offset)}px`;
        el.style.top = `${Math.max(8, (innerHeight - 640) / 2 + offset)}px`;
        document.body.appendChild(el);

        el.addEventListener('pointerdown', () => focus({ el }), true);
        // The canvas below takes keys from the document: keep the app's own.
        for (const t of ['keydown', 'keyup', 'pointerdown', 'pointerup', 'wheel']) el.addEventListener(t, (e) => e.stopPropagation());
        max.onclick = () => el.classList.toggle('xdc-max');
        x.onclick = onClose;
        drag(el, bar);
        floatingClose(chip, onChip);
        el.classList.toggle('xdc-immersive', immersive());
        return { el, frame };
    }

    // Touch devices and narrow screens run apps full screen, as the native apps do:
    // no frame, just a floating exit chip that can be moved out of the game's way.
    const immersive = () => matchMedia('(pointer: coarse)').matches || innerWidth < 700;
    addEventListener('resize', () => {
        const on = immersive();
        for (const w of windows.values()) w.el.classList.toggle('xdc-immersive', on);
        release();
    });

    // The chip, as in the Android overlay: dim until touched, a tap exits, a drag moves
    // it, and on release it glides to the nearest of the four edges.
    function floatingClose(chip, onClose) {
        const MARGIN = 12;
        const SLOP = 6;
        let fade = null;
        let glide = null;
        let down = null;
        let dragging = false;

        // Edges clear of the notch and home indicator.
        const insets = () => {
            const s = getComputedStyle(chip.parentElement);
            return {
                top: parseFloat(s.paddingTop) || 0, right: parseFloat(s.paddingRight) || 0,
                bottom: parseFloat(s.paddingBottom) || 0, left: parseFloat(s.paddingLeft) || 0,
            };
        };
        const clamp = (x, y) => {
            const i = insets();
            return [
                Math.max(i.left + MARGIN, Math.min(x, innerWidth - i.right - chip.offsetWidth - MARGIN)),
                Math.max(i.top + MARGIN, Math.min(y, innerHeight - i.bottom - chip.offsetHeight - MARGIN)),
            ];
        };
        const pos = () => { const r = chip.getBoundingClientRect(); return [r.left, r.top]; };
        const place = (x, y) => {
            const [cx, cy] = clamp(x, y);
            chip.style.left = `${cx}px`;
            chip.style.top = `${cy}px`;
            chip.style.right = 'auto';
        };
        const wake = () => {
            chip.classList.add('xdc-chip-active');
            clearTimeout(fade);
            fade = setTimeout(() => chip.classList.remove('xdc-chip-active'), 2500);
        };
        const nearestEdge = () => {
            const i = insets();
            const [x, y] = pos();
            const w = chip.offsetWidth;
            const h = chip.offsetHeight;
            const d = { l: x - i.left, r: innerWidth - i.right - (x + w), t: y - i.top, b: innerHeight - i.bottom - (y + h) };
            const m = Math.min(d.l, d.r, d.t, d.b);
            if (m === d.l) return [0, y];
            if (m === d.r) return [innerWidth, y];
            if (m === d.t) return [x, 0];
            return [x, innerHeight];
        };
        const glideTo = (tx, ty) => {
            cancelAnimationFrame(glide);
            const [sx, sy] = pos();
            const [ex, ey] = clamp(tx, ty);
            let start = null;
            const step = (ts) => {
                start ??= ts;
                const t = Math.min(1, (ts - start) / 240);
                const e = 1 - (1 - t) ** 3;
                place(sx + (ex - sx) * e, sy + (ey - sy) * e);
                if (t < 1) glide = raf(step);
            };
            glide = raf(step);
        };

        chip.addEventListener('pointerdown', (e) => {
            cancelAnimationFrame(glide);
            chip.setPointerCapture(e.pointerId);
            const [ox, oy] = pos();
            down = { px: e.clientX, py: e.clientY, ox, oy };
            dragging = false;
            wake();
            e.preventDefault();
        });
        chip.addEventListener('pointermove', (e) => {
            if (!down) return;
            const dx = e.clientX - down.px;
            const dy = e.clientY - down.py;
            if (!dragging && dx * dx + dy * dy > SLOP * SLOP) dragging = true;
            if (dragging) { place(down.ox + dx, down.oy + dy); wake(); }
        });
        chip.addEventListener('pointerup', () => {
            if (!down) return;
            const wasDrag = dragging;
            down = null;
            dragging = false;
            if (wasDrag) glideTo(...nearestEdge());
            else onClose();
        });
        chip.addEventListener('pointercancel', () => {
            if (down && dragging) glideTo(...nearestEdge());
            down = null;
            dragging = false;
        });
        // Keyboard users get a plain button.
        chip.addEventListener('click', (e) => { if (e.detail === 0) onClose(); });
        addEventListener('resize', () => { if (chip.style.left) place(...pos()); });
        raf(wake);
    }

    // Dragging by the title bar; the frame would swallow the pointer mid-drag.
    function drag(el, bar) {
        bar.addEventListener('pointerdown', (e) => {
            if (e.target.closest('button') || el.classList.contains('xdc-max')) return;
            const startX = e.clientX - el.offsetLeft;
            const startY = e.clientY - el.offsetTop;
            bar.setPointerCapture(e.pointerId);
            el.classList.add('xdc-dragging');
            const move = (m) => {
                el.style.left = `${Math.min(innerWidth - 80, Math.max(-el.offsetWidth + 80, m.clientX - startX))}px`;
                el.style.top = `${Math.min(innerHeight - 40, Math.max(0, m.clientY - startY))}px`;
            };
            const up = () => {
                el.classList.remove('xdc-dragging');
                bar.removeEventListener('pointermove', move);
                bar.removeEventListener('pointerup', up);
                bar.removeEventListener('pointercancel', up);
            };
            bar.addEventListener('pointermove', move);
            bar.addEventListener('pointerup', up);
            bar.addEventListener('pointercancel', up);
        });
    }

    // SharedArrayBuffer is a precise timer, so a threaded app may run only where its frame
    // gets a process apart from this page and the worker holding the keys: desktop
    // Chromium, which origin-keys the Origin-Agent-Cluster frames. Firefox and mobile
    // browsers keep same-site frames in this page's process.
    const isolatesFrames = () => navigator.userAgentData?.mobile === false;

    // An app that can't run says why where it would have shown, in the popup's design.
    function showFailure(w, { kind, detail }) {
        const [t, l] = kind === 'browser' ? [copy.oldBrowser, copy.oldBrowserHint] : [copy.failed, copy.failedHint];
        w.failure?.remove();
        const el = document.createElement('div');
        el.className = 'xdc-failure';
        el.setAttribute('role', 'alert');
        const img = document.createElement('img');
        img.src = '/icons/vector_warning.svg';
        img.alt = '';
        const title = document.createElement('h2');
        title.textContent = t;
        const line = document.createElement('p');
        line.textContent = l;
        el.append(img, title, line);
        if (detail) {
            const why = document.createElement('p');
            why.className = 'xdc-failure-detail';
            why.textContent = String(detail).slice(0, 300);
            el.append(why);
        }
        const done = document.createElement('button');
        done.type = 'button';
        done.className = 'xdc-failure-close';
        done.textContent = copy.close;
        done.onclick = () => close(w.info.label);
        el.append(done);
        w.frame.hidden = true;
        w.frame.after(el);
        w.failure = el;
    }

    // The package goes over once the origin's host page is ready for it.
    async function deliver(w) {
        const bytes = w.bytes.buffer;
        w.bytes = null;
        if (!bytes) return;
        const meta = {
            selfAddr: w.info.self_addr,
            selfName: w.info.self_name,
            policy: w.info.policy,
            appSender: !!w.info.app_sender,
            broadcast: !!w.info.broadcast,
            sendUpdateMaxSize: w.info.send_update_max_size,
            vector: !!w.info.vector_api,
        };
        const [local, idb] = await Promise.all([keptGet('local', w.info.partition), keptGet('idb', w.info.partition)]);
        w.frame.contentWindow.postMessage({ t: 'xdc-load', bytes, meta, href: w.href, local, idb }, w.origin, [bytes]);
    }

    // The app page asked for its bridge: a fresh port per page load.
    function connect(w) {
        try { w.port?.close(); } catch { /* replaced */ }
        const ch = new MessageChannel();
        w.port = ch.port1;
        w.port.onmessage = ({ data }) => {
            switch (data?.t) {
                case 'rt-join': api?.rtJoin(w.info.label); break;
                case 'rt-send': if (data.data instanceof Uint8Array) api?.rtSend(w.info.label, data.data); break;
                case 'rt-leave': api?.rtLeave(w.info.label); break;
                case 'call': api?.call(w.info.label, JSON.stringify({ id: data.id, op: data.op, args: data.args })); break;
                // Saves are written in arrival order; `flushed` follows the app's last one.
                case 'ls-save':
                case 'idb-save':
                    w.saving = (w.saving || Promise.resolve()).then(() => keep(data.t === 'ls-save' ? 'local' : 'idb', w.info.partition, data.data));
                    break;
                case 'flushed':
                    (w.saving || Promise.resolve()).then(() => w.flushed?.());
                    break;
            }
        };
        w.frame.contentWindow.postMessage({ t: 'xdc-port' }, w.origin, [ch.port2]);
    }

    addEventListener('message', (e) => {
        for (const w of windows.values()) {
            if (e.source !== w.frame.contentWindow || e.origin !== w.origin) continue;
            if (e.data?.t === 'xdc-host-ready') deliver(w);
            else if (e.data?.t === 'xdc-hello') connect(w);
            else if (e.data?.t === 'xdc-error') showFailure(w, e.data);
            return;
        }
    });

    // Link cards' player: the provider's embed framed straight from this origin, one at a time.
    const YT = 'https://www.youtube-nocookie.com';
    let player = null;
    function closePlayer() {
        if (!player) return;
        player.el.remove();
        removeEventListener('message', player.onMessage);
        clearTimeout(player.hello);
        player = null;
    }
    // A cross-origin isolated page frames a provider only as a credentialless frame (Chromium);
    // elsewhere the provider's page would be refused.
    const canFramePlayers = () => !self.crossOriginIsolated || 'credentialless' in HTMLIFrameElement.prototype;
    function openPlayer(msg, title, url, audio) {
        if (!canFramePlayers()) return false;
        closePlayer();
        const { el, frame } = makeWindow({ label: 'player', name: title, allow: 'autoplay; encrypted-media; picture-in-picture; fullscreen' }, closePlayer);
        frame.setAttribute('sandbox', 'allow-scripts allow-same-origin allow-presentation allow-popups');
        frame.setAttribute('referrerpolicy', 'strict-origin-when-cross-origin');
        frame.setAttribute('allowfullscreen', '');
        frame.credentialless = true;
        el.style.width = audio ? '520px' : '640px';
        el.style.height = `${(audio ? 166 : 360) + 37}px`;
        el.style.minHeight = '0';
        el.style.left = `${Math.max(8, (innerWidth - (audio ? 520 : 640)) / 2)}px`;
        el.style.top = `${Math.max(8, (innerHeight - (audio ? 203 : 397)) / 2)}px`;
        const p = { el, frame, hello: 0 };
        // YouTube's widget protocol: ask for state until it answers, then close on end and
        // explain a refusal. Captions start off, as on desktop.
        let heard = false, tries = 0, playing = 0;
        const say = (m) => frame.contentWindow?.postMessage(JSON.stringify({ ...m, id: 1, channel: 'widget' }), YT);
        const captionsOff = () => say({ event: 'command', func: 'unloadModule', args: ['captions'] });
        const hello = () => {
            if (heard || tries++ > 40) return;
            say({ event: 'listening' });
            p.hello = setTimeout(hello, 250);
        };
        frame.addEventListener('load', () => { if (url.startsWith(`${YT}/`)) hello(); });
        p.onMessage = (e) => {
            if (e.origin !== YT || e.source !== frame.contentWindow) return;
            heard = true;
            let m;
            try { m = JSON.parse(e.data); } catch { return; }
            const state = m.event === 'onStateChange' ? m.info : m.event === 'infoDelivery' ? m.info?.playerState : undefined;
            if (state === 1 && !playing) { playing = Date.now(); captionsOff(); }
            if (m.event === 'onApiChange' && (!playing || Date.now() - playing < 3000)) captionsOff();
            if (state === 0) closePlayer();
            else if (m.event === 'onError') { api?.playerError(msg, Number(m.info) || 0); closePlayer(); }
        };
        addEventListener('message', p.onMessage);
        player = p;
        focus(p);
        frame.src = url;
        return true;
    }

    globalThis.__vectorMiniApps = {
        /** `api`: { closed, overlay, parked, rtJoin, rtSend, rtLeave, call, voiceAnswer, voiceUnmute, playerError }; `strings`: the window's words. */
        setApi(a, strings) { api = a; copy = JSON.parse(strings); },
        /** Why apps can't open here: 'worker' or 'host', else null. */
        check() {
            if (!('serviceWorker' in navigator)) return 'worker';
            // App origins are subdomains of Vector's host, which an IP address has none of.
            const host = location.hostname;
            if (/^[\d.]+$/.test(host) || host.includes(':') || host.startsWith('[')) return 'host';
            return null;
        },
        canIsolate: () => self.crossOriginIsolated && isolatesFrames(),
        /** `info`: the window's description as JSON; `bytes`: the package. */
        open(info, bytes, href) {
            info = JSON.parse(info);
            const origin = appOrigin(info.partition);
            const { el, frame } = makeWindow(info, undefined, () => overlayOpen(info.label));
            const w = { el, frame, origin, port: null, info, bytes, href: href ?? null };
            windows.set(info.label, w);
            focus(w);
            frame.src = `${origin}/__vector/host.html`;
        },
        focus(label, href) {
            const w = windows.get(label);
            if (!w) return;
            unpark(label, w);
            focus(w);
            if (href && href.startsWith('/')) w.frame.src = w.origin + href;
        },
        close,
        overlayClosed,
        overlayParked,
        toast,
        ask,
        mic,
        voiceCard,
        immersive,
        /** One delivery: realtime `data` (with `bytes`), a call's `reply`, `updates`, `presence-join` or `voice`. */
        deliver(label, event, data, bytes) {
            const w = windows.get(label);
            if (!w?.port) return;
            if (event === 'data' && bytes) w.port.postMessage({ t: 'rt-data', data: bytes }, [bytes.buffer]);
            else if ((event === 'reply' || event === 'updates' || event === 'presence-join' || event === 'voice') && data) w.port.postMessage({ t: event, ...JSON.parse(data) });
        },
        /** A link card's video or track: `url` is the provider's embed. */
        player: openPlayer,
        any: () => windows.size > 0,
    };
})();
