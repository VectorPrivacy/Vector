# Presence

Live status (Online, Away, Do Not Disturb), what someone is playing or listening to, and the voice
channel they're in, plus their custom status line (`txt`, with its custom emoji as `emo`),
readable only by the contacts and Communities they grant. Vector neither publishes nor reads
public NIP-38 kind 30315 statuses, with two exceptions: the opt-in `d=music` copy of the current
track (Advanced, for other Nostr clients) and a Public game's `d=vector:lobby`, fetched only on
Join. The status line lives in the synced `vector/presence` document (`text`), so it shows only
while the account is online and visible. Code: `crates/vector-core/src/presence/`.

## Keys

Each account holds a random 32-byte root in the synced pref `vector/presence` (kind 30078 to self,
sealed at rest locally). Each audience (`contacts`, `communities`, `dot`, `restricted`, `restricted-dot`) has a seed
`HKDF(root, "seed/<audience>/<generation>")`. From a seed:

- signing secret `x`, public point `X = x·G`, and a view secret `v`;
- chain code `c = HKDF(v, "c")` and read seed `s = HKDF(v, "s")`;
- per UTC day `e`: author `P_e = X + H(c, e)·G` and content key `K_e = HKDF(s, "vector/presence/<e>")`.

A grant hands a viewer `X` and `v` (65 bytes): enough to find and read every day's events, never to
sign. Publishers switch day keys at 00:00 UTC plus `H(X) mod 10 min`; viewers watch both days for
ten minutes either side of midnight.

## Events (kind 30316)

