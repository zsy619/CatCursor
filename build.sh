#!/bin/zsh
# Builds build/CatCursor.app natively with Swift 5 / AppKit / Metal (zero third-party dependencies).
set -euo pipefail
cd "$(dirname "$0")"

APP="build/CatCursor.app"
ARCH="$(uname -m)"
CACHE="build/.modulecache"
rm -rf build
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources" build/Cat.iconset "$CACHE"

# --- SDK selection -------------------------------------------------------
# Some Command Line Tools installs ship an SDK whose swiftinterface was built by a
# slightly different Swift patch release than the installed compiler, which makes
# the toolchain reject the SDK ("this SDK is not supported by the compiler").
# Pick the newest SDK whose Swift module version matches the local compiler.
# Pick the newest SDK that this compiler can actually build against:
#   - exact match of the Swift module version wins;
#   - otherwise the newest SDK whose Swift version is older than the compiler's.
# Newer SDKs built by a different Swift patch release are rejected by the
# compiler ("this SDK is not supported by the compiler").
pick_sdk() {
  local swift_ver xc_sdk sdk_root sdk iface ver best="" best_ver=""
  local -a candidates
  swift_ver="$(swiftc --version 2>/dev/null | sed -n 's/.*swiftlang-\([0-9.]*\).*/\1/p' | head -1)"
  [[ -n "$swift_ver" ]] || return 1
  # The SDK Xcode / the active developer directory reports comes first.
  xc_sdk="$(xcrun --sdk macosx --show-sdk-path 2>/dev/null || true)"
  [[ -n "$xc_sdk" && -d "$xc_sdk" ]] && candidates+=("$xc_sdk")
  for sdk_root in "/Library/Developer/CommandLineTools/SDKs" "$(xcode-select -p 2>/dev/null || true)/SDKs" "$(xcode-select -p 2>/dev/null || true)/Platforms/MacOSX.platform/Developer/SDKs"; do
    [[ -d "$sdk_root" ]] || continue
    for sdk in "$sdk_root"/MacOSX*.sdk; do [[ -e "$sdk" ]] && candidates+=("$sdk"); done
  done
  [[ ${#candidates[@]} -gt 0 ]] || return 1
  for sdk in "${candidates[@]}"; do
    iface="$sdk/usr/lib/swift/Swift.swiftmodule/arm64e-apple-macos.swiftinterface"
    [[ -f "$iface" ]] || continue
    ver="$(sed -n 's/.*swiftlang-\([0-9.]*\).*/\1/p' "$iface" | head -1)"
    [[ -n "$ver" ]] || continue
    # Only SDKs built by an older-or-equal Swift are usable with this compiler.
    if [[ "$(printf '%s\n%s\n' "$ver" "$swift_ver" | sort -V | head -1)" != "$ver" ]]; then continue; fi
    if [[ "$ver" == "$swift_ver" ]]; then
      best="$sdk"; best_ver="$ver"; break
    fi
    if [[ -z "$best" ]] || [[ "$ver" > "$best_ver" ]]; then best="$sdk"; best_ver="$ver"; fi
  done
  [[ -n "$best" ]] || return 1
  printf '%s' "$best"
}

SDK="$(pick_sdk || true)"
SWIFTC=(swiftc -swift-version 5)
if [[ -n "$SDK" ]]; then
  SWIFTC+=( -sdk "$SDK" )
  echo "==> Using SDK: $SDK"
else
  echo "==> Using default SDK"
fi
SWIFTC+=( -module-cache-path "$CACHE" )

echo "==> Compiling CatCursor ($ARCH, Swift 5, macOS 14+)..."
if [[ "${1:-}" == "--universal" ]]; then
  pids=()
  for a in arm64 x86_64; do
    "${SWIFTC[@]}" -O -wmo -target ${a}-apple-macos14.0 -o build/CatCursor-${a} Sources/*.swift & pids+=($!)
  done
  for p in $pids; do wait $p; done
  lipo -create build/CatCursor-arm64 build/CatCursor-x86_64 -output "$APP/Contents/MacOS/CatCursor"
else
  "${SWIFTC[@]}" -O -wmo -target ${ARCH}-apple-macos14.0 -o "$APP/Contents/MacOS/CatCursor" Sources/*.swift
fi

echo "==> Generating app icon (Cat.icns)..."
for s in 16 32 128 256 512; do
  "$APP/Contents/MacOS/CatCursor" --icon $s build/Cat.iconset/icon_${s}x${s}.png &
  "$APP/Contents/MacOS/CatCursor" --icon $((s*2)) build/Cat.iconset/icon_${s}x${s}@2x.png &
done
wait
if ! iconutil -c icns -o "$APP/Contents/Resources/Cat.icns" build/Cat.iconset 2>/dev/null; then
  # Drawing the icon needs a Metal device, which a session without a display
  # does not have. Reuse the icon from an already-installed copy when there
  # is one, so the rest of the bundle can still be built.
  echo "==> Icon drawing unavailable (no Metal session); trying an existing Cat.icns..."
  fallback="/Applications/CatCursor.app/Contents/Resources/Cat.icns"
  if [[ -f "$fallback" ]]; then
    cp "$fallback" "$APP/Contents/Resources/Cat.icns"
  else
    echo "WARN: no Cat.icns could be produced; continuing without an icon"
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
</dict>
</plist>
PLIST

cp -R Sounds "$APP/Contents/Resources/"

echo "==> Ad-hoc signing $APP..."
codesign --force --deep --sign - "$APP"
echo "==> Done: $APP"
