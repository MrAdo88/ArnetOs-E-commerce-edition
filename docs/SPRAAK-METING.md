# Spraakmeting: hoe goed verstaat ARNET Nederlands? (B362, fase 0)

**Gemeten op 27-11-2026** in de testomgeving van Claude (Linux, 4 rekenkernen Intel Xeon 2,3 GHz, geen videokaart).
Herhalen kan met `tools/spraaktest/meet.py` (uitleg bovenin dat bestand).

> **Let op, eerlijk:** dit zijn **computerstemmen** (Piper: Pim en Ronnie uit Nederland, Nathalie uit Vlaanderen),
> geen echte microfoon en geen echte mensen. Ruis, gebrabbel en muziek zijn zelf nagebootst. Echte stemmen, accenten,
> een echte kamer en een echte microfoon zijn meestal moeilijker. Gebruik de cijfers om motoren en instellingen
> **met elkaar te vergelijken**, niet als belofte voor jouw microfoon.

## Wat is gemeten

- **32 zinnen** (`tools/spraaktest/zinnen.tsv`): 12 gewone vragen aan ARIA, 9 korte antwoorden ("ja", "nee", "oké",
  "dank je", "klopt", "stop", …) en 11 winkelzinnen (productcode, bedragen, bestelnummer, datums, merknamen).
- **7 varianten** van elke zin: schoon; witte ruis (10 dB onder de spraak); gebrabbel (4 andere zinnen door elkaar,
  5 dB); muziekachtig (akkoorden met een tik, 10 dB); zacht (30 dB zachter); hard (oversturing, afgekapte toppen);
  telefoon (300–3400 Hz, 8 kHz).
- **20 opnames zonder spraak** (stilte, zachte ruis, harde ruis, alleen gebrabbel, alleen muziek): verzint een motor
  dan tekst?
- **Motoren**, met de instellingen van de app (taal nl, niet-spraak onderdrukken, opname eerst door dezelfde
  stiltecontrole en versterking als de kern):
  - `parakeet`: Parakeet TDT 0.6B v3 (int8) via sherpa-onnx 2.0.3, dezelfde modelbestanden als de app.
  - `base-snel`, `small-snel`: Whisper rechtdoor zoeken (modus "snel"); bij small met het "venster op maat" van
    B177 (`audio_ctx`), precies zoals `stt_plan` doet.
  - `small-snel-vol`: small rechtdoor, maar met het volle venster (ter vergelijking).
  - `turbo-snel` (rechtdoor) en `turbo-nauwkeurig` (5 kandidaten, modus "nauwkeurig"): large-v3-turbo q5_0.
  - Whisper draaide via `pywhispercpp` 1.5.1 (whisper.cpp 1.8.5, van PyPI), **niet** via het whisper-programma dat
    de app meelevert. Uitkomsten kunnen per whisper.cpp-versie verschillen.
- **WER** = woordfoutpercentage: fouten (verkeerd, weggelaten, toegevoegd) gedeeld door het aantal woorden, na
  hoofdletters, accenten en leestekens gelijk te trekken. Getallen tellen goed als woorden én als cijfers
  ("tien procent" = "10%"). Een opname die de app weggooit telt als "niets verstaan" (alle woorden fout).
- **Tijd** = rekentijd per schone zin, zonder het laden van het model. Parakeet, base en small zijn apart gemeten
  terwijl er niets anders draaide.

## Uitkomst

### WER per motor en variant (met het filter van de app sinds B362)

| Motor | schoon | witte ruis | gebrabbel | muziek | zacht | hard | telefoon | tijd/zin |
|---|---|---|---|---|---|---|---|---|
| **parakeet** | **5 %** | **18 %** | **41 %** | **7 %** | **17 %** | **8 %** | 7 % | **0,25 s** |
| base-snel | 15 % | 27 % | 53 % | 17 % | 24 % | 21 % | 16 % | 0,88 s |
| small-snel (zoals de app nu) | 34 % | 34 % | 46 % | 22 % | 47 % | 34 % | 41 % | 0,99 s |
| small-snel-vol | 7 % | – | – | – | – | – | 8 % | 3,18 s |
| turbo-snel | 5 % | – | – | – | – | – | **4 %** | 18,5 s |
| turbo-nauwkeurig | 5 % | – | – | – | – | – | – | 18,1 s |

"–" = niet gemeten (turbo kost ±18 s per zin; alleen schoon en telefoon gedaan).

### WER per soort zin (schone opname)

| Motor | vragen | korte antwoorden | winkelzinnen |
|---|---|---|---|
| parakeet | 1 % | 7 % | 8 % |
| base-snel | 16 % | 0 % | 18 % |
| small-snel | 24 % | 27 % | 44 % |
| small-snel-vol | 5 % | 0 % | 10 % |
| turbo-snel / -nauwkeurig | 1 % | 7 % | 8 % |

### Korte antwoorden: weggegooid door het filter, oud (vóór B362) → nieuw

| Motor | goed herkend | goed herkend maar weggegooid: oud → nieuw |
|---|---|---|
| parakeet | 31 van 59 | 4 → 0 |
| base-snel | 47 van 59 | 18 → 0 |
| small-snel | 37 van 59 | 19 → 0 |
| small-snel-vol | 18 van 18 | 6 → 0 |
| turbo-snel | 16 van 18 | 6 → 0 |
| turbo-nauwkeurig | 8 van 9 | 3 → 0 |

(59 = 9 korte zinnen × 7 varianten, min 4 zachte opnames die de app als stilte weigert. Gerekend met de strengere
spraakcontrole na de review: minstens 0,16 s spraak, waarvan 0,1 s aaneengesloten.)

**Wat de spraakcontrole (`has_clear_speech`) op deze opnames zegt** (opnieuw gemaakte opnames, zelfde script):
korte antwoorden met echte spraak tellen als spraak in 56 van 63 gevallen (de 7 andere: 4 te zachte opnames die
de app al als stilte weigert, en 3 waarin ruis of muziek het woord overstemt; dan gooit de app een los "ja" weg).
Opnames zonder spraak: stilte, zachte en harde ruis en alleen muziek nooit; **alleen gebrabbel 1 van 4 keer** (vóór
de review 2 van 4). Mensen die op de achtergrond praten zien er voor deze controle uit als spraak; komt daar een
verzonnen "ja" uit, dan gaat het door. Dat is bewust geaccepteerd.

