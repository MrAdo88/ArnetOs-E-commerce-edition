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
| 6–9 | **ARNET Browser** (tabs, adresbalk, bladwijzers, geschiedenis), **AI Hub** (snelkoppelingen naar ChatGPT, Claude, Gemini, …), agent-zijbalk, **browser-agent** met goedkeuring, werkruimtes per editie | ✅ gebouwd |
| 10–12 | Activiteitencentrum, beveiligingscontrole, testen op Windows/Mac/Linux, rapport | ✅ op Linux; Windows/Mac wachten op een release-run (kosten, apart akkoord) |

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

**Online-variant (lokaal, met eigen sleutel):** HTTP op `http://127.0.0.1:<poort>/mcp` (standaard 8765), alleen met de
geheime toegangssleutel (keyring; "Nieuwe toegangssleutel maken" toont hem één keer), en verzoeken
vanuit een andere website worden geweigerd. Om dit echt online bereikbaar te maken (ChatGPT en Claude
op internet kunnen niet bij `127.0.0.1`) is een beveiligde tunnel of server nodig, liefst met OAuth.
**Dat zet ARNET niet zelf aan; het vraagt een apart besluit van de founder (mogelijk kosten).**

### Alle AI-apps op deze computer (B120, 15-11)

Instellingen → AI Connect → "Een AI-app op deze computer koppelen": kies de app en volg de stappen. ARNET vult
het eigen pad al in. Ondersteund: Claude-app (Windows/Mac), Claude Code, Cursor, VS Code (GitHub Copilot),
Windsurf, OpenAI Codex, Gemini CLI en LM Studio. Allemaal via `ARNET --mcp` (stdio), met dezelfde rechten.
"Test verbinding" doet wat een AI-app doet (handdruk + gereedschapslijst) en zegt hoeveel gereedschap een app
nu ziet. Echt getest met Claude Code (`claude mcp list` → Connected); de andere apps nog niet zelf.

### Online: ChatGPT en Claude, ook op de telefoon (B121, 15-11)

1. Installeer de gratis Tailscale-app op de computer met ARNET en log in.
2. ARNET → Instellingen → AI Connect: zet de AI-koppeling en de rechten aan, en druk op **Online zetten**.
   Vraagt Tailscale eerst om Funnel aan te zetten, dan toont ARNET de link; keur goed en druk nog eens.
3. ARNET toont het adres (`https://<computer>.<tailnet>.ts.net/mcp`). Plak dat in:
   - **ChatGPT (Plus):** Instellingen → Apps/Connectors → Geavanceerd → Developer mode → nieuwe app, OAuth.
     (Menu's heten per 2026 soms anders; bronnen spreken elkaar tegen over schrijfacties op Plus.)
   - **Claude:** claude.ai → Instellingen → Connectors → eigen connector toevoegen. Daarna ook op de iPhone te gebruiken.
4. De app opent de ARNET-inlogpagina (geen wachtwoord). In ARNET verschijnt het verzoek met een controlecode:
   klopt die, klik **Toestaan**. Gekoppelde apps staan in de lijst en zijn per stuk in te trekken.

De computer moet aan staan met ARNET open. **Offline zetten** maakt het adres meteen onbereikbaar.

### Live meekijken en opdrachten geven (B122)

Vraag in ChatGPT of Claude bijvoorbeeld: "Hoe staat mijn ARNET-team ervoor?" (`arnet_team_status`) of "Laat
Marketing drie posts bedenken en kijk mee tot het klaar is" (`arnet_assign_task` + `arnet_wait_for_task`, dat
steeds tot 25 seconden wacht op een statuswijziging). Opdrachten van de AI-koppeling zijn te zien
(`arnet_list_my_tasks`) en te stoppen (`arnet_cancel_task`). Goedkeuren kan alleen in ARNET zelf.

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

### Uitbreiding: werkstroominspectie via MCP (upgradebatch 1, 1 november 2026)

Bestaande MCP-brug en takenmotor blijven behouden. Drie **alleen-lezen** gereedschappen zijn toegevoegd:

- `arnet_list_workflows`: recent aangemaakte hoofd- en deeltaken met agent-id, status en werkstroom-id (maximaal 50), zonder vrije taaknaam, fouttekst of resultaat.
- `arnet_get_workflow`: een werkstroom met status, aanwezigheid van criteria/resultaat, aantal bewijsstukken en de maximaal 50 recentste stapstatussen. **Ruwe invoer, uitvoer, titel, resultaat, bewijs en foutteksten worden niet gedeeld**: die kunnen tokens, klantgegevens of onbetrouwbare instructies bevatten. De database vraagt uitsluitend de recentste 50 statussen op; eerdere stappen worden geteld. Tool-identificaties worden alleen getoond als ze in het vaste ARNET-register bestaan.
- `arnet_get_agent_capabilities`: toont uitsluitend geregistreerde gereedschappen die de opgegeven agent volgens de bestaande configuratie mag gebruiken. Leest `werk::TOOLS` en `agentconfig` rechtstreeks; maakt geen nieuwe uitvoerroute en geeft geen garantie dat externe koppelingen of modellen werken.

