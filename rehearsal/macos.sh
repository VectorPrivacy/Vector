#!/usr/bin/env bash
# /Applications/Vector.app from 0.5.2's own update archive, holding a 0.5.2 profile, upgraded as the
# 0.5.2 updater does it: the new archive unpacked without its top folder, the old bundle removed,
# the new one moved into its place, then `open -n` on that path (Tauri's macOS relaunch).
#   macos.sh <work dir> <old .app.tar.gz> <new .app.tar.gz>
set -u
w=$1 oldtgz=$2 newtgz=$3
out="$w/out/macos"; report="$w/out/report.jsonl"
mkdir -p "$out"
log() { echo "{\"label\":\"macos\",\"step\":\"$1\",\"ok\":$2,\"detail\":\"${3:-}\"}" | tee -a "$report"; }
plist() { /usr/libexec/PlistBuddy -c "Print :$2" "$1/Contents/Info.plist" 2>/dev/null; }
app=/Applications/Vector.app
rm -rf "$app"
tar -xzf "$oldtgz" -C /Applications
log old-installed "$([ "$(plist "$app" CFBundleShortVersionString)" = 0.5.2 ] && echo true || echo false)" "$(plist "$app" CFBundleIdentifier) $(plist "$app" CFBundleExecutable)"
data="$HOME/Library/Application Support/io.vectorapp"
rm -rf "$data" && mkdir -p "$data" && cp -a "$w"/seed/data/. "$data"/

open -n "$app"
sleep 20
log old-ran "$(pgrep -f "$app/Contents/MacOS" >/dev/null && echo true || echo false)"
screencapture -x "$out/macos-0-old.png" 2>/dev/null || true

stage=$(mktemp -d)
tar -xzf "$newtgz" -C "$stage"
inner=$(find "$stage" -maxdepth 1 -name '*.app' | head -1)
backup=$(mktemp -d)
mv "$app" "$backup/current_app" && mv "$inner" "$app" && touch "$app"
log replaced "$([ "$(plist "$app" CFBundleShortVersionString)" = 0.6.0 ] && echo true || echo false)" "$(plist "$app" CFBundleIdentifier) $(plist "$app" CFBundleExecutable) min $(plist "$app" LSMinimumSystemVersion)"
codesign --verify --strict "$app" 2>"$out/codesign.txt"; log signature "$([ $? = 0 ] && echo true || echo false)" "$(head -c 200 "$out/codesign.txt")"
# Tauri's restart: the single-instance socket is removed on exit, then `open -n` the bundle path.
pkill -f "Vector.app/Contents/MacOS"; sleep 2; rm -f /tmp/io_vectorapp_si.sock
open -n "$app"
sleep 25
log relaunched "$(pgrep -f "$app/Contents/MacOS/Vector" >/dev/null && echo true || echo false)"
export TMPDIR="${TMPDIR:-/tmp}"
bash "$w/rehearsal/drive.sh" macos "$out" "$w/seed/seed.json" "$report" "$app/Contents/MacOS/Vector"
perl -e 'alarm shift; exec @ARGV' 30 "$app/Contents/MacOS/Vector" dev:shot >/dev/null 2>&1; sleep 2; cp "$TMPDIR/vector-devctl.png" "$out/macos-3-devshot.png" 2>/dev/null
screencapture -x "$out/macos-4-screen.png" 2>/dev/null || true
pkill -f "Vector.app/Contents/MacOS"; sleep 3
python3 "$w/rehearsal/check_db.py" "$data" "$w/seed/seed.json" "$EXPECT_SCHEMA" macos "$report"
