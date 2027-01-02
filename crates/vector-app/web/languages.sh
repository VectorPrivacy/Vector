#!/usr/bin/env bash
# The signed language packs, copied into web/www/languages so the app loads them from its own
# host. The app checks the signature and each pack's hash itself. Never fails a build: without
# them the app downloads from the usual places.
set -uo pipefail
cd "$(dirname "$0")"
base="${VECTOR_LANGUAGES_URL:-https://github.com/VectorPrivacy/Vector/releases/download/languages}"
out=www/languages
mkdir -p "${out:?}"

warn() { echo "warning: $1; Vector Web will download languages from the internet instead" >&2; exit 0; }
get() { curl -fsSL --retry 3 -o "$2" "$1"; }
sha256() { if command -v sha256sum >/dev/null; then sha256sum "$1"; else shasum -a 256 "$1"; fi | cut -d' ' -f1; }

get "$base/index.json" "$out/index.json.part" || warn "the language list couldn't be fetched"
# The index is JSON events whose content is JSON again, hence the escaped quotes.
hashes=$(grep -oE 'sha256\\":\\"[0-9a-f]{64}' "$out/index.json.part" | grep -oE '[0-9a-f]{64}$' | sort -u)
[[ -n "$hashes" ]] || warn "the language list names no packs"
for h in $hashes; do
    pack="$out/$h.vpack"
    [[ -f "$pack" && "$(sha256 "$pack")" == "$h" ]] && continue
    { get "$base/$h.vpack" "$pack.part" && [[ "$(sha256 "$pack.part")" == "$h" ]] && mv "$pack.part" "$pack"; } \
        || warn "a language pack couldn't be fetched"
done
# Last, so the list never names a pack that isn't there.
mv "$out/index.json.part" "$out/index.json"
# Packs a newer list no longer names.
for pack in "${out:?}"/*.vpack; do
    grep -q "$(basename "$pack" .vpack)" <<<"$hashes" || rm -f -- "${pack:?}"
done
echo "$(ls "$out"/*.vpack | wc -l) language packs in web/$out"
