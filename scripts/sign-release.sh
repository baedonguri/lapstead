#!/bin/bash
# Signs the app made by scripts/build-release.sh and puts it into the installer, target/Lapstead.dmg,
# and into target/Lapstead-update.zip, which the app downloads to update itself.
# Usage: scripts/sign-release.sh path/to/Lapstead.app
# Signs with the certificate in LAPSTEAD_CERTIFICATE (base64 of a .p12) and LAPSTEAD_CERTIFICATE_PASSWORD.
# Without them it signs ad hoc, for trying out only. See docs/release.md.
# Runs no code of other people, because whoever has the certificate can pass off an app as Lapstead.
set -euo pipefail
APP=$(cd "${1:?Give the path of Lapstead.app}" && pwd)
cd "$(dirname "$0")/.."
OUT="${CARGO_TARGET_DIR:-$PWD/target}"
DMG="$OUT/Lapstead.dmg"
UPDATE="$OUT/Lapstead-update.zip"
mkdir -p "$OUT"

TMP=$(mktemp -d)
if [ -z "${LAPSTEAD_CERTIFICATE:-}" ]; then
  trap 'rm -rf "$TMP"' EXIT
  echo "No certificate given: signing ad hoc. Don't publish this one." >&2
  codesign --force --options runtime --sign - "$APP"
else
  # The certificate gets a keychain of its own, which codesign only finds in the search list.
  KEYCHAIN="$TMP/release.keychain-db"
  PASSWORD=$(uuidgen)
  before=()
  while IFS= read -r k; do before+=("$k"); done < <(security list-keychains -d user | sed -E 's/^ *"(.*)"$/\1/')
  trap 'security list-keychains -d user -s "${before[@]}"; security delete-keychain "$KEYCHAIN"; rm -rf "$TMP"' EXIT
  security create-keychain -p "$PASSWORD" "$KEYCHAIN"
  security set-keychain-settings "$KEYCHAIN"
  security unlock-keychain -p "$PASSWORD" "$KEYCHAIN"
  base64 --decode <<< "$LAPSTEAD_CERTIFICATE" > "$TMP/certificate.p12"
  security import "$TMP/certificate.p12" -k "$KEYCHAIN" -P "$LAPSTEAD_CERTIFICATE_PASSWORD" -T /usr/bin/codesign
  security set-key-partition-list -S apple-tool:,apple: -s -k "$PASSWORD" "$KEYCHAIN" > /dev/null
  security list-keychains -d user -s "$KEYCHAIN" "${before[@]}"
  SHA1=$(security find-identity -p codesigning "$KEYCHAIN" | sed -nE 's/^ *1\) ([0-9A-F]{40}) .*/\1/p' | head -1)
  codesign --force --options runtime --sign "$SHA1" --keychain "$KEYCHAIN" --timestamp=none "$APP"
fi
codesign --verify --strict "$APP"

# The disk image itself stays unsigned. Signed without Apple's approval, it could be blocked before the app is.
mkdir "$TMP/image"
ditto "$APP" "$TMP/image/Lapstead.app"
ln -s /Applications "$TMP/image/Applications"
hdiutil create -volname Lapstead -srcfolder "$TMP/image" -format UDZO -ov -quiet "$DMG"
# The archive needs no signature of its own: the app checks the one of the app in it.
ditto -c -k --keepParent --norsrc --noextattr "$APP" "$UPDATE"
echo "$DMG"
echo "$UPDATE"
