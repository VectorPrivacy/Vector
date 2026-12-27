// Call video on the web (`__vectorVideo`): the camera and screen captured and encoded by
// WebCodecs (H.264, Annex B), peers' frames decoded by it. The Rust link worker polls the
// queues each tick; pictures leave here as RGBA.
(() => {
  const PREVIEW_W = 320, PREVIEW_GAP = 66;
  const tracks = [null, null];
  const encoded = [], pictures = [], lostSlots = [], lostCaptures = [];
  const decoders = new Map();
  const shared = { paused: false, held: false, h264: false };
  let nextId = 1;
  const canvas = new OffscreenCanvas(2, 2);
  const g = canvas.getContext('2d', { willReadFrequently: true });

  function rgba(src, w, h) {
    if (canvas.width !== w || canvas.height !== h) { canvas.width = w; canvas.height = h; }
    g.drawImage(src, 0, 0, w, h);
    return new Uint8Array(g.getImageData(0, 0, w, h).data.buffer);
  }

  // The rung's size for a camera, turned for one held upright; at most the rung's height for a
  // screen. Always even, never upscaled.
  function target(t, cw, ch) {
    let w = cw, h = ch;
    if (t.kind === 1) {
      if (t.maxH > 0 && ch > t.maxH) { w = Math.round(cw * t.maxH / ch); h = t.maxH; }
    } else if (t.tw > 0 && t.th > 0) {
      const [tw, th] = (ch > cw) === (t.th > t.tw) ? [t.tw, t.th] : [t.th, t.tw];
      if (cw > tw || ch > th) { const s = Math.min(tw / cw, th / ch); w = Math.round(cw * s); h = Math.round(ch * s); }
    }
    return [w & ~1, h & ~1];
  }

  function configure(t, w, h) {
    if (t.enc) { try { t.enc.close(); } catch {} }
    t.enc = null;
    if (!t.spec || typeof VideoEncoder !== 'function') return;
    const kind = t.kind;
    const enc = new VideoEncoder({
      output: (chunk) => {
        const data = new Uint8Array(chunk.byteLength);
        chunk.copyTo(data);
        t.frames++; t.bytes += data.length;
        encoded.push({ kind, key: chunk.type === 'key', ts: chunk.timestamp, data });
      },
      error: () => { t.enc = null; t.forceKey = true; },
    });
    // Constrained Baseline: what every peer's OpenH264 decodes. Level 3.1 up to 720p, 5.1 above.
    const codec = w * h > 1280 * 720 ? 'avc1.42e033' : 'avc1.42e01f';
    enc.configure({ codec, width: w, height: h, bitrate: Math.max(50, t.spec.kbps) * 1000, framerate: Math.max(1, t.spec.fps),
      latencyMode: 'realtime', avc: { format: 'annexb' } });
    t.enc = enc; t.size = [w, h]; t.forceKey = true;
  }

  function onFrame(t, frame) {
    const now = performance.now();
    const cw = frame.displayWidth, ch = frame.displayHeight;
    if (t.spec && (!t.previewAt || now - t.previewAt >= PREVIEW_GAP)) {
      t.previewAt = now;
      const pw = Math.min(PREVIEW_W, cw), ph = Math.max(2, Math.round(ch * pw / Math.max(1, cw)) & ~1);
      pictures.push({ slot: 'm' + t.kind, w: pw, h: ph, data: rgba(frame, pw, ph) });
    }
    if (!t.spec || shared.paused || shared.held || !shared.h264 || t.skipNext) { t.skipNext = false; return; }
    const ts = Math.round(now * 1000);
    if (t.lastSent && ts - t.lastSent < 1e6 / Math.max(1, t.spec.fps) * 0.9) return;
    const [w, h] = target(t, cw, ch);
    if (!w || !h) return;
    if (!t.enc || t.size[0] !== w || t.size[1] !== h) configure(t, w, h);
    // A backlog means the machine is behind: old frames would never send in time.
    if (!t.enc || t.enc.encodeQueueSize > 2) return;
    t.lastSent = ts;
    const scaled = (w === cw && h === ch) ? new VideoFrame(frame, { timestamp: ts })
      : new VideoFrame(rgbaCanvas(frame, w, h), { timestamp: ts });
    try { t.enc.encode(scaled, { keyFrame: t.forceKey }); t.forceKey = false; } catch { t.forceKey = true; }
    scaled.close();
  }

  const scaler = new OffscreenCanvas(2, 2);
  const sg = scaler.getContext('2d');
  function rgbaCanvas(src, w, h) {
    if (scaler.width !== w || scaler.height !== h) { scaler.width = w; scaler.height = h; }
    sg.drawImage(src, 0, 0, w, h);
    return scaler;
  }

  function pump(t) {
    const v = t.video;
    const next = () => { if (tracks[t.kind] === t) v.requestVideoFrameCallback(tick); };
    const tick = () => {
      if (tracks[t.kind] !== t) return;
      if (v.videoWidth > 0) {
        let frame = null;
        try { frame = new VideoFrame(v, { timestamp: Math.round(performance.now() * 1000) }); } catch {}
        if (frame) { try { onFrame(t, frame); } finally { frame.close(); } }
      }
      next();
    };
    next();
  }

  function begin(kind, getStream) {
    const t = { id: nextId++, kind, spec: null, enc: null, size: [0, 0], frames: 0, bytes: 0, forceKey: true,
      skipNext: false, lastSent: 0, previewAt: 0, tw: 0, th: 0, maxH: 0, stream: null, video: null };
    close(tracks[kind]?.id);
    tracks[kind] = t;
    getStream().then((stream) => {
      if (tracks[kind] !== t) { stream.getTracks().forEach((s) => s.stop()); return; }
      t.stream = stream;
      const track = stream.getVideoTracks()[0];
      track?.addEventListener('ended', () => { if (tracks[kind] === t) { lostCaptures.push(kind); close(t.id); } });
      const v = document.createElement('video');
      v.muted = true; v.playsInline = true; v.srcObject = stream;
      t.video = v;
      v.play().catch(() => {});
      pump(t);
    }, () => { if (tracks[kind] === t) { lostCaptures.push(kind); close(t.id); } });
    return t.id;
  }

  // The code scanner's camera: a picture is drawn only when one is asked for.
  let scanner = null;
  function scan() {
    if (!navigator.mediaDevices?.getUserMedia) return 0;
    close(scanner?.id);
    const s = scanner = { id: nextId++, stream: null, video: null, at: -1, lost: false };
    navigator.mediaDevices.getUserMedia({ video: { width: { ideal: 1280 }, height: { ideal: 720 }, facingMode: { ideal: 'environment' } } }).then((stream) => {
      if (scanner !== s) { stream.getTracks().forEach((t) => t.stop()); return; }
      s.stream = stream;
      stream.getVideoTracks()[0]?.addEventListener('ended', () => { s.lost = true; });
      const v = document.createElement('video');
      v.muted = true; v.playsInline = true; v.srcObject = stream;
      s.video = v;
      v.play().catch(() => {});
    }, () => { s.lost = true; });
    return s.id;
  }

  // undefined once closed, false once the camera is gone, null when there is no new picture.
  function takeScan(id) {
    const s = scanner;
    if (!s || s.id !== id) return undefined;
    if (s.lost) return false;
    const v = s.video;
    if (!v?.videoWidth || v.currentTime === s.at) return null;
    s.at = v.currentTime;
    const w = Math.min(960, v.videoWidth) & ~1, h = Math.round(v.videoHeight * w / v.videoWidth) & ~1;
    return { w, h, data: rgba(v, w, h) };
  }

  function close(id) {
    if (scanner && scanner.id === id) {
      scanner.stream?.getTracks().forEach((t) => t.stop());
      if (scanner.video) scanner.video.srcObject = null;
      scanner = null;
      return;
    }
    const i = tracks.findIndex((t) => t && t.id === id);
    if (i < 0) return;
    const t = tracks[i];
    tracks[i] = null;
    t.stream?.getTracks().forEach((s) => s.stop());
    if (t.video) t.video.srcObject = null;
    if (t.enc) { try { t.enc.close(); } catch {} }
  }

  function decoderFor(slot, codec) {
    let d = decoders.get(slot);
    if (d && d.codec !== codec) { try { d.dec.close(); } catch {} decoders.delete(slot); d = null; }
    if (d) return d;
    const dec = new VideoDecoder({
      output: (f) => {
        const w = f.displayWidth, h = f.displayHeight;
        if (w > 0 && h > 0 && w * h <= 4096 * 2304) { d.frames++; pictures.push({ slot, w, h, data: rgba(f, w, h) }); }
        f.close();
      },
      error: () => { decoders.delete(slot); lostSlots.push(slot); },
    });
    dec.configure({ codec: codec === 1 ? 'vp8' : 'avc1.42e01f', optimizeForLatency: true });
    d = { dec, codec, frames: 0 };
    decoders.set(slot, d);
    return d;
  }

  window.__vectorVideo = {
    // Phone browsers define getDisplayMedia, or nothing, but can't share a screen.
    canShare: () => !!navigator.mediaDevices?.getDisplayMedia && typeof VideoEncoder === 'function' && !/Android|iPhone|iPad|iPod/.test(navigator.userAgent),
    supported: () => typeof VideoEncoder === 'function' && typeof VideoDecoder === 'function' && !!navigator.mediaDevices,
    camera: (kind) => begin(kind, () => navigator.mediaDevices.getUserMedia({ video: { width: { ideal: 1280 }, height: { ideal: 720 }, facingMode: 'user' } })),
    // Must run inside the tap: the browser asks for the screen only on a user's gesture.
    screen: (kind) => begin(kind, () => navigator.mediaDevices.getDisplayMedia({ video: { frameRate: { ideal: 15 } }, audio: false })),
    close,
    scan,
    sleep: (ms) => new Promise((resolve) => setTimeout(resolve, ms)),
    nextScan: (id) => new Promise((resolve) => setTimeout(() => resolve(takeScan(id)), 66)),
    capture: (kind, fps, kbps) => { const t = tracks[kind]; if (t) { t.spec = { fps, kbps }; t.forceKey = true; t.lastSent = 0; if (t.enc) { t.enc.close(); t.enc = null; } } },
    stop: (kind) => { const t = tracks[kind]; if (t) { t.spec = null; if (t.enc) { try { t.enc.close(); } catch {} t.enc = null; } } },
    rate: (kind, kbps, width, height, fps) => {
      const t = tracks[kind]; if (!t || !t.spec) return;
      const changed = t.spec.kbps !== kbps || t.spec.fps !== fps;
      t.spec.kbps = kbps; t.spec.fps = fps;
      if (kind === 1) t.maxH = height; else { t.tw = width; t.th = height; }
      if (changed && t.enc) configure(t, t.size[0], t.size[1]);
    },
    skip: (kind) => { if (tracks[kind]) tracks[kind].skipNext = true; },
    key: (kind) => { if (tracks[kind]) tracks[kind].forceKey = true; },
    pause: (on) => { shared.paused = on; },
    hold: (on) => { shared.held = on; },
    h264: (on) => { shared.h264 = on; for (const t of tracks) if (t?.enc) { try { t.enc.close(); } catch {} t.enc = null; } },
    // 0 decoding, 1 a keyframe is wanted first, 2 this browser can't.
    decode: (slot, codec, key, ts, data) => {
      if (typeof VideoDecoder !== 'function') return 2;
      if (!decoders.has(slot) && !key) return 1;
      try {
        const d = decoderFor(slot, codec);
        if (d.dec.decodeQueueSize > 4 && !key) return 0;
        d.dec.decode(new EncodedVideoChunk({ type: key ? 'key' : 'delta', timestamp: ts, data }));
        return 0;
      } catch { decoders.delete(slot); return 1; }
    },
    drop: (slot) => { const d = decoders.get(slot); if (d) { try { d.dec.close(); } catch {} decoders.delete(slot); } },
    takeEncoded: () => encoded.splice(0),
    takePictures: () => pictures.splice(0),
    takeLost: () => lostSlots.splice(0),
    takeLostCaptures: () => lostCaptures.splice(0),
    // [frames, bytes, width, height] for each of ours since the last ask, and decoded frames per peer track.
    stats: () => {
      const out = tracks.map((t) => { if (!t || !t.spec) return null; const s = [t.frames, t.bytes, t.size[0], t.size[1]]; t.frames = 0; t.bytes = 0; return s; });
      const dec = [0, 0];
      for (const [slot, d] of decoders) { if (slot === 'p0') dec[0] += d.frames; if (slot === 'p1') dec[1] += d.frames; d.frames = 0; }
      return { out, dec };
    },
  };
})();
