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
- **Streaming spraakherkenning (tekst al tijdens het praten) en cloud-spraakherkenning:** niet gebouwd. Er is geen
  aanbieder gekozen of sleutel beschikbaar, en cloud-spraak mag alleen na uitdrukkelijke toestemming.
- **Onderbreken met je stem** (zonder knop) terwijl ARIA praat: niet gebouwd. Daarvoor is echo-onderdrukking nodig;
  de microfoon staat nu met opzet zonder echo-onderdrukking (betere spraakherkenning). Onderbreken met de knop werkt
  (gemeten < 200 ms in de schermtest).
- **Aparte wake-word-detector** (zonder whisper): niet gebouwd; "Hey ARIA" gebruikt whisper op korte stukjes.
- **Videokaart (Metal/CUDA/Vulkan) voor whisper:** niet ingeschakeld; vooral op een Mac met Apple-chip zou turbo dan veel
  sneller kunnen. Niet te testen zonder zo'n computer.
- **Lip-sync met visemen:** de mond van de avatar volgt het echte geluidsniveau (bestond al); visemen niet gebouwd.
- **Windows en macOS:** whisper-server en de blijvende Piper zijn alleen op Linux echt gedraaid. De bouwscripts voor
  Windows/macOS zijn aangepast maar nog niet gebouwd.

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
