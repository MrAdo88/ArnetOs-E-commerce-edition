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
export THEMA_NAAM THEMA_LICHT THEMA_ACHTERGROND THEMA_ACHTERGROND2 THEMA_ACCENT2 THEMA_MOTIEF
mkdir -p config/includes.chroot/etc/arnet-os
cat > config/includes.chroot/etc/arnet-os/editie <<INFO
# Welke ARNET OS-editie dit is. Gemaakt door iso/build.sh; gelezen door het Command Center.
ID=$EDITIE_ID
NAAM="$EDITIE_NAAM"
VERSIE=$ARNET_VERSIE
INFO
# Thema van de editie (gelezen door /usr/libexec/arnet-os/thema-toepassen)
thema_bestand() {
	printf '# Thema van de editie. Gemaakt door iso/build.sh (Hybrid: door kies-editie).\n'
	printf 'THEMA_NAAM="%s"\nTHEMA_LICHT=%s\nTHEMA_ACCENT="%s"\n' "$THEMA_NAAM" "${THEMA_LICHT:-0}" "$EDITIE_ACCENT"
}
thema_bestand > config/includes.chroot/etc/arnet-os/thema
# Eigen bouwstappen van de editie (hooks/*.hook.chroot, bijv. een programma uit een andere
# pakketbron) en de inrichting (inrichting.sh: taakbalk, mappen, diensten). Die van een vorige bouw
# eerst weg. Ze draaien na de basisstappen.
rm -f config/hooks/live/0600-editie-* config/hooks/live/0610-editie-*
rm -rf config/includes.chroot/usr/lib/arnet-os/edities config/includes.chroot/usr/lib/arnet-os/kies-editie \
	config/includes.chroot/etc/arnet-os/hybride.conf config/includes.chroot/usr/share/arnet-os/themas
if [ "${EDITIE_HYBRIDE:-0}" = 1 ]; then
	# Hybrid: de programma's en bouwstappen van álle edities; de inrichting draait pas in de installer
	# voor de gekozen editie (/usr/lib/arnet-os/kies-editie, zie edities/hybrid).
	DOEL=config/includes.chroot/usr/lib/arnet-os/edities
	mkdir -p "$DOEL"
	EDITIES=""
	for id in e-commerce creators developer marketing business design education media; do
		bron="edities/$id"
		[ -f "$bron/editie.conf" ] || { echo "Fout: editie $id ontbreekt voor de Hybrid Edition." >&2; exit 1; }
		[ -f "$bron/scherm.png" ] || { echo "Fout: $bron/scherm.png ontbreekt (keuzepagina)." >&2; exit 1; }
		EDITIES="$EDITIES $id"
		mkdir -p "$DOEL/$id"
		cp "$bron/editie.conf" "$DOEL/$id/editie.conf"
		cp "$bron/pakketten.list.chroot" "$DOEL/$id/pakketten.list"
		cp "$bron/scherm.png" "$DOEL/$id/scherm.png"
		for f in inrichting.sh niet-gekozen.sh; do
			if [ -e "$bron/$f" ]; then install -m 755 "$bron/$f" "$DOEL/$id/$f"; fi
		done
		for hook in "$bron"/hooks/*.hook.chroot; do
			if [ -e "$hook" ]; then cp "$hook" "config/hooks/live/0600-editie-$id-$(basename "$hook")"; fi
		done
	done
	# Pakketten van de basis: blijven altijd staan
	cat config/package-lists/[0-4]*.list.chroot > "$DOEL/basis.list"
	grep -hv '^\s*#' edities/*/pakketten.list.chroot | tr -s ' \t' '\n' | sed '/^$/d' | sort -u \
		> config/package-lists/50-editie.list.chroot
	install -m 755 "edities/$EDITIE/kies-editie" config/includes.chroot/usr/lib/arnet-os/kies-editie
	# Het thema van elke editie (achtergronden, logo, opstartlogo) en het thema-bestand; kies-editie
	# kopieert dat van de gekozen editie over het systeem
	THEMAS=config/includes.chroot/usr/share/arnet-os/themas
	for id in $EDITIES; do
		( set -a; . "edities/$id/editie.conf"; set +a
		  ARNET_THEMA_UITVOER="$(pwd)/$THEMAS/$id" python3 ../branding/generate.py
		  thema_bestand > "$THEMAS/$id/thema" )
	done
	printf 'EDITIES="%s"\nSTANDAARD=%s\n' "${EDITIES# }" "$EDITIE_STANDAARD" > config/includes.chroot/etc/arnet-os/hybride.conf
	for hook in "edities/$EDITIE"/hooks/*.hook.chroot; do
		if [ -e "$hook" ]; then cp "$hook" "config/hooks/live/0610-editie-$(basename "$hook")"; fi
	done
else
	cp "edities/$EDITIE/pakketten.list.chroot" config/package-lists/50-editie.list.chroot
	for hook in "edities/$EDITIE"/hooks/*.hook.chroot; do
		[ -e "$hook" ] || continue
		cp "$hook" "config/hooks/live/0600-editie-$(basename "$hook")"
	done
	if [ -e "edities/$EDITIE/inrichting.sh" ]; then
		cp "edities/$EDITIE/inrichting.sh" config/hooks/live/0610-editie-inrichting.hook.chroot
	fi
fi
# Zijbalk van de installer: donker in de themakleur (bij een licht thema het donkere grijs van het inlogscherm)
if [ "${THEMA_LICHT:-0}" = 1 ]; then ZIJBALK="#202223"; else ZIJBALK="${THEMA_ACHTERGROND2:-#0E1530}"; fi
sed -e "s|@VERSIE@|$ARNET_VERSIE|g" -e "s|@EDITIE_NAAM@|$EDITIE_NAAM|g" -e "s|@ACCENT@|$EDITIE_ACCENT|g" \
	-e "s|@ZIJBALK@|$ZIJBALK|g" \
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
