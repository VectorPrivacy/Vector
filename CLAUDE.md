# Vector

Private messaging app on the Nostr protocol, drawn natively with GPUI over `vector-core` (Rust). One client on desktop (macOS, Windows, Linux), Android and the web (`crates/vector-app`).

## Comment style — read before writing any code

Comments state the WHY of a non-obvious choice, in one or two lines max. They do NOT narrate the bug that led to the fix, the debugging session, the user's flow that surfaced it, audit/reviewer references, or which discovery sparked the change.

**Anti-patterns (do not write these):**
- "Sending a reply IS the read confirmation. updateChat's auto-mark is gated on focus, which can miss in race scenarios → user comes back to type a reply → auto-mark missed the receive. This catches the case where..."
- "(Reviewer ref: B1, B7.)"
- "Previously this pulled MY_SECRET_KEY.to_keys() directly — fine for local users, but for bunker accounts..."
- "Originally defined later alongside X; that came after Y so the catch saw `undefined`..."
- "Earlier versions did Z and ended up logging users in as device key..."
- Quoting test names, dates, or which testing pass surfaced the issue.

**Good patterns:**
- "Mark on own-send: updateChat's auto-mark is focus-gated."
- "GuardedKey vault — secret materialises in plaintext only for microseconds per op."
- "Multi-relay by design — single-relay connect URIs are a centralisation trap."

When in doubt: would this comment make sense to someone reading the code two years from now with no project context? If it requires knowing about a specific debugging episode, cut it. **Default to no comment.**

## Build & Run

```bash
cd crates/vector-app
cargo run                         # dev build (fixture data: --open <npub>, --size 385x650)
cargo build --profile fastrel     # optimised, no LTO: the daily-driver build
cargo build --release             # fat LTO, one codegen unit: what ships
../../scripts/pgo/setup.sh DIR TRIPLE  # what CI's desktop releases add: compiled by a recording of Vector in use (README)
web/build.sh [--release]          # Vector Web: wasm client into web/www (serve: npm run web:serve)
scripts/bundle-*.sh               # macOS .app/DMG, AppImage, deb/rpm (CI runs these)
android/scripts/*.sh              # emulator and inline-player smokes; `./gradlew :app:assembleRelease` in android/
scripts/fdroid-build.sh           # F-Droid flavour: source-only, unsigned, no in-app updater (docs/fdroid/)
```

`crates/vector-app/README.md` has the Linux packages, features and layout. `shared/` holds the
sources the client compiles in by path (`#[path]`): audio, calls, Mini Apps, notifications, SIMD
image code and the Android JNI layer, plus its icons, sounds, themes and emoji data.

Video compression (`video` feature): `scripts/build-ffmpeg.sh [rust-target]` builds a selective
static FFmpeg into `native-deps/ffmpeg/<target>/`; set `FFMPEG_DIR` to it and build with
`--features video-static`. macOS (VideoToolbox) and Windows (Media Foundation; MSYS2 + clang-cl, see
the script) releases build it. Linux's too: it codes calls and overlay recordings on the graphics card
(VA-API, NVENC), never compresses attachments, and needs `libva-dev` to build (loaded at runtime).

Call video prefers the machine's own codecs (`src/callvideo/hw/`, `calls::h264::Hardware`): their first
pictures are checked against OpenH264's, which takes over if anything fails. `VECTOR_HW_VIDEO=0` forces
OpenH264; `crates/vector-app/hwcheck` measures a machine's codecs without the app.

Vector Core test suite: `cd crates && cargo nextest run -p vector-core` (~17s), plus
`cargo test -p vector-core --doc` for the doc tests nextest skips. nextest gives each test its own
process (`cargo install --locked cargo-nextest`); plain `cargo test` still works but is ~6x slower, as
most tests queue on one process-wide lock (`DB_TEST_GUARD`).

Tests assert correctness and nothing else; timings live in `cargo bench`, built optimised behind each
crate's `bench` feature: `cd crates && cargo bench -p vector-core --features bench [-- <name> | --list]`
(`benches/core`), and `crates/vector-app/benches` (`cargo bench --features bench --bench pictures|sends`).

## Architecture

### Vector Core (`crates/vector-core/`) — Single Source of Truth

All business logic lives here, fully decoupled from any UI. Any client (GUI, CLI, SDK, bot) imports this crate.

