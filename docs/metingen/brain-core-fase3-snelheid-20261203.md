# Brain Core fase 3: hoe snel is `kennis()`? (3-12-2026)

**Vraag:** fase 3 liet alle agents en ARIA hun kennis via één route halen (`brain_core::kennis()`):
eigen kennis (goedgekeurd geheugen + Learning Studio, `leren::context`) plus openbare kennis
(`brain_shared::reference_notes`). In `docs/BRAIN-CORE.md` stond nog open: "Snelheidswinst van
fase 3 is nog niet gemeten."

## Opzet
- **Gegevens:** een kopie van de echte database van de founder (SQLite-backup, 3-12-2026 ~02:00), niet
  de draaiende app. Inhoud: 29 goedgekeurde herinneringen (10 bij Marketing, 5 bij Growth, 5 voor
  iedereen …), 0 Learning Studio-bronnen, 0 rijen in de openbare kenniscache.
- **Code:** `main` op `acb7aeb9`, release-build (GNU-toolchain, Windows 11).
- **Meting:** per vraag 25 keer `brain_core::kennis()` en 25 keer alleen `leren::context()` (= wat
  er vóór fase 3 al gebeurde); mediaan. Eerst één ronde opwarmen. De pc stond tijdens de meting
  rond 100% processorbelasting (andere builds), dus dit zijn eerder bovengrenzen.

## Uitkomst

| Agent | Vraag | `kennis()` | eigen kennis | openbare kennis (verschil) | tekens eigen kennis | openbare notities |
|---|---|---|---|---|---|---|
| assistent | Hoe ging de verkoop deze week? | 2,95 ms | 2,87 ms | 0,08 ms | 922 | 0 |
| marketing | Schrijf drie social-media posts voor de bamboe telefoonhoes | 3,76 ms | 3,79 ms | 0,00 ms | 5694 | 0 |
| klantenservice | Wat is onze retourtermijn? | 2,86 ms | 2,68 ms | 0,18 ms | 922 | 0 |
| growth | Hoe krijg ik meer bezoekers op mijn webshop zonder budget? | 3,37 ms | 3,23 ms | 0,14 ms | 2726 | 0 |
| ceo | Wat moet ik vandaag als eerste doen? | 2,91 ms | 2,69 ms | 0,21 ms | 1810 | 0 |
| finance | Wat is btw en hoe werkt de aangifte? | 2,93 ms | 2,80 ms | 0,14 ms | 2185 | 0 |
| **gemiddeld** | | **3,13 ms** | **3,01 ms** | **0,12 ms** | | |

## Conclusie
- **Fase 3 maakt het niet trager:** de hele kennisroute kost ±3 ms per vraag, waarvan de nieuwe
  openbare kennis ±0,1 ms (±4%). Naast een AI-antwoord (seconden) is dat verwaarloosbaar.
- **Er is ook geen snelheidswinst om te claimen:** fase 3 bundelde de route, maar de eigen kennis
  wordt nog precies zo opgehaald als ervoor. "Sneller zoeken" was in fase 3 bewust niet gedaan.
- **Openbare kennis kwam bij geen van de zes vragen mee:** de openbare kenniscache van deze
  installatie is leeg. Pas als er (ondertekende) openbare notities zijn, kost en levert dat deel iets.
  Dan opnieuw meten, samen met het eerder uitgestelde "sneller zoeken".

## Herhalen
Een klein Rust-programma tegen `arnet-core` (per pad), met als argument een map met `data/arnet.db`
(kopie) en `config/`: per vraag `brain_core::kennis(&conn, &settings, agent, vraag)` en
`leren::context(&conn, &settings, agent, vraag)` timen met `std::time::Instant`, mediaan van 25.
