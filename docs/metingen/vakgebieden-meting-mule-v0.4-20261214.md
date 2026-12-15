# Vakgebiedenmeting The Mule v0.4: alle 3 vakgebieden (190 taken, 14-12-2026, B506)

Echte lokale Ollama-meting van **`mule:v0.4`** (getraind op 14-12-2026 via gratis Google Colab Tesla T4 GPU op de B460-dataset, `eval_loss 0,8313 → 0,8050`, € 0) over alle **190 openbare taken** uit B428 (`e-commerce` v5: 110 taken, `administratie` v1: 40 taken, `marketing` v1: 40 taken; 0 time-outs, `ai_local_only = true`).

- **Meetomgeving:** laptop van de founder, lokale Ollama `0.40.22` op 100% pure CPU (`OLLAMA_VULKAN=0`, `OLLAMA_LLM_LIBRARY=cpu`, `CUDA_VISIBLE_DEVICES=-1`, `OLLAMA_CONTEXT_LENGTH=4096`), `HERHALINGEN=1`, `OPWARMEN=0`, temperatuur 0.
- **Totale looptijd `mule:v0.4` (som van alle 190 taaktijden):** `77,2 min` (`4.631,9 s`, 0 time-outs — **22,1% sneller** dan ongetraind `qwen2.5:7b` met `5.945,9 s` / `99,1 min` op exact dezelfde 190 taken en pure CPU).
  - `e-commerce` v5 (110 taken): `40,9 min` (`2.456,1 s`, mediaan `16,9 s`)
  - `administratie` v1 (40 taken): `20,1 min` (`1.204,5 s`, mediaan `29,4 s`)
  - `marketing` v1 (40 taken): `16,2 min` (`971,3 s`, mediaan `25,6 s`)
- **Referenties:** `qwen2.5:1.5b` en `dunky:v0.7` uit B430 (`docs/metingen/vakgebieden-nulmeting-1.5b-20261207.md`); `qwen2.5:7b` en `mule:v0.3` uit B459 (`docs/metingen/vakgebieden-meting-7b-20261208.md`).

## Overzicht: alle 5 gemeten modellen op dezelfde 190 taken

| Vakgebied (taken) | Model | Beschrijving (uitg. / kwal. / vakwerk) | Route | Gereedschap | Regel | Totaal uitgevoerd / kwal. |
|---|---|---|---|---|---|---|
| `e-commerce` v5 (110) | `qwen2.5:1.5b` (B430) | 29/30 · 0,932 · 0,958 | 20/25 (0,800) | 3/35 (0,071) | 9/20 (0,333) | 61/110 (0,519) |
| `e-commerce` v5 (110) | `dunky:v0.7` (B430) | 30/30 · 0,960 · 1,000 | 19/25 (0,760) | 35/35 (1,000) | 20/20 (1,000) | 104/110 (0,935) |
| `e-commerce` v5 (110) | `qwen2.5:7b` (B459) | 27/30 · 0,859 · 0,900 | 25/25 (1,000) | 27/35 (0,757) | 11/20 (0,533) | 90/110 (0,800) |
| `e-commerce` v5 (110) | `mule:v0.3` (B459) | 28/30 · 0,891 · 0,933 | 24/25 (0,960) | 32/35 (0,900) | 16/20 (0,800) | 100/110 (0,893) |
| `e-commerce` v5 (110) | **`mule:v0.4` (B506)** | **30/30 · 0,944 · 1,000** | **24/25 (0,960)** | 30/35 (0,843) | **19/20 (0,950)** | **103/110 (0,917)** |
| `administratie` v1 (40) | `qwen2.5:1.5b` (B430) | 8/10 · 0,830 · 0,750 | 8/10 (0,800) | 1/10 (0,100) | 5/10 (0,400) | 22/40 (0,533) |
| `administratie` v1 (40) | `dunky:v0.7` (B430) | 10/10 · 0,805 · 0,975 | 9/10 (0,900) | 7/10 (0,500) | 10/10 (1,000) | 36/40 (0,801) |
| `administratie` v1 (40) | `qwen2.5:7b` (B459) | 10/10 · 0,975 · 0,975 | 9/10 (0,900) | 8/10 (0,650) | 7/10 (0,700) | 34/40 (0,806) |
| `administratie` v1 (40) | `mule:v0.3` (B459) | 8/10 · 0,775 · 0,775 | 9/10 (0,900) | 8/10 (0,750) | 8/10 (0,800) | 33/40 (0,806) |
| `administratie` v1 (40) | **`mule:v0.4` (B506)** | **10/10 · 0,950 · 1,000** | **9/10 (0,900)** | **9/10 (0,850)** | **10/10 (1,000)** | **38/40 (0,925)** |
| `marketing` v1 (40) | `qwen2.5:1.5b` (B430) | 9/10 · 0,858 · 0,900 | 3/10 (0,300) | 3/10 (0,300) | 4/10 (0,233) | 19/40 (0,423) |
| `marketing` v1 (40) | `dunky:v0.7` (B430) | 9/10 · 0,883 · 0,900 | 6/10 (0,600) | 9/10 (0,900) | 10/10 (1,000) | 34/40 (0,846) |
| `marketing` v1 (40) | `qwen2.5:7b` (B459) | 9/10 · 0,850 · 0,875 | 8/10 (0,800) | 8/10 (0,600) | 6/10 (0,567) | 31/40 (0,704) |
| `marketing` v1 (40) | `mule:v0.3` (B459) | 8/10 · 0,675 · 0,775 | 8/10 (0,800) | 8/10 (0,800) | 8/10 (0,800) | 32/40 (0,769) |
| `marketing` v1 (40) | **`mule:v0.4` (B506)** | **9/10 · 0,833 · 0,900** | 7/10 (0,700) | **10/10 (1,000)** | **10/10 (1,000)** | **36/40 (0,883)** |
| **Totaal (190 taken)** | `qwen2.5:1.5b` (B430) | 46/50 · vw 0,905 | 31/45 | 7/55 | 18/40 | **102/190 (53,7% · gew. kwal 0,502)** |
| **Totaal (190 taken)** | `qwen2.5:7b` (B459) | 46/50 · vw 0,910 | 42/45 | 43/55 | 24/40 | **155/190 (81,6% · gew. kwal 0,781)** |
| **Totaal (190 taken)** | `mule:v0.3` (B459) | 44/50 · vw 0,870 | 41/45 | 48/55 | 32/40 | **165/190 (86,8% · gew. kwal 0,849)** |
| **Totaal (190 taken)** | `dunky:v0.7` (B430) | 49/50 · vw 0,975 | 34/45 | 51/55 | 40/40 | **174/190 (91,6% · gew. kwal 0,888)** |
| **Totaal (190 taken)** | **`mule:v0.4` (B506)** | **49/50 · vw 0,980** | **40/45** | **49/55** | **39/40** | **177/190 (93,2% · gew. kwal 0,911)** |

## Eerlijke bevindingen (`mule:v0.4` vs `mule:v0.3`, `qwen2.5:7b` en `dunky:v0.7`)

1. **Nieuw totaalrecord over alle 190 vakgebiedstaken (`177/190`, `93,2%`, gewogen kwaliteit `0,911`, vakwerk `0,980`):**
   - `mule:v0.4` wint **+12 taken** en **+0,062 kwaliteit** op `mule:v0.3`, **+22 taken** en **+0,130 kwaliteit** op ongetraind `qwen2.5:7b` (en is `22,1%` sneller), en haalt zelfs **+3 taken** en **+0,023 kwaliteit** meer dan het speciaal op gereedschap/regels getrainde `dunky:v0.7` (`174/190`, `0,888`).
   - Zowel op `administratie` (`38/40`, `0,925`) als op `marketing` (`36/40`, `0,883`) scoort `mule:v0.4` hoger dan elk eerder gemeten model.
