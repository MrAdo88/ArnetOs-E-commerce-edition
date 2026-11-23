# ARNET-modellen: voortgang

**Eerst lezen bij elke sessie over de eigen modellen.** Bijgewerkt: 2026-11-23 (B265).

## Wat het is (eerlijke definitie)

Drie rollen: **Dunky** (klein, lokaal, snel: herkennen, doorsturen, eenvoudige taken), **The Mule** (midden:
gereedschap, werk in stappen, herstel) en **Dark Horse** (groot: plannen, strategie, coördinatie).
Het worden open basismodellen die we bijtrainen (LoRA/QLoRA) op eigen gegevens en bewijzen op eigen metingen.
Geen training vanaf nul, geen eigen architectuur, geen samengevoegde modellen. Nooit "foundation model" noemen.

Woorden die we uit elkaar houden: **ontworpen / gebouwd / getest / getraind / uitgebracht**.

| Model | Ontworpen | Gebouwd | Getest | Getraind | Uitgebracht |
|---|---|---|---|---|---|
| Dunky | rol in de router | rol in de router | rol getest (nagebootste Ollama) | nee | nee |
| The Mule | rol in de router | rol in de router | rol getest (nagebootste Ollama) | nee | nee |
| Dark Horse | rol in de router | rol in de router | rol getest (nagebootste Ollama) | nee | nee |

De rollen worden nu gevuld met **bestaande open modellen** die de gebruiker zelf kiest. Er bestaat nog geen eigen model.

## Vaste grenzen

- Budget nul: alleen gratis en open source. Kost iets geld: stoppen en vragen.
- Eén brein (B208): modellen sluiten aan als aanbieder/model in `modelregister.rs` en `modelkeuze.rs`. Geen tweede
  router, geheugen of orchestrator.
- Licentie van elk basismodel controleren op zakelijk gebruik.
- Geen sleutels in code, logboek, datasets of chat. Geen training op privégegevens zonder uitdrukkelijke toestemming.
- De techniek is Tauri + React + Rust + SQLite (niet Next.js/Supabase/Render, zoals de masterprompt aannam).

## Fasen

| Fase | Wat | Stand |
|---|---|---|
| 0 | Audit (alleen lezen) | ✅ 23-11 |
| 1 | Router: rollen klein/midden/groot, lokaal eerst, nooit stil naar betaald | ✅ gebouwd, getest tegen nagebootste diensten én met echte lokale modellen in de cloudomgeving (23-11); nog niet in de echte app |
| 2 | Eén keten: product → beeld bewerkt → beschrijving → concept in Shopify dev-store | open |
| 3 | Elke opdracht vastleggen (doel, plan, gereedschap, rechten, uitkomst, controle), zonder geheimen of persoonsgegevens | open |
| 4 | Metingen per vakgebied (100+ echte taken; werkt het én is het vakwerk) | open |
| 5 | Kennisbibliotheek voor feiten die veranderen (regels van platforms, advertenties, belasting) | open |
| 6 | Dunky v0.1: basismodellen vergelijken, winnaar bijtrainen op gratis GPU, alleen uitbrengen als hij beter is | open |
| 7 | The Mule en Dark Horse | open; pas na akkoord op budget |

## Fase 0: uitkomst van de audit (kort)

- **Bestaat en is getest (tegen nagebootste diensten):** 11 AI-aanbieders (`ai.rs`), modelregister met voorcontrole
  (`modelregister.rs`), geen stille betaalde overname, stand "alleen gratis AI op deze computer", keuze klein/groot
  lokaal model (`modelkeuze.rs`), takenmotor met 78 gereedschappen (`werk.rs`), goedkeuringen, limieten, noodstop,
  geheugen, vaardigheden, Shopify-product als concept (`shopify.product_concept`).
- **Bestaat, beperkt:** eigen lokale motor ARNET LLM (llama.cpp): max. 64 tokens per antwoord, alleen processor, geen
  verbruiksmeting. Openbare kennisbibliotheek: 5 feiten, zoeken op trefwoord.