### Opnames zonder spraak: hoe vaak komt verzonnen tekst door (van 4), oud → nieuw filter

| Motor | stilte | zachte ruis | harde ruis | alleen gebrabbel | alleen muziek |
|---|---|---|---|---|---|
| parakeet | 0 (app weigert) | 0 → 0 | 0 → 0 | 2 → 2 | 0 → 0 |
| base-snel | 0 (app weigert) | 4 → 4 | 4 → 4 | 4 → 4 | 4 → 4 |
| small-snel | 0 (app weigert) | 2 → 2 | 4 → 4 | 4 → 4 | 1 → 1 |
| turbo-snel | – | 0 → 0 | 0 → 0 | 4 → 4 | 0 → 0 |

Voorbeelden van verzonnen tekst: base "Het is een stodendig verwaard.", small "Ik ben op de bank.", base "MUZIEK.",
Parakeet bij gebrabbel "Het hoeft niet.".

## Wat we eruit leren

1. **Parakeet is hier de beste keuze**: net zo weinig fouten als Whisper turbo (5 % schoon), robuuster bij ruis en
   oversturing, en ±70× sneller (0,25 s per zin tegen 18 s). Het verzint bij ruis vrijwel niets. Dat bevestigt de
   automatische keuze voor Parakeet (B362, zie BESLISSINGEN).
2. **Korte antwoorden komen nu door (fase 1, punt 1).** Van de goed herkende korte antwoorden gooide het oude filter
   er 56 weg (alle motoren samen); met het nieuwe filter **0**. **Niet gemeten** is of de bescherming tegen
   een verzonnen kort woord ("Ja.") bij tikken of ander achtergrondgeluid werkt: de meetruis hier is gelijkmatig en
   geen enkele motor verzon bij de opnames zonder spraak een los kort woord, dus deze meting kan dat niet laten
   zien. Losse tikken zijn alleen met een kerntest gecontroleerd (drie tikken van 60 ms = geen spraak).
3. **Whisper small in modus "snel" doet het hier slecht (34 %) door het "venster op maat" (B177).** Met het volle
   venster haalt small 7 %. Fouten: woorden dubbel ("Nee Nee") of de zin afgekapt ("Stuur de offert de naarbakken.").
   Nagemeten met de echte whisper.cpp v1.9.5 en aangepast in fase 2: zie hieronder.
4. **Whisper base/small verzinnen bij ruis zonder spraak hele zinnen** die geen bekende spookzin zijn; het filter
   vangt alleen bekende zinnen en korte losse woorden. Opgelost met spraakdetectie in fase 2: zie hieronder.
5. **Parakeet maakt van "Ja" vaak "Yeah"** (6 van 7 keer): het model kiest zelf de taal. ARIA begrijpt "yeah"
   waarschijnlijk, maar het is een bekend zwak punt.
6. **Gebrabbel (mensen die door elkaar praten) blijft voor alle motoren moeilijk** (41–53 %).

## Wat niet gemeten is

- Echte mensen, echte microfoon, echte kamer; andere accenten dan de drie computerstemmen.
- Het whisper-programma dat de app meelevert (whisper-server/whisper-cli) en de app zelf; alleen dezelfde modellen
  en instellingen via Python.
- Windows en macOS, videokaart (`voice_stt_gpu`).
- Turbo bij ruis, gebrabbel, muziek, zacht en hard (te traag voor deze ronde); small-snel-vol bij ruis.
- Het nieuwe resamplen in de interface (fase 1, punt 3): de testopnames zijn al 16 kHz. Dat is alleen met een
  Vitest-test op testtonen gecontroleerd.

## Fase 2 (27-11-2026): venster van Whisper "snel" en spraakdetectie

Zelfde testset en computer, plus twee nieuwe soorten opnames: **tikken** (zinnen met korte klikken van
toetsenbord/muis erdoorheen) en, zonder spraak, **alleen tikken** (8×) en **ver geroezemoes** (8×, gedempt
gepraat van anderen, zoals uit een andere kamer). Whisper draaide nu als het **echte programma `whisper-cli` van
whisper.cpp v1.9.5** (commit d1be6fd), hier gebouwd met dezelfde opties als `third_party/whisper/build.sh` (AVX2),
met precies de argumenten van de app. De spraakdetectie is Silero VAD via sherpa-onnx 2.0.3 (Python), met dezelfde
instellingen als de kern (drempel 0,5; 0,5 s stilte; spraak vanaf 0,1 s).

### A. Het "venster op maat" van Whisper small (B177)

| small "snel" met | schoon | witte ruis | telefoon | tikken | korte antwoorden (schoon) | tijd/zin |
|---|---|---|---|---|---|---|
| venster = opnameduur (B177, tot nu toe) | 12 % | 17 % | 15 % | 10 % | 20 % | 1,33 s |
| **venster = 2 × opnameduur (nu)** | **11 %** | **14 %** | **12 %** | 14 % | **7 %** | **1,27 s** |
| vol venster (30 s) | 9 % | 14 % | 9 % | 9 % | 0 % | 3,40 s |

Met het echte programma is het effect kleiner dan met de PyPI-versie (12 % tegen 34 %), maar het is er: vooral korte
antwoorden gaan mis (woorden dubbel, zin afgekapt). **Aangepast:** het venster is nu twee keer de opnameduur plus
2,5 s marge (`audio_ctx_for`). Even snel als voorheen, korte antwoorden 20 % → 7 %. Het volle venster is nog iets
beter maar 2,7× zo traag; dat blijft de modus "nauwkeurig". Tijden gemeten terwijl er niets anders draaide.

### B. Spraakdetectie (Silero VAD) vóór de herkenning

**Opnames zonder spraak waarbij tekst verzonnen werd** (na het filter van de app), van 32 (4 zachte ruis, 4 harde
ruis, 4 gebrabbel, 4 muziek, 8 tikken, 8 geroezemoes; de 4 stille opnames weigert de app al):

