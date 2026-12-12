#!/usr/bin/env bash
# The 0.5.2 AppImage with a 0.5.2 profile, upgraded as its updater does it: the new image written
# over the same path with the same mode, then that path run again ($APPIMAGE is what it re-execs).
#   linux-appimage.sh <work dir>
set -u
w=$1
out="$w/out/appimage"; report="$w/out/report.jsonl"
mkdir -p "$out"
log() { echo "{\"label\":\"appimage\",\"step\":\"$1\",\"ok\":$2,\"detail\":\"${3:-}\"}" | tee -a "$report"; }
img="$HOME/Applications/Vector.AppImage"
mkdir -p "$(dirname "$img")"
cp "$w"/old/Vector_0.5.2_amd64.AppImage "$img" && chmod 755 "$img"
data="$HOME/.local/share/io.vectorapp"
rm -rf "$data" && mkdir -p "$data" && cp -a "$w"/seed/data/. "$data"/

export DISPLAY=:99 TMPDIR=/tmp
# 0.5.2 opens the profile first, as it would be running when the update lands.
"$img" >"$out/old.log" 2>&1 &
sleep 20
log old-ran "$(pgrep -f Vector.AppImage >/dev/null && echo true || echo false)"
import -window root "$out/appimage-0-old.png" 2>/dev/null || true

mode=$(stat -c %a "$img")
mv "$img" "$out/backup.AppImage"
cp "$(ls "$w"/new/*.AppImage)" "$img" && chmod "$mode" "$img"
pkill -f "$out/backup.AppImage"; pkill -f Vector.AppImage; sleep 3
log replaced "$(cmp -s "$img" "$(ls "$w"/new/*.AppImage)" && echo true || echo false)" "mode $(stat -c %a "$img")"

"$img" >"$out/app.log" 2>&1 &
sleep 20
log relaunched "$(pgrep -f Vector.AppImage >/dev/null && echo true || echo false)"
bash "$w/rehearsal/drive.sh" appimage "$out" "$w/seed/seed.json" "$report" "$img"
pkill -f Vector.AppImage; sleep 3
python3 "$w/rehearsal/check_db.py" "$data" "$w/seed/seed.json" "$EXPECT_SCHEMA" appimage "$report"
