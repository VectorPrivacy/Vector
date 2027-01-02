// Stands between a game's page and its controllers, so the combinations that open the Game Overlay
// and take captures stay Vector's. `kept` lists each as all its buttons, then the ones told a
// moment late when alone: on their release, or once held for HOLD.
(function () {
  if (!window.Gamepad || window.__vectorPads) return;
  var HOLD = 200, PULSE = 70;
  var proto = Gamepad.prototype;
  var buttons = Object.getOwnPropertyDescriptor(proto, 'buttons');
  var axes = Object.getOwnPropertyDescriptor(proto, 'axes');
  if (!buttons || !buttons.get || !buttons.configurable || !axes || !axes.get) return;

  // Frames of one page share what the app tells the top one.
  var all = null;
  try { all = window.parent !== window && window.parent.__vectorPads; } catch (e) {}
  all = all || { kept: [], away: false, seen: {} };

  function key(on) {
    var of = window.GamepadButton ? GamepadButton.prototype : Object.prototype;
    return Object.freeze(Object.create(of, {
      pressed: { value: on, enumerable: true },
      touched: { value: on, enumerable: true },
      value: { value: on ? 1 : 0, enumerable: true },
    }));
  }
  var UP = key(false), DOWN = key(true);

  function look(pad, raw) {
    var now = performance.now();
    var s = all.seen[pad.index] || (all.seen[pad.index] = { muted: {}, since: {}, told: {}, pulse: {} });
    if (s.raw === raw && now - s.at < 1) return s.out;
    // The host says when the engine trades X and Y, and which pads it passes as they are.
    var as = raw;
    if (all.trade && raw.length > 3 && !(all.asIs && Object.prototype.hasOwnProperty.call(all.asIs, pad.id))) {
      as = Array.prototype.slice.call(raw);
      as[2] = raw[3];
      as[3] = raw[2];
    }
    var whole = {}, late = {};
    all.kept.forEach(function (one) {
      var held = one[0].length > 0 && one[0].every(function (i) { return as[i] && as[i].pressed; });
      if (held) one[0].forEach(function (i) { whole[i] = 1; });
      one[1].forEach(function (i) { late[i] = 1; });
    });
    var out = as;
    for (var i = 0; i < as.length; i++) {
      var on = as[i].pressed, show = on, part = !!late[i];
      if (!on) {
        // A tap that was held back plays now.
        if (s.since[i] && !s.told[i] && !s.muted[i]) s.pulse[i] = now + PULSE;
        s.since[i] = s.told[i] = s.muted[i] = 0;
        show = s.pulse[i] > now;
      } else {
        if (all.away || whole[i]) s.muted[i] = 1;
        if (part) {
          s.since[i] = s.since[i] || now;
          if (now - s.since[i] >= HOLD) s.told[i] = 1;
        }
        show = !s.muted[i] && (!part || !!s.told[i]);
      }
      if (all.away) show = false;
      if (show !== on || (all.away && as[i].value)) {
        if (out === as) out = Array.prototype.slice.call(as);
        out[i] = show ? DOWN : UP;
      }
    }
    s.raw = raw; s.at = now; s.out = out;
    return out;
  }

  Object.defineProperty(proto, 'buttons', {
    configurable: true, enumerable: true,
    get: function () { return look(this, buttons.get.call(this)); },
  });
  Object.defineProperty(proto, 'axes', {
    configurable: true, enumerable: true,
    get: function () {
      var raw = axes.get.call(this);
      return all.away ? Array.prototype.map.call(raw, function () { return 0; }) : raw;
    },
  });

  // Whatever is down as the Overlay comes or goes was meant for it, and stays unseen until let go.
  all.hold = all.hold || function (away) {
    all.away = true;
    Array.prototype.forEach.call(navigator.getGamepads(), function (pad) {
      if (!pad) return;
      if (all.seen[pad.index]) all.seen[pad.index].raw = null;
      void pad.buttons;
    });
    all.away = away;
  };
  Object.defineProperty(window, '__vectorPads', { value: all });
})();
