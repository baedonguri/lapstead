#!/bin/bash
# Checks on a Mac that an app only lets a newer version with its own certificate take its place.
# Usage: scripts/check-update.sh
# Turns the tests of crates/mac into an app, since what is checked is the signature of the app that runs.
# The certificates are thrown away afterwards, and nothing outside a temporary folder is replaced.
set -euo pipefail
cd "$(dirname "$0")/.."
NAME=only_a_newer_version_of_the_same_maker_replaces_the_app
TEST=$(cargo test -p lapstead-mac --lib --no-run 2>&1 | sed -nE 's/^ *Executable .*\((.*)\)$/\1/p')
[ -x "$TEST" ] || { echo "The tests of crates/mac did not build." >&2; exit 1; }

TMP=$(mktemp -d)
KEYCHAIN="$TMP/check.keychain-db"
PASSWORD=$(uuidgen)
before=()
while IFS= read -r k; do before+=("$k"); done < <(security list-keychains -d user | sed -E 's/^ *"(.*)"$/\1/')
trap 'security list-keychains -d user -s "${before[@]}"; security delete-keychain "$KEYCHAIN"; rm -rf "$TMP"' EXIT
security create-keychain -p "$PASSWORD" "$KEYCHAIN"
security set-keychain-settings "$KEYCHAIN"
security unlock-keychain -p "$PASSWORD" "$KEYCHAIN"
security list-keychains -d user -s "$KEYCHAIN" "${before[@]}"

# Prints the SHA-1 of a new certificate, which is how codesign tells two of the same name apart.
certificate() {
  scripts/make-certificate.sh "$TMP/$1" > /dev/null
  security import "$TMP/$1/lapstead.p12" -k "$KEYCHAIN" -P "$(cat "$TMP/$1/password.txt")" -T /usr/bin/codesign > /dev/null
  /usr/bin/openssl pkcs12 -in "$TMP/$1/lapstead.p12" -passin "file:$TMP/$1/password.txt" -nokeys 2> /dev/null |
    /usr/bin/openssl x509 -noout -fingerprint -sha1 | sed 's/.*=//; s/://g'
}
OWN=$(certificate own)
OTHER=$(certificate other)
security set-key-partition-list -S apple-tool:,apple: -s -k "$PASSWORD" "$KEYCHAIN" > /dev/null

# app folder version certificate [bundle ID]
app() {
  local app="$TMP/$1/Lapstead.app"
  mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
  cp "$TEST" "$app/Contents/MacOS/lapstead"
  echo original > "$app/Contents/Resources/text"
  cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleIdentifier</key><string>${4:-io.github.baedonguri.Lapstead.check}</string>
  <key>CFBundleExecutable</key><string>lapstead</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$2</string>
</dict></plist>
PLIST
  codesign --force --options runtime --timestamp=none --keychain "$KEYCHAIN" --sign "$3" "$app" 2> /dev/null
}
pack() { ditto -c -k --keepParent --norsrc --noextattr "$TMP/$1/Lapstead.app" "$TMP/$1.zip"; }

app running 0.0.1 "$OWN"
app good 99.0.0 "$OWN"
app changed 99.0.0 "$OWN"
echo changed > "$TMP/changed/Lapstead.app/Contents/Resources/text"
app other-certificate 99.0.0 "$OTHER"
app no-certificate 99.0.0 -
app other-id 99.0.0 "$OWN" io.github.baedonguri.Lapstead.dev
app older 0.0.1 "$OWN"
mkdir "$TMP/link"
ln -s "$TMP/good/Lapstead.app" "$TMP/link/Lapstead.app"
for name in good changed other-certificate no-certificate other-id older; do pack "$name"; done
(cd "$TMP/link" && zip -qy "$TMP/link.zip" Lapstead.app)

ARCHIVES="$TMP" "$TMP/running/Lapstead.app/Contents/MacOS/lapstead" --ignored --exact "update::tests::$NAME" | tee "$TMP/output"
# Without a test of that name the program ends well too.
grep -q "^test result: ok. 1 passed" "$TMP/output" || { echo "The test $NAME did not run." >&2; exit 1; }
