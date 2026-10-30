# Architectuur van ARNET OS

Een kort overzicht van hoe de onderdelen samenhangen. Voor de stand van zaken: [`VOORTGANG.md`](VOORTGANG.md);
voor het waarom van keuzes: [`BESLISSINGEN.md`](BESLISSINGEN.md) (B1, B2, …).

## In één zin

ARNET OS is Debian 13 met KDE Plasma, plus drie eigen onderdelen die samen één **Rust-kern** delen:
het **Command Center** (de app die je ziet), de **agent-runtime** (die op de achtergrond werkt) en
de **ISO** (het installeerbare systeem per editie).

```mermaid
flowchart TB
    subgraph PC["Computer van de gebruiker (ARNET OS)"]
        CC["Command Center<br/>Tauri 2 + React<br/>apps/command-center"]
        RT["agent-runtime<br/>arnet-agentd (systemd --user)<br/>runtime/"]
        CORE["Rust-kern<br/>crates/arnet-core"]
        DB[("SQLite<br/>~/.local/share/arnet-os/arnet.db")]
        CONF["instellingen.json · noodstop.json<br/>actielogboek.jsonl"]
        KR["Systeem-keyring<br/>(API-sleutels)"]
        CC --> CORE
        RT --> CORE
        CORE --> DB
        CORE --> CONF
        CORE --> KR
    end
    CORE -- "officiële API's<br/>(lezen; schrijven alleen na goedkeuring)" --> EXT["Shopify · Meta · Google (YouTube, GA4, Search Console)<br/>TikTok · Pinterest · e-mail · AI-aanbieders"]
```

## De onderdelen

| Onderdeel | Map | Taal | Wat het doet |
|---|---|---|---|
| Rust-kern | `crates/arnet-core/` | Rust | Alle logica: database, agents, goedkeuringen, limieten, koppelingen. Wordt door de twee programma's hieronder gebruikt |
| Command Center | `apps/command-center/` | TypeScript (React) + Rust (Tauri) | Het venster van de gebruiker. `src-tauri/src/lib.rs` geeft opdrachten door aan de kern; `src/` is de interface |
| agent-runtime | `runtime/` | Rust | Draait op de achtergrond en doet elke 15 seconden één ronde (`runtime::tick`) |
| ISO | `iso/` | shell (live-build) | Bouwt het installeerbare systeem per editie (`iso/edities/<editie>/`) |
| Huisstijl | `branding/generate.py` | Python | Maakt logo's, achtergronden, inlog- en opstartscherm per editie |
| Testgereedschap | `tools/` | Python/shell | Installatietest in een virtuele computer, updatekanaal |

## Waar gegevens staan (B12, B13)

- **Database:** `~/.local/share/arnet-os/arnet.db` (SQLite, lokaal op de pc). Bij elke nieuwe versie
  past `db.rs` de database aan met een genummerde stap (`SCHEMA_V1` … `SCHEMA_V24`), zonder
  gegevens te verliezen.
- **Instellingen en noodstop:** `~/.config/arnet-os/instellingen.json` en `noodstop.json`.
- **Actielogboek:** `~/.local/share/arnet-os/actielogboek.jsonl` — elke actie, met wie, wat en wanneer.
- **Sleutels:** alleen in de systeem-keyring (`secrets.rs`), nooit in bestanden of in git.
- Supabase is alleen bedoeld voor back-up en synchronisatie; alles werkt ook offline.

## Hoe een actie met gevolgen loopt (het veiligheidspatroon)

Elke actie die geld kost of iets naar buiten stuurt (een factuur, een video plaatsen, een campagne
pauzeren) volgt hetzelfde pad:

```mermaid
sequenceDiagram
    participant A as Agent (kern)
    participant G as Goedkeuringen (approvals.rs)
    participant U as Gebruiker (Command Center)
    participant R as agent-runtime
    participant X as Extern platform
    A->>G: request(): vraag toestemming (met limietcontrole)
    G-->>U: verschijnt bij "Goedkeuringen"
    U->>G: decide(): ja of nee (wordt gelogd)
    R->>R: noodstop? dan niets doen
    R->>G: to_execute(): goedgekeurde acties
    R->>X: uitvoeren (eerst als "uitgevoerd" gemarkeerd: nooit dubbel)
    X-->>R: bevestiging (ID) — anders "mislukt" of "onzeker"
    R->>A: status bijwerken + actielogboek
```

