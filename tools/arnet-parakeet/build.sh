#!/usr/bin/env bash
# Bouwt arnet-parakeet (B373) voor de Desktop-release, naast de meegeleverde whisper (zelfde uitvoermap).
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

case "$(uname -s)" in
  Linux)
    cmake -S "$SRC" -B "$WORK" -DCMAKE_BUILD_TYPE=Release > /dev/null
    cmake --build "$WORK" -j 2 > /dev/null
    cp "$WORK/arnet-parakeet" "$WORK/arnet-kroko" "$OUT/"
    strip "$OUT/arnet-parakeet" "$OUT/arnet-kroko" || true
    ;;
  Darwin)
    # Eén programma voor Apple-chip en Intel, zoals de app (B66).
    cmake -S "$SRC" -B "$WORK" -DCMAKE_BUILD_TYPE=Release -DCMAKE_OSX_ARCHITECTURES="arm64;x86_64" -DCMAKE_OSX_DEPLOYMENT_TARGET=11.0 > /dev/null
    cmake --build "$WORK" -j 2 > /dev/null
    cp "$WORK/arnet-parakeet" "$WORK/arnet-kroko" "$OUT/"
    lipo -info "$OUT/arnet-parakeet"
    ;;
  MINGW*|MSYS*|CYGWIN*)
    cmake -S "$SRC" -B "$WORK" -A x64 -DCMAKE_POLICY_DEFAULT_CMP0091=NEW > /dev/null
    cmake --build "$WORK" --config Release > /dev/null
    cp "$WORK/Release/arnet-parakeet.exe" "$WORK/Release/arnet-kroko.exe" "$OUT/"
    ;;
  *)
    echo "Onbekend systeem: $(uname -s)" >&2; exit 1 ;;
esac
cp "$SRC/LICENSE-sherpa-onnx-c-api.txt" "$OUT/"
ls -l "$OUT"/arnet-parakeet* "$OUT"/arnet-kroko*
