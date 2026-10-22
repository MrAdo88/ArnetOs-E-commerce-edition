#!/bin/sh
# Bouwt de ARNET OS-ISO. Draai als root op Debian 13 (of een Debian/Ubuntu-systeem
# met de live-build-versie uit Debian 13).
#
#   sudo ./iso/build.sh                         # E-commerce Edition (met de pakketcache van vorige keer)
#   sudo ./iso/build.sh --clean                 # eerst alles opruimen, daarna bouwen
#   sudo ARNET_EDITIE=<editie> ./iso/build.sh   # een andere editie (een map in iso/edities/)
set -e

cd "$(dirname "$0")"

EDITIE="${ARNET_EDITIE:-e-commerce}"
case "$EDITIE" in *[!a-z0-9-]*|"") echo "Fout: ongeldige editie '$EDITIE'." >&2; exit 1 ;; esac
if [ ! -f "edities/$EDITIE/editie.conf" ]; then
	echo "Fout: editie '$EDITIE' bestaat niet. Beschikbaar: $(ls edities | tr '\n' ' ')" >&2
	exit 1
fi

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

# Editie klaarzetten: naam, versie, extra programma's en installer-teksten.
# shellcheck disable=SC1090
. "./edities/$EDITIE/editie.conf"
ARNET_VERSIE=$(cat VERSIE)
EDITIE_ACCENT="${EDITIE_ACCENT:-#14E0B5}"
export ARNET_VERSIE EDITIE_ID EDITIE_NAAM EDITIE_LABEL EDITIE_ACCENT
mkdir -p config/includes.chroot/etc/arnet-os
cat > config/includes.chroot/etc/arnet-os/editie <<INFO
# Welke ARNET OS-editie dit is. Gemaakt door iso/build.sh; gelezen door het Command Center.
ID=$EDITIE_ID
NAAM="$EDITIE_NAAM"
VERSIE=$ARNET_VERSIE
INFO
cp "edities/$EDITIE/pakketten.list.chroot" config/package-lists/50-editie.list.chroot
# Eigen bouwstappen van de editie (bijv. een programma uit een andere pakketbron); die van een
# vorige bouw eerst weg. Ze draaien na de basisstappen.
rm -f config/hooks/live/0600-editie-*
for hook in "edities/$EDITIE"/hooks/*.hook.chroot; do
	[ -e "$hook" ] || continue
	cp "$hook" "config/hooks/live/0600-editie-$(basename "$hook")"
done
sed -e "s|@VERSIE@|$ARNET_VERSIE|g" -e "s|@EDITIE_NAAM@|$EDITIE_NAAM|g" -e "s|@ACCENT@|$EDITIE_ACCENT|g" \
	config/includes.chroot/etc/calamares/branding/arnet/branding.desc.in \
	> config/includes.chroot/etc/calamares/branding/arnet/branding.desc
echo "Editie: ARNET OS $ARNET_VERSIE $EDITIE_NAAM"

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