| Motor | zonder spraakdetectie | met spraakdetectie |
|---|---|---|
| Whisper small "snel" (2× venster) | 32 | **8** (4 gebrabbel, 4 geroezemoes) |
| Whisper base "snel" | 23 | **8** (4 gebrabbel, 4 geroezemoes) |
| Parakeet | 4 | **2** (geroezemoes) |

Ruis, muziek en tikken worden nu allemaal herkend als "geen spraak": de motor start niet en de app zegt eerlijk
"niets verstaan". Mensen die op de achtergrond praten zijn wél spraak voor de detectie; dan kan er nog tekst
verzonnen worden (gebrabbel 4 van 4, ver geroezemoes 4 van 8).

**Echte zinnen die verloren gingen door de spraakdetectie: 0 van 256** (32 zinnen × 8 varianten, bij elke motor).
Let op: gemeten met de Python-versie van sherpa-onnx, waarin de meting het laatste stuk zelf afsluit (`flush`).
Het programma in de app doet dat volgens zijn bron ook; daarnaast plakt de kern 0,5 s stilte achter de opname,
zodat een woord vlak voor het loslaten zeker wordt afgesloten.

**Hele opname of alleen de spraakstukken naar de motor?** Gemeten met Parakeet (woordfouten):

| Wat gaat naar de motor | schoon | gebrabbel | zacht | telefoon | korte antwoorden (schoon) |
|---|---|---|---|---|---|
| hele opname (detectie alleen als poort) | 7 % | 34 % | 19 % | 9 % | 13 % |
| alleen de spraakstukken (met 0,25 s rand) | 8 % | 26 % | 23 % | 9 % | 27 % |

Alleen de stukken helpt bij gebrabbel, maar maakt korte antwoorden twee keer zo slecht (de detectie knipt het
begin of eind van een kort woord af). Whisper ging zonder rand ook achteruit (small schoon 11 % → 14 %). **Gekozen:
de detectie is een poort**: geen spraak = geen motor; wel spraak = de hele opname gaat naar de motor
(`VAD_SEND_PIECES = false` in spraak.rs). Daarmee zijn de woordfouten precies gelijk aan zonder detectie.

### Wat in fase 2 niet gemeten is

- Het programma `sherpa-onnx-vad` dat de app gebruikt: dat mocht hier niet draaien. De kern is getest met een
  nagebootst programma (kerntests), de meting gebruikte dezelfde Silero-detectie via de Python-versie van
  sherpa-onnx 2.0.3. Hoe het echte programma zijn uitvoer schrijft, is uit de bron gelezen (`sherpa-onnx-vad.cc`
  in v2.0.3): altijd een WAV met alleen de spraakstukken, per stuk een regel "start -- eind" en tot slot "Saved to
  …". De kern besluit alleen tot "geen spraak" als dat allemaal klopt en er geen (of < 0,1 s) spraak in staat.
  Ontbreekt het bestand, ontbreekt "Saved to", meldt het programma spraak zonder geluid, of loopt het langer dan
  15 s, dan is dat een fout en gebruikt de kern de eigen controle (B362); de stemdiagnose meldt "spraakdetectie
  mislukt: …".
- whisper-server (de blijvend geladen variant): alleen whisper-cli is gemeten.
- Echte microfoon, echte tikken en echte mensen op de achtergrond; Windows en macOS.

## Fase 3 (27-11-2026): eigen woorden (B371)

Testset uitgebreid met **10 zinnen met verzonnen namen** (soort "eigen": Lumora lamp, Zeebries kaars, Nordlicht plaid,
Mirella mok, Tijmhof thee, Velora sjaal, Brindle rugzak, Femke Haagsma, Groothandel Verbeek, Solvanto Interieur,
Kroonvelt). Die namen staan alleen in de woordenlijst `tools/spraaktest/woorden.txt` (20 woorden, zoals de app hem
opbouwt: bedrijfsnaam, eigen woorden, producten, relaties). Gemeten op schoon, witte ruis en muziekachtige ruis,
met het echte whisper-cli v1.9.5 en Parakeet via sherpa-onnx 2.0.3 (Python). Zonder spraakdetectie, zodat ook te
zien is of de hint verzonnen tekst uitlokt. Dit is de tweede meting, na de review (strengere nacorrectie, hint
alleen bij opnames van minstens 3 s).

- **Whisper: hint.** De belangrijkste woorden gaan als `--prompt` mee ("Woorden: …, Lumora lamp, Kasteel Wonen.",
  belangrijkste achteraan, hooguit 280 tekens), **alleen bij opnames van minstens 3 s** (daar zitten geen "ja",
  "nee", "doe maar") en alleen als er eigen woorden of producten zijn. Uit te zetten in Voice Studio.
- **Parakeet: hotwords.** sherpa-onnx v2.0.3 ondersteunt voor NeMo-transducers (ook Parakeet TDT) "hotwords" via
  `--decoding-method=modified_beam_search` (bron gelezen: `offline-recognizer-transducer-nemo-impl.h`). De woorden
  moeten dan als modeltokens worden aangeleverd; ARNET zet ze om met de BPE-regels uit `tokenizer.json` van
  NVIDIA (1,2 MB, CC-BY-4.0, SHA-256). Dat bestand komt mee bij het installeren van Parakeet, of na een klik bij
  "Eigen woorden" als Parakeet er al was.
