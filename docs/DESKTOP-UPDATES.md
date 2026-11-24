# Automatische updates van ARNET Desktop instellen (eenmalig, ±10 minuten, kan op je iPhone)

Hierna meldt ARNET Desktop zelf dat er een nieuwe versie is. Met **Instellingen → Updates → Nu
installeren** wordt die gedownload, gecontroleerd en geïnstalleerd; daarna start ARNET opnieuw.

**Hoe het werkt (B56)**
- Je broncode blijft in je privé-repository.
- De installers komen in de openbare repository `arnet-os-updates`, in de map `desktop/`
  (https://mrado88.github.io/arnet-os-updates/desktop/latest.json). Dat is hetzelfde
  updatekanaal als ARNET OS; dat deel blijft gewoon werken.
- Elke update is **ondertekend** met een eigen sleutel. De app installeert alleen een update met een
  geldige handtekening.
- Installeren gebeurt nooit vanzelf: altijd pas na jouw klik.
- **Linux `.deb`** kan zichzelf niet bijwerken; daar meldt ARNET de nieuwe versie met de downloadlink.
  Windows, macOS en de Linux-`.AppImage` werken wel automatisch.

## Stap 1 — Tijdelijk token maken (Safari, niet de GitHub-app)

1. Ga naar [github.com/settings/personal-access-tokens/new](https://github.com/settings/personal-access-tokens/new).
2. **Token name**: `ARNET desktop-sleutel (tijdelijk)`
3. **Expiration**: **7 days**.
4. **Repository access**: **Only select repositories** → kies alleen `ArnetOs-E-commerce-edition`.
5. **Permissions** → **Repository permissions** → **Secrets** → **Read and write**.
6. Tik op **Generate token** (twee keer) en kopieer het token (begint met `github_pat_`).

> Het token is geheim: plak het alleen in stap 2, nergens anders (ook niet in de chat).

## Stap 2 — Token als geheim opslaan

1. Ga naar [de geheimen van ArnetOs-E-commerce-edition](https://github.com/MrAdo88/ArnetOs-E-commerce-edition/settings/secrets/actions).
2. Bestaat `ARNET_SETUP_TOKEN` al (van het updatekanaal van ARNET OS)? Tik dan op het potloodje en
   plak het nieuwe token. Anders: **New repository secret** → **Name** `ARNET_SETUP_TOKEN` →
   plak het token → **Add secret**.

## Stap 3 — Sleutel laten maken

1. Ga naar [Actions → Desktop-updatesleutel maken](https://github.com/MrAdo88/ArnetOs-E-commerce-edition/actions/workflows/desktop-updatesleutel.yml).
2. Tik op **Run workflow** en dan op de groene knop **Run workflow**.
3. Wacht een minuut en ververs. Een groen vinkje = klaar ("Desktop-updatesleutel gemaakt ✅").
   Daar staat ook de **openbare** sleutel (die is niet geheim).

## Stap 4 — Token weer verwijderen

1. [Je tokens](https://github.com/settings/personal-access-tokens) → `ARNET desktop-sleutel (tijdelijk)` → **Delete**.
2. [De geheimen](https://github.com/MrAdo88/ArnetOs-E-commerce-edition/settings/secrets/actions) → `ARNET_SETUP_TOKEN` verwijderen.

Controleren: bij de geheimen staat nu `TAURI_SIGNING_PRIVATE_KEY`.

## Stap 5 — Claude laten weten dat het klaar is

Zeg in de chat "sleutel is gemaakt". Claude zet de openbare sleutel in de app (die mag in de code)
en brengt na jouw akkoord een nieuwe versie uit. **Die eerste versie installeer je nog één keer met
de hand**; daarna komen updates vanzelf.

## Goed om te weten

- Raak je de sleutel kwijt of vervang je hem, dan kunnen geïnstalleerde apps nieuwe updates niet meer
  controleren en moet je één keer opnieuw met de hand installeren.
- Updates staan in een openbare map: iedereen kan de installers downloaden (net als nu bij een
  release). Er staan geen gegevens of sleutels in.

## Grote updatebestanden (B289, eenmalig, ±5 minuten)

GitHub weigert gewone bestanden boven 100 MB. Is een installatiebestand groter (de Linux-`.AppImage` zit er
net boven), dan zet ARNET dat bestand als download in een **release** van `arnet-os-updates`; daar mag een
bestand tot 2 GB. Daarvoor heeft de releasebouw één sleutel nodig die **alleen** in `arnet-os-updates` mag
schrijven. Zonder die sleutel gaat alles zoals eerst: dat ene systeem krijgt de update dan niet vanzelf.

1. Ga in Safari naar [github.com/settings/personal-access-tokens/new](https://github.com/settings/personal-access-tokens/new).
2. **Token name**: `ARNET grote updatebestanden`.
3. **Expiration**: **1 year** (zet een herinnering; daarna maak je hem opnieuw).
4. **Repository access**: **Only select repositories** → kies alleen `arnet-os-updates`.
5. **Permissions** → **Repository permissions** → **Contents** → **Read and write**. Verder niets.
6. Tik op **Generate token** (twee keer) en kopieer het token (begint met `github_pat_`).
7. Ga naar [de geheimen van ArnetOs-E-commerce-edition](https://github.com/MrAdo88/ArnetOs-E-commerce-edition/settings/secrets/actions)
   → **New repository secret** → **Name** `ARNET_UPDATES_RELEASE_TOKEN` → plak het token → **Add secret**.

> Het token is geheim: plak het alleen in stap 7, nergens anders (ook niet in de chat).

Zeg daarna in de chat "sleutel voor grote updates staat erin". Bij de volgende release komt Linux dan weer in
het updatekanaal. ARNET bewaart alleen de drie nieuwste releases met grote bestanden.
