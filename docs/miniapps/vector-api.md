# Vector APIs for Mini Apps

Vector gives Mini Apps a second API, `window.vector`, for things that go beyond the
[WebXDC API](README.md#the-webxdc-api) on `window.webxdc`. It is defined before your scripts
run, and it is read-only.

| API | What it does |
| --- | --- |
| [`vector.version`](#vectorversion) | Which revision of this API the host speaks |
| [`vector.presence`](#vectorpresence) | Rich "Playing" status on the player's profile, and Join from a profile |

## `vector.version`

A number, currently `1`. It goes up when this API gains something new.

## `vector.presence`

While a Mini App is open, the player's profile shows **Playing &lt;app name&gt;** to the people
who can see their status. That happens for every app, whether or not it uses this API.
`vector.presence` lets your app say more, the way a game does on Discord. The call below puts
this on a player's profile:

| Line on the profile | Comes from |
| --- | --- |
| **Playing Star Chess** | Your app's name |
| Ranked match | `details` |
| Round 3 of 5 | `state` |
| 2 of 4, with a **Join** button | `party` and `joinable` |

### `presence.set(activity)`

Replaces what your app shows. Every call sets the whole activity: fields you leave out are
cleared, not kept from the last call.

```js
vector.presence.set({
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
vector.presence.onJoin(({ addr }) => {
    seatPlayer(addr);           // addr: their npub, as in webxdc.selfAddr
});
```

Runs when another player joins this instance's realtime channel, whether they came from your
profile's Join button or opened the app from the chat. `addr` is their npub, the same value their
copy sees as `webxdc.selfAddr`. Register as many callbacks as you like; one that throws doesn't
stop the others.

It can run more than once for the same player (they close the app and come back), so make it
idempotent. It tells you who arrived; the greeting habit in [Multiplayer](README.md#multiplayer) is still
how they catch up on the game's state.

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

A turn-based game with rich status and drop-in seats:

```js
const presence = vector.presence;
let match = null;

function showStatus() {
    if (!match) return presence.clear();
    presence.set({
        details: match.ranked ? "Ranked match" : "Casual match",
        state: match.waiting ? "Waiting for players" : `Round ${match.round} of ${match.rounds}`,
        party: { size: match.players.length, max: match.seats },
        start: match.startedAt,
        joinable: match.players.length < match.seats,
    });
}

presence.onJoin(({ addr }) => {
    if (match && !match.players.includes(addr)) offerSeat(addr);
});

// ...call showStatus() whenever a match starts, a round ends, or a player arrives or leaves.
```

## Demo: Dice Race

[`examples/dice-race`](examples/dice-race) is a complete game built around `vector.presence`,
about 130 lines in one file. Pack it with `examples/build.sh` and send `dice-race.xdc` in a chat.

| Moment in the game | What your profile shows |
| --- | --- |
| Opened, not seated | Playing Dice Race |
| Seated, waiting | Playing Dice Race · In the lobby · Waiting for players · 2 of 4 · **Join** |
| Racing | Playing Dice Race · Racing to 30 · Round 3, 14 points · 2 of 4 · **Join** |
| Someone won | Playing Dice Race · Finished a race · Mo won |

It shows the patterns worth copying:

- **One function owns the status.** `showPresence()` runs at the end of every render and derives
  the whole activity from game state, so `set` is never out of date and never needs bookkeeping.
- **`clear()` for "not really playing".** A spectator who hasn't taken a seat shows plain
  "Playing Dice Race".
- **`joinable` follows the seats.** It turns off when the table is full, so nobody gets a Join
  button into a game they can't sit in.
- **`onJoin` re-sends the state.** A friend who came in from your profile gets the table at once
  instead of waiting for the next move.

## See also

- [Mini Apps (WebXDC) for Vector](README.md): the spec API, packaging and multiplayer habits
- [Presence](../presence.md): how statuses are keyed, encrypted and carried on Nostr
