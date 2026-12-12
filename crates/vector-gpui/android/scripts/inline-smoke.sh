#!/bin/sh
# Link cards' players on the fixtures: YouTube plays in its card, follows the chat as it scrolls,
# takes taps, hands vertical drags to the chat, floats once its row leaves, pauses in the
# background; SoundCloud plays under the app's own player. A test build with the emulator up.
# Usage: scripts/inline-smoke.sh <out-dir>
set -u
out="$1"
app=io.vectorapp.gpui
here=$(dirname "$0")
chat=npub19ayt3q02wpelr3hsswefdgmqh4xfeag7m2kt58xecdxc4c7ejnkq92s7dr
yt=97a55d29a973a83f670c1f48c92336dd35248f3f744445bd1de09275ca189bdf
mkdir -p "$out"
# The fixtures' YouTube chat, with SoundCloud and enough chat around them to scroll them away.
sc=$(python3 - "$here/../../reference/fixtures.json" "$out/fixtures.json" "$chat" "$yt" <<'PY'
import copy, hashlib, json, sys
d = json.load(open(sys.argv[1]))
c = next(c for c in d['chats'] if c['id'] == sys.argv[3])
yt = next(m for m in c['messages'] if m['id'] == sys.argv[4])
def mk(i, text, meta=None, mine=False):
    m = copy.deepcopy(yt)
    m.update(id=hashlib.sha256(f'inline{i}'.encode()).hexdigest(), content=text, preview_metadata=meta, mine=mine, at=yt['at'] + 60000 * i)
    if mine:
        m['npub'] = d['npub']
    return m
for i in range(1, 9):
    c['messages'].append(mk(-i, f'Earlier message {i}, long enough to take a line or two of the chat.', mine=i % 2 == 0))
sc = mk(1, 'Listen https://soundcloud.com/forss/flickermood', {'domain': 'https://soundcloud.com/', 'og_title': 'Flickermood', 'og_description': 'Forss', 'og_image': None, 'og_url': 'https://soundcloud.com/forss/flickermood', 'og_type': None, 'title': None, 'description': None, 'favicon': None})
c['messages'].append(sc)
for i in range(2, 5):
    c['messages'].append(mk(i, f'Later message {i}, long enough to take a line or two of the chat.', mine=i % 2 == 0))
c['messages'].sort(key=lambda m: m['at'])
json.dump(d, open(sys.argv[2], 'w'))
print(sc['id'])
PY
)
shot() {
  adb exec-out screencap -p > "$out/$1.png" || true
}
places() {
  adb logcat -d | grep -E "inline place|dev step|MiniAppHost|vectorPlayer|chromium" | tail -${1:-6} || true
}
step() {
  adb shell am start -n "$app/io.vectorapp.MainActivity" --es io.vectorapp.DEV "'$1'" >/dev/null || true
}
adb shell am force-stop "$app"
adb push "$out/fixtures.json" /data/local/tmp/inline.json >/dev/null
adb shell "cat /data/local/tmp/inline.json | run-as $app sh -c 'mkdir -p cache && cat > cache/fixtures.json'"
adb shell setprop debug.vector.fixtures keep
adb logcat -c
adb shell am start -W -n "$app/io.vectorapp.MainActivity" --es io.vectorapp.DEV "'chat:$chat;wait;wait;scroll:-4000;wait;play:$yt'" >/dev/null || true
sleep 25
shot 1-playing
echo "playing:"; places
# Where the video sits now, in pixels: the last placement's bounds.
set -- $(adb logcat -d | grep "inline place (true" | tail -1 | grep -oE "[-0-9]+" | tail -8)
if [ $# -eq 8 ]; then
  cx=$(($1 + $3 / 2)); cy=$(($2 + $4 / 2))
  echo "video at $1,$2 ${3}x$4, tapping $cx,$cy"
  adb shell input tap "$cx" "$cy"
  sleep 4
  shot 2-tapped
  echo "pid after tap: $(adb shell pidof "$app" || echo none)"
  # A vertical drag that starts on the video scrolls the chat: the video moves with it.
  adb logcat -c
  adb shell input swipe "$cx" "$cy" "$cx" $((cy + 200)) 300
  sleep 3
  shot 3-dragged
  echo "after a drag on the video:"; places 3
else
  echo "no placement logged: the player never showed"
fi
# Scrolled out of sight, the video floats; back in sight, it returns to its card.
adb logcat -c
step "scroll:4000"
sleep 6
shot 4-floating
echo "scrolled away:"; places 4
step "scroll:-700"
sleep 6
shot 5-card-again
echo "scrolled back:"; places 4
# The app leaves the screen: the player pauses, giving up audio focus.
adb logcat -c
adb shell input keyevent 3
sleep 5
adb logcat -d | grep -E "AudioFocus|inline" | tail -4 || true
adb shell am start -n "$app/io.vectorapp.MainActivity" >/dev/null
sleep 5
shot 6-returned
# SoundCloud plays under the app's own player.
adb logcat -c
step "play:$sc"
sleep 20
shot 7-soundcloud
sleep 25
shot 8-soundcloud-later
adb logcat -d | grep -iE "soundcloud|sc_widget|scplayer|vectorPlayer" | tail -8 || true
echo "pid at the end: $(adb shell pidof "$app" || echo none)"
adb logcat -d -b crash || true
adb shell setprop debug.vector.fixtures 0 || true
