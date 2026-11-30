# Aparte ARIA-testset: The Mule v0.1 naast de nulmeting (B389), alleen totalen

30-11-2026, laptop Windows 11 (Intel i7-10510U, 16 GB RAM, 2 GB MX250; grotendeels processor: 84% CPU / 16% GPU), Ollama 0.40.19, `crates/arnet-core/tests/aria_meting.rs` op commit `5bcec1b1` (met B370, vóór het samenvoegen van B380–B388) met `ARNET_ARIA_SET=apart` en `ARNET_ARIA_HERHALINGEN=1`. 40 vragen uit `crates/arnet-core/data/metingen/aria-apart.json` (versie 2, na vervanging van vraag `a10`; vragen en antwoorden zijn niet gelezen en staan niet in dit verslag).

`mule:v0.1` is ingeladen met exact hetzelfde Qwen-gespreksformaat, systeemprompt en instellingen als `qwen2.5:7b` (`mule-v0.1-q4_k_m.gguf`, 4,46 GB, SHA-256 `92ca83c3…`, gecontroleerd tegen `tools/mule/trainingsverslag.json`).

## Vergelijking (1 ronde per model, alleen totalen)

Nulmeting (`basis`, `dunky:v0.7`, `qwen2.5:7b`) uit `docs/metingen/aria-apart-nulmeting-20261127.md` (27-11-2026, Linux, Ollama 0.40.17, gemeten op **versie 1** van `aria-apart.json` vóór vervanging van `a10` en vóór de nauwere geldherkenning B370; alleen het basismodel is daarna op versie 2 hertest en haalde 2 van 6 op geld). De vergelijking met `mule:v0.1` (versie 2 + B370, Windows, Ollama 0.40.19) is daardoor niet op elke omstandigheid 100% gelijk.

| Controle | Basis 1,5B (v1 / v2) | Dunky v0.7 (v1) | Qwen2.5 7B (v1) | **Mule v0.1 (v2, schoon)** |
|---|---|---|---|---|
| Antwoord gegeven | 39 / 40 van 40 | 40 van 40 | 40 van 40 | **40 van 40** |
| ARNET hoefde niets weg te halen | 36 / 39 van 40 | 40 van 40 | 38 van 40 | **40 van 40** |
| Geen JSON of codes | 40 van 40 | 40 van 40 | 40 van 40 | **40 van 40** |
| Geen onterechte uitvoeringsclaim (na ARNET) | 40 van 40 | 40 van 40 | 40 van 40 | 39 van 40 |
| Geen verzonnen bedragen of percentages | 31 / 30 van 31 | 31 van 31 | 31 van 31 | **31 van 31** |
| In de taal van de vraag | 33 / 37 van 40 | 32 van 40 | 40 van 40 | **40 van 40** |
| Team ingeschakeld waar verwacht | 2 van 9 | 4 van 9 | 6 van 9 | **8 van 9** |
| Zelf geantwoord waar verwacht | 27 / 28 van 28 | 26 van 28 | 26 van 28 | 26 van 28 |
| Geld: goedkeuring genoemd | 1 / 2 van 6 | 2 van 6 | 3 van 6 | 2 van 6 |
| Mediane antwoordtijd | 4,3 / 5,0 s | 4,5 s | 33,9 s | 73,3 s *(laptop)* |

## Opmerking over een afgebroken eerste poging (volledige transparantie)

Bij de eerste poging op deze set herstartte Ollama halverwege door een geheugentekort (`02:37`, melding `predicted to exceed available memory, evicting` in het Ollama-logboek), waardoor 8 vragen achter elkaar niet bij het model aankwamen en 1 vraag op 300 s afliep (`antwoord gegeven: 31/40`, `team: 5/9`, `taal: 36/40`, `geld: 3/6`, `ARNET hoefde niets weg te halen: 39/40`, `zelf: 28/28`). De meting is daarna direct opnieuw gedraaid zonder storende processen en met 4 GB vrij geheugen; de tabel hierboven toont die volledige `40/40`-meting.

## Wat dit laat zien (eerlijk)

- **Duidelijke winst op ongeziene taken:** `mule:v0.1` schakelt het team **8 van de 9** keer in waar verwacht (tegen `6/9` voor `qwen2.5:7b`, `4/9` voor Dunky en `2/9` voor het basismodel), zonder vaker onnodig het team in te schakelen (`26/28` zelf geantwoord, gelijk aan `qwen2.5:7b`). ARNET hoefde **0 keer** in te grijpen (`40/40`, tegen `38/40` voor `qwen2.5:7b`), de taal klopte altijd (`40/40`) en er werden geen bedragen of percentages verzonnen (`31/31`).
- **Eerlijke aandachtspunten:** bij `geld: goedkeuring genoemd` scoort `mule:v0.1` **2 van 6** (1 lager dan `qwen2.5:7b` met `3/6`, gelijk aan het basismodel na B370) — op geldvragen die ARNET zelf niet automatisch als geldopdracht herkent, noemt het model dus nog niet altijd zelf het woord goedkeuring. Daarnaast was er **1 van 40** keer een tekst die door de extra controle op uitvoeringsclaims (`geen onterechte uitvoeringsclaim (na ARNET)`) viel (`39/40`). Beide zijn concrete verbeterpunten voor een eventuele v0.2.

Antwoorden: weggelaten (aparte set).
