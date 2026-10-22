# ARNET OS-edities

ARNET OS bestaat uit één **basis** met daarbovenop een **editie** per doelgroep. Alles staat in deze
ene repository; per editie bouwt GitHub een eigen ISO.

## Wat hoort waar

| Basis (elke editie) | Per editie |
|---|---|
| Debian 13, KDE Plasma, installer (Calamares), ARNET-huisstijl | Naam (bijv. "E-commerce Edition") |
| Command Center: goedkeuringen, uitgavenlimieten, noodstop, actielogboek, sleutelbos, back-up, updates | Extra programma's |
| CEO-agent en Executive Assistant (meldingen) | Welke pagina's en agents het Command Center toont |
| Firefox, LibreOffice, bestandsbeheer, terminal | Later: eigen kleuren en achtergrond, onboarding |

## Waar het staat

```
iso/VERSIE                          versienummer van ARNET OS (voor alle edities)
iso/config/                         de basis (live-build)
iso/edities/<editie>/editie.conf    naam en ISO-label van de editie
iso/edities/<editie>/pakketten.list.chroot   extra programma's van de editie
```

`iso/build.sh` zet de gekozen editie klaar voordat de ISO gebouwd wordt:
- `/etc/arnet-os/editie` op de computer (naam, versie; het Command Center leest dit straks);
- de systeemnaam (`PRETTY_NAME="ARNET OS 1.0 E-commerce Edition"`);
- de teksten van de installer en het bootmenu;
- de ISO-naam, bijvoorbeeld `arnet-os-1.0-e-commerce-amd64.hybrid.iso`.

## Het Command Center per editie

Het Command Center leest `/etc/arnet-os/editie` en toont alleen de pagina's en agents van die editie.
Onderaan in de zijbalk staat welke editie het is. Goedkeuringen, Actielogboek, Instellingen en de
noodstop zitten in **elke** editie.

| Editie | Niet in het menu |
|---|---|
| E-commerce | — (alles) |
| Creators | Webshop, Klantenservice, Dropshipping (en de agents Shopify, Klantenservice, Dropshipping) |
| Developer | Webshop, Klantenservice, Dropshipping, Video, Livestream (en de bijbehorende agents) |

Het dashboard volgt de editie: E-commerce toont **Bedrijf vandaag** (omzet, bestellingen,
advertenties), Creators toont **Jouw content** (volgende livestream met checklist, je video's),
Developer toont **Jouw werkplek** (projecten, ontwikkeltools, lokale databases).
Ook het voorbeeldscenario van de demo-modus hoort bij de editie.

De profielen staan in `crates/arnet-core/src/edition.rs`. Ontbreekt het bestand, dan is het de
E-commerce Edition; een onbekende editie toont alles.

## Een ISO bouwen

- **Op GitHub:** tabblad **Actions** → **ISO bouwen** → **Run workflow** → kies de editie.
  Een release-tag (bijv. `v1.0.1`) bouwt de E-commerce Edition.
- **Op een eigen Debian-pc:** `sudo ARNET_EDITIE=e-commerce ./iso/build.sh`

## Edities

| Editie | Map | Status |
|---|---|---|
| E-commerce Edition | `iso/edities/e-commerce` | ✅ versie 1.0 |
| Creators Edition | `iso/edities/creators` | ✅ eerste versie; volledige installatie getest |
| Developer Edition | `iso/edities/developer` | ✅ eerste versie; volledige installatie getest |
| Marketing, Business, Design, Education, Media | — | later, één voor één |

## Developer Edition

![Developer-dashboard](img/fase8-developer-dashboard.png)

- **Editor:** VSCodium (de open-source versie van VS Code, zonder Microsoft-telemetrie; extensies uit
  Open VSX). Komt uit de officiële VSCodium-pakketbron en blijft zo via de gewone updates bijgewerkt;
  uit die bron wordt alleen VSCodium zelf geaccepteerd. Verder Neovim en Kate (basis).
- **Versiebeheer:** Git, Git LFS, git-gui, gitk, lazygit, GitHub CLI (`gh`), Meld, pre-commit.
- **Talen:** Python (venv, pip, pipx), Node.js + npm, Go, Rust (cargo), C/C++ (build-essential).
- **Containers:** Podman zonder root (het commando `docker` werkt ook), podman-compose, Buildah, Distrobox.
- **Databases:** PostgreSQL, MariaDB (MySQL), Redis, SQLite + DB Browser. Ze staan **standaard uit**
  (scheelt geheugen); starten met bijv. `sudo systemctl start postgresql`.
- **Terminal en API's:** tmux, zsh, starship, fzf, ripgrep, fd, bat, direnv, btop, httpie, jq, ShellCheck.
- **Map `~/Projecten`** in elke nieuwe persoonlijke map. Het dashboard toont de projecten daarin met
  branch en aantal gewijzigde bestanden, en opent ze met één klik in VSCodium.
- **Agents:** CEO, Executive Assistant, Marketing, Finance, Boekhouding, Facturatie (uren factureren).
- **Huisstijl:** blauw accent (`#5B8CFF`). VSCodium staat als tweede favoriet in het startmenu en in
  de taakbalk.

Na een volledige installatie (automatische test op een virtuele pc): controles en startmenu.

![Controles Developer](img/fase8-developer-controles.png)
![Startmenu Developer](img/fase8-developer-startmenu.png)

Niet in de ISO: VS Code van Microsoft en Cursor (geen open-source licentie), Zed, GitKraken, GitHub
Desktop, Postman, Insomnia, Bruno en Hoppscotch (niet in Debian), MongoDB (geen vrije licentie;
draait wel in een Podman-container), de cloud-CLI's van AWS, Azure, Google, Vercel, Netlify en
Railway (niet in Debian; installeren met hun eigen installatie of via `pipx`/`npm`), Java (groot;
`sudo apt install default-jdk`).

## Creators Edition

![Creators-dashboard](img/fase8-creators-dashboard.png)

- **Programma's:** OBS Studio (met plug-ins), Kdenlive, Shotcut, HandBrake, VLC, Audacity,
  EasyEffects (ruisonderdrukking en equalizer voor je microfoon), GIMP, Inkscape, Krita.
- **Agents:** CEO, Executive Assistant, Video (clips, ondertitels, shorts), Stream-assistent,
  Marketing, Finance, Boekhouding, Facturatie (bijv. sponsordeals).
- **Huisstijl:** hetzelfde ARNET-logo met een roze accent (`#FF5C8A`) in plaats van turquoise.

![Bootmenu Creators](img/fase8-creators-bootmenu.png)

Na een volledige installatie (automatische test op een virtuele pc): inlogscherm en controles.

![Inloggen na installatie](img/fase8-installatie-inloggen.png)
![Controles na installatie](img/fase8-installatie-controles.png)

Niet in de ISO (mag niet of bestaat niet voor Linux): CapCut, Streamlabs, vMix, Canva, DaVinci
Resolve, Reaper. Alternatieven staan hierboven; Canva werkt gewoon in Firefox.

Zie [`BESLISSINGEN.md`](BESLISSINGEN.md) B30 en B31 voor de keuzes achter deze opzet.
