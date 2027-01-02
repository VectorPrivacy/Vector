# Vector Web

Vector in a browser tab: the GPUI client compiled to WebAssembly (threads), with vector-core in a
dedicated worker.

```bash
crates/vector-app/web/build.sh [--release]   # wasm client → crates/vector-app/web/www
npm run web:serve                            # http://localhost:8790
```

Needs nightly Rust with `rust-src`, the `wasm32-unknown-unknown` target and `wasm-bindgen-cli`.

## How it fits together

- **`crates/vector-app/web/`**: the client's page, its workers (pool, calls, video, Whisper, Mini
  Apps, push) and the build script.
- **`web/storage.js`**: where the worker keeps things. OPFS where the browser allows it (SQLite
  through the `opfs-sahpool` VFS, files as plain OPFS files); IndexedDB in a private window, kept
  until the browser closes; memory where neither works (Tor Browser), gone on reload. Private
  storage skips the PIN, and memory allows one account, since switching reloads the page.
- **`web/sw.js`**: serves those files at `/vfs/<path>` (with Range) and shows pushes. **`web/bells.js`** reads
  Communities' (`node --test scripts/test-web-bells.mjs`).
- **`web/preflight.js`**: the browser check run before the client loads.
- **`web/xdc/`**: the Mini App origins' host page, service worker and bridge.
- **`web/whisper/`**: the transcription workers and the model downloader. The engine they run is
  `crates/vector-app/web-whisper`, which the client's build script compiles in beside them.
- **`web/meta/`**: manifest and icons.

Hosting needs cross-origin isolation (COOP/COEP) for shared memory; `crates/vector-app/web/serve.mjs`
shows the headers.
