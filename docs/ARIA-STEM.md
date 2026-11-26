# ARIA-stem: van 10+ seconden naar een gesprek (B177)

Opdracht van de founder (18-11-2026): de stemreactie van ARIA (meer dan 10 seconden) terugbrengen naar 1–2 seconden
bij eenvoudige gesprekken, zonder de rest van ARNET te breken. Dit document zegt wat er gemeten is, wat de oorzaak was,
wat er veranderd is, en wat nog niet kan of niet getest is.

## 1. Hoe er gemeten is

- **Computer:** Linux-testmachine in de cloud, Intel Xeon 2,1 GHz, **4 kernen, geen videokaart**. Dat is langzamer dan
  de meeste moderne laptops; de cijfers zijn dus eerder te hoog dan te laag.
- **Spraak:** 10 Nederlandse vragen ("Hoe laat is het nu?", "Wat is de omzet van deze week?", ...), ingesproken met de
  stem Ronnie (Piper), met 0,4 s stilte ervoor en erna, 16 kHz mono zoals de app opneemt. Een echte menselijke stem en
  een echte microfoon zijn **niet** getest.
- **AI:** Ollama 0.40 met het gratis model `qwen2.5:1.5b`, op dezelfde 4 kernen (geen videokaart).
- **Stem:** Piper 2023.11.14-2 met Ronnie (vaste versie, controlesom klopt).
- **Hele keten:** `crates/arnet-core/tests/stem_keten.rs` doorloopt met de echte kernfuncties opname → whisper.cpp →
  ARIA (Ollama) → Piper, eerst op de oude en dan op de nieuwe manier. Alleen het afspelen in de app ontbreekt
  (in de schermtest enkele milliseconden).
- **In de app** meet `lib/voiceMetrics.ts` voortaan elke stap bij elke gesproken vraag (zie hoofdstuk 5).

## 2. Oorzaken (gemeten, niet gegokt)

| # | Oorzaak | Gevolg |
|---|---|---|
| 1 | De app kiest altijd het **zwaarste** spraakmodel dat er is (turbo, "Beste"). whisper rekent altijd een venster van **30 s** door en zoekt met **5 kandidaten**. | **20,3 s** per vraag op 4 kernen (p50). |
| 2 | whisper-cli start voor elke vraag opnieuw en laadt het model opnieuw. | +0,2–0,4 s laden, +opstarten. |
| 3 | De stem wachtte op het **hele** AI-antwoord en zette dat in één keer om. | Wachten op de langzaamste stap; lange antwoorden duurden tientallen seconden. |
| 4 | Piper startte voor elk antwoord opnieuw en laadde de stem opnieuw. | 0,4 s per zin; 1,0 s voor 5 zinnen. |
| 5 | Onderbreken stopte het geluid, maar de rest van het antwoord kon daarna alsnog klinken. | Verouderde antwoorden. |
| 6 | **Fout gevonden:** alle vier de stemmen zijn half november online vervangen; de app downloadde "de nieuwste" en controleerde met oude controlesommen. | Elke stemdownload mislukte: voorlezen was voor nieuwe gebruikers onmogelijk. |

## 3. Spraakherkenning (whisper.cpp v1.9.5), 10 vragen

Tijd per vraag; WER = woordfouten (lager is beter; mede door de nagebootste stem, zie §1).

| Variant | p50 | p95 | min | max | WER |
|---|---|---|---|---|---|
| **Oud:** turbo, whisper-cli, 30 s, 5 kandidaten | 20 259 ms | 20 641 | 19 540 | 20 816 | 19,5% |
| Oud: small, whisper-cli | 4 327 ms | 4 473 | 4 040 | 4 531 | 33,9% |
| Oud: base, whisper-cli | 1 338 ms | 1 417 | 1 238 | 1 449 | 37,3% |
| **Nieuw "snel": small, greedy + venster op maat** | **1 244 ms** | **1 389** | 1 105 | 1 394 | **28,5%** |
| Nieuw "snel": base, greedy | 1 097 ms | 1 145 | 1 062 | 1 157 | 41,5% |
| small via whisper-server (model blijft geladen), na laden | 0,98 s (één vraag via de Rust-code) | | | | |

Niet gekozen (gemeten en afgewezen):

