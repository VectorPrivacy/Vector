#!/bin/bash
# Android 10: send a video from the share sheet, then play it straight away.
set -x
here=$(cd "$(dirname "$0")" && pwd)
work=${1:?}
cd "$work"
mkdir -p out fx
pkg=io.vectorapp
adb root && adb wait-for-device
data=/data/data/$pkg
launch() { adb shell monkey -p $pkg -c android.intent.category.LAUNCHER 1 >/dev/null; }
tap() { python3 "$here/ui.py" "$@"; }

adb install -g new.apk
launch; sleep 20; adb shell am force-stop $pkg
uid=$(adb shell stat -c %u $data | tr -d '\r')
tar -xzf "$here/fixture.tar.gz" -C fx
adb push fx/. "$data/" >/dev/null
label=$(adb shell ls -Zd $data | cut -d" " -f1 | tr -d '\r')
adb shell "chown -R $uid:$uid $data && chcon -R $label $data"
adb push clip.mp4 /sdcard/Movies/clip.mp4
adb shell am broadcast -a android.intent.action.MEDIA_SCANNER_SCAN_FILE -d file:///sdcard/Movies/clip.mp4
sleep 5
media=$(adb shell content query --uri content://media/external/video/media --projection _id | grep -o '_id=[0-9]*' | head -1 | cut -d= -f2)

adb logcat -c
launch; sleep 30
# The first-run notifications sheet covers the chat list.
tap 1-notifications 'not now' && sleep 3
# The read grant covers the data URI, not the extra, so name it twice.
adb shell am start -a android.intent.action.SEND -d content://media/external/video/media/$media -t video/mp4 -n $pkg/.MainActivity \
  --eu android.intent.extra.STREAM content://media/external/video/media/$media --grant-read-uri-permission
sleep 6
tap 2-pick 'friend7'; sleep 6
tap 3-send '^send|send \|| send$|^\s*\|\s*send'; sleep 1
tap 4-play '\bplay\b|clip\.mp4|video'
for i in 1 2 3 4; do sleep 2; adb exec-out screencap -p > out/5-playing-$i.png; done
tap 6-after 'zzz-never' || true
echo "RUNNING pid=$(adb shell pidof $pkg | tr -d '\r')"
adb logcat -d > out/logcat.txt
grep -iE 'FATAL EXCEPTION|Fatal signal|panicked|MediaCodec|MediaPlayer|ExoPlayer|video|clip' out/logcat.txt | tail -60
adb pull $data pulled >/dev/null && cp "$(find pulled -name vector.log | head -1)" out/vector.log
grep -iE 'panic|video|upload|error' out/vector.log | tail -30
