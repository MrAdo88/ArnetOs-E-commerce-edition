#!/bin/sh
# Alleen bij de Hybrid Edition: als een andere editie dan Developer gekozen is, de VSCodium-pakketbron
# weghalen en VSCodium laten opruimen (/usr/lib/arnet-os/kies-editie doet daarna autoremove).
set -e
rm -f /etc/apt/sources.list.d/vscodium.sources /etc/apt/preferences.d/vscodium /usr/share/keyrings/vscodium.asc
if dpkg-query -W -f='${db:Status-Status}' codium 2>/dev/null | grep -q installed; then
	apt-mark auto codium >/dev/null
fi