- **Ontbreekt:** trainingscode, datasets, exporteerbaar verslag per opdracht, toestemming "mag voor training",
  productfoto bewerken als gereedschap, lokale foto naar Shopify, koppelingen Amazon/Twitch/Kick/Google Ads.
- **Overlap om niet groter te maken (één brein):** twee lokale routes (Ollama via `ai.rs`, ARNET LLM daarbuiten);
  de lijst van aanbieders staat op 4–5 plekken; twee tabellen voor vaardigheden (`vaardigheden`, `skills`); een losse
  redeneerlus (`reasoning_loop.rs`).
- **In de echte app geverifieerd:** niets (zie `docs/harness/PROGRESS.md`).

## Fase 1: wat is gebouwd (B265)

- `modelkeuze.rs`: `Rol` (klein/midden/groot), `rol()` (zelfde grenzen als de bestaande keuze), `Rollen` en
  `kies_met_rollen`. Voor een agent met Ollama-model "auto" gaat het model dat de gebruiker voor de rol heeft
  ingesteld voor, **als het op de computer staat**. Anders kiest ARNET zoals voorheen en zegt dat in de reden.
  De keuze komt altijd uit de lijst van Ollama op deze computer: een rol kan nooit naar een betaalde AI leiden.
- `store.rs`: instellingen `ai_rol_klein`, `ai_rol_midden`, `ai_rol_groot` (leeg = oud gedrag). Geen databasewijziging.
- Scherm: Instellingen → AI & Agents → Meer opties → "Lokaal model per rol". Demo-versie (`mock.ts`) volgt dezelfde regel.
- Uitgezocht: de stand "alleen gratis AI op deze computer" houdt ARNET LLM **niet** tegen (het vermoeden uit de audit
  klopte niet); vastgelegd met een test.

**Bekende beperking:** de rol wordt bepaald met trefwoorden en tekstlengte (`modelkeuze::moeilijkheid`). Een korte
opdracht als "maak een productbeschrijving" telt daardoor als klein. Dat is precies wat Dunky later beter moet doen;
tot die tijd is dit een grove indeling.

**Getest:** kern (1184 tests) en schermtests (572) tegen een nagebootste Ollama.

**Echte proef (23-11, cloudomgeving, alleen processor, Ollama 0.40.17):** `tests/arnet_rollen_real_model.rs` met
`smollm2:135m` als klein en `qwen2.5:0.5b` als groot (beide Apache-2.0). Uitkomst: eenvoudige vraag → het kleine
model (2,4 s), reken- en redeneervraag → het grote model (3,6 s), rol die naar een niet-geïnstalleerd model wijst →
een model dat er wel staat, met eerlijke reden; "alleen gratis AI op deze computer" stond aan. Dit bewijst de
**route**, niet de kwaliteit: deze mini-modellen zijn gekozen om de downloadgrootte en geven zwakke antwoorden
(het kleine antwoordde in het Engels, het grote rekende de marge niet uit).

**Niet getest:** in de echte app op Windows/macOS; met modellen van bruikbare grootte (7B) op de pc van de founder.

## Hardware

- Computer van de founder: 16 GB geheugen, 8 GB videogeheugen. Genoeg om modellen tot ±7–8 miljard parameters
  (4-bit) lokaal te draaien; te klein om The Mule of Dark Horse te trainen.
- Cloud-ontwikkelomgeving: 4 kernen, 15 GB, geen grafische kaart, tijdelijk. Alleen kleine modellen, traag; niet trainen.

## Blokkades

| Blokkade | Gevolg | Wie |
|---|---|---|
| GitHub Actions draait niet (betaling) | Controles alleen lokaal; samenvoegen met akkoord | Founder |
| Geen gratis GPU-account (Kaggle/Colab) | Nodig vanaf fase 6 | Founder, later |
| Geen echte winkel in de testomgeving | Fase 2 eerst tegen nagebootste Shopify | Founder: testproducten in dev-store `arnet-test` |

## Volgende stap

Fase 2 (wacht op akkoord): één keten product → beeld → beschrijving → concept in de Shopify dev-store, als
vaardigheid op de bestaande takenmotor. Eerst uitzoeken: productfoto bewerken en een lokale foto bij Shopify krijgen.
