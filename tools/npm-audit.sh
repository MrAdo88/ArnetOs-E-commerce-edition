#!/bin/sh
# npm audit voor het Command Center, bestand tegen storingen bij npm zelf.
# - Kwetsbaarheden gevonden → fout (CI wordt rood), zoals altijd.
# - Audit-server van npm onbereikbaar (bijv. 503) → 3 keer proberen; lukt het dan nog niet, dan een
#   duidelijke waarschuwing in GitHub en verder. Een storing bij npm mag niet elke PR blokkeren.
cd "$(dirname "$0")/../apps/command-center" || exit 1
i=1
while :; do
	out=$(npm audit --omit=dev 2>&1)
	rc=$?
	echo "$out"
	[ $rc -eq 0 ] && exit 0
	if ! echo "$out" | grep -q "audit endpoint returned an error"; then
		exit $rc
	fi
	if [ $i -ge 3 ]; then
		echo "::warning title=npm audit overgeslagen::De audit-server van npm was 3 keer onbereikbaar (storing bij npm). cargo audit en de tests zijn wel gedraaid."
		exit 0
	fi
	echo "Audit-server van npm onbereikbaar; over ${NPM_AUDIT_WACHT:-60} seconden opnieuw ($i/3)."
	sleep "${NPM_AUDIT_WACHT:-60}"
	i=$((i + 1))
done
