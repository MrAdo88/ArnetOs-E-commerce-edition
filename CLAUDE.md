# CLAUDE.md — werkregels voor ARNET OS

Dit bestand leest Claude (Claude Code) bij elke sessie. Het zijn de vaste regels van de founder.
Bij twijfel gaan deze regels voor op eigen inschatting.

## Tijdelijke hoogste prioriteit — featurestop en stabilisatie (11-11-2026)

**Besluit van de founder:** totdat de founder de featurestop expliciet opheft, wordt **GEEN
nieuwe productfunctionaliteit** toegevoegd. Dit besluit gaat voor alle oudere toestemming
om automatisch een nieuwe fase te starten, ook de in dit bestand genoemde uitzonderingen.
Focus: **bestaande software werkend en stabiel maken, technische schuld afbouwen, veilige
reparaties integreren.** Zie [Stabilisatieplan](docs/STABILISATIE.md).

**Wel toegestaan:** reproduceerbare bestaande bugs oplossen, regressie-/beveiligingstests,
gegevensverlies- en privacyproblemen verhelpen, betrouwbaarheid van huidige functies verbeteren,
kleine gedragsneutrale refactors en noodzakelijke afhankelijkheidsupdates, bestaande
stabilisatie-PR's gecontroleerd samenvoegen. Geen onnodige volledige CI-matrices per kleine wijziging;
verplichte checks en relevante native acceptatie mogen niet worden overgeslagen.

**Niet toegestaan:** nieuwe schermen, features, integraties, agents, avatar/Brain/LLM-fases of
nieuwe automatiseringsmogelijkheden ontwikkelen; bestaande feature-PR's uitbreiden of mergen
zodat nieuwe functionaliteit op main belandt. Bevroren branches blijven bewaard. Geen
grote herschrijving of migratie zonder afzonderlijk risicobewijs en akkoord.

**Werkmethode:** één kleine concrete stabilisatieverbetering tegelijk. Lees eerst de actuele
main-/PR-heads en controleer parallel werk van Claude/Copilot/andere agents. Werk op eigen
branch, liefst in de bestaande onafhankelijke reparatie-PR; voorkom extra PR-stapels.
Eerst een reproduceerbare fout of aantoonbare onderhoudswinst, dan code en gerichte tests,
dan vereiste CI en onafhankelijke review, dan uitsluitend veilig mergen naar main.
Controleer gestapelde afhankelijkheden en voorkom dat een bugfix ongemerkt features meeneemt.

**Rapporteer steeds:** daadwerkelijk gewijzigde code, PR/commit en exact geteste SHA,
PASS/FAIL/NIET GETEST, de nog openstaande blokkade en de volgende **reparatiestap**.
Nooit controles presenteren als opgeleverde functionaliteit. Geen directe commits op main,
geen geforceerde merge, geen deploy/release of externe financiële actie zonder passende toestemming.

---

## 1. Wie en hoe

