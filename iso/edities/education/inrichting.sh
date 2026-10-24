#!/bin/sh
# Education Edition: Impress, OBS Studio en Xournal++ in de taakbalk en de map Lessen in elke nieuwe
# persoonlijke map (het Command Center toont daar je recente lesmateriaal en zet hand-outs en
# QR-codes in Lessen/Hand-outs). Draait bij het bouwen van de Education Edition,
# of bij de Hybrid Edition tijdens de installatie (/usr/lib/arnet-os/kies-editie).
set -e

LAYOUT=/usr/share/plasma/look-and-feel/org.arnet.desktop/contents/layouts/org.kde.plasma.desktop-layout.js
# Na Dolphin: Impress, OBS Studio, Xournal++ (in die volgorde)
for app in com.github.xournalpp.xournalpp com.obsproject.Studio libreoffice-impress; do
	test -f "/usr/share/applications/$app.desktop" || { echo "$app.desktop ontbreekt" >&2; exit 1; }
	sed -i "s#^\( *\)\"applications:org.kde.dolphin.desktop\",#&\n\1\"applications:$app.desktop\",#" "$LAYOUT"
	grep -q "\"applications:$app.desktop\"," "$LAYOUT" || { echo "$app niet in de taakbalk gezet" >&2; exit 1; }
done

# Map voor lesmateriaal, met een submap voor hand-outs en QR-codes
mkdir -p /etc/skel/Lessen/Hand-outs
