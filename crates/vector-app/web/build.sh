#!/usr/bin/env bash
# Vector Web on GPUI: the client for wasm32 with threads, bound into web/www/pkg.
# `web/build.sh [--release | --fastrel]`, then `node web/serve.mjs web/www`.
set -euo pipefail
cd "$(dirname "$0")/.."
profile=dev; dir=debug
if [[ "${1:-}" == "--release" ]]; then profile=release; dir=release; fi
if [[ "${1:-}" == "--fastrel" ]]; then profile=fastrel; dir=fastrel; fi
export CC_wasm32_unknown_unknown="${CC_wasm32_unknown_unknown:-clang}"
export AR_wasm32_unknown_unknown="${AR_wasm32_unknown_unknown:-llvm-ar}"
# Shared memory needs every C object built for it too (SQLite).
export CFLAGS_wasm32_unknown_unknown="${CFLAGS_wasm32_unknown_unknown:--matomics -mbulk-memory -mmutable-globals}"
cargo +nightly build -Zbuild-std=std,panic_abort --target wasm32-unknown-unknown \
    --no-default-features --profile "$profile" --bin vector-app-web
mkdir -p web/www/web web/www/icons
# The browser check, file store, manifest and icons are shared at the repo root.
cp ../../web/storage.js ../../web/preflight.js web/www/web/
cp web/pool.js web/push.js web/calls.js web/video.js web/whisper.js web/miniapps.js ../../web/calls-worklet.js shared/src/calls/ended.wav web/www/web/
mkdir -p web/www/web/whisper && cp -r ../../web/whisper/. web/www/web/whisper/
# Mini App origins' host page, service worker and bridge: shared at the repo root.
mkdir -p web/www/__vector && cp -r ../../web/xdc/. web/www/__vector/
mkdir -p web/www/sounds
cp shared/resources/sounds/notif-prelude.mp3 shared/resources/sounds/notif-techno.mp3 web/www/sounds/
# The same service worker at the same scope: it serves stored files and shows pushes, and an
# existing push subscription belongs to its registration.
cp ../../web/sw.js ../../web/bells.js web/www/
cp ../../web/meta/* web/www/
cp shared/ui/icons/vector_warning.svg web/www/icons/
# Transcription: a module of its own (web-whisper), always optimised, whatever the client's profile.
cargo +nightly build -Zbuild-std=std,panic_abort --target wasm32-unknown-unknown \
    --release --manifest-path web-whisper/Cargo.toml
wasm-bindgen --target web --no-typescript --out-name engine --out-dir web/www/web/whisper \
    web-whisper/target/wasm32-unknown-unknown/release/vector_whisper_web.wasm
web/languages.sh
web/dictionaries.sh
wasm-bindgen --target web --out-dir web/www/pkg "target/wasm32-unknown-unknown/$dir/vector-app-web.wasm"
ls -la web/www/pkg/*.wasm
