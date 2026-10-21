# Updatekanaal instellen (eenmalig, ongeveer 10 minuten)

Hierna krijgt elke computer met ARNET OS nieuwe versies automatisch via **Discover**. Elke update is
ondertekend met jouw eigen sleutel: computers installeren alleen updates met die handtekening.

**Hoe het werkt**
- Je broncode blijft in je privé-repository.
- Alleen het installatiepakket komt in een aparte, openbare repository: `arnet-os-updates`.
- Bij elke echte release (een tag zoals `v1.0.1`) zet GitHub de nieuwe versie daar automatisch in.

## Stap 1 — Update-repository aanmaken

1. Ga naar [github.com/new](https://github.com/new).
2. **Repository name**: `arnet-os-updates`
3. Kies **Public**.
4. Vink **Add a README file** aan.
5. Klik op **Create repository**.

## Stap 2 — GitHub Pages aanzetten

1. Ga in `arnet-os-updates` naar **Settings → Pages**.
2. Kies bij **Source**: **Deploy from a branch**.
3. Kies bij **Branch**: `main` en `/ (root)`. Klik op **Save**.

Na een minuut staat er bovenaan: *Your site is live at https://mrado88.github.io/arnet-os-updates/*.

## Stap 3 — Sleutels maken en in GitHub zetten

### 3a. Sleutels maken op je eigen computer

Download [`tools/maak-updatesleutels.sh`](../tools/maak-updatesleutels.sh) uit deze repository
(open het bestand en klik op het downloadpijltje).

- **ARNET OS of Linux**: open **Konsole** in de map met het bestand en typ:
  `sh maak-updatesleutels.sh`
- **Windows**: installeer [Git voor Windows](https://git-scm.com/download/win) (gratis). Klik dan
  met de rechtermuisknop in de map met het bestand → **Open Git Bash here** en typ:
  `sh maak-updatesleutels.sh`

Er komt een map `arnet-update-sleutels` in je persoonlijke map, met vier bestanden.

> **Let op:** de bestanden met **geheim** in de naam geef je aan niemand, ook niet aan Claude.
> Je plakt ze alleen zelf in GitHub.

### 3b. Schrijfsleutel bij de update-repository

1. Ga in `arnet-os-updates` naar **Settings → Deploy keys → Add deploy key**.
2. **Title**: `ARNET OS`
3. **Key**: open `1-openbaar-deploy-key.txt` en plak de hele inhoud.
4. Vink **Allow write access** aan en klik op **Add key**.

### 3c. Twee geheimen bij de ARNET-repository

Ga in `ArnetOs-E-commerce-edition` naar **Settings → Secrets and variables → Actions → New
repository secret**. Doe dit twee keer:

| Name | Secret (de hele inhoud van het bestand plakken) |
|---|---|
| `ARNET_UPDATES_DEPLOY_KEY` | `2-geheim-ARNET_UPDATES_DEPLOY_KEY.txt` |
| `ARNET_APT_GPG_KEY` | `3-geheim-ARNET_APT_GPG_KEY.txt` |

### 3d. Opruimen

1. Zet een kopie van de map `arnet-update-sleutels` op een USB-stick en bewaar die op een veilige
   plek. Raak je de sleutel kwijt, dan moeten alle computers een nieuwe sleutel krijgen.
2. Verwijder de map daarna van je computer.

## Klaar?

Laat het weten. Ik maak dan release **v1.0.0**:
- de ISO bevat dan het updatekanaal en jouw publieke sleutel;
- de eerste versie komt in `arnet-os-updates` te staan.

Controleren kan op https://mrado88.github.io/arnet-os-updates/. Daar staat dan "ARNET OS updates".

## Hoe een update daarna werkt

1. Ik verhoog het versienummer (bijv. 1.0.1) en maak een tag `v1.0.1`.
2. GitHub bouwt de nieuwe versie en zet hem ondertekend in het updatekanaal.
3. Op je computers verschijnt de update in **Discover** (of de updatemelding rechtsonder).

Veiligheid: uit het updatekanaal accepteert ARNET OS alleen het ARNET-pakket zelf, nooit andere
software. Een update met een verkeerde of ontbrekende handtekening wordt geweigerd.
