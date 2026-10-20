#!/bin/sh
# Bouwt de ARNET OS-ISO. Draai als root op Debian 13 (of een Debian/Ubuntu-systeem
# met de live-build-versie uit Debian 13).
#
#   sudo ./iso/build.sh          # bouwen (gebruikt de pakketcache van vorige keer)
#   sudo ./iso/build.sh --clean  # eerst alles opruimen, daarna bouwen
set -e

cd "$(dirname "$0")"

if [ "$(id -u)" -ne 0 ]; then
	echo "Fout: dit script moet als root draaien (gebruik sudo)." >&2
	exit 1
fi

missing=""
for cmd in lb debootstrap rsvg-convert python3 xorriso mksquashfs; do
	command -v "$cmd" >/dev/null 2>&1 || missing="$missing $cmd"
done
if [ -n "$missing" ]; then
	echo "Fout: ontbrekende programma's:$missing" >&2
	echo "Installeer op Debian: apt install live-build debootstrap librsvg2-bin python3 xorriso squashfs-tools fonts-inter" >&2
	exit 1
fi

if ! ls config/packages.chroot/arnet-command-center_*.deb >/dev/null 2>&1; then
	echo "Fout: het ARNET Command Center-pakket ontbreekt." >&2
	echo "Bouw het eerst (zonder sudo): ./apps/command-center/build-deb.sh" >&2
	exit 1
fi

if [ "$1" = "--clean" ]; then
	lb clean --purge
fi

python3 ../branding/generate.py
chmod +x auto/* config/hooks/live/*

lb clean
lb config
lb build

if ! ls *.iso >/dev/null 2>&1; then
	echo "Fout: de bouw is mislukt, er is geen ISO gemaakt. Bekijk de meldingen hierboven." >&2
	exit 1
fi

mkdir -p out
for iso in *.iso; do
	mv "$iso" out/
	(cd out && sha256sum "$iso" > "$iso.sha256")
	echo "Klaar: iso/out/$iso"
done
