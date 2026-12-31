// Instant replay's ear: what this page plays, and nothing else. Whatever a page connects to an
// AudioContext's speakers (and its <audio>/<video>, routed through one) is copied to Vector while
// replay is on. A live microphone track in the page mutes the copy, so a game can never route one
// in; Vector's own calls and other apps never pass through a page at all.
(function () {
    'use strict';
    if (window.__vectorAudio) return;
    var AC = window.AudioContext || window.webkitAudioContext;
    var ipc = window.ipc && window.ipc.postMessage ? window.ipc.postMessage.bind(window.ipc) : null;
    if (!AC || !ipc) return;
    var proto = AudioNode.prototype;
    var connect = proto.connect, disconnect = proto.disconnect;
    var Offline = window.OfflineAudioContext || window.webkitOfflineAudioContext;
    var on = false;
    var mics = [];
    var heard = [];

    function micLive() {
        for (var i = mics.length - 1; i >= 0; i--) {
            if (mics[i].readyState === 'live' && mics[i].enabled !== false) return true;
            if (mics[i].readyState !== 'live') mics.splice(i, 1);
        }
        return false;
    }

    function send(e, l, r) {
        var n = l.length, pcm = new Int16Array(n * 2);
        for (var i = 0; i < n; i++) {
            var a = l[i], b = r[i];
            pcm[i * 2] = a < -1 ? -32768 : a > 1 ? 32767 : a * 32767;
            pcm[i * 2 + 1] = b < -1 ? -32768 : b > 1 ? 32767 : b * 32767;
        }
        var bytes = new Uint8Array(pcm.buffer), s = '';
        for (var j = 0; j < bytes.length; j += 0x8000) s += String.fromCharCode.apply(null, bytes.subarray(j, j + 0x8000));
        ipc(JSON.stringify({ vectorAudio: e.id, rate: e.ctx.sampleRate, pcm: btoa(s) }));
    }

    function tap(e) {
        if (e.tap) return e.tap;
        var node = e.ctx.createScriptProcessor(4096, 2, 2);
        node.onaudioprocess = function (ev) {
            var out = ev.outputBuffer;
            for (var c = 0; c < out.numberOfChannels; c++) out.getChannelData(c).fill(0);
            if (!on || micLive() || e.ctx.state !== 'running') return;
            var inp = ev.inputBuffer;
            var l = inp.getChannelData(0), r = inp.numberOfChannels > 1 ? inp.getChannelData(1) : l;
            send(e, l, r);
        };
        // A processor only runs while it reaches the speakers; it writes silence there.
        connect.call(node, e.ctx.destination);
        e.tap = node;
        return node;
    }

    function feed(e) { try { connect.call(e.bus, tap(e)); } catch (_) {} }

    // What a page sends to the speakers passes through one node of ours, which is what gets
    // tapped: keeping the page's own nodes instead would keep every finished sound alive.
    function entry(ctx) {
        for (var i = 0; i < heard.length; i++) if (heard[i].ctx === ctx) return heard[i];
        var e = { id: heard.length + 1, ctx: ctx, bus: ctx.createGain(), tap: null };
        connect.call(e.bus, ctx.destination);
        heard.push(e);
        if (on) feed(e);
        return e;
    }

    function through(args) {
        var dest = args[0];
        if (!(dest instanceof AudioDestinationNode) || (Offline && dest.context instanceof Offline)) return false;
        args[0] = entry(dest.context).bus;
        return true;
    }

    proto.connect = function (dest) {
        var args = Array.prototype.slice.call(arguments);
        if (!through(args)) return connect.apply(this, args);
        connect.apply(this, args);
        return dest;
    };

    proto.disconnect = function () {
        var args = Array.prototype.slice.call(arguments);
        if (args.length) through(args);
        return disconnect.apply(this, args);
    };

    if (navigator.mediaDevices && navigator.mediaDevices.getUserMedia) {
        var gum = navigator.mediaDevices.getUserMedia.bind(navigator.mediaDevices);
        navigator.mediaDevices.getUserMedia = function (c) {
            return gum(c).then(function (stream) {
                try { stream.getAudioTracks().forEach(function (t) { mics.push(t); }); } catch (_) {}
                return stream;
            });
        };
    }

    // <audio> and <video> play outside any context: each is routed through one, once, while replay
    // is on. Only a running context takes one, so a page never goes quiet.
    var media = null, routed = new WeakSet();
    function route(el) {
        if (!on || routed.has(el)) return;
        try {
            if (!media) media = new AC();
            var go = function () {
                if (routed.has(el) || media.state !== 'running') return;
                routed.add(el);
                media.createMediaElementSource(el).connect(media.destination);
            };
            if (media.state === 'running') go(); else media.resume().then(go, function () {});
        } catch (_) {}
    }
    var play = HTMLMediaElement.prototype.play;
    HTMLMediaElement.prototype.play = function () {
        route(this);
        return play.apply(this, arguments);
    };

    Object.defineProperty(window, '__vectorAudio', { value: Object.freeze({
        on: function (v) {
            on = !!v;
            heard.forEach(function (e) {
                if (on) feed(e);
                else if (e.tap) {
                    try { disconnect.call(e.bus, e.tap); } catch (_) {}
                    try { disconnect.call(e.tap); } catch (_) {}
                    e.tap = null;
                }
            });
            if (on) document.querySelectorAll('audio,video').forEach(function (el) { if (!el.paused) route(el); });
        },
    }) });
    // A fresh document starts off: ask to be switched on again if replay is running.
    ipc(JSON.stringify({ vectorAudio: 0, ready: true }));
})();
