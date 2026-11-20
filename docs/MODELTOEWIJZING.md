# Modeltoewijzing: alleen AI die echt werkt (B208)

Opdracht van de founder (masterprompt hoofdstuk 25): ARNET mag een agent **nooit** laten werken met een AI die
niet gekoppeld, niet ingelogd of niet bereikbaar is. De gebruiker koppelt de AI-diensten; ARIA regelt de rest.

## Wat er al was (niet opnieuw gebouwd)

| Onderdeel | Waar |
|---|---|
| Sleutels in de keyring | `secrets.rs` |
| Aanroepen van Ollama, OpenAI, Claude, Gemini, Mistral, OpenRouter, Groq, DeepSeek, xAI, eigen adres | `ai.rs` |
| Verbinding gratis testen en modellen ophalen | `ai::check`, `ollama_beheer::status` |
| Model per agent, reservemodel, "lokaal eerst", "betaalde AI mag het overnemen", budgetten | `agentconfig.rs` |
| Slimme keuze tussen lokale modellen | `modelkeuze.rs` |
| Modellen indelen in het scherm | `modelCatalog.ts` |

Wat ontbrak: één plek die bijhoudt welke AI **nu** bruikbaar is, en een controle vóór elke taak.

## Fasen

| Fase | Wat | Stand |
|---|---|---|
| 1 | Modelregister + voorcontrole vóór elke taak + leren van echte fouten | ✅ |
| 2 | Automatisch toewijzen: ongeldige keuze vervangen door het best passende gekoppelde model; "Aanbevolen (automatisch)" en "één model voor alle agents"; bestaande foute toewijzingen omzetten | ⏳ wacht op keuze founder |
| 3 | Schermen: Instellingen → AI-modellen (koppelingen, gezondheid, modellen) en de eenvoudige keuze bij Agents → Instellingen | ⏳ |
| 4 | Automatisch herberekenen bij koppelen/ontkoppelen en bij opstarten; controle op wat een model kan (gereedschap/tool calling, beeld); herstel van lopende taken; rest van de tests | ⏳ |

## Hoe fase 1 werkt

1. Vóór elke AI-aanroep van een agent kijkt de kern (`modelregister::preflight`) per keuze van die agent
   (lokaal eerst → hoofd-AI → reservemodel):
   - staat de sleutel in de keyring? Nee → **UNCONFIGURED**, niet aanroepen;
   - is de sleutel de laatste 10 minuten geweigerd? → **AUTH_FAILED**, niet opnieuw proberen;
   - was het tegoed of de limiet de laatste 2 minuten op? → **QUOTA_EXCEEDED**, niet opnieuw proberen;
   - stond Ollama uit? → eerst gratis opnieuw kijken; nog steeds uit → **OFFLINE**, niet sturen;
   - staat het model niet in de lijst die de dienst kort geleden zelf gaf? → niet sturen.
2. Is er geen enkele bruikbare keuze, dan stopt de taak meteen met een melding die zegt wat wél gekoppeld is.
3. Elke echte aanroep werkt het register bij: gelukt = **AVAILABLE**, een fout die iets over de koppeling zegt
   wordt onthouden.
4. Een sleutel opslaan of verwijderen wist wat er over die dienst bekend was.

De voorcontrole doet in het gewone geval geen netwerkverzoek en kost dus geen geld en geen tijd.

**Geld:** er verandert niets aan de bestaande regel. Een betaalde AI neemt het alleen over als jij per agent
"Betaalde AI mag het overnemen" hebt aangezet, en altijd binnen je budget.

## De 15 verplichte tests

| # | Test | Stand |
|---|---|---|
| 1 | Gemini zonder koppeling wordt nooit aangeroepen | ✅ `t01` |
| 2 | Een beschikbaar ander model kan het overnemen | ✅ `t02` (als reservemodel met toestemming; automatisch toewijzen = fase 2) |
| 3 | Ongeldige sleutel → uitgesloten | ✅ `t03`, `t03b` |
| 4 | Verlopen OAuth-inlog → opnieuw controleren | ⏳ fase 4 (AI-diensten werken nu met sleutels, niet met OAuth) |
| 5 | Ollama die uit staat krijgt geen taak | ✅ `t05` |
| 6 | Model zonder tool calling niet voor agents die gereedschap nodig hebben | ⏳ fase 4 |
| 7 | Nieuw gekoppelde modellen tellen vanzelf mee | ✅ `t07_t08` (voorcontrole); automatisch toewijzen = fase 2 |
| 8 | Ontkoppelde modellen krijgen geen taken meer | ✅ `t07_t08` |
| 9 | Bestaande foute toewijzingen worden omgezet | ⏳ fase 2 |
| 10 | Eén model voor alle geschikte agents | ⏳ fase 2 |
| 11 | Zelf gekozen model blijft voorkeur zolang het werkt | ⏳ fase 2 (nu: de keuze wordt nooit gewijzigd) |
| 12 | Geen betaalde overname zonder toestemming | ✅ `t12` |
| 13 | Tegoed op → veilig herstel | 🔄 `t13` (niet opnieuw proberen en daarna herstellen); doorschakelen = fase 2 |
| 14 | Geen eindeloze herhalingen bij een AI die niet werkt | ✅ `t03` |
| 15 | Verbinding valt weg tijdens een taak zonder de taak te beschadigen | ⏳ fase 4 |

Alle tests draaien tegen nagebootste diensten (`youtube::tests::server`). Er is niet getest tegen de echte
Gemini, OpenAI of Claude.