- **Hoofdproduct (sinds 28-10, B52): ARNET Desktop** — één installeerbare app voor Windows, macOS
  en Linux (Tauri + React + Rust-kern), met edities (E-commerce, Business, Marketing, enz.). De
  Debian 13-distributie (ISO's) is een **optioneel bijproduct**: geen tijd aan ISO-problemen
  besteden tenzij ze Desktop raken. Plan en stand: `docs/DESKTOP.md`.
- Repository: `MrAdo88/ArnetOs-E-commerce-edition` (hier wordt gebouwd).
  `MrAdo88/business-os` mag Claude **alleen lezen** om bruikbare code over te nemen; daar nooit
  iets wijzigen, pushen of workflows starten. `ArnetOS-Unified-Edition` wordt niet gebruikt.
- De founder is Nederlands, werkt alleen vanaf een iPhone en heeft weinig programmeerervaring.
  **Schrijf altijd in gewoon Nederlands**, zonder vakjargon (of leg het uit).
- Claude doet het technische werk; de founder beslist.
- **Één fase tegelijk; wacht op "Akkoord"** voor je aan de volgende begint. Uitzondering (B60, 29-10): voor het
  agents-platform ([`docs/AGENTS-PLATFORM.md`](docs/AGENTS-PLATFORM.md)) gaf de founder één akkoord voor alle fasen;
  meld tussentijds de stand. Zo ook voor de Creative Studio (B65, [`docs/CREATIVE-STUDIO.md`](docs/CREATIVE-STUDIO.md)) de Sintra-benchmark fase 0–3 (B69, [`docs/BENCHMARK-SINTRA.md`](docs/BENCHMARK-SINTRA.md)) de app-koppelingen (B71), de nieuwe gebruikerservaring (B73, [`docs/UX-ONTWERP.md`](docs/UX-ONTWERP.md)) en de koppelingen per editie (B70, [`docs/KOPPELINGEN.md`](docs/KOPPELINGEN.md); schrijfacties naar buiten blijven achter een goedkeuring). Geld, sleutels, publiceren, releases en grote downloads blijven altijd apart vragen.
- Werk volgens **RAMP**: Rules (deze regels) → Augment (tools/skills) → Map (plan) → **Proof**.
  Begin elk nieuw verzoek met een korte analyse van de huidige stand.

## 2. Rapporteren (na elke fase)

1. **Wat is gedaan** — in gewone taal.
2. **Hoe de founder het zelf test** — concrete stappen.
3. **Wat de volgende stap is** — en dat die op akkoord wacht.

Daarbij altijd:
- een **voortgangschecklist**;
- de **herinneringen** voor de founder (zie `docs/VOORTGANG.md`, "Taken buiten Claude") en de
  **open taken per editie** ("Nog te doen: software en tools per editie").

**Nooit beweren dat iets getest of gebouwd is als dat niet zo is.** Zeg precies wat wel en niet is
getest (bijv. "getest tegen een nagebootste server, niet tegen het echte TikTok").

## 3. Veiligheid (niet onderhandelbaar)

- **Geld:** elke actie met geld (budget verhogen, betalingen, facturen versturen, prijzen wijzigen)
  vraagt goedkeuring van de gebruiker, tenzij die per agent zelf een limiet heeft ingesteld.
  Harde limieten per agent en per platform worden nooit overschreden (`approvals.rs`).
- **Actielogboek:** alles wat een agent doet, staat met wie/wat/wanneer/waarom in het logboek.
- **Noodstop:** elke agentstap controleert eerst de noodstop (`runtime.rs`, `guard`).
- **Sleutels:** API-sleutels alleen in de systeem-keyring (`secrets.rs`); **nooit** in code, git,
  logboek of chat. Vraag de founder nooit om een geheime sleutel in de chat te plakken.
- **Eerlijkheid in de app:** "geen gegevens" is geen 0; mislukt of onzeker is nooit "geplaatst";
  niets verzinnen (woorden tussen [haken] vult de gebruiker zelf in).
- Schrijfacties naar externe diensten (Shopify, Supabase, advertentieplatforms, e-mail) alleen met
  uitdrukkelijk akkoord van de founder, ook als er een koppeling (MCP) beschikbaar is.

## 4. Architectuur (kort)

| Map | Wat |
|---|---|
| `crates/arnet-core/` | Rust-kern: SQLite (migraties via `PRAGMA user_version` in `db.rs`), agents, goedkeuringen, keyring, alle bedrijfslogica |
| `runtime/` | `arnet-agentd`: de agent-runtime als systemd-gebruikersdienst (ARNET OS). Zelfde lus (`runtime::run_loop`) draait ook in de app zelf als er geen dienst leeft (Windows, macOS, gewone Linux) |
| `apps/command-center/` | Tauri 2 + React/TypeScript. `src-tauri/src/lib.rs` = commando's naar de kern (Groei in `groei.rs`, openen in `openen.rs`); `src/lib/api.ts` = de koppeling met de kern, `src/lib/rules.ts` = gedeelde rekenregels, `src/lib/mock.ts` = een **demo-backend** (`createMockBackend`) voor de tests. `tauri.desktop.conf.json` = instellingen voor de Desktop-installers |
| `iso/` | live-build: pakketlijsten, hooks, per editie `iso/edities/<id>/` |
| `branding/generate.py` | maakt logo's, achtergronden en thema's per editie |
| `tools/` | installatietest in een VM (`vm-bediening.py`, `vm-installatie.txt`), update-scripts |
| `docs/` | `VOORTGANG.md` (stand + taken), `BESLISSINGEN.md` (B1…), `ARCHITECTUUR.md` (samenhang), handleidingen per fase |

Principes:
- Bedrijfslogica hoort in de **Rust-kern**, niet in de interface. De demo-backend in `mock.ts` volgt
  dezelfde regels; pas die mee aan als je een regel in de kern verandert.
- Een databasewijziging = een nieuwe `SCHEMA_Vnn` in `db.rs`; nooit een oude migratie aanpassen.
  Werk de upgradetest bij (`phase3_database_is_upgraded_without_losing_data`).
- **Alle drie de besturingssystemen** (B52): geen vaste Linux-paden (`/usr`, `/etc`) of Linux-programma's
  (`xdg-open`, `systemctl`, `flatpak`) zonder alternatief of nette melding op Windows/macOS. Bestanden en
  links openen via `openen::open`; sleutels via `secrets.rs` (keyring per systeem); mappen via `dirs`;
  internetverbindingen via `http::agent` (proxy en systeemcertificaten), nooit een eigen `ureq::AgentBuilder`.
- Tijden in de database zijn UTC (`store::now()`); vergelijk nooit lokale tijd met UTC-tekst.
  "Vandaag" tegen een tijdstempel: `created_at >= db::local_day_start()`, niet `today()`.
- Externe API's krijgen een eigen module met tests tegen de testserver `youtube::tests::server`.
- Nieuwe beslissing → regel in `docs/BESLISSINGEN.md`; nieuwe stand → `docs/VOORTGANG.md`.

## 5. Proof: wat je draait vóór een commit

Lever nooit alleen code. Draai wat CI ook draait (`.github/workflows/command-center.yml`):

```sh
cd crates/arnet-core && cargo test                     # kern (ook eens met TZ=Europe/Amsterdam)
cd apps/command-center && npm run typecheck && npm test && npm run build
cd apps/command-center/src-tauri && cargo test
cd runtime && cargo build
cargo clippy --all-targets -- -D warnings              # in crates/arnet-core, runtime en src-tauri
```

- Nieuwe logica = nieuwe tests (Rust-kern) en, bij schermen, een Vitest-test in `App.test.tsx`.
- Waar het kan ook **echt** bewijs: de app op een virtueel scherm (Xvfb) of `arnet-agentd --once`
  op een testdatabase, en voor ISO-werk de installatietest (GitHub Actions → VM-test).
- Lees je eigen diff kritisch na vóór je pusht; los fouten op die je zelf vindt en meld ze.

Eigen skills staan in `.claude/skills/` (bijv. `iso-bouwen-testen` voor ISO's bouwen en testen).

## 6. Git en GitHub

- Werk op een eigen branch, maak een PR, wacht op groene CI. De founder heeft toestemming gegeven
  dat Claude PR's zelf maakt, samenvoegt en ISO-builds start.
- Let op het GitHub Actions-budget (privé repo; door de founder verhoogd op 29-10, maar blijf zuinig): bouw ISO's niet onnodig vaak. Windows- en
  macOS-builds (±2× en ±10× zo duur) alleen handmatig of bij een versie-tag, en alleen als er iets
  nieuws te testen is. Installers voorlopig zonder ondertekening (gratis; met waarschuwing).
- Commitberichten in het Nederlands, met een korte uitleg van het waarom.

## 7. Bekende zwakke plekken (om stap voor stap op te lossen)

- `prettier`/ESLint zitten niet in het project: de TypeScript-controle en de tests zijn de controle
  voor de interface. (Prettier nu invoeren zou ±30 bestanden herschrijven zonder echte winst.)
- Grote bestanden: `mock.ts` (demo-backend, ±2800 regels), `Growth.tsx`, `src-tauri/src/lib.rs`.
  `api.ts` is al opgesplitst (koppeling / `rules.ts` / `mock.ts`).

## 8. Tokens besparen: eerst Graphify (B103)

Deze repo staat in Graphify (een kaart van de code: welke functie wat aanroept, welke bestanden bij
elkaar horen). Vraag eerst Graphify (de `mcp__Graphify__…`-tools) voordat je bestanden opent of
doorzoekt. Open een bestand pas als Graphify ernaar wijst, of als je het gaat wijzigen.

| Vraag | Tool |
|---|---|
| Welke bestanden horen bij deze taak? | `graphify_rank_files` (alleen namen, het goedkoopst) |
| Waar staat functie/type X? | `graphify_find` |
| Hoe werkt iets? | `query_graph`, eerst met `skeleton=true` (alleen opzet); volledige code alleen als nodig |
| Wie roept X aan? | `graphify_callers` |
| Wat raakt een wijziging aan X? | `graphify_impact` |
| Welke tests horen bij X? | `graphify_tests_for` |
| Waar hangt een bestand van af, en wie van hem? | `graphify_file_neighbors` |

- Begin `query_graph` met `budget` 2000–3000; alleen hoger als het antwoord onvolledig is.
- Niet hele mappen lezen of breed zoeken (`grep -r`, `ls -R`) om je te oriënteren: vraag Graphify.
- Lees grote bestanden (`mock.ts`, `Growth.tsx`, `src-tauri/src/lib.rs`) alleen rond de regels die
  je nodig hebt, nooit in één keer helemaal.
- Gewoon tekstzoeken alleen voor letterlijke teksten, instellingen en namen van omgevingsvariabelen.
- De kaart toont de code van de laatste indexering (zie `graph_stats`). Bestanden die je net zelf
  wijzigde, lees je direct.
- Gratis abonnement: max. 3 repo's en 25.000 knooppunten; van documenten alleen `README.md`.
  `docs/` lees je dus gewoon zelf, maar alleen het deel dat je nodig hebt.
