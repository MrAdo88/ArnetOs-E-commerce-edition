# ARNET Unified Intelligence Core: ontwikkelstand (checkpoint)

Branch: `feature/auic-rc` (main erin tot en met #327, release 0.24.0). Upstream OpenJarvis: commit `3b1aa1792af41c5dfb14b31ed15a3d4573b58067`.
Beslissingen: [AUIC-ARCHITECTURE-DECISIONS.md](AUIC-ARCHITECTURE-DECISIONS.md).

Statussen: **COMPLETED** (gebouwd én aangetoond), **IN PROGRESS**, **BLOCKED**, **FAILED**, **NOT STARTED**.
Elke fase weegt even zwaar (12 fasen). Een fase telt pas voor 100% als alle eisen met bewijs zijn afgerond;
deels af telt naar rato van de afgeronde eisen.

## Stand per fase

| # | Fase | Status | Afgerond (met bewijs) | Nog open | Telt |
|---|---|---|---|---|---|
| 1 | Bronanalyse | COMPLETED | Beide codebases gelezen; keuzes per onderdeel vastgelegd | — | 100% |
| 2 | Model Engine | IN PROGRESS | Modelkeuze "auto" voor lokale modellen (B138), getest tegen nagebootste Ollama | Gedeelde contextvensterbeheer, gestructureerde uitvoer centraal, meting van tokens per model in één overzicht, test met echte Ollama | 30% |
| 3 | Agent-orkestratie | IN PROGRESS | Eén orkestratie (`werk.rs`, keuze A) met controle-fase tegen de criteria, onafhankelijke controle van deeltaken, delegatie met rechtencontrole, herstel, annuleren en noodstop; bewijs: 49 werk-tests, o.a. `plannen_gereedschap_controle_en_klaar`, `klaar_zonder_bewijs_of_met_afgekeurde_controle_telt_niet`, `onafhankelijke_overdrachtcontrole_weigert_lege_of_onbewezen_resultaten`, `noodstop_annuleren_en_herstel_na_onderbreking` ; lees-stappen tegelijk in één AI-ronde, webpagina's echt tegelijk (B146, 3 tests) | Meting van de tijdwinst met een echt model en echte websites; vaste "verificatie-agent" is niet nodig (controle bestaat al) | 80% |
| 4 | Geheugen en leren | IN PROGRESS | Werkwijzen die eerder werkten worden herkend en als ervaring aan de agent meegegeven; faalanalyse per gereedschap (B141); bestaand: geheugen met bron (B62), les bij mislukking, verbeterlus met test en akkoord (B63) | Kennis delen tussen agents met rechten per agent bewaken; export/verwijderen van geheugen in één scherm | 40% |
| 5 | Gereedschap en apps | IN PROGRESS | Uitkomst van elk gereedschap als onbetrouwbaar gemarkeerd (B137); overzicht per app (B133, al in main) | Intrekken per koppeling vanuit één scherm, time-outs centraal | 20% |
| 6 | Beveiliging | IN PROGRESS | Centrale scanner voor sturingspogingen (B137); gevoelige gegevens (persoonsgegevens, sleutels) tegengehouden bij uitgaand gereedschap (taint-tracking, B147); alle SSRF-testgevallen van OpenJarvis geweigerd door ARNET, op 7 punten strenger (B147) | Taint ook voor nieuwe uitgaande koppelingen bijhouden zodra die erbij komen; onafhankelijke beveiligingsreview | 70% |
| 7 | Prestaties | IN PROGRESS | Meting op dezelfde machine tegen de echte OpenJarvis-code (B143): modelkeuze 704/704 gelijk (na herstel van een gemiste regel), 22 µs (Python) tegen ±1,2 µs (Rust) per vraag; extra kosten scanner 0,33 ms/100 kB en werkwijzen 0,6 ms/200 taken (`tools/bench/`) | Snelheid en geheugen van de AI-modellen zelf met echte Ollama (grote download, alleen met akkoord); meting op Windows/macOS | 50% |
| 8 | ARIA-integratie | IN PROGRESS | ARIA vertelt welk model "auto" koos en waarom (B139); ARIA delegeert aan agents (B126) en toont plannen (B134); live voortgang van doorgegeven opdrachten met stoppen en opnieuw proberen vanaf het checkpoint (B145) | Melding als een doorgegeven opdracht klaar is terwijl het gesprek dicht is; acceptatie in de echte app op Windows/macOS | 70% |
| 9 | Commerciële distributie | IN PROGRESS | Herkomst, licentie en wijzigingen van overgenomen OpenJarvis-code (THIRD_PARTY_NOTICES.md); volledige, herhaalbare inventaris: 577 onderdelen, 0 sterk copyleft of onbekend (B142); vermeldingen ingebakken in het programma en zichtbaar in Instellingen (B144) | Controle in een echte installer op Windows/macOS (vraagt een installerbouw; gaat mee met de volgende release) | 90% |
| 10 | Testen en stabiliseren | IN PROGRESS | Kern-, integratie- en securitytests voor B137/B138; volledige lokale CI | Native Windows/macOS-acceptatie (BLOCKED: geen machines in deze omgeving) | 10% |
| 11 | Dubbelingen opruimen | IN PROGRESS | Geen dubbele systemen ingevoerd; alle lijsten met sturingszinnen (ARIA-pagina's, ARIA-documenten, Learning Studio) vervangen door één bron `injectie.rs` (B137, B140) | Geen andere bekende dubbelingen uit de fusie; blijven bewaken bij volgende overnames | 60% |
| 12 | Release candidate | IN PROGRESS | Overzicht met bewijs per fase (`AUIC-RELEASE-CANDIDATE.md`); release `desktop-v0.24.0` gebouwd voor Windows, macOS en Linux, met geslaagde zelf-update op alle drie in GitHub Actions | Acceptatie door de founder op een echte computer (stappen in het overzicht) | 80% |

**Gewogen voortgang: ±58%** ((100 + 30 + 80 + 40 + 20 + 70 + 50 + 70 + 90 + 10 + 60 + 80) / 12).

## Bewijs (lokaal, deze omgeving)

- `tools/bench/` (B143): 704/704 gelijk aan OpenJarvis; `cargo test --lib injectie` (3), `modelkeuze` (3), `werk::...sturingspoging...` (1), `agentconfig::...auto_model...` (1): geslaagd.
- Volledige lokale CI (kern, clippy ×3, src-tauri, runtime, typecheck, vitest, build): zie de laatste PR-beschrijving.

## Blokkades

- Windows- en macOS-acceptatie: geen machines in deze omgeving; alleen via GitHub Actions (kost geld, alleen met akkoord) of de founder.
- Echte Ollama met modellen: niet in deze omgeving (geen grote downloads zonder akkoord).
- OpenJarvis-referentiemeting met modellen (fase 7): de berekening zelf is gemeten (B143); een meting met echte AI-modellen vraagt Ollama en grote downloads; niet gedaan.

## Volgende stap

1. Founder test 0.24.0 (acceptatiestappen in `AUIC-RELEASE-CANDIDATE.md`).
2. Fase 2: contextvensterbeheer centraal en tokens per model in één overzicht.
3. Fase 5: intrekken per koppeling in één scherm; fase 4: geheugen exporteren/verwijderen in één scherm.

## Hervatten

Check out `feature/auic`, lees dit bestand en `AUIC-ARCHITECTURE-DECISIONS.md`, draai de lokale CI
(CLAUDE.md §5) en ga verder bij "Volgende stap".
