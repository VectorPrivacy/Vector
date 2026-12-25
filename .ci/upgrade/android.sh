#!/bin/bash
# Android: the installed v0.5.2 updates itself to v0.6 through Beta Updates.
set -x
here=$(cd "$(dirname "$0")" && pwd)
work=${1:?}
cd "$work"
mkdir -p out
pkg=io.vectorapp

adb root && adb wait-for-device
adb shell avbctl disable-verification
adb disable-verity
adb reboot && adb wait-for-device
until [ "$(adb shell getprop sys.boot_completed | tr -d '\r')" = 1 ]; do sleep 5; done
printf '127.0.0.1 localhost\n10.0.2.2 github.com objects.githubusercontent.com\n' > hosts
# adbd restarts under root and can answer before it has: retry until the file lands.
for i in $(seq 8); do
  adb root; sleep 5; adb wait-for-device; adb remount && adb push hosts /system/etc/hosts && break
  [ $i = 4 ] && { adb reboot; adb wait-for-device; until [ "$(adb shell getprop sys.boot_completed | tr -d '\r')" = 1 ]; do sleep 5; done; }
done
adb shell grep -q github.com /system/etc/hosts || exit 1

sudo python3 "$here/lib.py" serve > serve.log 2>&1 &
sleep 2

adb install -g v052-test.apk
adb shell appops set $pkg REQUEST_INSTALL_PACKAGES allow
launch() { adb shell monkey -p $pkg -c android.intent.category.LAUNCHER 1 >/dev/null; }
shot() { adb exec-out screencap -p > "out/$1.png"; }
launch; sleep 30; shot 1-v052-fresh
adb shell am force-stop $pkg
data=$(adb shell "find /data/data/$pkg -name vector.log" | head -1 | tr -d '\r' | xargs -r dirname)
data=${data:-/data/data/$pkg}
echo "data dir: $data"
adb shell ls -R /data/data/$pkg | head -40
uid=$(adb shell stat -c %u /data/data/$pkg | tr -d '\r')
mkdir -p fx && tar -xzf "$here/fixture.tar.gz" -C fx
adb push fx/. "$data/"
label=$(adb shell ls -Zd /data/data/$pkg | cut -d" " -f1 | tr -d '\r')
adb shell "chown -R $uid:$uid /data/data/$pkg && chcon -R $label /data/data/$pkg"
pull() { rm -rf "pulled-$1" && adb pull "$data" "pulled-$1" >/dev/null && python3 "$here/lib.py" state "pulled-$1" "$2"; }
pull a 'v0.5.2 data'

launch; sleep 30; shot 2-v052
adb shell dumpsys webviewupdate | grep -i 'current webview'
adb forward tcp:9222 localabstract:webview_devtools_remote_$(adb shell pidof $pkg | tr -d '\r')
node "$here/cdp.cjs" check_app_update > driver.log 2>&1 &
# The system asks before it installs.
for i in $(seq 60); do
  sleep 5
  adb shell uiautomator dump /sdcard/ui.xml >/dev/null 2>&1
  adb shell cat /sdcard/ui.xml > ui.xml 2>/dev/null
  at=$(python3 - <<'PY'
import re
x = open('ui.xml', errors='ignore').read()
m = re.search(r'text="(?:Update|Install|UPDATE|INSTALL)"[^>]*?package="[^"]*packageinstaller"[^>]*?bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"', x)
if m:
    a, b, c, d = map(int, m.groups())
    print((a + c) // 2, (b + d) // 2)
PY
)
  if [ -n "$at" ]; then shot 3-confirm; adb shell input tap $at; break; fi
done
sleep 45
cat driver.log
adb shell dumpsys package $pkg | grep -E 'versionName|versionCode' | head -3
adb logcat -c
launch; sleep 45; shot 4-v06
adb logcat -d > out/logcat.txt
grep -iE 'DeviceKey|Device protection|FATAL|panic' out/logcat.txt | tail -40
adb shell am force-stop $pkg
pull b 'after update'
launch; sleep 30; shot 5-v06-second
adb shell am force-stop $pkg
pull c 'v0.6 second launch'
cp "$(find pulled-c -name vector.log | head -1)" out/vector.log
cat serve.log | tail -20

# Second start: a profile 0.6.0-7 upgraded and sealed, then the new APK over it.
echo "== from 0.6.0-7"
adb uninstall $pkg
adb install -g p7.apk
launch; sleep 20; adb shell am force-stop $pkg
uid=$(adb shell stat -c %u /data/data/$pkg | tr -d '\r')
adb push fx/. "$data/" >/dev/null
label=$(adb shell ls -Zd /data/data/$pkg | cut -d" " -f1 | tr -d '\r')
adb shell "chown -R $uid:$uid /data/data/$pkg && chcon -R $label /data/data/$pkg"
run() { adb logcat -c; launch; sleep 45; shot "$1"; echo "RUNNING[$2] pid=$(adb shell pidof $pkg | tr -d '\r')"; adb logcat -d > "out/$1.logcat"; adb shell am force-stop $pkg; pull "$1" "$2"; }
run p7-1 '0.6.0-7 data'
adb install -r -g new.apk
run p7-2 '0.6.0-7 to new'
run p7-3 'new second launch'
grep -hE 'FATAL EXCEPTION|Fatal signal|panicked' out/*.logcat out/logcat.txt | head
python3 -c "import sys; sys.path.insert(0, '$here'); import lib; lib.boot_log('pulled-p7-3')"
