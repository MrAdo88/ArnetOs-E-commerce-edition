# ARNET LLM — Native Engine (fase 3A)

**Productnaam:** ARNET LLM. **Technische werkelijkheid:** eigen lokale runtime- en control-plane in ARNET OS, met een externe open-source inferentiebackend `llama.cpp`. **Geen Ollama vereist** om het native pad te gebruiken; Ollama blijft een optionele bestaande adapter. Dit betekent nadrukkelijk NIET dat ARNET een zelfgetraind basismodel bezit.

## De eerste werkende native bouwsteen

Bestand: `crates/arnet-core/src/arnet_llm_native.rs`.

Een expliciet geconfigureerde en geverifieerde `llama-cli` executable wordt als lokaal proces gestart met een reeds bestaand, geverifieerd GGUF-bestand. Geen shell, geen internetcalls, geen automatische modeldownloads, geen publieke server, geen API-credits.

De runtime:
- verwacht uitsluitend twee eigenaar-/release-goedgekeurde SHA-256 checksums voor de binary en het model;
- leest het model alleen uit `data_dir/arnet-llm/models/<model>.gguf` en de binary alleen uit `data_dir/arnet-llm/bin/llama-cli[.exe]`; canonicalisatie blokkeert ontsnappen via symlinks en paden;
- verifieert GGUF magic en controleert de hele checksum van het model voor de uitvoering (duur bij grote modellen, later veilig cachen);
- gebruikt tijdelijke privébestanden voor systeeminstructie en gebruikersprompt om te voorkomen dat gebruikersinhoud als argument zichtbaar is in proceslijsten;
- gebruikt `efficient_runtime::AdmissionController` en het bestaande hardwaredetectiesysteem voor een voorzichtige reservering;
- houdt dezelfde cross-process lock aan als de optionele Ollama-adapter; zo voeren deelnemende ARNET-processen niet tegelijk ongecoördineerde inferentie uit;
- gebruikt `llama-cli` met file-based prompt, een begrensd tokenbudget, 4096 context, automatische GPU-laagkeuze als GPU beschikbaar is en CPU-only indien niet;
- bewaakt een harde uitvoerlimiet (1 MiB), time-out en annuleringsvlag; stopt het kindproces en wacht op exit voordat de logische reservering wordt vrijgegeven;
- verwijdert tijdelijke invoer/uitvoerbestanden en maakt geen gebruik van cloudfallback, sleutels of externe accounts.

**Dit is een uitvoerbare adapter maar nog geen voor eindgebruikers uitgerolde engine.** ARNET downloadt en installeert nog niet automatisch een gepinde llama.cpp-release; dit is een afzonderlijke vereiste. De backend moet apart worden geïnstalleerd en qua hash geautoriseerd. De software voert pas echte LLM-inferentie uit wanneer er een echte geldige executable én GGUF zijn. De CI gebruikt een nep-uitvoerbaar bestand om procesbeveiliging te testen, niet een echt lokaal LLM-model; echte Windows/macOS/Linux GPU-acceptatietests blijven verplicht.

## Belangrijke technische grenzen

- De nieuwe module is **nog niet gekoppeld aan de standaard agentaanroepen**. `ai.rs`, budgets, agentconfig, Ollama UI en de reeds bestaande MCP-rechten blijven intact.
- De SHA-256 van een release moet komen van een onafhankelijk vertrouwde manifest-/verificatiestap; een hash alleen bewijst geen betrouwbaarheid als hij door dezelfde aanvaller wordt aangeleverd.
- Vrijgegeven procesresources zijn geen garantie dat ander systeemgebruik of andere, niet-deelnemende LLM-apps ook VRAM teruggeven.
- Een kindproces wordt geannuleerd, maar eventuele door de backend zelf gestarte kleinkindprocessen kunnen per platform extra supervisie vergen. Bouw gecontroleerde procesgroepen/job objects bij installatie en definitieve acceptatie.
- De huidige terminaloutput is niet gestructureerd als de Ollama/OpenAI API. Token-telling, live progress, modelkwaliteit, contexttemplate en tokens/s vereisen een later, versiegebonden `llama-server` of native C-ABI adapter; huidige module meldt uitdrukkelijk geen tokenaantallen.
- CPU- en GPU-geheugenbudgetten zijn schattingen op basis van bestands- en hardwaremetadata, geen echte vrije VRAM-telemetrie. Hele modellen en checksums doorlopen kost tijd; niet claimen dat de engine sneller of efficiënter is dan Ollama.
- Een generiek procesuitvoerend gereedschap voor agents wordt **niet** blootgesteld. Alleen de gecontroleerde adapter mag een gecontroleerde backend starten.

## Geplande vervolgstappen

