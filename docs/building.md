# Building Vector

Vector is one Rust workspace-per-client: the client in `crates/vector-app` (GPUI) over `crates/vector-core`.
Everything builds with cargo from `crates/vector-app`; it needs a recent stable Rust (see `RUST_TOOLCHAIN` in
`.github/workflows/desktop.yaml`) and `cmake`, `clang`, `nasm`.

## Linux

```bash
sudo apt install build-essential pkg-config cmake clang nasm libssl-dev libzstd-dev libasound2-dev \
  libxkbcommon-x11-dev libwayland-dev libx11-xcb-dev libxcb1-dev libfontconfig-dev libfreetype-dev \
  libvulkan-dev libgtk-3-dev libwebkit2gtk-4.1-dev librsvg2-dev glslc spirv-headers \
  libavcodec-dev libavformat-dev libavutil-dev libswresample-dev
cd crates/vector-app
cargo run --release
```

Arch: `pacman -S base-devel cmake clang nasm openssl alsa-lib libxkbcommon-x11 wayland vulkan-icd-loader vulkan-headers shaderc spirv-headers ffmpeg fontconfig gtk3 webkit2gtk-4.1`.

- `glslc` and the SPIR-V headers build Whisper's Vulkan backend (x86-64 only, default `whisper`
  feature). Ubuntu 22.04 has no `glslc` package: use LunarG's Vulkan SDK, as `desktop.yaml` does.
- The `libav*` and `libswresample` packages are for the default `video` feature, linked against the
  system's FFmpeg.
- `--no-default-features` leaves out Whisper, video, Tor and I2P, and then needs no FFmpeg, `glslc`
  or SPIR-V headers. Add back what you want with `--features`, e.g. `--features whisper,tor`.

## macOS and Windows

macOS needs Xcode's command-line tools. Windows needs the MSVC build tools, CMake, NASM and LLVM (clang).
Then `cargo run --release` from `crates/vector-app`.

## Android

Install the Android SDK, NDK `29.0.14206865`, JDK 17 and the Rust Android targets, then from
`crates/vector-app/android`:

```bash
./gradlew :app:assembleRelease -PvectorAbis=arm64-v8a
```

`android/scripts/` has the emulator smokes; sign with a `keystore.properties` beside the Gradle project.

## Web

`crates/vector-app/web/build.sh [--release]` (nightly Rust with `rust-src`, `wasm-bindgen-cli`, clang),
then `npm run web:serve`.

Serve all of `web/www`. The build copies the signed language packs into `web/www/languages`
(`web/languages.sh`, about 9 MB), and the app fetches only the one it needs from your own host.
It also fetches the spelling dictionaries into `web/www/dictionaries` (`web/dictionaries.sh`, about
85 MB on the server); a browser downloads only those for its own languages.

## Spelling

macOS and Windows use the system's checker. Linux reads the system's Hunspell dictionaries (for
example `hunspell-de`), and has English built in for a system with none. Vector Web fetches its own.
Nothing typed leaves the device.

## Packages

`crates/vector-app/scripts/bundle-*.sh` and `installer.{nsi,wxs}` make the macOS .app/DMG, AppImage, deb/rpm
and Windows installers; CI (`desktop.yaml`) runs them on every target.
