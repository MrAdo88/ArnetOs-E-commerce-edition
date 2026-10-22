#!/bin/sh
# Maakt een ondertekend APT-updatekanaal ("flat repository") van één of meer .deb-pakketten.
#   tools/publiceer-updates.sh <uitvoermap> <pakket.deb>...
# De ondertekensleutel moet in de keyring van GNUPGHOME staan (in GitHub: uit het geheim
# ARNET_APT_GPG_KEY). Vereist: apt-ftparchive (apt-utils), gpg.
set -e
OUT="$1"
[ -n "$OUT" ] && shift
[ -n "$OUT" ] && [ "$#" -gt 0 ] || { echo "Gebruik: $0 <uitvoermap> <pakket.deb>..." >&2; exit 1; }
mkdir -p "$OUT"
for deb in "$@"; do cp "$deb" "$OUT/"; done
FPR=$(gpg --batch --with-colons --list-secret-keys | awk -F: '/^fpr:/ {print $10; exit}')
[ -n "$FPR" ] || { echo "Geen ondertekensleutel gevonden" >&2; exit 1; }

cd "$OUT"
apt-ftparchive packages . > Packages
gzip -9kf Packages
apt-ftparchive \
	-o APT::FTPArchive::Release::Origin="ARNET OS" \
	-o APT::FTPArchive::Release::Label="ARNET OS" \
	-o APT::FTPArchive::Release::Suite="stable" \
	-o APT::FTPArchive::Release::Description="Updates voor ARNET OS" \
	release . > Release
rm -f InRelease Release.gpg
gpg --batch --yes --local-user "$FPR" --clearsign -o InRelease Release
gpg --batch --yes --local-user "$FPR" -abs -o Release.gpg Release
gpg --batch --export "$FPR" > arnet-os.gpg
cat > index.html <<'HTML'
<!doctype html><meta charset="utf-8"><title>ARNET OS updates</title>
<h1>ARNET OS updates</h1>
<p>Dit is het updatekanaal van ARNET OS. Computers met ARNET OS halen hier automatisch nieuwe versies op.</p>
HTML
touch .nojekyll
echo "Updatekanaal klaar in $OUT (ondertekend met $FPR)"
