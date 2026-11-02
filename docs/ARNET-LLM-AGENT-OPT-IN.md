# ARNET LLM — fase 5B: veilige lokale agentproef

## Wat is toegevoegd
- In de bestaande Agentinstellingen kan een desktopgebruiker een al geimporteerd GGUF-model selecteren en **zelf** een lokale proef starten.
- Een expliciete bevestiging is verplicht. De proef gebruikt uitsluitend de **opgeslagen** instructies van de gekozen agent. Niet-opgeslagen wijzigingen kunnen niet worden getest.
- De Rust-kern controleert de bestaande agentidentiteit, het AI-gereedschapsrecht `uitvoeren`, budgetrestricties, de ARNET-noodstop, het modelregister en een cryptografisch geverifieerde lokale native runtime.
- Voor lokaal modeladvies gelden dezelfde conservative RAM-criteria als in de bestaande CPU-proefrun. De engine controleert de model- en binary-hash opnieuw. Er worden geen uitvoerbare paden of cloud-adressen vanuit de UI geaccepteerd.
- Maximaal 4 KiB prompt, 64 outputtokens, 120 seconden. De inference-subprocess blijft gescheiden; geen automatische workflow, betaling, publicatie, providerwijziging of fallback.
- Alleen agentnaam en modelnaam worden in het algemene activiteitenlog opgenomen; prompt en antwoord niet.
- In de browserdemo wordt de proef geweigerd; geen gesimuleerde succesvolle AI-resultaten.

## Grenzen: geen normale agentprovider
Dit is **uitsluitend** een handmatige functietest vanuit Agentinstellingen. ARNET LLM is nog geen standaardaanbieder in `ai.rs` en wordt nog niet automatisch door agents gekozen. Oudere Ollama/Claude/OpenAI/providerconfiguraties blijven gelijk.

De gekozen `llama-cli` levert momenteel geen betrouwbare gestructureerde input-/outputtokenmeting. Daarom weigert de backend lokale agenttests wanneer een agent een tokenlimiet per dag of maand heeft. Proefruns worden apart gelogd en worden niet als misleidende "0 tokens" in het `ai_usage`-register geplaatst. Wanneer betrouwbare tokenmeting beschikbaar is, moeten budgetcontrole en verbruikregistratie samen worden geactiveerd voordat native agentroutering wordt ingeschakeld.

## Test- en releasevoorwaarden
- CI: kern-Rusttests en Clippy, Tauri-command builds, frontend, agent-runtime, security audit.
- Handmatige acceptatie op Windows x64 en Apple Silicon: expliciete bevestiging, opgeslagen rechten, noodstop, niet-geverifieerde modellen, te weinig RAM, een geldige GGUF-run, concurrentie, annulering en logprivacy.
- Geen merge zonder groene CI op exacte head; geen publieke releaseclaim zonder desktop-acceptatie.

## Gerichte echte Windows- en Apple Silicon-acceptatie
De speciale workflow `.github/workflows/arnet-llm-agent-acceptance.yml` wordt eenmaal gestart via de featurebranch of handmatig. Beide runners valideren de vaste SHA-256 van een officiële llama.cpp b12038 CPU-runtime en een kleine GGUF-fixture; vervolgens worden installatie, modelregistratie, lokale agentantwoordgeneratie, opgeslagen agentrechten, tokenquotablokkade, noodstop, controle van privélogging en bescherming tegen GGUF-manipulatie getest. Een groene runner is nog geen bewijs van volledige grafische desktopbediening, notarization of GPU-versnelling.

## Fase 5C — eerste lokale agentprovider (veilig begrensd)
- In **Agents → Instellingen → Intelligentie** kan de gebruiker nu afzonderlijk **ARNET LLM** selecteren, een geimporteerd GGUF-model kiezen en de wijziging bewust opslaan. De bestaande standaardprovider uit Instellingen wordt niet aangepast.
- Een teksttaak van zo'n agent gaat door de native, opnieuw SHA-256-gecontroleerde CPU-runtime en gebruikt uitsluitend lokaal goedgekeurde agentkennis en geheugen. Een storing leidt **nooit** tot een cloud-fallback, API-aanroep of retry; de bestaande tool- en uitvoerrechten blijven gelden.
- Tot echte, betrouwbare native tokenmeting beschikbaar is: hoogstens **64 outputtokens per taak**; **token- en eurobudgetlimieten zijn niet toegestaan** voor dit providerprofiel. Native aanroepen komen in het algemene auditlog zonder prompt of antwoord; ze worden **niet** als fictief nul-tokengebruik geboekt. Het bestaande AI-verbruiksscherm telt deze lokale aanroepen dus nog niet mee.
- De normale concept-test met cloudmodellen is bij deze keuze uitgeschakeld; gebruik de aparte handmatig bevestigde GGUF-agenttest.
- Alleen CPU-builds voor Windows x64 en macOS ARM64 zijn op dit moment bevestigd. Linux-installatie, GUI/stoptests, GPU-offload en betrouwbare token/accounting blijven releasegates.
