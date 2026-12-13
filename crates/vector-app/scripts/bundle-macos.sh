#!/bin/bash
# Wraps a release binary in an ad-hoc signed .app, zipped with ditto so the bundle keeps its
# permissions and signature through an artifact upload, plus the .app.tar.gz the in-app updater
# unpacks (backend/install.rs).
# Usage: scripts/bundle-macos.sh <binary> <out-dir>
set -euo pipefail

bin="$1"
out="$2"
here="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
tauri="$here/../../src-tauri"
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$here/Cargo.toml" | head -1)
minos=$(sed -n 's/^MACOSX_DEPLOYMENT_TARGET = "\(.*\)"/\1/p' "$here/.cargo/config.toml")
name="Vector" exe="Vector" prefix="Vector"
app="$out/$name.app"

rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$bin" "$app/Contents/MacOS/$exe"
# Drop the debug map: a local build's points at object files in its build folder, and a panic
# report reading them there makes macOS ask for that folder (Documents) mid-crash. Function
# names stay in the symbol table, so the report still names every frame.
strip -S "$app/Contents/MacOS/$exe"
cp "$tauri/icons/icon.icns" "$app/Contents/Resources/icon.icns"

# MallocSpaceEfficient: macOS's malloc otherwise keeps what a burst of decodes frees, dirty, for
# as long as the app runs, and no call hands it back. It is read before main, so it goes here.
# Tauri's identifier and URL scheme: an update in place keeps its data, notifications and links.
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleIdentifier</key><string>io.vectorapp</string>
  <key>CFBundleName</key><string>$name</string>
  <key>CFBundleDisplayName</key><string>$name</string>
  <key>CFBundleExecutable</key><string>$exe</string>
  <key>CFBundleIconFile</key><string>icon</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
  <key>LSMinimumSystemVersion</key><string>$minos</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>LSEnvironment</key>
  <dict>
    <key>MallocSpaceEfficient</key><string>1</string>
  </dict>
  <key>LSApplicationCategoryType</key><string>public.app-category.social-networking</string>
  <key>CFBundleURLTypes</key>
  <array>
    <dict>
      <key>CFBundleURLName</key><string>io.vectorapp</string>
      <key>CFBundleURLSchemes</key><array><string>vector</string></array>
    </dict>
  </array>
  <key>NSMicrophoneUsageDescription</key><string>This is required for sending Voice Messages as well as other voice activities, such as calls.</string>
  <key>NSAppleEventsUsageDescription</key><string>This is required to show what your music app is playing, when you share Listening in your status.</string>
  <key>NSCameraUsageDescription</key><string>This is required for video calls.</string>
  <key>NSDocumentsFolderUsageDescription</key><string>This is required to receive and save files.</string>
</dict>
</plist>
PLIST

codesign --force --sign - --entitlements "$tauri/Entitlements.plist" "$app"
codesign --verify --strict "$app"
ditto -c -k --keepParent "$app" "$out/$prefix-macOS.zip"
case "$(lipo -archs "$bin")" in
  arm64) arch=aarch64 ;;
  x86_64) arch=x64 ;;
  *) echo "one architecture per bundle" >&2; exit 1 ;;
esac
# No AppleDouble ._ entries: the updater takes the first .app it unpacks.
COPYFILE_DISABLE=1 tar -C "$out" -czf "$out/${prefix}_$arch.app.tar.gz" "$name.app"
# The download for a first install: the app beside a link to drag it into.
dmg=$(mktemp -d)
mv "$app" "$dmg/"
ln -s /Applications "$dmg/Applications"
hdiutil create -quiet -volname "$name" -srcfolder "$dmg" -ov -format UDZO "$out/${prefix}_${version}_$arch.dmg"
rm -rf "$dmg"
