#!/bin/bash
# Wraps a release binary in an ad-hoc signed .app, zipped with ditto so the bundle keeps its
# permissions and signature through an artifact upload, plus the .app.tar.gz the in-app updater
# unpacks (backend/install.rs).
# Usage: scripts/bundle-macos.sh <binary> <out-dir>
set -euo pipefail

bin="$1"
out="$2"
here="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
shared="$here/shared"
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
cp "$shared/icons/icon.icns" "$app/Contents/Resources/icon.icns"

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

codesign --force --sign - --entitlements "$shared/macos/Entitlements.plist" "$app"
codesign --verify --strict "$app"
ditto -c -k --keepParent "$app" "$out/$prefix-macOS.zip"
case "$(lipo -archs "$bin")" in
  arm64) arch=aarch64 ;;
  x86_64) arch=x64 ;;
  *) echo "one architecture per bundle" >&2; exit 1 ;;
esac
# No AppleDouble ._ entries: the updater takes the first .app it unpacks.
COPYFILE_DISABLE=1 tar -C "$out" -czf "$out/${prefix}_$arch.app.tar.gz" "$name.app"
# The download for a first install: Tauri's window, the app above a link to drag it into on
# dmg_background.png's arrow. A read-write image first, so Finder can save the window's layout
# (.DS_Store) into it before it is compressed.
stage=$(mktemp -d)
chmod 755 "$stage"
mv "$app" "$stage/"
ln -s /Applications "$stage/Applications"
mkdir "$stage/.background"
cp "$shared/macos/dmg_background.png" "$stage/.background/dmg_background.png"
rw="$out/rw.$$.dmg"
size_mb=$(( $(du -sm "$stage" | cut -f1) + 20 ))
hdiutil create -quiet -srcfolder "$stage" -volname "$name" -fs HFS+ -format UDRW -size "${size_mb}m" -ov "$rw"
rm -rf "$stage"
# The attach output's HFS line: the device, then (tab-separated) where it mounted.
mounted=$(hdiutil attach -readwrite -noverify -noautoopen "$rw" | grep -m1 Apple_HFS)
dev=$(awk '{print $1}' <<<"$mounted")
vol=$(awk -F'\t' '{print $NF}' <<<"$mounted")
# Finder writes the layout. A headless machine without Finder access still gets a working DMG,
# just without the background, so this only warns.
if ! osascript <<APPLESCRIPT
tell application "Finder"
  tell disk "$(basename "$vol")"
    open
    set current view of container window to icon view
    set toolbar visible of container window to false
    set statusbar visible of container window to false
    set the bounds of container window to {100, 100, 760, 525}
    set opts to the icon view options of container window
    set icon size of opts to 128
    set text size of opts to 16
    set arrangement of opts to not arranged
    set background picture of opts to file ".background:dmg_background.png"
    set position of item "$name.app" of container window to {330, 70}
    set position of item "Applications" of container window to {330, 300}
    close
    open
    update without registering applications
    delay 2
    close
  end tell
end tell
APPLESCRIPT
then
  echo "warning: Finder could not lay out the DMG window; it opens without the background" >&2
fi
# The volume icon goes in last: hdiutil leaves .VolumeIcon.icns out of a -srcfolder copy, and
# Finder deletes one it finds while it lays out the window.
cp "$shared/icons/icon.icns" "$vol/.VolumeIcon.icns"
SetFile -c icnC "$vol/.VolumeIcon.icns"
SetFile -a C "$vol"
rm -rf "$vol/.fseventsd"
sync
for _ in 1 2 3 4 5; do
  hdiutil detach -quiet "$dev" && break
  sleep 2
done
hdiutil detach -quiet -force "$dev" 2>/dev/null || true
# LZMA: about a third smaller than zlib; opens on macOS 10.15 and later.
hdiutil convert -quiet "$rw" -format ULMO -ov -o "$out/${prefix}_${version}_$arch.dmg"
rm -f "$rw"
