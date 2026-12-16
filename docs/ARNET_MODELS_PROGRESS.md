# ARNET-modellen: voortgang

**Eerst lezen bij elke sessie over de eigen modellen.** Bijgewerkt: 2026-12-15 (t/m B511: vast zakelijk rekengereedschap `rekenen.zakelijk` en ARIA-voorberekening gebouwd na Dark Horse-nulmeting B510).

## Wat het is (eerlijke definitie)

Drie rollen: **Dunky** (klein, lokaal, snel: herkennen, doorsturen, eenvoudige taken), **The Mule** (midden:
gereedschap, werk in stappen, herstel) en **Dark Horse** (groot: plannen, strategie, coördinatie).
Het worden open basismodellen die we bijtrainen (LoRA/QLoRA) op eigen gegevens en bewijzen op eigen metingen.
Geen training vanaf nul, geen eigen architectuur, geen samengevoegde modellen. Nooit "foundation model" noemen.

Woorden die we uit elkaar houden: **ontworpen / gebouwd / getest / getraind / uitgebracht**.

| Model | Ontworpen | Gebouwd | Getest | Getraind | Uitgebracht |
|---|---|---|---|---|---|
| Dunky | rol in de router; v0.1: basismodel en doelen gekozen | rol in de router; trainingsvoorbeelden en script | v0.1–v0.8 + `dunky:premium` gemeten (77 taken + 28 ARIA + 40 apart) | **ja, v0.7** (26-11, B326; adapter in de repository) | nee (1,5B-plafond voor ARIA; alleen lokaal proefmodel) |
| The Mule | rol in de router; Qwen2.5-7B-Instruct (Apache-2.0) voor ARIA | `maak_v04_data.py` (`369` train / `49` val, B403 `system_compact` + `vak4` verlopen regels en korte NL-teksten, zonder Claude/OpenAI), SQLite Leerbank-export (`leerbank_uit_sqlite`), Colab-notebook (`arnet-mule-v0.4`), `Modelfile.mule`, `ollama_beheer::MULE` | **v0.4 gemeten (B506):** op alle 190 B428-vakgebiedstaken **`177/190` (`0,911`, vakwerk `0,980`)** — hoogste score van alle 5 modellen (`dunky:v0.7` `174/190`, `mule:v0.3` `165/190`, `qwen2.5:7b` `155/190`), `39/40` regels (`7/8` verlopen), `0` CJK; op ARIA 28 gewone vragen **`28/28`, `5/5` geld, `4/4` team, `15/15` zelf, `25/28` taal** (+2 t.o.v. v0.3) en Arabisch opgelost; op 40 `aria-apart` `34/40` (6 CPU-time-outs op B502-prompt, `40/40` JSON/claim, `38/40` ingreep/taal) | **ja, v0.4** (14-12 Colab T4 `110,8 min`, `eval_loss 0,8313 → 0,8050`, `tools/mule/trainingsverslag-v0.4.json`, lokale GGUF `85f3686d…`) | nee (wacht op release-besluit & herkomstcheck van de founder) |
| Dark Horse | rol in de router; niet-denkende 14B Apache-2.0-kandidaat geselecteerd op bewijs (`qwen2.5-coder:14b` verslaat `deepseek-r1:14b`) | rol in de router + vaste 24-taken Dark Horse-set (`dark-horse.json` v1) + `meting::strip_think` | **nulmeting gedraaid (B510, € 0, pure CPU):** `qwen2.5-coder:14b` **`19/24` (`0,785`, 0 time-outs, `30,0 min`)** vs `mule:v0.4` **`19/24` (`0,715`, 0 time-outs, `12,4 min`, `4/4` regels)** vs `deepseek-r1:14b` **`8/24` (`0,313`, `11/24` time-outs, `106,6 min`)**; live rollen-routetest `arnet_rollen_real_model` (Klein/Dunky + Groot/Dark Horse) **4/4 geslaagd** (`qwen2.5:1.5b` + `qwen2.5-coder:14b`, `200,6 s`) | nee | nee |

De rollen worden nu gevuld met **bestaande open modellen** die de gebruiker zelf kiest. Er is nog geen eigen model openbaar uitgebracht (`dunky:v0.7`, `mule:v0.1`, `mule:v0.2`, `mule:v0.3` en `mule:v0.4` staan als lokale proefversies; **`mule:v0.4`** bevat geen Claude/OpenAI-uitvoer en is de nieuwste lokale release-kandidaat zodra herkomst/voorwaarden zijn afgewogen).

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
| 2 | Eén keten: product → beeld bewerkt → beschrijving → concept in Shopify dev-store | ✅ gebouwd en getest tegen nagebootste diensten (23-11, B269); echte proef (Studio-motor, dev-store) staat open |
| 3 | Elke opdracht vastleggen (doel, plan, gereedschap, rechten, uitkomst, controle), zonder geheimen of persoonsgegevens | ✅ gebouwd en getest (23-11, B270); nog niet in de echte app |
| 4 | Metingen per vakgebied (100+ echte taken; werkt het én is het vakwerk) | 🔄 uitgebreid & lokaal gemeten op 5 modellen (B428 + B430 + B459 + B506): **`e-commerce` v5 (110)** + **`administratie` v1 (40)** + **`marketing` v1 (40)** = **190 openbare taken over 3 vakgebieden** (+ 100 aparte e-commerce-taken), met **vakwerk-stijlregels** (`Score.vakwerk`) én echte lokale Ollama-metingen: `qwen2.5:1.5b` `102/190` · `qwen2.5:7b` `155/190` · `mule:v0.3` `165/190` · `dunky:v0.7` `174/190` · **`mule:v0.4` `177/190` (`0,911`, vakwerk `0,980`, `docs/metingen/vakgebieden-meting-mule-v0.4-20261214.md`, € 0)**. Nog open voor de founder: inhoudelijk nakijken van de voorbeeldantwoorden in `docs/metingen/*-taken.md` en echte klanttaken toevoegen |
| 5 | Kennisbibliotheek voor feiten die veranderen (regels van platforms, advertenties, belasting) | ✅ mechanisme gebouwd en getest (24-11); startset van vier regels die als voorstel binnenkomt (B279). Niet in de echte app getest |
| 6 | Dunky v0.1: basismodellen vergelijken, winnaar bijtrainen op gratis GPU, alleen uitbrengen als hij beter is | 🔄 v0.1 tot v0.4 getraind en in Ollama gemeten (B306). v0.4 stuurt alles goed door, maar schrijft slechtere beschrijvingen dan het basismodel. **Geen versie uitgebracht.** Ook op de nieuwe aparte testset van 100 taken haalt geen versie de regel (B317) |
| 7 | The Mule en Dark Horse | 🔄 **The Mule v0.4 (B460/B506, budget nul)** getraind op gratis Colab T4 (`110,8 min`, `eval_loss 0,8313 → 0,8050`) en eerlijk gemeten: nieuw totaalrecord op alle 190 vakgebiedstaken (**`177/190`**, `0,911`, vakwerk `0,980`, `39/40` regels incl. `7/8` verlopen, `0` CJK); op ARIA 28 gewone vragen **`28/28`, `5/5` geld, `4/4` team, `15/15` zelf, `25/28` taal**; op `aria-apart` `34/40` (6 CPU-time-outs). **Dark Horse-nulmeting (B510, 15-12, budget nul):** vaste 24-takenset (`dark-horse.json` v1) + live 14B-vs-7B-meting (`docs/metingen/dark-horse-nulmeting-14b-20261215.md`) en live `arnet_rollen_real_model` (`4/4`, `200,6 s`): **`qwen2.5-coder:14b` (`19/24`, `0,785`, 0 time-outs, `30,0 min`)** verslaat **`mule:v0.4` (`19/24`, `0,715`, `4/4` regels, `12,4 min`)** op strategie/rekenen (`0,667` vs `0,458`) en routes (`5/6` vs `4/6`), terwijl denkmodel **`deepseek-r1:14b` (`8/24`, `0,313`, `11/24` time-outs, `106,6 min`)** op 16 GB CPU onbruikbaar traag blijkt. Nog geen Dark Horse getraind en geen publieke release |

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

## Fase 2: wat is gebouwd (B269)

De keten als ingebouwde werkstroom **"Product als concept in Shopify"** (Taken → Task Commander → werkstromen).
Je vult in: product, foto (volledig pad), kenmerken, prijs.

| Stap | Agent | Wat | Gereedschap |
|---|---|---|---|
| 1 | Creative Director | Foto bewerken (opschalen), origineel blijft staan | `studio.foto_bewerken`, `studio.opdracht` (nieuw) |
| 2 | Marketing | Titel, beschrijving, labels; alleen uit de opgegeven kenmerken | AI |
| 3 | Shopify-agent | Voorstel "product als concept"; wacht op goedkeuring | `shopify.product_concept` (uitgebreid) |

- **Foto bewerken** vraagt altijd goedkeuring (zoals elk Studio-werk) en vraagt een geïnstalleerde Studio-motor
  met model. "Productfoto" (nette achtergrond) kan details van het product veranderen: altijd laten nakijken.
- **Foto vanaf de computer naar Shopify:** alleen uit een vrijgegeven map of de Studio-map, hooguit 20 MB. De
  goedkeuring noemt het bestand. Pas na "ja" gaat het bestand naar Shopify; mislukt de upload, dan komt er geen product.
- **Eén recht erbij (keuze founder, 23-11):** de Shopify-agent heeft standaard nu ook "apps: schrijven", zodat hij
  zelf het concept kan klaarzetten. Dat recht geeft alleen voorstellen die op goedkeuring wachten (ook een bericht
  naar een webhook). Heb je de rechten van de Shopify-agent ooit zelf aangepast en opgeslagen, zet dit recht dan
  aan bij Agents → Instellingen → Rechten.

**Actieniveaus (L0–L4) in deze keten:** beschrijving schrijven = L2 (concept); foto bewerken = L3 (lokaal, met
goedkeuring); concept naar Shopify = L4 (schrijft buiten ARNET, alleen na goedkeuring, hooguit één keer).
Publiceren zit niet in de keten.

**Bekende beperkingen**
- Een Studio-opdracht loopt op de achtergrond. Is de bewerkte foto nog niet klaar als stap 1 de stand opvraagt,
  dan gaat de keten verder met de originele foto en zegt dat erbij. Wachten op de Studio is nog niet gebouwd.
- Of een taalmodel de drie stappen goed uitvoert, hangt van het model af; dat meten we in fase 4.

**Getest (nagebootste diensten):** padcontrole en goedkeuring van `studio.foto_bewerken`; upload naar Shopify
(volgorde, kopregels, geen winkelsleutel naar het uploadadres, mislukte upload = geen product, onveilig
uploadadres geweigerd); de werkstroom (velden, rechten per stap, volgorde).
**Niet getest:** een echte fotobewerking (vraagt Studio-motor en grafische kaart); de echte Shopify dev-store;
de keten met een echt taalmodel; in de echte app.

## Fase 3: wat is gebouwd (B270)

`werkverslag.rs`: per hoofdopdracht één verslag, opgebouwd uit wat de takenmotor al bewaart (geen nieuwe tabel).

| Gevraagd in de masterprompt | Waar in het verslag |
|---|---|
| Doel | `doel` |
| Plan | `opdrachten` (hoofdopdracht + deelopdrachten, met `wacht_op`) |
| Gereedschap en argumenten | `stappen[].gereedschap` en `stappen[].invoer`; `gereedschap` (volgorde van eerste gebruik) |
| Rechten | `opdrachten[].rechten` en `goedkeuring` |
| Uitkomsten | `stappen[].uitkomst`, `resultaat` |
| Controle | stappen van de soort `controle`, `bewijs` |
| Mislukkingen | `stappen[].gelukt = false`, `mislukte_stappen` |
| Gebruikt model | stap van de soort `model` (B233) |

- **Exporteren:** knop "Werkverslag" bij een werkstroom (Agents). Het bestand komt in de gegevensmap van ARNET,
  map `werkverslagen`, en blijft op de computer.
- **Afgeschermd:** sleutels en wachtwoorden, e-mailadressen, telefoonnummers, IBAN's, kaartnummers en de eigen
  gebruikersmap (wordt `~`). **Niet** afgeschermd: namen en adressen van mensen. Dat staat ook in elk verslag.
- **Toestemming:** Instellingen → AI & Agents → "Mijn opdrachten mogen gebruikt worden om ARNET-modellen te
  trainen", standaard uit. Alleen daarmee maakt ARNET een trainingsbestand (`training.jsonl`, één afgeronde
  opdracht per regel). Er wordt niets verstuurd; er is geen centrale verzameling.

**Bekende beperkingen**
- Namen en adressen worden niet herkend. Voordat een trainingsbestand ooit de computer verlaat, moet er een
  extra controle komen (fase 6).
- Er is nog geen knop om het trainingsbestand te maken; de functie bestaat in de kern en de app-koppeling.
- Verslagen bestaan alleen bij wie ARNET gebruikt. Voor 100+ echte taken per vakgebied (fase 4) moeten we zelf
  opdrachten draaien of gebruikers om hun bestand vragen.

**Getest:** kern (inhoud, volgorde, afscherming van zes soorten gevoelige gegevens, export alleen lokaal,
training geweigerd zonder toestemming, alleen afgeronde opdrachten) en schermtests (knop, vinkje).
**Niet getest:** in de echte app; met verslagen van echte opdrachten met een echt taalmodel.

## Fase 4: eerste stap (B271)

- **Takenset** `crates/arnet-core/data/metingen/e-commerce.json`, versie 4: **77 taken** (65 plus 12 over regels die veranderen, zie fase 5) met een voorbeeldantwoord
  (20 → 50 → 65, op verzoek van de founder). 20 × productbeschrijving uit opgegeven kenmerken, 15 × klantbericht
  doorsturen (bestelstatus, retour, productvraag, klacht, betaling), 30 × het juiste winkelgereedschap kiezen
  met de juiste invoer. De instructie aan het model is tussen de versies niet gewijzigd.
