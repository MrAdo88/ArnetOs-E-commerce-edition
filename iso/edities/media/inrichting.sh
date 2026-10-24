#!/bin/sh
# Media Edition: Audacity, Ardour en Kdenlive in de taakbalk en de map Producties in elke nieuwe
# persoonlijke map (het Command Center toont daar je recente opnames en zet "Podcast klaar"-MP3's in
# Producties/Klaar). Draait bij het bouwen van de Media Edition,
# of bij de Hybrid Edition tijdens de installatie (/usr/lib/arnet-os/kies-editie).
set -e

LAYOUT=/usr/share/plasma/look-and-feel/org.arnet.desktop/contents/layouts/org.kde.plasma.desktop-layout.js
# Na Dolphin: Audacity, Ardour, Kdenlive (in die volgorde)
for app in org.kde.kdenlive ardour audacity; do
	test -f "/usr/share/applications/$app.desktop" || { echo "$app.desktop ontbreekt" >&2; exit 1; }
	sed -i "s#^\( *\)\"applications:org.kde.dolphin.desktop\",#&\n\1\"applications:$app.desktop\",#" "$LAYOUT"
	grep -q "\"applications:$app.desktop\"," "$LAYOUT" || { echo "$app niet in de taakbalk gezet" >&2; exit 1; }
done

# Map voor producties, met een submap voor wat "Podcast klaar" maakt
mkdir -p /etc/skel/Producties/Klaar
