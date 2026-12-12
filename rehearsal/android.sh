#!/usr/bin/env bash
# On a running emulator: the 0.5.2 release APK (re-signed with this run's throwaway key, as the new
# APK is) holding a 0.5.2 profile, then the new APK installed over it as the 0.5.2 sideload updater
# hands it to the package installer: same id, higher versionCode, same certificate.
#   android.sh <work dir> <old apk> <new apk>
set -u
w=$1 old=$2 new=$3
out="$w/out/android"; report="$w/out/report.jsonl"
mkdir -p "$out"
log() { echo "{\"label\":\"android\",\"step\":\"$1\",\"ok\":$2,\"detail\":\"${3:-}\"}" | tee -a "$report"; }
id=io.vectorapp
shot() { adb exec-out screencap -p > "$out/$1.png"; }

adb install "$old" >"$out/old-install.txt" 2>&1
log old-installed "$(adb shell dumpsys package $id | grep -q 'versionName=0.5.2' && echo true || echo false)" "$(adb shell dumpsys package $id | grep -m2 -E 'versionCode|versionName' | tr -d '\r\n' | tr -s ' ')"
adb shell pm grant $id android.permission.POST_NOTIFICATIONS || true
adb shell am start -W -n $id/.MainActivity >/dev/null; sleep 25; shot android-0-old-first
adb shell am force-stop $id
adb root >/dev/null; sleep 4
dd=$(adb shell run-as $id pwd 2>/dev/null | tr -d '\r'); dd=${dd:-/data/data/$id}
owner=$(adb shell stat -c %u:%g /data/data/$id | tr -d '\r')
adb push "$w/seed/data/." /data/local/tmp/seed/ >/dev/null
adb shell "cp -r /data/local/tmp/seed/. /data/data/$id/ && chown -R $owner /data/data/$id && restorecon -R /data/data/$id"
adb shell ls -la /data/data/$id > "$out/data-before.txt"
adb shell am start -W -n $id/.MainActivity >/dev/null; sleep 25; shot android-1-old-with-profile
adb shell am force-stop $id

adb install -r "$new" >"$out/upgrade.txt" 2>&1; rc=$?
log upgrade-install "$([ $rc = 0 ] && grep -q Success "$out/upgrade.txt" && echo true || echo false)" "$(tr '\n"' ' ' <"$out/upgrade.txt" | head -c 300)"
info=$(adb shell dumpsys package $id | grep -E 'versionCode|versionName|firstInstallTime|lastUpdateTime' | tr -d '\r' | tr -s ' ' | tr '\n' ' ')
log new-version "$(echo "$info" | grep -q 'versionName=0.6.0' && echo true || echo false)" "$info"
log data-kept "$(adb shell ls /data/data/$id | tr -d '\r' | grep -q "$(python3 -c "import json;print(json.load(open('$w/seed/seed.json'))['npub'])")" && echo true || echo false)"
adb logcat -c
adb shell am start -W -n $id/.MainActivity >/dev/null; sleep 40
log relaunched "$(adb shell pidof $id >/dev/null && echo true || echo false)"
shot android-2-lock
pin=$(python3 -c "import json;print(json.load(open('$w/seed/seed.json'))['pin'])")
adb shell input text "$pin"; sleep 3; adb shell input keyevent 66; sleep 30
shot android-3-after-pin
adb logcat -d > "$out/logcat.txt"
adb shell am force-stop $id; sleep 2
npub=$(python3 -c "import json;print(json.load(open('$w/seed/seed.json'))['npub'])")
mkdir -p "$out/pulled/$npub"
for f in vector.db vector.db-wal vector.db-shm; do adb pull "/data/data/$id/$npub/$f" "$out/pulled/$npub/" >/dev/null 2>&1; done
adb pull /data/data/$id/active_account "$out/pulled/" >/dev/null 2>&1
python3 "$w/rehearsal/check_db.py" "$out/pulled" "$w/seed/seed.json" "$EXPECT_SCHEMA" android "$report"
for s in android-0-old-first android-1-old-with-profile android-2-lock android-3-after-pin; do
  echo "SCREEN-BEGIN $s"; base64 -w0 "$out/$s.png"; echo; echo "SCREEN-END"
done > "$out/screens.b64"