| Variant | Resultaat |
|---|---|
| base + venster op maat | sneller (0,4 s) maar soms 2,1 s en 39% WER: wisselvallig |
| base zonder "temperature fallback" | **567% WER**: whisper herhaalde tekst eindeloos |
| turbo + venster op maat (+2,5 s) | **192% WER**: verzonnen tekst |
| turbo + venster op maat (+7,7 s) | 7,8 s en 24,8% WER: trager én slechter dan zonder |

Daarom: **"snel"** = small (anders base, anders turbo), greedy; het venster op maat alleen bij small.
**"nauwkeurig"** = het oude gedrag. Een vast model kiezen kan ook. Het model wordt nooit stilletjes vervangen door een
trager model.

## 4. Stem (Piper)

| Variant | p50 per zin | p95 |
|---|---|---|
| Oud: Piper per zin opnieuw gestart | 402 ms | 492 |
| Oud: heel antwoord (5 zinnen) in één keer | 1 014 ms | |
| **Nieuw: blijvende Piper** (stem één keer geladen) | **132 ms** (los proces) · 72–101 ms via de Rust-code | 306 |

## 5. Hele keten tot het eerste geluid

Echte keten in de kern (`tests/stem_keten.rs`), 10 vragen, zonder ander werk op de computer. "Oud" = zoals de app het
deed (zwaarste model, whisper-cli, wachten op het hele antwoord via dezelfde streaming-route, Piper los gestart voor
het hele antwoord). "Nieuw" = STT-plan "snel" via de blijvende whisper-server, eerste gecontroleerde zin meteen naar de
blijvende Piper. Afspelen in de app (enkele ms) zit er niet in.

| Stap | Oud p50 | Oud p95 | Nieuw p50 | Nieuw p95 |
|---|---|---|---|---|
| Spraakherkenning | 19 554 ms | 20 006 | **819 ms** | 1 024 |
| AI (oud: heel antwoord, nieuw: eerste gecontroleerde zin) | 3 379 ms | 18 565 | **1 390 ms** | 2 069 |
| Stem (oud: heel antwoord, nieuw: eerste zin) | 714 ms | 2 823 | **279 ms** | 369 |
| **Totaal tot het eerste geluid** | **23 396 ms** | **41 216** | **2 554 ms** | **3 292** |

Snelste nieuwe vraag: 1 797 ms; traagste: 3 596 ms. Ter vergelijking: het hele AI-antwoord duurde in de nieuwe meting
p50 4,9 s; daar wacht ARIA nu niet meer op.

**Doel 1–2 s:** op deze computer (4 kernen, geen videokaart, AI lokaal op de processor) niet gehaald: mediaan 2,55 s.
Wat er nog overblijft is vooral de AI zelf (1,4 s tot de eerste zin). Op een snellere computer, met een videokaart of
met een snelle cloud-AI (eigen sleutel) wordt die stap korter; dat is hier niet gemeten.

## 6. Wat er veranderd is

**Kern (Rust)**
- `spraak.rs`: `stt_plan` (snel/nauwkeurig/vast model, greedy, venster op maat, alle kernen tot 8), `transcribe_auto`
  (eerst de blijvende server, anders whisper-cli), `Transcript` met model, motor en rekentijd.
- `spraak_server.rs` (nieuw): whisper-server als blijvend proces, alleen 127.0.0.1, vrije poort, één vraag tegelijk,
  stopt na 10 min stilte en bij afsluiten van de app. Valt terug op whisper-cli.
- `spraak.rs` → `piper_worker`: blijvende Piper per stem en snelheid, stopt na 10 min of bij afsluiten.
- Stemdownloads vastgezet op versie `e7229f7` van piper-voices (controlesommen kloppen weer).
- `elevenlabs.rs` (nieuw, optioneel en betaald): zie §7.
- Instellingen: `voice_stt_mode`, `voice_stt_model`, `voice_tts_provider`, `elevenlabs_ok`, `elevenlabs_voice_id`,
  `elevenlabs_max_chars` (met controles en logboekregels bij wijzigen).
- Builds: `tools/whisper-desktop.sh` en `third_party/whisper/build.sh` leveren whisper-server mee (Linux lokaal getest).

**App**
- `lib/sentences.ts`: gestreamde tekst → nieuwe hele zinnen, zonder dubbelingen; aan het eind wat nog ontbreekt.
- `lib/ariaSpeech.ts`: spraakkanaal met beurten; onderbroken beurten zwijgen voortaan.
- `Chat.tsx`: elke gecontroleerde zin gaat meteen naar de stem; een tweede gesproken vraag wacht in plaats van te verdwijnen.
- `VoicePanel.tsx`: de volgende zin wordt al gemaakt terwijl de vorige speelt; "Praat" indrukken onderbreekt meteen
  (ook tijdens "denkt"); een verouderde transcriptie wordt weggegooid; de avatar staat op "denkt" tot het eerste geluid.
