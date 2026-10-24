#!/bin/sh
# Developer Edition: databases standaard uit, map Projecten, VSCodium in de favorieten en de taakbalk.
# VSCodium zelf wordt bij het bouwen geïnstalleerd (hooks/vscodium.hook.chroot). Draait bij het
# bouwen van de Developer Edition, of bij de Hybrid Edition tijdens de installatie
# (/usr/lib/arnet-os/kies-editie).
set -e

# Naam van het menu-item (nu com.visualstudio.CodeOSS.desktop; was codium.desktop): het item dat VSCodium
# start, niet de link-afhandelaar.
CODIUM_DESKTOP=$(grep -l '^Exec=/usr/share/codium/codium' /usr/share/applications/*.desktop | grep -v -i urlhandler | head -1)
[ -n "$CODIUM_DESKTOP" ] || { echo "Menu-item van VSCodium niet gevonden" >&2; exit 1; }
CODIUM_DESKTOP=$(basename "$CODIUM_DESKTOP")

# Databases niet automatisch starten (scheelt geheugen); starten met: sudo systemctl start <naam>
for svc in postgresql mariadb redis-server; do
	systemctl disable "$svc" 2>/dev/null || true
done

# Map voor projecten in elke nieuwe persoonlijke map; het Command Center toont wat erin staat
mkdir -p /etc/skel/Projecten

# VSCodium als tweede favoriet in het startmenu (na het Command Center)
KMAIN=/usr/share/plasma/plasmoids/org.kde.plasma.kickoff/contents/config/main.xml
sed -i "s#arnet-command-center.desktop,preferred://browser,#arnet-command-center.desktop,$CODIUM_DESKTOP,preferred://browser,#" "$KMAIN"
grep -q "arnet-command-center.desktop,$CODIUM_DESKTOP," "$KMAIN" || { echo "VSCodium niet in de favorieten gezet" >&2; exit 1; }

# En in de taakbalk, na Dolphin
LAYOUT=/usr/share/plasma/look-and-feel/org.arnet.desktop/contents/layouts/org.kde.plasma.desktop-layout.js
sed -i "s#^\( *\)\"applications:org.kde.dolphin.desktop\",#&\n\1\"applications:$CODIUM_DESKTOP\",#" "$LAYOUT"
grep -q "\"applications:$CODIUM_DESKTOP\"," "$LAYOUT" || { echo "VSCodium niet in de taakbalk gezet" >&2; exit 1; }
