# vector-lab

Live end-to-end checks of Vector bots, run against real relays. Each scenario starts a few bots
with fresh identities, each in its own process and data directory, has them talk through a
throwaway Community, checks what every bot saw, then dissolves the Community and deletes the
identities.

```sh
cargo run -p vector-lab -- all                      # every scenario
cargo run -p vector-lab -- events voice             # some of them
cargo run -p vector-lab -- all --relays wss://relay.example.com   # host the Community there
cargo run -p vector-lab -- gap --long               # also wait out the 5-minute history window
```

It exits non-zero when a check fails, so it can gate a release or a relay deploy.

| Scenario | What it checks |
| --- | --- |
| `events` | Joins, Roles and member Roles (with who and when), messages, reactions, edits and deletions in a Channel and in DMs: each event once, to the right bot. |
| `gap` | A bot restarting while a Channel is busy hears everything sent from its restart on, once, and reports Community changes made meanwhile. With `--long`, what was sent while it was away for longer stays history. |
| `voice` | Two voice Channels, one bot speaking a different tone into each, another hearing each call apart and knowing who spoke; leaving ends a call. |
| `forum` | Forum Channels across six permission levels: tagged posts and refusals, comments and replies, edits by author and moderator, locks (a comment forced past one stays hidden), auto-lock, restricted and read-only Forums, the Channel timer taking a post and its comments together, history for a late joiner, a moderator's removal, and Armada-shaped posts and comments: every reader's feed agreeing at each step. |
| `polls` | A poll on a Forum post beside one in a text Channel: votes, a changed vote, a copy that restarts and one that was away, a late joiner, and votes forced by timed-out, kicked, banned and departed members, each counted the same in both. |
| `bells` | Three phones whose apps are really closed, a real `vector-pusher` beside them: each rings for exactly what it should, through settings, a ban, a demotion and the pusher being killed and restarted. Needs a relay and pusher of your own (`src/bells.rs`), so `all` leaves it out. |
| `flood` | Several bots posting at once: every message reaches every other bot once, with delivery latency. |

What it is good for:

- **Relay operators**: `--relays` puts the Community's planes on your relay, so the run shows
  whether Vector works there.
- **Bot authors**: a run tells whether the machine, network and relays a bot will use deliver.
- **Vector**: a release check of the SDK and `vector-core` against the live network.

Options: `--keep` leaves the working directory (logs, each bot's events) for a look afterwards;
`--bots N` and `--messages M` size the flood (4 and 25).
