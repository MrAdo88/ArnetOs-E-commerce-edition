#!/bin/sh
# Design Edition: GIMP, Inkscape en Krita in de taakbalk en de map Ontwerpen in elke nieuwe
# persoonlijke map (het Command Center toont daar je recente ontwerpen). Draait bij het
# bouwen van de Design Edition, of bij de Hybrid Edition tijdens de installatie (/usr/lib/arnet-os/kies-editie).
set -e

LAYOUT=/usr/share/plasma/look-and-feel/org.arnet.desktop/contents/layouts/org.kde.plasma.desktop-layout.js
# Na Dolphin: GIMP, Inkscape, Krita (in die volgorde)
for app in org.kde.krita org.inkscape.Inkscape gimp; do
	test -f "/usr/share/applications/$app.desktop" || { echo "$app.desktop ontbreekt" >&2; exit 1; }
	sed -i "s#^\( *\)\"applications:org.kde.dolphin.desktop\",#&\n\1\"applications:$app.desktop\",#" "$LAYOUT"
	grep -q "\"applications:$app.desktop\"," "$LAYOUT" || { echo "$app niet in de taakbalk gezet" >&2; exit 1; }
done

# Map voor ontwerpen, met een submap voor wat "Klaar voor web" maakt
mkdir -p /etc/skel/Ontwerpen/Klaar-voor-web
