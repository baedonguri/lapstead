#!/bin/bash
# Builds the installer for Windows. It runs on Windows in Git Bash, and on Linux with mingw-w64 and nsis.
# With --dev it makes "Lapstead Dev", which keeps its own workspaces. The installer is not signed.
set -euo pipefail
cd "$(dirname "$0")/.."
case "$(uname -s)" in
  Linux) TARGET=x86_64-pc-windows-gnu ;;
  *) TARGET=x86_64-pc-windows-msvc ;;
esac
OUT="${CARGO_TARGET_DIR:-$PWD/target}/$TARGET/release/bundle/nsis"
LICENSES=target/THIRD-PARTY-LICENSES.txt

config=()
if [ "${1:-}" = --dev ]; then
  config=(--config src-tauri/tauri.dev.conf.json --config src-tauri/tauri.dev.windows.conf.json)
fi
mkdir -p target
node scripts/licenses.mjs "$TARGET" > "$LICENSES"
rm -rf "$OUT" # An installer of another version would stay next to this one.
npx tauri build --target "$TARGET" "${config[@]}" \
  --config "{\"bundle\":{\"resources\":{\"../$LICENSES\":\"THIRD-PARTY-LICENSES.txt\"}}}" -- --locked
ls "$OUT"/*.exe
