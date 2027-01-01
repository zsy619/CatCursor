#!/bin/zsh
# Builds a disk image of CatCursor.app.
#
# Signing:
#   CATCURSOR_SIGN_IDENTITY   Developer ID Application identity. When unset,
#                             the app keeps the ad-hoc signature from build.sh.
# Notarization:
#   CATCURSOR_NOTARY_PROFILE  notarytool keychain profile name.
#   or APPLE_ID + APPLE_TEAM_ID + APPLE_APP_SPECIFIC_PASSWORD
#
# Without those credentials the script still writes build/CatCursor.dmg and
# reports that notarization was skipped.
set -euo pipefail
cd "$(dirname "$0")"
./build.sh
APP="build/CatCursor.app"
DMG="build/CatCursor.dmg"

if [[ -n "${CATCURSOR_SIGN_IDENTITY:-}" ]]; then
  echo "==> Signing with $CATCURSOR_SIGN_IDENTITY"
  codesign --force --deep --options runtime --timestamp --sign "$CATCURSOR_SIGN_IDENTITY" "$APP"
  codesign --verify --verbose=2 "$APP"
else
  echo "==> No CATCURSOR_SIGN_IDENTITY; keeping the ad-hoc signature"
fi

rm -f "$DMG"
hdiutil create -volname "CatCursor" -srcfolder "$APP" -ov -format UDZO "$DMG"

notarize=0
if [[ -n "${CATCURSOR_NOTARY_PROFILE:-}" ]]; then
  echo "==> Notarizing with keychain profile $CATCURSOR_NOTARY_PROFILE"
  xcrun notarytool submit "$DMG" --keychain-profile "$CATCURSOR_NOTARY_PROFILE" --wait
  notarize=1
elif [[ -n "${APPLE_ID:-}" && -n "${APPLE_TEAM_ID:-}" && -n "${APPLE_APP_SPECIFIC_PASSWORD:-}" ]]; then
  echo "==> Notarizing with Apple ID credentials from the environment"
  xcrun notarytool submit "$DMG" --apple-id "$APPLE_ID" --team-id "$APPLE_TEAM_ID" --password "$APPLE_APP_SPECIFIC_PASSWORD" --wait
  notarize=1
fi

if [[ "$notarize" == "1" ]]; then
  xcrun stapler staple "$DMG"
  xcrun stapler validate "$DMG"
  echo "==> Notarized $DMG"
else
  echo "==> $DMG"
  echo "==> Notarization skipped: set CATCURSOR_SIGN_IDENTITY and CATCURSOR_NOTARY_PROFILE"
fi
