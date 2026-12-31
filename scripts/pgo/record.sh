#!/usr/bin/env bash
# record.sh: builds Vector for Linux with counters in it, uses it for a few minutes on virtual
# screens, and writes vector.prof.gz and std-tags.txt from what ran. Record again after a new Rust
# toolchain, or when much of the app has changed: code that isn't in the recording is built as if
# there were none. Nothing else may use the machine's clipboard or displays :91 to :93 meanwhile.
#   PGO_ACCOUNT=<data dir>  also a copy of a signed-in test account, offline (never a real one)
# Needs Xvfb, xdotool, dbus, python3, llvm-tools, and the FFmpeg of scripts/build-ffmpeg.sh.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
app=$(cd "$here/../../crates/vector-app" && pwd)
work=${PGO_WORK:-$(mktemp -d)}
triple=x86_64-unknown-linux-gnu
# The compiler that builds the releases: another one's functions differ, and their counts are lost.
RUSTUP_TOOLCHAIN=$(sed -n 's/^  RUST_TOOLCHAIN: //p' "$here/../../.github/workflows/desktop.yaml")
export RUSTUP_TOOLCHAIN
bin=$(rustc --print sysroot)/lib/rustlib/$triple/bin
mkdir -p "$work"

rustc --edition 2024 -O -o "$work/names" "$here/names.rs"
if [ -z "${PGO_BIN:-}" ]; then
  # Codegen units as in the release packages, by whose names private functions go.
  (cd "$app" && FFMPEG_DIR="${FFMPEG_DIR:-$here/../../native-deps/ffmpeg/$triple}" RUSTC_WRAPPER="$work/names" \
    CARGO_TARGET_DIR="$work/target" CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 \
    RUSTFLAGS="-Cprofile-generate=$work/raw" cargo build --release --locked --target $triple \
    --no-default-features --features whisper,devctl,video-static --bin vector-app)
  PGO_BIN=$work/target/$triple/release/vector-app
fi
vector=$PGO_BIN
export LLVM_PROFILE_FILE="$work/raw/%m.profraw" HTTP_PROXY= HTTPS_PROXY=
rm -f "$work"/raw/*.profraw
fixtures=$app/reference/fixtures.json
mapfile -t chats < <(python3 -c "import json,sys; [print(c['id']) for c in json.load(open(sys.argv[1]))['chats']]" "$fixtures")

for n in 91 92 93; do Xvfb :$n -screen 0 1500x1800x24 >/dev/null 2>&1 & done
trap 'kill $(jobs -p) 2>/dev/null || true' EXIT
sleep 2

# The counts are written as the app quits by itself, never when it is killed.
quit() { "$vector" dev:quit --data-dir "$1" >/dev/null 2>&1 || true; timeout 20 tail --pid="$2" -f /dev/null || kill "$2" || true; }
click() { xdotool mousemove "$1" "$2"; sleep .05; xdotool mousedown 1; sleep .07; xdotool mouseup 1; sleep "${3:-1}"; }
scroll() { for _ in 1 2; do xdotool click --repeat 25 --delay 25 4; xdotool click --repeat 25 --delay 25 5; done; }

chats_on() { # DISPLAY SCALE SIZE CHAT..: scrolled, hovered, a menu walked, typed in
  local d=$work/data$1 at=$2 size=$3 id pid i
  export DISPLAY=:$1 GPUI_X11_SCALE_FACTOR=$at
  shift 3
  for id in "$@"; do
    rm -rf "$d"; mkdir -p "$d"
    dbus-run-session -- "$vector" --fixtures "$fixtures" --open "$id" --data-dir "$d" --size "$size" >/dev/null 2>&1 & pid=$!
    sleep 6
    xdotool mousemove 800 900; scroll
    for i in $(seq 0 12 240); do xdotool mousemove $((700 + i)) $((840 + i / 2)); sleep .02; done
    xdotool click 3; sleep .6; xdotool key Down Down; sleep .3; xdotool key Escape; sleep .4
    xdotool type --delay 30 "Hello there, a test of typing :)"; sleep .5; xdotool key ctrl+a BackSpace; sleep .3
    quit "$d" "$pid"
  done
}

account() { # The phone layout of a real account: chats opened and closed, every main page, twice
  [ -n "${PGO_ACCOUNT:-}" ] || return 0
  local d=$work/account pid
  export DISPLAY=:93 GPUI_X11_SCALE_FACTOR=2
  rm -rf "$d"; cp -r "$PGO_ACCOUNT" "$d"
  dbus-run-session -- "$vector" --data-dir "$d" --size 360x800 >/dev/null 2>&1 & pid=$!
  sleep 9
  # The window is 720x1600 in the middle of a 1500x1800 screen.
  for _ in 1 2; do
    click 940 1630; click 550 1630; click 745 1630
    click 1055 220; click 560 700; click 470 220; click 1010 700; click 950 320; click 690 320
    for y in 450 600 750; do click 850 $y 1.3; scroll; click 435 212; done
  done
  quit "$d" "$pid"
}

half=$(((${#chats[@]} + 1) / 2))
chats_on 91 2 360x800 "${chats[@]:0:half}" & a=$!
chats_on 92 1 1200x800 "${chats[@]:half}" & b=$!
account & c=$!
wait $a $b $c

# Whatever ran less than this at its busiest point is left out, and so compiled as usual: a few
# minutes' use can't tell what is rare from what this one session didn't need.
often=1000
# Left out too: number crunching (names.rs says why).
numbers="_[0-9]+($(tr -- '-\n' '_|' < "$here/as-usual.txt")vector_core[0-9]+(crypto|simd))([^a-z_]|\$)"
"$bin/llvm-profdata" merge -sparse -text "$work"/raw/*.profraw -o - | grep -v '^#' |
  awk -v numbers="$numbers" -v often="$often" '
    BEGIN { RS = ""; FS = "\n"; ORS = "\n\n" }
    /^:ir/ || $1 ~ numbers { next }
    { for (i = 4; i < 4 + $3; i++) if ($i + 0 >= often) { print; next } }' | gzip -9n > "$here/vector.prof.gz"
"$here/for-target.sh" --tags > "$here/std-tags.txt"
