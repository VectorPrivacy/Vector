#!/bin/bash
# Android: a large PIN account goes through the upgrade screen, to the PIN, to its chats.
set -x
here=$(cd "$(dirname "$0")" && pwd)
work=${1:?}
cd "$work"
mkdir -p out big
pkg=io.vectorapp
pin_account=npub1av2n659
data=/data/data/$pkg
adb root && adb wait-for-device
tar -xzf "$here/fixture.tar.gz" -C big
python3 "$here/lib.py" grow big $pin_account 90
(cd big && ls -d $pin_account* | tr -d '\n/' > active_account)

launch() { adb shell monkey -p $pkg -c android.intent.category.LAUNCHER 1 >/dev/null; }
# Frames through the first seconds, then the state the launch settles in.
watch() { for i in $(seq -w 1 14); do adb exec-out screencap -p > "out/$1-$i.png"; sleep 0.6; done; sleep 30; adb exec-out screencap -p > "out/$1-settled.png"; }
pin() { for d in 8 9 10 11 12 13; do adb shell input keyevent $d; sleep 0.3; done; }
pull() { rm -rf "pulled-$1" && adb pull $data "pulled-$1" >/dev/null && python3 "$here/lib.py" state "pulled-$1" "$2"; }
put() {
  adb install -g "$1"
  launch; sleep 20; adb shell am force-stop $pkg
  uid=$(adb shell stat -c %u $data | tr -d '\r')
  adb push big/. "$data/" >/dev/null
  label=$(adb shell ls -Zd $data | cut -d" " -f1 | tr -d '\r')
  adb shell "chown -R $uid:$uid $data && chcon -R $label $data"
}
step() {
  adb logcat -c; launch; watch "$1-boot"
  pin; watch "$1-unlock"
  echo "RUNNING[$2] pid=$(adb shell pidof $pkg | tr -d '\r')"
  adb logcat -d > "out/$1.logcat"; adb shell am force-stop $pkg; pull "$1" "$2"
}

echo "== from v0.5.2 data"
put new.apk
step a 'big 127 to new'
step a2 'big 127 to new, second launch'
echo "== from 0.6.0-7"
adb uninstall $pkg
put p7.apk
step b 'big 0.6.0-7 data'
adb install -r -g new.apk
step c 'big 0.6.0-7 to new'
grep -hE 'FATAL EXCEPTION|Fatal signal|panicked' out/*.logcat | head
python3 -c "import sys; sys.path.insert(0, '$here'); import lib; lib.boot_log('pulled-c')"
