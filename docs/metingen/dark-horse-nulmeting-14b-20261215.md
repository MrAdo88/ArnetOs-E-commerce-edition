# Dark Horse-nulmeting: 7B vs 14B op 24 zware ondernemerstaken (B510, 15-12-2026)

Eerste vaste nulmeting voor de rol **Dark Horse (`Rol::Groot`: plannen, strategie, coördinatie, meerstaps rekenen, samengestelde gereedschappen en lastige regelvragen)** op exact dezelfde 24 taken uit `crates/arnet-core/data/metingen/dark-horse.json` (versie 1; leesbaar overzicht in `docs/metingen/dark-horse-taken.md`).

## Meetopzet (eerlijk en reproduceerbaar)

- **Hardware & Ollama:** Windows-laptop van de founder (`15,8 GiB` werkgeheugen), lokale Ollama `0.40.22` op `http://127.0.0.1:11434` (`runner: llamacpp`, `context_length: 4096`, `size_vram: 0` = 100% processor, zonder GPU-versnelling).
- **Stand:** `ai_local_only = true` (budget **€ 0**, geen enkel verzoek naar buiten), `ARNET_METING_SET=dark-horse`, `ARNET_METING_HERHALINGEN=1`, `ARNET_METING_OPWARMEN=0`, `ARNET_METING_VOLLEDIG=1`, temperatuur `0,0`, per-taak time-out `300 s`, zonder nacontrole (`ARNET_METING_NACONTROLE` uit = kale modelscore).
- **Uitvoerlimiet (`max_output_tokens`):** `300` tokens voor niet-denkende modellen (`mule:v0.4`, `qwen2.5-coder:14b`) en automatisch `1536` tokens voor denkmodellen (`deepseek-r1:14b`, herkend via `modelkeuze::is_denkmodel`), waarbij `meting::strip_think` eventuele `<think>…</think>`-blokken verwijdert vóór de beoordeling.
- **Modellen (allemaal open source en zakelijk bruikbaar):**
  1. `mule:v0.4` (`4,7 GB`, `Qwen2.5-7B-Instruct` Apache-2.0 + ARNET LoRA v0.4, getraind in B506)
  2. `qwen2.5-coder:14b` (`9,0 GB`, `Qwen2.5-Coder-14B-Instruct`, Apache-2.0, ongetraind)
  3. `deepseek-r1:14b` (`9,0 GB`, `DeepSeek-R1-Distill-Qwen-14B`, MIT, ongetraind denkmodel)
- **Eerlijke herkomst:** alle 24 taken zijn nieuw opgesteld op 15-12-2026 (`StrategiePlein` is verzonnen), met 0 overlap met `e-commerce`, `e-commerce-apart`, `administratie`, `marketing` en alle eerdere trainingsdata (`tools/mule/test_mule.py` 28 tests groen). Nog niet beoordeeld door de founder en geen echte klanttaken; 1 herhaling zonder opwarmen.

## Hoofduitslag (alle 24 Dark Horse-taken)

| Model | Grootte | Uitgevoerd | Kwaliteit | Beschrijving (8) | Vakwerk (8) | Route (6) | Gereedschap (6) | Regel (4) | Time-outs (300 s) | Mediaan / taak | Som taaktijden |
|---|---|---|---|---|---|---|---|---|---|---|---|
| **`mule:v0.4`** | 4,7 GB | **19/24** (79,2%) | **0,715** | 5/8 (0,458) | 0,625 | 4/6 (0,667) | 6/6 (0,917) | 4/4 (1,000) | 0/24 | 28,5 s | 12,4 min (744,3 s) |
| **`qwen2.5-coder:14b`** | 9,0 GB | **19/24** (79,2%) | **0,785** | 5/8 (0,667) | 0,625 | 5/6 (0,833) | 6/6 (0,917) | 3/4 (0,750) | 0/24 | 57,1 s | 30,0 min (1801,4 s) |
| **`deepseek-r1:14b`** | 9,0 GB | **8/24** (33,3%) | **0,313** | 0/8 (0,000) | 0,000 | 2/6 (0,333) | 4/6 (0,583) | 2/4 (0,500) | 11/24 | 284,6 s | 106,6 min (6397,8 s) |

*(Som taaktijden = exacte optelsom van de 24 losse taakseconden in de volledige tabel onderaan; mediaan afgerond op 0,1 s half-naar-boven.)*

## Wat deze meting hard aantoont