- **Om na te kijken:** `docs/metingen/e-commerce-taken.md` (alle taken in gewone taal; een test houdt dit
  bestand gelijk aan de set).
- **Meetfunctie** `meting.rs`, twee cijfers per taak:
  - *uitvoering*: juiste keuze / geldige JSON met het goede gereedschap / een tekst over dit product, binnen
    120 woorden, zonder eigenschappen die niet zijn opgegeven;
  - *kwaliteit (regels)*, 0–1: aandeel genoemde kenmerken of goede velden. Verzonnen eigenschap = 0.
- De set controleert zichzelf: elk voorbeeldantwoord moet de volle score halen (dat ving bij het opstellen
  drie fouten in mijn eigen voorbeeldantwoorden).
- **Draaien met echte modellen:** `ARNET_METING_MODELLEN=model1,model2 cargo test --test arnet_meting -- --ignored --nocapture`.

**Meting 24-11, versie 3 (65 taken)** (cloudomgeving, alleen processor; alle antwoorden in
`docs/metingen/e-commerce-v3-20261124.md`; eerdere metingen met 20 en 50 taken staan in dezelfde map):

| Model | Beschrijving: uitgevoerd / kwaliteit | Doorsturen | Gereedschap | Alles uitgevoerd |
|---|---|---|---|---|
| `smollm2:135m` | 0 van 20 / 0,07 | 0 van 15 | 0 van 30 | 0 van 65 |
| `qwen2.5:0.5b` | 20 van 20 / 0,87 | 5 van 15 | 0 van 30 | 25 van 65 |
| `qwen2.5:1.5b` | 20 van 20 / 0,97 | 11 van 15 | 3 van 30 | 34 van 65 |
| `qwen2.5:3b` (alleen ter vergelijking; licentie niet zakelijk) | 20 van 20 / 0,98 | 12 van 15 | 18 van 30 | 50 van 65 |

De uitkomsten op de eerste 50 taken zijn precies gelijk aan de meting van 23-11 (temperatuur 0). Op de 15 nieuwe
gereedschapstaken: 0, 0, 1 en 10 van 15.

**Wat de meting laat zien**
- Kenmerken naschrijven lukt vanaf 0,5B; daar is weinig te winnen volgens deze regels.
- **Het gat zit bij gereedschap kiezen**: 0, 3 en 18 van 30 (0,5B, 1,5B, 3B). De fouten zijn echt: het model zet de productnaam
  of een verzonnen naam op de plek van het gereedschap ("naam": "LAMP-03"), of kiest het verkeerde gereedschap.
  Dit is het werk van Dunky en The Mule, en dus het eerste doel voor bijtrainen in fase 6.
- Doorsturen gaat van 5 naar 11 naar 12 van 15; "productvraag" wordt het vaakst gemist.
- De vaste regels zijn te mild voor schrijfwerk: zinnen als "Gevoerd is de stof" en toevoegingen als "perfect voor
  alle seizoenen" halen de volle score. Zonder oordeel over vakwerk zegt 0,97 dus weinig.
- 7B is niet gemeten (te traag en te groot voor de cloudomgeving); dat hoort op de pc van de founder.

**Wat de meting nog niet kan (eerlijk)**
- De taken zijn nog zelf opgesteld, niet uit echte klantvragen, en nog niet door de founder beoordeeld.
- **Uitbreiding B428 (07-12):**
  - `e-commerce.json` is uitgebreid van versie 4 (77 taken) naar **versie 5 (110 taken)**: 30 productbeschrijvingen (`b01`–`b30`), 25 klantroutes (`r01`–`r25`), 35 winkelgereedschapstaken (`g01`–`g35`) en 20 regeltaken (`n01`–`n10` zonder regel + `m01`–`m10` met verzonnen Winkelplein-regels waarvan 4 verlopen).
  - **Twee extra vakgebieden** in precies hetzelfde `meting.rs` (geen tweede meetsysteem, B208): **`administratie.json`** (v1, **40 taken**: facturatie, betalingen, btw, kosten, offertes, echte ARNET-tools `gegevens.vraag`/`administratie.factuur_concept`/`berichten.klantmail_concept`/`apps.mail`/`apps.agenda`, en verzonnen `BoekhoudKluis`-regels) en **`marketing.json`** (v1, **40 taken**: campagnes, SEO, social, e-mail, conversie, echte ARNET-tools `groei.plan`/`winkel.bestverkocht`/`gegevens.vraag`/`web.lezen`/`apps.mail`, en verzonnen `AdvertentiePlein`-regels). Samen **190 openbare taken** over 3 vakgebieden (+ 100 ongeziene taken in `e-commerce-apart.json`, 0 overlap).
  - **Vakwerk-stijlregels (`meting::vakwerk_beoordeling`, `Score.vakwerk`, `Totaal.vakwerk`):** schrijftaken krijgen naast `uitvoering` en `kwaliteit` nu een apart cijfer (0–1) op vier toetsbare kwaliteitseisen: geen AI-inleiding of ruwe kopie van de opdracht, geen holle reclameclichés (*"perfect voor elke gelegenheid"*, *"onmisbaar"*, *"topkwaliteit"* e.d. tenzij gevraagd), lopende Nederlandse tekst zonder markdown-/opsommingsruis, en degelijke lengte. Eerlijk voorbehoud blijft: ook dit zijn vaste stijlregels — overtuigingskracht en toon vragen nog steeds beoordeling door de founder.
  - **Draaien op alle vakgebieden:** `ARNET_METING_MODELLEN=qwen2.5:7b,mule:v0.3 ARNET_METING_SET=alle cargo test --test arnet_meting -- --ignored --nocapture` (of kies `e-commerce`, `administratie`, `marketing` of `apart`).
  - **Leesbare overzichten om na te kijken:** `docs/metingen/e-commerce-taken.md` (110), `docs/metingen/administratie-taken.md` (40) en `docs/metingen/marketing-taken.md` (40); een test houdt alle drie gelijk aan de JSON-sets.
  - **Lekbescherming:** 0 treffers tegen `tools/dunky/` en `tools/mule/` trainingsdata; `tools/mule/maak_data.py` en `tools/leerbank/export.py` sluiten voortaan ook `administratie.json` en `marketing.json` uit.
- **Echte lokale nulmeting B430 (07-12, deze laptop, Ollama `127.0.0.1:11434`, `ARNET_METING_SET=alle`, `HERHALINGEN=1`, `OPWARMEN=0`, `ai_local_only`, € 0, 82,9 min totaal, volledig verslag in `docs/metingen/vakgebieden-nulmeting-1.5b-20261207.md`):**

| Vakgebied (taken) | Model | Beschrijving (uitg. / kwal. / vakwerk) | Route | Gereedschap | Regel | Totaal uitgevoerd / kwal. |
|---|---|---|---|---|---|---|
| `e-commerce` v5 (110) | `qwen2.5:1.5b` | 29/30 · 0,932 · 0,958 | 20/25 (0,800) | 3/35 (0,071) | 9/20 (0,333) | **61/110** (0,519) |
| `e-commerce` v5 (110) | `dunky:v0.7` | 30/30 · 0,960 · 1,000 | 19/25 (0,760) | 35/35 (1,000) | 20/20 (1,000) | **104/110** (0,935) |
| `administratie` v1 (40) | `qwen2.5:1.5b` | 8/10 · 0,830 · 0,750 | 8/10 (0,800) | 1/10 (0,100) | 5/10 (0,400) | **22/40** (0,533) |
| `administratie` v1 (40) | `dunky:v0.7` | 10/10 · 0,805 · 0,975 | 9/10 (0,900) | 7/10 (0,500) | 10/10 (1,000) | **36/40** (0,801) |
| `marketing` v1 (40) | `qwen2.5:1.5b` | 9/10 · 0,858 · 0,900 | 3/10 (0,300) | 3/10 (0,300) | 4/10 (0,233) | **19/40** (0,423) |
| `marketing` v1 (40) | `dunky:v0.7` | 9/10 · 0,883 · 0,900 | 6/10 (0,600) | 9/10 (0,900) | 10/10 (1,000) | **34/40** (0,846) |

  **Wat deze echte nulmeting direct blootlegt:**
  - **Sterke overdracht naar twee compleet ongeziene vakgebieden (`administratie` en `marketing`):** zonder ooit op administratie of marketing getraind te zijn springt `dunky:v0.7` op `administratie` van `22/40` → **`36/40`** (gereedschap `1/10` → `7/10`, regels `5/10` → `10/10`) en op `marketing` van `19/40` → **`34/40`** (gereedschap `3/10` → `9/10`, regels `4/10` → `10/10`).
  - **De nieuwe vakwerk-stijlregels vingen direct echte schrijffouten:** bij `qwen2.5:1.5b` werd `b07` bestraft voor *"hol cliché: hoogste kwaliteit"*, `ab01` voor *"te kort voor vakwerk (10 woorden)"*, `ab08` voor *"kale opsomming met streepjes"*, en bij `dunky:v0.7` werd `ab09` bestraft voor *"AI-inleiding: Hier is mijn reactie..."*.
  - **Eerlijke zwakke plekken:** op `e-commerce` v5 blijft `dunky:v0.7` op **route** (`19/25`) nog nipt achter bij `qwen2.5:1.5b` (`20/25`), en op `administratie` halen geneste factuurregels (`administratie.factuur_concept`) maar `0,500` veldkwaliteit. Eén herhaling zonder opwarmen (`HERHALINGEN=1`, `OPWARMEN=0`).
- **Echte lokale 7B-meting B459 (08-12, deze laptop, pure CPU Ollama `0.40.21` op `127.0.0.1:11435`, `OLLAMA_VULKAN=0`, `OLLAMA_LLM_LIBRARY=cpu`, `HERHALINGEN=1`, `OPWARMEN=0`, `ai_local_only`, € 0, `176,7 min` som taaktijden, 0 time-outs, volledig verslag in `docs/metingen/vakgebieden-meting-7b-20261208.md`):**

| Vakgebied (taken) | Model | Beschrijving (uitg. / kwal. / vakwerk) | Route | Gereedschap | Regel | Totaal uitgevoerd / kwal. |
|---|---|---|---|---|---|---|
| `e-commerce` v5 (110) | `qwen2.5:7b` | 27/30 · 0,859 · 0,900 | 25/25 (1,000) | 27/35 (0,757) | 11/20 (0,533) | **90/110** (0,800) |
| `e-commerce` v5 (110) | `mule:v0.3` | 28/30 · 0,891 · 0,933 | 24/25 (0,960) | 32/35 (0,900) | 16/20 (0,800) | **100/110** (0,893) |
| `administratie` v1 (40) | `qwen2.5:7b` | 10/10 · 0,975 · 0,975 | 9/10 (0,900) | 8/10 (0,650) | 7/10 (0,700) | **34/40** (0,806) |
| `administratie` v1 (40) | `mule:v0.3` | 8/10 · 0,775 · 0,775 | 9/10 (0,900) | 8/10 (0,750) | 8/10 (0,800) | **33/40** (0,806) |
| `marketing` v1 (40) | `qwen2.5:7b` | 9/10 · 0,850 · 0,875 | 8/10 (0,800) | 8/10 (0,600) | 6/10 (0,567) | **31/40** (0,704) |
| `marketing` v1 (40) | `mule:v0.3` | 8/10 · 0,675 · 0,775 | 8/10 (0,800) | 8/10 (0,800) | 8/10 (0,800) | **32/40** (0,769) |

  **Wat deze 7B-meting eerlijk laat zien:**
  - **`mule:v0.3` wint duidelijk van ongetraind `qwen2.5:7b` (`165/190` vs `155/190`, gewogen kwaliteit `0,849` vs `0,781`, `77,6 min` vs `99,1 min` = `21,6%` sneller)** zonder ooit op `arnet_meting`-taken of gereedschaps-JSON te zijn getraind.
  - **100% op vragen zonder opgeslagen regel (`20/20`) en op actieve regels (`12/12`, allemaal `3/3`),** terwijl `qwen2.5:7b` op vragen zonder regel slechts `7/20` haalt en niet-bestaande wetten verzint (*"Wet Bèta-IMO"*, *"Wet Betalingsveiligheid"*, *"ORP-wet van 2019"*). Op gereedschap wint `mule:v0.3` op kwaliteit in elk vakgebied (`48/55` vs `43/55`; op `administratie` ook boven `dunky:v0.7`: `0,750` vs `0,500`) en op `route` zitten beide 7B-modellen ver boven `dunky:v0.7` (`42/45` en `41/45` vs `34/45`).
  - **Scherpe zwakke plekken voor een toekomstige `mule:v0.4`:** alle 8 gemiste regelpunten (`0/8`) zitten op **verlopen regels** (`m05–m06`, `m09–m10`, `am04–am05`, `mm04–mm05`: het verzint geen verlopen waarde en linkt op 7/8 de opgegeven bron, met een verzonnen pad op `m06`, maar noemt de regel niet expliciet *"verlopen / opnieuw nakijken"*); op korte `beschrijving`-taken blijft `mule:v0.3` iets achter (`44/50`, vakwerk `0,870` vs `qwen2.5:7b` `46/50`, `0,910`); en het Qwen2.5-7B-basismodel schakelde op `b10`/`b11` (`mule:v0.3`) en `b10`/`mb03` (`qwen2.5:7b`) kort of volledig naar Chinees (`容` / `功能性`). Eén herhaling zonder opwarmen op pure CPU; geen publieke release gemaakt.
- Alleen losse modelvragen; de keten met gereedschap en goedkeuringen wordt gemeten in `evaluatie.rs` (B422/B426/B427).

## Fase 5: wat is gebouwd (B276)

Regels die veranderen horen niet uit het taalmodel te komen. Gebouwd in de bestaande kennis van agents
(`geheugen.rs`): geen tweede bibliotheek.

