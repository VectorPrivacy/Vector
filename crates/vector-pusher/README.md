# vector-pusher

The blind pusher behind Notify When Closed. It listens on relays for sealed push requests, and
forwards bodies it can't read to Apple's, Google's, Mozilla's or a UnifiedPush service.
[docs/push.md](../../docs/push.md) says what it is told and what it could learn.

```bash
cd crates && cargo build --profile pusher -p vector-pusher   # target/pusher/vector-pusher
cargo test -p vector-pusher -p vector-push --features vector-push/server
```

The `pusher` profile is fully optimised across crates, which is worth about a tenth of its CPU.
Speed is mostly cores: each push to a phone takes about 150 µs of one, so a message to 5,000 phones
is under a second of CPU, shared between them.

## Running it

One process, no open ports, outbound HTTPS and WebSocket only. It asks each relay for its requests
again every minute, and soon after one closes the subscription, so there's nothing to restart when a
relay misbehaves. Everything it needs is in files:

| Variable | Default | What it is |
| --- | --- | --- |
| `PUSHER_KEY_FILE` | `pusher.key` | Its Nostr secret key. Vector's builds name the public half, so **keep it across deploys** |
| `PUSHER_RELAYS` | Vector's | Comma-separated relays to listen on |
| `PUSHER_SUBJECT` | `https://vectorapp.io` | The VAPID contact push services see |
| `PUSHER_REPORT_SECS` | `600` | How often it prints its counts |
| `PUSHER_HOLDS_FILE` | `holds.json` | Muted DM tickets: random ids and times |
| `PUSHER_HELD_FILE` | `held` | DM pushes waiting on someone at a computer, sealed with the rest key |
| `PUSHER_HELD_SECS` | `30` | How long one waits to be read there before it rings |
| `PUSHER_BELLS_DIR` | `bells` | Communities' registrations, sealed |
| `PUSHER_REST_KEY_FILE` | `bells.key` | What seals them. Made on first run, mode 0600 |
| `PUSHER_BELLS_MB` | `2048` | Memory they may take. Past it, some of what arrived most recently is dropped, starting with the kind there is most of. Raise it before real use fills half, so a flood can only push out itself and newcomers. Pushes and lists on their way out can take another 1.5 GB in a flood, so leave the machine room for that |

## Upgrading from a build without holding

Build, replace the binary and restart, with the same files; `held` appears beside them and wants the
same persistent disk. Order against app releases doesn't matter: apps meeting the older pusher ring
as before, and older apps meeting the new one do too. `SIGTERM` and Ctrl-C both stop it cleanly.

## Upgrading from a build without Communities

1. Keep `PUSHER_KEY_FILE` and `PUSHER_HOLDS_FILE` where they are.
2. Give `PUSHER_BELLS_DIR` a persistent disk, and `PUSHER_REST_KEY_FILE` another one where you can:
   a copy of the first alone opens nothing.
3. Start it before shipping an app that registers. Older apps notice nothing, and newer apps meeting
   an older pusher get no answer and try again later.

Run one instance per key. Two would each hold part of the registrations.

## Losing things

- **`bells/`**: phones register again when Vector next opens, within a week at most. Until then they
  don't ring for Communities. Back it up, but only as fresh as you can restore: an old copy forgets
  bans made since, until a moderator's app next looks (within a week).
- **`held`**: pushes waiting at that moment don't ring. Their messages still arrive when opened.
- **`bells.key`**: the same as losing `bells/`. The old files are kept beside the new as
  `snap.unreadable-<time>`, for when the wrong key file was mounted. Never back it up with `bells/`.
- **A crash**: nothing it had answered. The apps still waiting for an answer ask again. Pushes it was
  holding back for a phone that had just had many are dropped.
