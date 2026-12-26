#!/bin/sh
# Installs a debug APK on the running emulator, opens it, and keeps what it showed and logged,
# in the job's log as well as the artifact.
# Usage: scripts/emulator-smoke.sh <apk> <out-dir>
set -eu
apk="$1"
out="$2"
app=io.vectorapp.dev
mkdir -p "$out"
adb install -r "$apk"
# Granted up front, so the permission prompt doesn't cover the screen being checked.
adb shell pm grant "$app" android.permission.POST_NOTIFICATIONS || true
adb logcat -c
adb shell am start -W -n "$app/io.vectorapp.MainActivity"
sleep 45
adb exec-out screencap -p > "$out/screen.png"
pid=$(adb shell pidof "$app" || true)
echo "pid: ${pid:-not running}"
adb shell dumpsys meminfo "$app" > "$out/meminfo.txt" || true
grep -E "TOTAL PSS|TOTAL RSS|Native Heap|Graphics" "$out/meminfo.txt" || true
echo "notification channels:"
adb shell dumpsys notification | grep -oE "vector_(service|messages_v2)" | sort -u || true
adb logcat -d > "$out/logcat.txt"
echo "::group::app log"
if [ -n "$pid" ]; then adb logcat -d --pid="$pid"; else tail -400 "$out/logcat.txt"; fi
adb logcat -d -b crash || true
echo "::endgroup::"
echo "::group::test log file"
adb shell 'ls -la /sdcard/Download/Vector/ /sdcard/Android/media/io.vectorapp.dev/ 2>/dev/null; for f in /sdcard/Download/Vector/vector-debug-*.log; do echo "== $f"; head -40 "$f"; done 2>/dev/null' || true
echo "::endgroup::"
# A tap where the login screen's first button sits, to see touches arrive.
size=$(adb shell wm size | sed 's/.*: //' | tr -d '\r')
adb shell input tap $((${size%x*} / 2)) $((${size#*x} * 36 / 100))
sleep 8
adb exec-out screencap -p > "$out/after-tap.png"
# Back to the start, then Login and some typing, to see the keyboard's text reach the field.
adb shell input keyevent 4
sleep 3
adb shell input tap $((${size%x*} / 2)) $((${size#*x} * 47 / 100))
sleep 5
adb shell input text "nsec1typed"
sleep 4
adb exec-out screencap -p > "$out/typed.png"
for shot in screen after-tap typed; do
  echo "::group::$shot.png"
  echo "SCREEN-BEGIN $shot"
  base64 -w0 "$out/$shot.png"
  echo
  echo "SCREEN-END"
  echo "::endgroup::"
done
# Text shared in from another app reaches the running client without a crash.
echo "::group::share sheet"
adb shell am start -W -a android.intent.action.SEND -t text/plain --es android.intent.extra.TEXT "shared-text" -n "$app/io.vectorapp.MainActivity" || true
sleep 3
echo "pid after share: $(adb shell pidof "$app" || echo none)"
adb logcat -d -b crash || true
echo "::endgroup::"
# A Mini App opened alone, as the launch extra asks in a test build: its page reports through
# console errors, which the host logs, that the bridge, saves and window.vector answered.
echo "::group::mini app"
python3 - "$out/smoke.xdc" <<'PY'
import sys, zipfile
page = """<!doctype html><meta name=viewport content="width=device-width"><body style="background:#123;color:#fff;font:24px sans-serif">
<h1 id=h>XDC smoke</h1><script src="webxdc.js"></script><script>
function say(m){console.error('XDC-SMOKE '+m);document.getElementById('h').textContent=m}
say('bridge '+typeof window.webxdc+' vector '+typeof window.vector+' origin '+location.origin);
webxdc.setUpdateListener(function(u){say('update '+JSON.stringify(u.payload)+' serial '+u.serial)},0)
 .then(function(){return webxdc.sendUpdate({payload:{n:1}},'smoke')})
 .catch(function(e){say('error '+e)});
fetch('https://example.com/').then(function(){say('network open')},function(){say('network refused')});
</script>"""
with zipfile.ZipFile(sys.argv[1], 'w') as z:
    z.writestr('manifest.toml', 'name = "Smoke"\n')
    z.writestr('index.html', page)
PY
adb push "$out/smoke.xdc" /data/local/tmp/smoke.xdc
adb shell "cat /data/local/tmp/smoke.xdc | run-as $app sh -c 'cat > cache/smoke.xdc'" || true
adb logcat -c
adb shell am start -W -n "$app/io.vectorapp.MainActivity" --es io.vectorapp.XDC "/data/user/0/$app/cache/smoke.xdc" || true
sleep 15
adb exec-out screencap -p > "$out/miniapp.png" || true
adb logcat -d | grep -E "XDC-SMOKE|xdc launch|MiniApp|webxdc" | tail -40 || true
# Vector rests while the page covers it, and is back whole when the page goes.
adb shell input keyevent 4
sleep 3
adb exec-out screencap -p > "$out/miniapp-closed.png" || true
# "Sign in with Another Device" opens the next page.
adb shell input tap $((${size%x*} / 2)) $((${size#*x} * 45 / 100))
sleep 3
adb exec-out screencap -p > "$out/miniapp-closed-tap.png" || true
adb logcat -d | grep -E "covered for" || echo "Vector never rested"
adb logcat -d | grep -E "XDC-SMOKE|WEBXDC" | tail -5 || true
echo "pid after mini app: $(adb shell pidof "$app" || echo none)"
adb logcat -d -b crash || true
echo "::endgroup::"
for shot in miniapp miniapp-closed miniapp-closed-tap; do
  echo "::group::$shot.png"
  echo "SCREEN-BEGIN $shot"
  base64 -w0 "$out/$shot.png" || true
  echo
  echo "SCREEN-END"
  echo "::endgroup::"
done
# A restart with the background on: the service comes up with no window and the process stays.
echo "::group::service after a restart"
adb shell am force-stop "$app"
adb shell run-as "$app" sh -c "'mkdir -p shared_prefs && echo \"<map><boolean name=\\\"background_service_enabled\\\" value=\\\"true\\\" /></map>\" > shared_prefs/vector_prefs.xml'" || true
adb logcat -c
if adb root >/dev/null 2>&1; then
  adb wait-for-device
  adb shell run-as "$app" cat shared_prefs/vector_prefs.xml || true
  # 0x20 includes stopped packages: the force-stop leaves the app stopped, which a real boot does not.
  adb shell am broadcast -f 0x20 -a android.intent.action.BOOT_COMPLETED -p "$app" || true
  sleep 15
  echo "pid after boot: $(adb shell pidof "$app" || echo none)"
  adb shell dumpsys activity services "$app" | grep -E "ServiceRecord|isForeground" || echo "no service"
  adb logcat -d -b crash || true
  adb logcat -d | grep -E "standby|UnsatisfiedLink|FATAL" || true
  adb unroot >/dev/null 2>&1 || true
else
  echo "no root on this image: skipped"
fi
echo "::endgroup::"
# Settings' performance benchmark, as the launch extra starts it in a test build, on the
# fixtures: the report it logs is the one its Share button sends.
echo "::group::benchmark"
adb shell am force-stop "$app"
adb shell setprop debug.vector.fixtures 1 || true
adb logcat -c
adb shell am start -W -n "$app/io.vectorapp.MainActivity" --ez io.vectorapp.BENCH true || true
# Up, five seconds to settle, then about a minute of driving.
for _ in $(seq 1 36); do
  sleep 5
  adb logcat -d | grep -q "perf report: since launch" && break
done
adb exec-out screencap -p > "$out/bench.png" || true
adb logcat -d > "$out/bench-logcat.txt" || true
grep "perf report:" "$out/bench-logcat.txt" | sed 's/.*perf report: //' || echo "no report"
echo "pid after benchmark: $(adb shell pidof "$app" || echo none)"
adb logcat -d -b crash || true
adb shell setprop debug.vector.fixtures 0 || true
echo "::endgroup::"
echo "::group::bench.png"
echo "SCREEN-BEGIN bench"
base64 -w0 "$out/bench.png" || true
echo
echo "SCREEN-END"
echo "::endgroup::"
echo "::group::inline players"
"$(dirname "$0")/inline-smoke.sh" "$out/inline" || true
echo "::endgroup::"
for shot in "$out"/inline/*.png; do
  [ -f "$shot" ] || continue
  echo "::group::$(basename "$shot")"
  echo "SCREEN-BEGIN inline-$(basename "$shot" .png)"
  base64 -w0 "$shot"
  echo
  echo "SCREEN-END"
  echo "::endgroup::"
done
[ -n "$pid" ]