- "Hey ARIA": stilte-detectie 900 → 600 ms; de stilte telt eerlijk mee in de meting.
- `lib/voiceMetrics.ts` + dashboardblok **Stemprestaties** (alleen na een gesproken vraag): motoren, huidige stap,
  stappen van de laatste vraag, mediaan/p95/min/max, fouten, kosten.
- Voice Studio → **Snelheid van gesprekken**: stemprofielen (Gratis lokaal, Gebalanceerd, Snel cloud, Eigen),
  snel/nauwkeurig, vast model, small downloaden, ElevenLabs-instellingen.

## 7. ElevenLabs (optioneel, betaald)

- Alleen als jij het kiest **én** het vinkje "dit kost geld" zet **én** een eigen sleutel in de keyring staat **én** een
  stem-ID is ingevuld. Daarbuiten: nooit een aanvraag.
- Harde maandgrens in tekens (standaard 10 000); daarboven leest Piper voor. Verbruik per maand staat in Voice Studio.
- Streaming (Flash v2.5, PCM 22 050 Hz): afspelen begint bij het eerste stukje; onderbreken breekt de stream af.
- Mislukt ElevenLabs (sleutel, tegoed, limiet, netwerk), dan leest Piper die zin voor en staat de reden in de diagnose.
  Nooit andersom: ARNET valt nooit terug op een betaalde dienst.
- **Niet getest met het echte ElevenLabs** (geen sleutel; betaald). Getest tegen een nagebootste server:
  sleutel/model/formaat in de aanvraag, hele samples, foutcodes 401/402/429 in gewone taal, onderbreken stopt meteen.

## 8. Wat nog niet kan of niet getest is

- **Doel 1–2 s:** op deze 4-kerncomputer zonder videokaart niet gehaald voor de hele keten (zie §5). De grootste
  resterende stap is de AI zelf (eerste zin van een lokaal model op de processor).
- **Cloud-spraakherkenning:** niet gebouwd. Er is geen aanbieder gekozen of sleutel beschikbaar, en cloud-spraak mag
  alleen na uitdrukkelijke toestemming. Meeschrijvende herkenning op de eigen computer: wel (B183, §10).
- **Aparte wake-word-detector** (zonder whisper): niet gebouwd; "Hey ARIA" gebruikt whisper op korte stukjes. Een
  echte detector vraagt een apart model (bijv. openWakeWord) en een eigen motor; dat is een grote download en niet
  te testen zonder echte stem.
- **Videokaart:** gebouwd (B183, §10), maar niet op een echte videokaart getest (die is er hier niet).
- **Echte microfoon:** onderbreken met je stem en meeschrijven zijn getest met nagebootste geluidsniveaus en echte
  opnames, niet met een echte microfoon en luidsprekers in een kamer.
- **Windows en macOS:** whisper-server en de blijvende Piper zijn alleen op Linux echt gedraaid; de Desktop-builds voor
  Windows/macOS zijn groen (0.24.5), maar spraak is daar niet met een microfoon geprobeerd.

## 9. Voice Library (B178)

Instellingen → AI & Agents → **Voice Library**: acht stemprofielen (Documentary Deep NL, Dutch News, Jarvis, Atlas,
Aria, Sophia, Cinematic, Casual), een standaardstem en per agent een stem. Per profiel en taal toont ARNET wie er echt
spreekt en waarom (ElevenLabs, gratis lokaal of niet beschikbaar).

- **Gratis lokaal** (zonder iets te doen): Documentary Deep NL en Cinematic → Pim; de andere mannenstemmen → Ronnie;
  vrouwenstemmen → Nathalie (Vlaams) en in het Engels Cori. Geen lokale Engelse mannenstem en geen Arabische stem.
- **ElevenLabs** (optioneel, betaald): per profiel een stem-ID (uit je account of via Voice Design), model en de
  instellingen stability, similarity en expressiviteit. Voorbeelden en Voice Design alleen na een klik met de kosten.
- **Voice Design**: de ontwerpbeschrijvingen staan in `data/stemmen.json`; ze beschrijven een eigen stem en sluiten
  imitatie van bestaande personen uit. Niet echt uitgevoerd (betaald, geen akkoord); getest tegen een nagebootste server.
