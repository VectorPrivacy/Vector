# Building Vector

Vector is one Rust workspace-per-client: the client in `crates/vector-app` (GPUI) over `crates/vector-core`.
Everything builds with cargo from `crates/vector-app`; it needs a recent stable Rust (see `RUST_TOOLCHAIN` in
`.github/workflows/desktop.yaml`) and `cmake`, `clang`, `nasm`.

## Linux

```bash
sudo apt install build-essential pkg-config cmake clang nasm libssl-dev libzstd-dev libasound2-dev \
  libxkbcommon-x11-dev libwayland-dev libx11-xcb-dev libxcb1-dev libfontconfig-dev libfreetype-dev \
  libvulkan-dev libgtk-3-dev libwebkit2gtk-4.1-dev librsvg2-dev
cd crates/vector-app
cargo run --release
```

Arch: `pacman -S base-devel cmake clang nasm openssl alsa-lib libxkbcommon-x11 wayland vulkan-icd-loader fontconfig gtk3 webkit2gtk-4.1`.
Whisper's Vulkan backend wants `glslc` (the `shaderc` package); `--no-default-features --features tor,i2p`
skips whisper and video for a faster build.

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

## Packages

`crates/vector-app/scripts/bundle-*.sh` and `installer.{nsi,wxs}` make the macOS .app/DMG, AppImage, deb/rpm
and Windows installers; CI (`desktop.yaml`) runs them on every target.
