#!/bin/bash
# Starts a build made with "--features measure" from the link to a desk, and waits until its window has loaded, got its
# first data and read the desk. Then opens a second link while it runs.
# Usage: scripts/check-launch.sh "path/to/Lapstead Dev.app"
# Uses its own layouts file. It needs no Accessibility access, so it does not check moving windows.
set -euo pipefail
APP=$1
DIR=$(mktemp -d) PID=""
LINK="lapstead://open#desk=AQEBAAAAAAXoA9YBAgEAAADw8A"
trap 'kill $PID 2>/dev/null || true; rm -rf "$DIR"' EXIT

pids() { pgrep -f "$APP/Contents/MacOS/" | sort || true; }
before=$(pids)
echo "macOS $(sw_vers -productVersion), $(uname -m)"
open -n -a "$APP" "$LINK" --env MEASURE_DIR="$DIR" --env MEASURE_LAUNCH_ONLY=1 --env MEASURE_START="$(($(date +%s) * 1000))"
for _ in $(seq 60); do
  sleep 1
  grep -q launch_to_data "$DIR/app.tsv" 2>/dev/null && break
done
PID=$(comm -13 <(echo "$before") <(pids) | grep . || true)
grep launch_to_data "$DIR/app.tsv" || { echo "The window did not load within a minute." >&2; exit 1; }
# Still there a moment later: the menu bar icon and notifications are set up too.
sleep 5
links() { grep -c link_to_desk "$DIR/app.tsv" || true; }
[ "$(links)" = 1 ] || { echo "The link that started the app did not show its desk." >&2; exit 1; }
open -a "$APP" "$LINK"
sleep 5
[ "$(links)" = 2 ] || { echo "A link did not show its desk in the running app." >&2; exit 1; }
[ -n "$PID" ] && kill -0 $PID || { echo "The app started and then quit." >&2; exit 1; }
echo OK
