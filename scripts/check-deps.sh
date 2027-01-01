#!/usr/bin/env bash
# Fails on a published vulnerability in any GPUI lockfile, or a newer FFmpeg point release.
# src-tauri is frozen, so its lockfile is not checked. cargo-audit does not see git dependencies.
set -euo pipefail
cd "$(dirname "$0")/.."

IGNORE=(
    # rsa: no patched stable release; arti only, and the Tor client never decrypts with it.
    --ignore RUSTSEC-2023-0071
    # crypto-bigint 0.5: recorded in lockfiles, never compiled.
    --ignore RUSTSEC-2026-0387
)

failed=0
for lock in crates/Cargo.lock crates/*/Cargo.lock; do
    echo "== $lock"
    cargo audit --file "$lock" "${IGNORE[@]}" || failed=1
done

pinned=$(sed -n 's/^FFMPEG_VERSION="\(.*\)"/\1/p' scripts/build-ffmpeg.sh)
series=$(echo "$pinned" | cut -d. -f1,2)
latest=$(curl -fsSL --retry 5 --retry-all-errors https://ffmpeg.org/releases/ |
    grep -o "ffmpeg-${series//./\\.}\(\.[0-9]*\)\?\.tar\.xz\"" |
    sed 's/^ffmpeg-//; s/\.tar\.xz"$//' | sort -V | tail -1)
echo "== FFmpeg $pinned, latest $series release $latest"
if [ "$pinned" != "$latest" ]; then
    echo "scripts/build-ffmpeg.sh is behind: update FFMPEG_VERSION and FFMPEG_SHA256" >&2
    failed=1
fi
exit $failed