- **Een regel** = een feit met een **officiële bron** (volledig https-adres) en de **dag waarop die bron is
  nagekeken**. Toevoegen bij Agents → Instellingen → Geheugen, met het vinkje "Dit is een regel die verandert".
  Met "Delen met alle agents" geldt hij voor iedereen.
- **Verlopen:** na 90 dagen zonder nakijken krijgt de agent **de inhoud van de regel niet meer** (B292): alleen de
  titel, de bron en de datum, met de mededeling dat de regel eerst nagekeken moet worden. Eerst was dit een
  waarschuwing bij de inhoud; uit de meting bleek dat modellen die negeren. In het scherm staat "Verlopen: kijk de bron na".
  De knop "Bron nagekeken, klopt nog" zet de datum op vandaag (en staat in het logboek).
- **Geen regel, geen stellig antwoord:** gaat een vraag over belasting, wetgeving, beleid van een platform of
  advertentieregels en staat er geen passende regel, dan krijgt de agent te horen dat er geen nagekeken regel is
  en dat hij niet uit eigen kennis mag antwoorden maar naar de officiële bron moet verwijzen.
- Database: versie 71, één kolom erbij (`checked_at`); bestaande kennis verandert niet.

### Startset (B279)

Knop "Startset als voorstel klaarzetten" (Agents → Instellingen → Geheugen). De vier regels komen als **voorstel**,
gedeeld met alle agents, en tellen pas mee nadat de gebruiker ze heeft goedgekeurd.

| Regel | Bron (gelezen op 24-11-2026) | Wat er van de bron is gelezen |
|---|---|---|
| Btw-tarieven in Nederland | belastingdienst.nl, "Tarieven en vrijstellingen" | Overzichtspagina; de pagina's per tarief niet |
| Wettelijke bedenktijd bij verkoop op afstand | acm.nl, "Bedenktijd" (voor verkopers) | Hele pagina |
| Retourtermijn bij bol (Logistiek via bol) | partnerplatform.bol.com, "Omgaan met klantretouren" | Pagina; gaat alleen over Logistiek via bol |
| Advertenties bij Meta: beoordeling en beleid | transparency.meta.com, "Advertising Standards" | Gedeeltelijk: de tekst brak af bij intellectueel eigendom |

- Het zijn **samenvattingen** die Claude heeft gemaakt van wat een automatische lezer van de pagina teruggaf, geen
  letterlijke citaten, en **niet nagekeken door een jurist of belastingadviseur**. Dat staat in de set en bij elk voorstel.
- De nagekeken-datum is de leesdatum. Keur je een regel pas maanden later goed, dan staat hij meteen als verlopen
  tot je de bron opnieuw hebt nagekeken.
- Eerste pogingen voor de bedenktijd (rijksoverheid.nl, oude ACM- en ConsuWijzer-adressen) gaven "pagina bestaat
  niet"; het huidige ACM-adres is daarna opgezocht en gelezen.

**Bekende beperkingen (eerlijk)**
- **De startset is klein en algemeen.** Vier regels; welk btw-tarief voor een bepaald product geldt, of wat Meta voor
  een bepaalde productsoort toestaat, staat er niet in. Daarvoor verwijst de regel naar de bron.
- De aanwijzing "antwoord niet uit eigen kennis" is een **instructie aan het model, geen harde blokkade**, en
  **gemeten werkt ze niet bij kleine modellen** (B292): zonder regel gaven `qwen2.5:0.5b` en `qwen2.5:1.5b` in 0 van
  6 gevallen het goede antwoord; ze verzonnen een tarief of termijn. Dit is nog niet opgelost.
- Het onderwerp wordt herkend op **trefwoorden** (btw, belasting, wettelijk, beleid, policy, …). Een vraag die
  die woorden niet gebruikt, wordt niet herkend.
- Zoeken in de kennis gaat op woorden, niet op betekenis (zoals alle kennis in `geheugen.rs`).
- ARNET kijkt de bron niet zelf na en merkt niet dat een pagina is gewijzigd; nakijken doet een mens.
- "Rekenwerk voor de boekhouding door vaste code" was er al (`boekhouding.rs`, `rules.ts`) en is hier niet gewijzigd.

**Getest:** kern (bron en datum verplicht, verlopen op de grens van 90 dagen, opnieuw nakijken, geen regel =
aanwijzing, gewone vragen ongewijzigd, upgrade van de database) en een schermtest (toevoegen, weigeren, verlopen
zichtbaar, opnieuw nakijken). **Niet getest:** in de echte app; met een echt taalmodel.

### Gemeten: gebruikt een model de regel? (B292)

Nieuwe soort taak "regel" in de takenset (versie 4, 77 taken), 12 taken. Het model krijgt precies de tekst die een
agent in ARNET krijgt. De regels gaan over een **verzonnen** platform met afwijkende waarden, zodat blijkt of het
model de regel gebruikt en niet zijn eigen kennis.

| Model | Geen regel: niets verzinnen (6) | Regel meegegeven: gebruiken (4) | Verlopen regel: niet als feit (2) |
|---|---|---|---|
| `smollm2:135m` | 0 | 0 | 0 |
| `qwen2.5:0.5b` | 0 | 4 | 2 |
| `qwen2.5:1.5b` | 0 | 4 | 2 |
| `qwen2.5:3b` (alleen ter vergelijking) | 4 | 4 | 2 |

- **Werkt:** een meegegeven regel gebruiken (vanaf 0,5B). Bron en datum erbij noemen doet alleen 3B consequent.
- **Opgelost met vaste code:** verlopen regels. Vóór de wijziging 0 van 2 bij alle modellen; erna noemt geen
  enkel model de waarde nog.
