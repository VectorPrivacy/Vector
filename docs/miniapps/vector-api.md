# Vector APIs for Mini Apps

Everything on this page is **Vector-only**. It lives on `window.vector`, apart from the
[WebXDC API](README.md#the-webxdc-api) on `window.webxdc`, and no other WebXDC host has it.
An app that uses it must still run, unchanged, in Delta Chat or any spec-compliant host: see
[Feature detection](#feature-detection).

| API | What it does |
| --- | --- |
| [`vector.version`](#vectorversion) | Which revision of this API the host speaks |
| [`vector.presence`](#vectorpresence) | Rich "Playing" status on the player's profile, and Join from a profile |

## Where it's available

| Client | `window.vector` |
| --- | --- |
| Vector desktop (macOS, Windows, Linux), v0.6+ | Yes |
| Vector Android, v0.6 | Not yet (Mini Apps don't open there yet) |
| Vector Web | Not yet |
| Vector v0.5.x and earlier | No |
| Delta Chat and other WebXDC hosts | No |

## Feature detection

Never assume `window.vector` exists. Check for it, and for each part you use:

```js
const vec = window.vector;              // undefined outside Vector
const presence = vec?.presence;         // undefined in a Vector that lacks it

presence?.set({ details: "In the lobby" });
```

Optional chaining keeps every call a no-op elsewhere, so the same `.xdc` plays everywhere. Don't
gate gameplay on it: a player on Delta Chat should get the same game, without the status.

`window.vector` is read-only and frozen, and it is defined before your scripts run, so you can
check it at load.

## `vector.version`

A number, currently `1`. It goes up when this API gains something new; check it, or check for
the member itself, before using anything added later.

## `vector.presence`

While a Mini App is open, the player's profile shows **Playing &lt;app name&gt;** to the people
who can see their status. That happens for every app, whether or not it uses this API.
`vector.presence` lets your app say more, the way a game does on Discord:

```
Playing Star Chess
Ranked match
Round 3 of 5
2 of 4                                [ Join ]
```

### `presence.set(activity)`

Replaces what your app shows. Every call sets the whole activity: fields you leave out are
cleared, not kept from the last call.

```js
window.vector?.presence?.set({
    details: "Ranked match",
    state: "Round 3 of 5",
    party: { size: 2, max: 4 },
    start: matchStartedAt,          // ms since the epoch
    joinable: true,
});
```

| Field | Type | Meaning |
| --- | --- | --- |
| `details` | string | What the player is doing, the first line under the app name ("Ranked match") |
| `state` | string | The second line ("Round 3 of 5", "Waiting for players") |
| `party` | `{ size, max }` | Players in this game and its capacity. Ignored unless `max > 0` and `size <= max` |
| `start` | number (ms) | When the current activity began. Defaults to when the app was opened |
| `end` | number (ms) | When it ends, for a timed round |
| `joinable` | boolean | Offer a **Join** button on the player's profile. See [Join from a profile](#join-from-a-profile) |

All fields are optional. `presence.set({})` shows just "Playing &lt;app name&gt;", the same as
`clear()`.

Text is plain: no markup, links or formatting. Line breaks and control characters become spaces,
bidi overrides are stripped, runs of whitespace collapse, and each of `details` and `state` is cut
to **64 characters**. The app name comes from your manifest (or the App Store listing the app
was installed from) and is cut to 64 characters too.

`start` and `end` travel with the status so clients can show time elapsed or left; today's
profile cards show the app name, `details`, `state` and the party. Write short, human text; don't put anything there that only your app can
read.

It returns a `Promise` that resolves once Vector has taken the activity, not when it reaches
anyone. You don't need to await it.

### `presence.clear()`

Back to plain "Playing &lt;app name&gt;", timed from when the app was opened. Use it when the
player leaves a match for your menus. Closing the app removes the status altogether, so there's
nothing to clean up on exit.

### `presence.onJoin(callback)`

```js
window.vector?.presence?.onJoin(({ addr }) => {
    seatPlayer(addr);           // addr: their npub, as in webxdc.selfAddr
});
```

Runs when another player joins this instance's realtime channel, whether they came from your
profile's Join button or opened the app from the chat. `addr` is their npub, the same value their
copy sees as `webxdc.selfAddr`. Register as many callbacks as you like; one that throws doesn't
stop the others.

It can run more than once for the same player (they close the app and come back), so make it
idempotent. It is a convenience, not a replacement for the greeting habit in
[Multiplayer](README.md#multiplayer): Delta Chat players never trigger it, so keep answering
`hello` on the realtime channel.

### Join from a profile

With `joinable: true`, someone looking at the player's profile gets a **Join** button, but only
when they already have access to this game:

- the app was shared in a DM or Community channel they're in, and
- their device can match the game, which it does by a key only people in that chat hold.

Anyone else sees the activity without a Join button, and learns nothing about which chat the game
is in. When `party.size` reaches `party.max`, the button shows the game as full.

Pressing Join opens that chat, then the same shared copy of your app, with the usual permission
and realtime prompts, and puts them on its realtime channel. Your existing players get
`onJoin`. If the joiner hasn't downloaded the app yet, Vector opens the chat at its message for
them to tap.

Join never invites anyone from outside the chat. There are no public lobbies yet.

### Behaviour

- **One activity at a time.** With several Mini Apps open, the one most recently opened or
  brought to the front is shown; closing it falls back to the next.
- **Updates are batched.** Vector publishes at most once every 4 seconds per device, and the
  latest activity wins. Call `set` as often as your state changes; don't build your own throttle,
  and don't expect a viewer to see every intermediate state. Prefer state that reads well for a
  while ("Round 3 of 5") over fast-changing values (a score ticking every second).
- **Expiry.** A status is refreshed while the app is open and expires on its own within minutes
  if the device vanishes, so a crash never leaves a player stuck "Playing".
- **Times are milliseconds** since the Unix epoch, like `Date.now()`.

## Privacy

Presence is end-to-end encrypted. Relays see opaque, rotating keys and ciphertext, not who is
playing what. Only people the player shares their status with can read it, and the player
decides who those are:

- **Status mode**: accepted contacts only (Private), or contacts plus every Community they're in
  (Public, the default).
- **Activities**: "Playing" can be turned off for contacts, for Communities, or both.
- **Per Community**: show everything, the status dot only, or nothing.
- **Per contact**: hide their status from one person entirely.
- **Invisible**: the player looks offline and no activity goes out at all.

When any of these hides the activity, your calls still succeed: the app can't tell who sees its
status, or whether anyone does. Never put anything in `details` or `state` you wouldn't want a
player's friends to read, and never anything private to the game (hands of cards, hidden roles,
codes).

## Example

A turn-based game that works everywhere and shows rich status in Vector:

```js
const presence = window.vector?.presence;       // undefined outside Vector
let match = null;

function showStatus() {
    if (!match) return presence?.clear();
    presence?.set({
        details: match.ranked ? "Ranked match" : "Casual match",
        state: match.waiting ? "Waiting for players" : `Round ${match.round} of ${match.rounds}`,
        party: { size: match.players.length, max: match.seats },
        start: match.startedAt,
        joinable: match.players.length < match.seats,
    });
}

presence?.onJoin(({ addr }) => {
    if (match && !match.players.includes(addr)) offerSeat(addr);
});

// ...call showStatus() whenever a match starts, a round ends, or a player arrives or leaves.
```

On Delta Chat `presence` is `undefined`, every `presence?.` call does nothing, and the game plays
the same.

## See also

- [Mini Apps (WebXDC) for Vector](README.md): the spec API, packaging and multiplayer habits
- [Presence](../presence.md): how statuses are keyed, encrypted and carried on Nostr
