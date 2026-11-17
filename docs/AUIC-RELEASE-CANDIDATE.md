# AUIC release candidate: ARNET Desktop 0.24.0

Fase 12 van de ARNET Unified Intelligence Core (fusie ARNET + OpenJarvis). Dit document bundelt het bewijs
per fase en zegt eerlijk wat nog niet bewezen is. Stand per fase: [AUIC-DEVELOPMENT-STATUS.md](AUIC-DEVELOPMENT-STATUS.md);
beslissingen: [AUIC-ARCHITECTURE-DECISIONS.md](AUIC-ARCHITECTURE-DECISIONS.md) en B137–B147 in [BESLISSINGEN.md](BESLISSINGEN.md).

## Wat er in deze kandidaat zit

| Onderdeel | PR | Beslissing | Bewijs |
|---|---|---|---|
| Scanner op sturingspogingen in uitkomsten van gereedschap | #318 | B137 | kern-tests `injectie`, `werk::...sturingspoging...` |
| Modelkeuze "auto" voor lokale modellen; ARIA vertelt welk model | #318, #319 | B138, B139 | kern-tests `modelkeuze`, `agentconfig::auto_model...`; 704/704 gelijk aan OpenJarvis (B143) |
| Eén lijst met sturingszinnen voor heel ARNET | #321 | B140 | Learning Studio 23 tests, scanner met oude zinnen |
| Leren van eerdere taken (werkwijzen, faalanalyse) | #322 | B141 | kern-tests `werkwijzen`, takenmotor |
| Licentie-inventaris: 577 onderdelen, 0 sterk copyleft | #322 | B142 | `tools/licentie-inventaris.py`, `docs/LICENTIE-INVENTARIS.md` |
| Meting tegen de echte OpenJarvis-code | #322 | B143 | `tools/bench/` (704/704 gelijk; 22 µs Python, ±1,2 µs Rust) |
| Licenties en vermeldingen in de app | #323 | B144 | kern-test `licenties`, Vitest, tekst in het gebouwde programma |
| Live voortgang van doorgegeven opdrachten in ARIA | #324 | B145 | Vitest `WorkProgress` (3) |
| Lees-stappen tegelijk in één AI-ronde | #325 | B146 | kern-tests `tegelijk_*` (3) |
| Gevoelige gegevens niet naar buiten; SSRF-tests van OpenJarvis | #326 | B147 | kern-tests `gevoelig` (3), `agent_kan_klantgegevens_niet...`, `ssrf_testgevallen_van_openjarvis` |
| Versie 0.24.0 | #327 | — | release `desktop-v0.24.0` (zie hieronder) |

## Release `desktop-v0.24.0` (17-11-2026)

- GitHub Actions-run 44128780289 op `446caf4`: alle 12 taken geslaagd. Daaronder vallen de bouw voor Linux (deb, AppImage), Windows (NSIS) en macOS (universal) en de Intel-Mac-controle. Ook de taak **zelf-bijwerken**, waarin een eerdere versie naar 0.24.0 bijwerkt, slaagde op Linux, Windows en macOS.
- Release: https://github.com/MrAdo88/ArnetOs-E-commerce-edition/releases/tag/desktop-v0.24.0 met 4 installers:
  - `ARNET.Desktop_0.24.0_x64-setup.exe`
  - `ARNET.Desktop_0.24.0_universal.dmg`
  - `ARNET.Desktop_0.24.0_amd64.deb`
  - `ARNET.Desktop_0.24.0_amd64.AppImage`
- Updatekanaal `latest.json` meldt versie 0.24.0 voor windows-x86_64, darwin-aarch64, darwin-x86_64 en linux-x86_64.

## Vaste regels (niet afgezwakt)

- ARNET blijft de enige baas: geen tweede proces, database of planner; OpenJarvis-code is als kleine Rust-modules
  in `arnet-core` opgenomen, met vermelding (Apache-2.0, `THIRD_PARTY_NOTICES.md`, `licenses/`).
- Geen betaalde AI zonder toestemming: modelkeuze "auto" kiest alleen lokale (gratis) Ollama-modellen.
- Goedkeuringen, budgetlimieten, noodstop, rechten per agent en het actielogboek gelden ongewijzigd voor alles
  wat erbij kwam; geen beveiligingstest is aangepast om groen te worden.

## Bewijs (lokaal, deze omgeving, laatste volledige controle op #326)

- Kern: 914 tests geslaagd (ook takenmotor met `TZ=Europe/Amsterdam`).
- Clippy (kern, runtime, src-tauri): schoon. src-tauri: 17 tests. Runtime bouwt.
- Interface: typecontrole, Vitest 362 tests, bouw geslaagd.
- GitHub-controle "Command Center en agents testen": groen op elke PR #321–#327.

## Nog niet bewezen (eerlijk)

- **Windows en macOS in gebruik**: de installers worden gebouwd, maar niemand heeft 0.24.0 daar al gestart.
- **Echte AI**: alles is getest tegen een nagebootste Ollama; niet met echte modellen (grote downloads, alleen met
  akkoord van de founder).
- **Echte sturingspoging op een echte website**: alleen met testteksten.
- Onderdelen die nog open staan per fase: zie `AUIC-DEVELOPMENT-STATUS.md` (o.a. contextvensterbeheer centraal,
  intrekken per koppeling in één scherm, export van geheugen in één scherm).

## Acceptatie door de founder (0.24.0)

1. Installeer 0.24.0 (of laat de app bijwerken) en open Instellingen → Algemeen → **Licenties en vermeldingen**;
   tik op de drie knoppen.
2. Zeg tegen ARIA "laat Marketing drie posts bedenken": onder de opdracht verschijnt **Voortgang opdracht #…**
   en dat werkt vanzelf bij. Probeer **Stoppen**.
3. Met Ollama en model "auto": vraag ARIA "welk model gebruik je?".
4. Vraag ARIA "wat werkt goed bij Marketing?" (na een paar afgeronde taken).

Pas na deze stappen op een echte computer telt fase 10 (acceptatie) verder mee.
