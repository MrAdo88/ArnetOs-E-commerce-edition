#!/bin/sh
# Maakt eenmalig de sleutels voor het ARNET-updatekanaal. Draai dit op je EIGEN computer:
#   - in ARNET OS of een andere Linux: open Konsole/Terminal en typ  sh maak-updatesleutels.sh
#   - in Windows: in "Git Bash" (komt mee met Git voor Windows): sh maak-updatesleutels.sh
#
# Het maakt twee sleutels:
#   1. Een ONDERTEKENSLEUTEL (GPG): daarmee onderteken je elke update. Computers met ARNET OS
#      installeren alleen updates met deze handtekening.
#   2. Een SCHRIJFSLEUTEL (SSH): daarmee mag GitHub nieuwe updates in je update-repository zetten.
#
# De geheime delen plak je zelf in GitHub (zie docs/UPDATES-INSTELLEN.md). Ze gaan nooit via de chat.
set -e

DIR="${ARNET_SLEUTELMAP:-$HOME/arnet-update-sleutels}"
if [ -e "$DIR" ]; then
	echo "De map $DIR bestaat al. Verplaats of verwijder hem eerst (er staan misschien al sleutels in)." >&2
	exit 1
fi
command -v gpg >/dev/null || { echo "gpg ontbreekt. ARNET OS en Git Bash hebben het standaard." >&2; exit 1; }
command -v ssh-keygen >/dev/null || { echo "ssh-keygen ontbreekt. ARNET OS en Git Bash hebben het standaard." >&2; exit 1; }

mkdir -p "$DIR"
chmod 700 "$DIR"
GNUPGHOME="$DIR/.gnupg"
export GNUPGHOME
mkdir -p "$GNUPGHOME"
chmod 700 "$GNUPGHOME"

# Ondertekensleutel: Ed25519, 10 jaar geldig, zonder wachtwoord (GitHub moet er zelf mee kunnen
# tekenen; daar staat hij versleuteld als geheim).
gpg --batch --quiet --passphrase '' --quick-generate-key "ARNET OS updates <updates@arnet-os.invalid>" ed25519 sign 10y
FPR=$(gpg --batch --with-colons --list-secret-keys | awk -F: '/^fpr:/ {print $10; exit}')
gpg --batch --armor --export-secret-keys "$FPR" > "$DIR/3-geheim-ARNET_APT_GPG_KEY.txt"
gpg --batch --armor --export "$FPR" > "$DIR/publieke-ondertekensleutel.asc"

# Schrijfsleutel voor de update-repository (deploy key).
ssh-keygen -q -t ed25519 -N '' -C "arnet-os-updates" -f "$DIR/schrijfsleutel"
mv "$DIR/schrijfsleutel" "$DIR/2-geheim-ARNET_UPDATES_DEPLOY_KEY.txt"
mv "$DIR/schrijfsleutel.pub" "$DIR/1-openbaar-deploy-key.txt"

cat > "$DIR/LEESMIJ.txt" <<INFO
ARNET-updatesleutels, gemaakt op $(date '+%d-%m-%Y %H:%M').
Vingerafdruk ondertekensleutel: $FPR

1-openbaar-deploy-key.txt             -> update-repository: Settings > Deploy keys (met "Allow write access")
2-geheim-ARNET_UPDATES_DEPLOY_KEY.txt -> ARNET-repository: Settings > Secrets and variables > Actions
3-geheim-ARNET_APT_GPG_KEY.txt        -> ARNET-repository: Settings > Secrets and variables > Actions

Bewaar een kopie van deze map op een USB-stick op een veilige plek. Raak je de ondertekensleutel
kwijt, dan moeten alle computers met ARNET OS een nieuwe sleutel krijgen.
Verwijder de map van deze computer als alles in GitHub staat en je een kopie hebt.
INFO

echo
echo "Klaar. De sleutels staan in: $DIR"
echo "Vingerafdruk ondertekensleutel: $FPR"
echo "Volg nu docs/UPDATES-INSTELLEN.md vanaf stap 3."
