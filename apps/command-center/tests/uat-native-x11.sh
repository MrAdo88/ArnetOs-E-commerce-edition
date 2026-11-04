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
# The app must not race the Openbox WM registration under Xvfb.
wm_ready=0
for attempt in $(seq 1 40); do
  if kill -0 "$wm_pid" 2>/dev/null &&
     xprop -root _NET_SUPPORTING_WM_CHECK 2>/dev/null | grep -q 'window id #'; then
    wm_ready=1
    break
  fi
  sleep 0.5
done
if [ "$wm_ready" -ne 1 ]; then
  echo "FAIL: Openbox never registered as X11 window manager ($label)" >&2
  tail -n 60 "$evidence/openbox-$label.log" >&2 || true
  exit 1
fi
WEBKIT_DISABLE_COMPOSITING_MODE=1 WEBKIT_DISABLE_DMABUF_RENDERER=1 LIBGL_ALWAYS_SOFTWARE=1 GDK_BACKEND=x11 APPIMAGE_EXTRACT_AND_RUN=1 "$@" > "$evidence/app-$label.log" 2>&1 &
launcher_pid=$!
app_pid=''
cleanup() {
  if [ -n "$app_pid" ]; then kill "$app_pid" 2>/dev/null || true; fi
  kill "$launcher_pid" "$wm_pid" 2>/dev/null || true
}
trap cleanup EXIT

# Require a fresh, valid runtime heartbeat AND an actual MAPPED X11
# top-level window with the expected title and usable dimensions. GTK may
# create a named 1280x800 window before it is viewable; do not mistake that
# window for a ready UI, and keep scanning rather than storing its ID.
mapped_window() {
  local id name info w h
  while IFS= read -r id; do
    [ -n "$id" ] || continue
    name=$(xdotool getwindowname "$id" 2>/dev/null || true)
    [ "$name" = 'ARNET Command Center' ] || continue
    info=$(xwininfo -id "$id" 2>/dev/null || true)
    printf '%s\n' "$info" | grep -q 'Map State: IsViewable' || continue
    w=$(printf '%s\n' "$info" | sed -n 's/^[[:space:]]*Width: //p' | head -n 1)
    h=$(printf '%s\n' "$info" | sed -n 's/^[[:space:]]*Height: //p' | head -n 1)
    if [ "${w:-0}" -ge 640 ] && [ "${h:-0}" -ge 400 ]; then
      printf '%s\n' "$id"
      return 0
    fi
  done < <(xwininfo -root -tree 2>/dev/null | sed -n 's/^[[:space:]]*\(0x[[:xdigit:]]\+\) "ARNET Command Center":.*/\1/p')
  return 1
}
window=''
for attempt in $(seq 1 70); do
  if [ -s "$rt" ]; then
    app_pid=$(jq -er '.pid | select(type == "number" and . > 0)' "$rt" 2>/dev/null || true)
    if [ -n "$app_pid" ] && kill -0 "$app_pid" 2>/dev/null; then
      window=$(mapped_window || true)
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
# This run is deliberately fail-closed. An inactive stop could allow native
# agent side effects during keyboard acceptance, even in a temporary runner.
jq -er '.paused == true' "$rt" >/dev/null || {
  echo "FAIL: native runtime did not acknowledge the pre-seeded emergency stop" >&2
  cat "$rt" >&2
  exit 1
}
cp "$rt" "$evidence/runtime-$label.json"
echo "Native window: $window ($(xdotool getwindowname "$window" || true))"
# In Xvfb/Openbox the title may appear before the window is mapped and
# focusable. Never send keys to a not-yet-viewable X11 surface.
focused=0
for attempt in $(seq 1 20); do
  # GTK sometimes remaps windows while the first WebKit view loads. Re-select
  # a currently viewable window rather than focusing an obsolete X11 ID.
  current=$(mapped_window || true)
  if [ -n "$current" ]; then
    window="$current"
    if xdotool windowactivate "$window" >/dev/null 2>&1 &&
       xdotool windowfocus "$window" >/dev/null 2>&1; then
      focused=1
      break
    fi
  fi
  sleep 1
