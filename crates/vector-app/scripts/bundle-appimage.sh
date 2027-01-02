#!/usr/bin/env bash
# The Linux updater bundle. Vector itself runs on the system's libraries. A private WebKitGTK
# tree under usr/vector-webkit serves Mini Apps only where the system has none.
#   scripts/bundle-appimage.sh <dir holding vector-app and vector-app-miniapp> <out dir>
set -euo pipefail

bins=$(realpath "$1")
out=$(realpath -m "$2")
here=$(cd "$(dirname "$0")/.." && pwd)
repo=$(cd "$here/../.." && pwd)
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$here/Cargo.toml" | head -1)
prefix=Vector

case "$(uname -m)" in
  x86_64) arch=x86_64; name=amd64; multiarch=x86_64-linux-gnu ;;
  aarch64) arch=aarch64; name=aarch64; multiarch=aarch64-linux-gnu ;;
  *) echo "unsupported arch $(uname -m)"; exit 1 ;;
esac

tools="${TOOLS:-$out/.tools}"
mkdir -p "$tools" "$out"
fetch() { [ -s "$2" ] || curl -fsSL --retry 3 -o "$2" "$1"; chmod +x "$2"; }
# The static runtime mounts without libfuse2, which current distros no longer install.
case "$arch" in
  x86_64) runtime_sha=2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d ;;
  aarch64) runtime_sha=00cbdfcf917cc6c0ff6d3347d59e0ca1f7f45a6df1a428a0d6d8a78664d87444 ;;
esac
fetch "https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-$arch" "$tools/runtime-$arch"
echo "$runtime_sha  $tools/runtime-$arch" | sha256sum -c -
fetch "https://github.com/tauri-apps/binary-releases/releases/download/linuxdeploy/linuxdeploy-$arch.AppImage" "$tools/linuxdeploy-$arch.AppImage"
fetch "https://raw.githubusercontent.com/linuxdeploy/linuxdeploy-plugin-gtk/master/linuxdeploy-plugin-gtk.sh" "$tools/linuxdeploy-plugin-gtk.sh"
# Keeps AppImage desktop integration tools from taking linuxdeploy for an app.
dd if=/dev/zero bs=1 count=3 seek=8 conv=notrunc of="$tools/linuxdeploy-$arch.AppImage" 2>/dev/null

# A release must still start on glibc 2.34 (RHEL 9).
if [ -n "${CI:-}" ]; then
  floor=$(objdump -T "$bins/vector-app" | grep -oE 'GLIBC_[0-9.]+' | sed 's/GLIBC_//' | sort -uV | tail -1)
  [ "$(printf '%s\n2.34\n' "$floor" | sort -V | tail -1)" = 2.34 ] || { echo "vector-app needs glibc $floor"; exit 1; }
fi

app="$out/Vector.AppDir"
rm -rf "$app"
mkdir -p "$app/usr/bin" "$app/usr/share/applications" "$app/usr/share/icons/hicolor/256x256/apps"
install -m755 "$bins/vector-app" "$app/usr/bin/Vector"
install -m755 "$bins/vector-app-miniapp" "$app/usr/bin/"
install -m644 "$repo/crates/vector-app/shared/icons/128x128@2x.png" "$app/usr/share/icons/hicolor/256x256/apps/Vector.png"
cat > "$app/usr/share/applications/Vector.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=Vector
Comment=Private messaging
Exec=Vector %u
Icon=Vector
Categories=Network;InstantMessaging;
MimeType=x-scheme-handler/vector;
StartupWMClass=io.vectorapp
StartupNotify=true
DESKTOP
cp /usr/bin/xdg-open /usr/bin/xdg-mime "$app/usr/bin/"

# Deployed aside, so nothing in it sits on the path Vector loads libraries from.
web="$out/webkit.AppDir"
rm -rf "$web"
mkdir -p "$web/usr/bin" "$web/usr/share/applications" "$web/usr/share/icons/hicolor/256x256/apps"
install -m755 "$bins/vector-app-miniapp" "$web/usr/bin/"
# linuxdeploy wants the entry to name an executable in its own tree.
sed "s/^Exec=.*/Exec=vector-app-miniapp/" "$app/usr/share/applications/Vector.desktop" > "$web/usr/share/applications/Vector.desktop"
cp "$app/usr/share/icons/hicolor/256x256/apps/Vector.png" "$web/usr/share/icons/hicolor/256x256/apps/"