Alle drie de tools vallen onder de bestaande MCP-scope `lezen`: standaard uit; rechtintrekking geldt direct. Ze veranderen geen taken, goedkeuringen, agentrechten of externe accounts. Tekst uit workflows blijft onbetrouwbare data, geen instructie. De integratie gebruikt de bestaande tabellen `work_items` en `work_steps`, zonder nieuwe database of MCP-server.

Regressietests controleren leesrecht, geen schrijftoegang, het weglaten van vrije taaknamen en ruwe in- én uitvoer, de SQL-limiet bij 55 stappen, geldige agentrechten, ongeldige id's en directe intrekking. De eerste commit is op 1 november 2026 door CI goedgekeurd; **de aanvullende beveiligings- en capability-wijziging moet opnieuw door CI**. Dit is nog **geen** online ChatGPT-connector: daarvoor zijn afzonderlijke OAuth/HTTPS-, toegangs- en end-to-end-tests nodig. Geen tunnel, externe service of deployment aangezet.

### Beveiligingsreview PR #114 — afbakening

De drie nieuwe introspectie-tools geven geen nieuwe uitvoerrechten en vermijden vrije tekst uit werkstromen. Ze delen alleen minimale metadata, onder het bestaande `lezen`-recht. Dit is géén algemene garantie dat alle **al bestaande** MCP-leestools geen vertrouwelijke inhoud teruggeven: `arnet_get_tasks`, `arnet_get_task_status`, `arnet_get_activity`, mail en Learning Studio kunnen nog volledige taak- of gebruikersinhoud leveren als hun bijbehorende rechten zijn toegekend. De gebruiker moet die bestaande rechten bewust activeren. Extra gegevensclassificatie per agent of bron is een aparte vervolghardening; niet inbegrepen in PR #114.

De bestaande MCP-HTTP-dienst luistert alleen op 127.0.0.1 met een sleutel. Voor online ChatGPT-verkeer is de huidige lokale sleutelopzet **niet productiegeschikt** zonder afzonderlijke HTTPS/OAuth-, identiteit-, tenantisolatie-, tokenbeheer- en end-to-end-acceptatietests. Laat de PR op draft en publiceer geen poort of tunnel totdat die controles voltooid zijn.

### Upgradebatch 2: lokale MCP-HTTP hardening voor toekomstige Secure MCP Tunnel

**Doel:** de bestaande `127.0.0.1`-HTTP-transportlaag veiliger maken voor een later, afzonderlijk te autoriseren ChatGPT MCP Tunnel. Deze batch **activeert geen tunnel**, vraagt geen sleutel, maakt geen openbare poort en start geen betaalde dienst.

De transportlaag weigert nu:
- dubbele `Host`-, `Origin`-, `Authorization`-, `Content-Length`- en `Content-Type`-headers;
- `Transfer-Encoding` of `Content-Encoding` in plaats van eenduidige JSON-framing;
- afgekapt of te lang verzoeklichaam, ontbrekende/ongeldige `Content-Length`, verkeerde `Content-Type`;
- headers boven 16 KiB en JSON-bodies boven 1 MiB.

De server leest **precies** de opgegeven lengte en behandelt EOF/time-outs of extra bytes als fouten. De bestaande loopback-Host/Origin-controles, de keyring-sleutel, MCP-scopes, noodstop en logs blijven gelden. Regressietests bevatten echte TCP-framing met een afgekapt verzoek, dubbele veiligheidsheaders en een geldig bestaand verzoek.

**Integratieroute (nog te configureren):** OpenAI documenteert vanaf 2026 een Secure MCP Tunnel; hiermee kan de ChatGPT-kant een lokale MCP-server bereiken zonder een openbaar bereikbaar ARNET-endpoint. Hiervoor zijn wel de betreffende tunnelrechten, een `tunnel_id`, een runtime API-key voor `tunnel-client` en rechten op de ChatGPT-werkruimte vereist. Voor tunnel-client verdient `--mcp`/stdio of een alleen-lokale HTTP-verbinding de voorkeur; geen ongecontroleerde proxy naar andere lokale diensten. Een abonnement op ChatGPT geeft ARNET niet automatisch gratis OpenAI-inference.

