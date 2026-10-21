#!/bin/sh
# Bouwt het ARNET Command Center + agent-runtime (arnet-agentd) als .deb en zet het klaar voor de ISO
# (iso/config/packages.chroot/). Draai als gewone gebruiker, niet met sudo.
#
# Vereist: Node.js 22+, Rust (rustup), en op Debian/Ubuntu:
#   apt install libwebkit2gtk-4.1-dev build-essential libssl-dev librsvg2-dev libdbus-1-dev cmake git ffmpeg
set -e

cd "$(dirname "$0")"

# whisper.cpp voor de ondertitels (zelf gebouwd; Debian 13 heeft het nog niet als pakket)
../../third_party/whisper/build.sh

# Gedeelde kern en agent-runtime: testen en bouwen
(cd ../../crates/arnet-core && cargo test)
(cd ../../runtime && cargo build --release)

npm ci
npm test
(cd src-tauri && cargo test)
npx tauri build --bundles deb

DEST=../../iso/config/packages.chroot
mkdir -p "$DEST"
rm -f "$DEST"/arnet-command-center_*.deb
cp src-tauri/target/release/bundle/deb/arnet-command-center_*_amd64.deb "$DEST"/
echo "Klaar: $(ls "$DEST"/arnet-command-center_*.deb)"
