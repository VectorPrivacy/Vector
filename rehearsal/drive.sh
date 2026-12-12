#!/usr/bin/env bash
# Drives an upgraded, running Vector through devctl: the lock screen, the 0.5.2 PIN, then the
# self-chat the seed wrote. Appends one JSON line to the report.
#   drive.sh <label> <out dir> <seed.json> <report.jsonl> <exe> [exe args...]
set -u
label=$1 out=$2 seed=$3 report=$4
shift 4
exe=("$@")
mkdir -p "$out"
answer="${TMPDIR:-/tmp}/vector-devctl.json"
npub=$(python3 -c "import json,sys;print(json.load(open(sys.argv[1]))['npub'])" "$seed")
chat=$(python3 -c "import json,sys;print(json.load(open(sys.argv[1]))['chat'])" "$seed")
pin=$(python3 -c "import json,sys;print(json.load(open(sys.argv[1]))['pin'])" "$seed")

dev() {
  rm -f "$answer"
  # perl's alarm, as macOS has no coreutils timeout.
  perl -e 'alarm shift; exec @ARGV' 30 "${exe[@]}" "dev:$1" >/dev/null 2>&1
  for _ in $(seq 1 20); do [ -s "$answer" ] && break; sleep 0.5; done
  cat "$answer" 2>/dev/null || echo '{}'
}
screen() { python3 -c "import json,sys;d=json.loads(sys.stdin.read() or '{}');print(d.get('$1'))"; }
shot() {
  if command -v import >/dev/null && [ -n "${DISPLAY:-}" ]; then import -window root "$out/$1.png" 2>/dev/null || true; fi
}

before=booting
for _ in $(seq 1 60); do
  before=$(dev state | screen screen)
  [ "$before" != booting ] && [ "$before" != None ] && break
  sleep 2
done
shot "$label-1-lock"
dev "pin:$pin" >/dev/null
after=$before
for _ in $(seq 1 45); do
  sleep 2
  after=$(dev state | screen screen)
  [ "$after" = main ] && break
done
shot "$label-2-unlocked"
dev "chat:$chat" >/dev/null
sleep 6
items=$(dev state | screen timeline_items)
shot "$label-3-notes"
line=$(printf '{"label":"%s","screen_before":"%s","screen_after":"%s","timeline_items":"%s"}' "$label" "$before" "$after" "$items")
echo "$line" | tee -a "$report"
