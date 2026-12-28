#!/usr/bin/env bash
# A single-file Flatpak of built binaries. Needs flatpak.
#   scripts/bundle-flatpak.sh <dir holding vector-app and vector-app-miniapp> <out dir>
set -euo pipefail

bins=$(realpath "$1")
out=$(realpath -m "$2")
here=$(cd "$(dirname "$0")/.." && pwd)
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$here/Cargo.toml" | head -1)
arch=$(uname -m)
# Previews and releases install as separate branches, so neither is moved onto the other.
branch=stable
[[ $version == *-* ]] && branch=beta

# Beside the out dir, never in it: a release signs and uploads whatever the out dir holds.
mkdir -p "$out"
work=$(mktemp -d "$out.work.XXXXXX")
trap 'rm -rf "$work"' EXIT
mkdir "$work/stage"
cp "$here/flatpak/io.vectorapp.Vector.yml" "$work/"
cp "$here/flatpak/io.vectorapp.Vector.desktop" "$here/flatpak/io.vectorapp.Vector.metainfo.xml" "$work/stage/"
cp "$here/shared/icons/128x128@2x.png" "$work/stage/icon.png"
install -m755 "$bins/vector-app" "$work/stage/Vector"
install -m755 "$bins/vector-app-miniapp" "$work/stage/"

flatpak --user remote-add --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
# Flathub's builder: a distro's can be too old to compose metadata against a current SDK.
flatpak --user install -y --noninteractive flathub org.flatpak.Builder
flatpak run --filesystem="$work" org.flatpak.Builder --user --install-deps-from=flathub --force-clean --disable-rofiles-fuse --state-dir="$work/state" \
  --default-branch="$branch" --repo="$work/repo" "$work/build" "$work/io.vectorapp.Vector.yml"
flatpak build-bundle --runtime-repo=https://dl.flathub.org/repo/flathub.flatpakrepo \
  "$work/repo" "$work/bundle.flatpak" io.vectorapp.Vector "$branch"
mv "$work/bundle.flatpak" "$out/Vector_${version}_${arch}.flatpak"
ls -l "$out"/*.flatpak