for f in WebKitNetworkProcess WebKitWebProcess injected-bundle/libwebkit2gtkinjectedbundle.so; do
  for d in "/usr/lib/$multiarch" /usr/lib64 /usr/lib /usr/libexec; do
    src="$d/webkit2gtk-4.1/$f"
    if [ -e "$src" ]; then
      mkdir -p "$web$(dirname "$src")"
      cp "$src" "$web$src"
    fi
  done
done

# WebKitGTK plays and decodes sound and video through these GStreamer plugins, and without them
# every page is silent.
gst="/usr/lib/$multiarch/gstreamer-1.0"
plugins=()
for p in coreelements typefindfunctions playback app gio \
  audioconvert audioresample audiofx volume interleave autodetect pulseaudio alsa \
  wavparse audioparsers id3demux mpg123 ogg vorbis opus flac isomp4 matroska \
  opusparse vpx videoconvert videoscale opengl debugutilsbad; do
  plugins+=(--library "$gst/libgst$p.so")
done

export PATH="$tools:$PATH" ARCH="$arch" APPIMAGE_EXTRACT_AND_RUN=1
# Loaded at run time, so linuxdeploy can't find the plugins or the TLS module by itself.
"$tools/linuxdeploy-$arch.AppImage" --appimage-extract-and-run --appdir "$web" \
  --executable "$web/usr/bin/vector-app-miniapp" \
  --library "/usr/lib/$multiarch/gio/modules/libgiognutls.so" "${plugins[@]}" --plugin gtk

# The system's graphics drivers load these, and need their own system's versions.
rm -f "$web"/usr/lib/libwayland-*.so* "$web"/usr/lib/libxkbcommon*.so*
mkdir -p "$web/usr/lib/gio-modules"
mv "$web/usr/lib/libgiognutls.so" "$web/usr/lib/gio-modules/"
mkdir -p "$web/usr/lib/gstreamer-1.0"
for p in "${plugins[@]}"; do
  [ "$p" = --library ] || mv "$web/usr/lib/${p##*/}" "$web/usr/lib/gstreamer-1.0/"
done
install -m755 "/usr/lib/$multiarch/gstreamer1.0/gstreamer-1.0/gst-plugin-scanner" "$web/usr/lib/gstreamer-1.0/"
# WebKitGTK names its helper processes by absolute path; this makes the path relative to
# the working directory, at the same length.
find "$web/usr/lib" -name 'libwebkit2gtk-4.1.so*' -type f \
  -exec sed -i "s|/usr/lib/$multiarch/webkit2gtk-4.1|././/lib/$multiarch/webkit2gtk-4.1|g" {} +
rm "$web/usr/bin/vector-app-miniapp"
mkdir -p "$app/usr/vector-webkit"
mv "$web/usr/lib" "$web/usr/share" "$app/usr/vector-webkit/"
rm -rf "$web"

cat > "$app/AppRun" <<'APPRUN'
#!/bin/sh
here="${APPDIR:-$(dirname "$(readlink -f "$0")")}"
export APPDIR="$here"
export PATH="$PATH:$here/usr/bin"
exec "$here/usr/bin/Vector" "$@"
APPRUN
chmod 755 "$app/AppRun"
cp "$app/usr/share/icons/hicolor/256x256/apps/Vector.png" "$app/Vector.png"
ln -sf Vector.png "$app/.DirIcon"
ln -sf usr/share/applications/Vector.desktop "$app/Vector.desktop"

image="$out/${prefix}_${version}_$name.AppImage"
rm -f "$image" "$out/Vector.squashfs"
mksquashfs "$app" "$out/Vector.squashfs" -comp zstd -Xcompression-level 19 -root-owned -noappend -quiet -no-progress
cat "$tools/runtime-$arch" "$out/Vector.squashfs" > "$image"
chmod 755 "$image"
rm -rf "$app" "$out/Vector.squashfs"
ls -l "$image"
