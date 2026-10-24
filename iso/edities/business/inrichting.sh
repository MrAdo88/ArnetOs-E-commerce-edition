#!/bin/sh
# Business Edition: Thunderbird (mail en agenda) en LibreOffice Writer in de taakbalk, en printen
# en scannen klaar voor gebruik. Draait bij het bouwen van de Business Edition, of bij de Hybrid
# Edition tijdens de installatie (/usr/lib/arnet-os/kies-editie).
set -e

LAYOUT=/usr/share/plasma/look-and-feel/org.arnet.desktop/contents/layouts/org.kde.plasma.desktop-layout.js
# Thunderbird na Firefox, Writer vóór Calc
sed -i "s#^\( *\)\"applications:firefox-esr.desktop\",#&\n\1\"applications:thunderbird.desktop\",#" "$LAYOUT"
sed -i "s#^\( *\)\"applications:libreoffice-calc.desktop\"#\1\"applications:libreoffice-writer.desktop\",\n&#" "$LAYOUT"
for app in thunderbird libreoffice-writer; do
	test -f "/usr/share/applications/$app.desktop" || { echo "$app ontbreekt" >&2; exit 1; }
	grep -q "\"applications:$app.desktop\"" "$LAYOUT" || { echo "$app niet in de taakbalk gezet" >&2; exit 1; }
done

# Printen: de printerdienst start vanzelf (de installer zet de gebruiker al in de groep lpadmin)
systemctl enable cups.service
