#!/usr/bin/env bash
# Bouwt whisper.cpp (MIT) voor ARNET Desktop (B83): spraak naar tekst op Windows, macOS en Linux.
# Zelfde vaste versie als third_party/whisper/build.sh. Uitvoer: apps/command-center/src-tauri/whisper-bundle/
#   Linux:   whisper-cli-avx2 en whisper-cli-basis (ARNET kiest zelf), statisch, zonder OpenMP
#   Windows: whisper-cli-avx2.exe en whisper-cli-basis.exe, met de C-runtime erin (geen extra DLL's)
#   macOS:   whisper-cli, één universeel programma (Apple Silicon + Intel), zonder Metal
#   Overal ook whisper-server (B176) in dezelfde varianten: houdt het taalmodel geladen voor gesprekken
#   met ARIA en luistert alleen op 127.0.0.1. Ontbreekt hij, dan gebruikt ARNET whisper-cli.
# Vereist: git, cmake en een C++-compiler (op GitHub Actions aanwezig).
set -euo pipefail

VERSION=v1.9.5
COMMIT=d1be6fd

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT="$ROOT/apps/command-center/src-tauri/whisper-bundle"
WORK="${RUNNER_TEMP:-/tmp}/arnet-whisper"
rm -rf "$OUT" "$WORK"
mkdir -p "$OUT" "$WORK"

case "$(uname -s)" in
  Linux)
    sh "$ROOT/third_party/whisper/build.sh"
    cp "$ROOT/third_party/whisper/out/whisper-cli-avx2" "$ROOT/third_party/whisper/out/whisper-cli-basis" \
       "$ROOT/third_party/whisper/out/whisper-server-avx2" "$ROOT/third_party/whisper/out/whisper-server-basis" "$OUT/"
    cp "$ROOT/third_party/whisper/out/LICENSE" "$OUT/LICENSE-whisper.cpp.txt"
    ls -l "$OUT"
    exit 0
    ;;
esac

git clone --quiet --depth 1 --branch "$VERSION" https://github.com/ggml-org/whisper.cpp "$WORK/src"
[ "$(git -C "$WORK/src" rev-parse --short=7 HEAD)" = "$COMMIT" ] || { echo "Onverwachte commit voor $VERSION" >&2; exit 1; }
COMMON=(-DCMAKE_BUILD_TYPE=Release -DBUILD_SHARED_LIBS=OFF -DWHISPER_BUILD_TESTS=OFF -DWHISPER_BUILD_SERVER=ON
        -DWHISPER_SDL2=OFF -DGGML_NATIVE=OFF -DGGML_OPENMP=OFF)

case "$(uname -s)" in
  MINGW*|MSYS*|CYGWIN*)
    build_win() {
      name=$1; shift
      cmake -S "$WORK/src" -B "$WORK/build-$name" -A x64 "${COMMON[@]}" \
        -DCMAKE_POLICY_DEFAULT_CMP0091=NEW -DCMAKE_MSVC_RUNTIME_LIBRARY=MultiThreaded "$@"
      cmake --build "$WORK/build-$name" --config Release --target whisper-cli whisper-server -j 4
      cp "$WORK/build-$name/bin/Release/whisper-cli.exe" "$OUT/whisper-cli-$name.exe"
      cp "$WORK/build-$name/bin/Release/whisper-server.exe" "$OUT/whisper-server-$name.exe"
    }
    build_win avx2 -DGGML_AVX=ON -DGGML_AVX2=ON -DGGML_FMA=ON -DGGML_F16C=ON
    build_win basis -DGGML_AVX=OFF -DGGML_AVX2=OFF -DGGML_FMA=OFF -DGGML_F16C=OFF
    ;;
  Darwin)
    build_mac() {
      arch=$1; shift
      cmake -S "$WORK/src" -B "$WORK/build-$arch" "${COMMON[@]}" -DGGML_METAL=OFF \
        -DCMAKE_OSX_ARCHITECTURES="$arch" -DCMAKE_OSX_DEPLOYMENT_TARGET=11.0 "$@"
      cmake --build "$WORK/build-$arch" --target whisper-cli whisper-server -j "$(sysctl -n hw.ncpu)"
    }
    build_mac arm64
    build_mac x86_64 -DCMAKE_SYSTEM_PROCESSOR=x86_64 -DGGML_AVX=ON -DGGML_AVX2=ON -DGGML_FMA=ON -DGGML_F16C=ON
    lipo -create "$WORK/build-arm64/bin/whisper-cli" "$WORK/build-x86_64/bin/whisper-cli" -output "$OUT/whisper-cli"
    lipo -create "$WORK/build-arm64/bin/whisper-server" "$WORK/build-x86_64/bin/whisper-server" -output "$OUT/whisper-server"
    strip "$OUT/whisper-cli" "$OUT/whisper-server" || true
    lipo -info "$OUT/whisper-cli"
    lipo -info "$OUT/whisper-server"
    ;;
  *)
    echo "Onbekend systeem: $(uname -s)" >&2; exit 1 ;;
esac
cp "$WORK/src/LICENSE" "$OUT/LICENSE-whisper.cpp.txt"
ls -l "$OUT"
