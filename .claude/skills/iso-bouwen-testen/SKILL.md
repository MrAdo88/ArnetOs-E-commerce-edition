---
name: iso-bouwen-testen
description: ARNET OS-ISO's bouwen op GitHub Actions en testen met een volledige installatie in een virtuele computer (VM-test), de schermafbeeldingen beoordelen en het resultaat vastleggen. Gebruik bij elke wijziging aan iso/, branding/ of de pakketlijsten, en wanneer de founder vraagt om ISO's (opnieuw) te bouwen of te testen.
---

# ISO bouwen en testen

Volg deze stappen. Elke stap heeft een controle; meld de founder eerlijk wat gelukt is en wat niet.

## 1. Vooraf

- Werk op een eigen branch. Een ISO bouwen kan vanaf elke branch (test-build); een echte release
  (versie) alleen vanaf `main`.
- Controleer lokaal wat kan: `sh -n` op gewijzigde hooks (`iso/config/hooks/live/*.hook.chroot`),
  en voor `branding/generate.py`: draai hem met de thema-instellingen van een editie, bijv.
  `(set -a; . iso/edities/business/editie.conf; set +a; ARNET_THEMA_UITVOER=<scratch>/business python3 branding/generate.py)`
  en bekijk de afbeeldingen.
- **Kosten:** GitHub Actions kost geld en ISO's zijn een bijproduct: bouw alleen de edities die de wijziging
  raakt, en alleen als de founder erom vraagt of het Desktop raakt. Een ISO-build duurt ±50–60 min, Hybrid
  ±75 min, een VM-test ±20–30 min.

## 2. Bouwen

- Start `build-iso.yml` (workflow_dispatch) met `editie` = `e-commerce`, `creators`, `developer`,
  `marketing`, `business`, `design`, `education`, `media` of `hybrid`, en `ref` = de branch.
  Meerdere edities mogen tegelijk.
- Plan een check-in (bijv. `send_later` na ±55 min) in plaats van te wachten.
- Klaar → de release heet `build-JJJJMMDD-<runnummer>` (zie Releases).
- Mislukt → `get_job_logs` met `failed_only`. Bekende oorzaken:
  - `xorriso : FAILURE : Image size … exceeds free space` → de schijf van de bouwserver is vol
    (Hybrid is ±4,6 GB). Meer opruimen in de stap "Schijfruimte vrijmaken".
  - Een hook stopt met een eigen melding (bijv. "… ontbreekt") → die controle in de hook lezen.

## 3. Installatietest (VM-test)

- Start `vm-test.yml` met `tag` = de nieuwe release-tag en dezelfde `ref` (de stappen komen uit
  `tools/vm-installatie.txt` van die ref).
- Twee jobs: **live** (opstarten BIOS en UEFI) en **installatie** (installeren met Calamares,
  opnieuw opstarten, inloggen, controles in Konsole). Bij Hybrid kiest de test **Design**.
- De schermafbeeldingen staan daarna in de branch `vm-installatie` (installatie) en
  `vm-resultaten` (live). Ophalen:
  `git fetch origin vm-installatie && git show origin/vm-installatie:<naam>.png > <scratch>/<naam>.png`
- Beoordeel minstens:
  - `52-command-center.png`: Command Center open, juiste menu voor de editie;
  - `65-controles.png`: `PRETTY_NAME`, `agentd=active`, thema, Flathub, extra programma's,
    inlog-/Over-logo; bij Hybrid: programma's van andere edities weg;
  - `70-startmenu.png`: geen lege pictogrammen.
- Mislukt de test op "… niet gezien", kijk dan eerst naar `FOUT-<stap>.png`: staat het er wel?
  Dan las tesseract het niet (is gebeurd met "Dashboard"). Controleer lokaal met dezelfde
  bewerking als `vm-bediening.py` (`convert -resize 200% -colorspace Gray [-negate]` + `tesseract … tsv`)
  en kies een woord dat wél herkend wordt. Pas de test aan, niet het product.

## 4. Vastleggen

- `docs/VOORTGANG.md`: tabelregel met buildnummers, wat getest is en links naar schermafbeeldingen
  (kopieer de beste naar `docs/img/`). Mislukte pogingen ook noteren, met oorzaak en oplossing.
- Daarna PR → CI groen → samenvoegen.

## Valkuilen

- `pkill -f <patroon>` met een patroon dat in je eigen opdracht voorkomt, stopt je eigen shell. Gebruik `kill $(pgrep -f "…$")` of `pkill -x <naam>`.
- `grep -r` over `crates/` of `apps/` doorzoekt ook `target/` en `node_modules/` en duurt minuten:
  gebruik `git grep`.
- Een geslaagde build is nog geen geteste editie: meld die twee apart.