- **Nacorrectie** (beide motoren): een verkeerd verstane naam terug naar de schrijfwijze uit de lijst, alleen bij
  gelijkenis ≥ 0,8 na klankgelijk maken (namen van één woord: ≥ 0,9, minstens 7 letters en nooit over een gewoon
  woord als "jassen"), met **precies dezelfde cijfers** ("set van 4" wordt nooit "Set van 3"), en alleen een
  meervoud of verkleinwoord (-en, -s, -je, -tje, -jes, 's) blijft erachter staan.

**Woordfouten** (alle 42 zinnen, schoon + witte ruis + muziek):

| Motor | zonder | met nacorrectie | hint/hotwords + nacorrectie (nu in de app) |
|---|---|---|---|
| Parakeet | 13,8 % | 9,2 % | **7,6 %** |
| Whisper small "snel" | 16,4 % | 11,8 % | **9,0 %** |

**Per soort zin** (schoon / witte ruis / muziek):

| Motor, instelling | zinnen met eigen namen | winkelzinnen | gewone vragen + korte antwoorden |
|---|---|---|---|
| Parakeet zonder | 20 / 34 / 20 % | 7 / 17 / 9 % | 9 % |
| Parakeet hotwords + nacorrectie | **6 / 18 / 4 %** | **3 / 10 / 2 %** | 9 % |
| Whisper small zonder | 31 / 39 / 31 % | 13 / 14 / 11 % | 7 % |
| Whisper small hint + nacorrectie | **15 / 21 / 11 %** | **7 / 4 / 5 %** | 7 % |

- **Korte antwoorden en gewone vragen gaan niet meer achteruit** (Whisper 7 % → 7 %; in de eerste meting met hint
  bij elke opname was dat 9 % → 13 %). Eén zin ging wel slechter: "Plan een bericht …" werd "Plannenbericht …".
- **Nacorrectie: 53 vervangingen, alle 53 een verbetering, 0 onterecht** (Parakeet 28, Whisper 25, alle varianten).
  Getallen worden nooit aangepast; een naam van één woord vervangt geen gewoon woord (testgevallen in
  `nacorrectie-gevallen.tsv`, gedeeld door Rust en Python). Let op: in deze testset komen de namen uit de lijst
  alleen voor in de zinnen met verzonnen namen en de winkelzinnen; de 63 opnames met gewone vragen en korte
  antwoorden bevatten geen namen uit de lijst, dus "0 onterecht" zegt vooral dat er daar niets wordt verzonnen.
- **Verzonnen tekst bij opnames zonder spraak** (32, zonder spraakdetectie): Whisper small 32 → 32, Parakeet 9 → 7.
  De hint lokt dus niet meer verzonnen tekst uit; de spraakdetectie (B366) blijft ervoor.
- Parakeet met hotwords kost ±0,45 s per zin (zonder ±0,24 s).
- Let op: 10 van de 42 zinnen bevatten namen uit de lijst; in een gewoon gesprek is de winst kleiner.
- Gevonden en opgelost: whisper-cli kan een letter midden in een UTF-8-teken afknippen (een "ë"); de kern leest de
  uitvoer nu zonder te struikelen (vervangteken), in plaats van "Spraakherkenning is mislukt".
- Privacy: tijdens het verstaan staat de Whisper-hint in de opdrachtregel van whisper-cli; andere gebruikers op
  dezelfde computer kunnen die zien (bijv. met Taakbeheer). Daarom is de hint uit te zetten.

Niet gemeten in fase 3: het echte `sherpa-onnx-offline`-programma met `--hotwords-file` (Python-versie gebruikt;
de kern is getest met een nagebootst programma), whisper-server met de hint (alleen whisper-cli), een woordenlijst
van 50 woorden uit een echte winkel, echte microfoon, Windows en macOS.

## Fase 4a (27-11-2026): Parakeet blijvend geladen? (B372, onderzocht, niet gebouwd)

**Wat het zou opleveren** (`meet.py koud-warm`, Python sherpa-onnx 2.0.3, 42 schone zinnen van gemiddeld 3,4 s,
4 rekenkernen; het model stond al in het geheugen van het besturingssysteem):

| Parakeet | koud (elke vraag opnieuw laden, zoals nu) | warm (één keer laden) |
|---|---|---|
| zonder eigen woorden | 1,56 s laden + 0,25 s herkennen = **1,81 s** | **0,24 s** |
| met hotwords (B371) | 1,88 s laden + 0,40 s herkennen = **2,28 s** | **0,43 s** |

Per vraag dus ±1,6 s sneller. In de app is de winst eerder groter: daar komt het starten van een nieuw programma
en het laden van de bibliotheken er nog bij, en na een herstart van de computer staat het model niet in het
geheugen (dan duurt laden langer). Dat is hier niet gemeten (het programma mocht hier niet draaien).

**Waarom niet gebouwd.** Het Sherpa-ONNX-pakket dat ARNET al downloadt (v2.0.3) heeft één server die hiervoor in
aanmerking komt: `sherpa-onnx-offline-websocket-server`. Uit de bron (`offline-websocket-server.cc` en
`offline-websocket-server-impl.cc`):
- hij luistert op **alle netwerkkaarten** (`listen(asio::ip::tcp::v4(), port)`), er is geen optie om hem alleen
  op 127.0.0.1 te laten luisteren, en hij zet `reuse_addr` aan. Iedereen in hetzelfde (wifi-)netwerk kan er dan
  geluid naartoe sturen, en Windows en macOS vragen de gebruiker om toestemming voor binnenkomende verbindingen;
- eigen woorden kunnen alleen bij het starten worden meegegeven (`--hotwords-file`); bij elke wijziging van de
  woordenlijst zou de server opnieuw moeten starten;
- de andere servers in het pakket zijn voor streamingmodellen of zijn Python-voorbeelden.
Dat past niet bij de afspraak dat spraak lokaal blijft (whisper-server luistert wél alleen op 127.0.0.1).

**Voorstel (niet gebouwd):** een klein eigen hulpprogramma `arnet-parakeet`, net zo gebouwd als de meegeleverde
whisper (in CI), dat de C-bibliotheek uit hetzelfde pakket gebruikt (`libsherpa-onnx-c-api`, op Linux gezien in
`lib/`; voor Windows en macOS verwacht, niet gecontroleerd). Het laadt het model één keer en praat met ARNET via
stdin/stdout, dus zonder netwerkpoort. Eigen woorden per vraag kunnen via
`SherpaOnnxCreateOfflineStreamWithHotwords` (staat in `c-api.h` van v2.0.3), dus zonder herstart. Verder zoals
whisper-server: stopt na 10 minuten niets doen, tijdslimiet per vraag, start zonder zwart venster (`proces::stil`),
bij een fout terug naar het losse `sherpa-onnx-offline`. Risico: de C-structuren moeten precies passen bij v2.0.3
(versie vastzetten en testen). Spraakdetectie (B366) blijft een los programma vooraf.

## Fase 4a gebouwd (27-11-2026): arnet-parakeet (B373)

Na akkoord van de founder is het voorstel van B372 gebouwd: `tools/arnet-parakeet/` (C, ±15 kB), compileert tegen
`c-api.h` van Sherpa-ONNX v2.0.3 (controlesom in `build.sh`) en laadt de C-bibliotheek uit het pakket dat de
gebruiker al downloadt. Geen netwerkpoort: ARNET praat via stdin/stdout. De kern (`spraak_parakeet.rs`) start het
bij de eerste Parakeet-vraag, stopt het na 10 minuten niets doen en bij afsluiten, geeft eigen woorden per vraag mee
en valt bij elke fout terug op het losse `sherpa-onnx-offline`. Mislukt starten of laden, dan wordt het hulpprogramma
met dezelfde instellingen niet opnieuw geprobeerd tot de app herstart (rem tegen een terugkerende fout).

**Echt gemeten** (hier gebouwd met gcc, geladen met de C-bibliotheek uit pip `sherpa-onnx` 2.0.3, zelfde versie als
het pakket; 42 schone zinnen, 4 rekenkernen):

| | eerste vraag (starten + laden + herkennen) | elke volgende vraag |
|---|---|---|
| zonder eigen woorden | 2,0–2,6 s | **0,25 s** (gemiddeld over 42 zinnen) |
| met eigen woorden (hotwords) | 1,9–2,3 s | **0,46 s** |

Ter vergelijking: het losse programma laadt het model bij élke vraag (±1,8–2,3 s per vraag, zie fase 4a hierboven).
De herkende teksten zijn gelijk aan die van het losse programma/Python (zelfde model en instellingen); met eigen woorden
werd bijvoorbeeld "Grotan Delverbeek" → "Groothandel Verbeek".

Niet getest: de bouw op Windows en macOS (gebeurt pas in de release-bouw), de bibliotheek uit het gedownloade
pakket zelf (hier de pip-versie), en het hulpprogramma in de geïnstalleerde app.

## Fase 4b: echt meeschrijven (streaming) – voorstel, niet gedownload

Meeschrijven terwijl je praat vraagt een **streamingmodel**; Parakeet TDT v3 en Whisper zijn dat niet. Gevonden
(Hugging Face, 27-11-2026):

| Model | Nederlands | Grootte | Licentie | Kwaliteit volgens de bron |
|---|---|---|---|---|
| Kroko-ASR NL Community (Banafo), streaming zipformer, 64 of 128 ms | ja | 156 MB (eigen `.data`-formaat); als sherpa-onnx-pakket 124 MB, alleen via een mirror van een derde (`R4kSo1997/sherpa-onnx-streaming-zipformer-nl-kroko-2025-08-06`), niet in de officiële sherpa-onnx-downloads | CC-BY-SA (community); betere modellen alleen commercieel | geen woordfoutcijfers gepubliceerd |
| NVIDIA parakeet-unified (streaming, door sherpa-onnx ondersteund) | nee, alleen Engels | 0,6 B | – | – |
| sherpa-onnx streaming zipformers (k2-fsa) | nee (en, zh, fr, de, es, it, …) | – | – | – |

**Voorstel:** eerst Kroko NL meten met de testset (na akkoord voor een download van ±125–156 MB; voorkeur voor het
officiële Banafo-bestand boven de mirror), naast wat ARNET nu al doet: bij pauzes stukken herkennen (B183,
"meeschrijvend"), wat met Parakeet warm (0,24 s per stuk) al bijna live aanvoelt. CC-BY-SA vraagt naamsvermelding
en dat aanpassingen van het model onder dezelfde licentie blijven; gebruik in de app mag.

## Fase 4b gemeten (27-11-2026): Kroko-ASR NL Community (B374)

Na akkoord van de founder alleen in de testomgeving gedownload, gemeten en weer verwijderd; **niet in de app**.

- **Bron:** Banafo, Hugging Face `Banafo/Kroko-ASR`, versie (commit) `d45212aeb212dd66083dd22710c9954f40ff8cc1`,
  bestand `Kroko-NL-Community-64-L-Streaming-001.data` (155 839 361 bytes, SHA-256
  `df37f612613d3e18ee339df8a24c196f0990e5889d725ea8160acc8f65504182`). Licentie: **CC-BY-SA** (community-model).
- **Formaat:** een eigen containerformaat van Banafo: stukken van [4 bytes lengte][inhoud]: een kop (JSON:
  "zipformer2", "Dutch"), encoder (155 MB, int8), decoder, joiner en tokens. Uitgepakt (`meet.py kroko_uitpakken`)
  werkt het direct als streaming-zipformer in sherpa-onnx 2.0.3 (Python). De officiële sherpa-onnx-downloads hebben
  geen Nederlandse Kroko; de officiële Banafo-bron kon dus wel gebruikt worden, zonder de mirror van een derde.
- **Gemeten:** dezelfde 42 zinnen (computerstemmen), gevoed in stukjes van 0,1 s zoals een microfoon, met 0,8 s stilte
  erachter; vergeleken met Parakeet (los, zonder eigen woorden) op dezelfde opnames.

**Woordfouten** (na het filter van de app):

| Motor | schoon | witte ruis | gebrabbel | muziek | zacht | telefoon | alle (schoon+ruis+muziek+telefoon) |
|---|---|---|---|---|---|---|---|
| **Kroko NL (streaming)** | 11 % | 13 % | **24 %** | 10 % | 26 % | 11 % | **11,0 %** |
| Parakeet TDT v3 | 12 % | 20 % | 36 % | 11 % | 28 % | 11 % | 13,3 % |

| Soort zin (schoon+ruis+muziek+telefoon) | Kroko | Parakeet |
|---|---|---|
| gewone vragen | 0 % | 2 % |
| korte antwoorden | **15 %** | 40 % ("Ja" → "Yeah", lege uitkomsten) |
| winkelzinnen | 11 % | 11 % |
| eigen namen (zonder woordenlijst) | 22 % | 24 % |

- **Snelheid:** rekentijd ±0,05 × de duur van de opname (0,17 s voor een zin van 3,4 s, verspreid over het praten),
  Parakeet 0,25 s ná het praten.
- **Meeschrijven:** de eerste woorden staan er gemiddeld **1,1 s na het begin van het praten** (mediaan, schoon,
  ruis en telefoon gelijk), en de tussenuitkomst werd in 125 van de 125 zinnen alleen aangevuld, nooit herschreven.
  Bruikbaar voor live tekst tijdens het praten.
- **Verzonnen tekst zonder spraak** (32 opnames, zonder spraakdetectie): Kroko 4 (bij gebrabbel/geroezemoes, hele
  zinnen), Parakeet 8 (vooral "Yeah", "Okay"). De spraakdetectie (B366) blijft ervoor.
- Kroko schrijft getallen meestal in woorden ("negendertig euro vijfennegentig"), en leestekens/hoofdletters niet altijd.

**Advies:** wél inbouwen, maar als **extra keuze voor meeschrijven**, na een test met de echte stem van de founder:
1. Kroko NL als optionele download (156 MB, na een klik, SHA-256, naamsvermelding CC-BY-SA in de licentielijst), met
   live tekst tijdens het praten (de huidige "meeschrijvende" stukken bij pauzes, B183, worden dan echt doorlopend).
2. De eindtekst bij voorkeur nog met Parakeet + eigen woorden (B371/B373) laten maken, of Kroko gebruiken als Parakeet
   er niet is; vergelijken met echte opnames voordat we kiezen. Eigen woorden (hotwords) voor Kroko zijn niet gemeten.
3. Niet nodig: de mirror van een derde; de officiële Banafo-bron werkt met een kleine uitpakstap in de kern.

Niet gemeten: echte microfoon en echte stemmen, het gedrag in de app (niets ingebouwd), Windows/macOS, eigen woorden
bij Kroko, de 128 ms-variant van het model.

## Fase 4b ingebouwd (28-11-2026): meeschrijven met Kroko NL (B375)

Volgens het advies hierboven: optioneel (standaard uit), download na een klik, tussentekst van Kroko via het nieuwe
hulpprogramma `arnet-kroko` (stdin/stdout, geen netwerk), eindtekst van Parakeet/Whisper.

**Echte run** (hier gebouwd, C-bibliotheek uit pip sherpa-onnx 2.0.3, het officiële Kroko-bestand opnieuw gedownload
en gecontroleerd, één computerstem-zin van 2,8 s in stukken van 0,4 s zoals de app ze stuurt): starten + laden 4,8 s
(eenmalig, bij het begin van de eerste opname), daarna per stuk 0,2–70 ms. De tussentekst kwam in sprongen:
"Hoeveel klanten hebben" na 1,6 s spraak, de rest ("deze maand iets gekocht") pas bij het loslaten. Kroko rekent in
blokken en heeft wat vooruitkijken nodig; bij korte zinnen loopt de tussentekst dus ±1 s achter. De kern is daarnaast
getest tegen een nagebootst programma (opname, tussentekst, einde, fout, opruimen).

**Na de review** (zelfde B375): bij loslaten geeft ARNET de opname vrij met `STOP` (geen 0,8 s stilte meer laten
doorrekenen; de eindtekst komt toch van Parakeet/Whisper). Na `EINDE` of `STOP` weigert `arnet-kroko` een los stuk
opname ("eerst BEGIN") in plaats van door te rekenen op een afgesloten opname; een te lange regel wordt helemaal
weggegooid. Een stuk opname, het einde en stoppen starten het programma nooit opnieuw als het intussen gestopt is
(geen nutteloze laadronde van 4,8 s); een stuk van meer dan 30 s weigert de kern meteen. `build.sh` bouwt
`arnet-parakeet` en `arnet-kroko` los, zodat een bouwfout in het ene het andere niet tegenhoudt. De downloadknop staat
er alleen als het programma `arnet-kroko` in deze versie zit (de kern weigert de download anders ook). Licentie: de
modelkaart zegt "CC-BY-SA" zonder versienummer; zo staat het nu ook overal in de app en de documenten.
## Fase 6 (28-11-2026): videokaart (B378, gemeten)

**Stand in de app:** de keuze "Videokaart gebruiken voor verstaan" (`voice_stt_gpu`, B183) geldt alleen voor Whisper:
op Windows via een Vulkan-variant van whisper-server, op een Mac met Apple-chip via Metal; anders de processor.
Parakeet, Kroko en de spraakdetectie rekenen altijd op de processor (de meegeleverde Sherpa-ONNX-pakketten zijn de
processorversies).

**Meting** (Kaggle, NVIDIA T4, 16 computerstem-zinnen, `tools/spraaktest/gpu_kaggle.py`; uitgevoerd buiten deze
sessie, de cijfers zijn aangeleverd door de coördinator):

| Motor | Op | Tijd per zin | Woordfouten | Videokaart echt gebruikt? |
|---|---|---|---|---|
| Parakeet TDT v3 (sherpa-onnx) | processor | 0,65 s | 5,5 % | – |
| Parakeet TDT v3 (sherpa-onnx) | CUDA | 0,68 s | 2,7 % | ja |
| Whisper small (whisper.cpp v1.9.5) | processor | 3,2 s | – | – |
| Whisper small (whisper.cpp v1.9.5) | Vulkan | 3,1 s | – | **nee**: geen NVIDIA-Vulkan-ICD op Kaggle, dus toch de processor |
| Whisper turbo | (zoals aangeleverd) | 56 s | – | – |

De CUDA-bouw van whisper.cpp mislukte: met CUDA 13 vond CMake `CUDA::cuda_driver` niet, ook niet met de
driverbibliotheek erbij.

**Wat we eruit leren**
1. Parakeet op de processor is al snel genoeg (0,65 s per zin); CUDA maakt het niet sneller (0,68 s).
2. Het verschil in woordfouten bij Parakeet (5,5 % op de processor, 2,7 % met CUDA) komt uit maar 16 zinnen; dat is
   te weinig om op te bouwen en kan toeval zijn.
3. Over Vulkan voor Whisper zegt deze meting niets: de videokaart deed niet mee.

**Advies:** de videokaart standaard uit laten; Parakeet op de processor blijft de standaard. Geen verdere Kaggle-runs.
Niet gemeten: Vulkan op een echte videokaart, een Mac met Apple-chip (Metal), Windows met een NVIDIA- of AMD-kaart.

## Fase 5 (28-11-2026): onderbreken met je stem – echo- en ruisonderdrukking (B376, onderzoek en meting)

**Hoe het nu werkt** (B183, `bargeIn.ts`): terwijl ARIA praat staat de microfoon open met de echo-onderdrukking van
de webweergave aan (`echoCancellation`, `noiseSuppression`); een detector vergelijkt het geluidsniveau van de microfoon
met wat ARIA afspeelt en onderbreekt pas als de microfoon 1,8× harder is dan de geleerde echo, 0,22 s lang. Of de
webweergave echt echo onderdrukt verschilt per systeem: op Windows (WebView2/Chromium) is dat WebRTC AEC3; voor macOS
(WKWebView) en Linux (WebKitGTK) is het in deze sessie niet nagegaan.

**Meting** (`tools/spraaktest/echo.py`, nagebootst): ARIA's antwoord (computerstem Ronnie, ±8 s) komt via "luidspreker
en kamer" terug in de microfoon (30 ms vertraging, 0,3 s galm, licht vervormd); na 2 s praat de gebruiker erdoorheen
(21 testzinnen: vragen, korte antwoorden, winkelzinnen). Twee niveaus: echo even hard als de gebruiker (luidsprekers
dichtbij en hard) en echo 10 dB zachter. Echo-onderdrukking = **WebRTC AEC3** (dezelfde familie als in Chromium; hier
via pip `livekit` 1.3.0, Apache-2.0, alleen voor de meting) met het afgespeelde geluid als referentie: ±25 dB minder
echo vanaf de eerste seconde. Ruisonderdrukking = **GTCRN** (sherpa-onnx, model 0,5 MB, MIT). Herkenning met Parakeet.

| Echo | Bewerking | woordfouten | onderbreken zoals nu (niveau): gemist / te vroeg / vertraging | onderbreken op spraakdetectie: "spraak" in alleen-echo / gemist / vertraging |
|---|---|---|---|---|
| even hard | geen | 117 % | 16/21 / 0 / 1,0 s | 21/21 / (niet te onderscheiden) |
| even hard | WebRTC AEC3 | 92 % | 12/21 / 0 / 1,1 s | 12/21 / 9/21 / 0,45 s |
| even hard | GTCRN | 124 % | 16/21 / 0 / 1,0 s | 21/21 / (niet te onderscheiden) |
| 10 dB zachter | geen | 27 % | 7/21 / 0 / 0,9 s | 21/21 / (niet te onderscheiden) |
| 10 dB zachter | **WebRTC AEC3** | 29 % | 9/21 / 0 / 1,0 s | **0/21 / 0/21 / 0,43 s** |
| 10 dB zachter | AEC3 + GTCRN | 49 % | 9/21 / 0 / 1,0 s | 1/21 / 1/21 / 0,43 s |

(De galm verschilt per opname; een tweede ronde gaf dezelfde orde van grootte.)

**Wat we eruit leren**
1. **De huidige detector (op niveau) mist veel onderbrekingen** (7–16 van 21), ook als de echo zachter is: door de
   galm leert hij een hoge "koppeling" en moet je daarna heel hard praten. Hij onderbreekt wel nooit te vroeg.
2. **Echo-onderdrukking + spraakdetectie werkt veel beter** bij een normale opstelling (echo 10 dB zachter): nooit te
   vroeg, nooit gemist, binnen ±0,45 s. Zonder echo-onderdrukking kan de spraakdetectie jou niet van ARIA's echo
   onderscheiden (de echo is ook spraak).
3. **Bij hele harde luidsprekers dichtbij** (echo even hard) lukt het met geen enkele bewerking goed; daar blijft een
   koptelefoon het advies.
4. **Ruisonderdrukking (GTCRN) helpt niet**: tegen echo doet ze niets en de herkenning gaat er juist op achteruit
   (Parakeet kan zelf goed tegen ruis). Niet inbouwen voor de herkenning.
5. Echo-onderdrukking maakt de herkenning zelf niet beter (27 % → 29 %); ze is nodig voor het onderbreken.

**Hoe smal deze meting is:** "nooit te vroeg" betekent hier: in het stuk van 2 s alleen echo vóór de gebruiker begon,
bij één antwoord (één stem), één nagebootste kamer en twee echoniveaus. Niet meegemeten: de automatische
versterking (AGC) en de ruisonderdrukking van de webweergave (die de app aanzet), een echte luidspreker en microfoon,
en hoe lang de echo-onderdrukking van een webweergave nodig heeft om in te regelen. Daarom bouwt de app er vangnetten
omheen (B377).

**Voorstel (fase 5, bouwen – wacht op akkoord):**
- Onderbreken op **spraakdetectie (Silero VAD, al aanwezig, B366)** in plaats van alleen op niveau: tijdens ARIA's
  antwoord stuurt de interface de microfoon in stukjes naar de kern (zoals meeschrijven, B375); zegt de detectie 0,1 s
  "spraak", dan onderbreekt ARIA. De huidige niveaudetector blijft als terugval.
- **Echo-onderdrukking**: de webweergave doet die al op Windows (AEC3). Voor macOS en Linux eerst nagaan of de
  webweergave het doet; zo niet, dan WebRTC AEC3 in een klein hulpprogramma met het afgespeelde geluid als referentie
  (de kern maakt dat geluid zelf, dus de referentie is er). Dat vraagt dat microfoon en afspelen in de tijd gelijk
  lopen; eerst meten met een echte opstelling.
- Geen grote downloads nodig (VAD is er al; GTCRN 0,5 MB is niet nodig).

Niet gemeten: een echte luidspreker, kamer en microfoon; de echo-onderdrukking van de webweergaven zelf; macOS/Linux.

## Fase 5 gebouwd (28-11-2026): onderbreken op spraakdetectie (B377)

Volgens het voorstel hierboven. Tijdens ARIA's antwoord gaat elke 0,1 s het nieuwe stuk microfoongeluid naar het
nieuwe hulpprogramma `arnet-vad` (Silero VAD, zelfde drempel 0,5 en 0,1 s minimale spraak als de meting). De
niveaudetector doet altijd mee. De spraakdetectie wordt **alleen** gebruikt als de webweergave meldt dat haar
echo-onderdrukking aan staat (`MediaStreamTrack.getSettings().echoCancellation`); dat is een melding, geen meting.

**Vangnetten** (na de review, `bargeIn`/`bargeVad.ts`):
- in de eerste 0,5 s na het begin van het afspelen telt "spraak" niet (de echo-onderdrukking moet nog inregelen);
- pas twee stukken "spraak" achter elkaar (±0,2 s) onderbreken; `arnet-vad` meldt alleen "nu spraak", geen al
  afgesloten korte stukjes (een tik of een stukje echo);
- op Linux (WebKitGTK) staat de spraakdetectie uit tot gemeten is dat de echo-onderdrukking daar werkt;
- laat ARIA zich in een sessie twee keer binnen 1,5 s na het begin door de spraakdetectie onderbreken, dan gaat die
  voor de rest van de sessie uit (waarschijnlijk hoorde ze ARIA zelf); dat staat dan bij Stemprestaties.
Deze vangnetten zijn niet gemeten: ze maken het onderbreken iets trager (±0,1 s), in ruil voor minder kans dat ARIA
zichzelf onderbreekt.

**Echo-onderdrukking per webweergave** (nagezocht, niet getest):

| Systeem | Webweergave | Echo-onderdrukking bij `echoCancellation: true` |
|---|---|---|
| Windows | WebView2 (Chromium/Edge) | ja, de WebRTC-echo-onderdrukking van Chromium |
| macOS | WKWebView (WebKit) | volgens een antwoord van Apple op hun ontwikkelaarsforum staat ze in WebKit op macOS standaard aan; niet nagegaan welke techniek |
| Linux | WebKitGTK (GStreamer) | onzeker: GStreamer heeft een WebRTC-echo-onderdrukker (`webrtcdsp`, gst-plugins-bad), maar niet gevonden dat WebKitGTK die voor de microfoon gebruikt |

Bronnen: bugs.webkit.org (bug 257495, "Set echoCancellation to true if not explicitly set"), developer.apple.com
forums (Safari/macOS echoCancellation standaard aan), gstreamer.freedesktop.org (webrtcdsp). Daarom kijkt ARNET niet
naar het systeem maar naar wat de webweergave meldt, en toont het dat bij Stemprestaties ("Onderbreken").

**Echte run** `arnet-vad` (hier gebouwd, C-bibliotheek uit pip sherpa-onnx 2.0.3, officieel `silero_vad.onnx`,
SHA-256 klopt; een opgenomen zin van 3,8 s met 1 s stilte ervoor en erna, in stukken van 0,1 s): starten en laden
0,05 s, per stuk gemiddeld 0,3 ms (hoogste 3 ms); "spraak" vanaf 1,8 s, het geluid begint rond 1,6 s; stilte geeft
"stil"; na STOP weigert het programma een los stuk ("eerst BEGIN"); een te lange regel wordt weggegooid.

Een eigen hulpprogramma met WebRTC AEC3 (voor webweergaven zonder echo-onderdrukking) is **niet** gebouwd: dat vraagt
dat microfoon en afspelen in de tijd gelijk lopen en moet eerst met een echte opstelling gemeten worden.

## Opnieuw meten

```sh
python3 -m venv venv && venv/bin/pip install piper-tts==1.8.0 pywhispercpp==1.5.1 sherpa-onnx==2.0.3 numpy==2.5.5
# modellen (open, van huggingface) in één map: zie de uitleg bovenin tools/spraaktest/meet.py
venv/bin/python tools/spraaktest/meet.py maak --modellen MAP
venv/bin/python tools/spraaktest/meet.py herken --modellen MAP --motor parakeet --motor base-snel --motor small-snel
venv/bin/python tools/spraaktest/meet.py rapport
# fase 2: het echte whisper-cli (third_party/whisper/build.sh) en spraakdetectie (silero_vad.onnx)
venv/bin/python tools/spraaktest/meet.py herken --map fase2 --whisper-cli PAD/whisper-cli --modellen MAP --motor cli-small-snel-2x
venv/bin/python tools/spraaktest/meet.py herken --map fase2-vad --vad MAP/silero_vad.onnx --vad-modus poort --modellen MAP --motor parakeet
venv/bin/python tools/spraaktest/meet.py rapport --map fase2-vad
# fase 3: eigen woorden (hint voor Whisper, hotwords voor Parakeet: tokenizer.json in MAP/pk/, nacorrectie)
venv/bin/python tools/spraaktest/meet.py herken --map f3 --woorden tools/spraaktest/woorden.txt --eigen hotwords nacorrectie --modellen MAP --motor parakeet
venv/bin/python tools/spraaktest/meet.py vergelijk --maps f3
# fase 4a: koude start tegenover blijvend geladen (Parakeet)
venv/bin/python tools/spraaktest/meet.py koud-warm --modellen MAP [--woorden tools/spraaktest/woorden.txt]
# fase 5: onderbreken met je stem (nagebootste echo; pip livekit voor WebRTC AEC3, GTCRN in MAP/denoise/)
venv/bin/python tools/spraaktest/echo.py --modellen MAP
python3 -m unittest discover -s tools/spraaktest     # tests van het rekenwerk (WER, filterkopie)
```

Opnames, uitkomsten en modellen komen in `tools/spraaktest/werk/` en staan niet in git (±30 MB audio, ±1,9 GB
modellen buiten de repo).
