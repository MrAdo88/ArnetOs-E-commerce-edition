# ARNET Desktop — strategie, stand en plan

Vanaf 28-10-2026 is **ARNET Desktop** het hoofdproduct: één installeerbare app voor Windows 10/11,
macOS en Linux. De Linux-distributie (ISO) blijft bestaan als optioneel bijproduct. Zie B52 in
[`BESLISSINGEN.md`](BESLISSINGEN.md).

> "Houd je eigen besturingssysteem. Doe er meer mee."

## Drie lagen

| Laag | Wat | Prioriteit |
|---|---|---|
| **ARNET Desktop** | Het huidige Command Center (Tauri 2 + React) met de Rust-kern en de agent-runtime, als installer voor Windows (`.exe`), macOS (`.dmg`) en Linux (`.deb`, `.AppImage`) | 1 |
| **ARNET Web** | De onderdelen die zonder pc-functies werken, in de browser, met dezelfde interface en regels | 4 |
| **ARNET Linux OS** | De bestaande ISO's, later met ARNET Desktop voorgeïnstalleerd | 5 |

## Stand op 28-10-2026 (audit)

**Werkt (met bewijs, op Linux):**
- Rust-kern `arnet-core` met 304 tests: database, agents, goedkeuringen en limieten, noodstop,
  actielogboek, administratie (boekhouding, facturen, btw, bank, grootboek, inkoop, uren, offertes,
  relaties), Shopify (lezen), Growth Commander 10.1–10.5, video, ondertitels, stream.
- Command Center met 23 pagina's en 53 interfacetests; draait als `.deb` in de ISO's.
- Agent-runtime `arnet-agentd` (systemd-gebruikersdienst op Linux).
- CI op Linux: tests, typecontrole, clippy, build.

**Gedeeltelijk:**
- Supabase: alleen een verbindingstest (`test_supabase`). Geen inloggen, geen accounts, geen
  synchronisatie (B13: gegevens staan lokaal).
- Echte koppelingen (Google, Meta, TikTok, Pinterest) getest tegen nagebootste servers, nog niet
  met echte sleutels.
- Demo-modus: de app toont voorbeeldgegevens als er niets gekoppeld is. Die mogen nooit als "echt"
  worden gepresenteerd.

**Ontbreekt voor Windows en macOS (blokkades):**

| Onderdeel | Probleem | Oplossing (gepland) |
|---|---|---|
| Sleutels (`secrets.rs`) | Gebruikt alleen de Linux-keyring (Secret Service via D-Bus) | Per besturingssysteem: Windows Credential Manager, macOS Keychain, Linux Secret Service (crate `keyring` kan alle drie) |
| Bestanden en links openen | 11× `xdg-open` (bestaat alleen op Linux) | Eén hulpfunctie die per systeem `explorer`/`open`/`xdg-open` kiest, of de Tauri-opener |
| Agent-runtime | Alleen als systemd-dienst | Op Windows/macOS draait de runtime in de app zelf (zelfde `runtime::tick`), zolang de app open is |
| Facturen (PDF) | Lettertype uit `/usr/share/fonts/...` | Lettertype meeleveren in de app |
| Editie | Gelezen uit `/etc/arnet-os/editie` | Op Desktop: keuze in de app (bestand in de configuratiemap) |
| Linux-gereedschap | `flatpak`, `systemctl`, `ffmpeg`, whisper in `/usr/lib/arnet-os` | Netjes melden "niet beschikbaar op dit systeem"; ffmpeg later meeleveren of laten installeren |
| Installers | Alleen `.deb` | `nsis` (Windows `.exe`), `dmg` (macOS), `appimage` + `deb` (Linux) |
| CI | Alles op `ubuntu` | Eigen workflow met Windows-, macOS- en Linux-builds (handmatig te starten, zuinig) |

**Niet in deze repository (nodig voor de mijlpaal):**
- Inloggen en gebruikersaccounts, abonnementen/licenties.
- "Business OS"-modules en eerdere Windows/macOS-builds: die zitten volgens de founder in
  `MrAdo88/business-os`. Claude mag die nu **alleen lezen** (B52), maar de Claude GitHub-app heeft
  er nog geen toegang toe. Tot dat geregeld is, wordt niets daarvan overgenomen.

**Kan wachten (alleen ISO):** live-build, hooks, thema's per editie, installatietest in een VM,
Calamares, GRUB/SDDM-branding.

## Plan in batches

Elke batch: samen analyseren → oorzaak oplossen → lokaal testen → één gerichte CI-ronde →
resultaat vastleggen in `VOORTGANG.md`.

### Batch 1 — Kern en app geschikt voor Windows en macOS
- `secrets.rs` per besturingssysteem; Linux blijft precies zoals nu.
- Eén `open_path`/`open_url`-hulpfunctie in plaats van `xdg-open`.
- PDF-lettertype meeleveren.
- Editie zonder `/etc` (bestand in de eigen configuratiemap, standaard E-commerce).
- Linux-only functies (`flatpak`, `systemctl`, whisper) geven op andere systemen een eerlijke melding.
- Runtime in de app op Windows/macOS (op Linux blijft de systemd-dienst).

**Klaar als:** de kern compileert en de tests slagen op Windows, macOS en Linux (CI), en de
Linux-tests precies zo blijven slagen als nu.

### Batch 2 — Installers en release-workflow
- Nieuwe workflow `desktop.yml`: Windows (`.exe`), macOS (`.dmg`, Apple Silicon), Linux
  (`.deb`, `.AppImage`); alleen handmatig of bij een versie-tag; caching van Rust en npm.
- Eerst **zonder ondertekening** (gratis). Windows en macOS waarschuwen dan bij installeren
  ("onbekende ontwikkelaar"); dat staat in de installatiehandleiding.
- Rookproef in CI: de app wordt na het bouwen echt gestart (Windows en Linux zeker; macOS waar
  mogelijk) en moet binnen 60 seconden het hoofdvenster tonen.

**Klaar als:** de drie installers als downloadbare bestanden bij een GitHub-release staan en
elk op zijn eigen systeem installeert en opent (bewijs: log en schermafbeelding uit CI).

### Batch 3 — Echt werk in plaats van demo
- Duidelijke scheiding demo/echt in de interface (label "voorbeeldgegevens").
- Eerste werkstroom van begin tot eind met echte gegevens, bijv. factuur maken → PDF → opslaan,
  of Shopify-bestellingen lezen → dagrapport.

### Batch 4 — Accounts en edities (na toegang tot business-os)
- Inloggen (Supabase Auth), editie en modules per account; licentiestructuur voorbereiden,
  **geen betalingen** tot de kern stabiel is.

### Later
- ARNET Web (prioriteit 4), ISO met Desktop voorgeïnstalleerd (prioriteit 5), automatische
  updates met ondertekening.

## Kosten en CI-regels

- GitHub Actions-budget: $5/maand (privé repository). Een macOS-minuut telt ±10×, Windows ±2×.
- Desktop-builds alleen handmatig of bij een versie-tag, nooit bij elke push.
- Snelle controles (tests, typecontrole, clippy) blijven op Linux bij elke PR.
- Een mislukte ISO-build blokkeert nooit een Desktop-release; ze hebben aparte workflows.

## Mijlpaal: ARNET Desktop v1.0

Installeert en opent op Windows, macOS en Linux; inloggen werkt; agents doen echt werk; de
belangrijkste administratiemodules werken; bestaande gegevens blijven behouden; geen bekende
kritieke beveiligingsfouten; installers staan bij een GitHub-release. **Een geslaagde build alleen
is niet genoeg: de geïnstalleerde app moet werken.**
