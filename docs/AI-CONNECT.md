# AI Connect, ARNET Browser en agent-besturing (B72)

Opdracht: "Universal AI Connect, Intelligent Browser & Autonomous Agent Control" (master-prompt v2.0,
31-10). Keuzes van de founder (31-10):

- Bouwen in **deze** repository (E-commerce-edition, ARNET Desktop), niet in Unified-Edition.
- **Eén akkoord voor alle fasen**; de stand wordt tussendoor gemeld.
- De MCP-koppeling eerst **lokaal**; de **online-variant wordt voorbereid**, maar niet online gezet.
- PR's zelf samenvoegen na groene tests. Geld, sleutels, publiceren en releases altijd apart vragen.

## Fase 1: audit (wat er al was, 31-10)

| Onderdeel uit de opdracht | Bestond al | Waar |
|---|---|---|
| AI-aanbieders, per agent een model, budget in tokens/euro's | ✅ Ollama, OpenAI, Claude, Gemini, Mistral, OpenRouter, Groq, eigen adres; "Verbinding testen" | `crates/arnet-core/src/ai.rs`, `agentconfig.rs` (B60, B70) |
| Gratis lokaal als standaard, nooit stil naar betaald | ✅ standaard Ollama; een agent gebruikt alleen de aanbieder die is ingesteld (geen automatische betaalde terugval) | `store.rs` (`ai_provider`), `agentconfig::run` |
| Ollama: draait het, welke modellen | ⚠️ alleen controleren en (voor zoeken) één model downloaden | `src-tauri/src/net.rs` (`check_ollama`), `leren.rs` (`pull_embed_model`) |
| Hardware (RAM, schijf, videokaart) | ✅ voor de Creative Studio | `studio_engine.rs` (`detect`) |
| Rechten, autonomie 0–4, goedkeuringen, harde limieten | ✅ | `agentconfig.rs`, `approvals.rs` (B60) |
| Takenmotor: opdrachten, delegeren, herhalen, annuleren, nooit dubbel | ✅ | `werk.rs` (B61) |
| Noodstop, actielogboek | ✅ | `runtime.rs` (`guard`), `store.rs` |
| App-koppelingen (mail, agenda, social, Drive, Notion, webhooks) | ✅ met goedkeuring | `apps.rs` e.a. (B71) |
| Inloggen (ARNET-account) | ✅ Supabase (Business OS) | `account.rs` (B53) |
| **MCP-server** | ❌ | nieuw: `mcp.rs` |
| **Ingebouwde browser** | ❌ (Tauri 2, één venster) | fase 6 |

## Fasen

| Fase | Wat | Stand |
|---|---|---|
| 1–3 | Audit, gedeelde basis, **MCP-brug** (lokaal + online-variant voorbereid) | ✅ gebouwd (zie hieronder) |
| 4–5 | **Ollama-beheer** (hardware, aanbevolen modellen, downloaden/verwijderen, snelheidstest) en een **AI Connect-overzicht** (gratis / abonnement / eigen API, eerlijk per aanbieder) | ✅ gebouwd |
| 6–9 | **ARNET Browser** (tabs, adresbalk, bladwijzers, geschiedenis), **AI Hub** (snelkoppelingen naar ChatGPT, Claude, Gemini, …), agent-zijbalk, **browser-agent** met goedkeuring, werkruimtes per editie | |
| 10–12 | Activiteitencentrum, beveiligingscontrole, testen op Windows/Mac/Linux, rapport | |

## MCP-brug (fase 3)

MCP (Model Context Protocol) is een open standaard waarmee een AI-assistent gereedschap van een
ander programma mag gebruiken. ARNET biedt dat gereedschap aan, **alleen** binnen de rechten die de
gebruiker aanzet bij Instellingen → AI Connect.

- **Standaard uit.** Uit = een assistent ziet alleen de noodstop (die mag altijd aan, nooit uit).
- **Rechten:** `lezen` (agents, taken, verkoop, goedkeuringen, logboek, kennis, agenda, mail),
  `taken` (een agent een opdracht geven; de agent werkt met zijn eigen rechten en goedkeuringen),
  `voorstellen` (mail of webhook: pas verstuurd na goedkeuring in ARNET).
- Rechten worden bij **elk** verzoek opnieuw gelezen: intrekken werkt meteen.
- **Geen** shell, bestanden, sleutels, betalingen of goedkeuren via MCP. Goedkeuren kan alleen in ARNET.
- Elke aanroep (ook een weigering) staat in het logboek als "AI-koppeling (naam van de assistent)".
- Hooguit 60 aanroepen per minuut. Inhoud uit mail/agenda/kennis wordt aangeboden als data, met de
  waarschuwing dat er geen opdrachten in gevolgd mogen worden.

