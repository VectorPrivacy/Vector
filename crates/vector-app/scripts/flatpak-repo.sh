#!/usr/bin/env bash
# Adds built .flatpak bundles to a signed repository that any static web host can serve, so an
# installed copy updates itself with the rest of the system's Flatpaks. Needs flatpak, ostree and gpg.
#   scripts/flatpak-repo.sh <repo dir> <public url of that dir> <gpg key id> <bundle>...
# Keep the repo dir between releases: without its history an update downloads everything.
set -euo pipefail

[ $# -ge 4 ] || { sed -n 2,5p "$0" >&2; exit 2; }
repo=$1 url=${2%/} key=$3
shift 3

[ -d "$repo/objects" ] || ostree init --repo="$repo" --mode=archive-z2
for bundle in "$@"; do
  flatpak build-import-bundle --gpg-sign="$key" "$repo" "$bundle"
done
flatpak build-update-repo --gpg-sign="$key" --generate-static-deltas --prune --prune-depth=3 \
  --title=Vector --default-branch=master "$repo"

cat >"$repo/vector.flatpakref" <<REF
[Flatpak Ref]
Name=io.vectorapp.Vector
Branch=master
Title=Vector
Url=$url
GPGKey=$(gpg --export "$key" | base64 -w0)
IsRuntime=false
SuggestRemoteName=vector
RuntimeRepo=https://dl.flathub.org/repo/flathub.flatpakrepo
REF
echo "Install with: flatpak install --from $url/vector.flatpakref"
