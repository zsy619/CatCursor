#!/bin/zsh
# Builds build/CatCursor.app natively with Swift 5 / AppKit / Metal (zero third-party dependencies).
set -euo pipefail
cd "$(dirname "$0")"

APP="build/CatCursor.app"
ARCH="$(uname -m)"
rm -rf build
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources" build/Cat.iconset

echo "==> Compiling CatCursor ($ARCH, Swift 5, macOS 14+)..."
if [[ "${1:-}" == "--universal" ]]; then
  pids=()
  for a in arm64 x86_64; do
    swiftc -swift-version 5 -O -wmo -target ${a}-apple-macos14.0 -o build/CatCursor-${a} Sources/*.swift & pids+=($!)
  done
  for p in $pids; do wait $p; done
  lipo -create build/CatCursor-arm64 build/CatCursor-x86_64 -output "$APP/Contents/MacOS/CatCursor"
else
  swiftc -swift-version 5 -O -wmo -target ${ARCH}-apple-macos14.0 -o "$APP/Contents/MacOS/CatCursor" Sources/*.swift
fi

echo "==> Generating app icon (Cat.icns)..."
for s in 16 32 128 256 512; do
  "$APP/Contents/MacOS/CatCursor" --icon $s build/Cat.iconset/icon_${s}x${s}.png &
  "$APP/Contents/MacOS/CatCursor" --icon $((s*2)) build/Cat.iconset/icon_${s}x${s}@2x.png &
done
wait
iconutil -c icns -o "$APP/Contents/Resources/Cat.icns" build/Cat.iconset

echo "==> Writing Info.plist and bundling Sounds..."
cat > "$APP/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key><string>CatCursor</string>
    <key>CFBundleDisplayName</key><string>喵趣光标 CatCursor</string>
    <key>CFBundleIdentifier</key><string>local.catcursor.studio</string>
    <key>CFBundleExecutable</key><string>CatCursor</string>
    <key>CFBundleIconFile</key><string>Cat</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleShortVersionString</key><string>2.0.0</string>
    <key>CFBundleVersion</key><string>200</string>
    <key>LSMinimumSystemVersion</key><string>14.0</string>
    <key>LSUIElement</key><true/>
    <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST

cp -R Sounds "$APP/Contents/Resources/"

echo "==> Ad-hoc signing $APP..."
codesign --force --deep --sign - "$APP"
echo "==> Done: $APP"