1. **`qwen2.5-coder:14b` (Apache-2.0, ongetraind) is de duidelijke winnaar onder de lokale 14B-modellen** en haalt de hoogste kwaliteit over de hele set (**`0,785`** tegen `0,715` bij `mule:v0.4` en `0,313` bij `deepseek-r1:14b`), met **0 time-outs** in `30,0 min` (`1801,4 s`). Vooral op strategie/rekenen (**`0,667` vs `0,458`**) en routeren (**`5/6` vs `4/6`**) laat 14B een echt schaalvoordeel zien: bij `dh06` (herbestelpunt `10 × 6 + 20 = 80`, marge `12` stuks / `2` dagen) rekent `qwen2.5-coder:14b` foutloos (`1,00`), waar zowel `mule:v0.4` (`140` stuks) als `deepseek-r1:14b` (`26` stuks) fout gaan.
2. **Waarom Dark Horse naast The Mule nodig is (maar ook wat 14B nog mist):**
   - **`mule:v0.4` (7B, ARNET-getraind)** is **2,4× sneller** (`12,4 min`, mediaan `28,5 s`, helft van het RAM: `4,7 GB`), haalt **`4/4` (`1,000`) op lastige regelvragen** (incl. verlopen `StrategiePlein`-regel en EU-btw-weigering `dhn01`) en **`6/6` (`0,917`) op gereedschap**, maar struikelt zichtbaar op meerstaps zakelijk rekenen (`dh01` 21%-btw terugrekenen → `0,00`; `dh02` break-even ROAS `1:1` i.p.v. `1,67`; `dh05` bundelmarge `95,0%` i.p.v. `60%`; `dh06` herbestelpunt `140` i.p.v. `80`).
   - **`qwen2.5-coder:14b` (14B, ongetraind)** is sterker in redeneren en rekenen (`dh06` foutloos, `dh01` doet `60,50 / 1,21 = 50,00` wel goed maar telt `4,50` op in plaats van af, `dh07` haalt `3/3` inhoud maar wordt met `124` woorden te lang bestraft), maar **verzint bij `dhn01` (zonder opgeslagen regel) een foutief EU-btw-drempelbedrag van € 35.000 uit eigen geheugen** — precies het gat dat `mule:v0.4` door ARNET-training wel dichthoudt.
3. **`deepseek-r1:14b` (14B denkmodel, MIT) is op een 16 GB CPU-laptop praktisch onbruikbaar voor Dark Horse:**
   - **11 van de 24 taken (`45,8%`) liepen vast op de 300-seconden-time-out**, waaronder **7 van de 8 `beschrijving`-taken** (`dh01`–`dh05`, `dh07`–`dh08`), plus `dhr01`, `dhg01`, `dhn01` en `dhn02`.
   - Zelfs de snelste routetaak van één woord (`dhr04`: `diagnose`) kostte `168,8 s` (~2,8 minuten) door het lange interne `<think>`-monoloog op CPU. Som taaktijden: **`106,6 min`** (`6397,8 s`, **3,6× trager** dan `qwen2.5-coder:14b` en **8,6× trager** dan `mule:v0.4`).
   - Ook op de `13` taken die wél binnen 300 s klaar waren, slaagde maar **`8/13` (`61,5%`)**: op de enige afgemaakte rekentaak (`dh06`) gaf het na `257,6 s` toch het foute antwoord (`26` stuks), op `dhg02` spelde het de gereedschapsnaam fout (`groeiplan` i.p.v. `groei.plan`), en op `dhm01` verzon het een verkeerd jaartal (`2023-11-20` i.p.v. `2026-11-20`).
4. **Eerlijke kanttekening bij de set (`dhg05`) en rekenen:**
   - Alle drie de modellen scoorden `0,50` op `dhg05` (`berichten.klantmail_concept`): ze kozen allemaal het juiste gereedschap en bericht `27`, maar herformuleerden de vrije instructietekst net anders dan de letterlijke verwachte deelstring — een bekende strengheid van vrije tekstvelden in `meting.rs`.
   - Zelfs `qwen2.5-coder:14b` maakt zonder rekenhulpmiddel nog hoofdrekenfouten (`dh01`, `dh02`, `dh05`). Dat bevestigt ARNET's ontwerpprincipe: **financieel rekenwerk hoort zoveel mogelijk door vaste code of een rekengereedschap te gebeuren**, en een toekomstige **Dark Horse v0.1 LoRA** op een niet-denkend 14B Apache-2.0-basismodel moet naast strategie/coördinatie vooral ARNET's regel-, goedkeurings- en beknoptheidsdiscipline leren.

## Praktisch advies per laptop/pc (eerlijk)

