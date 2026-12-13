#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
target="${CARGO_TARGET_DIR:-target}"
app="${1:-$target/Neuro Fuse.app}"
cargo build --locked
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$target/Neuro.iconset"
swift art/icon.swift "$target/Neuro.iconset"
iconutil -c icns "$target/Neuro.iconset" -o "$app/Contents/Resources/Neuro.icns"
install -m 755 "$target/debug/neuro-fuse" "$app/Contents/MacOS/Neuro Fuse"
strip -x "$app/Contents/MacOS/Neuro Fuse"
ditto assets "$app/Contents/Resources/assets"
install -m 644 THIRD_PARTY_NOTICES.txt "$app/Contents/Resources/THIRD_PARTY_NOTICES.txt"
cat > "$app/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleExecutable</key><string>Neuro Fuse</string>
    <key>CFBundleIdentifier</key><string>game.neurofuse.prototype</string>
    <key>CFBundleName</key><string>Neuro Fuse</string>
    <key>CFBundleDisplayName</key><string>Neuro Fuse</string>
    <key>CFBundleShortVersionString</key><string>0.1.0</string>
    <key>CFBundleVersion</key><string>1</string>
    <key>CFBundleIconFile</key><string>Neuro.icns</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>LSApplicationCategoryType</key><string>public.app-category.action-games</string>
    <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST
plutil -lint "$app/Contents/Info.plist"
codesign --force --sign - "$app"
codesign --verify --strict --verbose "$app"