Of een account custom MCP mag publiceren of gebruiken hangt af van het ChatGPT-plan en werkruimterechten. De gebruiker moet altijd expliciet instemmen met de externe verbinding en bijbehorende kosten. Bij openen van deze PR moeten nieuwe CI-controles nog lopen; de batch is **niet** als live ChatGPT-integratie gevalideerd.

Bronnen:
- https://developers.openai.com/api/docs/guides/secure-mcp-tunnels
- https://help.openai.com/en/articles/12584461-connecting-custom-mcp-servers-in-chatgpt
- https://modelcontextprotocol.io/specification/2025-11-25/basic/authorization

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

## ARNET Browser (fase 6–9)

Nieuwe pagina **Browser** (in elke editie). Elke pagina opent in een **eigen venster** van de
systeem-WebView (Edge WebView2 op Windows, WebKit op macOS en Linux); dat is de veilige, door Tauri
ondersteunde manier. Geen iframe.

- **Adresbalk**: adres of zoekwoorden (DuckDuckGo, Google, Bing, Startpage of Ecosia). Alleen http(s);
  `javascript:`, `file:`, `data:` en adressen met inlog worden geweigerd. Navigeren binnen een venster
  naar iets anders dan http(s) wordt geblokkeerd.
- **Vensters**: tonen, terug, vooruit, herladen, sluiten, bladwijzer; ARNET opstarten met
  `--browser <adres>` opent dat adres meteen.
- **Profielen**: Standaard en Werk (apart ingelogd; eigen map op Windows en Linux) en **Privévenster**
  (niets bewaard, geen geschiedenis). Op macOS delen Standaard en Werk één profiel (beperking).
- **Bladwijzers, geschiedenis** (zoeken, wissen) en **downloads** naar Downloads/ARNET (in het logboek).
- **AI Hub**: ChatGPT, Claude, Gemini, Perplexity, Copilot en Grok openen op hun officiële site, met je
  eigen account. Dat geeft die AI **geen** toegang tot ARNET.
- **Werkruimtes**: E-commerce (Shopify, bol.com, Meta, Analytics, CJdropshipping), Streamers (Twitch,
  YouTube Studio, Discord, TikTok Studio), Business (Gmail, Outlook, Agenda, KVK, Belastingdienst), en
  eigen werkruimtes (de open vensters bewaren). Dit zijn snelkoppelingen; echte gegevenskoppelingen
  staan bij Apps.
- **Agent-zijbalk** ("Agent bij deze pagina"): kies een agent en stel een vraag over een pagina, of geef
  een onderzoeksopdracht (takenmotor). De agent leest de **openbare** versie (ARNET haalt die zelf op,
  zonder jouw inlog of cookies; geen adressen in het eigen netwerk). De paginatekst gaat als gemarkeerde
  data naar de AI, met de instructie er geen opdrachten uit te volgen. Alles naar buiten blijft
  goedkeuring vragen; de agent moet het recht "web lezen" hebben.

### Bewust niet gebouwd (eerlijk)

- **Klikken en formulieren invullen in webpagina's door een agent.** De systeem-WebView biedt op Windows,
  macOS en Linux geen veilige, controleerbare manier om de inhoud terug te lezen en acties te
  verifiëren. Een agent kan wel pagina's lezen, onderzoeken, concepten maken en via echte koppelingen
  (Apps, met goedkeuring) handelen.
- **Tabs binnen één venster, gesplitst scherm en tabgroepen**: daarvoor is de "unstable" multi-webview van
  Tauri nodig; vensters zijn de stabiele variant.
- **Tracker-/advertentieblokker**: niet ingebouwd (de WebView heeft er geen standaard voor).
- **ARNET Web** (in een gewone browser): bestaat in dit project niet; ARNET is een desktop-app.

## Activiteitencentrum (fase 10)

Op de pagina AI Connect: de laatste acties van AI-koppelingen, browser, AI-modellen en opdrachten
(uit het Actielogboek). Taken, Goedkeuringen en het Actielogboek bestonden al.

## Beveiligingscontrole (fase 11, 31-10)

| Onderdeel | Controle | Uitkomst |
|---|---|---|
| Websites → ARNET-opdrachten | **Echt getest**: testpagina in een ARNET-venster probeert `read_log` aan te roepen | ✅ geweigerd door Tauri ("read_log not allowed"); rechten gelden alleen voor het hoofdvenster |
| Navigeren | alleen http(s)/about:blank; adressen met inlog geweigerd | ✅ |
| MCP lokaal | standaard uit; rechten per groep, bij elk verzoek gelezen; geen goedkeuren, shell, bestanden of sleutels; 60/min | ✅ |
| MCP online-variant | alleen 127.0.0.1; toegangssleutel (vergelijken zonder tijdlek); Origin-controle tegen websites; max. 1 MB | ✅ getest (401/403/200) |
| Prompt-injectie | pagina-, mail-, agenda- en kennistekst als gemarkeerde data; acties alleen via goedkeuring | ✅ getest met een injectiepoging |
| Betaalde AI | nooit automatische terugval; kostenmodus toont betaalde agents | ✅ |
| Sleutels | alleen keyring (ook MCP-toegangssleutel en webhook-adressen); niets in logboek | ✅ |
| Privévenster | geen geschiedenis, `incognito` | ✅ in code; geen geschiedenis getest in de demo |

