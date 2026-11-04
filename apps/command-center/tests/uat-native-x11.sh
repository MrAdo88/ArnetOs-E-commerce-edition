#!/usr/bin/env bash
# Native X11 (installed DEB or AppImage) keyboard interaction acceptance, no AI credentials.
set -euo pipefail
label="$1"
shift
test "$#" -gt 0
evidence="$PWD/native-uat-evidence"
mkdir -p "$evidence"
rt="$HOME/.local/share/arnet-os/runtime.json"
mkdir -p "$(dirname "$rt")"
rm -f "$rt"

openbox --sm-disable > "$evidence/openbox-$label.log" 2>&1 &
wm_pid=$!
WEBKIT_DISABLE_COMPOSITING_MODE=1 APPIMAGE_EXTRACT_AND_RUN=1 "$@" > "$evidence/app-$label.log" 2>&1 &
launcher_pid=$!
app_pid=''
cleanup() {
  if [ -n "$app_pid" ]; then kill "$app_pid" 2>/dev/null || true; fi
  kill "$launcher_pid" "$wm_pid" 2>/dev/null || true
}
trap cleanup EXIT

# Require a fresh, valid runtime heartbeat and an actual X11-visible native window.
window=''
for attempt in $(seq 1 65); do
  if [ -s "$rt" ]; then
    app_pid=$(jq -er '.pid | select(type == "number" and . > 0)' "$rt" 2>/dev/null || true)
    if [ -n "$app_pid" ] && kill -0 "$app_pid" 2>/dev/null; then
      # A native WebKit top-level window may not expose the Rust heartbeat PID.
      # Match the actual visible ARNET title, then verify a real window geometry.
      window=$(xwininfo -root -tree 2>/dev/null | grep '"ARNET Command Center":' | awk '{print $1}' | head -n 1 || true)
      if [ -n "$window" ]; then break; fi
    fi
  fi
  sleep 1
done
test -n "$app_pid" && kill -0 "$app_pid" 2>/dev/null || {
  echo "FAIL: native app did not publish a running heartbeat ($label)" >&2
  tail -n 80 "$evidence/app-$label.log" >&2 || true
  exit 1
}
test -n "$window" || {
  echo "FAIL: no X11-visible ARNET window ($label)" >&2
  xwininfo -root -tree >&2 || true
  tail -n 80 "$evidence/app-$label.log" >&2 || true
  exit 1
}
# Prevent 10x10 helper windows from passing as a real ARNET app window.
window_name=$(xdotool getwindowname "$window" 2>/dev/null || true)
test "$window_name" = 'ARNET Command Center' || {
  echo "FAIL: unexpected X11 window title: $window_name" >&2
  exit 1
}
geometry=$(xdotool getwindowgeometry --shell "$window" 2>/dev/null)
win_width=$(printf '%s\n' "$geometry" | grep '^WIDTH=' | cut -d= -f2)
win_height=$(printf '%s\n' "$geometry" | grep '^HEIGHT=' | cut -d= -f2)
test "$win_width" -ge 640 && test "$win_height" -ge 400 || {
  echo "FAIL: ARNET window is too small (width=$win_width height=$win_height)" >&2
  exit 1
}
jq -er '.version | startswith("app ")' "$rt" >/dev/null
jq -er '(.last_error // "") == ""' "$rt" >/dev/null
cp "$rt" "$evidence/runtime-$label.json"
echo "Native window: $window ($(xdotool getwindowname "$window" || true))"
xdotool windowactivate --sync "$window"
xdotool windowfocus --sync "$window"
sleep 8

shot() { import -window root "$evidence/$label-$1.png"; }

# ImageMagick compare -metric AE returns 1 for different images; 2+ is an error.
delta() {
  local raw='' code=0
  raw=$(compare -metric AE "$1" "$2" null: 2>&1) || code=$?
  if [ "$code" -gt 1 ]; then echo "FAIL compare: $raw" >&2; return "$code"; fi
  echo "$raw" | awk '{print $1}'
}

shot home
xdotool key --clearmodifiers ctrl+k
sleep 2
shot palette
opened=$(delta "$evidence/$label-home.png" "$evidence/$label-palette.png")
# A search dialog occupies a sizeable region; normal avatar animations do not.
awk -v n="$opened" 'BEGIN { if (n < 45000) exit 1 }' || {
  echo "FAIL: Ctrl+K did not produce a visible search overlay ($label, delta=$opened)" >&2
  exit 1
}

xdotool key Escape
sleep 3
shot closed
closed=$(delta "$evidence/$label-home.png" "$evidence/$label-closed.png")
awk -v open="$opened" -v close="$closed" 'BEGIN { if (close > open * 0.75) exit 1 }' || {
  echo "FAIL: Esc did not dismiss the search overlay ($label, opened=$opened, closed=$closed)" >&2
  exit 1
}

# Navigate via the actual native WebView keyboard, not a simulated Chromium page.
xdotool key --clearmodifiers ctrl+k
sleep 1
xdotool type --clearmodifiers --delay 65 'Agents'
sleep 2
xdotool key Return
sleep 4
shot agents
navigated=$(delta "$evidence/$label-closed.png" "$evidence/$label-agents.png")
awk -v n="$navigated" 'BEGIN { if (n < 20000) exit 1 }' || {
  echo "FAIL: keyboard navigation produced no substantial screen change ($label, delta=$navigated)" >&2
  exit 1
}
# Final liveness: window and Rust runtime must still exist.
kill -0 "$app_pid"
xdotool getwindowgeometry "$window" > "$evidence/window-$label.txt"
cat > "$evidence/summary-$label.json" <<EOF
{
  "installer": "$label",
  "result": "PASS",
  "method": "Xvfb/Openbox/XTest: installed native desktop app and keyboard input",
  "ctrl_k_overlay_changed_pixels": $opened,
  "escape_closed_changed_pixels": $closed,
  "agents_navigation_changed_pixels": $navigated,
  "scope": "Visual deltas prove native UI response, not semantic DOM, live services or human acceptance"
}
EOF
cat "$evidence/summary-$label.json"
