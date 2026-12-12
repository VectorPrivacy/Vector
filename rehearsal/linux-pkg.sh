#!/usr/bin/env bash
# Inside a clean distro container: install Vector 0.5.2's package with the distro's own resolver,
# then upgrade it exactly as the 0.5.2 updater does (`dpkg -i` / `rpm -U`, no dependency
# resolution), then open the 0.5.2 profile in the result.
#   linux-pkg.sh <deb|rpm> <work dir holding old/ new/ seed/ rehearsal/>
set -u
kind=$1 w=$2
out="$w/out/$kind"; report="$w/out/report.jsonl"
mkdir -p "$out"
log() { echo "{\"label\":\"$kind\",\"step\":\"$1\",\"ok\":$2,\"detail\":\"${3:-}\"}" | tee -a "$report"; }

if [ "$kind" = deb ]; then
  export DEBIAN_FRONTEND=noninteractive
  apt-get update -qq
  apt-get install -y -qq "$w"/old/Vector_0.5.2_amd64.deb >"$out/old-install.log" 2>&1
  log old-installed "$([ "$(dpkg-query -W -f='${Version}' vector)" = 0.5.2 ] && echo true || echo false)" "$(dpkg-query -W -f='${Version}' vector)"
  new=$(ls "$w"/new/*.deb)
  dpkg -i "$new" >"$out/upgrade.log" 2>&1; rc=$?
  log upgrade-dpkg-i "$([ $rc = 0 ] && echo true || echo false)" "rc=$rc $(grep -i 'depends on\|not installed' "$out/upgrade.log" | tr '\n"' ' ' | head -c 400)"
  if [ $rc != 0 ]; then apt-get install -f -y -qq >>"$out/upgrade.log" 2>&1; fi
  ver=$(dpkg-query -W -f='${Version} ${Status}' vector)
  log new-version "$([ "$ver" = '0.6.0 install ok installed' ] && echo true || echo false)" "$ver"
  log one-package "$([ "$(dpkg -l | grep -ci ' vector ')" = 1 ] && echo true || echo false)" "$(dpkg -S /usr/bin/Vector 2>&1)"
  apt-get install -y -qq xvfb dbus dbus-x11 mesa-vulkan-drivers python3 imagemagick procps >/dev/null 2>&1
else
  dnf -y -q install "$w"/old/Vector-0.5.2-1.x86_64.rpm >"$out/old-install.log" 2>&1
  log old-installed "$([ "$(rpm -q --qf '%{VERSION}' vector)" = 0.5.2 ] && echo true || echo false)" "$(rpm -q vector)"
  new=$(ls "$w"/new/*.rpm)
  rpm -U "$new" >"$out/upgrade.log" 2>&1; rc=$?
  log upgrade-rpm-U "$([ $rc = 0 ] && echo true || echo false)" "rc=$rc $(tr '\n"' ' ' <"$out/upgrade.log" | head -c 400)"
  if [ $rc != 0 ]; then dnf -y -q install "$new" >>"$out/upgrade.log" 2>&1; fi
  log new-version "$([ "$(rpm -q vector)" = vector-0.6.0-1.x86_64 ] && echo true || echo false)" "$(rpm -q vector | tr '\n' ' ')"
  log one-package "$([ "$(rpm -q vector | wc -l)" = 1 ] && echo true || echo false)" "$(rpm -qf /usr/bin/Vector 2>&1)"
  dnf -y -q install xorg-x11-server-Xvfb dbus-daemon dbus-x11 mesa-vulkan-drivers python3 ImageMagick procps-ng >/dev/null 2>&1
fi
missing=$(ldd /usr/lib/Vector/Vector 2>&1 | grep 'not found' | tr '\n' ' ')
log libraries "$([ -z "$missing" ] && echo true || echo false)" "$missing"
log old-files-gone "$([ ! -e /usr/lib/Vector/resources ] && echo true || echo false)" "$(ls /usr/lib/Vector | tr '\n' ' ')"

data=/root/.local/share/io.vectorapp
mkdir -p "$data" && cp -a "$w"/seed/data/. "$data"/
Xvfb :99 -screen 0 1280x800x24 >/dev/null 2>&1 &
sleep 2
export DISPLAY=:99 TMPDIR=/tmp
eval "$(dbus-launch --sh-syntax)"
# What the updater's relaunch execs: the installed binary's own path.
/usr/bin/Vector >"$out/app.log" 2>&1 &
sleep 15
log relaunched "$(pgrep -f /usr/lib/Vector/Vector >/dev/null && echo true || echo false)"
bash "$w/rehearsal/drive.sh" "$kind" "$out" "$w/seed/seed.json" "$report" /usr/bin/Vector
pkill -f /usr/lib/Vector/Vector; sleep 3
python3 "$w/rehearsal/check_db.py" "$data" "$w/seed/seed.json" "$EXPECT_SCHEMA" "$kind" "$report"
