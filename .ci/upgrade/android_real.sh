#!/bin/bash
# Android: the published v0.5.2 APK, used as a person would, then the release's own Vector.apk over it.
set -x
here=$(cd "$(dirname "$0")" && pwd)
work=${1:?}
cd "$work"
mkdir -p out
pkg=io.vectorapp
data=/data/data/$pkg
pin_account=npub1av2n659
adb root && adb wait-for-device
adb shell getprop ro.product.cpu.abilist

launch() { adb shell monkey -p $pkg -c android.intent.category.LAUNCHER 1 >/dev/null; }
shot() { adb exec-out screencap -p > "out/$1.png"; }
stop() { adb shell am force-stop $pkg; }
installed() { adb shell dumpsys package $pkg | grep -E 'versionName|versionCode|primaryCpuAbi|firstInstallTime|lastUpdateTime' | tr -d '\r'; }
pull() { rm -rf "pulled-$1" && adb pull $data "pulled-$1" >/dev/null; python3 "$here/lib.py" state "pulled-$1" "$2"; }
tap() { python3 "$here/ui.py" "$@"; }
pin() { for d in 8 9 10 11 12 13; do adb shell input keyevent $d; sleep 0.4; done; }

prepare() {
  adb uninstall $pkg
  adb install -g old/Vector.apk || exit 1
  launch; sleep 30; stop
  rm -rf fx && mkdir fx && tar -xzf "$here/fixture.tar.gz" -C fx
  [ "$1" = pin ] && (cd fx && ls -d $pin_account* | tr -d '\n/' > active_account)
  uid=$(adb shell stat -c %u $data | tr -d '\r')
  adb push fx/. "$data/" >/dev/null
  label=$(adb shell ls -Zd $data | cut -d" " -f1 | tr -d '\r')
  adb shell "chown -R $uid:$uid $data && chcon -R $label $data"
}

for run in pin; do
  prepare $run
  launch; sleep 60; shot $run-1-v052
  if [ $run = pin ]; then pin; sleep 60; shot $run-2-v052-unlocked; adb shell input tap 704 1548; sleep 5; adb shell input tap 600 800; sleep 10; shot $run-2b-v052-chat; adb shell input keyevent 4; sleep 3; fi
  stop; pull $run-before "$run v0.5.2"
  echo "INSTALLED[$run v0.5.2]"; installed
  echo "INSTALL[$run]: $(adb install -r -g new/Vector.apk 2>&1 | tail -1)"
  echo "INSTALLED[$run new]"; installed
  adb logcat -c
  launch; sleep 40; shot $run-3-new
  if [ $run = pin ]; then pin; sleep 40; shot $run-4-new-unlocked; fi
  adb shell input tap 696 1620; sleep 5; shot $run-5-list
  adb shell input tap 600 800; sleep 10; shot $run-7-chat
  echo "RUNNING[$run new] pid=$(adb shell pidof $pkg | tr -d '\r')"
  stop; pull $run-after "$run new"
  launch; sleep 30
  if [ $run = pin ]; then pin; sleep 30; fi
  shot $run-8-relaunch
  echo "RUNNING[$run relaunch] pid=$(adb shell pidof $pkg | tr -d '\r')"
  stop; pull $run-again "$run relaunch"
  adb logcat -d > out/$run.logcat
  python3 "$here/lib.py" kept pulled-$run-before pulled-$run-again
  python3 -c "import sys; sys.path.insert(0, '$here'); import lib; lib.boot_log('pulled-$run-again')"
done
grep -hE 'FATAL EXCEPTION|Fatal signal|panicked' out/*.logcat | head
