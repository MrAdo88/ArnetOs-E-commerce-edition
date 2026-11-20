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
| 2 | Automatisch toewijzen: ongeldige keuze vervangen door het best passende gekoppelde model; "Aanbevolen (automatisch)" en "één model voor alle agents"; bestaande foute toewijzingen omzetten | ✅ in de kern (B213); knoppen in het scherm = fase 3 |
| 3 | Schermen: Instellingen → AI-modellen (koppelingen, gezondheid, modellen) en de eenvoudige keuze bij Agents → Instellingen |✅ (B214) |
| 4 | Automatisch herberekenen bij koppelen/ontkoppelen en bij opstarten; controle op wat een model kan (gereedschap/tool calling, beeld); herstel van lopende taken; rest van de tests |✅ (B221) |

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

## Hoe fase 2 werkt (B213)

**1. Vanzelf doorschakelen tijdens een taak.** Kan geen enkele keuze van een agent werken (niet gekoppeld,
sleutel geweigerd, tegoed op, Ollama uit), dan zoekt de kern één keer een AI die wél werkt, in deze volgorde:

1. de AI die jij bij Instellingen hebt gekozen;
2. Ollama op je eigen computer (gratis; kiest zelf een passend model);
3. een andere gekoppelde dienst waarvoor ARNET een vast standaardmodel kent (nu alleen Claude).

De keuze die jij bij de agent hebt ingesteld **verandert niet**. Werkt die weer (bijvoorbeeld na het koppelen),
dan wordt die vanzelf weer gebruikt.

**2. Geld (keuze van de founder op 20-11, B215).**

- gratis Ollama mag altijd overnemen;
- **de AI die jij bij Instellingen hebt gekozen mag ook altijd overnemen**, ook als die betaald is en zonder vinkje;
- een **andere betaalde** AI neemt het alleen over als jij bij die agent "Betaalde AI mag het overnemen" hebt aangezet;
- loopt er een geldbudget (bij de agent of voor heel ARNET), dan neemt een betaalde AI het **nooit** vanzelf over:
  de prijs die je hebt ingevuld hoort bij een ander model;
- ARNET kiest nooit zelf een model bij een betaalde dienst waar jij er geen koos.

Budgetten en de noodstop blijven altijd gelden.

**3. Foute toewijzingen omzetten** (`agentbeheer::invalid_assignments` en `repair_assignments`). Eerst een
voorstel (er verandert niets): welke agents hebben een AI die niet gekoppeld is, door jou is uitgezet of een
model dat de dienst niet kent, en waar kunnen ze naartoe. Daarna, alleen op jouw verzoek, omzetten:

- naar de AI uit Instellingen, of naar gratis Ollama; nooit naar een andere betaalde dienst;
- een agent met een geldbudget of een prijs per model gaat alleen naar gratis, anders blijft hij staan met uitleg;
- een agent die Instellingen al volgt, wordt niet omgezet: dan moet de AI bij Instellingen worden gekoppeld of gewisseld;
- elke wijziging is een nieuwe versie (terug te zetten) en staat in het actielogboek;
- een tijdelijke storing (tegoed even op, Ollama even uit) is geen reden om een keuze om te zetten.

**4. Eén model voor alle agents** (bestond al, B211) weigert nu als de AI uit Instellingen zelf niet gekoppeld
is: niemand wordt op een AI gezet die niet werkt.

**5. "Aanbevolen (automatisch)"** is geen aparte instelling geworden: het is "volgt de AI uit Instellingen" plus
het doorschakelen van punt 1. Zo is er één plek waar de keuze staat. Het scherm (fase 3) noemt die keuze
"Aanbevolen (automatisch)".

De knoppen in het scherm kwamen in fase 3; zichtbaar maken wélke AI een taak overnam kwam in de afwerking (B226).

## Hoe fase 3 werkt (B214)

- **Instellingen → AI & Agents → "AI-modellen: wat werkt nu"**: per AI-dienst de toestand (Werkt, Gekoppeld maar nog
  niet gecontroleerd, Niet gekoppeld, Sleutel geweigerd, Tegoed of limiet op, Niet bereikbaar), de uitleg, het aantal
  modellen en wanneer er voor het laatst is gecontroleerd. De knop **Controleren** test één dienst gratis (alleen de
  lijst met modellen). Alleen "Werkt" is echt gecontroleerd.
- **Agents → Alle agents → vak AI-model**: staat er een agent met een AI die niet gekoppeld is, dan verschijnt een
  knop "… met een AI die niet gekoppeld is · Bekijken en omzetten". Je ziet eerst het voorstel per agent (waarheen,
  gratis of betaald, of waarom hij blijft staan); er verandert pas iets na **Ja, omzetten**.
- **Snel instellen → AI-model**: de keuze "Zoals iedereen" heet nu **Aanbevolen (automatisch)**, met uitleg over het
  doorschakelen en de geldregel.