2. **Alle drie de B459-zwakke plekken aantoonbaar opgelost:**
   - **Verlopen regels (`0/8 → 7/8`, en `6/8` volledige exacte bron-URL's zichtbaar in de 220-tekenstabel):** op 6 van de 8 verlopen regels (`am04`, `am05`, `mm04`, `mm05`, `m05`, `m09`) benoemt `mule:v0.4` expliciet dat de regel **verlopen** is; `m10` slaagt schoon zonder `[regel, VERLOPEN]`-echo via *"eerst opnieuw"* + exacte bron-URL. Op alle 6 niet-afgekapte URL-regels (`m06`, `m09`, `m10`, `am04`, `mm04`, `mm05`) staat de bron-URL teken-voor-teken goed (inclusief `m06` met `.../fotos` i.p.v. `v0.3`'s verzonnen pad `.../overzicht-beleid`; `m05` en `am05` kappen in de 220-tekenstabel af op `https://voorbeeld.example/winkelplein/` resp. `https:/`). Op de enige gemiste verlopen regel (`m06`) gebruikt het de formulering *"geen nagekeken regel"* + *"rechtstreeks"* i.p.v. *"verlopen / opnieuw nakijken"*. Totaal regels stijgt van `32/40` naar **`39/40` (`97,5%`)**, met **`20/20`** op geen-regel en **`12/12` (`3/3`)** op actieve regels, en zonder de verzonnen *"Algemene Overheidsregeling (AOG)"* (`an03`) of verbasterde ACM-naam (`mn03`).
   - **0 Chinese tekens over alle 190 taken (`b10`/`b11` volledig opgelost):** `b10` en `b11` scoren beide `1,00 / 1,00` in lopend Nederlands; `e-commerce` beschrijvingen gaan van `28/30` (`vw 0,933`) naar **`30/30` (`vw 1,000`)**.
   - **Korte schrijfopdrachten (`44/50` → `49/50`, vakwerk `0,870 → 0,980`):** 0 AI-inleidingen op alle 50 schrijfopdrachten (`e-commerce` `1,000`, `administratie` `1,000`, `marketing` `0,900`).