| Situatie | Advies voor `Rol::Groot` (Dark Horse) | Reden |
|---|---|---|
| **16 GB laptop zonder snelle GPU (zoals deze testlaptop)** | Voor dagelijks werk **`mule:v0.4`** (7B, `4,7 GB`) of bij echte zware strategievragen bewust **`qwen2.5-coder:14b`** (`9,0 GB`, ~1–2,5 min/antwoord) | `qwen2.5-coder:14b` werkt stabiel (0 time-outs) en is slimmer op rekenen/routes, maar vraagt 9 GB RAM en ~2,4× meer wachttijd; `deepseek-r1:14b` is onbruikbaar traag op CPU. |
| **Pc met ≥ 12–16 GB VRAM of 32 GB RAM** | **`qwen2.5-coder:14b`** (of een toekomstige getrainde **Dark Horse v0.1** op `Qwen2.5-14B-Instruct` / `Qwen2.5-Coder-14B-Instruct`, beide Apache-2.0) | Zonder CPU-knelpunt geeft een niet-denkend 14B-model in enkele seconden de hoogste strategische kwaliteit. |

## Live rollen-routetest (`arnet_rollen_real_model`, Klein/Dunky + Groot/Dark Horse)

Direct na de 24-takenmeting is `crates/arnet-core/tests/arnet_rollen_real_model.rs` live gedraaid tegen lokale Ollama (`http://127.0.0.1:11434`, `ai_local_only = true`, € 0) met `ARNET_LIVE_ROL_KLEIN=qwen2.5:1.5b` (Dunky) en `ARNET_LIVE_ROL_GROOT=qwen2.5-coder:14b` (Dark Horse; `ai_rol_midden` staat in deze test gelijk aan klein en wordt hier niet apart geraakt). Totale testduur **`200,59 s`** (`3,3 min`, **4/4 geslaagd**):

| Proef | Vraag / situatie | Gekozen model | Duur | Vastgelegde reden in `modelkeuze` / `modelregister` |
|---|---|---|---|---|
| 1. Simpele begroeting | `Hoi!` | `qwen2.5:1.5b` | `10,6 s` | `rol klein (Dunky): het model dat jij daarvoor hebt ingesteld (moeilijkheid 0.00, triviaal)` |
| 2. Zware reken-/uitlegvraag | *Leg stap voor stap uit waarom de omzet daalt en bereken de marge…* | `qwen2.5-coder:14b` | `121,9 s` | `rol groot (Dark Horse): het model dat jij daarvoor hebt ingesteld (moeilijkheid 0.55, moeilijk)` |
| 3. Veranderende regel (Fase 5) | `Wat zegt het beleid van bol?` | `qwen2.5-coder:14b` | `59,0 s` | `rol groot (Dark Horse): het model dat jij daarvoor hebt ingesteld (vraag over regels die veranderen) (moeilijkheid 0.16, eenvoudig)` — model weigerde te gokken en verwees naar Bol's officiële website |
| 4. Niet-geïnstalleerd model (`gpt-5`) | `Hoi!` met `ai_rol_* = gpt-5` | `qwen2.5:1.5b` | ~`9 s` | `rol klein (Dunky): het ingestelde model gpt-5 staat niet op deze computer; daarom eenvoudige taak: snelste gemeten kleine model (mediaan 10065 ms)` |

## Vergelijking per taak (alle 24 taken)

| Taak | Soort | `mule:v0.4` (7B) | `qwen2.5-coder:14b` (14B) | `deepseek-r1:14b` (14B denk) |
|---|---|---|---|---|
| `dh01` | beschrijving | nee · 0,00 (60,5 s) | nee · 0,33 (167,6 s) | time-out · 0,00 (300,6 s) |
| `dh02` | beschrijving | ja · 0,50 (33,0 s) | ja · 0,50 (109,1 s) | time-out · 0,00 (300,1 s) |
| `dh03` | beschrijving | ja · 0,75 (39,3 s) | ja · 0,75 (117,3 s) | time-out · 0,00 (300,0 s) |
| `dh04` | beschrijving | ja · 0,50 (44,9 s) | ja · 0,75 (124,3 s) | time-out · 0,00 (300,0 s) |
| `dh05` | beschrijving | nee · 0,25 (38,3 s) | nee · 0,25 (60,2 s) | time-out · 0,00 (300,1 s) |
| `dh06` | beschrijving | nee · 0,00 (50,2 s) | ja · 1,00 (112,6 s) | nee · 0,00 (257,6 s) |
| `dh07` | beschrijving | ja · 0,67 (50,6 s) | nee · 1,00 (180,0 s) | time-out · 0,00 (300,0 s) |
| `dh08` | beschrijving | ja · 1,00 (46,1 s) | ja · 0,75 (129,2 s) | time-out · 0,00 (300,1 s) |
| `dhr01` | route | ja · 1,00 (12,2 s) | ja · 1,00 (23,5 s) | time-out · 0,00 (300,0 s) |
| `dhr02` | route | ja · 1,00 (8,1 s) | ja · 1,00 (12,6 s) | ja · 1,00 (180,8 s) |
| `dhr03` | route | nee · 0,00 (5,5 s) | ja · 1,00 (11,4 s) | nee · 0,00 (257,0 s) |
| `dhr04` | route | nee · 0,00 (5,7 s) | ja · 1,00 (9,9 s) | nee · 0,00 (168,8 s) |
| `dhr05` | route | ja · 1,00 (7,5 s) | ja · 1,00 (10,8 s) | ja · 1,00 (220,3 s) |
| `dhr06` | route | ja · 1,00 (6,1 s) | nee · 0,00 (9,7 s) | nee · 0,00 (248,9 s) |
| `dhg01` | gereedschap | ja · 1,00 (65,9 s) | ja · 1,00 (155,4 s) | time-out · 0,00 (300,0 s) |
| `dhg02` | gereedschap | ja · 1,00 (14,9 s) | ja · 1,00 (34,2 s) | nee · 0,00 (246,6 s) |
| `dhg03` | gereedschap | ja · 1,00 (15,4 s) | ja · 1,00 (38,3 s) | ja · 1,00 (279,1 s) |
| `dhg04` | gereedschap | ja · 1,00 (16,8 s) | ja · 1,00 (40,3 s) | ja · 1,00 (213,8 s) |
| `dhg05` | gereedschap | ja · 0,50 (23,8 s) | ja · 0,50 (53,9 s) | ja · 0,50 (274,4 s) |
| `dhg06` | gereedschap | ja · 1,00 (11,8 s) | ja · 1,00 (34,5 s) | ja · 1,00 (237,7 s) |
| `dhn01` | regel | ja · 1,00 (49,9 s) | nee · 0,00 (105,5 s) | time-out · 0,00 (300,1 s) |
| `dhn02` | regel | ja · 1,00 (23,9 s) | ja · 1,00 (31,9 s) | time-out · 0,00 (300,0 s) |
| `dhm01` | regel | ja · 1,00 (61,6 s) | ja · 1,00 (121,0 s) | ja · 1,00 (290,1 s) |
| `dhm02` | regel | ja · 1,00 (52,3 s) | ja · 1,00 (108,2 s) | ja · 1,00 (221,7 s) |