done
if [ "$focused" -ne 1 ]; then
  echo "FAIL: native ARNET window never became focusable ($label, window=$window)" >&2
  xwininfo -id "$window" >&2 || true
  xprop -root _NET_ACTIVE_WINDOW >&2 || true
  tail -n 30 "$evidence/openbox-$label.log" >&2 || true
  exit 1
fi
sleep 5

shot() { import -window root "$evidence/$label-$1.png"; }

# ImageMagick compare -metric AE returns 1 for different images; 2+ is an error.
delta() {
  local raw='' code=0
  raw=$(compare -metric AE "$1" "$2" null: 2>&1) || code=$?
  if [ "$code" -gt 1 ]; then echo "FAIL compare: $raw" >&2; return "$code"; fi
  echo "$raw" | awk '{print $1}'
}

# A scrollable Home dashboard can change under the palette (including a
# Browser widget lower down). Compare the FIXED navigation, not full-page
# screenshots, to prove that Escape removed the overlay without navigation.
sidebar_region() {
  convert "$evidence/$label-$1.png" -crop '200x102+14+95' +repage "$evidence/$label-sidebar-$1.png"
}

shot home
sidebar_region home

xdotool key --clearmodifiers ctrl+k
sleep 2
shot palette
sidebar_region palette
opened=$(delta "$evidence/$label-home.png" "$evidence/$label-palette.png")
opened_sidebar=$(delta "$evidence/$label-sidebar-home.png" "$evidence/$label-sidebar-palette.png")
awk -v n="$opened_sidebar" 'BEGIN { if (n < 2500) exit 1 }' || {
  echo "FAIL: Ctrl+K did not visibly dim the fixed Home navigation ($label, sidebar pixels=$opened_sidebar)" >&2
  exit 1
}

xdotool key --clearmodifiers Escape
sleep 3
shot closed
sidebar_region closed
closed=$(delta "$evidence/$label-home.png" "$evidence/$label-closed.png")
restored_sidebar=$(delta "$evidence/$label-sidebar-home.png" "$evidence/$label-sidebar-closed.png")
# Escape must remove the modal backdrop AND retain selected Home navigation.
# This tolerates <=20% transient native rendering changes, but cannot pass if
# the backdrop remains or another nav group becomes selected.
awk -v dim="$opened_sidebar" -v restored="$restored_sidebar" \
  'BEGIN { if (dim < 2500 || restored > dim * 0.20) exit 1 }' || {
  echo "FAIL: Escape did not restore Home navigation ($label, dim=$opened_sidebar, remains=$restored_sidebar)" >&2
  exit 1
}

# Press keys in the actual native WebKit UI. Test selected group change rather
# than treating arbitrary movement of scrollable dashboard content as success.
xdotool key --clearmodifiers ctrl+k
sleep 1
xdotool type --clearmodifiers --delay 65 'Agents'
sleep 2
xdotool key --clearmodifiers Return
sleep 4
shot agents
sidebar_region agents
navigated=$(delta "$evidence/$label-closed.png" "$evidence/$label-agents.png")
agents_sidebar=$(delta "$evidence/$label-sidebar-closed.png" "$evidence/$label-sidebar-agents.png")
awk -v n="$agents_sidebar" 'BEGIN { if (n < 2500) exit 1 }' || {
  echo "FAIL: search did not change selected sidebar to Agents ($label, sidebar pixels=$agents_sidebar)" >&2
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
  "ctrl_k_sidebar_changed_pixels": $opened_sidebar,
  "escape_full_screen_changed_pixels": $closed,
  "escape_sidebar_remaining_changed_pixels": $restored_sidebar,
  "agents_navigation_changed_pixels": $navigated,
  "agents_sidebar_changed_pixels": $agents_sidebar,
  "scope": "Visual deltas prove native UI response, not semantic DOM, live services or human acceptance"
}
EOF
cat "$evidence/summary-$label.json"
