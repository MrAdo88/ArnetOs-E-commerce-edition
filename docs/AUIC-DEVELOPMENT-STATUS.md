# ARNET Unified Intelligence Core: ontwikkelstand (checkpoint)

Branch: `feature/auic` (main erin tot en met #318). Upstream OpenJarvis: commit `3b1aa1792af41c5dfb14b31ed15a3d4573b58067`.
Beslissingen: [AUIC-ARCHITECTURE-DECISIONS.md](AUIC-ARCHITECTURE-DECISIONS.md).

Statussen: **COMPLETED** (gebouwd én aangetoond), **IN PROGRESS**, **BLOCKED**, **FAILED**, **NOT STARTED**.
Elke fase weegt even zwaar (12 fasen). Een fase telt pas voor 100% als alle eisen met bewijs zijn afgerond;
deels af telt naar rato van de afgeronde eisen.

## Stand per fase

| # | Fase | Status | Afgerond (met bewijs) | Nog open | Telt |
|---|---|---|---|---|---|
| 1 | Bronanalyse | COMPLETED | Beide codebases gelezen; keuzes per onderdeel vastgelegd | — | 100% |
| 2 | Model Engine | IN PROGRESS | Modelkeuze "auto" voor lokale modellen (B138), getest tegen nagebootste Ollama | Gedeelde contextvensterbeheer, gestructureerde uitvoer centraal, meting van tokens per model in één overzicht, test met echte Ollama | 30% |
| 3 | Agent-orkestratie | IN PROGRESS | Eén orkestratie (`werk.rs`, keuze A) met controle-fase tegen de criteria, onafhankelijke controle van deeltaken, delegatie met rechtencontrole, herstel, annuleren en noodstop; bewijs: 49 werk-tests, o.a. `plannen_gereedschap_controle_en_klaar`, `klaar_zonder_bewijs_of_met_afgekeurde_controle_telt_niet`, `onafhankelijke_overdrachtcontrole_weigert_lege_of_onbewezen_resultaten`, `noodstop_annuleren_en_herstel_na_onderbreking` | Onafhankelijke alleen-lezen stappen tegelijk uitvoeren; vaste "verificatie-agent" is niet nodig (controle bestaat al, zou dubbel zijn) | 50% |
| 4 | Geheugen en leren | IN PROGRESS | Werkwijzen die eerder werkten worden herkend en als ervaring aan de agent meegegeven; faalanalyse per gereedschap (B141); bestaand: geheugen met bron (B62), les bij mislukking, verbeterlus met test en akkoord (B63) | Kennis delen tussen agents met rechten per agent bewaken; export/verwijderen van geheugen in één scherm | 40% |
| 5 | Gereedschap en apps | IN PROGRESS | Uitkomst van elk gereedschap als onbetrouwbaar gemarkeerd (B137); overzicht per app (B133, al in main) | Intrekken per koppeling vanuit één scherm, time-outs centraal | 20% |
| 6 | Beveiliging | IN PROGRESS | Centrale scanner voor sturingspogingen op gereedschap en pagina's (B137) | Taint-tracking (besmette gegevens volgen), SSRF-testgevallen van OpenJarvis naast die van ARNET | 30% |
| 7 | Prestaties | NOT STARTED | — | Meting origineel ARNET / OpenJarvis-referentie / unified op dezelfde hardware | 0% |
| 8 | ARIA-integratie | IN PROGRESS | ARIA vertelt welk model "auto" koos en waarom (B139); ARIA delegeert al aan agents (B126) en toont plannen (B134) | Voortgang van gedelegeerde taken live in ARIA, hervatten vanaf checkpoint | 30% |
| 9 | Commerciële distributie | IN PROGRESS | Herkomst, licentie en wijzigingen van overgenomen OpenJarvis-code (THIRD_PARTY_NOTICES.md); volledige, herhaalbare inventaris van alle afhankelijkheden: 577 onderdelen, 0 sterk copyleft of onbekend (B142) | Vermeldingen meeleveren in de installer en tonen in de app (vraagt een installerbouw om te bewijzen) | 70% |
| 10 | Testen en stabiliseren | IN PROGRESS | Kern-, integratie- en securitytests voor B137/B138; volledige lokale CI | Native Windows/macOS-acceptatie (BLOCKED: geen machines in deze omgeving) | 10% |
| 11 | Dubbelingen opruimen | IN PROGRESS | Geen dubbele systemen ingevoerd; alle lijsten met sturingszinnen (ARIA-pagina's, ARIA-documenten, Learning Studio) vervangen door één bron `injectie.rs` (B137, B140) | Geen andere bekende dubbelingen uit de fusie; blijven bewaken bij volgende overnames | 60% |
| 12 | Release candidate | NOT STARTED | — | Concept-PR met bewijs | 0% |

**Gewogen voortgang: ±38%** ((100 + 30 + 50 + 40 + 20 + 30 + 0 + 30 + 70 + 10 + 60 + 0) / 12).

## Bewijs (lokaal, deze omgeving)

- `cargo test --lib injectie` (3), `modelkeuze` (2), `werk::...sturingspoging...` (1), `agentconfig::...auto_model...` (1): geslaagd.
- Volledige lokale CI (kern, clippy ×3, src-tauri, runtime, typecheck, vitest, build): zie de laatste PR-beschrijving.

## Blokkades

- Windows- en macOS-acceptatie: geen machines in deze omgeving; alleen via GitHub Actions (kost geld, alleen met akkoord) of de founder.
- Echte Ollama met modellen: niet in deze omgeving (geen grote downloads zonder akkoord).
- OpenJarvis-referentiemeting (fase 7): vraagt het Python-project met modellen te installeren; niet gedaan.

## Volgende stap

1. Fase 9: de vermeldingen (THIRD_PARTY_NOTICES, licenties) in de app tonen en meeleveren.
2. Fase 8: live voortgang van gedelegeerde taken in ARIA.
3. Fase 3: onafhankelijke alleen-lezen stappen tegelijk uitvoeren.

## Hervatten

Check out `feature/auic`, lees dit bestand en `AUIC-ARCHITECTURE-DECISIONS.md`, draai de lokale CI
(CLAUDE.md §5) en ga verder bij "Volgende stap".