| `d` | Signed by | Content | Expiry |
| --- | --- | --- | --- |
| `main` (the account's slot) | `P_e` | NIP-44 v2 under `K_e`: `{v, st, dev, devs[], since, voice, call, act[], off, txt, emo[]}` | 12 min, re-signed every 5 min |
| 16 hex chars (a device's claim) | the own-devices seed's `P_e` | NIP-44 v2: the device's raw inputs (see Own devices) | 12 min, re-signed every 5 min |
| `reseed`, `reseed:<n>` | the old `P_e` | base64 `[gen u32][entries]`, entry = `idx(8) ‖ ChaCha20-Poly1305(X‖v)`, padded to 64 | 30 days |
| `card` | a key derived from the seed per Community | NIP-44 v2 under `HKDF(epoch_key, "card")`: the member's own signed event holding the grant | 30 days, re-posted weekly |
| `rcard:<bucket>[:<part>]` | the restricted seed's per-Community key | NIP-44 v2 under `HKDF(epoch_key, "card")`: `[1][dot][gen u32][salt 16][relays len u16 ‖ JSON][entries]`, entry = `idx(8) ‖ ChaCha20-Poly1305(X‖v)` under the conversation key, padded to 8 | 30 days |

Tags: `n` (the content's hash, so heartbeats, and the same state from another of the account's
devices, skip the decrypt),
`expiration`, and `z` (`H(old view key)` on envelopes, `H(epoch_key, member)` on cards,
`H(epoch_key, member, buckets, bucket)` on restricted cards). A retired key's last slot carries
`off: true, rk: true`, so a viewer that read it from a card fetches the card again.
`st` is `online`, `idle` or `dnd`; offline is the absence of a live slot, or `off: true`. A delegate
slot carries no `st` and never makes anyone look online. `voice` is `H(channel id, e)`, so only viewers holding that
channel can name it or join; `call: true` is a one-to-one call and never says with whom. Each has
its own Contacts/Communities reach. Activities: `playing` (name, `store` = the App Store listing id,
details, state, start/end, party, `loc = H(instance topic, e)`, join) and `listening` (title,
artist, album, dur, anchor, pos, paused, `art.file` = the playing file's SHA-256). A viewer shows a
store game's name and icon from its own catalogue, never from the slot, and opens its listing on
tap. Art travels only as hashes: a game's `app` (package hash) and a track's `art.file` (the chat
attachment's id) let a viewer who already holds that package or file draw its icon or cover;
everyone else sees the controller or headphones square. A streaming track may also carry `link`
(its canonical page on Spotify, Apple Music, TIDAL, Deezer, YouTube Music, Amazon Music or Qobuz,
shown as "Play on …") and `art.url` (a cover on that service's CDN); receivers drop either unless
it is https on that service's own hosts (`presence::music`), and fetch covers through the media
proxy. Payloads over 2 KB are dropped before decrypt.

## Own devices

Every device of an account holds the root, so all hold a seed no one is granted,
`HKDF(root, "seed/own")`. Each device publishes a claim under it: its kind, `since`, `woke` (when
it was last picked up: from idle, from the background, or after two minutes without input), idle, background, its game (with the instance
topic and app id), track, voice channel id and call. Each device follows the claims, so the app
shows the account's whole state wherever it is open: a game on the desktop shows on the phone.

All devices rank the live claims the same way: in the foreground, then with an activity, then
awake, then most recently back in use, then slot id. The top device leads: it alone publishes the
`main` slot, holding the account's merged state (Away only when every device is idle or in the
background; the most recently used device's game or track; any device's voice or call; `devs[]`
the kinds live, in use before Away and then most recently picked up first, and `dev` the first of
them). Viewers keep that order and badge the first. The rest keep only their claim fresh. When the leader idles or quits (its claim
goes `off: true`), the next device writes the same `main` slot, so viewers see one update and never
Offline. Only the leader writes the public `d=music` status.

## Grants

- Contacts: a NIP-17 DM carrying the d=vector app-data rumor (kind 30078, content
  `{"type":"presence-grant","v":1,"aud","gen","key","relays"}`), sent only to accepted contacts who
  have shown Vector app data, never to message requests. Bots need their owner's allow.
- Communities: a card per Community, so a viewer fetches the cards for the member rows on screen in
  one `#z` REQ. Nobody can post a card for someone else: the grant inside is signed by the member.
- Restricted Communities: one holding anyone this account hides from or blocks gets a restricted
  card instead, carrying the `restricted` (or `restricted-dot`) key wrapped per member, minus the
  excluded. Members are spread over 1, 4, 16, 64 or 256 buckets (about 64 each) by
  `H(epoch_key, member, viewer) mod buckets`; a viewer asks for its bucket under every count in
  the same `#z` REQ as the shared card, and the newest card it can open wins. An entry's seal
  proves who posted it. Members are read from the stored member list; when it can't be read,
  nothing is posted there. A bunker account posts no restricted card.

## Watching

Viewers follow only people on screen plus half a screen of margin, with an LRU pool (150 desktop,
60 phone; the open DM partner and mini profile are pinned). One live REQ per relay
(`authors: [day keys]`, `limit: 0`), replaced at most once a second, and a one-shot snapshot for
newcomers. Merge across slots (a delegate's, or a build from before the shared slot): DND, then
online, then idle.

## Revoking

A block or a hidden contact bumps every audience, since a shared Community key may have reached
them in a Community they share or once shared; a Community hidden or left bumps the Community
audiences. A shared card still live in a Community that now holds someone excluded bumps the
shared key too. Contacts get
one envelope signed by the old key (an entry each, keyed and nonced by `H(conversation key, gen,
old view key)`, so two roots that reach one generation never share a key and nonce); Communities
get fresh cards. The old slot is replaced 30 s later; re-seeds within 60 s coalesce. A bunker
account, which can't hand over conversation keys, re-grants by DM instead.

## Relays

Presence goes to up to three of Vector's trusted relays that pass a probe (accept a 30316 from an
unknown key and serve it back by author), on `Lane::Shared` connections of its own that never
authenticate as the npub, one to publish and one to watch.

## Mini Apps

`window.vector.presence`:

```js
const p = vector.presence;
p.set({ details: "Ranked match", state: "Round 3 of 5", party: { size: 2, max: 4 }, start: Date.now(), joinable: true });
p.onJoin(({ addr }) => seatPlayer(addr));
p.clear();
```

Every open app shows as "Playing <name>" without it. A multiplayer app (`sendUpdate` or realtime)
publishes `join: "shared"`: Join shows only to viewers who hold the instance. `joinable` publishes
`"members"`, where anyone else may ask to join, and a Public game `"public"`.
The developer reference is [Vector APIs for Mini Apps](miniapps/vector-api.md).

## Measuring

`cargo run -p vector-lab -- presence` runs three bots on real relays: grants, live changes, a block
that cuts one viewer off while the other follows the re-seed, and a clean quit. `--long` adds a
crash that must read offline within 12 minutes.
