# Vector APIs for Mini Apps

`window.vector` holds Vector's own APIs, alongside the [WebXDC API](README.md#the-webxdc-api) on
`window.webxdc`.

| API | What it does |
| --- | --- |
| [`vector.version`](#vectorversion) | The API's revision |
| [`vector.presence`](#vectorpresence) | Rich "Playing" status on the player's profile, and Join from a profile |

## `vector.version`

Currently `1`. It goes up when the API gains something new.

## `vector.presence`

While a Mini App is open, the player shows as **Playing &lt;app name&gt;** in chat headers and on
their profile. `vector.presence` adds a Rich Presence card:

<p align="center">
  <img src="images/presence-doom-mini.png" width="282" alt="Mini profile with DOOM's Rich Presence card: icon, name, E1M1: Hangar, Hurt Me Plenty, 2 of 4, Join and View Game">
  &nbsp;&nbsp;
  <img src="images/presence-doom-profile.png" width="357" alt="Full profile showing Playing DOOM and the same card">
</p>

| On the card | Comes from |
| --- | --- |
| Icon and **DOOM** | Your App Store listing, or the app's package when the viewer holds it; otherwise your manifest name |
| E1M1: Hangar | `details` |
| Hurt Me Plenty | `state` |
| 2 of 4 | `party` |
| **Join** | `joinable` |
| **View Game** | Shown for App Store apps |

<p align="center">
  <img src="images/presence-doom-header.png" width="759" alt="Chat header: alice, Playing DOOM">
</p>

### `presence.set(activity)`

```js
vector.presence.set({
    details: "Ranked match",
    state: "Round 3 of 5",
    party: { size: 2, max: 4 },
    start: matchStartedAt,
    joinable: true,
});
```

| Field | Type | Meaning |
| --- | --- | --- |
| `details` | string | First line under the app name |
| `state` | string | Second line |
| `party` | `{ size, max }` | Players and capacity. Ignored unless `max > 0` and `size <= max` |
| `start` | number (ms) | When the activity began. Defaults to when the app opened |
| `end` | number (ms) | When it ends, for a timed round |
| `joinable` | boolean | Offer **Join** on the player's profile ([Join from a profile](#join-from-a-profile)) |

Each call replaces the whole activity; fields left out are cleared. All are optional.

Text is plain and single-line: control characters and line breaks become spaces, and `details`,
`state` and the app name are each cut to 64 characters.

### `presence.clear()`

Back to plain **Playing &lt;app name&gt;**. Closing the app removes the status, so there's nothing to
clear on exit.

### `presence.onJoin(callback)`

```js
vector.presence.onJoin(({ addr }) => seatPlayer(addr));
```

Runs when another player joins this instance's realtime channel, from a profile's Join or from the
chat. `addr` is their npub (their `webxdc.selfAddr`). It can fire again for a player who closes the
app and comes back.

### Join from a profile

With `joinable: true`, a viewer gets **Join** only if the app was shared in a chat they're in.
Everyone else sees the activity without the button, and nothing about which chat it's in. When
`party.size` reaches `party.max`, the button shows the game as full.

Join opens that chat and the same shared copy of the app, and puts the joiner on its realtime
channel. A viewer who hasn't downloaded the app yet gets it fetched first, then booted and seated.

Any app that uses `sendUpdate` or `joinRealtimeChannel` gets the same Join without calling `set`:
only viewers already in the chat it was shared in see it. Beside it, **View Game** opens the App
Store listing, or for an app the store doesn't list, jumps to its message in that chat.

### Limits

- **One activity per device**: the Mini App most recently opened or focused.
- **At most one publish every 4 seconds**; the latest `set` wins. Call it whenever your state
  changes, and favour lines that stay true for a while ("Round 3 of 5") over values that tick
  every second.
- **Expires within minutes** if the device disappears, so a crash never leaves a player "Playing".

## Privacy

Presence is end-to-end encrypted, and players choose who sees it: contacts only or contacts plus
Communities, Playing on or off for each, per-Community and per-contact hiding, and Invisible. Your
calls behave the same either way; the app can't tell who sees its status. Never put anything in
`details` or `state` that's secret to the game (cards in hand, hidden roles).

## Demo: Dice Race

[`examples/dice-race`](examples/dice-race): a complete game in one file. Pack it with
`examples/build.sh` and send `dice-race.xdc` in a chat.

| In the game | On the profile |
| --- | --- |
| Not seated | Playing Dice Race |
| Waiting | Playing Dice Race · In the lobby · Waiting for players · 2 of 4 · **Join** |
| Racing | Playing Dice Race · Racing to 30 · Round 3, 14 points · 2 of 4 · **Join** |
| Finished | Playing Dice Race · Finished a race · Mo won |

<p align="center">
  <img src="images/presence-dice-mini.png" width="282" alt="Mini profile with Dice Race's card: Racing to 30, Round 3, 14 points, 2 of 4, Join">
  &nbsp;&nbsp;
  <img src="images/presence-dice-profile.png" width="357" alt="Full profile showing Playing Dice Race">
</p>

The status is one function, `showPresence()`, run on every render:

```js
function showPresence() {
    const seated = game.players.length;
    if (!game.players.includes(me)) return presence.clear();
    if (game.winner) {
        return presence.set({ details: 'Finished a race', state: `${game.names[game.winner]} won` });
    }
    if (!game.round) {
        return presence.set({
            details: 'In the lobby',
            state: 'Waiting for players',
            party: { size: seated, max: SEATS },
            joinable: seated < SEATS,
        });
    }
    presence.set({
        details: `Racing to ${GOAL}`,
        state: `Round ${game.round}, ${game.scores[me]} points`,
        party: { size: seated, max: SEATS },
        start: game.started,
        joinable: seated < SEATS,
    });
}
```

`joinable` follows the free seats, and `onJoin` sends the newcomer the table at once:

```js
presence.onJoin(() => send({ t: 'state', game }));
```
