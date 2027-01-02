#!/usr/bin/env bash
# Adds built .flatpak bundles to a signed repository that any static web host can serve, so an
# installed copy updates itself with the rest of the system's Flatpaks. Needs flatpak, ostree and gpg.
#   scripts/flatpak-repo.sh <repo dir> <public url of that dir> <gpg key id> <bundle>...
# A bundle lands on the branch it was built for: stable or beta. A stable one moves beta on too, so
# preview users ride onto the release. Keep the repo dir between releases: without its history an
# update downloads everything.
set -euo pipefail

[ $# -ge 4 ] || { sed -n 2,7p "$0" >&2; exit 2; }
repo=$1 url=${2%/} key=$3
shift 3

[ -d "$repo/objects" ] || ostree init --repo="$repo" --mode=archive-z2
stables() {
  for ref in $(ostree refs --repo="$repo"); do
    if [[ $ref == app/io.vectorapp.Vector/*/stable ]]; then
      echo "$ref $(ostree rev-parse --repo="$repo" "$ref")"
    fi
  done
}
before=$(stables)
for bundle in "$@"; do
  flatpak build-import-bundle --gpg-sign="$key" "$repo" "$bundle"
done
# Only a release that arrived now: an older one must not undo a later preview.
while read -r ref commit; do
  [ -n "$ref" ] || continue
  grep -qxF "$ref $commit" <<<"$before" && continue
  flatpak build-commit-from --gpg-sign="$key" --src-ref="$ref" "$repo" "${ref%/stable}/beta"
done <<<"$(stables)"
refs=$(ostree refs --repo="$repo")
default=beta
grep -q '/stable$' <<<"$refs" && default=stable
flatpak build-update-repo --gpg-sign="$key" --generate-static-deltas --prune --prune-depth=3 \
  --title=Vector --default-branch="$default" "$repo"

gpgkey=$(gpg --export "$key" | base64 -w0)
ref_file() {
  cat >"$repo/$1.flatpakref" <<REF
[Flatpak Ref]
Name=io.vectorapp.Vector
Branch=$2
Title=$3
Url=$url
GPGKey=$gpgkey
IsRuntime=false
SuggestRemoteName=vector
RuntimeRepo=https://dl.flathub.org/repo/flathub.flatpakrepo
REF
  echo "Install with: flatpak install --from $url/$1.flatpakref"
}
if grep -q '/stable$' <<<"$refs"; then ref_file vector stable Vector; fi
if grep -q '/beta$' <<<"$refs"; then ref_file vector-beta beta "Vector (preview builds)"; fi
