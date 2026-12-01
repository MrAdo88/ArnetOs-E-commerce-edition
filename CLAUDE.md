# CLAUDE.md — werkafspraken voor ARNET

De vaste afspraken van de founder voor dit project. Wat je uit de code of de documentatie zelf kunt halen,
staat hier niet; dit bestand bevat wat je nergens anders vindt.

## Wie en hoe

- **Product:** ARNET Desktop, één installeerbare app voor Windows, macOS en Linux (Tauri + React + Rust-kern),
  met edities (E-commerce, Business, Marketing, …). De Debian-ISO's zijn een bijproduct: alleen tijd aan
  besteden als het Desktop raakt. Stand en plan: `docs/DESKTOP.md`.
- **Repositories:** hier (`MrAdo88/ArnetOs-E-commerce-edition`) wordt gebouwd. `MrAdo88/business-os` alleen
  lezen om code over te nemen (daar niets wijzigen, pushen of starten). `ArnetOS-Unified-Edition` wordt niet
  gebruikt.
- **De founder** is Nederlands, werkt vanaf een iPhone en heeft weinig programmeerervaring. Schrijf in gewoon
  Nederlands en leg vaktermen uit. Claude doet het technische werk; de founder beslist.
- **Akkoord:** één fase tegelijk en wacht op "akkoord" voor de volgende, tenzij de founder voor een heel project
  vooraf één akkoord gaf (dat staat dan in `docs/BESLISSINGEN.md`). Geld, sleutels, publiceren, releases en
  grote downloads vraag je altijd apart, ook binnen zo'n project.
- **Begin** elk nieuw verzoek met een korte analyse van de huidige stand.

## Rapporteren na een fase

1. Wat is gedaan, in gewone taal.
2. Hoe de founder het zelf test, in concrete stappen.
3. Wat de volgende stap is, en dat die op akkoord wacht.