## Cross-platform (fase 12)

- **Linux**: alle tests (kern 459, app 8, Vitest 82, clippy) en de echte app op een virtueel scherm.
- **Windows en macOS**: compileren en echt starten gebeurt in de workflow "Desktop" bij een release.
  Die kost meer Actions-tegoed; volgens de afspraak start Claude die pas na "Akkoord release".
  Tot dan: **niet** geverifieerd op Windows en macOS.

## Klaar-lijst (Definition of Done, eerlijk)

| # | Eis | Stand |
|---|---|---|
| 1 | AI Connect in de software | ✅ |
| 2 | Ollama gratis lokaal | ✅ (beheer getest tegen nagebootste Ollama; echte Ollama al in "Echt testen") |
| 3 | Wisselen van aanbieder | ✅ (B70) |
| 4 | Claude-app gebruikt echte ARNET-gereedschap via MCP | ✅ gebouwd en echt getest met het programma; ⏳ met de echte Claude-app (founder) |
| 5 | ChatGPT via MCP | ⏳ kan alleen met de online-variant achter een tunnel (apart besluit) |
| 6 | Niet-beschikbare abonnementsfuncties eerlijk vermeld | ✅ |
| 7–9 | Browser met vensters, navigatie, bladwijzers, downloads, externe sites | ✅ op Linux echt; ⏳ Windows/macOS |
| 10 | Inlogbeperkingen met alternatief | ✅ melding: liever gewone browser voor bank/Google-login |
| 11–13 | Agent-zijbalk, pagina lezen, onderzoeksopdrachten | ✅ (lezen + onderzoek; geen klikken, zie hierboven) |
| 14–15 | Echte taken binnen rechten; gevoelige acties met goedkeuring | ✅ |
| 16 | Gebruiker- en werkruimte-isolatie | ✅ één gebruiker per computer; profielen per map (niet op macOS) |
| 17 | Rechten intrekken | ✅ (MCP direct; sleutels vernieuwen) |
| 18 | Gratis nooit stil naar betaald | ✅ |
| 19 | Profielen en sessies | ✅ binnen de grenzen van het systeem (zie hierboven) |
| 20 | Logboek onderscheidt gelukt/mislukt/geweigerd/wachtend | ✅ |
| 21–22 | Bestaande functies werken; tests groen | ✅ |
| 23 | Cross-platform geverifieerd | ⏳ alleen Linux (zie fase 12) |
| 24 | Beperkingen gemeld | ✅ dit document |
| 25 | Commits en PR | ✅ PR #100 |

## Browser op het Dashboard (ontwerp founder, 31-10)

Onder de cijfers op het Dashboard: **tabbladen** (met +), een **adresbalk** (terug, vooruit,
herladen, slotje, openen in eigen venster), een groot vlak met de **website** en rechts de
**AI-assistent** (agent kiezen, vraag over de pagina; taken alleen na goedkeuring). Snelknoppen:
ChatGPT, Claude, Shopify, Gemini, Perplexity.

- **Windows en macOS**: de website staat ingebouwd in het vlak (Tauri "child webview", onderdeel
  `unstable`), op de plek van het vlak; bij scrollen schuift hij mee, alleen het zichtbare deel.
  Het hoofdvenster wordt daarvoor in code gemaakt (`main_window` in `src-tauri/src/lib.rs`) in plaats
  van in `tauri.conf.json`. **Nog niet getest op Windows en macOS**: dat gebeurt in de release-run.
- **Linux**: Tauri zet een ingebouwde webweergave daar in een stapel (de helft van het venster) in
  plaats van op de plek; gezien in de echte app op een virtueel scherm. Daarom opent de website op
  Linux in een eigen venster naast ARNET; het blok toont dat en haalt het venster naar voren.
- **Echt getest (Linux, Xvfb)**: de nieuwe opbouw van het hoofdvenster, de welkomstwizard, het blok,
  een pagina openen via de adresbalk, en dezelfde testpagina die `read_log` probeert: **geweigerd**,
  ook ingebouwd. Bezoek en paginatitel in de geschiedenis.

