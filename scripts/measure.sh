#!/bin/bash
# Measures speed, memory and CPU use of a build made with: npx tauri build ... --features measure
# Usage: scripts/measure.sh "path/to/Lapstead Dev.app" result.tsv
# Uses its own layouts file. Opens five TextEdit windows, moves only those, and closes them again.
# Takes about two minutes. Don't touch the Mac meanwhile, and compare only results from the same Mac and setup.
set -euo pipefail
APP=$1 OUT=$2
DIR=$(mktemp -d) PID="" EDITOR_PID=""
trap 'kill $PID $EDITOR_PID 2>/dev/null || true; rm -rf "$DIR"' EXIT
APP_LOG="$DIR/app.tsv"
: > "$OUT"

put() { printf '%s\t%s\n' "$1" "$2" | tee -a "$OUT"; }
now_ms() { perl -MTime::HiRes=time -e 'printf "%.1f", time * 1000'; }
webkit() { pgrep -f 'com\.apple\.WebKit\.(WebContent|GPU|Networking)' | sort || true; }
app_pids() { pgrep -f "$APP/Contents/MacOS/" | sort || true; }
new_since() { comm -13 <(echo "$1") <(echo "$2") | grep . || true; }

wait_for() { # $1 = text in the app's log, $2 = seconds
  for _ in $(seq $(($2 * 10))); do
    grep -q "$1" "$APP_LOG" 2>/dev/null && return
    sleep 0.1
  done
  echo "Timed out waiting for: $1" >&2
  exit 1
}
launch() { # sets PID and WEB, the app and the WebKit processes that came with it
  local web apps
  web=$(webkit) apps=$(app_pids)
  : > "$APP_LOG"
  open -n "$APP" --env MEASURE_DIR="$DIR" --env MEASURE_START="$(now_ms)" "$@"
  wait_for launch_to_data 30
  PID=$(new_since "$apps" "$(app_pids)")
  WEB=$(new_since "$web" "$(webkit)")
}
memory_mb() { # physical footprint, the number Activity Monitor shows
  local total=0 mb
  for p in "$@"; do
    mb=$(footprint -p "$p" -f bytes 2>/dev/null | awk '/phys_footprint:/ { print $2 / 1048576; exit }')
    [ -n "$mb" ] || mb=$(top -l 1 -pid "$p" -stats mem | tail -1 | tr -d '+-' |
      awk '/G/ { print $1 * 1024; next } /M/ { print $1 + 0; next } /K/ { print $1 / 1024 }')
    total=$(echo "$total + ${mb:-0}" | bc -l)
  done
  printf '%.1f' "$total"
}
cpu_seconds() { ps -o cputime= -p "$(echo "$@" | tr ' ' ',')" | awk -F: '{ s = 0; for (i = 1; i <= NF; i++) s = s * 60 + $i; t += s } END { printf "%.2f", t }'; }
cpu_percent() { # over 20 seconds, 100 = one core
  local a b
  a=$(cpu_seconds "$@"); sleep 20; b=$(cpu_seconds "$@")
  echo "($b - $a) * 5" | bc -l | awk '{ printf "%.2f", $1 }'
}

put app_mb "$(du -sk "$APP" | awk '{ printf "%.1f", $1 / 1024 }')"
put load_average "$(sysctl -n vm.loadavg | awk '{ print $2 }')"

times=()
for i in 1 2 3 4 5 6; do
  launch --env MEASURE_LAUNCH_ONLY=1
  # The first start after a build also checks the signature, so it does not count.
  [ "$i" = 1 ] || times+=("$(awk '$1 == "launch_to_data_ms" { print $2 }' "$APP_LOG")")
  kill $PID; sleep 1.5
done
put launch_to_data_p50_ms "$(printf '%s\n' "${times[@]}" | sort -n | sed -n 3p)"

before=$(pgrep -x TextEdit | sort || true)
for i in 1 2 3 4 5; do echo "Lapstead" > "$DIR/lapstead-measure-$i.txt"; done
open -n -a TextEdit "$DIR"/lapstead-measure-*.txt
sleep 3
EDITOR_PID=$(new_since "$before" "$(pgrep -x TextEdit | sort || true)")

launch
wait_for "phase.watching" 30
put memory_app_mb "$(memory_mb $PID)"
put memory_total_mb "$(memory_mb $PID $WEB)"
put processes "$(echo $PID $WEB | wc -w | tr -d ' ')"
put cpu_watching_percent "$(cpu_percent $PID $WEB)"
wait_for "phase.background" 30
put cpu_background_percent "$(cpu_percent $PID $WEB)"
wait_for "phase.leak" 120
start=$(memory_mb $PID)
wait_for "phase.done" 180
put memory_growth_500_refreshes_mb "$(echo "$(memory_mb $PID) - $start" | bc -l | awk '{ printf "%.1f", $1 }')"
grep -v -e '^phase' -e '^launch' "$APP_LOG" | tee -a "$OUT"
