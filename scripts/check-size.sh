#!/bin/bash
# Fails when the built interface is larger than the limits in docs/performance.md. Run `npm run build` before.
set -euo pipefail
cd "$(dirname "$0")/.."
check() { # $1 = name, $2 = limit in KB, then the files
  local name=$1 limit=$2 size
  shift 2
  size=$(($(cat "$@" | wc -c) / 1000))
  echo "$name: $size KB of $limit KB"
  [ "$size" -le "$limit" ]
}
check "Styles" 300 dist/assets/*.css
check "Scripts" 760 dist/assets/index-*.js dist/assets/tauri-*.js