- **`macros.rs`** — log_info!, log_debug!, log_trace!, log_warn! (#[macro_export])
- **`types.rs`** — Message, Attachment, Reaction, EditEntry, ImageMetadata, SiteMetadata
- **`profile/`** — Profile, ProfileFlags, SlimProfile (Box<str> optimized, u16 interner handles)
  - **`profile/sync.rs`** — ProfileSyncHandler trait, SyncPriority queue, load_profile, update_profile, update_status, block/unblock, nickname, background processor
- **`chat.rs`** — Chat, ChatType, ChatMetadata, SerializableChat
- **`compact.rs`** — CompactMessage (u64 ms timestamps), CompactMessageVec, NpubInterner, TinyVec, bitflags
- **`state.rs`** — ChatState, all globals (NOSTR_CLIENT, MY_SECRET_KEY, STATE, etc.), WrapperIdCache, processing gate
- **`crypto/`** — GuardedKey vault, GuardedSigner, Argon2id, AES-GCM, ChaCha20, decrypt_data, extension_from_mime, sanitize_filename, resolve_unique_filename, format_bytes, mime_from_magic_bytes, mime_from_extension (full MIME map)
- **`db/`** — SQLite schema, atomic migrations, downgrade guard, connection pools, RAII guards, settings KV
- **`simd/`** — SIMD hex and base64 codecs and image kernels (NEON ARM64, SSE2/AVX2 x86_64, scalar fallback)
- **`rumor.rs`** — process_rumor() inbound message parser, RumorEvent, `RumorProcessingResult` variants
- **`event_json.rs`** — `event()` / `unsigned()`: events and rumors from JSON via nostr-parse, rust-nostr's reader for what it refuses. Read events through these, not `from_json`
- **`stored_event.rs`** — StoredEvent, StoredEventBuilder, event_kind constants
- **`sending.rs`** — SendCallback trait, SendConfig, send_dm/send_file_dm/send_rumor_dm, retry_send_gift_wrap
- **`blossom.rs`** — File upload with progress tracking, retry, server failover
- **`blossom_mirrors.rs`** — backup copies made behind a send, which names them before they exist; what is owed is kept (sealed) so a later run finishes it. A send never waits on a mirror
- **`signer.rs`** — `ActiveSigner` (local key, `nip46.rs` remote signer, `nip55.rs` Android signer app, `nip07.rs` extension). Every kind an account signs goes in `SIGNED_KINDS`, which pairing asks the signer for: one that is missing prompts each time or fails in the background. Automatic extras (typing, presence, pictures) go through `signer::unprompted`, so they never raise a prompt
- **`parked.rs`** — gift wraps the signer couldn't open (away, slow, declined): kept and retried, never dropped. Check `SignerError::undecided()` before giving up on anything it was asked
- **`inbox_relays.rs`** — NIP-17 kind 10050 relay resolution, stampede-protected cache, gift-wrap sending
- **`net.rs`** — SSRF protection, build_http_client
- **`community/`** — Communities on Concord v2 (`v2/`), plus ids, epochs, roles, moderation, forums and transport (`docs/concord/`)
- **`components/`** — bot Components: embeds, buttons, selects and modals in one `vc` tag, answered through private interactions
- **`bot_interface.rs`** — bot manifests and slash commands (`nip-bot-commands.md`)
- **`polls.rs`** — NIP-88 polls inside a Channel's sealed stream
- **`presence/`** — Online, Playing, Listening and In voice, sealed to the audiences the user grants (`docs/presence.md`)
- **`news.rs`** — what a listening client (`listen_with`, `CatchUp::Inline`) is told: everything sent since it began listening, once, whichever path carried it. Catch-ups and replays deliver through `news::listener()`; a UI client has none
- **`stats.rs`** — CacheStats, DeepSize trait for memory benchmarking (debug builds)
- **`traits.rs`** — EventEmitter trait (abstracts UI notification), ProgressReporter
- **`rt.rs`** — spawn and timers: tokio natively, the browser event loop on wasm32
- **`calls/`** — the `vector-calls` crate (wire format, jitter buffer, rate ladder) re-exported; with the `calls` feature, the call session, video track and audio settings, over a `CallPlatform` trait each client implements (endpoint, audio engine, video link)
  - **`spatial`** / **`effects`** (in `vector-calls`) — voices placed in a space: a `Scene` of positions and per-voice
    effect chains (orderable building blocks given as numbers, no presets; clamped, budgeted, loudness-capped) decides how
    each sounds and who is near enough to be sent anything; `voice::set_scene_in` places a call's members
  - **`calls/voice.rs`** + **`voice/video.rs`** — voice Channel calls (CORD-07 §8): a full iroh mesh per join, presence-bound dialling, moderator directives, and cameras/screens fanned out to whoever watches each; each client supplies a `VoiceMedia` engine (desktop and Android `crates/vector-app/shared/src/calls/voice.rs`, web `crates/vector-app/web/calls.js`). Never hold `links` and `watchers` at once
  - **`calls/party.rs`** — a Mini App's voice party (`window.vector.voice`, `crates/vector-app/src/miniapp/voice.rs`): a voice mesh among a shared game's players, addresses riding its realtime adverts (`party_ads`); strangers in public games go by relay and start muted. A game only places voices (`party/stage.rs`) and never touches the audio. A party runs beside a 1:1 call or a Voice Channel, each with its own mute; every call takes the one microphone through `shared/src/calls/capture.rs` and sounds through the one mixer

**`crates/vector-media`** — headless voice for bots and servers: an Opus engine behind core's `VoiceMedia`,
installed as the process's `CallPlatform`. The SDK's `voice` feature builds on it.

`crates/vector-app` consumes vector-core via a path dependency. Types and globals are re-exported — same instances, shared memory.

### Client (`crates/vector-app/`)

GPUI on every platform: its own workspace and lockfile, vendored GPUI fork under `vendor/`.

- **`src/`** — the UI and the backend that drives vector-core (`backend/`), the screens (`ui.rs`, `login.rs`, …), i18n through `vector-i18n`
- **`shared/src/`** — compiled in by `#[path]` from `src/` and `media/`: audio and calls (cpal + Opus + SpeexDSP), Mini Apps, desktop notifications (`native_notify/`, one `Backend` per OS), SIMD image/audio code, whisper, the Android JNI layer
- **`shared/{icons,resources,csrc,ui,macos}`** — app icons, notification sounds, SpeexDSP, themes + emoji data + twemoji, entitlements
- **`media/`** — the `vector-app-media` crate: players, voice, native screen audio
- **`android/`** — Gradle project (Kotlin activity, JNI host, foreground services), builds the Rust library per ABI
- **`web/`** — Vector Web: the client for wasm32 over `web/*.js` (storage, calls, push, Whisper workers)
- **`scripts/`** — bundling (macOS .app/DMG, AppImage, deb/rpm, NSIS, MSI) and the F-Droid recipe

### The other crates

| Crate | What it is |
|-------|------------|
| `vector-sdk` | Bot and client SDK over core (`README.md`, `guides/`); package name `vector_sdk` |
| `vector-agent` | MCP server giving AI agents Vector's capabilities |
| `vector-cli`, `concord-cli` | CLI client; reads a Community from its invite with no account |
| `vector-calls` | Platform-free half of calls: wire format, jitter buffer, rate control |
| `vector-push`, `vector-pusher` | Sealed push notifications and the blind pusher that forwards them |
| `vector-i18n` | App text: built-in en-GB catalogue, language packs, typed lookups (`TRANSLATING.md`) |
| `vector-ai`, `vector-ocr` | Shared base of on-device inference (CPU and card kernels, worker pool, model files); on-device OCR |
| `vector-whisper` | Speech to text in Rust over `vector-ai`, reading whisper.cpp's model files; Vector Web builds it as its own module (`vector-app/web-whisper`) |
| `vector-spell` | Spelling over Hunspell dictionaries for Linux and Vector Web, where no system checker answers |
| `vector-argon2id`, `vector-jxl`, `vector-tags` | SIMD Argon2id, pure-Rust JPEG XL encoder, audio file tags |
| `vector-installer` | Windows installer: installs, updates, repairs, removes |

`crates/Cargo.toml` is the workspace for most of them; `vector-app`, `vector-i18n`, `vector-translate`,
`vector-ai`, `vector-ocr`, `vector-whisper` and `vector-installer` are not members, so `cargo -p` from `crates/` misses them.

### Vector Lab (`crates/vector-lab/`)

Live end-to-end checks of SDK bots against real relays (`cargo run -p vector-lab -- all`): each
scenario runs its roles as child processes, throwaway identities and a throwaway Community, and
exits non-zero on a failed check. Run it before a crates release.

### Vector Translate (`crates/vector-translate/`)

On-device message translation for the GPUI client: fastText `lid.176` language ID (a Rust port,
checked against fastText's own output in `tests/models.rs`), Firefox Translations models run by
a vendored fxtranslate (`vendor/fxtranslate/VECTOR.md` lists the changes), the pinned catalogue
(`scripts/catalog.py` regenerates it) and the models folder. No network: the client downloads.
Outgoing messages are never translated; each reader translates the original.

### Vector Maths (`crates/vector-maths/`)

LaTeX maths in messages: parser, TeX-style layout over Latin Modern Math (packed with its metrics,
unpacked on first use; `tools/build-font.py` rebuilds both) and the delimiter rules every text pass
shares (`delimit::spans`). Input is a stranger's, so it is bounded throughout. `tools/compare.py`
renders formulas beside KaTeX.

### Vector Web (`crates/vector-app/web/`, `web/`)

The same client in a browser: `web/build.sh` compiles it to wasm32 (threads) and binds it into
`web/www`; vector-core runs in a dedicated worker. `web/` at the repo root holds the page's shared
workers (file store, service worker, Whisper, Mini App host). A long-lived loop that serves
whichever account is live must be unbound (`rt::spawn` + `// spawn-detached:`): `init_database`
rebinds the session, so a task bound before login keeps the old one.

## Key Patterns

### Never redo work that can be cached cheaply

Don't repeat a computation or a read (DB, disk, network) when its result could be kept at a small
memory cost and a cheap lookup. A boot once ran the same settings row 9,200 times; repeats like that
add up to whole frames of CPU and pool contention. Keep the copy on the session and drop it when
its source is written (see `db::changes` for read copies the database's own write hooks invalidate).

### 🚨 Multi-account safety — read this BEFORE writing code that touches STATE, the DB, or relays

Vector supports N accounts per install, and a swap can happen at **any await point**: mid-fetch,
mid-publish, mid-sync. Work that started under account A and finishes after the swap used to write
A's data into B's storage — that is how group messages from the previous account showed up in a
fresh account's chat list, and how profile updates persisted to the wrong database.

**This is now structural, not a rule you apply.** An account's resources live on a `Session`
(`crates/vector-core/src/db/mod.rs`): its database connections, its chats and profiles, its relay
client and identity, and every per-account cache. A task started with `db::spawn_bound` carries
that session for its whole life, so `db::`, `STATE`, `nostr_client()` and the caches all resolve
the account the task **began under** — for however many awaits it spans, whoever logs in meanwhile.
A swap installs a new `Session` and drops the old one. There is no teardown list.

#### The three things to actually do

1. **Spawn with `crate::db::spawn_bound`, never bare `tokio::spawn`.** The test suite parses the
   tree and fails on an unbound spawn (`crates/vector-core/src/spawn_audit.rs`, run by vector-core,
   vector-app and vector-agent). A task that genuinely owns no account state — a process-lifetime
   listener, a socket drain, CPU work on bytes in hand — is exempted **per site** with
   `// spawn-detached: <why>` on the line or just above it. Per site, not per file.

2. **Put a new per-account resource on the session, not in a `static`.** Declare a private marker
   type and one accessor:

   ```rust
   struct MyCache;                                    // the key, private to this module
   fn my_cache() -> Arc<Mutex<HashMap<K, V>>> {
       crate::db::current_session().scoped::<MyCache, _>()
   }
   ```

   Nothing to clear on swap: the account's instance goes when its session does. The two teardown
   lists that used to enumerate these had already drifted apart from each other.

3. **Wrap work you did not spawn.** A UI handler, an SDK call or a JNI entry point is not bound by
   anything, so a swap moves the rest of its writes. Wrap the body in `db::scoped(async { … })`, or
   `db::scoped_result` when the value goes back to a UI that may now show someone else. Blocking
   threads carry no binding either: use `db::blocking_bound`, not `spawn_blocking` or `std::thread`.
   A tree test in vector-app (`tree_audit.rs`) checks both, and
   `a_swap_during_create_private_channel_lands_in_the_creating_account` proves the behaviour.

#### What is handled for you

- **UI emission.** `emit_event` / `emit_event_json` drop anything from a session that is no longer
  live (`db::session_is_live`). There is one UI showing one account; work for a previous account
  paints nothing. Emit through those, **not** straight to the UI, from anywhere that can
  outlive a swap.
- **Database and chat state.** Both belong to the session. A late write lands in an orphan nobody
  reads, never in the account on screen.
- **`init_database` is idempotent and login-safe.** Re-running it for the same account keeps its
  state; binding a not-yet-bound session to a database keeps what it holds, because creating an
  account fills the session before its database exists.

#### Still resolved late — the honest exceptions

- **`MY_SECRET_KEY` / `ENCRYPTION_KEY`.** Zeroized on swap rather than re-homed, which is a
  security property the session model does not replace. Guard anything that signs or decrypts
  across an await.
- **Android biometric enrollment** (`crates/vector-app/shared/src/android/biometric.rs`) resolves its account at
  use.
- **The plane pool, warm-relay set and relay breaker** (`community/transport.rs`) still key on the
  session generation. They need an active disconnect on swap, which dropping cannot perform.

#### Smell signals for a review

- A bare `tokio::spawn(` (the suite catches it, but catch it earlier)
- `static` / `OnceLock` / `LazyLock` holding anything per-account
- A spawned task that paints the UI without going through `emit_event`
- New tables or settings keys created without `account_dir(npub)` scoping

### Network transport: every connection goes through `vector_core::transport`

Clearnet, Tor and I2P are kinds on one layer (`crates/vector-core/src/transport/`). It decides each
TCP egress: direct (Clearnet only), the loopback bridge into the chosen kind, or a refusal in
process with no socket and no DNS. **Fail closed:** a preference not loaded yet, or a chosen kind that
is starting, failed or missing from the build, refuses. Nothing falls back to direct, and one kind
never carries another's traffic.

- Relays: build nostr clients through `apply_transport(builder, lane)` (`nostr_client_builder()` does);
  a stock client that takes only a proxy address gets `transport_relay_options()`. Never a bare `Client::default()`.
- HTTP: `net::HttpClient` and `Req::send` only (clippy forbids raw reqwest sends and body reads); a
  retry loop calls `net::wait_after(&e)`. Timeouts go through `transport::budget(op, clearnet_value)`.
- Lanes: `Lane::Account` for anything that identifies as the npub, `Lane::Shared` for anything a stranger can name.
- Anything that dials outside the layer (iroh calls, Mini App realtime) calls `transport::realtime::check()` first.
- A new kind is a `Kind` variant, a cargo feature, a `Transport` + `TransportFactory`, and one arm
  each in `transport/kinds.rs`; it must `host::notify` every ready flip. Bridge, budgets, routing UI,
  pre-login and status views are shared.

### Vault keys stay in closures

Read `MY_SECRET_KEY` / `ENCRYPTION_KEY` with `with_key`, `with_keys` or `read`: the key is rebuilt
into one buffer, the closure runs, then the stack it used is zeroed, so no copy outlives the call.
Do the keyed work inside (sign, seal, open, build every event) and carry the result across an
`await`, never the key. `get()` is test-only; `to_keys()` is for an object that must own a keypair
(the NIP-46 client) and needs `// owned-key: <why>` at the site, which `vault_audit` enforces.

### Adding a database migration

Every new migration in `crates/vector-core/src/db/schema.rs` requires TWO things:

1. A `run_atomic_migration(conn, <id>, ...)` call, using the next id **above the current highest**
2. `HIGHEST_MIGRATION_ID` bumped to that same id

**Forgetting step 2 locks users out of their own accounts.** The migration applies fine on first
run, then the downgrade guard reads the DB as newer than the build that wrote it and refuses to
open on the second run. Two guards catch it before release: a `debug_assert` in
`run_atomic_migration` (fires on any debug run) and `highest_migration_id_matches_the_runner`
(parses the file, so it can't drift). The second runs in CI (`tests.yaml`: pull requests and pushes
to `master`, not pushes to `gpui`), so run the core suite yourself after adding one.

Ids are a high-water mark, never a count. **33-39 and 45-61 are burned** and must never be reused
— some DBs recorded them as applied without the ALTER landing, so reuse is a silent skip. Live ids
are 19-32, 40-44 and 62 upward. Read `HIGHEST_MIGRATION_ID` rather than this line when adding one: the
constant is enforced by a test, this sentence is not.

### Packed hex columns

The columns listed in `db/pack.rs` (event ids, hashes, keys, text sealed at rest) store hex as its
bytes. Bind them as `pack(?1)`, select them as `unpack(col)` or read the cell as `Packed`; a bare
`id = ?1` finds nothing. Sort and join them as they are. Under `cfg(test)` the writer refuses an
unpacked write. A new hex column belongs in that list, or in a `BLOB`.

### Sending

All DM sends (text + file) flow through vector-core's `send_dm`/`send_file_dm`/`send_rumor_dm`
with a `SendCallback` (7 lifecycle hooks, default no-ops: on_pending, on_sent, on_failed,
on_upload_progress, on_upload_complete, on_attachment_preview, on_persist) and a `SendConfig`
(`gui()` 12 retries, `headless()` 3, `default()` 1). The client's callback paints the UI and
persists; `CliSendCallback` prints. Community channels have their own path in `vector_core::community`.

### Profiles

All profile operations (fetch, publish, block, nickname) live in vector-core's `profile::sync`:
`ProfileSyncHandler::on_profile_fetched` persists and caches images, `SyncPriority` queues fetches
(Critical/High/Medium/Low), and `EventEmitter` abstracts UI notification.

### State access

`STATE`, `nostr_client()` and `my_public_key()` resolve through the live `Session`; `MY_SECRET_KEY`
is a process-global vault. Multi-account: one SQLite DB per account in the app data dir
(`io.vectorapp/data/<npub>/`).

### Error handling

Fallible app-facing functions return `Result<T, String>`, formatted for display.

### Android-specific

- JNI threads have NO tokio runtime — `Handle::current()` will PANIC. Use `try_lock()` with retry loops for STATE access from them.
- rustls must use `ring` provider (not `aws-lc-rs`) — currently satisfied naturally (no aws-lc in the lock); re-verify if a new dependency pulls rustls with default providers.

### Compact messages

vector-core's `compact.rs` defines `CompactMessage` / `CompactMessageVec` — a memory-optimized format using `Box<str>`, `u16` npub interning, and `[u8; 32]` IDs instead of hex strings. Messages are stored in compact form in memory and converted to full `Message` structs where the UI needs them.

### File attachments

Files are encrypted (NIP-96/Blossom), uploaded to media servers, and referenced via SHA-256 hash. The `name` field carries the original filename through the protocol. Downloads save with human-readable names + collision suffixes (`-1`, `-2`). Hash-based dedup prevents re-downloading identical content.

## Dependencies

Key crates: `gpui` (vendored fork), `nostr-sdk` 0.45, `tokio`, `rusqlite` 0.41, `iroh` 1.3, `iroh-gossip` 0.101, `aes-gcm`, `image` 0.25

`[patch.crates-io]` in `crates/Cargo.toml` and `crates/vector-app/Cargo.toml` pins forks:
- `nostr` — `SecretKey`'s Drop used `non_secure_erase`, which the compiler can optimise away; the fork zeroizes with volatile writes
- `whisper-rs-sys` — whisper.cpp 1.9.5 plus `scripts/whisper/patches` (kept for ggml, which Hy-MT translation runs on; applied
  through `WHISPER_PATCHES` in the repo-root `.cargo/config.toml`, which Gradle's Android step also reads); KleidiAI on Android arm64, x86-64-v3

## Platform Notes

- **macOS**: floor is 12 (Monterey); `MACOSX_DEPLOYMENT_TARGET` lives in `crates/vector-app/.cargo/config.toml`. Metal GPU for Whisper (`vector-whisper`'s own kernels). Ad-hoc signed, not notarised.
- **Linux**: Vulkan and `libxkbcommon-x11` are loaded at runtime, never linked, so a package installs without them.
- **Android**: API 26+. Vulkan GPU disabled for Whisper (device freeze).
- **Features** (`vector-app`): `whisper`, `video` (FFmpeg), `tor` and `i2p` are on by default. CI and release
  builds pass `--no-default-features` and name each one, so a new default feature must be added there too.
  `whisper` covers speech to text and Hy-MT translation; in code gate on the `speech` and
  `hy` cfgs from `build.rs`, as Vector Web transcribes without the feature.