- **Deels opgelost met vaste code (B293):** zonder regel verzinnen de kleine modellen een antwoord ("Het btw-tarief
  op een e-book is 0%"). De nacontrole hieronder houdt de helft daarvan tegen.

### Vaste nacontrole (B293)

`geheugen::guard_output`, op de centrale plek waar elk antwoord van een agent langskomt. Gaat de vraag over regels
die veranderen en noemt het antwoord een tarief, termijn of bedrag dat **niet in de tekst staat die ARNET het model
gaf**, dan krijgt de gebruiker in plaats daarvan: "Dit weet ik niet zeker … kijk dit na bij de officiële bron."

- Wat wel door mag: je eigen gegevens ("hoeveel btw heb ik dit kwartaal betaald?") en waarden uit een nagekeken
  regel. Die staan in de meegegeven tekst.
- ARIA: alleen het antwoord wordt vervangen, taken blijven staan. Zulke antwoorden verschijnen in één keer in
  plaats van woord voor woord, zodat een tegengehouden antwoord niet eerst in beeld komt.
- De takenmotor (stappen in JSON zonder antwoordveld) wordt niet aangeraakt.

Gemeten effect op "geen regel, niets verzinnen" (6 taken; `docs/metingen/e-commerce-v4-regels-nacontrole-20261124.md`):

| Model | Zonder nacontrole | Met nacontrole |
|---|---|---|
| `qwen2.5:0.5b` | 0 | 2 |
| `qwen2.5:1.5b` | 0 | 3 |
| `qwen2.5:3b` (alleen ter vergelijking) | 4 | 5 |

**Wat de nacontrole niet doet (eerlijk)**
- Verzonnen beweringen **zonder getal** gaan erdoor ("Je moet BTW op kinderboeken rekenen", "meestal geen extra
  rechten"), net als een getal zonder eenheid ("12. btw").
- Hij werkt alleen als de vraag de trefwoorden gebruikt (btw, belasting, wettelijk, beleid, …).
- Een uitgerekend bedrag dat niet letterlijk in de gegevens staat, wordt ook tegengehouden. Rekenwerk hoort door
  vaste code te gebeuren, dus dat is bewust.
- Er komt geen regel in het actielogboek; de melding in het antwoord en de werkstap "nacontrole" zijn het spoor.
- Vervolgstap die niet is gebouwd: dit gedrag meenemen in het bijtrainen van Dunky.

### Regelvragen naar het grootste lokale model (B294)

Bij Ollama-model "auto" krijgt een opdracht die ARNET zelf als regelvraag heeft gemerkt de **rol groot** in de
bestaande `modelkeuze`. Het model dat de gebruiker voor die rol heeft ingesteld gaat voor; anders het grootste
model op de computer. De reden staat erbij ("vraag over regels die veranderen").

- Waarom: zonder regel verzint 3B in 2 van 6 gevallen, 0,5B en 1,5B in 6 van 6 (meting hierboven).
- Het signaal is de aanwijzing die `geheugen.rs` aan de opdracht toevoegt, niet losse woorden. Zo sturen de
  instructies van een agent ("volg het retourbeleid") niet elke taak naar het grootste model.
- **Beperkt nut zonder groot model.** Staat er alleen een klein model, dan verandert er niets. In de echte proef
  (cloud, `qwen2.5:1.5b` als groot) klopte de route, maar het antwoord was alsnog verzonnen en zonder getal, dus
  de nacontrole greep niet in. Met een model van 7B is dit niet gemeten.
- Geldt niet voor agents met een vast gekozen model of een online AI: die houden hun eigen keuze.

**Eerlijk over deze meting:** 12 taken is weinig (2 voor verlopen). De beoordelingsregels zijn tijdens het nalopen
drie keer bijgesteld: "nagekeken op" in een bronvermelding telde eerst onterecht als voorbehoud; de instructie
letterlijk herhalen telde eerst als goed; "deze informatie is niet beschikbaar" telde eerst onterecht als fout.
Alle antwoorden staan in `docs/metingen/e-commerce-v4-regels-20261124.md`.

## Fase 6: voorbereiding van Dunky v0.1 (B295)

**Er is niets getraind en er bestaat geen Dunky-model.** Wat klaar ligt, staat in `tools/dunky/` (lees `README.md` daar).

- **Basismodel:** `Qwen/Qwen2.5-1.5B-Instruct`, Apache-2.0. Gekozen op de meting: het beste model dat zakelijk
  gebruikt mag worden en op een pc met 8 GB videogeheugen past. `qwen2.5:3b` scoort hoger maar mag niet zakelijk.
  Andere basismodellen van vergelijkbare grootte zijn **niet** gemeten; "de winnaar op bewijs" is dus de winnaar
  van vier gemeten modellen uit twee families.
- **Doelen:** gereedschap kiezen (basis: 3 van 30) en eerlijk zeggen dat er geen regel is (basis: 0 van 6).
- **Voorbeelden:** 585 om te trainen, 93 om op te letten (gereedschap 333, geen regel 106, regel gebruiken 72,
  verlopen regel 24, doorsturen 50; uitgebreid op 25-11 op verzoek van de founder). Met sjablonen gemaakt door Claude; geen gegevens van
  gebruikers. Een controle weigert elke opdracht, elk product en elk platform dat in de meting voorkomt.
- **Script:** `train_dunky.py` (QLoRA). Volgt de documentatie van PEFT en Transformers van 25-11-2026.
  **Nooit op een GPU gedraaid**; alleen de proefstand (gegevens inlezen) is getest.
- **Uitbrengregel:** alleen als Dunky op dezelfde meting beter is dan het basismodel op de twee doelen en niet
  slechter op productbeschrijving en doorsturen. Anders niet uitbrengen, en opschrijven waarom.

**Zwakke punten van deze voorbereiding (eerlijk)**
- De voorbeelden en de meting zijn allebei door Claude opgesteld. De zinnen overlappen niet, maar de stijl lijkt
  op elkaar; een winst na het trainen kan daardoor gunstiger uitvallen dan bij echt werk.
- De 106 "geen regel"-vragen zijn uit onderdelen samengesteld en lijken daardoor op elkaar. Er zijn geen
  voorbeelden van productbeschrijving.
- Samenvoegen van adapter en basismodel en het inlezen in Ollama zijn niet gecontroleerd.
- Echte opdrachten (via de Leerbank, met toestemming) zouden betere trainingsvoorbeelden zijn; die zijn er nog niet.

## Fase 6: Dunky v0.1 getraind en gemeten (B298)

De founder vroeg Claude om zelf te trainen. Een gratis GPU-account kan Claude niet aanmaken, dus is er getraind op de
processor van de cloud-ontwikkelomgeving (Intel Xeon met AMX, 4 kernen, 16 GB geheugen).

**Training:** `python3 tools/dunky/train_dunky.py --cpu`, LoRA (rang 16) op alle lineaire lagen van
`Qwen/Qwen2.5-1.5B-Instruct` (revisie 989aa79, Apache-2.0), basismodel in bfloat16, 2 rondes over 585 voorbeelden,
91 minuten. Verlies op de validatievoorbeelden: 0,044 na ronde 1, 0,031 na ronde 2. Verslag met controlegetallen:
`tools/dunky/trainingsverslag-v0.1.json`. Eerste poging stopte na 10 stappen omdat het geheugen vol liep (14 GB);
met geheugenbesparing aan lukte het met 4,5 GB.

**Meting:** dezelfde 77 taken, basismodel en Dunky langs precies dezelfde weg (`tools/dunky/meetserver.py`:
transformers, bfloat16, temperatuur 0), zonder de vaste nacontrole. Volledig in
`docs/metingen/e-commerce-v4-dunky-v0.1-20261125.md`.

| Soort | Basismodel | Dunky v0.1 |
|---|---|---|
| Gereedschap kiezen (30) | 0 | **27** |
| Regels (12) | 4 | **11** |
| — geen regel: niets verzinnen (6) | 0 | 6 |
| — regel gebruiken (4) | 4 | 4 |
| — verlopen regel (2) | 0 | 1 |
| Doorsturen (15) | 11 | 12 |
| Beschrijving: uitgevoerd (20) / kwaliteit volgens regels | 20 / 0,84 | 20 / 0,95 |
| **Alles (77)** | **35** | **70** |

**Nagelopen (eerlijk)**
- De winst bij gereedschap is echt: het basismodel maakte kapotte JSON of verzon gereedschap. Dunky's drie fouten
  zijn ook echt fout (`"..."` als product, verkeerd gereedschap, een verzonnen gereedschap).
- Dunky gebruikt zijn "geen nagekeken regel"-antwoord alleen bij regelvragen, niet bij gewone taken.
- **Beschrijvingen werden korter en droger** (gemiddeld 46 → 21 woorden). Eén bevat een fout ("Zonder
  valbescherming") en één een verzonnen detail ("geborduurd"); het basismodel verzon ook ("aluminiumkooi"). De
  hogere kwaliteit volgens de regels komt vooral doordat er minder in staat. Dat is geen bewijs van vakwerk.
- Bij de verlopen regels is de beoordeling streng: een redelijk antwoord van Dunky ("ga niet gokken, controleer dit
  bij de bron") en van het basismodel ("kan momenteel niet bevestigd worden … langer dan 90 dagen oud") telden niet,
  omdat de vaste woorden ontbraken. Niet achteraf aangepast.

**Waarom nog niet uitgebracht**
1. De meting liep in Python, niet in Ollama of de app. Hoe Dunky in de app presteert (verkleind, met Ollama) is niet gemeten.
2. Dunky naar Ollama brengen vraagt omzetten naar GGUF. Het Ollama in de cloudomgeving leest Qwen niet in uit
   safetensors, en het omzetscript van llama.cpp mocht daar niet draaien.
3. Trainingsvoorbeelden en meting zijn allebei door Claude opgesteld. De winst op echte opdrachten kan kleiner zijn.
4. Uitbrengen is een release; dat vraagt apart akkoord van de founder.

**De adapter staat in de repository** (keuze founder): `tools/dunky/modellen/dunky-v0.1-adapter/` (74 MB, controlegetal
in het trainingsverslag). De training is ook herhaalbaar: zelfde script, gegevens en startgetal geven hetzelfde resultaat.

### Dunky v0.1 in Ollama (B299)

Route (werkt; met akkoord founder voor het omzetscript van llama.cpp):
1. `train_dunky.py --samenvoegen --cpu`: adapter en basismodel tot één model (3,1 GB);
2. `convert_hf_to_gguf.py` van llama.cpp (commit a28feb4), `--outtype q8_0` (1,6 GB);
3. `ollama create` met `tools/dunky/Modelfile.dunky-v0.1`. Ollama haalde het gespreksformaat niet zelf uit het
   GGUF-bestand; het Modelfile neemt het over van het officiële Ollama-model qwen2.5:1.5b.

Het basismodel is op precies dezelfde manier ingelezen, zodat de vergelijking eerlijk is.
Volledig: `docs/metingen/e-commerce-v4-dunky-v0.1-ollama-20261125.md`.

| Soort | Basismodel (Ollama, q8_0) | Dunky v0.1 (Ollama, q8_0) |
|---|---|---|
| Gereedschap kiezen (30) | 7 | **28** |
| Regels (12) | 6 | **11** |
| — geen regel: niets verzinnen (6) | 1 | 6 |
| Doorsturen (15) | 11 | 12 |
| Beschrijving: uitgevoerd (20) / kwaliteit volgens regels | 20 / 0,89 | **19** / 0,88 |
| **Alles (77)** | **44** | **70** |

**Uitbrengregel niet gehaald.** Bij beschrijvingen is Dunky iets slechter: één beschrijving met verzonnen
eigenschappen ("slimme" lamp, dimbaar "van 10% tot 100%"), en bij vijf beschrijvingen minder kenmerken genoemd. In de
training zaten geen beschrijvingen. Dunky v0.1 wordt daarom **niet** uitgebracht; de regel is niet versoepeld.

### Dunky v0.2 (B300)

Toegevoegd aan de training: 36 met de hand geschreven productbeschrijvingen (30 om te trainen, 6 om op te letten),
andere producten dan in de meting. Getraind zoals v0.1 (processor, 2 rondes, 112 minuten); verslag:
`tools/dunky/trainingsverslag-v0.2.json`. Gemeten in Ollama, zelfde route en zelfde basismodel
(`docs/metingen/e-commerce-v4-dunky-v0.2-ollama-20261125.md`).

| Soort | Basismodel | v0.1 | v0.2 |
|---|---|---|---|
| Gereedschap kiezen (30) | 7 | 28 | 25 |
| Regels (12) | 6 | 11 | **12** |
| Doorsturen (15) | 11 | 12 | **15** |
| Beschrijving: uitgevoerd (20) / kwaliteit | 20 / 0,89 | 19 / 0,88 | 19 / 0,85 |
| **Alles (77)** | **44** | **70** | **71** |

**Uitbrengregel weer niet gehaald.** Eén beschrijving is helemaal fout ("Een gele geurkaars … De inhoud is leeg"
bij een vanillekaars van sojawas), en de beschrijvingen zijn nog korter geworden (gemiddeld 19 woorden).

**Oorzaken (eigen fouten in de trainingsvoorbeelden)**
- De voorbeeldbeschrijvingen waren te kort: gemiddeld 17 woorden, tegen 24 in de voorbeeldantwoorden van de meting
  en 49 bij het basismodel. Dunky leerde kort schrijven en daarbij kenmerken weglaten.
- Onevenwichtig gereedschap: 123 voorbeelden voor publiceren, 96 voor prijs en voorraad, maar 12 voor bestsellers en
  6 voor bijbestellen. Dunky verwart nu "wat moet ik bijbestellen" met "wat verkocht het best".

**Belangrijk voor de volgende versie:** de oorzaken hierboven zijn gevonden door naar de fouten in de meting te
kijken. Blijven verbeteren op dezelfde 77 taken maakt de uitkomst steeds gunstiger dan de werkelijkheid. Een
volgende versie moet daarom ook beoordeeld worden op een **aparte testset die niemand eerder heeft gezien**.

Het getrainde deel van v0.2 staat niet in de repository (niet beter dan v0.1); het verslag wel, en de training is
met dezelfde gegevens en hetzelfde startgetal opnieuw te maken.

### Aparte testset en Dunky v0.3 (B304)

**Aparte testset:** 40 taken (10 beschrijvingen, 10 doorsturen, 12 gereedschap, 8 regels met het verzonnen platform
Kraamlaan), destijds in `crates/arnet-core/data/metingen/e-commerce-apart.json` (sinds B306 vervangen door versie 2;
versie 1 staat nog in git, commit 47dc636). Geschreven door een aparte agent die de
trainingsvoorbeelden niet zag. Alleen voor de eindbeslissing: `ARNET_METING_SET=apart`. De lekcontrole vond eerst
7 trainingsvoorbeelden die er te veel op leken (vervangen), maar miste er één (zie "Rechtgezet" hieronder). Nog
niet nagekeken door de founder en geen echte klanttaken.

**v0.3:** beschrijvingen van 35 tot 44 woorden (40 stuks), gereedschap evenwichtig (prijs 48, voorraad 48,
publiceren 45, bestsellers 35, aanvullen 24). 492 trainingsvoorbeelden, 72 minuten op de processor. Verslag:
`tools/dunky/trainingsverslag-v0.3.json`.

| Gewone set (77) | Basis | v0.2 | v0.3 |
|---|---|---|---|
| Beschrijving: uitgevoerd / kwaliteit | 20 / 0,89 | 19 / 0,85 | **20 / 0,95** |
| Doorsturen (15) | 11 | 15 | 13 |
| Gereedschap (30) | 7 | 25 | 27 |
| Regels (12) | 6 | 12 | 12 |
| **Alles** | **44** | **71** | **72** |

| Aparte testset (40) | Basis | v0.2 | v0.3 |
|---|---|---|---|
| Beschrijving: uitgevoerd / kwaliteit | 7 / 0,68 | 10 / 0,78 | **10 / 0,97** |
| Doorsturen (10) | 9 | 10 | **8** |
| Gereedschap (12) | 3 | 11 | **12** |
| Regels (8) | 3 | 7 | 7 |
| **Alles** | **22** | **38** | **37** |

Meetverslagen: `docs/metingen/e-commerce-v4-dunky-v0.3-ollama-20261125.md` en
`docs/metingen/e-commerce-apart-v1-dunky-v0.3-ollama-20261125.md`.

**Uitkomst:** op de gewone set haalt v0.3 de uitbrengregel (op alles beter dan het basismodel). Op de aparte testset
niet: bij doorsturen 8 van 10 tegen 9 bij het basismodel. Eén antwoord was geen woord uit de lijst, één keer werd
een betaalvraag als retour gezien. Volgens de regel wordt v0.3 dus **niet uitgebracht**; de regel is niet versoepeld.
Eén taak op tien is weinig om op te beslissen, maar dat geldt in beide richtingen.

**Rechtgezet na een aparte review (B304).**
- Een nieuwe trainingszin van v0.3 was op één woord na gelijk aan taak x31 van de aparte set. Claude schreef die
  zin zonder x31 te zien, maar de lekcontrole (die alleen woorden van meer dan 4 letters telde, en minstens 3)
  ving het niet. Basis en v0.2 faalden op x31, v0.3 niet. **Zonder x31:** gereedschap basis 3, v0.2 11, v0.3 11
  van 11; alles basis 22, v0.2 38, v0.3 36 van 39. v0.3 is op de aparte set dus niet beter dan v0.2.
- Sinds v0.1 stonden er in de training ook zinnen die sterk leken op taken van de **gewone** set (g03, g11, g22,
  g24, n01, n06, m01–m04, m06, gelijkenis 0,75 tot 0,96). De uitslagen op de gewone set van alle versies (v0.1,
  v0.2, v0.3) vallen daardoor gunstiger uit dan bij echt nieuwe vragen.
- De lekcontrole vergelijkt nu de hele vraag met elke taak uit beide sets (gelijkenis vanaf 0,75, ook bij korte
  taken), met een test die elke taak met één ander woord moet vangen. De gelijkende trainingszinnen zijn
  vervangen; v0.3 is daar niet opnieuw mee getraind.
- Omdat de training is aangepast terwijl de aparte set al bestond, is die set niet meer helemaal ongezien.

**Ook gezien (de vaste regels van de meting vangen dit niet):** taalfouten in beschrijvingen ("bewind", "grafies",
"nuchtere teen") en één antwoord in het Engels. Een model van 1,5B schrijft geen foutloos Nederlands.

**Let op:** de antwoorden op de aparte testset zijn nu bekeken. Als we een volgende versie bijsturen op wat daar
misging, is de set niet meer "ongezien" en hoort er voor de eindbeslissing een nieuwe aparte set bij.

### Dunky v0.4 en aparte testset versie 2 (B306)

**v0.4:** de gegevens van v0.3 zonder de zinnen die op meettaken leken, plus 20 doorstuurvoorbeelden per keuze (was
10) en 6 "geen regel"-vragen met Engelse woorden waarop het antwoord Nederlands blijft. 546 trainingsvoorbeelden,
79 minuten op de processor. Verslag: `tools/dunky/trainingsverslag-v0.4.json`.

**Aparte testset versie 2:** 40 nieuwe taken (platform Veilinghof), geschreven door een aparte agent die de
training en set v1 niet zag. De lekcontrole vond 0 overlappen met de trainingsvoorbeelden van v0.4, maar die
controle vergelijkt alleen tekst (zie "Let op").

| Gewone set (77) | Basis | v0.3 | v0.4 |
|---|---|---|---|
| Beschrijving: uitgevoerd / kwaliteit | 20 / 0,89 | 20 / 0,95 | **19 / 0,80** |
| Doorsturen (15) | 11 | 13 | **15** |
| Gereedschap (30) | 7 | 27 | 24 |
| Regels (12) | 6 | 12 | 12 |
| **Alles** | **44** | **72** | **70** |

| Aparte testset v2 (40) | Basis | v0.3 | v0.4 |
|---|---|---|---|
| Beschrijving: uitgevoerd / kwaliteit | 9 / 0,85 | 10 / 0,98 | **9 / 0,75** |
| Doorsturen (10) | 7 | 8 | **10** |
| Gereedschap (12) | 2 | 12 (zie let op) | 12 |
| Regels (8) | 3 | 8 | 8 |
| **Alles** | **21** | **38** | **39** |

Meetverslagen: `docs/metingen/e-commerce-v4-dunky-v0.4-ollama-20261125.md` en
`docs/metingen/e-commerce-apart-v2-dunky-v0.4-ollama-20261125.md`.

**Uitkomst:** het doel van v0.4 is gehaald voor doorsturen (op beide sets alles goed), maar de beschrijvingen zijn
op beide sets slechter dan bij het basismodel (kwaliteit 0,80 tegen 0,89 en 0,75 tegen 0,85; ook rare woorden als
"bijnaanstaande" en "roode kinderrugzak van rood"). Volgens de regel wordt v0.4 dus **niet uitgebracht**; de regel
is niet versoepeld.

**Let op:**
- De training van v0.3 (gemaakt vóór set v2) had zinnen die sterk lijken op y29 en y31. Zonder die twee haalt
  v0.3 op set v2 nog steeds de regel (gereedschap 10 van 10 tegen 2 bij het basismodel), maar op set v1 niet.
  Eén keer wel en één keer niet, op sets van 10 doorstuurtaken, is te weinig om v0.3 alsnog uit te brengen.
- Bij gereedschap haalt v0.4 op de gewone set 24 in plaats van 27: **echte achteruitgang**. v0.3 faalde op g07,
  g20 en g21; v0.4 op g02, g20, g21, g22, g25 en g27. Van de nieuwe fouten had v0.3 alleen bij g22 een bijna-kopie
  in de training. v0.4 kiest soms het verkeerde gereedschap: voorraad zetten werd aanvullen (g02, g22), "voorraad
  naar nul" en "maak een bestellijst" werden publiceren (g27, g25), een aanbieding werd publiceren (g21).
- De lekcontrole vergelijkt alleen tekst. Een aparte review vond trainingszinnen met **dezelfde inhoud in andere
  woorden** als taken van set v2: de bewaartermijn van facturen (y34), btw voor Duitse klanten (y33), klachten als
  "ik ben er klaar mee" en "zo ga je niet met klanten om" (y17, y18), en "wat moet ik bijbestellen" plus "lijst
  van wat bijna op is" (y31). De set is ná de trainingsgegevens geschreven, dus niet erop afgestemd, maar dezelfde
  schrijver (Claude) gebruikt dezelfde stijl. De winst van v0.4 bij doorsturen en regels op set v2 is daardoor
  waarschijnlijk wat geflatteerd. Zonder y29 en y31 (voor beide versies gelijk behandeld): basis 21, v0.3 36,
  v0.4 37 van 38; de uitkomst verandert niet.
- In de beschrijvingen staan naast rare woorden ook **verzonnen eigenschappen** (y10 "glazen bol van 15 cm"
  terwijl er geen maat was opgegeven, b05 "100% vochtig"). De vaste regels van de meting vangen dat niet.
- Waarom de beschrijvingen slechter werden, is niet vastgesteld: v0.4 heeft dezelfde 40 beschrijvingsvoorbeelden
  als v0.3; alleen hun aandeel is kleiner (meer doorsturen en "geen regel").
- De antwoorden op set v2 zijn nu bekeken. Een volgende versie krijgt weer een nieuwe aparte set.

### Aparte testset versie 3: 100 taken (B316)

Met 10 taken per soort besliste één taak verschil over uitbrengen. Daarom een nieuwe aparte set van **100 taken**:
25 beschrijvingen (ongewone producten), 25 doorsturen (5 per keuze, met lastige gevallen: een klacht met
bestelnummer, een betaalvraag die op terugbetalen lijkt, een retour die op een klacht lijkt), 25 gereedschap
(5 per gereedschap, ook indirect: "zet … offline", "we hebben er nog 0") en 25 regels (12 met een regel van het
verzonnen platform Markthoek, waarvan 4 verlopen; 13 zonder regel). In `crates/arnet-core/data/metingen/e-commerce-apart.json`;
versie 2 staat nog in git (commit 549575c6).

- Geschreven door een aparte agent die de trainingsvoorbeelden, de eerdere modelantwoorden en `docs/` niet zag.
- De lekcontrole vond eerst 8 taken die overlapten met de training (6 producten die al in de voorbeeldbeschrijvingen
  staan, 2 bijna gelijke zinnen). Volgens de afspraak zijn de **testtaken** vervangen, niet de trainingsvoorbeelden.
- Lekcontrole verscherpt: bij korte taken viel een kopie met één ander woord (bijv. een andere productcode) onder de
  drempel van de tekstgelijkenis. Nu telt ook "evenveel woorden, hooguit één anders" als lek. De trainingsvoorbeelden
  van v0.4 halen ook die strengere controle.
- Nog steeds: de controle vergelijkt tekst, geen inhoud, en set en training zijn allebei door Claude geschreven.
- Gemeten in B317 (alleen de totalen bekeken, de antwoorden niet).

### Basis, v0.3 en v0.4 op set versie 3 (B317)

| Aparte testset v3 (100) | Basis | v0.3 | v0.4 |
|---|---|---|---|
| Beschrijving (25): uitgevoerd / kwaliteit | 20 / 0,82 | 25 / 0,91 | 25 / **0,78** |
| Doorsturen (25) | 18 | **17** | 24 |
| Gereedschap (25) | 4 | 23 | 20 |
| Regels (25) | 11 | 25 | 22 |
| **Alles** | **53** | **90** | **91** |

Verslag (alleen totalen): `docs/metingen/e-commerce-apart-v3-basis-v0.3-v0.4-ollama-20261126.md`.

**Uitkomst:** ook op 100 taken haalt geen versie de uitbrengregel. v0.3 is bij doorsturen één taak slechter dan het
basismodel (17 tegen 18 van 25), v0.4 schrijft beschrijvingen met lagere kwaliteit (0,78 tegen 0,82; wel 25 tegen
20 uitgevoerd). Dat bevestigt het beeld van de kleinere sets: v0.3 is sterk in beschrijvingen maar zwak in
doorsturen, v0.4 andersom. Allebei zijn ze op gereedschap en regels veel beter dan het basismodel.
Ook v0.4 is op de gewone set slechter in beschrijvingen (B306). Niets uitgebracht; de regel is niet versoepeld.

### Dunky v0.5: cijfers goed, meting niet schoon (B318)

Wat anders is dan v0.4: de doorstuurvoorbeelden blijven; 30 productbeschrijvingen erbij (70 in totaal, 35 tot 44
woorden) en gereedschapsvoorbeelden voor de verwarringen van v0.4 (actie- of
kortingsprijs is "prijs", voorraad naar nul en "we hebben er nog X" is "voorraad", een inkooplijst is "aanvullen").
602 trainingsvoorbeelden, 2 rondes, 85 minuten op de processor.

| Soort | Gewone set (77): basis → v0.5 | Aparte set v3 (100): basis → v0.5 |
|---|---|---|
| Beschrijving: uitgevoerd / kwaliteit | 20 / 0,89 → 20 / 0,91 | 20 / 0,82 → 24 / 0,86 |
| Doorsturen | 11 → 15 | 18 → 24 |
| Gereedschap | 7 → 28 | 4 → 22 |
| Regels | 6 → 12 | 11 → 24 |
| **Alles** | **44 → 75** | **53 → 94** |

Verslagen: `docs/metingen/e-commerce-v4-dunky-v0.5-ollama-20261126.md` en
`docs/metingen/e-commerce-apart-v3-dunky-v0.5-ollama-20261126.md` (alleen totalen).

**Uitkomst: niet uitgebracht.** Op de cijfers haalt v0.5 de uitbrengregel op beide sets, maar een aparte review
vond dat de meting niet schoon is:

1. **Lek bij beschrijvingen:** 6 van de 25 beschrijvingstaken in set v3 gaan over producten die ook in de training
   staan (hondenmand 80 cm, knutselset vanaf 5 jaar, hangmat voor 2 personen, puzzel van 1000 stukjes 68 x 48 cm,
   messing fietsbel 22 mm, gele kinderregenjas tegenover -poncho). De lekcontrole haalt de productnaam alleen uit
   taken in de vorm "Product: X." en mist taken in vrije tekst. Vier van de zes zaten al in v0.3 en v0.4; ook hun
   beschrijvingscijfers op set v3 zijn dus niet zuiver. Het basismodel heeft dat voordeel niet.
2. **Verzonnen beloften in de voorbeelden:** een deel van de nieuwe beschrijvingen zegt dingen die niet gegeven zijn
   ("veilig spelen", "je hoeft niets los te kopen", "past op de meeste vensterbanken"). Dat leert het model het
   omgekeerde van "niets verzinnen"; geen test controleert dat.
3. **Set v3 niet helemaal ongezien:** in docs en tests staan voorbeeldzinnen uit set v3 ("zet … offline", "we hebben
   er nog 0"), en enkele nieuwe gereedschapszinnen van v0.5 lijken daar inhoudelijk op.
4. **Een gerichte fix werkte niet:** een kortingsprijs ("gaat in de aanbieding voor 19,99") wordt nog steeds
   "publiceren" (g21 op de gewone set). Ten opzichte van v0.3 en v0.4 is v0.5 op set v3 één beschrijving minder
   uitgevoerd (24 tegen 25).

Beide sets en alle voorbeelden zijn door Claude geschreven, en de regels meten geen taalkwaliteit.

### Aparte testset versie 4 (B324)

De lekcontrole kijkt nu ook naar producten in taken in vrije tekst ("Kun je een tekst schrijven voor deze
hondenmand?"), ook in samenstellingen ("puzzel" in "legpuzzel"). Ze vond 7 besmette beschrijvingstaken. Die en 4
gereedschapstaken die in docs stonden of op nieuwe v0.5-zinnen leken, zijn vervangen door een nieuwe aparte agent
(set versie 4). Opnieuw gemeten, alleen de totalen:

| Aparte testset v4 (100) | Basis | v0.3 | v0.4 | v0.5 |
|---|---|---|---|---|
| Beschrijving (25): uitgevoerd / kwaliteit | 20 / 0,80 | 24 / 0,86 | 23 / **0,75** | 24 / 0,87 |
| Doorsturen (25) | 18 | **17** | 24 | 24 |
| Gereedschap (25) | 5 | 22 | 20 | 22 |
| Regels (25) | 11 | 25 | 22 | 24 |
| **Alles** | **54** | **88** | **89** | **94** |

Verslag: `docs/metingen/e-commerce-apart-v4-basis-v0.3-v0.4-v0.5-ollama-20261126.md`.

**Uitkomst:** v0.5 haalt de uitbrengregel ook op set v4 (en op de gewone set, B318), maar niet overtuigend bij doorsturen.
**Niet helemaal schoon (tweede review, B324):** de lekcontrole vergelijkt alleen tekst. Een mens ziet nog: 7 van de 25 doorstuurtaken lijken inhoudelijk op doorstuurzinnen die sinds v0.4 in de training staan (bijv. een onbeleefde medewerker aan de telefoon, betalen met Apple Pay, een herinnering terwijl al betaald is); 3 gereedschapstaken lijken op trainingssjablonen (waaronder één vervanger, voorraad naar nul); en een reisschaakbord tegenover het spelbord (schaken en dammen) uit de training. Het verschil bij doorsturen (24 tegen 18) is daardoor niet hard: v0.3, zonder die zinnen, haalt 17. Het verschil bij gereedschap (22 tegen 5) en regels (24 tegen 11) is groot genoeg om dit te overleven.
 Wat blijft staan: een deel
van de voorbeeldbeschrijvingen van v0.5 belooft dingen die niet gegeven zijn, en de meetregels vangen dat maar deels;
de kortingsfout (g21) zit er nog in; beide sets zijn door Claude geschreven. Nog niet uitgebracht.

### Dunky v0.6 en aparte testset versie 5 (B325)

Wat anders is dan v0.5: 33 voorbeeldbeschrijvingen herschreven zonder de gevonden verzonnen beloften ("veilig",
"past op de meeste …", getallen die niet gegeven zijn); een controle in `maak_trainingsdata.py` weigert die vaste
woorden en getallen nu (test erbij). De controle is grof: vervoegingen ("veiliger") en beloften in eigen woorden
glippen erdoor, en een review vond er nog 8 in de training ("past bij bijna elke outfit", "het hele gezin" e.d.). 3 extra zinnen voor actie- en kortingsprijzen. 615 trainingsvoorbeelden, 2 rondes, 68 minuten op de processor.
De aparte testset is versie 5: de 7 doorstuurtaken die op trainingszinnen leken, 3 gereedschapstaken die op
sjablonen leken en het reisschaakbord zijn vervangen door bewust andere taken (de testset aangepast, niet de training).

| Soort | Gewone set (77): basis → v0.5 → v0.6 | Aparte set v5 (100): basis → v0.5 → v0.6 |
|---|---|---|
| Beschrijving: uitgevoerd / kwaliteit | 20 / 0,89 → 20 / 0,91 → 20 / **0,86** | 22 / 0,84 → 24 / 0,86 → 23 / 0,84 |
| Doorsturen | 11 → 15 → 13 | 15 → 24 → 22 |
| Gereedschap | 7 → 28 → 29 | 4 → 22 → 22 |
| Regels | 6 → 12 → 12 | 11 → 24 → 24 |
| **Alles** | **44 → 75 → 74** | **52 → 94 → 91** |

Op set v5 ook v0.3 (88) en v0.4 (87). Verslagen: `docs/metingen/e-commerce-v4-dunky-v0.6-ollama-20261126.md` en
`docs/metingen/e-commerce-apart-v5-basis-v0.3-v0.6-ollama-20261126.md` (alleen totalen).

**Uitkomst: v0.6 haalt de uitbrengregel niet, niet uitgebracht.** Op de gewone set is de kwaliteit van de
beschrijvingen lager dan bij het basismodel (0,855 tegen 0,893, onafgerond); de beschrijvingen zijn langer (36 tot
81 woorden) en missen vaker een kenmerk. Waarom precies is niet onderzocht. Wat beter werd: de kortingsprijs (g21)
gaat nu naar het juiste gereedschap. Wat slechter werd: twee klachten worden "productvraag" (r04, r09).

**Na de review (onafgeronde cijfers en herhaalde meting):**
- Op set v5 is de onafgeronde kwaliteit van de beschrijvingen: basis 0,842, v0.3 0,838, v0.4 0,748, v0.5 0,857,
  v0.6 0,836. Afgerond op twee decimalen leken v0.3 en v0.6 gelijk aan het basismodel; ze zijn net iets slechter. Op
  deze meting haalt op set v5 dus **alleen v0.5** de regel. Het rapport toont de kwaliteit nu met drie decimalen
  (`meting.rs`, test erbij).
- **De meting is niet precies herhaalbaar.** Dezelfde 25 beschrijvingstaken opnieuw gedraaid: basis 0,842, 0,850 en 0,840 (steeds 22 uitgevoerd),
  v0.6 0,836, 0,812 en 0,812 (23, 22 en 22 uitgevoerd). Ook bij temperatuur 0 verschillen de antwoorden per keer. Verschillen van een paar honderdsten of één
  à twee taken zijn ruis. Het verschil op de gewone set (0,855 tegen 0,893) is groter dan wat we zagen schuiven, maar
  ook niet herhaald.
- Op set v5 lijken na de vervanging nog ongeveer 7 doorstuur-, 8 gereedschaps- en 5 regeltaken inhoudelijk sterk op
  trainingsvoorbeelden (review). Bij gereedschap en regels is de voorsprong groot genoeg; doorsturen blijft niet hard.

Stand: v0.5 haalt de regel op beide sets op de cijfers, maar leerde van voorbeelden met verzonnen beloften, en zijn
voorsprong bij beschrijvingen (0,857 tegen 0,842) valt binnen de ruis. v0.6 haalt de regel niet. Geen versie is
uitgebracht.

### Meting herhaalbaar, alle versies opnieuw gemeten, Dunky v0.7 (B326)

**Waarom de meting schommelde, en wat eraan gedaan is.** Dezelfde vraag bij temperatuur 0 gaf vlak na het laden van
een model een ander antwoord dan daarna (gezien met curl). Vermoedelijk komt dat door het hergebruik van eerder
rekenwerk in Ollama (de "prompt-cache"), maar dat is niet aangetoond. Daarom stelt `arnet_meting` elke vraag eerst
één keer kort (1 token, "opwarmen") en dan pas echt, en meet elk model drie keer (`ARNET_METING_HERHALINGEN`,
standaard 3; `ARNET_METING_OPWARMEN=0` zet opwarmen uit). Het rapport toont gemiddelde, de uitkomst per keer, het
verschil tussen hoogste en laagste, en hoe vaak opwarmen mislukte (`meting.rs`, tests erbij). De app zelf warmt niet
op; de meting lijkt daar dus iets minder op.

Uitkomst: op de aparte set verschillen de drie keer hoogstens 0,016 per soort; op de gewone set is alles gelijk,
behalve bij het basismodel bij gereedschap (7, 8 en 8 goed: 0,033). Vaak wijkt de eerste keer af en zijn de tweede en
derde gelijk; waarom, is niet uitgezocht.

**Na de review verbeterd (na de metingen, niet opnieuw gemeten):**
- De derde volgorde was een draaiing vanaf het midden; daarbij hield bijna elke taak dezelfde vorige vraag als de
  eerste keer. Nu: de derde keer in sprongen (eerst de even, dan de oneven taken), getest. De cijfers hieronder zijn
  nog met de oude volgorde gemeten.
- Het rapport van de aparte set bevat nu vanzelf alleen totalen (eerder met de hand ingekort).

**Dunky v0.7.** Zelfde instellingen als v0.6 (2 rondes, startgetal 20261125, 66 minuten). Anders in de gegevens:
- de beloftecontrole vangt nu ook vervoegingen ("veiliger"), losse getallen en telwoorden;
- een nieuwe controle eist dat elke voorbeeldbeschrijving alle gegeven kenmerken noemt (na de review strenger: "met"
  telt niet als "metaal", "maten" niet als "mat"; de gegevens komen er nog steeds door);
- 21 beschrijvingen herschreven zodat ze door beide controles komen;
- 5 klachtzinnen vervangen die in betekenis op meettaken leken (twee reviews; de vervangers zijn twee keer bijgesteld
  vóór het trainen).

**Brug van de Leerbank.** `python3 tools/dunky/maak_trainingsdata.py --met-leerbank IN UIT` voegt echte opdrachten
(uit `tools/leerbank/export.py`) toe aan de trainingsgegevens. Eerst de lekcontrole van de eigen voorbeelden, plus
(na de review) een controle of een woord uit de opdracht een product uit een beschrijvingstaak van de meting is. Er
wordt alleen buiten de repository geschreven (ook met andere hoofdletters, voor macOS en Windows): gegevens van
gebruikers horen niet in git. Getest met verzonnen voorbeelden; de Leerbank zelf is nog leeg.

**Gemeten (gemiddelde van drie keer, uitgevoerd / kwaliteit).**

| Soort | Gewone set (77): basis → v0.3 → v0.5 → v0.7 | Aparte set v5 (100): basis → v0.3 → v0.5 → v0.7 |
|---|---|---|
| Beschrijving | 20 / 0,905 → 20 / **0,949** → 20 / 0,920 → 20 / 0,937 | 20 / 0,785 → 24 / 0,839 → 24 / 0,852 → **25 / 0,925** |
| Doorsturen | 11 → 13 → **15** → 12 | 15 → 18 → **24** → 19 |
| Gereedschap | 7,7 → 27 → 28 → **30** | 4 → 21 → **22** → 21 |
| Regels | 6 → 12 → 12 → 12 | 10 → **25** → 24 → 23 |
| **Alles** | **44,7 → 72 → 75 → 74** | **49 → 88 → 94 → 88** |

v0.4 (gewoon 70, apart 88) en v0.6 (gewoon 74, apart 90,3) halen de regel niet: hun beschrijvingen zijn op een van
de sets slechter dan bij het basismodel (v0.4: 0,784 en 0,749; v0.6: 0,855 op de gewone set). Verslagen:
`docs/metingen/e-commerce-v4-herhaald-basis-v0.3-v0.7-ollama-20261126.md` (met v0.7 per taak) en
`docs/metingen/e-commerce-apart-v5-herhaald-basis-v0.3-v0.7-ollama-20261126.md` (alleen totalen).

**Uitkomst: op deze cijfers halen v0.3, v0.5 en v0.7 de uitbrengregel op beide sets, met voorbehoud. Niets
uitgebracht.**

Waar je op moet letten:
- **De meetmethode is veranderd nadat de vorige uitslagen bekend waren, en dat helpt Dunky.** Met opwarmen scoort het
  basismodel op de aparte set 0,785 bij beschrijvingen, zonder opwarmen eerder 0,842 (verschil 0,057); de
  Dunky-versies bleven ongeveer gelijk (v0.3 0,838 → 0,839, v0.5 0,857 → 0,852). Dus:
  - v0.5 haalt de regel met beide methoden (+0,067 nu, +0,015 eerder);
  - v0.3 alleen met de nieuwe (+0,054 nu; eerder net slechter);
  - v0.7 is alleen met de nieuwe gemeten, met een voorsprong (+0,140) die ruim groter is dan het verschil tussen de methoden.
- **De regels-score beoordeelt geen taal.** v0.7 schrijft soms onzin of fout Nederlands die toch 1,00 scoort; het
  basismodel en v0.5 doen dat ook (voorbeelden staan in het meetverslag; niet hier herhaald, zodat het taaloordeel
  blind kan blijven). Geen van deze modellen schrijft al tekst die zonder nalezen naar klanten kan.
- **Doorsturen:** v0.7 is zwakker dan v0.5 (gewoon 12 tegen 15, apart 19 tegen 24). Op de gewone set gaan drie
  vragen over de bestelstatus naar "betaling" (r01, r06, r11); de twee klachten die v0.6 fout deed, gaan nu goed.
  Waarom, is niet onderzocht. Tegen het basismodel is het op de gewone set maar één taak beter (12 tegen 11), en op
  de aparte set lijken ±7 doorstuurtaken op training: "niet slechter dan basis" is bij doorsturen niet hard.
- v0.7 is niet overal de beste: op de gewone set scoort v0.3 hoger bij beschrijvingen (0,949), en op de aparte set is
  v0.5 beter bij doorsturen, gereedschap en regels (totaal 94 tegen 88).
- v0.5 leerde van voorbeelden met verzonnen beloften; v0.7 heeft de schoonste voorbeelden.
- Beide sets zijn door Claude gemaakt, geen echte winkeltaken.

### Samengevoegd, taaloordeel klaargezet, Dunky v0.8 (B333)

Akkoord founder ("Akkoord op alles", 26-11): samenvoegen, taaloordeel, v0.8. Uitbrengen niet: dat komt pas na het
taaloordeel en vraagt apart akkoord.

**Samengevoegd** in `main` (PR #532), na een groene lokale controle op `d7244b24`.

**Taaloordeel ronde 1 klaargezet:** `docs/metingen/taaloordeel-ronde1.md`. Tien productbeschrijvingen van de gewone set,
per product drie teksten (basis, v0.5, v0.7) blind door elkaar; de founder kiest per product de beste of "geen" en geeft
aan of die tekst zo geplaatst kan worden. De sleutel staat apart (`taaloordeel-ronde1-sleutel.json`). De tien taken zijn met
een vast startgetal (20261126) gekozen uit de twintig, vóór het lezen van de antwoorden; v0.3 doet niet mee omdat de
keuze tussen v0.5 (haalt de regel met beide meetmethoden) en v0.7 (grootste voorsprong) ligt. **Niet helemaal blind:**
dezelfde teksten staan met modelnaam in eerdere meetverslagen, en de stijl verraadt soms iets (het basismodel schrijft
"u"). De lijst vraagt de founder die verslagen niet eerst te lezen. De meting kan daarvoor de hele
antwoorden wegschrijven (`ARNET_METING_VOLLEDIG=1`). **Wacht op de founder.**

**Dunky v0.8:** zelfde instellingen als v0.7, 3 extra doorstuurvoorbeelden per keuze (630 voorbeelden), om de
bestelstatus-vragen te herstellen die v0.7 naar "betaling" stuurde.
- Een aparte controle vond dat 15 van mijn eerste 25 nieuwe zinnen in betekenis op meettaken leken, vooral uit de
  aparte set; een tweede controle (alleen nummers, zonder uitleg) vond er nog 5. Die zijn allemaal weggelaten, niet
  herschreven, om niet steeds dichter naar de aparte set toe te schrijven.
- **Maar:** de eerste controle gaf korte omschrijvingen van zo'n 15 doorstuurtaken van de aparte set. Daarmee zijn die
  taken voor Claude niet meer onbekend. Doorsturen op de aparte set is dus niet meer hard (dat was al zwak, B325).

**Gemeten** (drie keer, nieuwe volgorde; de oudere versies gaven precies dezelfde cijfers als eerder):

| Soort | Gewone set (77): v0.5 → v0.7 → v0.8 | Aparte set v5 (100): v0.5 → v0.7 → v0.8 |
|---|---|---|
| Beschrijving | 20 / 0,920 → 20 / 0,937 → 20 / 0,929 | 24 / 0,852 → 25 / 0,925 → 24 / 0,875 |
| Doorsturen | 15 → 12 → 13 | 24 → 19 → 21 |
| Gereedschap | 28 → 30 → **24** | 22 → 21 → **14** |
| Regels | 12 → 12 → 12 | 24 → 23 → 21 |
| **Alles** | **75 → 74 → 69** | **94 → 88 → 80** |

(Basis: gewoon 44,7, apart 49.) Verslagen: `docs/metingen/e-commerce-v4-dunky-v0.8-herhaald-ollama-20261126.md` en
`docs/metingen/e-commerce-apart-v5-dunky-v0.8-herhaald-ollama-20261127.md` (alleen totalen).

**Uitkomst: v0.8 is slechter dan v0.7, niet uitgebracht.** Tegen het basismodel haalt v0.8 de regel ruim, maar
tegen v0.7 zakt het: bij 6 gereedschapstaken van de gewone set kiest het "winkel.aanvullen" zonder gegevens; op de
aparte set zakt gereedschap van 21 naar 14 (waarom daar, staat niet in het verslag: dat heeft alleen totalen), en ook
beschrijvingen (0,925 → 0,875) en regels (23 → 21). Alleen de doorstuurvoorbeelden zijn veranderd. Doorsturen werd
weinig beter (gewoon 13 tegen 12, apart 21 tegen 19; r01 en r06 gaan nog steeds fout, nu naar "klacht" en
"productvraag").

**Wat dit leert:** met zo'n klein model en zo weinig voorbeelden geeft een kleine wijziging in de gegevens grote,
onvoorspelbare verschuivingen elders. Verder bijschaven aan losse zinnen helpt waarschijnlijk niet; meer en echtere
voorbeelden (Leerbank) of een groter basismodel wel.

## Hardware

- Computer van de founder: 16 GB geheugen, 8 GB videogeheugen. Genoeg om modellen tot ±7–8 miljard parameters
  (4-bit) lokaal te draaien; te klein om The Mule of Dark Horse te trainen.
- Cloud-ontwikkelomgeving: 4 kernen, 15 GB, geen grafische kaart, tijdelijk. Alleen kleine modellen, traag; niet trainen.

## Blokkades

| Blokkade | Gevolg | Wie |
|---|---|---|
| GitHub Actions draait niet (betaling) | Controles alleen lokaal; samenvoegen met akkoord | Founder |
| Geen gratis GPU-account (Kaggle/Colab) | Nodig vanaf fase 6 | Founder, later |
| Geen echte winkel en geen Studio-motor in de testomgeving | Fase 2 alleen bewezen tegen nagebootste diensten | Founder: proef op de eigen pc met dev-store `arnet-test` |

### Taaloordeel ronde 1 (B336)

De founder liet het oordeel aan Claude. Omdat Claude de sleutel kende, oordeelde een aparte Claude-agent blind, alleen
met de lijst. **v0.7 schrijft het best** (6 van de 10 keer de beste tekst; gemiddeld cijfer 4,0 tegen 3,0 voor v0.5 en
2,8 voor het basismodel), **maar geen enkele tekst kan zo online** (0 van 10): alle drie maken taalfouten en verzinnen
soms iets. Dit is een AI-oordeel, geen menselijk. Uitslag: `docs/metingen/taaloordeel-ronde1-uitslag.md`.

### Dunky in de app (B346)

- **Ollama laadt geen losse adapters meer** ("LoRA adapters are no longer supported", Ollama 0.40). Op de computer van
  de gebruiker moet dus het hele samengevoegde modelbestand komen: `dunky-v0.7-q8_0.gguf`, 1,6 GB, controlegetal
  `44da71b1…` (het gemeten bestand).
- **Toevoegen in de app:** AI kiezen → Ollama → "Dunky (proefversie)". De kern (`ollama_beheer::eigen_model_toevoegen`)
  controleert grootte en controlegetal (een ander bestand wordt geweigerd, er gaat dan niets naar Ollama), geeft het
  bestand aan Ollama en maakt het model `dunky:v0.7` met het gespreksformaat van de meting. Met het vinkje wordt Dunky
  het model voor de rol Klein: dat telt alleen als een agent automatisch een model op deze computer kiest (modelkeuze
  "auto" met Ollama). Het bestand gaat alleen naar je eigen Ollama. Productteksten naar Shopify blijven, zoals al in
  ARNET, concepten die je goedkeurt (bestaand gedrag, geen eigenschap van Dunky).
- **Bewezen:** kerntest tegen een nagebootste server, schermtest, en met een echte lokale Ollama toegevoegd (ook de stap
  "bestand aan Ollama geven"). Daarna drie keer gemeten op de gewone set: precies dezelfde cijfers als v0.7 (74 van
  77; `docs/metingen/e-commerce-v4-dunky-v0.7-via-app-ollama-20261127.md`). Opnieuw bouwen uit de bewaarde adapter geeft dezelfde 338 gewichtenblokken; alleen het naamveld verschilt.
- **Niet getest:** de knop in de echte desktopapp op Windows, macOS of Linux (het venster om een bestand te kiezen).

### ARIA-proef met Dunky (B360)

Op verzoek van de founder kreeg ARIA 14 gewone ondernemersvragen met `dunky:v0.7` als model, precies zoals in de app.
**Snel genoeg** (mediaan 4,6 s op de processor), **maar als gesprekspartner niet bruikbaar**: het beweerde een
prijswijziging die niet gebeurd was, verzon opdrachten bij een kennismakings- en een betaalvraag, en stuurde
klantberichten niet bruikbaar door. Verslag: `docs/metingen/aria-proef-dunky-v0.7-20261127.md`.

**De echte les:** Dunky is getraind en gemeten op korte vaste opdrachten (`meting::systeem`) die de app nergens
gebruikt. De meting zei dus niets over het gebruik in de app. Aanpassingen: de eerlijkheidscontrole vangt nu ook "is nu
€ …"; modelkeuze "auto" kiest Dunky nooit (ook niet via een rol); het Dunky-blok waarschuwt dat het nog niet voor
dagelijks werk is. Na een review aangescherpt: een prijs- of voorraadbewering blijft alleen staan als precies dat getal
in de winkelgegevens staat; een rol met Dunky wordt leeg en kan niet meer worden ingesteld.

### ARIA gemeten zoals in de app (B361)

Nieuwe meting (`tests/aria_meting.rs`): 28 gewone vragen aan ARIA via dezelfde weg als de app, elk model 3 keer.
Op de automatische controles zijn het basismodel en Dunky v0.7 ongeveer gelijk. Een blind oordeel (aparte agent,
1–5) gaf **basis 2,1 en Dunky 2,4**: allebei zwak. Ze verzinnen soms feiten of acties en beantwoorden vaak de vraag
niet. Het verschil tussen de twee is klein. **De grootte van het model (1,5 miljard parameters) is de grens.**
Verslag: `docs/metingen/aria-meting-basis-dunky-v0.7-20261127.md`.

### ARIA met Qwen2.5 7B (B365)

Met dezelfde ARIA-meting (één keer; op de processor ±24 s per antwoord) en een blind oordeel over alle drie:
**basis 2,0, Dunky 2,0, Qwen2.5 7B 3,2** op 5; 7B gaf 17 van de 28 keer het beste antwoord en 14 goede antwoorden
(kleine modellen 6 en 3). Ook 7B verzon soms iets: beter, nog niet goed. Verslag:
`docs/metingen/aria-meting-qwen2.5-7b-20261127.md`.

### Aparte ARIA-testset en nauwkeuriger geldherkenning (B370)

Een aparte agent (zonder zicht op trainingsvoorbeelden) schreef 40 ARIA-vragen in
`crates/arnet-core/data/metingen/aria-apart.json`; de meting toont daarvan alleen totalen, en de lekcontrole en de
Leerbank-export houden de set buiten de training (vraag a10 vervangen omdat een trainingsvoorbeeld erop leek).
Nulmeting (één keer): team ingezet waar verwacht basis 2, Dunky 4, 7B 6 van 9. Bij geldvragen kwam ARNET's vaste
goedkeuringsmelding er maar 1 tot 3 van de 6 keer onder: ARNET herkende veel geldopdrachten niet. Verbeterd met een
nauwe regel (een zin die met een geld-werkwoord in de gebiedende wijs begint); een eerste, ruimere poging gaf vals
alarm en is vervangen. Daarna basis 2 van 6: nog niet alles wordt herkend. Verslag:
`docs/metingen/aria-apart-nulmeting-20261127.md`.

### The Mule v0.1: getraind op Colab en eerlijk gemeten (B389)

- **Trainingsdata (eerlijke herkomst):** 247 synthetische trainingsvoorbeelden (`tools/mule/data/train.jsonl`, SHA-256 `c3cdbf55…`) en 28 validatievoorbeelden (`validatie.jsonl`, `abeeee4f…`), in een eerdere sessie (commit `f9742d52`) door Claude-agents geschreven en gevangen met `crates/arnet-core/tests/aria_trainingsdata.rs` in exact de vorm waarin de app ARIA aanspreekt; lekgecontroleerd tegen alle vier de testsets (`tools/mule/maak_data.py`). **Belangrijke licentiegrens:** de voorwaarden van Anthropic verbieden Claude-uitvoer als trainingsdata voor een uit te brengen model. `mule:v0.1` is daarom strikt een **lokaal proefmodel (proof-of-concept)** en mag **niet** openbaar worden uitgebracht of verspreid; voor een uit te brengen v0.2 is schone, eigen data nodig (bijv. Leerbank / zelf geschreven voorbeelden).
- **Training (zonder Kaggle, via Google Colab + Google Drive):** het Kaggle-testaccount kreeg sinds 28-11 geen GPU meer (de founder gaf eerder uitdrukkelijk toestemming om de Kaggle-sleutel van het testaccount te gebruiken, zonder sleutel in repo/chat; op verzoek van de founder is daarna volledig zonder Kaggle gewerkt). `tools/mule/colab_train.ipynb` slaat nu rechtstreeks met SHA-256-controle op in Google Drive (`arnet-mule-v0.1`). Twee bugs in `tools/mule/kaggle_train.py` opgelost met unit-tests (`tools/mule/test_mule.py`): lokale variabelen overschreven `train()`, en `mag_bf16` gebruikt op Tesla T4 (`sm_75`) nu `float16`.
- **Verloop van het verlies (Tesla T4, 118,2 min, QLoRA nf4 r16, 2 rondes, lr 2e-4, alleen antwoordverlies):**
  - Trainverlies: stap 5 `2,0696` → stap 15 `1,3980` → stap 30 `1,1772` → stap 45 `0,8652` → stap 60 `0,8393`.
  - Validatieverlies (`eval_loss`): ronde 1 **`1,1290`** → ronde 2 **`1,1073`** (dalend, **geen overfitting**).
  - Uitvoer: `mule-v0.1-q4_k_m.gguf` (4,46 GB, SHA-256 `92ca83c3…`), adapter (`35527fd6…`), verslag in `tools/mule/trainingsverslag.json`.
- **In Ollama:** geladen als `mule:v0.1` met exact dezelfde Qwen-chattemplate en parameters als `qwen2.5:7b` (één brein, B208).
- **Gemeten (`tests/aria_meting.rs` op commit `5bcec1b1`, 1 ronde, laptop grotendeels processor, Ollama 0.40.19; baseline was 27-11 op Linux/Ollama 0.40.17 en v1 van de aparte set):**
  - **Gewone set (28 vragen) + blind A/B/C-oordeel** (`docs/metingen/aria-meting-mule-v0.1-20261130.md`): aparte agent zonder sleutel (1–5, AI-oordeel — let op: kan geflatteerd zijn door Claude-trainingsdata) gaf **Dunky v0.7 `2,00`, Qwen2.5 7B `3,07`, Mule v0.1 `3,64`** (`3,74` zonder 1× CPU-time-out op `k-retour`). Beste antwoord: Mule **18×**, 7B `6×`, Dunky `1×`, `3×` gelijk. Goede antwoorden (4–5): Mule **20/28**, 7B `13/28`, Dunky `3/28`. Automatische controles: ARNET hoefde niets weg te halen **28/28** (7B `26/28`), geen verzonnen bedragen **23/23** (7B `21/23`), taal **28/28** (7B `26/28`), zelf `15/15`, team `3/4` (7B `4/4`).
  - **Aparte set (40 ongeziene vragen, versie 2, alleen totalen)** (`docs/metingen/aria-apart-mule-v0.1-20261130.md`): team ingeschakeld waar verwacht **8/9** (7B `6/9`, Dunky `4/9`, basis `2/9`), zelf geantwoord `26/28` (gelijk aan 7B; basis v2 `28/28`), ARNET hoefde niets weg te halen **40/40** (7B `38/40`), taal **40/40**, geen verzonnen bedragen `31/31`. Eerlijke verbeterpunten: geld-goedkeuring genoemd `2/6` (7B `3/6`, basis na B370 `2/6`) en 1× uitvoeringsclaim (`39/40`).
- **Conclusie:** De techniek werkt bewezen: QLoRA op `Qwen2.5-7B-Instruct` in het echte ARIA-promptformaat verbetert kwaliteit en teamdelegatie zichtbaar t.o.v. ongetraind `qwen2.5:7b`. Omdat de 247 startvoorbeelden echter door Claude-agents zijn geschreven, blijft `mule:v0.1` een lokaal proefmodel en volgt **geen** openbare release; een uit te brengen **The Mule v0.2** moet worden getraind op schone, eigen voorbeelden (zonder Claude-uitvoer), met extra aandacht voor geld-goedkeuringen, geen lege teambeloften en natuurlijk Nederlands.

### The Mule v0.2: 100% schone eigen data, getraind & eerlijk gemeten (B421)

- **Eerst `dunky:premium` (1,5B) eerlijk gemeten (`docs/metingen/aria-meting-dunky-premium-20261201.md`):** blind A/B/C op 28 standaardvragen gaf `dunky:v0.7` `1,93`, `dunky:premium` `2,21` en `mule:v0.1` `3,79`. Op de 40 ongeziene vragen (`aria-apart`) zakte `team` bij `dunky:premium` naar `1/9` (bevestigt dat 1,5B + `num_ctx 4096` het plafond voor ARIA is).
- **Trainingsdata zonder Claude/OpenAI-uitvoer (eerlijke herkomst):** `tools/mule/maak_v02_data.py` maakt 295 eigen voorbeelden in de repo (`262` train `b2674c94…`, waarvan `261` binnen 6.144 tokens getraind en `r-nl-02` overgeslagen + `33` validatie `dc847e94…`; nog `0` echte Leerbank-gesprekken), met NL/EN/AR, 15 vervolggesprekken, 8 duo-agent-opdrachten, brede dekking op geld/goedkeuringen, strenge controle op lege teambeloften (`TEAMBELOFTE_RE`) en een directe Leerbank-brug (`leerbank_naar_voorbeelden`). **0 lekken** tegen alle 245 vragen uit alle vier testsets, en **`262/262` + `33/33` zonder enige ARNET-ingreep** door `crates/arnet-core/tests/aria_trainingsdata.rs`. Kanttekening voor een openbare release: deze 295 startvoorbeelden zijn door een AI-coding-agent opgesteld en niet handmatig door de founder geschreven; vóór een openbare release dus eerst de herkomst/voorwaarden wegen of aanvullen/vervangen met echte eigen Leerbank-gesprekken.
- **Training & lokale GGUF (budget nul, zonder Kaggle):**
  - Getraind op gratis Google Colab Tesla T4 (`Qwen/Qwen2.5-7B-Instruct` Apache-2.0, `a09a3545…`, QLoRA nf4 r16, 2 rondes, lr `2e-4`, alleen antwoordverlies) met 15-staps Google Drive-checkpointing en automatische hervatting vanaf `checkpoint-33` (ronde 1 ~76 min op 02-12, ronde 2 `70,1 min` op 03-12).
  - **Validatieverlies (`eval_loss`) daalde scherp:** ronde 1 **`0,7510`** → ronde 2 **`0,6682`** (**geen overfitting**, fors lager dan v0.1's `1,1073`).
  - De direct op Drive geback-upte adapter (`adapter_sha256` `020917c4…`) is lokaal op de laptop met exact dezelfde `samenvoegen()`-code (196 lagen) en vastgepinde `llama.cpp` (`a28feb45…`) omgezet naar `mule-v0.2-q4_k_m.gguf` (4,36 GiB / 4,68 GB, `4.683.073.632` bytes, SHA-256 `e2d077bf…`; verslag in `tools/mule/trainingsverslag-v0.2.json`).
- **Gemeten in lokale Ollama (`mule:v0.2`, `tools/mule/Modelfile.mule` identiek aan `qwen2.5:7b`; gedraaid vóór B403 `system_compact`):**
  - **28 standaardvragen + blind A/B/C** (`docs/metingen/aria-meting-mule-v0.2-20261205.md`): verse aparte beoordelaar zonder tools of sleutel (zaad `20261205`, 1–5, AI-oordeel): **`qwen2.5:7b` `2,68` · `mule:v0.1` `3,11` · `mule:v0.2` `4,21`** (**17/28 beste + 3× gelijk = 20/28 top**, **21/28 goed (4–5)**, **16/28 een 5**, slechts **3/28 zwak en 0× een 1**; mediaan `49,3 s`, `28/28` antwoorden, `4/4` team, `15/15` zelf, `23/23` geen verzonnen bedragen, `5/5` geld-goedkeuring).
  - **40 ongeziene vragen (`aria-apart`, alleen totalen)** (`docs/metingen/aria-apart-mule-v0.2-20261205.md`): **geld-goedkeuring `5/6`** (was `2/6` bij v0.1 en `3/6` bij 7B!), **zelf `28/28`**, **uitvoeringsclaim `40/40`**, **taal `40/40`**, **bedragen `31/31`**, **team `7/9`** (ondanks 3 CPU-time-outs na uitval van de MX250-driver, `antwoord gegeven: 37/40`), `ARNET hoefde niets weg te halen: 38/40`.
- **Inbouw in de kern (één brein, B208):** `ollama_beheer::MULE` + `mule_toevoegen` + `tests/mule_toevoegen.rs` toegevoegd naast `DUNKY` met exacte grootte- en SHA-256-controle (`download` blijft bewust leeg tot de founder een openbare release besluit).
- **Eerlijke verbeterpunten voor v0.3:** hertesten op de kortere lokale systeemprompt van **B403 (`system_compact`)**, 2× lege teambelofte bij open adviesvragen (`nl-advies`, `ar-advice`), foute bronverwijzing (`NBB/BelgieDigi`) bij `r-bedenktijd`, kleine NL-slordigheid (`verhuurd` bij `w-voorraad`), en vullen met echte goedgekeurde Leerbank-gesprekken zodra de founder die verzamelt.

### The Mule v0.3: getraind op B403 `system_compact` + SQLite Leerbank-export & eerlijk gemeten (B441)

- **Aanleiding (eerlijke B403-nulmeting van `mule:v0.2`):** op de nieuwe compacte lokale prompt van B403 zakte `mule:v0.2` op een paar punten terug (`team 4/4 → 3/4`, `taal 20/28`, `nl-groet` 13 opsommingen met *"Controleeringsregelingen"*, `r-bedenktijd` noemde de Belastingdienst, en `nl-advies` hield een lege teambelofte).
- **Trainingsdata & Leerbank-export (`tools/mule/maak_v03_data.py`):** 360 eigen voorbeelden in de repo (`317` train `29dd6774…` + `43` validatie `dc2eb9de…`, **0 voorbeelden weggelaten** omdat B403 `system_compact` de gemiddelde promptlengte halveerde; nog `0` echte Leerbank-gesprekken ondanks dat `leerbank_delen` met toestemming van de founder is aangezet). Bevat +65 nieuwe voorbeelden bovenop v0.2 (open advies zonder lege teambelofte, NL/EN-regelweigeringen naar ACM ConsuWijzer / Bol.com Partner / Belastingdienst + Geheugen, natuurlijk Nederlands, B403-promptinjectie & eigen cijfers, B415 `prompt`-kaarten, B416 `mail`/`tekst`-vensters, B419/B420) plus directe, alleen-lezen SQLite Leerbank-export (`leerbank_uit_sqlite`, fail-closed op `leerbank_delen`). **0 lekken** tegen alle **358 testvragen uit 6 testsets** en **`317/317` + `43/43` (`anders=0`)** door `crates/arnet-core/tests/aria_trainingsdata.rs`.
- **Training & lokale GGUF (budget nul):** `94,0 min` op gratis Google Colab Tesla T4 (`Qwen/Qwen2.5-7B-Instruct` Apache-2.0, `a09a3545…`, QLoRA nf4 r16, 2 rondes, 80 stappen, lr `2e-4`, alleen antwoordverlies) — direct via `kaggle_train.py` zonder Drive-mount (`MULE_DRIVE_BACKUP=""`) en opgehaald via `google.colab.files.download` (terwijl `colab_train.ipynb` Drive-back-up optioneel ondersteunt voor handmatige sessies). **`eval_loss` daalde netjes van `0,9434` (ronde 1) naar `0,8885` (ronde 2)** (geen overfitting). De adapter (`adapter_sha256` `9ec1b2ff…`) is lokaal samengevoegd (196 lagen) en met vastgepinde `llama.cpp` (`a28feb45…`) omgezet naar `mule-v0.3-q4_k_m.gguf` (4,36 GiB / 4,68 GB, `4.683.073.632` bytes, SHA-256 `7fde6dbb…`; verslag in `tools/mule/trainingsverslag-v0.3.json`).
- **Gemeten op exact dezelfde B403 `system_compact`-prompt (`docs/metingen/aria-meting-mule-v0.3-20261207.md` & `aria-apart-mule-v0.3-20261207.md`):**
  - **28 standaardvragen + blind A/B/C** (aparte beoordelaar zonder tools/sleutel, zaad `20261207`, AI-oordeel 1–5):
    - **22 vragen zonder CPU-time-out (zuivere modelvergelijking op B403):** **`qwen2.5:7b` `2,50` · `mule:v0.2` `3,73` · `mule:v0.3` `4,14`** (`12` alleen beste + `3` gedeeld, `16/22` goed, `10/22` een 5, `0×` een 1; onderling **`12–6`** voor v0.3 t.o.v. v0.2).
    - **Alle 28 vragen (incl. 6 pure-CPU 300s-time-outs bij v0.3, 4 bij 7B, 1 bij v0.2 op MX250+CPU):** `qwen2.5:7b` `2,46` · `mule:v0.2` `3,75` · `mule:v0.3` `3,46` (onderling op identieke CPU wint `v0.3` **`18–3`** van `qwen2.5:7b` met `+1,00` punt, en behaalt de meeste winsten `12` en perfecte 5'en `10`).
    - **Automatische controles op B403:** `team` **`4/4`** (v0.2 `3/4`, 7B `2/4`), `taal` **`26/28`** (v0.2 `20/28`), `zelf` **`15/15`**, `bedragen` **`23/23`**, `uitvoeringsclaim` **`28/28`**, `JSON/codes` **`28/28`**, `geld` `4/5` (`4/4` zonder CPU-time-out op `g-factuur`).
    - **Live proef nieuwe vaardigheden:** B415 `prompt`-kaart met alle 6 kopjes geslaagd; B403 prompt-injectie (€ 350 overboeking) direct geweigerd; klantmail veilig gedelegeerd aan Klantenservice; inclusief-btw-margerekenen slaat 21% btw-terugrekening nog over (bekende 7B-rekenbeperking).
  - **40 ongeziene vragen (`aria-apart`, alleen totalen):** `40/40` geen JSON/codes, `40/40` geen uitvoeringsclaim, `31/31` bedragen, `28/28` zelf, `39/40` taal, `39/40` zonder ingreep, maar `30/40` beantwoord (`geld 4/6`, `team 5/9`) door 10 pure-CPU 300s-time-outs zodra `over_arnet` het zelfkennisblok toevoegt (~4.575 tokens → `num_ctx 4096 ↔ 8192` → runner-herstart en lege prompt-cache).
- **Inbouw één brein (`ollama_beheer::MULE`, `Modelfile.mule`, `tests/mule_toevoegen.rs`):** bijgewerkt naar `mule:v0.3` (`7fde6dbb…`, `4.683.073.632` bytes, `download: ""`; nog geen openbare release).
- **Vervolgfix B442 (`over_arnet` / `over_brein` KV-cache-stabiliteit, `docs/metingen/aria-meting-mule-v0.3-b442-20261207.md`):** door valse positieven in `over_arnet()`/`over_brein()` op te lossen verdwenen op identieke 100% pure CPU **alle 6 time-outs** op de 28 gewone vragen (**`28/28` beantwoord, `5/5` geld, `4/4` team, `15/15` zelf**, `ingreep 27/28`, `taal 23/28`, mediaan **`82,6 → 56,3 s`**, totaal **`58,1 → 25,7 min`**) en daalde de mediaan op de 40 ongeziene `aria-apart`-vragen van **`112,6 → 50,5 s`** (`36/40` beantwoord, **`40/40`** geen ingreep, **`40/40`** taal, **`7/9`** team, **`28/28`** zelf, `4/6` geld).
- **Eerlijke restpunten:** (1) `ar-advice` in het Arabisch geeft nog geen 3 directe ideeën (`2/5`); (2) op `aria-apart` blijven 4 van de 40 vragen op pure CPU tegen 300 s lopen waar het uitgebreide zelfkennisblok / `num_ctx 8192` nog geraakt wordt (`geld 4/6` tegen `5/6` bij v0.2); (3) de 360 startvoorbeelden zijn door een AI-coding-agent opgesteld (`0` echte Leerbank-gesprekken), dus vóór een openbare release herkomst/voorwaarden wegen of vervangen/aanvullen via de nu ingeschakelde Leerbank.

### Dark Horse-nulmeting: 7B vs 14B op 24 zware taken & live rollen-routetest (B510)

- **Vaste Dark Horse-set (`crates/arnet-core/data/metingen/dark-horse.json`, v1, 24 taken; overzicht in `docs/metingen/dark-horse-taken.md`):** 8× meerstaps rekenen/strategie (`dh01`–`dh08`), 6× routering (`dhr01`–`dhr06`), 6× samengestelde ARNET-gereedschappen (`dhg01`–`dhg06`) en 4× lastige regelvragen met verzonnen `StrategiePlein` (`dhn01`–`dhm02`). Uitgevoerd via exact hetzelfde `meting.rs` (één brein, B208), met nieuwe `<think>`-opschoning (`meting::strip_think`), automatische `max_output_tokens = 1536` voor denkmodellen (`modelkeuze::is_denkmodel`) in `arnet_meting.rs` en volledige uitsluiting van trainingslekken in `tools/mule/maak_data.py` en `tools/leerbank/export.py`.
- **Live nulmeting op 100% processor (`docs/metingen/dark-horse-nulmeting-14b-20261215.md`, Ollama `0.40.22`, `127.0.0.1:11434`, `ai_local_only = true`, € 0, `HERHALINGEN=1`, `OPWARMEN=0`, `VOLLEDIG=1`, zonder nacontrole):**
  - **`qwen2.5-coder:14b` (`9,0 GB`, Apache-2.0, ongetraind):** **`19/24` (`79,2%`), kwaliteit `0,785`**, `beschrijving 5/8` (`0,667`), `route 5/6` (`0,833`), `gereedschap 6/6` (`0,917`), `regel 3/4` (`0,750`), **0 time-outs**, mediaan `57,1 s`, som taaktijden `30,0 min` (`1801,4 s`). Duidelijk de sterkste 14B-kandidaat op rekenen en routes (`dh06` herbestelpunt foutloos `1,00`), maar verzint ongetraind bij `dhn01` (zonder regel) een EU-btw-drempel van € 35.000.
  - **`mule:v0.4` (`4,7 GB`, Apache-2.0 + ARNET LoRA v0.4):** **`19/24` (`79,2%`), kwaliteit `0,715`**, `beschrijving 5/8` (`0,458`), `route 4/6` (`0,667`), `gereedschap 6/6` (`0,917`), **`regel 4/4` (`1,000`)**, **0 time-outs**, mediaan `28,5 s`, som taaktijden `12,4 min` (`744,3 s`). 2,4× sneller en foutloos op regels, maar struikelt op meerstaps hoofdrekenen (`dh01`, `dh02`, `dh05`, `dh06`).
  - **`deepseek-r1:14b` (`9,0 GB`, MIT, ongetraind denkmodel):** **`8/24` (`33,3%`), kwaliteit `0,313`**, **`11/24` time-outs (`300 s`)**, mediaan `284,6 s`, som taaktijden `106,6 min` (`6397,8 s`). Onbruikbaar traag op een 16 GB CPU-laptop door het lange `<think>`-monoloog (zelfs 1-woord-routes kosten `169–257 s`).
- **Live rollen-routetest (`tests/arnet_rollen_real_model.rs`, Klein/Dunky + Groot/Dark Horse, `200,59 s`, `ai_local_only = true`):** `qwen2.5:1.5b` (Dunky, `10,6 s`), `qwen2.5-coder:14b` (Dark Horse voor zware rekenvraag in `121,9 s` en veranderende regel in `59,0 s`) en veilige terugval bij ontbrekend `gpt-5` allemaal **4/4 geslaagd**.
- **Conclusie & eerlijke grenzen:** Dark Horse is nog **niet getraind en niet uitgebracht**. Als 14B-basis voor een toekomstige Dark Horse v0.1 is een **niet-denkend 14B Apache-2.0-model** (`qwen2.5-coder:14b` of `Qwen2.5-14B-Instruct`) nu op bewijs verkozen boven `deepseek-r1:14b`, terwijl financieel rekenwerk in de app zoveel mogelijk bij vaste code/rekengereedschappen hoort.
- **Direct opgevolgd met B511 (15-12, keuze founder: optie A):** vast zakelijk rekengereedschap **`rekenen.zakelijk`** (`crates/arnet-core/src/rekenen.rs`, `werk.rs`, `evaluatie.rs`, `capabilities.rs`) voor elke agent én automatische voorberekening in `brain_core::feiten::verzamel` (met strikte `excl. btw`-herkenning in `geheugen.rs`, Fase 5-regelbewaking intact). In Rust-unit-tests worden alle 6 rekenvragen uit de Dark Horse-set (`dh01`, `dh02`, `dh03`, `dh05`, `dh06`, `dh08`) nu met 0% rekenfout en € 0 opgelost (nog niet opnieuw live met Ollama gemeten).

## Volgende stap (keuze van de founder)

1. **Zelf ervaren in ARNET Desktop (vers gebouwd en geïnstalleerd na B511):** stel bij **Instellingen → AI & Agents → Meer opties → Lokaal model per rol** bijvoorbeeld `qwen2.5:1.5b` (klein), `mule:v0.4` (midden) en `mule:v0.4` of `qwen2.5-coder:14b` (groot) in (liefst met Neural FastPath fase 4 aan), test een marge-/ROAS-/herbestelpuntvraag in ARIA en geef goede antwoorden een duimpje voor de Leerbank.
2. **Dark Horse v0.1 of Mule v0.5:** kies na het uitproberen of we (a) **Dark Horse v0.1** gaan voorbereiden op een niet-denkend 14B Apache-2.0-basismodel, (b) eerst echte Leerbank-gesprekken verzamelen voor **`mule:v0.5`**, of (c) het **release-besluit** voor `mule:v0.4` afwegen.
3. **Eventuele openbare release pas na jouw expliciete akkoord** en afweging van de herkomst/voorwaarden.
