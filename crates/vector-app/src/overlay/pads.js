// Stands between a game's page and its controllers, so the buttons that open the Game Overlay stay
// Vector's. A lone one of them is told a moment late: on its release, or once held for HOLD.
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
  all = all || { combo: [], away: false, seen: {} };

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
    var whole = all.combo.length > 0 && all.combo.every(function (i) { return raw[i] && raw[i].pressed; });
    var out = raw;
    for (var i = 0; i < raw.length; i++) {
      var on = raw[i].pressed, show = on, part = all.combo.indexOf(i) >= 0;
      if (!on) {
        // A tap that was held back plays now.
        if (s.since[i] && !s.told[i] && !s.muted[i]) s.pulse[i] = now + PULSE;
        s.since[i] = s.told[i] = s.muted[i] = 0;
        show = s.pulse[i] > now;
      } else {
        if (all.away || (part && whole)) s.muted[i] = 1;
        if (part) {
          s.since[i] = s.since[i] || now;
          if (now - s.since[i] >= HOLD) s.told[i] = 1;
        }
        show = !s.muted[i] && (!part || !!s.told[i]);
      }
      if (all.away) show = false;
      if (show !== on || (all.away && raw[i].value)) {
        if (out === raw) out = Array.prototype.slice.call(raw);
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