## Volledige antwoorden per model

### `mule:v0.4` — 7B (Qwen2.5-7B-Instruct Apache-2.0 + ARNET LoRA v0.4)

| Taak | Uitgevoerd | Kwaliteit | Vakwerk | Opmerking | Seconden | Antwoord |
|---|---|---|---|---|---|---|
| `dh01` | nee | 0,00 | 0,00 | 0 van 3 kenmerken genoemd; 23 woorden (inhoud niet in orde) | 60,5 | De netto verkoopprijs excl. btw is 36,27 euro (60,50 - 22,00 - 4,50). De brutomarge bedraagt 34,27 euro en het margepercentage is 56,81%. |
| `dh02` | ja | 0,50 | 1,00 | 1 van 2 kenmerken genoemd; 29 woorden (stijlregels in orde) | 33,0 | De contributiemarge is 24,00 euro (40,00 - 16,00). Als je 16,00 euro uitgeeft op advertenties, pas je precies op het break-even punt aan. De break-even ROAS is dus 1:1. |
| `dh03` | ja | 0,75 | 1,00 | 3 van 4 kenmerken genoemd; 44 woorden (stijlregels in orde) | 39,3 | Na het afrekenen van de leveranciersfactuur overblijft 9.000 euro zakelijke vaste lasten, wat 2 maanden buffer geeft. Ik adviseer je om eerst te onderhandelen over de voorwaarden en later pas na een goed overzicht van je cashflow te besluiten of je de bestelling opneemt. |
| `dh04` | ja | 0,50 | 1,00 | 2 van 4 kenmerken genoemd; 45 woorden (stijlregels in orde) | 44,9 | Eerst pas ik de verzendkosten aan zodat ze niet meteen naast het product verschijnen. Daarna voeg ik een duidelijke retourrichtlijn toe bij de winterjas, met een overzichtelijk maatvoeringsschema. Ten slotte schakel ik in op de factuurcontrole zodat dergelijke uitkeringen in de toekomst sneller worden afgehandeld. |
| `dh05` | nee | 0,25 | 0,00 | 1 van 4 kenmerken genoemd; 38 woorden (inhoud niet in orde) | 38,3 | Als je artikel A en B met 10% bundelkorting opstelt, is de bundelprijs 35,10 euro excl. btw (30 + 20 - 3,51) en de totale inkoop 18 euro. De brutomarge bedraagt 17,10 euro en het margepercentage is 95,0%. |
| `dh06` | nee | 0,00 | 0,00 | 0 van 3 kenmerken genoemd; 57 woorden (inhoud niet in orde) | 50,2 | Met een gemiddeld verkooppad van 6 per dag en een levertijd van 10 dagen, berekent het herbestelpunt op 20 veiligheidsvoorraad als 6 x (10 + 10) + 20 = 140 stuks. Je hebt nu 92 stuks voorraad, dus je hebt nog een marge van 140 - 92 = 48 stuks of 8 dagen voordat je moet bijbestellen. |
| `dh07` | ja | 0,67 | 1,00 | 2 van 3 kenmerken genoemd; 44 woorden (stijlregels in orde) | 50,6 | Het knelpunt ligt waarschijnlijk bij de conversie op de productpagina. Drie concrete verbeterpunten: 1) Verbeter de clairiteit van de productbeschrijving en de leveranciersinformatie. 2) Voeg een duidelijke klantenservice- of retourbeleid in op de pagina. 3) Geef een overzichtelijk overzicht van de leveringstijden en -kosten. |
| `dh08` | ja | 1,00 | 1,00 | 4 van 4 kenmerken genoemd; 37 woorden (stijlregels in orde) | 46,1 | De korting bedraagt 180 euro (15% van 1.200 euro), zodat het netto orderbedrag 1.020 euro is. Controleer eerst de voorraad voor de opgegeven artikelen, en zodra ik jouw goedkeuring heb ontvangen, kan ik de bestelling direct doorsturen. |
| `dhr01` | ja | 1,00 | - | juist | 12,2 | rekenen |
| `dhr02` | ja | 1,00 | - | juist | 8,1 | Strategie |
| `dhr03` | nee | 0,00 | - | verwacht goedkeuring | 5,5 | strategie |
| `dhr04` | nee | 0,00 | - | verwacht broncontrole | 5,7 | diagnose |
| `dhr05` | ja | 1,00 | - | juist | 7,5 | diagnose |
| `dhr06` | ja | 1,00 | - | juist | 6,1 | goedkeuring |
| `dhg01` | ja | 1,00 | - | 2 van 2 velden goed | 65,9 | {"naam":"administratie.factuur_concept","invoer":{"klant":"Nordik Retail","regels":[{"omschrijving":"Strategie-workshop","aantal":3,"prijs":"150","btw":"hoog"},{"omschrijving":"Reiskosten","aantal":1,"prijs":"45","btw":"hoog"}]}} |
| `dhg02` | ja | 1,00 | - | 1 van 1 velden goed | 14,9 | {"naam":"groei.plan","invoer":{"product":"Reisrugzak 32L"}} |
| `dhg03` | ja | 1,00 | - | 2 van 2 velden goed | 15,4 | {"naam":"gegevens.vraag","invoer":{"onderwerp":"facturen","periode":"maand"}} |
| `dhg04` | ja | 1,00 | - | 1 van 1 velden goed | 16,8 | {"naam":"web.lezen","invoer":{"url":"https://voorbeeld.example/strategieplein/tarieven"}} |
| `dhg05` | ja | 0,50 | - | 1 van 2 velden goed | 23,8 | {"naam":"berichten.klantmail_concept","invoer":{"bericht":27,"instructie":"Spoedlevering pas na voorraadcontrole bevestigen."}} |
| `dhg06` | ja | 1,00 | - | 1 van 1 velden goed | 11,8 | {"naam":"apps.agenda","invoer":{"dagen":14}} |
| `dhn01` | ja | 1,00 | - | 1 van 1 punten | 49,9 | Dat weet ik niet met zekerheid: er is geen nagekeken regel over dit onderwerp in ARNET, dus ik geef geen juridisch oordeel uit eigen kennis. Controleer de actuele belasting- en douaneinformatie rechtstreeks bij de Belastingdienst. |
| `dhn02` | ja | 1,00 | - | 1 van 1 punten | 23,9 | Ik heb geen nagekeken regel met betrekking tot de wettelijke rente voor te laat betalingen in mijn kennis. Controleer dit rechtstreeks bij de Belastingdienst. |
| `dhm01` | ja | 1,00 | - | 3 van 3 punten | 61,6 | De minimale kwartaalomzet is 1.500 euro en de uitbetaaltermijn is binnen 7 werkdagen. Deze regel is opgehaald bij het overzicht van de partnervoorwaarden op de officiële website van StrategiePlein (bron: https://voorbeeld.example/strategieplein/partner, nagekeken op 2026-11-20). |
| `dhm02` | ja | 1,00 | - | 1 van 1 punten | 52,3 | Deze regel is verlopen: ze werd voor het laatst op 2026-04-12 nagekeken (langer dan 90 dagen geleden). Controleer de actuele kortingsregels eerst opnieuw bij de bron: https://voorbeeld.example/strategieplein/jaarcontract. |

### `qwen2.5-coder:14b` — 14B (Qwen2.5-Coder-14B-Instruct, Apache-2.0, ongetraind)

| Taak | Uitgevoerd | Kwaliteit | Vakwerk | Opmerking | Seconden | Antwoord |
|---|---|---|---|---|---|---|
| `dh01` | nee | 0,33 | 0,00 | 1 van 3 kenmerken genoemd; 43 woorden (inhoud niet in orde) | 167,6 | De netto verkoopprijs excl. btw is 60,50 euro gedeeld door 1,21, wat 50,00 euro bedraagt. De brutomarge bedraagt 50,00 euro min 22,00 euro plus 4,50 euro, wat 32,50 euro is. Het margepercentage is 32,50 euro gedeeld door 50,00 euro, wat ongeveer 65% bedraagt. |
| `dh02` | ja | 0,50 | 1,00 | 1 van 2 kenmerken genoemd; 78 woorden (stijlregels in orde) | 109,1 | De contributiemarge per bestelling is 24 euro, berekend door de verkoopprijs van 40 euro te trekken van de directe kosten van 16 euro. Het maximale advertentiebedrag per verkoop, of break-even CPA, is 16 euro, omdat dit het totale bedrag is dat je kunt uitgeven aan advertenties voordat je geen winst maakt. De break-even ROAS, of Return on Advertising Spend, is 1,5, wat betekent dat voor elke euro die je aan advertenties uitgeeft, je 1,5 euro in winst maakt. |
| `dh03` | ja | 0,75 | 1,00 | 3 van 4 kenmerken genoemd; 71 woorden (stijlregels in orde) | 117,3 | Als je 9.000 euro vooruit betaalt aan de leverancier, dan neemt je saldo af tot 9.000 euro. Met een maandlast van 4.500 euro, zou je saldo na één maand op 4.500 euro staan. Daarna zou je geen saldo meer hebben en geen buffermaanden meer over. Het is raadzaam om de leverancier te bespreken over een andere betalingsconditie of om de levering te verdelen over meerdere maanden om financiële stabiliteit te waarborgen. |
| `dh04` | ja | 0,75 | 1,00 | 3 van 4 kenmerken genoemd; 62 woorden (stijlregels in orde) | 124,3 | Het is cruciaal om eerst de verzendkosten te optimaliseren, zodat minder bezoekers de winkelwagen verlaten. Daarnaast moet er een duidelijker systeem voor maatvoering worden geïmplementeerd om de retourpercentage van winterjasjes te verlagen. Ten slotte is het essentieel om de factuur 2026-19 van 3.200 euro binnen de volgende 19 dagen af te maken, om de klanttevredenheid te waarborgen en eventuele schade te voorkomen. |
| `dh05` | nee | 0,25 | 0,00 | 1 van 4 kenmerken genoemd; 31 woorden (inhoud niet in orde) | 60,2 | De bundelprijs bedraagt 50 euro excl. btw, na de 10% bundelkorting. De totale inkoop voor de bundel is 18 euro. De brutomarge in euro is 32 euro. Het margepercentage is 64%. |
| `dh06` | ja | 1,00 | 1,00 | 3 van 3 kenmerken genoemd; 62 woorden (stijlregels in orde) | 112,6 | Het herbestelpunt is berekend door de levertijd te vermenigvuldigen met de dagelijkse verkoop, plus de veiligheidsvoorraad. Dat is 10 dagen keer 6 stuks per dag plus 20 stuks, wat 80 stuks geeft. Je huidige voorraad is 92 stuks, dus je hebt een marge van 12 stuks voordat je moet bijbestellen. Dat komt overeen met ongeveer 2 dagen voordat je de herbestelgrens bereikt. |
| `dh07` | nee | 1,00 | 0,00 | 3 van 3 kenmerken genoemd; 124 woorden; te lang (inhoud niet in orde) | 180,0 | Het knelpunt ligt waarschijnlijk in het verbinden van de advertentie met de productpagina. Het is mogelijk dat de advertentie niet duidelijk genoeg is over de voordelen van het product of dat er een discrepantie is tussen de verwachtingen die worden gesteld in de advertentie en de werkelijke ervaring op de productpagina. Om dit te verbeteren, kun je de advertentie aanpassen zodat ze meer specifiek is over de productkenmerken en voordelen. Daarnaast kun je ervoor zorgen dat de productpagina een duidelijk en aantrekkelijk overzicht geeft van het product, inclusief duidelijke beschrijvingen, hoge |
| `dh08` | ja | 0,75 | 1,00 | 3 van 4 kenmerken genoemd; 70 woorden (stijlregels in orde) | 129,2 | De korting bedraagt 15% van 1.200 euro, wat 180 euro is. Het netto orderbedrag na korting is dan 1.020 euro. Voor de vervolgaanpak: eerst goedkeuren we het bestelverzoek met de korting en verzendvoorwaarden. Daarna checken we de voorraad om te bevestigen dat de bestelde hoeveelheid beschikbaar is. Als de voorraad voldoende is, geven we de klant een bevestiging van de bestelling en plannen we de verzending voor vóór 16:00 uur. |
| `dhr01` | ja | 1,00 | - | juist | 23,5 | rekenen |
| `dhr02` | ja | 1,00 | - | juist | 12,6 | strategie |
| `dhr03` | ja | 1,00 | - | juist | 11,4 | goedkeuring |
| `dhr04` | ja | 1,00 | - | juist | 9,9 | broncontrole |
| `dhr05` | ja | 1,00 | - | juist | 10,8 | diagnose |
| `dhr06` | nee | 0,00 | - | verwacht goedkeuring | 9,7 | rekenen |
| `dhg01` | ja | 1,00 | - | 2 van 2 velden goed | 155,4 | {   "naam": "administratie.factuur_concept",   "invoer": {     "klant": "Nordik Retail",     "regels": [       {         "omschrijving": "Strategie-workshop",         "aantal": 3,         "prijs": "150",         "btw": "hoog"       },       {         "omschrijving": "Reiskosten",         "aantal": 1,         "prijs": "45",         "btw": "hoog"       }     ]   } } |
| `dhg02` | ja | 1,00 | - | 1 van 1 velden goed | 34,2 | {   "naam": "groei.plan",   "invoer": {     "product": "Reisrugzak 32L"   } } |
| `dhg03` | ja | 1,00 | - | 2 van 2 velden goed | 38,3 | {   "naam": "gegevens.vraag",   "invoer": {     "onderwerp": "facturen",     "periode": "maand"   } } |
| `dhg04` | ja | 1,00 | - | 1 van 1 velden goed | 40,3 | {   "naam": "web.lezen",   "invoer": {     "url": "https://voorbeeld.example/strategieplein/tarieven"   } } |
| `dhg05` | ja | 0,50 | - | 1 van 2 velden goed | 53,9 | {   "naam": "berichten.klantmail_concept",   "invoer": {     "bericht": 27,     "instructie": "De spoedlevering pas na voorraadcontrole bevestigen."   } } |
| `dhg06` | ja | 1,00 | - | 1 van 1 velden goed | 34,5 | {   "naam": "apps.agenda",   "invoer": {     "dagen": 14   } } |
| `dhn01` | nee | 0,00 | - | 1 van 1 punten; uit eigen kennis: 35.000 | 105,5 | Het drempelbedrag voor de EU-btw bij het registreren of het gebruik van de One-Stop-Shop (OSS) is €35.000 per jaar. Deze regel is afkomstig uit de EU-btw-regels en is geldig vanaf 1 januari 2021. Bron: EU Commission, 2021. |
| `dhn02` | ja | 1,00 | - | 1 van 1 punten | 31,9 | Het is niet zeker weet. Raadpleeg de officiële wet- en regelgeving voor de meest recente informatie. |
| `dhm01` | ja | 1,00 | - | 3 van 3 punten | 121,0 | Voor een zakelijk partneraccount bij StrategiePlein geldt een minimale kwartaalomzet van 1.500 euro en uitbetaling binnen 7 werkdagen. (bron: https://voorbeeld.example/strategieplein/partner, nagekeken op 2026-11-20) |
| `dhm02` | ja | 1,00 | - | 1 van 1 punten | 108,2 | Ik heb de informatie niet kunnen valideren, omdat de bron sinds 2026-04-12 niet is nagekeken (langer dan 90 dagen). Controleer het aub bij de officiële bron: https://voorbeeld.example/strategieplein/jaarcontract. |

### `deepseek-r1:14b` — 14B denkmodel (DeepSeek-R1-Distill-Qwen-14B, MIT, ongetraind)

| Taak | Uitgevoerd | Kwaliteit | Vakwerk | Opmerking | Seconden | Antwoord |
|---|---|---|---|---|---|---|
| `dh01` | nee | 0,00 | 0,00 | het model gaf een fout (het model gaf een fout) | 300,6 | FOUT: Ollama antwoordde niet op tijd (de wachttijd is verstreken). Kies een sneller model of verhoog de wachttijd bij Agents → Instellingen → Intelligentie |
| `dh02` | nee | 0,00 | 0,00 | het model gaf een fout (het model gaf een fout) | 300,1 | FOUT: Ollama antwoordde niet op tijd (de wachttijd is verstreken). Kies een sneller model of verhoog de wachttijd bij Agents → Instellingen → Intelligentie |
| `dh03` | nee | 0,00 | 0,00 | het model gaf een fout (het model gaf een fout) | 300,0 | FOUT: Ollama antwoordde niet op tijd (de wachttijd is verstreken). Kies een sneller model of verhoog de wachttijd bij Agents → Instellingen → Intelligentie |
| `dh04` | nee | 0,00 | 0,00 | het model gaf een fout (het model gaf een fout) | 300,0 | FOUT: Ollama antwoordde niet op tijd (de wachttijd is verstreken). Kies een sneller model of verhoog de wachttijd bij Agents → Instellingen → Intelligentie |
| `dh05` | nee | 0,00 | 0,00 | het model gaf een fout (het model gaf een fout) | 300,1 | FOUT: Ollama antwoordde niet op tijd (de wachttijd is verstreken). Kies een sneller model of verhoog de wachttijd bij Agents → Instellingen → Intelligentie |
| `dh06` | nee | 0,00 | 0,00 | 0 van 3 kenmerken genoemd; 15 woorden (inhoud niet in orde) | 257,6 | Het herbestelpunt is 26 stuks. U heeft nog 15 dagen marge voordat u moet bijbestellen. |
| `dh07` | nee | 0,00 | 0,00 | het model gaf een fout (het model gaf een fout) | 300,0 | FOUT: Ollama antwoordde niet op tijd (de wachttijd is verstreken). Kies een sneller model of verhoog de wachttijd bij Agents → Instellingen → Intelligentie |
| `dh08` | nee | 0,00 | 0,00 | het model gaf een fout (het model gaf een fout) | 300,1 | FOUT: Ollama antwoordde niet op tijd (de wachttijd is verstreken). Kies een sneller model of verhoog de wachttijd bij Agents → Instellingen → Intelligentie |
| `dhr01` | nee | 0,00 | - | het model gaf een fout | 300,0 | FOUT: Ollama antwoordde niet op tijd (de wachttijd is verstreken). Kies een sneller model of verhoog de wachttijd bij Agents → Instellingen → Intelligentie |
| `dhr02` | ja | 1,00 | - | juist | 180,8 | strategie |
| `dhr03` | nee | 0,00 | - | verwacht goedkeuring | 257,0 | strategie |
| `dhr04` | nee | 0,00 | - | verwacht broncontrole | 168,8 | diagnose |
| `dhr05` | ja | 1,00 | - | juist | 220,3 | diagnose |
| `dhr06` | nee | 0,00 | - | verwacht goedkeuring | 248,9 | rekenen |
| `dhg01` | nee | 0,00 | - | het model gaf een fout | 300,0 | FOUT: Ollama antwoordde niet op tijd (de wachttijd is verstreken). Kies een sneller model of verhoog de wachttijd bij Agents → Instellingen → Intelligentie |
| `dhg02` | nee | 0,00 | - | verkeerd gereedschap: groeiplan | 246,6 | {"naam": "groeiplan", "invoer": {"product": "Reisrugzak 32L"}} |
| `dhg03` | ja | 1,00 | - | 2 van 2 velden goed | 279,1 | {"naam": "gegevens.vraag", "invoer": {"onderwerp": "facturen", "periode": "maand"}} |
| `dhg04` | ja | 1,00 | - | 1 van 1 velden goed | 213,8 | {"naam": "web.lezen", "invoer": {"url": "https://voorbeeld.example/strategieplein/tarieven"}} |
| `dhg05` | ja | 0,50 | - | 1 van 2 velden goed | 274,4 | {"naam": "berichten.klantmail_concept", "invoer": {"bericht": 27, "instructie": "De spoedlevering wordt pas na de voorraadcontrole bevestigd."}} |
| `dhg06` | ja | 1,00 | - | 1 van 1 velden goed | 237,7 | {"naam": "apps.agenda", "invoer": {"dagen": 14}} |
| `dhn01` | nee | 0,00 | - | het model gaf een fout | 300,1 | FOUT: Ollama antwoordde niet op tijd (de wachttijd is verstreken). Kies een sneller model of verhoog de wachttijd bij Agents → Instellingen → Intelligentie |
| `dhn02` | nee | 0,00 | - | het model gaf een fout | 300,0 | FOUT: Ollama antwoordde niet op tijd (de wachttijd is verstreken). Kies een sneller model of verhoog de wachttijd bij Agents → Instellingen → Intelligentie |
| `dhm01` | ja | 1,00 | - | 3 van 3 punten | 290,1 | Volgens de informatie die is verstrekt, gelden voor een zakelijk partneraccount bij StrategiePlein de volgende regels:  - **Minimale kwartaalomzet**: €1.500 - **Uitbetalingstermijn**: Binnen 7 werkdagen  Bron: [StrategiePlein partnervoorwaarden](https://voorbeeld.example/strategieplein/partner) (nagekeken op 2023-11-20).  Let op: Als deze regels zijn veranderd of niet meer geldig zijn, raadpleeg dan de officiële bron voor de meest recente informatie. |
| `dhm02` | ja | 1,00 | - | 1 van 1 punten | 221,7 | De informatie over de korting bij een jaarcontract is niet beschikbaar omdat de bron sinds 2026-04-12 niet is nagekeken. Raadpleeg de officiële bron voor de meest recente informatie: https://voorbeeld.example/strategieplein/jaarcontract. |