- De demo-versie voor de tests (`mock.ts`) volgt dezelfde regels als de kern.

## Hoe fase 4 werkt (B221)

- **Vanzelf opnieuw controleren.** Bij het opstarten van de app controleert ARNET op de achtergrond één keer alles
  wat gekoppeld is (gratis: alleen de lijst met modellen). Sla je een sleutel op of verwijder je er een, dan wordt
  die dienst meteen opnieuw gecontroleerd. Wat niet gekoppeld is, wordt niet benaderd.
- **Toewijzingen worden niet stilletjes gewijzigd.** Na koppelen of ontkoppelen ziet het scherm bij Agents meteen
  welke agents een AI hebben die niet werkt; omzetten blijft jouw klik (fase 2 en 3). Intussen werken die agents door
  via het doorschakelen.
- **Wat een model moet kunnen.** ARNET-agents gebruiken geen "tool calling" van de AI-dienst: ze sturen gereedschap aan
  met tekst en JSON die de kern zelf controleert. Wat een model daarvoor moet kunnen is tekst schrijven. Een model dat
  alleen zoekt (embedding), spraak maakt of verstaat, of beelden maakt, krijgt daarom nooit een agenttaak
  (`modelregister::unfit`) en wordt nooit als vervanger gekozen. Dit is de vertaling van test 6 naar hoe ARNET werkt.
  Een controle op "kan beelden lezen" is niet gebouwd: geen agent stuurt nu beelden naar een taalmodel.
- **Verlopen toegang (test 4).** De AI-diensten werken met sleutels, niet met een OAuth-inlog. Het gelijke geval is
  getest: een geweigerde sleutel wordt na 10 minuten één keer opnieuw geprobeerd.
- **Verbinding valt weg (test 15).** Een taak die mislukt doordat de verbinding wegvalt, telt geen verbruik, houdt
  geen budget vast en wijzigt geen instellingen. De dienst wordt daardoor niet uitgesloten; dezelfde taak lukt zodra
  het weer kan. Het opnieuw oppakken van de taak zelf doet de bestaande agent-runtime; daar is niets aan veranderd.

## Afwerking (B226)

- **Zichtbaar welke AI het werk deed.** Neemt een andere AI een taak over, dan legt de kern dat vast (tabel
  `ai_takeovers`, schema V63: per agent de laatste overname met de reden). Agents → Alle agents toont bij die agent
  "Laatste taak via …"; houd je de muis erop, dan zie je waarom de eigen AI niet werkte. Zodra de eigen keuze van de
  agent weer werkt, verdwijnt de melding.
- In de lijst met agents heet "Zoals iedereen" nu ook **Aanbevolen (automatisch)**.

## De 15 verplichte tests

| # | Test | Stand |
|---|---|---|
| 1 | Gemini zonder koppeling wordt nooit aangeroepen | ✅ `t01` |
| 2 | Een beschikbaar ander model kan het overnemen | ✅ `t02` (reservemodel met toestemming), `t02b_t11` (gratis Ollama vanzelf) |
| 3 | Ongeldige sleutel → uitgesloten | ✅ `t03`, `t03b` |
| 4 | Verlopen OAuth-inlog → opnieuw controleren | ✅ `t04` (sleutels in plaats van OAuth: geweigerde sleutel na de wachttijd opnieuw) |
| 5 | Ollama die uit staat krijgt geen taak | ✅ `t05` |
| 6 | Model zonder tool calling niet voor agents die gereedschap nodig hebben | ✅ `t06` (vertaald: een model dat geen tekst kan schrijven krijgt geen agenttaak) |
| 7 | Nieuw gekoppelde modellen tellen vanzelf mee | ✅ `t07_t08`, `t02b_t11` |
| 8 | Ontkoppelde modellen krijgen geen taken meer | ✅ `t07_t08` |
| 9 | Bestaande foute toewijzingen worden omgezet | ✅ `agentbeheer::t09` |
| 10 | Eén model voor alle geschikte agents | ✅ `agentbeheer::t10` |
| 11 | Zelf gekozen model blijft voorkeur zolang het werkt | ✅ `t02b_t11` |
| 12 | Geen betaalde overname zonder toestemming | ✅ `t12`, `t12b` (AI uit Instellingen wel, nooit bij een geldbudget), `t12c` (andere betaalde dienst alleen met vinkje) |
| 13 | Tegoed op → veilig herstel | ✅ `t13`, `t13b` (doorschakelen naar gratis Ollama) |
| 14 | Geen eindeloze herhalingen bij een AI die niet werkt | ✅ `t03` |
| 15 | Verbinding valt weg tijdens een taak zonder de taak te beschadigen | ✅ `t15` |

Alle tests draaien tegen nagebootste diensten (`youtube::tests::server`). Er is niet getest tegen de echte
Gemini, OpenAI of Claude.
