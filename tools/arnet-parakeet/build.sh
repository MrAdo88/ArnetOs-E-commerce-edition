#!/usr/bin/env bash
# Bouwt arnet-parakeet (B373), arnet-kroko (B375) en arnet-vad (B377) voor de Desktop-release, naast de meegeleverde whisper (zelfde uitvoermap).
# Alleen c-api.h van Sherpa-ONNX v2.0.3 is nodig (in deze map, controlesom hieronder); de bibliotheek zelf
# laadt het programma pas bij gebruik uit het pakket dat de gebruiker na een klik downloadt.
# Lukt het bouwen niet, dan levert de release het programma gewoon niet mee en werkt alles zoals voorheen.
set -euo pipefail

SHERPA_VERSION=v2.0.3
C_API_SHA256=1f738de63a206328253ff471edda96b011fa1bd6f2a028f82967a7761abc2edd

SRC="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$SRC/../.." && pwd)"
OUT="$ROOT/apps/command-center/src-tauri/whisper-bundle"
WORK="${RUNNER_TEMP:-/tmp}/arnet-parakeet-build"
rm -rf "$WORK"
mkdir -p "$OUT" "$WORK"

sum=$( (sha256sum "$SRC/c-api.h" 2>/dev/null || shasum -a 256 "$SRC/c-api.h") | cut -d' ' -f1)
[ "$sum" = "$C_API_SHA256" ] || { echo "c-api.h is niet die van Sherpa-ONNX $SHERPA_VERSION" >&2; exit 1; }

# Elk programma los bouwen en kopiëren: lukt arnet-kroko niet, dan komt arnet-parakeet er toch in (en andersom).
bouw() {
  prog=$1
  case "$(uname -s)" in
    Linux)
      cmake --build "$WORK" --target "$prog" -j 2 > "$WORK/$prog.log" 2>&1 && cp "$WORK/$prog" "$OUT/" && { strip "$OUT/$prog" || true; } ;;
    Darwin)
      cmake --build "$WORK" --target "$prog" -j 2 > "$WORK/$prog.log" 2>&1 && cp "$WORK/$prog" "$OUT/" && lipo -info "$OUT/$prog" ;;
    MINGW*|MSYS*|CYGWIN*)
      cmake --build "$WORK" --config Release --target "$prog" > "$WORK/$prog.log" 2>&1 && cp "$WORK/Release/$prog.exe" "$OUT/" ;;
  esac || { echo "Let op: $prog niet gebouwd (zie hieronder); de rest gaat door." >&2; tail -20 "$WORK/$prog.log" >&2 || true; }
}

case "$(uname -s)" in
  Linux)
    cmake -S "$SRC" -B "$WORK" -DCMAKE_BUILD_TYPE=Release > /dev/null ;;
  Darwin)
    # Eén programma voor Apple-chip en Intel, zoals de app (B66).
    cmake -S "$SRC" -B "$WORK" -DCMAKE_BUILD_TYPE=Release -DCMAKE_OSX_ARCHITECTURES="arm64;x86_64" -DCMAKE_OSX_DEPLOYMENT_TARGET=11.0 > /dev/null ;;
  MINGW*|MSYS*|CYGWIN*)
    cmake -S "$SRC" -B "$WORK" -A x64 -DCMAKE_POLICY_DEFAULT_CMP0091=NEW > /dev/null ;;
  *)
    echo "Onbekend systeem: $(uname -s)" >&2; exit 1 ;;
esac
bouw arnet-parakeet
bouw arnet-kroko
bouw arnet-vad
ls "$OUT"/arnet-parakeet* > /dev/null 2>&1 || ls "$OUT"/arnet-kroko* > /dev/null 2>&1 || ls "$OUT"/arnet-vad* > /dev/null 2>&1 || { echo "Niets gebouwd" >&2; exit 1; }
cp "$SRC/LICENSE-sherpa-onnx-c-api.txt" "$OUT/"
ls -l "$OUT"/arnet-* || true
