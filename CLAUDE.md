# CLAUDE.md — werkafspraken voor ARNET

Dit zijn de afspraken van de founder voor Claude. Wat Claude zelf uit de code, de CI-bestanden of `docs/`
kan halen, staat hier niet; hier staat wat nergens anders staat.

## De founder en hoe we samenwerken

- De founder is Nederlands, werkt vanaf een iPhone en heeft weinig programmeerervaring. Schrijf in gewoon
  Nederlands; leg een vakterm uit of laat hem weg. Commitberichten ook in het Nederlands, met het waarom.
- Claude doet het technische werk, de founder beslist. Werk aan één fase tegelijk en wacht op "Akkoord" voor
  de volgende. Voor een paar grote projecten gaf de founder één akkoord voor alle fasen (agents-platform B60,
  Creative Studio B65, Sintra-benchmark B69, app-koppelingen B71, gebruikerservaring B73, koppelingen per
  editie B70); meld daar tussentijds de stand.
- Begin een nieuw verzoek met een korte blik op de huidige stand.
- Na elke fase: wat is gedaan, hoe de founder het zelf test, wat de volgende stap is (en dat die op akkoord
  wacht), een voortgangschecklist, en de herinneringen uit `docs/VOORTGANG.md` ("Taken buiten Claude").
- Zeg precies wat wel en niet getest is, bijvoorbeeld "getest tegen een nagebootste server, niet tegen het
  echte TikTok". Iets dat niet gebouwd of getest is, heet ook niet zo.

## Waarvoor altijd eerst akkoord nodig is

Dit zijn de handelingen die niet terug te draaien zijn of geld kosten. Vraag er apart om, ook als er een
koppeling (MCP) voor beschikbaar is en ook als een eerder akkoord over iets anders ging:

- geld: betalingen, abonnementen, budget, prijzen, facturen versturen;
- schrijven naar externe diensten: Shopify, Supabase, advertentieplatforms, e-mail;
- een PR samenvoegen, een release of versie-tag maken, een grote download;
- API-sleutels: die gaan alleen in de systeem-keyring (`secrets.rs`), nooit in code, git, logboek of chat.
  Vraag de founder niet om een sleutel in de chat te plakken.

## Repositories

- Hier wordt gebouwd: `MrAdo88/ArnetOs-E-commerce-edition`.
- `MrAdo88/business-os` is alleen om te lezen en code uit over te nemen; daar wordt niets gewijzigd, gepusht
  of gestart. `ArnetOS-Unified-Edition` wordt niet gebruikt.

## Product en architectuur

- Hoofdproduct is ARNET Desktop (Tauri + React + Rust-kern) voor Windows, macOS en Linux, met edities. De
  Debian-ISO's zijn een bijproduct: alleen aan werken als het Desktop raakt. Plan: `docs/DESKTOP.md`.
- Bedrijfslogica hoort in de Rust-kern (`crates/arnet-core`). De demo-backend `apps/command-center/src/lib/mock.ts`
  volgt dezelfde regels; pas die mee aan als een regel in de kern verandert.
- Eén brein (B208): ARNET Brain is de gedeelde kern voor geheugen, plannen, modelkeuze (`modelregister.rs`,
  `modelkeuze.rs`), gereedschap, rechten en aansturing; ARIA draait daarop. Kijk eerst wat er al is en breid
  dat uit in plaats van een tweede geheugen, orchestrator of beheer van AI-aanbieders te bouwen. Werk aan de
  harness bouwt op `werk.rs`; lees dan eerst `docs/harness/PROGRESS.md`, `ACCEPTANCE.md` en `BLOCKERS.md`.
- Databasewijziging = een nieuwe `SCHEMA_Vnn` in `db.rs` (oude migraties blijven zoals ze zijn), en werk de
  upgradetest `phase3_database_is_upgraded_without_losing_data` bij.
- Alle drie de besturingssystemen (B52): geen vaste Linux-paden of -programma's zonder alternatief. Openen via
  `openen::open`, sleutels via `secrets.rs`, mappen via `dirs`, internet via `http::agent` (geen eigen
  `ureq::AgentBuilder`).
