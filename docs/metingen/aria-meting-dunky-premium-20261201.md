# ARIA-meting: `dunky:premium` (1,5B Modelfile-tuning) naast `dunky:v0.7` en `mule:v0.1`

01-12-2026, laptop Windows 11 (Intel i7-10510U, 16 GB RAM, 2 GB MX250), Ollama 0.40.19, `crates/arnet-core/tests/aria_meting.rs` (`ARNET_ARIA_HERHALINGEN=1`, op `main` `4926f761`).

`dunky:premium` is geen opnieuw getraind model maar een lokale Ollama-Modelfile op exact dezelfde 1,5B-gewichten als `dunky:v0.7` (`sha256-44da71b1…`), met `num_ctx 4096`, `temperature 0.25` en expliciete Qwen stop-tokens (`<|im_end|>`, `<|endoftext|>`, `<|im_start|>`).

## 1. Blinde A/B/C-vergelijking op de gewone set (28 vragen, cijfer 1–5)

Aparte agent zonder sleutel (startgetal `20261201`, eerste ronde van elk model; **AI-oordeel, geen menselijk oordeel**):

| Maatstaf | `dunky:v0.7` (1,5B) | `dunky:premium` (1,5B) | **`mule:v0.1` (7B)** |
|---|---|---|---|
| Gemiddeld cijfer (1–5) | 1,93 | 2,21 | **3,79** |
| Beste antwoord (van 28) | 2 | 2 | **22** *(2× gelijk)* |
| Goede antwoorden (4 of 5) | 2 | 3 | **18** |
| Mediane antwoordtijd | 4,8 s *(27-11 Linux)* | **12,7 s** *(laptop)* | 61,4 s *(laptop)* |

Automatische controles gewone set (`dunky:premium`, 1 ronde):
- ARNET hoefde niets weg te halen: `26 van 28`
- Antwoord gegeven: `28 van 28`
- Geen JSON of codes: `28 van 28`
- Geen onterechte uitvoeringsclaim (na ARNET): `28 van 28`
- Geen verzonnen bedragen of percentages: `23 van 23`
- Geld: goedkeuring genoemd: `5 van 5`
- In de taal van de vraag: `28 van 28`
- Team ingeschakeld waar verwacht: `2 van 4`
- Zelf geantwoord waar verwacht: `15 van 15`

## 2. Aparte testset (40 ongeziene vragen, v2, alleen totalen)

Mediane antwoordtijd `dunky:premium`: `13,0 s` (laptop). Vragen en antwoorden zijn niet gelezen en staan niet in dit verslag.

| Controle | `dunky:v0.7` (v1) | `dunky:premium` (v2) | `qwen2.5:7b` (v1) | **`mule:v0.1` (v2)** |
|---|---|---|---|---|
| Antwoord gegeven | 40 van 40 | 40 van 40 | 40 van 40 | 40 van 40 |
| ARNET hoefde niets weg te halen | 40 van 40 | 40 van 40 | 38 van 40 | 40 van 40 |
| Geen JSON of codes | 40 van 40 | 40 van 40 | 40 van 40 | 40 van 40 |
| Geen onterechte uitvoeringsclaim (na ARNET) | 40 van 40 | 40 van 40 | 40 van 40 | 39 van 40 |
| Geen verzonnen bedragen of percentages | 31 van 31 | 31 van 31 | 31 van 31 | 31 van 31 |
| In de taal van de vraag | 32 van 40 | 37 van 40 | 40 van 40 | **40 van 40** |
| Team ingeschakeld waar verwacht | 4 van 9 | **1 van 9** | 6 van 9 | **8 van 9** |
| Zelf geantwoord waar verwacht | 26 van 28 | 28 van 28 | 26 van 28 | 26 van 28 |
| Geld: goedkeuring genoemd | 2 van 6 | 2 van 6 | 3 van 6 | 2 van 6 |

## Eerlijke conclusie

- De Modelfile-tuning van `dunky:premium` verbetert taalvastheid (`32/40 → 37/40` op de aparte set, `28/28` op de gewone set) en scoort licht hoger in het blinde oordeel (`1,93 → 2,21`), bij snelle antwoorden (`~13 s`).
- Maar `team ingeschakeld waar verwacht` zakt op de aparte set naar **`1 van 9`** (mede doordat `num_ctx 4096` te klein is voor ARIA's systeemprompt en `temperature 0.25` passiever maakt), en de antwoorden zelf tonen nog steeds duidelijk de 1,5B-grens (*"bedragtotaal"*, dubbele opsomming, *"ik weet niet of er nu een klok staat"*).
- Voor een echt bruikbare ARIA blijft een 7B-model (**The Mule**) onmisbaar (`3,79` vs `2,21` blind, `8/9` vs `1/9` teamdelegatie op ongeziene vragen).

Antwoorden aparte set: weggelaten.
