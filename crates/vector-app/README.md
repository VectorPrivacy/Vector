# vector-app

Vector, drawn natively with [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui), Zed's
GPU UI framework: Vector's client on every platform (it replaced the Tauri client at v0.6, with the
same data, identifiers and installers), over `vector-core`.

It builds on its own (its own workspace and lockfile).

## Run

```bash
cd crates/vector-app
cargo run -- --open <npub>          # fixture data from reference/fixtures.json
cargo run -- --size 385x650         # any window size
cargo run --release                 # fat LTO, one codegen unit
```

Linux needs a handful of development packages first: [docs/building.md](../../docs/building.md) lists them.

Video attachments decode through FFmpeg (the default `video` feature): the system's
(`libavcodec-dev libavformat-dev libavutil-dev libswresample-dev clang`), or the desktop
client's selective static build with `FFMPEG_DIR` set and `--features video-static`.
`--no-default-features` draws every clip as a file, and also leaves out `whisper` (speech to text and
High Quality translation).
The Android Gradle build makes that static FFmpeg itself, one per ABI, and decodes anything past
480p on the phone's hardware decoder.

## Desktop releases are compiled by a recording

The compiler tunes a release by `scripts/pgo/vector.prof.gz`, a recording of Vector in use: what runs
often is optimised harder and laid out together. One recording, made on Linux, serves every platform.
The desktop packages use it. Android's don't, as a phone showed no clear gain for its 5 MB.

- To build like a release: `scripts/pgo/setup.sh DIR TRIPLE` prints two variables to export, then
  `cargo build --release` into a fresh target folder. Without them the build is an ordinary one.
- `scripts/pgo/record.sh` records again (about 20 minutes). Do so when CI's Rust version changes, and
  after large changes to the interface; an old recording still works, it only tunes less.
- What the recording never ran is compiled as usual. Encryption, codecs and the like are left out
  of it by name (`scripts/pgo/as-usual.txt`), so a new crate of that kind belongs there.

## Layout

- `src/theme.rs`: the palette, as the CSS resolves it.
- `src/data.rs`: the store (vector-core's `SerializableChat` / `SlimProfile`) and the derivations the
  JS makes from them (names, previews, unread counts, time labels). Each names the JS function it mirrors.
- `src/ui.rs`: the widescreen shell: window chrome, rail, chat list, chat.
- `src/composer.rs`: the message field (GPUI's input example, restyled), with IME support.
- `src/assets.rs`: icons and fonts compiled in. `shared/ui/icons` is built in.
- `assets/fonts`: Rubik (static instances) and Inter.

GPUI is pinned to one Zed revision in `Cargo.toml`, and moves only on purpose.

## Text and languages

Every string a person reads comes from `crates/vector-i18n/locales/en-GB` through `t::`, and the
`i18n_audit` test fails on new hard-coded English. Translators work from
`crates/vector-i18n/TRANSLATING.md`.

A right-to-left language mirrors the layout inside the GPUI fork (`gpui::layout_rtl()`), so most
screens need nothing. The exceptions:

- `.keep_ltr()` on what reads left to right in every language: code, PIN and digit entry,
  playback controls, a picture panned under the pointer.
- Message text is `Inline::dir_auto()`, so an English paragraph stays left; any other `Inline`
  sits at the start edge.
- A sideways scroller reads its position with `kit::scrolled` and moves with
  `kit::scroll_from_start`.
- An icon that points along the reading direction goes in `lang::MIRRORED_ICONS`.
- Counts and clocks built in code go through `lang::num` and `lang::digits`.
- A sentence styled in one piece is `kit::run_text`. One built from several elements (a link, a
  hover name) puts its pieces through `kit::visual` in a `keep_ltr` row; where a piece is a
  widget, the row takes `keep_ltr` only when `kit::reads_ltr`.

`VECTOR_LANG=ar-XB` shows English mirrored, for checking a screen.
