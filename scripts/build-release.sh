#!/bin/bash
# Builds the app people download, for Apple silicon and Intel, not signed yet.
# scripts/sign-release.sh turns it into the installer. See docs/release.md.
set -euo pipefail
cd "$(dirname "$0")/.."
TARGET=universal-apple-darwin
APP="${CARGO_TARGET_DIR:-$PWD/target}/$TARGET/release/bundle/macos/Lapstead.app"

npx tauri build --target "$TARGET" --bundles app -- --locked
for arch in arm64 x86_64; do lipo "$APP/Contents/MacOS/lapstead" -verify_arch "$arch"; done

# Has to be there before signing.
node scripts/licenses.mjs aarch64-apple-darwin x86_64-apple-darwin > "$APP/Contents/Resources/THIRD-PARTY-LICENSES.txt"
echo "$APP"