- **Vertraging**: de Voice Library verandert de lokale keten niet (mediaan 2,55 s, §5). Kies voor gesprekken een
  realtime-model (Flash v2.5 of v4 Turbo); v4 en multilingual v2 zijn voor voice-overs en trager.
- **Niet getest**: echte ElevenLabs-stemmen (geen sleutel, betaald), Windows en macOS.

## 10. Laatste bouwstappen (B183)

### Onderbreken met je stem (instelling, standaard uit)
Voice Studio → Praten → "Onderbreken met je stem". Terwijl ARIA antwoordt staat de microfoon aan **met** de
echo-onderdrukking van het systeem (bij de knop staat die uit, zie B83). `lib/bargeIn.ts` leert in de eerste 0,4 s
hoeveel van ARIA's eigen stem de microfoon terughoort ("koppeling") en onderbreekt pas als de microfoon minstens
1,8× harder is dan die verwachte echo, 0,22 s achter elkaar (tikken en klappen tellen niet). Dan: ARIA stopt meteen
(zelfde weg als de knop), wat je zegt wordt de nieuwe vraag en gaat vanzelf weg na 0,6 s stilte. Ook in "Hey ARIA"-stand.
In de rechterbalk staat dan "Microfoon luistert mee". Van het meeluisteren blijft alleen de laatste 1,5 s in het geheugen.
Getest: 6 detectortests, 2 schermtests (echo onderbreekt niet; doorheen praten stopt ARIA, oude zinnen klinken niet
meer, de nieuwe vraag gaat weg). Niet getest: echte microfoon en luidsprekers (met een koptelefoon werkt het het best).

### Meeschrijvende herkenning
Tijdens het praten knipt de app de opname bij een pauze (≥ 0,35 s, na ≥ 1,5 s spraak) en laat dat stuk al herkennen
(`lib/liveStt.ts`); in de rechterbalk staat "Voorlopig: …". Na het loslaten hoeft alleen het laatste stukje nog.
Mislukt een stuk, dan wordt de hele opname gewoon herkend (er valt niets weg). Niet in de stand "nauwkeurig".

Gemeten (echte whisper-server, small, 4 kernen, 4 lange vragen van 3 zinnen van 10,8–15,3 s, 2 rondes):

| Na het loslaten | p50 | p95 |
|---|---|---|
| Hele opname herkennen (zoals voorheen) | 2.292 ms | 3.173 ms |
| Alleen het laatste stukje (meeschrijvend) | 860 ms | 977 ms |

De tekst was in beide gevallen ongeveer even goed (soms het ene beter, soms het andere). Korte vragen (zonder pauze
na 1,5 s) blijven precies zoals voorheen.

### Mondvorm van de avatar (visemen)
De mond wisselde breed/rond op een vaste golf; nu volgt de vorm (A, E, O, S, dicht) de klankkleur van de echte stem
(`lib/viseme.ts`: zwaartepunt 200–3500 Hz en sisverhouding 4–8 kHz uit dezelfde frequentie-analyse als de meter).
Geen echte klankherkenning. Gemeten op echte Piper-spraak ("ie", "oe", "aa", "sss"), juiste vorm per beeldje:

| Stem | ie → E | oe → O | aa → A | sss → S |
|---|---|---|---|---|
| Ronnie (standaard Nederlands) | 64% | 88% | 92% | 62% |
| MLS | ±toeval | ±toeval | ±toeval | ±toeval |

Met de stem MLS overlappen de klanken te sterk voor vaste grenzen; de mond beweegt dan nog wel op het echte geluid,
maar de vorm is niet betrouwbaar. ElevenLabs-stemmen niet gemeten (betaald). De meter bij ElevenLabs gebruikt nu ook
de echte drie banden (voorheen één getal).

### Videokaart voor spraakherkenning (instelling, standaard uit)
Voice Studio → Snelheid van gesprekken → "Videokaart gebruiken voor verstaan".
- **Mac (Apple-chip):** het Apple-chipdeel van whisper is nu met Metal gebouwd. Uit = `-ng` (zoals voorheen).
- **Windows/Linux:** extra programma `whisper-server-vulkan` (Vulkan). Linux: gebouwd en hier gedraaid (zonder
  videokaart rekent hij vanzelf op de processor: "no GPU found"). Windows: alleen als de Vulkan SDK in GitHub Actions
  te installeren is; anders zonder deze variant (geen bouwfout).
