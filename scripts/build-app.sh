#!/bin/bash
# Builds a development app: "Lapstead Dev", with its own bundle ID.
# Without a certificate it is signed ad hoc, and macOS asks for Accessibility access after every build.
# To keep the access, set LAPSTEAD_KEYCHAIN, LAPSTEAD_KEYCHAIN_PASSWORD and LAPSTEAD_CERT_SHA1.
set -euo pipefail
cd "$(dirname "$0")/.."
ID=io.github.baedonguri.Lapstead.dev
APP="${CARGO_TARGET_DIR:-$PWD/target}/release/bundle/macos/Lapstead Dev.app"

npx tauri build --bundles app --config src-tauri/tauri.dev.conf.json

if [ -z "${LAPSTEAD_KEYCHAIN:-}" ]; then
  echo "No certificate given: signing ad hoc." >&2
  codesign --force --sign - --identifier "$ID" "$APP"
else
  # codesign only finds certificates in the search list, so add the keychain for a moment.
  before=()
  while IFS= read -r k; do before+=("$k"); done < <(security list-keychains -d user | sed -E 's/^ *"(.*)"$/\1/')
  trap 'security list-keychains -d user -s "${before[@]}"' EXIT
  security list-keychains -d user -s "$LAPSTEAD_KEYCHAIN" "${before[@]}"
  security unlock-keychain -p "$LAPSTEAD_KEYCHAIN_PASSWORD" "$LAPSTEAD_KEYCHAIN"
  codesign --force --sign "$LAPSTEAD_CERT_SHA1" --keychain "$LAPSTEAD_KEYCHAIN" --identifier "$ID" --timestamp=none "$APP"
fi
codesign --verify --strict "$APP"
echo "$APP"
