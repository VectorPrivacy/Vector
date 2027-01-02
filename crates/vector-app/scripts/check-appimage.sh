#!/usr/bin/env bash
# Opens a built AppImage on a current rolling distro, whose graphics stack is far newer than
# the build machine's: a bundled library that clashes with the system's shows up here.
#   scripts/check-appimage.sh <Vector.AppImage> [docker image]
set -euo pipefail

image=$(realpath "$1")
distro=${2:-archlinux:latest}

docker run --rm -v "$image:/Vector.AppImage:ro" "$distro" bash -c '
  set -e
  pacman -Syu --noconfirm --needed --disable-sandbox xorg-server-xvfb dbus mesa vulkan-swrast \
    vulkan-icd-loader libxkbcommon-x11 alsa-lib glib2 fontconfig fribidi harfbuzz >/tmp/pacman.log 2>&1 || { tail -20 /tmp/pacman.log; exit 1; }
  # The bundled WebKitGTK must find every part a page needs for its sound.
  cd /tmp && /Vector.AppImage --appimage-extract >/dev/null
  lib=/tmp/squashfs-root/usr/vector-webkit/lib
  LD_BIND_NOW=1 LD_LIBRARY_PATH=$lib GST_PLUGIN_SYSTEM_PATH_1_0=$lib/gstreamer-1.0 GST_REGISTRY_1_0=/tmp/gst.bin \
    /tmp/squashfs-root/usr/bin/vector-app-miniapp --probe || { echo "Mini Apps would be silent."; exit 1; }
  Xvfb :50 -screen 0 1280x800x24 >/tmp/xvfb.log 2>&1 &
  sleep 3
  rc=0
  DISPLAY=:50 RUST_LOG=info timeout 25 dbus-run-session -- /Vector.AppImage --appimage-extract-and-run >/tmp/app.log 2>&1 || rc=$?
  if [ "$rc" = 124 ] && grep -q "Selected GPU adapter" /tmp/app.log && ! grep -q panicked /tmp/app.log; then
    echo "The AppImage opens."
  else
    tail -40 /tmp/app.log
    echo "The AppImage did not open (exit $rc)."
    exit 1
  fi
'