- Start de Vulkan-variant niet (bijv. geen Vulkan-stuurprogramma), dan neemt de gewone variant het over en probeert ARNET
  het die sessie niet opnieuw (echte test met een kapot programma). Of de videokaart echt meerekent, leest ARNET uit
  whisper's eigen melding; Stemprestaties toont dan "videokaart".
- Ondertitels en Learning Studio gebruiken bewust de processor (`-ng`), zoals voorheen.
- Grootte: de Vulkan-variant voegt ±12 MB toe aan de Windows- en Linux-installer.
Niet getest: een echte videokaart (er is er hier geen).

Uitkomst release 0.24.7 (GitHub Actions): **Mac** met Metal gebouwd (installer +2 MB, installeren en starten op
Apple-chip en Intel geslaagd). **Linux** zonder Vulkan-variant: Ubuntu 22.04 heeft geen `glslc`-pakket (terugval werkte,
bouw groen). **Windows** zonder Vulkan-variant: het downloaden van de SDK met Invoke-WebRequest liep tegen de 10
minuten aan (terugval werkte, bouw groen, maar 10 Windows-minuten verspild). Hersteld daarna: Linux gebruikt de
officiële SDK (hier gecontroleerd: cmake vindt glslc, Vulkan en SPIRV-Headers uit de SDK, glibc 2.29), Windows
downloadt met curl.exe en start het installatieprogramma direct.

Uitkomst release 0.24.8: **Linux** met Vulkan-variant (gelukt; .deb 23 → 37 MB, AppImage 100 → 110 MB). Daardoor is de
AppImage groter dan 100 MiB en slaat het updatekanaal hem over (B203): wie de AppImage gebruikt, werkt met de hand bij.
**Windows** nog zonder: het installatieprogramma kende de optie `--confirm-messages` niet en vroeg om invoer (stopte na
12 s, terugval werkte). Hersteld met `--confirm-command` (zoals llama.cpp); te bevestigen bij de volgende build.

**Keuze founder (19-11, B205):** geen Vulkan-variant meer op Linux, zodat de AppImage weer onder 100 MiB blijft en via het
updatekanaal bijwerkt. Op Linux rekent spraakherkenning dus op de processor (de instelling "Videokaart" doet daar niets;
ARNET valt zoals altijd terug). Videokaart blijft: Mac (Metal) en Windows (Vulkan, na de volgende build).

Windows in 0.24.9 en 0.24.10 nog zonder Vulkan-variant: de SDK installeerde wel, maar cmake vond `SPIRV-Headers` niet
(zit niet in de Windows-SDK, ook niet met CMAKE_PREFIX_PATH). Nu haalt de bouw SPIRV-Headers van Khronos op (tag
`vulkan-sdk-1.4.304.1`, zelfde versie; installatie hier gecontroleerd). Te bevestigen bij de volgende build.

## 11. Sterkere lokale spraakmodellen (Sherpa-ONNX: Parakeet TDT v3 & Supertonic 3)

Naast `whisper.cpp` (verstaan) en `Piper` / Mac-stemmen (voorlezen) ondersteunt ARNET nu twee sterkere lokale modellen
via één lichte motor (**Sherpa-ONNX v2.0.3**, Apache-2.0, werkt op Windows, macOS en Linux zonder Python):

- **Verstaan — NVIDIA Parakeet TDT 0.6B v3 (int8, 487 MB, CC-BY-4.0):** 25 Europese talen waaronder Nederlands en
  Engels, met eigen hoofdletters en leestekens. Voor Arabisch gebruikt ARNET automatisch Whisper.
- **Voorlezen — Supertone Supertonic 3 (int8, 129 MB, OpenRAIL-M):** 6 stemstijlen (`F1`–`F3` vrouw, `M1`–`M3` man) in
  31 talen waaronder **Nederlands, Engels én Arabisch** (één download maakt ze alle 6 beschikbaar, ook op macOS).
- **Keuzelijsten in Voice Studio → Snelheid van gesprekken:** de gebruiker kiest direct per keuzelijst het
  spraakherkenningsmodel (*Automatisch*, *Parakeet TDT v3*, *Whisper Basis/Small/Turbo*) én de lokale stem
  (*Supertonic 3*, *Piper* of *macOS*). Alle downloads starten pas na een klik en worden met SHA-256 gecontroleerd
  (`crates/arnet-core/src/spraak_sherpa.rs`).
