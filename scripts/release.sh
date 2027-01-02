#!/usr/bin/env bash
# Writes a release commit's version bump: scripts/release.sh 0.6.0 (stable) or 0.6.1-1 (preview).
# Then: git commit -am "release: v<version>" && git push origin HEAD:release (docs/releasing.md).
set -euo pipefail
cd "$(dirname "$0")/.."

version="${1:-}"
if ! [[ "$version" =~ ^([0-9]+)\.([0-9]+)\.([0-9]+)(-([1-9]|[1-8][0-9]|9[0-8]))?$ ]]; then
    echo "usage: $0 <major.minor.patch[-N]>, N a preview number from 1 to 98" >&2
    exit 2
fi
major=${BASH_REMATCH[1]} minor=${BASH_REMATCH[2]} patch=${BASH_REMATCH[3]} preview=${BASH_REMATCH[5]}
# Mirrors versionCode() in crates/vector-app/android/app/build.gradle.kts.
code=$(( (10#$major * 10000 + 10#$minor * 100 + 10#$patch) * 100 + ${preview:-99} ))

manifest=crates/vector-app/Cargo.toml
lock=crates/vector-app/Cargo.lock
mirror=crates/vector-app/android/app/version.properties
changelog=fastlane/metadata/android/en-US/changelogs/$code.txt

current=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$manifest" | head -n1)
[ -n "$current" ] || { echo "no version line in $manifest" >&2; exit 1; }

if [ -z "$preview" ]; then
    # F-Droid and IzzyOnDroid show it as the what's-new: plain ASCII, 500 bytes at most.
    [ -f "$changelog" ] || { echo "a stable release needs $changelog" >&2; exit 1; }
    LC_ALL=C grep -q '[^ -~]' <(tr -d '\n' < "$changelog") && { echo "$changelog is not plain ASCII" >&2; exit 1; }
    [ "$(wc -c < "$changelog")" -le 500 ] || { echo "$changelog is over 500 bytes" >&2; exit 1; }
fi

awk -v v="$version" '!done && /^version = "/ { $0 = "version = \"" v "\""; done = 1 } { print }' "$manifest" > "$manifest.tmp"
mv "$manifest.tmp" "$manifest"
awk -v v="$version" '
    /^name = "vector-app"$/ { hit = 1; print; next }
    hit && /^version = "/ { $0 = "version = \"" v "\""; hit = 0 }
    { print }' "$lock" > "$lock.tmp"
mv "$lock.tmp" "$lock"
printf 'versionName=%s\nversionCode=%s\n' "$version" "$code" > "$mirror"

grep -q "^version = \"$version\"$" "$manifest"
grep -A1 '^name = "vector-app"$' "$lock" | grep -q "^version = \"$version\"$" \
    || { echo "$lock has no vector-app entry to bump" >&2; exit 1; }

echo "vector-app $current -> $version (Android versionCode $code)"
git status --short -- "$manifest" "$lock" "$mirror" "$changelog"