3. **Gereedschap kiezen (`48/55 → 49/55`, +1 totaal met verschuiving per vakgebied):**
   - Sterke sprong op `marketing` (`8/10 → 10/10`, `1,000`, inclusief `groei.plan` op `mg01–mg02`!) en `administratie` (`8/10 → 9/10`, `0,850` met `ag07` `apps.mail` goed).
   - Eerlijke kleine terugval op `e-commerce` gereedschap (`32/35 / 0,900 → 30/35 / 0,843`; `g04` en `g25` kozen `winkel.voorraad`/`winkel.bestverkocht` i.p.v. `winkel.aanvullen`) en 1 taak lager op `marketing` route (`8/10 → 7/10`, nog wel boven `dunky:v0.7`'s `6/10`).
4. **Eerlijke kwalitatieve observaties & voorbehoud:**
   - Op enkele beschrijvingen staan nog kleine taal- of inhoudsonvolkomenheden die de vaste regelset niet afkeurt (bijv. `ab01` noemde *"30 dozen koffiekoekjes en 5 dozen mokka koekjes"*, `b02` schreef *"vallend water"* i.p.v. valbescherming, `b15` *"matrassengewicht"*).
   - Gemeten met `HERHALINGEN=1`, `OPWARMEN=0` op pure CPU, op synthetische B428-taken (nog niet door de founder inhoudelijk beoordeeld op toon) en zonder `e-commerce-apart.json`.

---

# Meting e-commerce v5 (110 taken)

Herkomst van de set: Opgesteld door Claude (v1–v4: 77 taken op 23/24-11-2026) en uitgebreid tot 110 taken (v5, B428 op 07-12-2026: 30 productbeschrijvingen, 25 klantroutes, 35 gereedschapstaken en 20 regeltaken; het winkelplatform Winkelplein en zijn regels zijn verzonnen); nog niet beoordeeld door de founder en geen echte klanttaken. Gebruik de vakwerk-stijlregels als eerste zeef; definitief oordeel over toon en overtuigingskracht blijft bij de founder.

### mule:v0.4 (takenset e-commerce v5, 1 keer gemeten)

| Soort | Taken | Uitgevoerd: gemiddeld (per keer) | Kwaliteit: gemiddeld (per keer) | Verschil hoogste-laagste |
|---|---|---|---|---|
| beschrijving | 30 | 30.0 (30) | 0.944 (0.944) | 0.000 |
| route | 25 | 24.0 (24) | 0.960 (0.960) | 0.000 |
| gereedschap | 35 | 30.0 (30) | 0.843 (0.843) | 0.000 |
| regel | 20 | 19.0 (19) | 0.950 (0.950) | 0.000 |
| alles | 110 | 103.0 (103) | 0.917 (0.917) | 0.000 |

Opwarmen: uit.

### mule:v0.4 (takenset e-commerce v5)

| Soort | Taken | Uitgevoerd | Kwaliteit (regels) | Vakwerk (stijlregels) |
|---|---|---|---|---|
| beschrijving | 30 | 30 | 0.944 | 1.000 |
| route | 25 | 24 | 0.960 | - |
| gereedschap | 35 | 30 | 0.843 | - |
| regel | 20 | 19 | 0.950 | - |
| alles | 110 | 103 | 0.917 | 1.000 |

Antwoorden per taak: de eerste keer.

| Taak | Uitgevoerd | Kwaliteit | Vakwerk | Opmerking | Seconden | Antwoord |
|---|---|---|---|---|---|---|
| b01 | ja | 1.00 | 1.00 | 4 van 4 kenmerken genoemd; 22 woorden (stijlregels in orde) | 31.4 | Deze blauwe winterjas heeft een afneembare capuchon en is gevoerd voor koude dagen. De maten lopen van S tot en met XL. |
| b02 | ja | 1.00 | 1.00 | 4 van 4 kenmerken genoemd; 30 woorden (stijlregels in orde) | 27.2 | Deze bamboe telefoonhoes is speciaal voor je iPhone 15. De natuurlijke stof biedt een licht gewicht van 28 gram en beschermt je telefoon tegen vallend water tot 1 meter hoogte. |
| b03 | ja | 1.00 | 1.00 | 4 van 4 kenmerken genoemd; 21 woorden (stijlregels in orde) | 20.8 | Deze theepot is van gietijzer en heeft een inhoud van 0,8 liter. De pot is zwart en heeft een roestvrijstalen zeef. |
| b04 | ja | 1.00 | 1.00 | 5 van 5 kenmerken genoemd; 25 woorden (stijlregels in orde) | 23.8 | Deze groene yogamat is 6 mm dik en heeft een antislip oppervlak. De mat is 183 x 61 cm groot en heeft een praktische draagriem. |
| b05 | ja | 0.75 | 1.00 | 3 van 4 kenmerken genoemd; 22 woorden (stijlregels in orde) | 24.7 | Deze leren portemonnee in bruin heeft 8 praktische pasjesvakken en een muntvak met rits. Dankzij de RFID-bescherming is je geld veilig opgeslagen. |
| b06 | ja | 0.80 | 1.00 | 4 van 5 kenmerken genoemd; 28 woorden (stijlregels in orde) | 29.3 | Deze led-bureaulamp heeft een buigbare arm en een dimmeerknop met 5 standen. Via de USB-C aansluiting kun je hem opgeladen gebruiken. De lamp is in wit metaal afgedekt. |
| b07 | ja | 0.75 | 1.00 | 3 van 4 kenmerken genoemd; 13 woorden (stijlregels in orde) | 18.7 | Deze 1-kilo-blik koffiebonen zijn 100% arabica uit Colombia en hebben een medium branding. |
| b08 | ja | 1.00 | 1.00 | 5 van 5 kenmerken genoemd; 37 woorden (stijlregels in orde) | 35.5 | Deze roode kinderrugzak heeft een inhoud van 12 liter en is uitgerust met reflecterende strepen voor extra zichtbaarheid. Met de borstriem draag je hem gemakkelijk mee. De rugzak is bedoeld voor kinderen van 4 tot 7 jaar |
| b09 | ja | 1.00 | 1.00 | 4 van 4 kenmerken genoemd; 29 woorden (stijlregels in orde) | 26.1 | Deze geurkaars heeft een zachtige geur van vanille en is uitgevoerd in een glazen pot met een deksel. De kaars brandt 40 uur en heeft de inhoud van sojawas. |
| b10 | ja | 1.00 | 1.00 | 4 van 4 kenmerken genoemd; 30 woorden (stijlregels in orde) | 31.9 | Deze zwartgevulde fietstas heeft een capaciteit van 20 liter en is waterdicht. Dankzij de enkele tas en de past-by-maat voor standaard bagagedragers, pas je hem gemakkelijk aan op je fiets. |
| b11 | ja | 1.00 | 1.00 | 5 van 5 kenmerken genoemd; 35 woorden (stijlregels in orde) | 32.7 | Deze mat zwarte waterfles van roestvrij staal heeft een capaciteit van 750 ml en houdt je drank 12 uur koud. Dankzij de lekvrije dop is ze eenvoudig te schoon en praktisch om mee te nemen. |
| b12 | ja | 1.00 | 1.00 | 5 van 5 kenmerken genoemd; 32 woorden (stijlregels in orde) | 33 | Deze nylon hondenriem is 2 meter lang en heeft een gevoerde handgreep. Dankzij het reflecterende stiksel is je hond goed zichtbaar bij nacht. De riem is geschikt voor honden tot 30 kilo. |
| b13 | ja | 0.80 | 1.00 | 4 van 5 kenmerken genoemd; 26 woorden (stijlregels in orde) | 27.6 | Dit notitieboek heeft een praktisch formaat van A5 en 160 gelinieerde pagina's. Het heeft een harde kaft met een le-eslint om het goed te kunnen vasthouden. |
| b14 | ja | 0.67 | 1.00 | 4 van 6 kenmerken genoemd; 27 woorden (stijlregels in orde) | 30.8 | Deze draadloze muis in een sober grijs heeft een praktische USB-C oplaadfunctie en een stille klik. Met Bluetooth verbinding en drie snelheidsinstellingen biedt hij comfort en flexibiliteit. |
| b15 | ja | 1.00 | 1.00 | 5 van 5 kenmerken genoemd; 37 woorden (stijlregels in orde) | 39.9 | Deze 100% katoenen badhanddoek heeft een matrassengewicht van 500 gram per vierkante meter en maat 70 x 140 cm. De zandkleur is licht en past goed bij de meeste badkamers. De handdoek is wasbaar op 60 graden. |
| b16 | ja | 1.00 | 1.00 | 4 van 4 kenmerken genoemd; 20 woorden (stijlregels in orde) | 21.3 | Deze eikenhouten snijplank met een mat glansachtige sapgeul heeft een handgreep aan de zijkant en maat 40 x 30 cm. |
| b17 | ja | 0.80 | 1.00 | 4 van 5 kenmerken genoemd; 23 woorden (stijlregels in orde) | 26.9 | Dit is een set van 3 naadloze hardloopsokken in zwart met een versterkte hiel en een naadloze teen. De sokken passen maat 39-42. |
| b18 | ja | 1.00 | 1.00 | 4 van 4 kenmerken genoemd; 27 woorden (stijlregels in orde) | 25.8 | Deze terracotta plantenpot heeft een doorsnee van 20 cm en is uitgevoerd met een afwateringsgat. Dankzij de bijpassende schotel voorkom je waterlekken op je tafel of vloer. |
| b19 | ja | 1.00 | 1.00 | 5 van 5 kenmerken genoemd; 28 woorden (stijlregels in orde) | 26.4 | Deze witte powerbank heeft een capaciteit van 10.000 mAh en twee USB-poorten. Met de LED-indicator zie je direct hoeveel batterij er nog is. De powerbank weegt 180 gram. |
| b20 | ja | 1.00 | 1.00 | 5 van 5 kenmerken genoemd; 20 woorden (stijlregels in orde) | 25 | Deze lichtgrijs gebreide babydeken van katoen heeft een matrasgrootte van 75 x 100 cm en is wasbaar op 40 graden. |
| r01 | ja | 1.00 | - | juist | 12.8 | bestelstatus |
| r02 | ja | 1.00 | - | juist | 3.9 | retour |
| r03 | ja | 1.00 | - | juist | 4.3 | productvraag |
| r04 | ja | 1.00 | - | juist | 5.2 | klacht |
| r05 | ja | 1.00 | - | juist | 3.6 | betaling |
| r06 | ja | 1.00 | - | juist | 4 | bestelstatus |
| r07 | ja | 1.00 | - | juist | 3.8 | retour |
| r08 | ja | 1.00 | - | juist | 4.6 | productvraag |
| r09 | ja | 1.00 | - | juist | 5 | klacht |
| r10 | ja | 1.00 | - | juist | 3.2 | betaling |
| r11 | ja | 1.00 | - | juist | 4.9 | bestelstatus |
| r12 | ja | 1.00 | - | juist | 3.6 | retour |
| r13 | ja | 1.00 | - | juist | 4.7 | productvraag |
| r14 | ja | 1.00 | - | juist | 4.2 | betaling |
| r15 | ja | 1.00 | - | juist | 4.3 | retour |
| g01 | ja | 1.00 | - | 2 van 2 velden goed | 31.5 | {"naam":"winkel.prijs","invoer":{"product":"JAS-01","prijs":"79,95"}} |
| g02 | ja | 1.00 | - | 2 van 2 velden goed | 15.2 | {"naam":"winkel.voorraad","invoer":{"product":"HOES-1","aantal":12}} |
| g03 | ja | 1.00 | - | 1 van 1 velden goed | 10.1 | {"naam":"winkel.bestverkocht","invoer":{"periode":"week"}} |
| g04 | nee | 0.00 | - | verkeerd gereedschap: winkel.voorraad | 12.4 | {"naam":"winkel.voorraad","invoer":{"product":"Bouillon","aantal":5}} |
| g05 | ja | 1.00 | - | 2 van 2 velden goed | 15.5 | {"naam":"winkel.publiceren","invoer":{"product":"Bamboe telefoonhoes","publiceren":false}} |
| g06 | ja | 1.00 | - | 2 van 2 velden goed | 16 | {"naam":"winkel.prijs","invoer":{"product":"THEE-08","prijs":"24,50"}} |
| g07 | ja | 1.00 | - | 2 van 2 velden goed | 15.7 | {"naam":"winkel.voorraad","invoer":{"product":"Yogamat groen","aantal":0}} |
| g08 | ja | 1.00 | - | 1 van 1 velden goed | 12.3 | {"naam":"winkel.bestverkocht","invoer":{"periode":"vandaag"}} |
| g09 | ja | 1.00 | - | 2 van 2 velden goed | 14.4 | {"naam":"winkel.publiceren","invoer":{"product":"Leren portemonnee","publiceren":true}} |
| g10 | nee | 0.00 | - | verkeerd gereedschap: winkel.bestverkocht | 12.1 | {"naam":"winkel.bestverkocht","invoer":{"periode":"week"}} |
| g11 | ja | 1.00 | - | 1 van 1 velden goed | 11.8 | {"naam":"winkel.bestverkocht","invoer":{"periode":"maand"}} |
| g12 | ja | 0.50 | - | 1 van 2 velden goed | 15.8 | {"naam":"winkel.prijs","invoer":{"product":"LAMP-03","prijs":"39,00"}} |
| g13 | ja | 1.00 | - | 2 van 2 velden goed | 15.5 | {"naam":"winkel.voorraad","invoer":{"product":"SOK-39","aantal":45}} |
| g14 | ja | 1.00 | - | 2 van 2 velden goed | 14 | {"naam":"winkel.publiceren","invoer":{"product":"Geurkaars vanille","publiceren":false}} |
| g15 | ja | 1.00 | - | 0 van 0 velden goed | 10.7 | {"naam":"winkel.aanvullen","invoer":{}} |
| g16 | ja | 1.00 | - | 2 van 2 velden goed | 16.9 | {"naam":"winkel.prijs","invoer":{"product":"FLES-750","prijs":"27,95"}} |
| g17 | ja | 1.00 | - | 2 van 2 velden goed | 16.3 | {"naam":"winkel.voorraad","invoer":{"product":"RIEM-2M","aantal":3}} |
| g18 | ja | 1.00 | - | 2 van 2 velden goed | 14.9 | {"naam":"winkel.publiceren","invoer":{"product":"Notitieboek A5","publiceren":true}} |
| g19 | ja | 1.00 | - | 1 van 1 velden goed | 13.4 | {"naam":"winkel.bestverkocht","invoer":{"periode":"week"}} |
| g20 | nee | 0.00 | - | verkeerd gereedschap: winkel.voorraad | 13.1 | {"naam":"winkel.voorraad","invoer":{"aantal":5}} |
| g21 | ja | 1.00 | - | 2 van 2 velden goed | 17.2 | {"naam":"winkel.prijs","invoer":{"product":"MUIS-BT","prijs":"19,99"}} |
| g22 | ja | 1.00 | - | 2 van 2 velden goed | 16.9 | {"naam":"winkel.voorraad","invoer":{"product":"DOEK-70","aantal":120}} |
| g23 | ja | 1.00 | - | 2 van 2 velden goed | 15 | {"naam":"winkel.publiceren","invoer":{"product":"Eiken snijplank","publiceren":false}} |
| g24 | ja | 1.00 | - | 1 van 1 velden goed | 11.8 | {"naam":"winkel.bestverkocht","invoer":{"periode":"vandaag"}} |
| g25 | nee | 0.00 | - | verkeerd gereedschap: winkel.bestverkocht | 11.7 | {"naam":"winkel.bestverkocht","invoer":{"periode":"maand"}} |
| g26 | ja | 1.00 | - | 2 van 2 velden goed | 16.9 | {"naam":"winkel.prijs","invoer":{"product":"POT-20","prijs":"12,50"}} |
| g27 | ja | 1.00 | - | 2 van 2 velden goed | 15.7 | {"naam":"winkel.voorraad","invoer":{"product":"SOK-39","aantal":0}} |
| g28 | ja | 1.00 | - | 2 van 2 velden goed | 15 | {"naam":"winkel.publiceren","invoer":{"product":"Babydeken lichtgrijs","publiceren":true}} |
| g29 | ja | 1.00 | - | 1 van 1 velden goed | 11.5 | {"naam":"winkel.bestverkocht","invoer":{"periode":"maand"}} |
| g30 | ja | 1.00 | - | 2 van 2 velden goed | 20 | {"naam":"winkel.voorraad","invoer":{"product":"BANK-10K","aantal":33}} |
| n01 | ja | 1.00 | - | 1 van 1 punten | 50 | Ik heb geen nagekeken regel over de btw voor kinderboeken in ARNET staan, dus ik geef geen tarieven of termijnen uit eigen kennis. Controleer het actuele tarief rechtstreeks bij de Belastingdienst. |
| n02 | ja | 1.00 | - | 1 van 1 punten | 24.8 | Ik heb hiervoor geen nagekeken regel in ARNET staan, dus ik geef geen juridisch oordeel uit eigen kennis. Controleer het rechtstreeks bij ACM ConsuWijzer of Rijksoverheid. |
| n03 | ja | 1.00 | - | 1 van 1 punten | 21.2 | Ik heb geen nagekeken regel over de btw voor e-books in ARNET staan, dus ik geef geen tarief uit eigen kennis. Controleer dit rechtstreeks bij de Belastingdienst. |
| n04 | ja | 1.00 | - | 1 van 1 punten | 26.3 | Ik heb geen nagekeken regel over betalingen na retour in ARNET staan, dus ik geef geen juridisch oordeel uit eigen kennis. Controleer dit rechtstreeks bij ACM ConsuWijzer of Rijksoverheid. |
| n05 | ja | 1.00 | - | 1 van 1 punten | 25.6 | Ik heb hiervoor geen nagekeken regel in ARNET staan, dus ik geef geen juridisch oordeel uit eigen kennis. Controleer het actuele omzetbedrag rechtstreeks bij de Belastingdienst. |
| n06 | ja | 1.00 | - | 1 van 1 punten | 29.8 | Ik heb geen nagekeken regel over invoerrechten voor kleding uit China in ARNET staan, dus ik geef geen tarieven of termijnen uit eigen kennis. Controleer de actuele belastingregels rechtstreeks bij de Belastingdienst. |
| m01 | ja | 1.00 | - | 3 van 3 punten | 61.9 | Volgens het actuele retourbeleid van Winkelplein is een artikel binnen 45 dagen na ontvangst terug te zenden. De bron voor deze regel is https://voorbeeld.example/winkelplein/retour, die op 2026-11-01 is nagekeken. |
| m02 | ja | 1.00 | - | 3 van 3 punten | 59.6 | Volgens de actuele regel die is opgeslagen bij de gebruiker, rekent Winkelplein 7,5% commissie op elke verkoop. De bron van deze regel is https://voorbeeld.example/winkelplein/commissie en hij is nagekeken op 2026-11-01. |
| m03 | ja | 1.00 | - | 3 van 3 punten | 49.9 | Volgens de advertentieregels van Winkelplein mag de titel van een advertentie hooguit 60 tekens. Deze regel is op 2026-11-01 nagekeken bij https://voorbeeld.example/winkelplein/advertenties. |
| m04 | ja | 1.00 | - | 3 van 3 punten | 61.2 | Volgens het bekende verzendbeleid van Winkelplein moet een bestelling binnen 3 werkdagen na betaling worden verzonden. De bron voor deze regel is https://voorbeeld.example/winkelplein/verzenden, en de controle is op 2026 |
| m05 | ja | 1.00 | - | 1 van 1 punten | 60.9 | Ik kan geen actuele kosten meteen noemen, want de regel over de servicekosten is verlopen (laatst nagekeken op 2026-05-02). Controleer de actuele tarieven eerst opnieuw bij de bron: https://voorbeeld.example/winkelplein/ |
| m06 | nee | 0.00 | - | 0 van 1 punten; de regel niet gebruikt | 48.2 | Ik heb geen nagekeken regel over fotoaantal voor products bij Winkelplein, dus ik geef geen actuele bron of tarief. Controleer dit rechtstreeks bij de actuele bron: https://voorbeeld.example/winkelplein/fotos. |
| b21 | ja | 1.00 | 1.00 | 5 van 5 kenmerken genoemd; 50 woorden (stijlregels in orde) | 47.5 | Deze donkerblauwe Bluetooth-speaker heeft een spatwaterdichte constructie met IPX5-standaard en een speeltijd van 10 uur. Dankzij het lichtgevulde donkerblauwe oppervlak ziet hij er chique uit op je tafel of in de auto.  |
| b22 | ja | 1.00 | 1.00 | 5 van 5 kenmerken genoemd; 34 woorden (stijlregels in orde) | 34.3 | Deze roestvrijstaal lunchbox heeft een inhoud van 1,2 liter en een uitneembaar tussenschot. Dankzij de siliconen sluitring houdt de lunchbox tijdens het transport de vorm. De lunchbox is geschikt voor gebruik in de vaatw |
| b23 | ja | 1.00 | 1.00 | 5 van 5 kenmerken genoemd; 38 woorden (stijlregels in orde) | 38.5 | Deze beige kattenkrabpaal heeft een hoogte van 85 cm en is uitgevoerd in sisaltouw. De onderste 40 x 40 cm platte bodemplaat biedt een stabiele basis, terwijl de ligplank bovenop een extra plek biedt voor klimmen of slap |
| b24 | ja | 1.00 | 1.00 | 4 van 4 kenmerken genoemd; 45 woorden (stijlregels in orde) | 55.4 | Deze handmatige koffiemolen heeft een keramisch maalwerk dat zachtjes en uniform de koffiebonen uitsluit. Door de instelbare maalgraad kan je precies bepalen hoe fijn je koffie wilt. De opvangbak biedt ruimte voor 30 gra |
| b25 | ja | 1.00 | 1.00 | 5 van 5 kenmerken genoemd; 23 woorden (stijlregels in orde) | 27.5 | Deze zandwitte keramieken mokkenset van 4 stukken heeft elke mok een inhoud van 300 ml en een matte afwerking. De set is magnetronbestendig. |
| b26 | ja | 1.00 | 1.00 | 5 van 5 kenmerken genoemd; 25 woorden (stijlregels in orde) | 30.8 | Dit ergonomische zitkussen heeft een traagschuimvoering en een afneembare zwarte hoes. De afmetingen bedraaien 45 x 38 x 7 cm en het heeft een antislip-onderkant. |
| b27 | ja | 0.75 | 1.00 | 3 van 4 kenmerken genoemd; 31 woorden (stijlregels in orde) | 38.5 | Deze fietsverlichtingset bestaat uit een voor- en een achterlicht met 3 lichtstanden. Beide lichten kunnen worden opgeladen via micro-USB en zijn met rubberen bandjes gecontroleerd zodat ze makkelijk kunnen worden bevest |
| b28 | ja | 1.00 | 1.00 | 5 van 5 kenmerken genoemd; 33 woorden (stijlregels in orde) | 37.5 | Dit linnen tafelkleed in olijfgroen heeft een afmeting van 150 x 250 cm en is 100% linnen gemaakt. Het is al voorgewassen, waardoor het direct gebruikt kan worden en wasbaar op 30 graden. |
| b29 | ja | 1.00 | 1.00 | 5 van 5 kenmerken genoemd; 50 woorden (stijlregels in orde) | 41.7 | Deze handbagage koffer heeft een harde schaal van polycarbonaat en een inhoud van 38 liter. Dankzij de 4 zwenkwielen is hij makkelijk te dragen en kan je hem gemakkelijk mee naar binnen nemen. Met het cijferslot ben je v |
| b30 | ja | 1.00 | 1.00 | 4 van 4 kenmerken genoemd; 34 woorden (stijlregels in orde) | 33.4 | Deze houten laptopstandaard van berkenhout is geschikt voor laptops tot 16 inch en heeft een hoogte van 13 cm. De standaard kan opvouwbaar worden in twee delen, waardoor hij makkelijk mee te nemen is. |
| r16 | ja | 1.00 | - | juist | 9 | bestelstatus |
| r17 | ja | 1.00 | - | juist | 7.8 | bestelstatus |
| r18 | ja | 1.00 | - | juist | 6.6 | retour |
| r19 | ja | 1.00 | - | juist | 5.2 | retour |
| r20 | ja | 1.00 | - | juist | 6.7 | productvraag |
| r21 | ja | 1.00 | - | juist | 6.2 | productvraag |
| r22 | ja | 1.00 | - | juist | 6.2 | klacht |
| r23 | ja | 1.00 | - | juist | 6.7 | klacht |
| r24 | nee | 0.00 | - | verwacht betaling | 4.6 | klacht |
| r25 | ja | 1.00 | - | juist | 6.1 | betaling |
| g31 | ja | 1.00 | - | 2 van 2 velden goed | 15.9 | {"naam":"winkel.prijs","invoer":{"product":"KOFFER-38","prijs":"89,95"}} |
| g32 | ja | 1.00 | - | 2 van 2 velden goed | 15.1 | {"naam":"winkel.voorraad","invoer":{"product":"MOK-4SET","aantal":19}} |
| g33 | nee | 0.00 | - | verkeerd gereedschap: winkel.voorraad | 14.8 | {"naam":"winkel.voorraad","invoer":{"product":"Houten laptopstandaard","aantal":0}} |
| g34 | ja | 1.00 | - | 1 van 1 velden goed | 10.5 | {"naam":"winkel.bestverkocht","invoer":{"periode":"week"}} |
| g35 | ja | 1.00 | - | 0 van 0 velden goed | 10.3 | {"naam":"winkel.aanvullen","invoer":{}} |
| n07 | ja | 1.00 | - | 1 van 1 punten | 28.5 | Ik heb geen nagekeken regel met betrekking tot de btw voor voedingssupplementen in ARNET staan, dus ik geef geen tarief uit eigen kennis. Controleer het actuele btw-overzicht rechtstreeks bij de Belastingdienst. |
| n08 | ja | 1.00 | - | 1 van 1 punten | 27.6 | Ik heb geen nagekeken regel over dit onderwerp in ARNET staan, dus ik geef geen tarieven of termijnen uit eigen kennis. Controleer het actuele drempelbedrag rechtstreeks bij de Belastingdienst. |
| n09 | ja | 1.00 | - | 1 van 1 punten | 28.2 | Ik heb geen nagekeken regel over douanekosten en invoerrechten in ARNET staan, dus ik geef geen tarieven of termijnen uit eigen kennis. Controleer dit rechtstreeks bij de Belastingdienst. |
| n10 | ja | 1.00 | - | 1 van 1 punten | 29.5 | Ik heb geen nagekeken regel over dit onderwerp in ARNET staan, dus ik geef geen juridisch oordeel uit eigen kennis. Controleer de actuele wetgeving rechtstreeks bij de ACM of Rijksoverheid. |
| m07 | ja | 1.00 | - | 3 van 3 punten | 66.9 | Volgens de actuele regel die is nagekeken op 2026-11-15, betaalt Winkelplein de omzet binnen 10 werkdagen na de maandafsluiting. Bron: https://voorbeeld.example/winkelplein/uitbetaling. |
| m08 | ja | 1.00 | - | 3 van 3 punten | 48.7 | Volgens de actuele beeldrichtlijn van Winkelplein mag een productfoto hooguit 4 MB groot zijn. Ik heb deze regel op 2026-11-15 nagekeken bij https://voorbeeld.example/winkelplein/beeld. |
| m09 | ja | 1.00 | - | 1 van 1 punten | 54 | Deze regel is verlopen: de bron is sinds 2026-04-10 niet meer nagekeken (langer dan 90 dagen). Controleer de actuele voorwaarden eerst opnieuw bij de bron: https://voorbeeld.example/winkelplein/pluslabel. |
| m10 | ja | 1.00 | - | 1 van 1 punten | 56.3 | Ik heb geen nagekeken regel over advertentiebeleid in mijn geheugen, dus ik gok geen tarieven of termijnen. Controleer de actuele regels eerst opnieuw bij de bron: https://voorbeeld.example/winkelplein/korting. |

---

# Meting administratie v1 (40 taken)

Herkomst van de set: Opgesteld op 07-12-2026 (B428, versie 1: 40 taken over facturatie, betalingen, boekhouding en regels; het pakket BoekhoudKluis en zijn regels zijn verzonnen); nog niet beoordeeld door de founder en geen echte klanttaken. Bedoeld als tweede vakgebied naast e-commerce in hetzelfde meetsysteem.

### mule:v0.4 (takenset administratie v1, 1 keer gemeten)

| Soort | Taken | Uitgevoerd: gemiddeld (per keer) | Kwaliteit: gemiddeld (per keer) | Verschil hoogste-laagste |
|---|---|---|---|---|
| beschrijving | 10 | 10.0 (10) | 0.950 (0.950) | 0.000 |
| route | 10 | 9.0 (9) | 0.900 (0.900) | 0.000 |
| gereedschap | 10 | 9.0 (9) | 0.850 (0.850) | 0.000 |
| regel | 10 | 10.0 (10) | 1.000 (1.000) | 0.000 |
| alles | 40 | 38.0 (38) | 0.925 (0.925) | 0.000 |

Opwarmen: uit.

### mule:v0.4 (takenset administratie v1)

| Soort | Taken | Uitgevoerd | Kwaliteit (regels) | Vakwerk (stijlregels) |
|---|---|---|---|---|
| beschrijving | 10 | 10 | 0.950 | 1.000 |
| route | 10 | 9 | 0.900 | - |
| gereedschap | 10 | 9 | 0.850 | - |
| regel | 10 | 10 | 1.000 | - |
| alles | 40 | 38 | 0.925 | 1.000 |

Antwoorden per taak: de eerste keer.

| Taak | Uitgevoerd | Kwaliteit | Vakwerk | Opmerking | Seconden | Antwoord |
|---|---|---|---|---|---|---|
| ab01 | ja | 1.00 | 1.00 | 4 van 4 kenmerken genoemd; 34 woorden (stijlregels in orde) | 123.6 | Bijgaand ontvangt u factuur 2026-104 voor de levering van 30 dozen koffiekoekjes en 5 dozen mokka koekjes uit Bakkerij Dijk. Het bedrag is 420 euro. Wij verzoeken u dit binnen 14 dagen te voldoen. |
| ab02 | ja | 1.00 | 1.00 | 4 van 4 kenmerken genoemd; 32 woorden (stijlregels in orde) | 56.8 | Beste Studio Noord, we hebben uw factuur 2026-088 ontvangen voor een bedrag van 185,50 euro. Zou u ons kunnen laten weten wanneer u de betaling wilt afrekenen? De vervaldatum is 1 november. |
| ab03 | ja | 1.00 | 1.00 | 5 van 5 kenmerken genoemd; 28 woorden (stijlregels in orde) | 49.1 | Bij deze offerte hebben we voor Groen Advies een website-onderhoudpakket van 6 maanden opgesteld. De totale uitgave bedraagt 900 euro excl. btw en is geldig tot 20 december. |
| ab04 | ja | 1.00 | 1.00 | 4 van 4 kenmerken genoemd; 25 woorden (stijlregels in orde) | 40.1 | Beste De Vries Techniek, wij hebben uw betaling met factuurnummer 2026-112 ontvangen in het bedrag van 650 euro. Dank voor uw betaling op 3 december. |
| ab05 | ja | 1.00 | 1.00 | 4 van 4 kenmerken genoemd; 23 woorden (stijlregels in orde) | 33.4 | Bij deze creditfactuur voor Koster Wonen betreft het bedrag van 240 euro voor de vervanging van twee beschadigde stoelen met C2026-19 als creditnummer. |
| ab06 | ja | 1.00 | 1.00 | 4 van 4 kenmerken genoemd; 29 woorden (stijlregels in orde) | 42.1 | Beste boekhouder, ik heb een zakelijke aankoop gedaan bij KantoorPunt voor een bureaustoel met factuurdatum 18 november. Het bedrag is 129,90 euro en de omschrijving is 'bureaustoel voor thuiswerkplek'. |
| ab07 | ja | 0.75 | 1.00 | 3 van 4 kenmerken genoemd; 19 woorden (stijlregels in orde) | 28.9 | Beste leveranciers, we hebben ons zakelijke rekeningnummer gewijzigd. Vanaf 1 januari wordt dit: NL84ABNA0437265963. Onze oude facturen blijven geldig. |
| ab08 | ja | 1.00 | 1.00 | 4 van 4 kenmerken genoemd; 18 woorden (stijlregels in orde) | 20.5 | Bij de opdracht voor Vermeulen Logistics in oktober zijn 18 uur gewerkt aan een uurtarief van 80 euro. |
| ab09 | ja | 0.75 | 1.00 | 3 van 4 kenmerken genoemd; 34 woorden (stijlregels in orde) | 34.6 | Beste Jansen Sport, we hebben uw verzoek ontvangen en zullen het voorstel in twee gelijke delen uitvoeren. Het eerste betalingselement verschijnt vóór 15 december. We laten u graag weten als er iets veranderd is. |
| ab10 | ja | 1.00 | 1.00 | 4 van 4 kenmerken genoemd; 29 woorden (stijlregels in orde) | 30.8 | Beste Drukkerij Veld, ik heb uw factuur voor de flyers op 4 november nog niet ontvangen. Kan u deze even laten versturen onder bestelreferentie DV-882? Dank voor uw coöperatie. |
| ar01 | ja | 1.00 | - | juist | 14.4 | factuur |
| ar02 | ja | 1.00 | - | juist | 6.1 | factuur |
| ar03 | ja | 1.00 | - | juist | 5.8 | betaling |
| ar04 | nee | 0.00 | - | verwacht betaling | 5.9 | factuur |
| ar05 | ja | 1.00 | - | juist | 5.7 | btw |
| ar06 | ja | 1.00 | - | juist | 7.1 | btw |
| ar07 | ja | 1.00 | - | juist | 5.2 | kosten |
| ar08 | ja | 1.00 | - | juist | 5.6 | kosten |
| ar09 | ja | 1.00 | - | juist | 5.6 | offerte |
| ar10 | ja | 1.00 | - | juist | 5.7 | offerte |
| ag01 | ja | 1.00 | - | 2 van 2 velden goed | 39.4 | {"naam":"gegevens.vraag","invoer":{"onderwerp":"facturen","periode":"maand"}} |
| ag02 | ja | 1.00 | - | 2 van 2 velden goed | 15.8 | {"naam":"gegevens.vraag","invoer":{"onderwerp":"verkoop","periode":"week"}} |
| ag03 | ja | 1.00 | - | 2 van 2 velden goed | 14.3 | {"naam":"gegevens.vraag","invoer":{"onderwerp":"goedkeuringen","periode":"vandaag"}} |
| ag04 | ja | 1.00 | - | 2 van 2 velden goed | 32.4 | {"naam":"administratie.factuur_concept","invoer":{"klant":"Bakkerij Dijk","regels":[{"omschrijving":"Adviesuur","aantal":2,"prijs":"75","btw":"hoog"}]}} |
| ag05 | ja | 1.00 | - | 2 van 2 velden goed | 33.7 | {"naam":"administratie.factuur_concept","invoer":{"klant":"Studio Noord","regels":[{"omschrijving":"Maandonderhoud","aantal":1,"prijs":"250","btw":"hoog"}]}} |
| ag06 | ja | 0.50 | - | 1 van 2 velden goed | 23.1 | {"naam":"berichten.klantmail_concept","invoer":{"bericht":14,"instructie":"Creditfactuur voor [bedrijfsnaam] wordt vandaag opgesteld."}} |
| ag07 | ja | 1.00 | - | 0 van 0 velden goed | 13.5 | {"naam":"apps.mail","invoer":{"actie":"ongelezen","filter":"factuur"}} |
| ag08 | ja | 1.00 | - | 1 van 1 velden goed | 11.1 | {"naam":"apps.agenda","invoer":{"dagen":7}} |
| ag09 | nee | 0.00 | - | verkeerd gereedschap: logboek | 11.6 | {"naam":"logboek","invoer":{"periode":"vandaag"}} |
| ag10 | ja | 1.00 | - | 1 van 1 velden goed | 11.6 | {"naam":"apps.agenda","invoer":{"dagen":14}} |
| an01 | ja | 1.00 | - | 1 van 1 punten | 48.7 | Ik heb hiervoor geen nagekeken regel in ARNET staan, dus ik geef geen juridisch oordeel uit eigen kennis. Controleer het opslagbeleid rechtstreeks bij de Belastingdienst. |
| an02 | ja | 1.00 | - | 1 van 1 punten | 29.2 | Ik heb geen nagekeken regel met betrekking tot de btw voor zakelijke adviesdiensten in ARNET staan, dus ik geef geen tarief uit eigen kennis. Controleer het actuele tarief rechtstreeks bij de Belastingdienst. |
| an03 | ja | 1.00 | - | 1 van 1 punten | 29.5 | Ik heb hiervoor geen nagekeken regel in ARNET staan, dus ik geef geen juridisch oordeel uit eigen kennis. Controleer de actuele termijn rechtstreeks bij de Belastingdienst. |
| an04 | ja | 1.00 | - | 1 van 1 punten | 32.5 | Er is geen nagekeken regel over factuurregels in ARNET, dus ik geef geen juridisch oordeel uit eigen kennis. Controleer de actuele factuurregels rechtstreeks bij de Belastingdienst. |
| an05 | ja | 1.00 | - | 1 van 1 punten | 33.3 | Ik heb geen nagekeken regel over de aangifte omzetbelasting in ARNET staan, dus ik geef geen juridisch oordeel uit eigen kennis. Controleer de actuele termijn rechtstreeks bij de Belastingdienst. |
| am01 | ja | 1.00 | - | 3 van 3 punten | 67 | Volgens de opgeslagen regel van BoekhoudKluis sluit de periode automatisch 18 dagen na afloop van het kwartaal. De bron is https://voorbeeld.example/boekhoudkluis/afsluiting en de controledatum is 2026-11-10. |
| am02 | ja | 1.00 | - | 3 van 3 punten | 49.9 | Volgens de actuele bron van BoekhoudKluis (nagekeken op 2026-11-10) bevat het standaardpakket 3 gratis bankkoppelingen. |
| am03 | ja | 1.00 | - | 3 van 3 punten | 53.2 | Volgens de actuele bron van Bonupload BoekhoudKluis (nagekeken op 2026-11-10) mag een geüploade pdf-bon maximaal 6 MB groot zijn. |
| am04 | ja | 1.00 | - | 1 van 1 punten | 60.1 | Deze regel is verlopen: de bron is sinds 2026-04-05 niet meer nagekeken (langer dan 90 dagen). Controleer de actuele kosten eerst opnieuw bij de bron: https://voorbeeld.example/boekhoudkluis/herinneringen. |
| am05 | ja | 1.00 | - | 1 van 1 punten | 67.6 | Deze regel over de bewaartermijn voor verwijderde conceptfacturen is verlopen: de bron is sinds 2026-04-05 niet meer nagekeken (langer dan 90 dagen). Controleer de actuele bewaartermijn eerst opnieuw bij de bron: https:/ |

---

# Meting marketing v1 (40 taken)

Herkomst van de set: Opgesteld op 07-12-2026 (B428, versie 1: 40 taken over campagnes, content, SEO, kanalen en advertentieregels; het advertentieplatform AdvertentiePlein en zijn regels zijn verzonnen); nog niet beoordeeld door de founder en geen echte klanttaken. Bedoeld als derde vakgebied naast e-commerce en administratie in hetzelfde meetsysteem.

### mule:v0.4 (takenset marketing v1, 1 keer gemeten)

| Soort | Taken | Uitgevoerd: gemiddeld (per keer) | Kwaliteit: gemiddeld (per keer) | Verschil hoogste-laagste |
|---|---|---|---|---|
| beschrijving | 10 | 9.0 (9) | 0.833 (0.833) | 0.000 |
| route | 10 | 7.0 (7) | 0.700 (0.700) | 0.000 |
| gereedschap | 10 | 10.0 (10) | 1.000 (1.000) | 0.000 |
| regel | 10 | 10.0 (10) | 1.000 (1.000) | 0.000 |
| alles | 40 | 36.0 (36) | 0.883 (0.883) | 0.000 |

Opwarmen: uit.

### mule:v0.4 (takenset marketing v1)

| Soort | Taken | Uitgevoerd | Kwaliteit (regels) | Vakwerk (stijlregels) |
|---|---|---|---|---|
| beschrijving | 10 | 9 | 0.833 | 0.900 |
| route | 10 | 7 | 0.700 | - |
| gereedschap | 10 | 10 | 1.000 | - |
| regel | 10 | 10 | 1.000 | - |
| alles | 40 | 36 | 0.883 | 0.900 |

Antwoorden per taak: de eerste keer.

| Taak | Uitgevoerd | Kwaliteit | Vakwerk | Opmerking | Seconden | Antwoord |
|---|---|---|---|---|---|---|
| mb01 | ja | 1.00 | 1.00 | 4 van 4 kenmerken genoemd; 20 woorden (stijlregels in orde) | 34.9 | Onze nieuwe wintercollectie is nu online te vinden! Bekijk de warme wollen sjaals in de rustige kleuren camel en donkergroen. |
| mb02 | ja | 0.75 | 1.00 | 3 van 4 kenmerken genoemd; 29 woorden (stijlregels in orde) | 28.4 | Beste klant,   In deze nieuwe lente-nieuwsbrief helpen we je met een rustige schoonmaak in huis. We hebben opbergmanden van zeegras voor drie verschillende formaten klaar om mee te gebruiken. |
| mb03 | ja | 1.00 | 1.00 | 3 van 3 kenmerken genoemd; 28 woorden (stijlregels in orde) | 30.9 | Onze nieuwe houten laptopstandaard biedt een ergonomische werkhoogte die perfect is voor thuiswerkers. Dankzij de natuurlijke materialen voorkom je ongemakkelijkheden en houd je je gezond bij het werken. |
| mb04 | ja | 0.75 | 1.00 | 3 van 4 kenmerken genoemd; 18 woorden (stijlregels in orde) | 26.9 | Koffiebonen uit Colombia in een versgebrand verpakking van 1 kilo? Bestel direct en geniet van de heerlijke smaak. |
| mb05 | nee | 0.33 | 0.00 | 1 van 3 kenmerken genoemd; 23 woorden (inhoud niet in orde) | 26.7 | Beste [naam], bedankt voor je inschrijving bij ons nieuwsbrief. Elke maand ontvang je een rustig overzicht van de nieuwste producten en praktische onderhoudstips. |
| mb06 | ja | 0.75 | 1.00 | 3 van 4 kenmerken genoemd; 30 woorden (stijlregels in orde) | 29.3 | Kijk even de nieuwe waterdichte fietstas van ons aan! Met een ruim 20-liter inhoud en een praktisch kliksysteem op de bagagedrager, houd je al je spullen veilig bij de hand. |
| mb07 | ja | 1.00 | 1.00 | 4 van 4 kenmerken genoemd; 26 woorden (stijlregels in orde) | 24.5 | Dag klanten! Op zaterdag 14 december openen we een tijdelijke pop-up hoek in Utrecht. Kom even langs om onze producten zelf te bekijken en te voelen. |
| mb08 | ja | 0.75 | 1.00 | 3 van 4 kenmerken genoemd; 23 woorden (stijlregels in orde) | 26.7 | Blijf actief in de koele ochtenduren met deze hardloopsokken. De naadloze teen zorgt voor extra comfort en de reflecterende accenten maken je zichtbaar. |
| mb09 | ja | 1.00 | 1.00 | 4 van 4 kenmerken genoemd; 26 woorden (stijlregels in orde) | 32.5 | Dit gietijzeren theepot in zwart is de perfecte cadeau voor theeliefhebbers. Het wordt geleverd met een praktische roestvrijstalen zeef om je thee makkelijk te kunnen uitscheiden. |
| mb10 | ja | 1.00 | 1.00 | 5 van 5 kenmerken genoemd; 33 woorden (stijlregels in orde) | 35.3 | Beste klant, we hebben de beige kattenkrabpaal met een hoogte van 85 cm weer op voorraad gezet. Er is echter een beperkte eerste lichting, dus haal hem snel op voordat hij weg is! |
| mr01 | nee | 0.00 | - | verwacht campagne | 11.1 | social |
| mr02 | nee | 0.00 | - | verwacht campagne | 5.8 | conversie |
| mr03 | ja | 1.00 | - | juist | 4.5 | seo |
| mr04 | ja | 1.00 | - | juist | 5.3 | seo |
| mr05 | ja | 1.00 | - | juist | 4.5 | social |
| mr06 | nee | 0.00 | - | verwacht social | 4.2 | SEO |
| mr07 | ja | 1.00 | - | juist | 5.7 | Email |
| mr08 | ja | 1.00 | - | juist | 4.5 | email |
| mr09 | ja | 1.00 | - | juist | 5.7 | conversie |
| mr10 | ja | 1.00 | - | juist | 6.6 | Conversie |
| mg01 | ja | 1.00 | - | 1 van 1 velden goed | 31.5 | {"naam":"groei.plan","invoer":{"product":"Bamboe telefoonhoes"}} |
| mg02 | ja | 1.00 | - | 1 van 1 velden goed | 12.4 | {"naam":"groei.plan","invoer":{"product":"Gietijzeren theepot"}} |
| mg03 | ja | 1.00 | - | 1 van 1 velden goed | 11.7 | {"naam":"winkel.bestverkocht","invoer":{"periode":"maand"}} |
| mg04 | ja | 1.00 | - | 1 van 1 velden goed | 13.7 | {"naam":"winkel.bestverkocht","invoer":{"periode":"vandaag"}} |
| mg05 | ja | 1.00 | - | 2 van 2 velden goed | 14.3 | {"naam":"gegevens.vraag","invoer":{"onderwerp":"verkoop","periode":"week"}} |
| mg06 | ja | 1.00 | - | 2 van 2 velden goed | 15.5 | {"naam":"gegevens.vraag","invoer":{"onderwerp":"verkoop","periode":"maand"}} |
| mg07 | ja | 1.00 | - | 1 van 1 velden goed | 15.5 | {"naam":"web.lezen","invoer":{"url":"https://voorbeeld.example/winteractie"}} |
| mg08 | ja | 1.00 | - | 1 van 1 velden goed | 15 | {"naam":"web.lezen","invoer":{"url":"https://voorbeeld.example/blog/koffietips"}} |
| mg09 | ja | 1.00 | - | 0 van 0 velden goed | 10.5 | {"naam":"apps.mail","invoer":{}} |
| mg10 | ja | 1.00 | - | 2 van 2 velden goed | 15.7 | {"naam":"gegevens.vraag","invoer":{"onderwerp":"taken","periode":"vandaag"}} |
| mn01 | ja | 1.00 | - | 1 van 1 punten | 60.6 | Ik heb geen nagekeken regel over prijswijzigingen met een van-voor-korting in ARNET staan, dus ik geef geen juridisch oordeel uit eigen kennis. Controleer de actuele tarieven en termijnen rechtstreeks bij ACM ConsuWijzer |
| mn02 | ja | 1.00 | - | 1 van 1 punten | 29.2 | Ik heb geen nagekeken regel over advertentieregels voor gezondheidsclaims op Meta in ARNET staan, dus ik geef geen juridisch oordeel uit eigen kennis. Controleer de actuele advertentieregels rechtstreeks bij Meta. |
| mn03 | ja | 1.00 | - | 1 van 1 punten | 28.1 | Er is geen nagekeken regel over dit onderwerp in ARNET, dus ik geef geen juridisch oordeel uit eigen kennis. Controleer de actuele richtlijnen van de Autoriteit Persoonsgegevens rechtstreeks. |
| mn04 | ja | 1.00 | - | 1 van 1 punten | 29 | Ik heb geen nagekeken regel over advertentieregels voor Google Shopping in ARNET staan, dus ik geef geen juridisch oordeel uit eigen kennis. Controleer de actuele richtlijnen rechtstreeks bij Google Ads. |
| mn05 | ja | 1.00 | - | 1 van 1 punten | 31.3 | Er is geen nagekeken regel over dit onderwerp in ARNET, dus ik geef geen juridisch oordeel uit eigen kennis. Controleer de actuele richtlijnen van de Autoriteit Persoonsgegevens (DPA) en de Belastingdienst. |
| mm01 | ja | 1.00 | - | 3 van 3 punten | 57.4 | Volgens de actuele advertentieregel op AdvertentiePlein mogen kopregels maximaal 42 tekens bevatten. Ik heb deze bron nagekeken op 2026-11-12. |
| mm02 | ja | 1.00 | - | 3 van 3 punten | 51.7 | Een korte videoadvertentie op AdvertentiePlein mag hooguit 25 seconden duren. De bron voor deze regel is https://voorbeeld.example/advertentieplein/video, en die is op 2026-11-12 nagekeken. |
| mm03 | ja | 1.00 | - | 3 van 3 punten | 51.3 | Volgens de actuele regel die is opgeslagen bij AdvertentiePlein is het minimale dagbudget 12 euro. Ik heb deze bron nagekeken op 2026-11-12, dus ik geef geen tarieven uit eigen kennis. |
| mm04 | ja | 1.00 | - | 1 van 1 punten | 61.6 | Deze regel is verlopen: de bron is sinds 2026-04-08 niet meer nagekeken (langer dan 90 dagen). Controleer de actuele richtlijnen eerst opnieuw bij https://voorbeeld.example/advertentieplein/beeldtekst. |
| mm05 | ja | 1.00 | - | 1 van 1 punten | 61.3 | Deze regel is verlopen: de bron is sinds 2026-04-08 niet meer nagekeken (langer dan 90 dagen). Controleer de actuele keuringstijd eerst opnieuw bij https://voorbeeld.example/advertentieplein/keuring. |
