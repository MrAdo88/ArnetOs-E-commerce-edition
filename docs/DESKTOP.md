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

**Blokkades voor Windows en macOS** (stand na batch 1/2, PR #56):

| Onderdeel | Probleem | Oplossing |
|---|---|---|
| Sleutels (`secrets.rs`) | Gebruikt alleen de Linux-keyring (Secret Service via D-Bus) | ✅ Per systeem: Windows Credential Manager, macOS Keychain, Linux Secret Service. Echte opslag op Windows/macOS nog niet met de hand geprobeerd |
| Bestanden en links openen | 11× `xdg-open` (bestaat alleen op Linux) | ✅ `openen::open` (`explorer` / `open` / `xdg-open`) |
| Agent-runtime | Alleen als systemd-dienst | ✅ `runtime::run_loop` in de app zelf zolang er geen andere runtime leeft; bewezen op alle drie ("Agent-runtime: Actief") |
| Facturen (PDF) | Lettertype uit `/usr/share/fonts/...` | ✅ DejaVu meegeleverd; PDF-tests slagen op Windows en macOS |
| Editie | Gelezen uit `/etc/arnet-os/editie` | ✅ (29-10, B59) Kiezen in Instellingen (8 edities); op ARNET OS blijft de editie van de installatie gelden |
| Linux-gereedschap | `flatpak`, `systemctl`, `ffmpeg`, whisper in `/usr/lib/arnet-os` | ✅ Aanbevolen apps (Flathub) alleen op Linux. ⏳ Video/ondertitels/podcast hebben FFmpeg/whisper nodig: op Windows/macOS nog niet meegeleverd (melding "niet gevonden") |
| Installers | Alleen `.deb` | ✅ `.exe` (6 MB), `.dmg` Apple Silicon (9 MB), `.deb` (10 MB), `.AppImage` (88 MB); releases desktop-v0.1 en desktop-v0.2 (29-10). ✅ automatische updates (v0.4). Vanaf de volgende release één universele Mac-app (Apple Silicon én Intel, B66). ⏳ ondertekening |
| CI | Alles op `ubuntu` | ✅ `desktop.yml`: bouwen, installeren, starten, hartslag, schermafbeelding, kerntests per systeem |

**Niet in deze repository (nodig voor de mijlpaal):**
- Inloggen en gebruikersaccounts, abonnementen/licenties.
- `MrAdo88/business-os` (alleen gelezen, 28-10): een Next.js-webapp met Supabase. **Geen
  Windows- of macOS-builds** (alle workflows draaien op Linux). Wel bruikbaar voor batch 4 en ARNET
  Web: Supabase-inloggen, organisaties met rollen (viewer/member/admin/owner) en RLS, taken,
  goedkeuringen via atomaire SQL-overgangen, activiteitenlog, Shopify-OAuth met versleutelde tokens,
  een schema-only `subscriptions`-tabel en het Executive Assistant-schema.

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
- ✅ (29-10, B57) Duidelijke scheiding demo/echt: demo telt nooit mee voor echte uitgaven, limieten,
  cijfers per agent en waarschuwingen; overal het label "demo"/"voorbeeld".
- Eerste werkstroom van begin tot eind met echte gegevens, bijv. factuur maken → PDF → opslaan,
  of Shopify-bestellingen lezen → dagrapport.

### Batch 4 — Accounts en edities (B53: Supabase-project van Business OS)

**Stand 29-10:** inloggen gebouwd (`account.rs`, scherm in Instellingen): e-mail en wachtwoord,
sessie vernieuwen, organisaties en rollen lezen, uitloggen. Getest tegen een nagebootste Supabase
(4 kerntests) en in de interface (Vitest). **Nog niet tegen het echte project**: dat staat op
pauze en moet eerst door de founder hersteld worden; daarna is een testaccount nodig.

**Stand 29-10 (later):** project hersteld; testgebruiker `arnet-test@arnet-desktop.invalid` (geen
echte mailbox) aangemaakt. Met precies de aanroepen van `account.rs` gecontroleerd tegen het echte
project: fout wachtwoord → 400, inloggen geeft de verwachte velden, organisaties lezen werkt (nog
leeg), vernieuwen geeft een nieuwe sleutel, zonder inlog geen toegang (RLS). Daarna (akkoord
founder) testorganisatie "ARNET Testorganisatie" aangemaakt met dezelfde stappen als
`bootstrap_organization`; ingelogd als de testgebruiker geeft Supabase precies
`[{"organization_id": …, "role": "owner", "organizations": {"name": "ARNET Testorganisatie"}}]`
— de vorm die `account.rs` leest (de app toont "ARNET Testorganisatie — eigenaar"). Extra test
`echt_supabase_inloggen_vernieuwen_uitloggen` (alleen met testgegevens, niet in CI).

**Proxy (opgelost 29-10):** alle internetverbindingen van de kern lopen via `http.rs`: proxy uit
Instellingen of `HTTPS_PROXY`/`ALL_PROXY` (lokale adressen en `NO_PROXY` rechtstreeks) en de
certificaten van het besturingssysteem naast de meegeleverde lijst. Bewezen op een machine met een
proxy met eigen certificaat: de echte Supabase-test (inloggen, organisatie, vernieuwen, uitloggen)
slaagt vanuit de app-code. Sinds 29-10 (B58) leest ARNET ook de proxy-instelling van Windows en macOS
zelf; alleen een PAC-bestand niet (dan het adres in Instellingen invullen).

- Inloggen (Supabase Auth), editie en modules per account; licentiestructuur voorbereiden,
  **geen betalingen** tot de kern stabiel is.

### Automatische updates (29-10, B56)
Gebouwd: Tauri-updater, ondertekend, via het openbare kanaal `arnet-os-updates/desktop/`; installeren
na een klik. Wacht op de sleutel (founder, [`DESKTOP-UPDATES.md`](DESKTOP-UPDATES.md)).

### Later
- ARNET Web (prioriteit 4), ISO met Desktop voorgeïnstalleerd (prioriteit 5), ondertekening van de
  installers zelf (Windows/macOS-certificaat, kost geld).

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
