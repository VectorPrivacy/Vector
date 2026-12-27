#!/usr/bin/env bash
# A single-file Flatpak of built binaries. Needs flatpak.
#   scripts/bundle-flatpak.sh <dir holding vector-app and vector-app-miniapp> <out dir>
set -euo pipefail

bins=$(realpath "$1")
out=$(realpath -m "$2")
here=$(cd "$(dirname "$0")/.." && pwd)
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$here/Cargo.toml" | head -1)
arch=$(uname -m)

work="$out/flatpak"
rm -rf "$work"
mkdir -p "$work/stage" "$out"
cp "$here/flatpak/io.vectorapp.Vector.yml" "$work/"
cp "$here/flatpak/io.vectorapp.Vector.desktop" "$here/flatpak/io.vectorapp.Vector.metainfo.xml" "$work/stage/"
cp "$here/shared/icons/128x128@2x.png" "$work/stage/icon.png"
install -m755 "$bins/vector-app" "$work/stage/Vector"
install -m755 "$bins/vector-app-miniapp" "$work/stage/"

flatpak --user remote-add --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
# Flathub's builder: a distro's can be too old to compose metadata against a current SDK.
flatpak --user install -y --noninteractive flathub org.flatpak.Builder
flatpak run --filesystem="$work" org.flatpak.Builder --user --install-deps-from=flathub --force-clean --disable-rofiles-fuse --state-dir="$work/state" \
  --repo="$work/repo" "$work/build" "$work/io.vectorapp.Vector.yml"
flatpak build-bundle --runtime-repo=https://dl.flathub.org/repo/flathub.flatpakrepo \
  "$work/repo" "$out/Vector_${version}_${arch}.flatpak" io.vectorapp.Vector
rm -rf "$work"
ls -l "$out"/*.flatpak