1. Releaseverificatie en pakketbeheer: vaste `ggml-org/llama.cpp`-release, per Windows/macOS/Linux-architectuur een officiële binary met eigen digest-/signature manifest, strikte licentiecontrole en veilig modeldownloadbeheer.
2. Volledig modelregister en modelkiezer onder **AI Connect → ARNET LLM**, met expliciete instellingen en toestemming; geen extra providerkosten en nooit betaalde fallback.
3. `llama-server` / native engine met gestructureerde lokale HTTP/chat-API, echte tokengebruiksstatistieken, dynamische GPU/CPU-offload en uitvoerbaar modelbeheer zonder Ollama.
4. Integreer opt-in per-agent routing via bestaande rechten, budgetcontrole, logs en noodstop, plus streaming/cancellation.
5. Werkelijke GPU-metingen, paged KV-cache en prefix sharing indien de gekozen backend die ondersteunt; daarna MoE streaming, continuous batching en benchmarks op identieke hardware.
6. Volledige echte Windows/macOS/Linux, NVIDIA, Apple Silicon en CPU-only acceptatietests vóór inschakeling voor klanten.

CLI-opties zijn gecontroleerd tegen upstream `ggml-org/llama.cpp/tools/cli/README.md` (o.a. `-m`, `-f`, `--system-prompt-file`, `-n`, `--single-turn`, `--simple-io` en `--no-display-prompt`).

Upstream: https://github.com/ggml-org/llama.cpp/blob/master/tools/cli/README.md
Licentie upstream: https://github.com/ggml-org/llama.cpp/blob/master/LICENSE

## Uitvoer van llama-cli b12038 (04-11)

De echte Windows-acceptatie (run 41847974315) liet zien dat de interactieve `llama-cli` op stdout een
banner, de lijst met commando's, de herhaalde vraag (`> ...`) en zelfs een foutmelding zet
(`Error: request (170 tokens) exceeds the available context size (128 tokens)`), en tóch met status 0
stopt. De app toonde dat als geslaagd antwoord. `clean_cli_output` haalt nu banner, herhaalde vraag,
`Exiting...` en snelheidsregels weg en maakt van een llama.cpp-fout een echte fout ("te lang voor dit
model" bij een te kleine context). Een leeg antwoord blijft een fout. De echte motortest
(`arnet_llm_real_smoke.rs`) en de schermtest (`tools/arnet-llm-desktop-ui.mjs`) controleren dat er geen
CLI-tekst meer in een antwoord staat, en accepteren met het kleine testmodel (128 tokens context) alleen
de eerlijke "te lang"-fout voor agenttaken.

## Metingen per run en het antwoordbestand (P1 stap 2, B75)

Bron: llama.cpp b12038 `tools/cli/cli-context.cpp`. `llama-cli` schrijft met `-o <bestand>` alleen
`User:\n<vraag>\n\nAssistant:\n<antwoord>\n\n` (redeneertekst tussen `[Start thinking]` en
`[End thinking]` hoort niet bij het antwoord). ARNET leest het antwoord daaruit; zonder bruikbaar
bestand valt het terug op de opgeschoonde schermtekst. Met `--show-timings` zet llama-cli
`[ Prompt: X t/s | Generation: Y t/s ]` op het scherm; 0,0 betekent "geen cijfer" en wordt "niet gemeten".

`NativeMetrics`: `total_ms`, `first_output_ms` (eerste antwoordtekst na de herhaalde vraag),
`prompt_tokens_per_s`, `generation_tokens_per_s`, `peak_memory_mb` (Linux VmHWM, Windows
PeakWorkingSetSize via `GetProcessMemoryInfo`; macOS nog `None`). Zichtbaar bij de proefrun in AI Connect en de
agentproef in Agentinstellingen.

**Beveiligingsnotitie:** llama-cli b12038 start intern een llama-server in een thread op `127.0.0.1` met een
willekeurige vrije poort, zonder sleutel, zolang de run duurt. Niet bereikbaar van buiten de computer, maar
andere programma's op dezelfde computer zouden er tijdens een run vragen aan kunnen stellen. Opnemen in de
beveiligingscontrole (P3); voorlopig geaccepteerd omdat het proces kort leeft en geen gereedschap of bestanden
openstelt buiten wat llama-server standaard biedt.

## Modelcatalogus (P1 stap 4, B76)

`arnet_llm_catalog.rs`: drie vaste modellen (Qwen2.5 0,5B/1,5B Instruct, Phi-3 mini 4K Instruct), elk met
Hugging Face-versie, grootte en SHA-256 van 04-11-2026. Tauri: `arnet_llm_catalog`, `arnet_llm_catalog_download`
(licentiebevestiging verplicht, één tegelijk), `arnet_llm_catalog_progress`, `arnet_llm_catalog_cancel`. De download
staat in `data/arnet-llm/downloads/` (een `.part`-bestand blijft staan bij stoppen, zodat opnieuw starten verdergaat)
en wordt na de import verwijderd. Nieuwe modellen toevoegen: grootte en SHA-256 uit
`https://huggingface.co/api/models/<repo>/tree/main` (lfs.oid), versie uit `.../api/models/<repo>` (sha), licentie
controleren (zakelijk gebruik), en dezelfde regel in `mock.ts` (kerntest `demo_backend_has_the_same_catalogue`).
