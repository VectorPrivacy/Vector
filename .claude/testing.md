# Driving Vector for tests

The client has its own remote control, `devctl`: dev builds take commands that open screens, click,
type, read state and measure frames. The full command list is at the top of
[`crates/vector-app/src/devctl.rs`](../crates/vector-app/src/devctl.rs).

## Run

```bash
cd crates/vector-app
cargo build --features devctl
target/debug/vector-app --fixtures --data-dir /tmp/vector-test --size 1200x800
```

- `--fixtures [file]` runs on sample data (`reference/fixtures.json` by default), with no account
  and no network. `--open <npub>` opens that chat.
- `--data-dir` keeps a test run out of the real accounts.
- `VECTOR_BEHIND=1` starts without taking focus and without a tray icon. Use it on a computer
  someone is using.

## Send commands

A second launch with the same `--data-dir` hands its `dev:` arguments to the running app. Without
the same `--data-dir` it starts a second app instead.

```bash
V="target/debug/vector-app --data-dir /tmp/vector-test"
$V dev:state                 # screen, what's open, Communities, frame stats
$V dev:chat:<npub>           # open a chat (dev:community:<id>, dev:channel:<id>)
$V dev:click:400,300         # window points
$V "dev:type:hello"
$V dev:key:enter
cat "${TMPDIR:-/tmp}/vector-devctl.json"   # the last command's answer
```

`dev:shot` writes the window to `$TMPDIR/vector-devctl.png` on macOS and Windows.

## Headless Linux

Run under Xvfb with Mesa's software Vulkan (`mesa-vulkan-drivers`) and a session D-Bus, and capture
with ImageMagick:

```bash
Xvfb :99 -screen 0 1280x900x24 &
export DISPLAY=:99
dbus-run-session -- target/debug/vector-app --fixtures --data-dir /tmp/vector-test &
xdotool search --sync --name Vector windowfocus   # unfocused windows pause animations
import -window root shot.png
```

Commands sent from another shell need the same `DISPLAY` and D-Bus session address.

## Tests

```bash
cd crates && cargo nextest run -p vector-core    # core
cd crates/vector-app && cargo test --lib         # client
cd crates/vector-i18n && cargo test              # text and language packs
```

Against real relays, bots are checked with `cargo run -p vector-lab -- all` (from `crates/`).