Met een korte voortgangschecklist en de openstaande herinneringen voor de founder (`docs/VOORTGANG.md`,
"Taken buiten Claude"). Zeg precies wat wel en niet getest is ("getest tegen een nagebootste server, niet
tegen het echte TikTok"; "alleen op Linux"). Iets dat niet getest is, noem je ook niet getest.

## Wanneer is iets klaar

Een taak is klaar als:
- vooraf in één of twee zinnen is opgeschreven wat "klaar" betekent (wat de founder straks kan of ziet);
- de lokale controle hieronder groen is, met de exacte versie (SHA) erbij;
- er voor nieuwe logica een test is die zonder de wijziging zou falen;
- waar het kan ook echt bewijs is geleverd (de app op een virtueel scherm, `arnet-agentd --once` op een
  testdatabase, of een testronde tegen een echt model);
- de eigen wijziging (diff) kritisch is nagelezen;
- `docs/BESLISSINGEN.md` (nieuwe beslissing) en `docs/VOORTGANG.md` (nieuwe stand) zijn bijgewerkt.

Bij grote taken: werk in tussenstappen die elk apart te controleren zijn, zet elke tussenstap op de werktak
(commit + push) en meld kort de stand. Laat bij grote of risicovolle wijzigingen een aparte review-agent
de diff beoordelen zonder jouw conclusie mee te geven.

## Veiligheid in het product

- **Geld:** elke actie met geld (budget, betalingen, facturen versturen, prijzen, korting, terugbetalen)
  vraagt goedkeuring van de gebruiker, tenzij die zelf een limiet per agent heeft ingesteld. Harde limieten
  per agent en platform worden nooit overschreden (`approvals.rs`).
- **Logboek en noodstop:** alles wat een agent doet staat met wie/wat/wanneer/waarom in het actielogboek;
  elke agentstap controleert eerst de noodstop (`runtime.rs`, `guard`).
- **Sleutels** staan alleen in de systeem-keyring (`secrets.rs`), niet in code, git, logboek of chat. Vraag de
  founder niet om een sleutel in de chat te plakken; staat er toch een in de chat, gebruik die dan alleen in
  het sleutelveld van de app en herinner de founder eraan de sleutel in te trekken.
- **Eerlijkheid in de app:** "geen gegevens" is geen 0; mislukt of onzeker is nooit "geplaatst"; niets verzinnen
  (woorden tussen [haken] vult de gebruiker zelf in).
- **Schrijven naar buiten** (Shopify, Supabase, advertentieplatforms, e-mail) alleen met uitdrukkelijk akkoord
  van de founder, ook als er een koppeling (MCP) beschikbaar is.

## Architectuurafspraken

- Bedrijfslogica hoort in de Rust-kern (`crates/arnet-core/`), niet in de interface. De demo-backend
  `apps/command-center/src/lib/mock.ts` volgt dezelfde regels: pas die mee aan als je een regel in de kern
  verandert.
- **Eén brein (B208):** ARNET Brain is de ene gedeelde kern voor denken en uitvoeren; ARIA is de assistent
  daarbovenop. Alle agents delen geheugen, plannen, modelkeuze (`modelregister.rs`, `modelkeuze.rs`),
  gereedschap, rechten en aansturing. Kijk vóór je bouwt wat er al is en voeg overlap samen; een tweede
  brein, geheugen, orchestrator of beheer van AI-aanbieders maakt het product onbetrouwbaar. Harness 2.0
  bouwt voort op `werk.rs` (stand en hervatten: `docs/harness/PROGRESS.md`, `ACCEPTANCE.md`, `BLOCKERS.md`).
- Databasewijziging = een nieuwe `SCHEMA_Vnn` in `db.rs`; oude migraties blijven zoals ze zijn. Werk de
  upgradetest bij (`phase3_database_is_upgraded_without_losing_data`).
- Alle drie de systemen (B52): geen vaste Linux-paden of -programma's zonder alternatief op Windows/macOS.
  Openen via `openen::open`, sleutels via `secrets.rs`, mappen via `dirs`, internet via `http::agent`
  (proxy en systeemcertificaten), geen eigen `ureq::AgentBuilder`.
- Tijden in de database zijn UTC (`store::now()`). "Vandaag" tegen een tijdstempel:
  `created_at >= db::local_day_start()`, niet `today()`.
- Externe API's krijgen een eigen module met tests tegen de testserver `youtube::tests::server`.
- Bekend: geen Prettier/ESLint (bewust); de typecontrole en tests zijn de controle voor de interface.
  Grote bestanden (`mock.ts`, `Growth.tsx`, `src-tauri/src/lib.rs`) lees je rond de regels die je nodig hebt.

## Lokale controle vóór een commit of samenvoeging

Dezelfde stappen als `.github/workflows/command-center.yml`:

```sh
cd crates/arnet-core && cargo test                     # ook eens met TZ=Europe/Amsterdam
cd apps/command-center && npm run typecheck && npm test && npm run build
cd apps/command-center/src-tauri && cargo test
cd runtime && cargo build
cargo clippy --all-targets -- -D warnings              # in crates/arnet-core, runtime en src-tauri
```

Ervaring uit eerdere sessies:
- Laat tijdens de kerntests geen Ollama en geen app draaien: tests worden dan traag of falen op tijd.
- Na het samenvoegen van `main` eerst `npm ci` in `apps/command-center` (nieuwe pakketten).
- Bij "schijf vol" de `target/`-mappen van src-tauri en runtime opruimen.
- Nieuwe logica krijgt een test in de kern; schermen een Vitest-test in `App.test.tsx`.

## Git, GitHub en kosten

- Werk op een eigen branch, haal eerst `main` erin en controleer per bestand of `main` het intussen wijzigde
  (zo draai je geen nieuwere fixes terug). Samenvoegen alleen met akkoord van de founder; meld de SHA waarop
  de lokale controle groen was.
- Meerdere sessies werken tegelijk: kijk vlak voor je een beslissingsnummer (B…) of versienummer gebruikt op
  `origin/main` welk nummer vrij is.
- GitHub Actions kost geld (founder 27-11: ±$30 per dag was te veel, B367): de controle draait alleen nog op
  `main` na het samenvoegen, niet bij elke PR. **Hooguit één Desktop-release per dag**, verzameld, en alleen
  op uitdrukkelijk verzoek van de founder; kijk eerst of een andere sessie vandaag al een release maakte en voeg
  je werk daaraan toe. Windows- en macOS-builds (±2× en ±10× zo duur) alleen voor zo'n release. Een mislukte
  release niet blind herhalen: eerst de oorzaak.
  Een release start je met `desktop.yml` (workflow_dispatch op `main`, `release: desktop-vX.Y.Z`). Krijgt de
  Mac-build geen machine (afgebroken zonder stappen), dan één keer de mislukte jobs opnieuw starten.
- Commitberichten in het Nederlands, met een korte uitleg van het waarom. Installers zijn (nog) niet
  ondertekend.

## Code verkennen

De repo staat in Graphify (een kaart van de code). Gebruik die eerst voor structuurvragen (waar staat X, wie
roept X aan, wat raakt een wijziging); tekstzoeken voor letterlijke teksten en instellingen, en `git grep`
in plaats van `grep -r` (dat doorzoekt ook `target/` en `node_modules/`). De kaart loopt achter op net
gewijzigde bestanden; gratis abonnement: max. 3 repo's, 25.000 knooppunten, van documenten alleen
`README.md`.

Eigen skills: `.claude/skills/` (bijv. `iso-bouwen-testen`).