**Lokaal (Claude-app voor Windows en Mac):** de geïnstalleerde ARNET-app start met `--mcp` als
MCP-server via stdin/stdout, zonder venster. Instellingen → AI Connect toont de kant-en-klare
configuratie (met het pad van ARNET) om in `claude_desktop_config.json` te plakken.

**Online-variant (voorbereid):** HTTP op `http://127.0.0.1:<poort>/mcp` (standaard 8765), alleen met de
geheime toegangssleutel (keyring; "Nieuwe toegangssleutel maken" toont hem één keer), en verzoeken
vanuit een andere website worden geweigerd. Om dit echt online bereikbaar te maken (ChatGPT en Claude
op internet kunnen niet bij `127.0.0.1`) is een beveiligde tunnel of server nodig, liefst met OAuth.
**Dat zet ARNET niet zelf aan; het vraagt een apart besluit van de founder (mogelijk kosten).**

### Eerlijk over abonnementen

- Een ChatGPT- of Claude-**abonnement** geeft andere programma's geen toegang tot het AI-model. ARNET
  kan dus niet "met je abonnement" tekst laten schrijven; daarvoor is Ollama (gratis) of een eigen
  API-sleutel nodig.
- Wat wél kan: de **Claude-app** (met je abonnement) gebruikt ARNET-gereedschap via MCP. Dan denkt
  Claude, en voert ARNET uit binnen jouw rechten.
- **ChatGPT** verbindt alleen met MCP-servers op een online https-adres (ontwikkelaarsmodus/connectors,
  afhankelijk van het abonnement). Dat kan pas met de online-variant achter een tunnel (apart besluit).
- De Claude-app bestaat voor Windows en Mac; op Linux is er geen officiële Claude-app.

### Getest (31-10)

- Kerntests: handdruk (protocolversie), standaard dicht, alleen toegestaan gereedschap zichtbaar,
  weigeren met uitleg, intrekken werkt meteen, opdracht aan een agent (met "AI-koppeling" als maker),
  noodstop, voorstel geblokkeerd tijdens noodstop, onbekend gereedschap ("shell") geweigerd, kapotte
  JSON, te veel aanroepen; online-variant: zonder sleutel 401, verkeerde sleutel 401, vanaf een andere
  website 403, met sleutel 200, alles gelogd.
- **Echt:** het gebouwde ARNET-programma gestart met `--mcp` en MCP-berichten gestuurd (zoals de
  Claude-app doet): handdruk, gereedschapslijst volgens de rechten, agents opgehaald, opdracht #1 aan
  Marketing gegeven, mail voorstellen geweigerd (recht stond uit), alles in het logboek.
- **Niet** getest met de echte Claude-app (die draait niet in deze testomgeving); de founder kan dat
  op Windows of Mac doen met de configuratie uit Instellingen → AI Connect.

## Ollama-beheer en kostenmodus (fase 4–5)

Nieuwe pagina **AI Connect** (in elke editie) met:

- **Kostenmodus** bovenaan: *Gratis* (alle agents lokaal), *Gemengd* (standaard lokaal, maar een agent
  heeft een betaald hoofd- of reservemodel; die worden bij naam genoemd) of *Betaald*. Een eigen adres
  op deze computer (LM Studio) telt als gratis. ARNET schakelt nooit vanzelf over naar betaald: een
  agent gebruikt alleen wat de gebruiker instelde (`ollama_beheer::billing`).
- **Aanbieders**: wat er is, wat lokaal is, of de sleutel is ingesteld, en eerlijk over abonnementen.
- **Ollama**: draait het (versie), geïnstalleerde en geladen modellen, hardware (werkgeheugen,
  videokaart, schijf), **aanbevolen modellen** per computer (aanrader / past / zwaar / te groot, met
  ± download- en geheugengrootte), **downloaden** na een tweede klik met de grootte erbij, voortgang,
  **snelheidstest** (woorden per seconde), **geheugen vrijmaken** en **verwijderen**. Niet
  geïnstalleerd: knop naar de officiële site (ollama.com/download).
- De AI-koppeling (MCP) staat nu ook op deze pagina.

Getest: kerntests (status, aanbevelingen bij laptop/gamer-pc/Mac/weinig schijf, downloaden met
voortgang en fouten, foute namen, verwijderen, vrijmaken, snelheidstest, kostenmodus
gratis/gemengd/betaald) tegen een nagebootste Ollama; Vitest (downloaden na bevestiging, snelheidstest,
gemengd door een betaald reservemodel). **Niet** getest met een echte Ollama in deze omgeving; echte
Ollama-tests op Windows/Mac/Linux bestaan al in de workflow "Echt testen" (B66).