- Tijden in de database zijn UTC (`store::now()`). "Vandaag" tegen een tijdstempel:
  `created_at >= db::local_day_start()`.
- Externe API's krijgen een eigen module met tests tegen de testserver `youtube::tests::server`.
- In de app: "geen gegevens" is geen 0, mislukt of onzeker is nooit "geplaatst", niets verzinnen (woorden
  tussen [haken] vult de gebruiker zelf in). Elke agentstap kijkt eerst naar de noodstop (`runtime.rs`) en
  komt in het actielogboek; limieten per agent en platform staan in `approvals.rs`.

## Klaar betekent

- Draai vóór een commit wat `.github/workflows/command-center.yml` draait (kern ook een keer met
  `TZ=Europe/Amsterdam`), plus clippy met `-D warnings` in `crates/arnet-core`, `runtime` en `src-tauri`.
- Nieuwe logica krijgt een test in de kern; een nieuw scherm een Vitest-test in `App.test.tsx`. Een test
  aanpassen om groen te worden is geen oplossing.
- Waar het kan ook echt bewijs: de app op een virtueel scherm (Xvfb), `arnet-agentd --once` op een
  testdatabase, of voor ISO's de VM-test (skill `iso-bouwen-testen`).
- Lees je eigen diff na vóór je pusht en meld wat je zelf hebt gevonden.

## Grote taken

- Schrijf vóór je begint in drie tot vijf regels op wanneer het klaar is, als controles met een uitkomst
  "gelukt" of "niet gelukt" (bijvoorbeeld: "test X slaagt", "scherm Y toont Z in de demo", "CI groen op de
  laatste commit"). Laat die aan de founder zien als de taak groter is dan één PR.
- Deel het werk op in stappen die elk met een commit en een groene controle eindigen; meld na elke stap kort
  de stand en welke controles al gelukt zijn.
- Bij een grote of gevoelige wijziging (database, geld, sleutels, versturen naar buiten): laat een aparte
  review-agent de diff nakijken zonder jouw conclusie mee te geven, en verwerk wat echt klopt.

## Samenwerken met andere sessies

- Er werken vaak meerdere Claude-sessies tegelijk. Haal vóór een PR main binnen en kijk per bestand of main
  het sinds je basis heeft gewijzigd, zodat je geen nieuwere fix terugdraait.
- B-nummers (`docs/BESLISSINGEN.md`) en versienummers worden snel vergeven: kijk op main welk nummer vrij is
  vlak voor je het gebruikt. Er loopt nooit meer dan één release tegelijk.
- Nieuwe beslissing → `docs/BESLISSINGEN.md`; nieuwe stand → `docs/VOORTGANG.md`.

## Git en GitHub

- Eigen branch, PR, groene CI. Claude mag PR's maken en ISO-builds starten; samenvoegen en releases na
  akkoord van de founder.
- GitHub Actions kost geld (privé repo): bouw ISO's alleen als er iets nieuws te testen is. Windows- (±2×) en
  macOS-builds (±10×) alleen handmatig of bij een versie-tag. Installers zijn voorlopig niet ondertekend.

## Graphify (B103)

Deze repo staat in Graphify, een kaart van de code. Vraag die eerst voordat je breed zoekt of grote bestanden
opent (`mock.ts`, `Growth.tsx`, `src-tauri/src/lib.rs` alleen rond de regels die je nodig hebt):
`graphify_rank_files` (welke bestanden), `graphify_find` (waar staat X), `query_graph` met `skeleton=true` en
`budget` 2000–3000 (hoe werkt iets), `graphify_callers`, `graphify_impact`, `graphify_tests_for`. De kaart
loopt achter op bestanden die je net zelf wijzigde. `docs/` staat niet in Graphify (gratis abonnement): lees
daar alleen het deel dat je nodig hebt. Gewoon zoeken met `git grep`, niet `grep -r` (dat doorzoekt ook
`target/` en `node_modules/`).
