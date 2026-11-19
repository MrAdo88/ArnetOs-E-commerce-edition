#!/bin/sh
# Bouwt whisper.cpp (MIT-licentie) voor de ondertitels van de Video-agent. Debian 13 heeft whisper.cpp
# nog niet als pakket, dus bouwen we het zelf, op een vaste versie.
#
# Twee varianten: een snelle voor processors met AVX2 (vrijwel alle pc's vanaf 2013) en een veilige
# basisversie voor oudere processors. ARNET kiest bij gebruik zelf de juiste.
# Zonder OpenMP en statisch gelinkt, zodat er geen extra bibliotheken nodig zijn.
#
# Met ARNET_WHISPER_VULKAN=1 (Desktop-bouw, B182) ook whisper-server-vulkan: spraakherkenning op de
# videokaart. Vereist dan ook de Vulkan-ontwikkelbestanden en glslc; ontbreken die of mislukt het
# bouwen, dan gaat de rest gewoon door zonder die variant (ARNET valt dan terug op de processor).
#
# Vereist: git, cmake, g++. Uitvoer: third_party/whisper/out/
set -e

VERSION=v1.9.5
COMMIT=d1be6fd

cd "$(dirname "$0")"
OUT="$PWD/out"
VULKAN="${ARNET_WHISPER_VULKAN:-0}"
if [ -x "$OUT/whisper-cli-avx2" ] && [ -x "$OUT/whisper-cli-basis" ] && [ -x "$OUT/whisper-server-avx2" ] && [ -x "$OUT/whisper-server-basis" ] \
   && { [ "$VULKAN" != 1 ] || [ -x "$OUT/whisper-server-vulkan" ]; } && [ "$(cat "$OUT/VERSION" 2>/dev/null)" = "$VERSION" ]; then
    echo "whisper.cpp $VERSION staat al klaar in $OUT"
    exit 0
fi

rm -rf src
git clone --quiet --depth 1 --branch "$VERSION" https://github.com/ggml-org/whisper.cpp src
[ "$(git -C src rev-parse --short=7 HEAD)" = "$COMMIT" ] || { echo "Onverwachte commit voor $VERSION" >&2; exit 1; }

build() {
    name=$1; shift
    cmake -S src -B "build-$name" -DCMAKE_BUILD_TYPE=Release -DBUILD_SHARED_LIBS=OFF \
        -DWHISPER_BUILD_TESTS=OFF -DWHISPER_BUILD_SERVER=ON -DWHISPER_SDL2=OFF \
        -DGGML_NATIVE=OFF -DGGML_OPENMP=OFF "$@" > /dev/null
    # whisper-server (B177): houdt het taalmodel geladen voor gesprekken met ARIA (alleen 127.0.0.1).
    cmake --build "build-$name" --target whisper-cli whisper-server -j "$(nproc)" > /dev/null
    cp "build-$name/bin/whisper-cli" "$OUT/whisper-cli-$name"
    cp "build-$name/bin/whisper-server" "$OUT/whisper-server-$name"
    strip "$OUT/whisper-cli-$name" "$OUT/whisper-server-$name"
}

mkdir -p "$OUT"
build avx2 -DGGML_AVX=ON -DGGML_AVX2=ON -DGGML_FMA=ON -DGGML_F16C=ON
build basis -DGGML_AVX=OFF -DGGML_AVX2=OFF -DGGML_FMA=OFF -DGGML_F16C=OFF
if [ "$VULKAN" = 1 ]; then
    mkdir -p build-vulkan
    # Alleen de server (gesprekken met ARIA); AVX2 voor wat er op de processor blijft.
    if cmake -S src -B build-vulkan -DCMAKE_BUILD_TYPE=Release -DBUILD_SHARED_LIBS=OFF -DWHISPER_BUILD_TESTS=OFF \
            -DWHISPER_BUILD_SERVER=ON -DWHISPER_SDL2=OFF -DGGML_NATIVE=OFF -DGGML_OPENMP=OFF \
            -DGGML_AVX=ON -DGGML_AVX2=ON -DGGML_FMA=ON -DGGML_F16C=ON -DGGML_VULKAN=ON > build-vulkan/bouw.log 2>&1 \
       && cmake --build build-vulkan --target whisper-server -j "$(nproc)" >> build-vulkan/bouw.log 2>&1; then
        cp build-vulkan/bin/whisper-server "$OUT/whisper-server-vulkan"
        strip "$OUT/whisper-server-vulkan"
    else
        echo "Let op: Vulkan-variant niet gebouwd (zie build-vulkan/bouw.log); spraak blijft op de processor." >&2
        tail -20 build-vulkan/bouw.log >&2 || true
    fi
fi
cp src/LICENSE "$OUT/LICENSE"
echo "$VERSION" > "$OUT/VERSION"
echo "Klaar: $(ls "$OUT")"
