#!/bin/zsh
# Builds build/CatCursor.app natively with Rust + AppKit + Metal.
set -euo pipefail
cd "$(dirname "$0")"

APP="build/CatCursor.app"
ARCH="$(uname -m)"
rm -rf build
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources" build/Cat.iconset

if [[ -f "$HOME/.cargo/env" ]]; then
  source "$HOME/.cargo/env"
fi

echo "==> Compiling CatCursor (Rust, $ARCH, macOS 14+)..."
if [[ "${1:-}" == "--universal" ]]; then
  rustup target add x86_64-apple-darwin >/dev/null 2>&1 || true
  cargo build --release --target "${ARCH}-apple-darwin"
  cargo build --release --target x86_64-apple-darwin
  lipo -create "target/${ARCH}-apple-darwin/release/CatCursor" "target/x86_64-apple-darwin/release/CatCursor" -output "$APP/Contents/MacOS/CatCursor"
else
  cargo build --release --bin CatCursor
  cp target/release/CatCursor "$APP/Contents/MacOS/CatCursor"
fi

echo "==> Generating app icon (Cat.icns)..."
for s in 16 32 128 256 512; do
  "$APP/Contents/MacOS/CatCursor" --icon $s build/Cat.iconset/icon_${s}x${s}.png &
  "$APP/Contents/MacOS/CatCursor" --icon $((s*2)) build/Cat.iconset/icon_${s}x${s}@2x.png &
done
wait
if iconutil -c icns -o "$APP/Contents/Resources/Cat.icns" build/Cat.iconset 2>/dev/null; then
  echo "==> Icon ready: $APP/Contents/Resources/Cat.icns"
else
  # Drawing the icon needs a Metal device, which a session without a display
  # does not have. Reuse the icon from an already-installed copy when there
  # is one, so the rest of the bundle can still be built.
  echo "==> Icon drawing unavailable (no Metal session); trying an existing Cat.icns..."
  fallback="/Applications/CatCursor.app/Contents/Resources/Cat.icns"
  if [[ -f "$fallback" ]]; then
    cp "$fallback" "$APP/Contents/Resources/Cat.icns"
    echo "==> Icon reused from $fallback"
  else
    echo "ERROR: no Cat.icns could be produced"
    exit 1
  fi
fi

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
    <key>NSScreenCaptureUsageDescription</key>
    <string>CatCursor 读取屏幕上的窗口列表，让宠物可以爬上窗口顶栏。不会保存或上传画面。</string>
</dict>
</plist>
PLIST

cp -R Sounds "$APP/Contents/Resources/"

echo "==> Ad-hoc signing $APP..."
codesign --force --deep --sign - "$APP"
echo "==> Done: $APP"