- **Limieten:** een uitgave binnen de automatische daglimiet van een agent gaat vanzelf; harde
  limieten per agent en per platform worden nooit overschreden, ook niet met goedkeuring.
- **Noodstop:** de runtime controleert vóór elke stap de noodstop (`guard` in `runtime.rs`).
- **Eerlijkheid:** "geplaatst" alleen als het platform het bevestigt; anders "mislukt" of "onzeker".

## De kern in groepen (`crates/arnet-core/src/`)

| Groep | Modules |
|---|---|
| Basis | `db` (database), `store` (instellingen, noodstop, logboek), `secrets` (keyring), `backup`, `edition` (welke editie), `ai` (Ollama, OpenAI, Claude) |
| Veiligheid en sturing | `approvals` (goedkeuringen en limieten), `agents` (limieten en KPI's), `tasks`, `ceo` (CEO-agent), `runtime` (één ronde), `notify` (meldingen), `demo` |
| Agents-platform | `agentconfig` (model, instructies, autonomie, rechten, budget per agent), `werk` (takenmotor), `geheugen` (kennis met bron, voorstellen wachten op goedkeuring), `evaluatie` (testvragen, scores, achteruitgang), `verbetering` (verbeterlus: voorstellen, testen, activeren, terugdraaien), `engineering` (13 engineering-agents en projectgereedschap), `opdracht` (opdrachtbalk) |
| Creative Studio | `studio` (wachtrij, opdrachten, projecten), `studio_engine` (hardware, motor, downloads), `studio_models` (catalogus), `studio_video` (montage), `creative` (Creative Director) |
| Webshop en verkoop | `shopify` (alleen lezen), `dropshipping`, `marketing`, `utm`, `klantenservice` |
| Administratie | `finance`, `boekhouding`, `facturatie`, `offertes`, `relaties`, `uren`, `bank`, `grootboek`, `inkoop`, `btwaangifte`, `auditfile` |
| Groei (Growth Commander) | `growth` (analyse, plan, playbooks), `growth_content` (video's, YouTube), `measure` (GA4, Search Console), `ad_actions` (pauzeren, stop-loss), `growth_auto` (experimenten, trendradar, autopilot), `growth_channels` (TikTok, Pinterest), `growth_memory` (groeigeheugen) |
| Externe koppelingen | `youtube`, `tiktok`, `pinterest` |
| Media en edities | `video`, `subtitles`, `stream`, `designtools`, `devtools`, `edutools`, `mediatools`, `aanbevolen` |

## Edities en de ISO

- Elke editie heeft een map `iso/edities/<editie>/` met eigen pakketten (`pakketten.list.chroot`),
  inrichting (`inrichting.sh`) en kleuren (`editie.conf`). Zie [`EDITIES.md`](EDITIES.md).
- `iso/build.sh` voegt de basis en de editie samen; GitHub Actions bouwt de ISO (`build-iso.yml`) en
  zet hem bij **Releases**. De **Hybrid**-ISO bevat alle edities; je kiest er één tijdens het installeren.
- Het Command Center toont per editie andere pagina's en agents (`edition.rs`).

## Testen (Proof)

| Niveau | Wat | Waar |
|---|---|---|
| Kern | ±300 tests met een database in het geheugen en een nagebootste server voor externe API's | `cargo test` in `crates/arnet-core` |
| Interface | Vitest met de demo-backend (`createMockBackend` in `mock.ts`) | `npm test` in `apps/command-center` |
| Codekwaliteit | TypeScript-controle en clippy | CI (`command-center.yml`) |
| Echte app | Het Command Center op een virtueel scherm (Xvfb), de runtime met `arnet-agentd --once` | handmatig door Claude |
| Installatie | Volledige installatie in een virtuele computer met schermafbeeldingen | GitHub Actions → `vm-test.yml` |

**Let op:** de demo-backend in `mock.ts` bootst de regels van de kern na voor de interfacetests. Wie
een regel in de kern verandert, past die daar ook aan.
