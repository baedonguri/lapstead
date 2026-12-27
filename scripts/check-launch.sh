#!/bin/bash
# Starts a build made with "--features measure" and waits until its window has loaded and got its first data.
# Usage: scripts/check-launch.sh "path/to/Lapstead Dev.app"
# Uses its own layouts file. It needs no Accessibility access, so it does not check moving windows.
set -euo pipefail
APP=$1
DIR=$(mktemp -d) PID=""
trap 'kill $PID 2>/dev/null || true; rm -rf "$DIR"' EXIT

pids() { pgrep -f "$APP/Contents/MacOS/" | sort || true; }
before=$(pids)
echo "macOS $(sw_vers -productVersion), $(uname -m)"
open -n "$APP" --env MEASURE_DIR="$DIR" --env MEASURE_LAUNCH_ONLY=1 --env MEASURE_START="$(($(date +%s) * 1000))"
for _ in $(seq 60); do
  sleep 1
  grep -q launch_to_data "$DIR/app.tsv" 2>/dev/null && break
done
PID=$(comm -13 <(echo "$before") <(pids) | grep . || true)
grep launch_to_data "$DIR/app.tsv" || { echo "The window did not load within a minute." >&2; exit 1; }
# Still there a moment later: the menu bar icon and notifications are set up too.
sleep 5
[ -n "$PID" ] && kill -0 $PID || { echo "The app started and then quit." >&2; exit 1; }
echo OK
