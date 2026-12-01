# Oudere releaseteksten van ARNET Desktop

Verplaatst uit `.github/workflows/desktop.yml` (B379): GitHub weigerde de release toen de tekst ±58.000 tekens werd. De nieuwste zes versies staan nog in de releasetekst zelf.

v0.2.1: op Windows openen "YouTube koppelen" en de andere koppelknoppen nu de
browser (eerder opende de map Documenten).

v0.3: opdrachtbalk op de pagina Agents. Typ wat er moet gebeuren; de AI uit
Instellingen (bijv. Ollama, gratis op je eigen pc) maakt er een concept van:
conceptfactuur, groeiplan of antwoord op een klantmail. Je ziet eerst wat er
gebeurt; er wordt nooit iets verstuurd of geplaatst.

v0.4: vragen stellen in de opdrachtbalk ("hoe ging de verkoop deze week?",
"welke facturen zijn te laat?"); het antwoord rekent ARNET zelf uit. En
automatische updates: ARNET meldt een nieuwe versie en installeert die na jouw
klik (Instellingen → Updates), alleen met een geldige handtekening. Deze versie
installeer je nog één keer met de hand; daarna gaat het vanzelf.

v0.4.1: editie kiezen in Instellingen (alle 8 edities), proxy van Windows/macOS
automatisch, demo-voorbeelden tellen nooit mee voor echte cijfers, en de Mac
in het updatekanaal. Vanaf v0.4 kun je deze versie via Instellingen → Updates
installeren.

v0.5: agents-platform. Per agent instellen: AI-model, instructies, autonomie
(0–4), rechten en budget, met versies om terug te zetten. Werkstromen: een agent
werkt een opdracht zelf in stappen af en vraagt goedkeuring waar nodig. Geheugen
(kennis met bron; voorstellen van agents tellen pas na jouw goedkeuring) en
evaluaties (testvragen met score, tokens, tijd en kosten). Verbeterlus: betere
instructies uit fouten, eerst getest, altijd terug te draaien. Developer Edition:
engineering-team van 13 agents dat projecten leest, voorstellen opslaat en tests
draait na goedkeuring. Geen modeltraining; alles getest tegen een nagebootste AI.

v0.6: Creative Studio. Afbeeldingen en video's maken op je eigen computer, gratis en
zonder abonnement: de AI-motor (stable-diffusion.cpp) en open modellen (Z-Image Turbo,
FLUX.1 schnell, SDXL, SD 1.5, Wan 2.2/2.1, Real-ESRGAN) installeer je met één klik,
alleen als jij dat wilt en altijd gecontroleerd. Projecten met storyboard van de
Creative Director, montage (samenvoegen, inkorten, muziek) en een bibliotheek.
Nog niet geprobeerd met een echte videokaart.

v0.6.1: storyboard bewaart je wijzigingen en toont gemaakte scènebeelden vanzelf,
4× vergrote beelden staan bij de resultaten, en als FFmpeg ontbreekt staat er
uitleg voor Windows en Mac (niet alleen Linux).

v0.6.2: Creative Studio gebruikt een vaste, geteste versie van de AI-motor (niet
elke dag een nieuwe). Op de Mac vraagt de motor een Apple-chip en macOS 26.6 of nieuwer;
de app zegt dat vóór de download. Op Windows worden werkgeheugen en vrije
ruimte weer goed gelezen, en als GitHub tijdelijk geen verzoeken toelaat staat er
uitleg in gewone taal.

v0.7: Learning Studio. Je agents werken meteen; hier maak je ze optioneel slimmer met
je eigen kennis: tekst, PDF, Word, Excel/CSV, webpagina's, YouTube-ondertitels en eigen
geluid. Jij kiest voor welke agents, en een les telt pas na jouw goedkeuring (met bron).
Een les kan een vaardigheid worden, maar alleen na een betere testscore, en altijd terug
te draaien. Bronnen kunnen nooit rechten, budget of regels van een agent veranderen.

v0.8: AI Connect, Browser en Apps. Kies je AI (gratis Ollama op je eigen computer, of met
je eigen sleutel bij OpenAI, Claude, Gemini, Mistral, OpenRouter of Groq); de pagina AI
Connect toont of je gratis werkt, beheert lokale modellen en laat de Claude-app ARNET
bedienen (AI-koppeling, standaard uit, alleen met jouw rechten). Nieuwe pagina Browser met
AI Hub en werkruimtes, en op het Dashboard een browser met tabbladen en AI-assistent (op
Windows en macOS ingebouwd, op Linux in een eigen venster); websites hebben geen toegang tot
ARNET. Nieuwe pagina Apps: Gmail,
Outlook, agenda, Instagram/Facebook, Drive, OneDrive, Notion en Zapier/Make/n8n; versturen
en plaatsen alleen na jouw goedkeuring. Verder: welkomstwizard voor nieuwe gebruikers,
kant-en-klare taken, contentkalender en bronnen zoeken (Education).

v0.9: nieuwe gebruikerservaring. Menu in zeven groepen (Home, AI Workspace, Applicaties,
Workflows, Projecten, Activiteit, Instellingen); alle pagina's blijven bestaan, "Apps" heet
nu Koppelingen. Zoeken met Ctrl+K (Mac: Cmd+K), ook zonder AI. Nieuw Home met assistent,
agentstatus, activiteit en snel starten, aan te passen. Eenvoudige of professionele modus,
licht of donker thema en compacte weergave (profiel linksonder). AI Workspace met een
pagina per agent; de statusring toont wat de agent echt doet.

v0.9.1: de 13 agents hebben een eigen portret dat rustig meebeweegt met wat ze echt doen
(rust, bezig, wacht op jou, let op, klaar). Uit te zetten met Avataranimaties (profiel
linksonder); alles lokaal, zonder internet.

v0.9.2: snellere en stabielere app op Windows (browser en knoppen blijven reageren),
een pagina die vastloopt neemt de rest van de app niet meer mee, en beveiligingsherstel.

v0.10: ARNET LLM (preview, AI Connect): een lokale AI-motor (llama.cpp) die zonder internet
en zonder kosten werkt. Je downloadt zelf de motor (Windows x64 en Mac met Apple-chip) en
een open model (GGUF) en kiest die bestanden in ARNET; ARNET controleert elk bestand en kijkt
of je computer genoeg geheugen heeft. Een agent kun je met de hand een proef laten draaien
(Agentinstellingen); agents gebruiken ARNET LLM nog niet vanzelf. Agents kunnen werk
doorgeven aan precies één passende specialist, met herstel na een fout. Business Brain
(Taken): ARNET onderzoekt een bedrijfsprobleem in stappen met bronnen en zegt hoe zeker het
advies is (met Ollama op je eigen pc, alleen na jouw klik). Nieuwe AI-diensten DeepSeek en
xAI (Grok) met je eigen sleutel, en nooit meer stilletjes naar een betaalde AI als de
gekozen AI faalt. Kostenbewaking: grenzen per agent en voor alles samen, kosten worden vooraf
gereserveerd en per aanvraag goedgekeurd, en OpenRouter-kosten kun je naast ARNETs eigen
telling leggen. Getest met nagebootste diensten, nog niet met echte betaalde AI-rekeningen.

v0.11: ARNET LLM is eerlijker en makkelijker. Een foutmelding van de lokale AI heet nooit meer
"uitgevoerd", en bij elk antwoord staat wat er op jouw computer is gemeten (eerste woord, snelheid,
geheugen). In AI Connect download je met één klik een gratis model (Qwen2.5 0,5B of 1,5B, Phi-3 mini),
pas na het licentievinkje en gecontroleerd. Kosten: onbekend verbruik telt nooit als € 0; bij een agent
zoek je de openbare prijs van het model op en reken je om met je eigen koers; een agent kan eerst gratis
lokaal (Ollama) proberen, en een betaalde AI neemt het nooit meer vanzelf over zonder het vinkje
"Betaalde AI mag het overnemen" (let op: geldt ook voor een al ingesteld betaald reservemodel).
Werkstromen vragen de AI om antwoorden in vaste vorm (JSON) en wachten op jou als een betaalde AI is
tegengehouden. Getest met nagebootste diensten en een echte lokale AI; niet met betaalde AI-rekeningen.

v0.12: één assistent met een echt gesprek. Op Home en in AI Workspace praat je met ARIA in
tekstballonnen, zoals in een chat-app; het gesprek wordt bewaard en vervolgvragen worden begrepen. Cijfers
rekent ARNET zelf uit (de AI verzint geen omzet). Vraag je echt werk (iets maken, schrijven of onderzoeken),
dan zet de assistent zelf 1 tot 3 specialisten aan het werk, binnen hun eigen rechten, en schrijft daarna één
samenvattend antwoord. ARNET volgt je taal (Nederlands, Engels, Arabisch) en meldt bij betalen altijd dat dat
via Goedkeuringen gaat. Gemeten met echte gratis modellen: de oude vraagbalk begreep 0 van 27 vragen, de
assistent beantwoordt ze alle 27; met een groter model (7B of meer) zijn de antwoorden duidelijk slimmer.

v0.13: praten met je agents. Rechts staat nu altijd een balk met je actieve agents (met een rode
teller als er iets voor je klaarligt), ARNET Voice en het gesprek; klik op een agent en je praat met die
agent in een eigen, bewaard gesprek. Houd "Houd in om te praten" ingedrukt en praat: spraakherkenning
(Whisper) en voorlezen (Piper, op de Mac de ingebouwde stemmen) werken gratis op je eigen computer; de
onderdelen download je pas na een klik. De microfoon staat alleen aan zolang je de knop vasthoudt. De
KITT-meter beweegt op het echte geluid. Nieuw: Voice Studio (stem per agent, voice-overs als WAV), een
donker grafiet thema en een nieuw portret van ARIA. Getest: spreken en weer verstaan op Linux; nog niet
met een echte microfoon op Windows en macOS.

v0.13.1: spraak verbeterd. Hoorde Whisper (bijna) niets, dan verzon hij soms een zin (bijv. over "TV
Gelderland"); nu zegt ARNET eerlijk dat het geen spraak hoorde, wordt een zachte microfoon versterkt en worden
zulke verzonnen zinnen tegengehouden. Nieuw: het taalmodel "Beste" (Whisper large-v3-turbo, 574 MB, gratis en
op je eigen computer) dat Nederlands veel beter verstaat; ARNET gebruikt automatisch het beste model dat je hebt.

v0.14: nieuw Command Workspace-ontwerp. Menu met Dashboard, Mijn Werk, Agents, Apps, Browser, Projecten,
Automatiseringen, Analytics, Bestanden, AI Studio en Workspaces; een donker (of licht) midden met app-tegels,
echte kerncijfers (of "Nog niet gekoppeld"), omzetgrafiek, Mijn Taken (afvinken), actieve agents en activiteit;
rechts ARIA met tabbladen, drie rode KITT-balken en het gesprek (klik op een agent = gesprek met die agent).
Nieuw: Automatiseringen (taken op vaste tijden, ook via "iedere maandag om 9 uur ..." aan ARIA), antwoorden die
zin voor zin verschijnen, betere overdracht aan specialisten zonder dubbel werk, en doorwerken op de
achtergrond met een icoon bij de klok (standaard uit). Getest met tests en een demo; het icoon bij de klok en
starten bij inloggen zijn nog niet op een echte Windows-, Mac- of Linux-computer geprobeerd.

v0.14.1: spraak werkt beter op je eigen computer. In Voice Studio → Microfoon kies je welke microfoon ARNET
gebruikt en test je hem 4 seconden; hoort ARNET (bijna) niets, dan zegt hij via welke microfoon en wat je in
Windows of op de Mac kunt doen. Verder: een mail of factuur die door een time-out of herstart misschien al is
verstuurd heet "onzeker" en wordt nooit vanzelf opnieuw verstuurd (Klantenservice: "Wel/Niet aangekomen"); een
ontbrekende koppeling geeft meteen uitleg; ARIA belooft geen teamwerk dat niet is gestart en antwoordt bij een
fout in jouw taal. Getest met tests en echte gratis modellen; nog niet met een echte microfoon op Windows of Mac.

v0.15: eenvoudiger en persoonlijker. Instellingen opent met zes tegels en een zoekbalk. Koppelingen: elke dienst
(Gmail, Outlook, Meta, Shopify, YouTube, Twitch, Ollama en meer) opent in een eigen scherm in de stijl van die
dienst, met eerlijke status ("Verbonden" alleen na een echte koppeling of test) en schakelaars voor mail, agenda en
bestanden. Nieuw: een openingswizard in 7 stappen (taal, account, bedrijf, doelen, team, AI, controleren) en de
pagina Mijn team: kies zelf je agents, dezelfde rol mag vaker, en bij archiveren draag je lopend werk over.
ARNET is er nu ook in het Engels en Arabisch (rechts naar links) voor de wizard, het menu en Mijn team.
Bestanden → Downloads toont alle downloads op één plek, met alleen echt gemeten voortgang.
Getest met tests en een demo; inloggen met Google, GitHub of Apple werkt pas als het ARNET-account is ingesteld.

v0.15.1: Apps → Koppelingen → Meer apps: 290 bekende apps (CRM, e-mailmarketing, betalen en verzenden,
boekhouding, projecten, chat en meer) met zoeken en filter. Je verbindt ze via je eigen Zapier, Make of n8n;
ARNET stuurt alleen na jouw goedkeuring een bericht, lezen uit deze apps kan nog niet. Getest met tests en een demo.

v0.16.0: ARIA voert opdrachten uit, zoals "ga naar Facturen", "open Downloads" of "open Meta Ads en laat zien
welke campagnes lopen". ARIA meldt alleen "gelukt" na controle, zegt eerlijk wanneer je eerst moet inloggen,
en de noodstop blokkeert alles buiten ARNET. Updates komen nu via een sneller kanaal. Getest met tests en een demo.

v0.17.0: levende avatars. De 26 avatars zijn nu personages met een eigen gezicht die ademen, knipperen,
rondkijken en reageren op wat er echt gebeurt. ARIA kan een eigen avatar krijgen (Instellingen → Weergave, of
meteen in de welkomstwizard) die luistert, nadenkt en meepraat met de voorgelezen stem; de mond beweegt alleen
op echt geluid. In de aanpas-studio kies je zelf huid, kapsel, kleding en accessoires. Op een trage computer zie
je een eenvoudiger versie. Verder: ARIA zoekt bestanden op naam en opent de rekenmachine of teksteditor, n8n-
workflows beheren na goedkeuring, ARNET Brain met een offline kennisbibliotheek, en beveiligingsherstel.
Avatars getest met tests en in een browser zonder echte videokaart; nog niet op Windows, Mac of een echte videokaart.

v0.18.0: slimmere agents die samenwerken. Een team deelt een teambord met notities en gecontroleerde resultaten;
werk dat stilstaat wordt gemeld, een mislukte deeltaak gaat (alleen-lezen) één keer naar een andere specialist,
en als er geen specialist past kan een tijdelijke hulpagent helpen die alleen leest en daarna wordt opgeruimd.
In de welkomstwizard kies je hoe zelfstandig je team werkt, of geld altijd goedkeuring vraagt en wanneer je
meldingen krijgt. Agents begrijpen vragen in gewone woorden ("open facturen") en geven werk beter door aan de
juiste specialist; getest met een echt lokaal model (qwen2.5:7b via Ollama, 15 van 15 geslaagd). Een antwoord
dat niet tegen echte gegevens is nagekeken, staat erbij als "niet gecontroleerd". Verder: beveiligingsfix bij het
doorgeven van werk en productvideo's met geluid op de juiste lengte. Getest met tests en een automatische
installatie op Windows, Mac en Linux; nog niet door gebruikers.

v0.19.0: ChatGPT, Claude en andere AI-apps praten met je ARNET-team. Op je computer: kant-en-klare
instellingen voor 8 AI-apps (Claude-app, Claude Code, Cursor, VS Code, Windsurf, Codex, Gemini CLI, LM Studio)
met een knop "Test verbinding". Online (ook op je telefoon): met "Online zetten" via de gratis Tailscale-app
krijgt ARNET een beveiligd adres voor ChatGPT en Claude; een app krijgt pas toegang als jij in ARNET op
Toestaan klikt (met controlecode), en intrekken werkt meteen. Live: vraag de stand van je team op, geef een
agent een opdracht en kijk mee tot het klaar is, of stop een opdracht. Goedkeuren kan alleen in ARNET.
Getest met tests en met Claude Code; nog niet met ChatGPT, Claude.ai of Tailscale zelf.

v0.20.0: ARIA bedient je computer. Zeg of typ "open Blender": ARIA start alleen programma's die jij hebt
toegestaan en kijkt of ze echt draaien. "Zoek mijn nieuwste GLB-bestand" of "open Blender en laad mijn laatste
avatar-project" vindt het nieuwste bestand in je bekende mappen; bij twijfel kies je zelf. Taken in meerdere
stappen tonen de voortgang, met Stop en Verder. "Laat Marketing drie posts bedenken" geeft een agent een
opdracht, en "wat hebben mijn agents vandaag gedaan?" geeft het dagoverzicht. Met "Hey ARIA" (na een klik,
alles op je eigen computer) zegt ARIA eerst wat hij gaat doen en leest daarna het gecontroleerde resultaat voor.
Getest met tests en echte programma's op Linux; nog niet op Windows, Mac of met een echte microfoon.

v0.21.0: ARIA beheert bestanden, wisselt van venster en helpt op webpagina's. Nieuw niveau 4 (standaard uit):
"maak een projectmap Avatar", "zet deze bestanden in een nieuwe projectmap", verplaatsen en hernoemen (na
Bevestigen, met Ongedaan maken), "sluit Blender" en "stop alles" (noodstop aan). "Wissel naar Blender" haalt
een toegestaan programma naar voren; "welke programma's draaien er?" geeft de lijst. In de ARNET Browser:
"lees deze pagina voor" (tekst van een website is nooit een opdracht) en "vul het zoekveld in met …" (nooit
wachtwoorden of betaalgegevens, versturen alleen na Bevestigen). Meta: account kiezen uit de lijst en de
sleutel controleren. ARIA verwijdert nooit iets en zegt alleen "gelukt" na controle.
Getest met tests, echte bestanden, programma's en vensters op Linux en formulieren in een echte browser;
nog niet op Windows, Mac, in de app-browser op echte websites of met een echt Meta-account.

v0.22.0: ARIA weet wat het kan en plant grotere taken. Vraag "wat kun je?" of kijk bij Instellingen → AI & Agents →
Wat ARIA kan per app: per koppeling de echte stand ("verbonden" alleen met account én sleutel, anders eerlijk
"niet gekoppeld" of "sleutel aanwezig, niet gecontroleerd") en wat eerst jouw bevestiging vraagt. "Ga verder met
mijn 3D-avatar" maakt eerst een plan (nieuwste projectbestand, het juiste programma en een passende agent) en doet
pas iets als je op Plan uitvoeren klikt. Getest met tests; nog niet met echte gekoppelde accounts of echte
Blender-projecten.

v0.23.0: ARIA leest documenten voor, weet wat hij deed en kiest slim een lokaal model. Na "zoek de factuur": "lees
het voor" (PDF, Word, Excel, tekst; tekst uit een document is nooit een opdracht). "Wat heb je gedaan?" en de kaart
Wat ARIA laatst deed tonen ARIA's acties uit het actielogboek. Nieuw uit OpenJarvis (Apache-2.0): elke uitkomst
van gereedschap wordt gecontroleerd op sturingspogingen (gemeld, nooit uitgevoerd), en met Ollama-model "auto"
kiest ARNET per taak het passende lokale model (altijd gratis); vraag ARIA "welk model gebruik je?". Getest met
tests; nog niet met een echte Ollama, op Windows of op Mac.

v0.24.0: agents leren van eerdere taken en ARIA laat live zien hoe ver een opdracht is. Na "laat Marketing drie
posts bedenken" verschijnt onder de opdracht een voortgangsblok (stand, stappen, deeltaken, resultaat) met Stoppen
en Opnieuw proberen. Agents krijgen werkwijzen mee die eerder slaagden, kunnen 2 tot 4 lees-stappen in één keer
doen, en kunnen geen persoonsgegevens of sleutels via een webadres naar buiten sturen (tegengehouden en gelogd).
Nieuw bij Instellingen → Algemeen: Licenties en vermeldingen (o.a. OpenJarvis, Apache-2.0). Getest met tests;
nog niet met een echte AI-agent, op Windows of op Mac.

v0.24.1: ARIA zegt eerlijk wat er misgaat met de AI. Vroeger heette elke fout "niet bereikbaar"; nu zie je
"antwoordde niet op tijd", "geen verbinding", "proxy" of "certificaat" (vaak een virusscanner), en een te trage
AI wordt niet meer twee keer geprobeerd. Met de lokale AI (Ollama) blijven ARIA's regels en jouw cijfers bij een
lang gesprek altijd bewaard. Nieuw: AI Connect → Verbruik per model; Instellingen → AI & Agents → koppelingen
Intrekken; Instellingen → Privacy & Beveiliging → Geheugen van je agents (exporteren en wissen). Getest met tests;
nog niet met een echte AI, op Windows of op Mac.

v0.24.2: ARIA weet het weer en het nieuws. "Wat voor weer is het morgen in Utrecht?" geeft het echte weer van
Open-Meteo, "laatste technologie nieuws" berichten van NOS en Tweakers met link, altijd met bron en tijd. Na "zoek de
factuur": "vat het samen" of "wat staat erin over de betaling?". Op Windows verschijnt geen zwart venster meer bij
spraakinvoer. Agents kunnen kennis van elkaar gebruiken als jij dat per agent aanzet, en lezen AI-antwoorden
robuuster. Getest met tests en echte weer- en nieuwsbronnen; nog niet in de app op Windows of Mac.

v0.24.3: Het Dashboard heeft een levend neuraal web: ARNET Brain in het midden met ARIA, je agents, tools,
koppelingen, geheugen en meer eromheen. Elk lampje is een echte gebeurtenis (taak doorgegeven, tool gestart,
klaar, mislukt, akkoord nodig); niet gekoppeld blijft grijs en er komt nooit een verzonnen percentage. Klik voor
details, zoom in of vergroot het web. Linksonder in het web laat de Live Shell (alleen meekijken) in gewone regels
zien wat ARNET doet; gevoelige gegevens worden afgeschermd. ARIA zoekt ook op internet: zonder sleutel in Wikipedia, met een eigen
Brave Search-sleutel het hele web, altijd met bron en link. Getest met tests, in de browser en op Windows
(installeren en starten); het web nog niet met echte agents op Windows of Mac.

v0.24.4: Nieuw onder Apps: het Software-register. Eén overzicht van alle software die ARNET kent: je
koppelingen met hun echte stand, 290 apps via je eigen Zapier, Make of n8n (alleen versturen, met jouw
akkoord), de programma's van ARNET OS per editie, aanbevolen apps en de programma's die echt op je computer
staan. Bekijk het per editie of per agent (wat mag elke agent lezen of doen). Alleen kijken: het register
installeert of koppelt niets. Het neurale web op het Dashboard is opgeruimd: niets wordt meer bedekt of raakt
elkaar. Getest met tests en in de browser; de herkenning van programma's nog niet op Windows of Mac.

v0.24.5: Nieuw Dashboard. Het neurale web staat bovenaan, met in hetzelfde venster je begroeting, de aarde op
de achtergrond en de snelkoppelingen. Onder het web staat de ARNET Browser (adres of zoekwoorden, je eigen
browser, AI Hub). In de Live Shell kun je nu ARNET een opdracht geven: die gaat naar ARIA, met dezelfde regels
als de chat (toestemming, noodstop, akkoord, logboek); het is geen terminal. Verder: het gesprek in de
rechterbalk is op een laptopscherm weer goed leesbaar, en ARIA vindt Downloads en Documenten ook op Linux
zonder ingestelde gebruikersmappen. Nieuw onder Mijn Werk: Task Commander. Beschrijf wat er moet gebeuren, de AI
stelt een plan met stappen en agents voor, jij past het aan en start het zelf; plus eigen Skills en een
bibliotheek met werkstromen. Nieuw onder Apps: Connectors. Koppel software van buiten via MCP (een programma op
je computer of een https-adres); elke tool staat eerst uit en alles wat iets verandert vraagt jouw akkoord.
Het neurale web werkt nu direct bij zodra er iets gebeurt, in plaats van om de paar seconden.
Nieuw: ARIA als ontwikkelaar. Agents kunnen openbare code onderzoeken en downloaden, gericht in code zoeken
en wijzigingen maken in een aparte werkkopie (nooit direct in je eigen bestanden), met tests en een opleverstap.
Nieuw onder Apps: het Server-pakket. Installeer met één knop n8n, Metabase of listmonk op je eigen computer
(Docker of Podman nodig; alleen bereikbaar op deze computer). Alle drie zijn echt met containers getest.
ARIA praat veel sneller terug: op een gewone pc van ruim 23 naar ongeveer 2,5 seconden tot het eerste woord.
Spraakherkenning kiest nu een snel model (Voice Studio → Snelheid van gesprekken), ARIA begint te praten zodra
de eerste gecontroleerde zin klaar is, en "Praat" indrukken onderbreekt haar meteen. Op het Dashboard toont
Stemprestaties hoe lang elke stap duurde. Stemmen downloaden werkt weer. Optioneel: ElevenLabs als betaalde stem,
alleen met je eigen sleutel, bevestiging en maandgrens. Gemeten met echte spraakherkenning, AI en stem op Linux;
nog niet met een echte microfoon op Windows of Mac.
Getest met tests en in de echte app op Linux; nog niet op Windows of Mac.

v0.24.6: Nieuw onder Instellingen → AI & Agents: de Voice Library, met acht stemprofielen voor ARIA en je
agents (Documentary Deep NL, Dutch News, Jarvis, Atlas, Aria, Sophia, Cinematic, Casual). Per profiel en taal
zie je wie er echt spreekt: gratis op je eigen computer, of ElevenLabs als je dat zelf aanzet en bevestigt.
Kies een standaardstem en per agent een eigen stem, beluister voorbeelden en stel per stem het model,
stabiliteit, gelijkenis en expressiviteit in. Met je eigen ElevenLabs-sleutel kun je een eigen stem laten
ontwerpen (Voice Design, betaald, alleen na jouw klik). Verder: een voorstel van een agent kan nu als
git-branch worden toegepast (altijd met jouw goedkeuring).
Getest met tests; nog niet met een echte ElevenLabs-sleutel en nog niet op Windows of Mac.

v0.24.7: De Praat-knop (microfoon) staat weer altijd in beeld, ook op een laptopscherm: de foto van ARIA
en de knoppen ernaast zijn daarvoor kleiner op lage schermen. Onder het neurale web staat nu de volledige
ARNET Browser met tabbladen, adresbalk, snelknoppen (ChatGPT, Claude, Shopify, Gemini, Perplexity) en de
AI-assistent. Nieuw ontwerp "Intelligent Futuristic": een modelkiezer zonder typen (ook per agent), een
live statusbalk en een overzichtelijke kostenmodus. Agents kunnen met jouw goedkeuring naar een eigen
git-branch pushen, en downloads zijn te annuleren met voortgang. ARIA-stem: lange vragen worden sneller
herkend (meeschrijvende herkenning), haar mond beweegt mee met de klank, en je kunt optioneel ARIA met je
stem onderbreken en spraakherkenning op de videokaart laten draaien (beide standaard uit).
Getest met tests en in de demo op laptopformaat (1366×768); nog niet op een echte Windows- of Mac-laptop.

v0.24.8: ARIA geeft weer en nieuws nu ook bij gewone vragen ("wat is het weer momenteel in Roosendaal?") en ook
als het opzoeken van je programma's op Windows niet lukt. Vraag je ARIA wat ze kan ("kun je bestanden openen?"),
dan zegt ze ja en hoe je het vraagt, in plaats van dat ze het ontkent; over Shopify zegt ze eerlijk dat ARNET
je winkel leest maar nog geen producten plaatst. De modelkiezer deelt nieuwere modellen (zoals gpt-6-luna) goed
in. Nieuw onder Webshop: zet een nieuw product als concept in Shopify (naam, beschrijving, prijs, foto's).
Er gaat pas iets naar Shopify als jij het voorstel goedkeurt, en klanten zien het product pas als jij het zelf
in Shopify publiceert. Geef je Shopify-app daarvoor eenmalig het recht write_products. Getest met tests en
tegen een nagebootste Shopify; nog niet op Windows of Mac en nog niet met je echte winkel.

v0.24.9: Nieuw onder Webshop → Winkelacties: pas de prijs of de voorraad van een product aan, of publiceer het
(of zet het terug naar concept). Standaard wacht elke wijziging op jouw goedkeuring. Wil je dat de Shopify-agent
klein routinewerk zelf doet, zet dan per soort actie een regel aan met jouw grenzen (bijv. prijs hooguit 10%
anders, voorraad hooguit 20 stuks, hooguit 20 keer per dag) en geef de agent autonomie 3; één pauzeknop zet
alles weer stil. ARNET controleert vooraf of de oude waarde nog klopt en leest achteraf terug of Shopify de
nieuwe waarde echt heeft; dezelfde wijziging gebeurt nooit twee keer. ARIA en de agents kunnen dit ook als je
het in gewone taal vraagt. Geef je Shopify-app daarvoor de rechten write_products en write_inventory.
Getest met tests en tegen een nagebootste Shopify; nog niet op Windows of Mac.

v0.24.10: Nieuw onder Webshop: bol.com. Lees je aanbiedingen en pas prijs of voorraad aan, op dezelfde
manier als bij Shopify (eerst jouw goedkeuring, vooraf en achteraf gecontroleerd). Je Client ID en secret van
bol.com staan alleen in de beveiligde opslag van je computer. Nieuw onder Dashboard → Jouw werkplek →
AI-codeerhulp: "AI-proef starten" laat de QA-agent een klein proefproject met één fout repareren (Node.js en
een AI nodig). Spraak: op Windows kan spraakherkenning nu op de videokaart rekenen (Voice Studio, standaard
uit; zonder videokaart rekent de processor). Op Linux is dat weggelaten, zodat de AppImage weer vanzelf
bijwerkt. Getest met tests, bol.com tegen een nagebootste server; nog niet met je echte bol.com-account en
nog niet op een echte videokaart.

v0.24.11: Spraak op Windows kan nu echt op de videokaart rekenen (Voice Studio → Snelheid van gesprekken →
"Videokaart gebruiken", standaard uit). In 0.24.9 en 0.24.10 ontbrak dat onderdeel nog in de Windows-installer.
Zonder videokaart of zonder Vulkan-stuurprogramma rekent de processor zoals voorheen. Bij Stemprestaties zie je
of de videokaart echt meedeed. Nog niet getest op een pc met een echte videokaart.

v0.24.12: Nieuw onder Webshop: WooCommerce. Vul bij Instellingen → Webshop het adres van je winkel en een
WooCommerce REST-sleutel (Lezen/Schrijven) in; ARNET leest dan je producten en varianten en kan de prijs, de
voorraad en publiceren aanpassen. Net als bij Shopify en bol.com wacht elke wijziging op jouw goedkeuring, of
gaat als routine binnen grenzen die jij instelt; ARNET controleert vooraf of de oude waarde nog klopt en leest
achteraf terug. Een product met een aanbiedingsprijs krijgt geen nieuwe gewone prijs. Getest met tests en
tegen een nagebootste WooCommerce-winkel; nog niet met een echte winkel en nog niet op Windows of Mac.

v0.24.13: ARIA begrijpt je beter. Zeg je "ja graag" of "put marketing on this" nadat ARIA aanbiedt het
team in te zetten, dan gaat het team echt aan het werk (eerder kwam steeds dezelfde belofte terug). "Hey Arya"
(zo schrijft de spraakherkenning de naam soms) breekt een opdracht niet meer, dus ook "what's the weather in
Rwanda" werkt. Een eerdere foutmelding laat ARIA niet meer bij elke vraag "technisch probleem" zeggen, en ARIA
weet dat je via de Praat-knop met haar praat. Bij een foutcode van OpenAI, Gemini of een andere AI zie je nu
ook de uitleg van die dienst (zonder sleutels), en "gestopt na 30 stappen" zegt wat er het laatst misging.
Getest met tests en een nagespeeld gesprek tegen een nagebootste AI; nog niet in de app op Windows.

v0.24.14: ARNET is eenvoudiger. Agents → Alle agents toont het hele team op één scherm: wat elke agent doet,
welk AI-model en welke rechten, met Start/Pauze en "Snel instellen" (AI-model, rechten, zelfstandigheid en een
opdracht, zonder lange instellingenpagina). Met "Eén model voor alle agents" gebruikt iedereen het model uit
Instellingen; een eigen keuze van een agent wordt alleen vervangen als jij dat bevestigt. Rechten kies je als
Aanbevolen, Beperkt of Aangepast, en je ziet vooraf wat er verandert (het recht om te betalen verandert nooit
vanzelf). De tekst is groter (Profiel en weergave → Tekstgrootte: Normaal, Groot of Extra groot), knoppen die je
kunt indrukken zijn groen, en ARIA begrijpt "prima, doe maar" of "nee, laat maar" als antwoord op haar vraag.
Getest met tests en in de demo; nog niet op Windows of Mac.

v0.24.15: Nieuw onder Webshop: voorraad gelijk houden tussen Shopify, bol.com en WooCommerce. Kies de winkel
waar je voorraad klopt; ARNET koppelt producten op SKU (bij bol.com je referentie) en zet bij een verschil een
voorraadwijziging klaar in de andere winkel: met jouw goedkeuring, of als routine binnen jouw grenzen. Met
"Vanzelf gelijk houden" gebeurt dat elk kwartier na nieuwe gegevens; bol.com en WooCommerce worden nu ook elk
kwartier gelezen. Werkt in één richting: een verkoop op bol.com gaat niet vanzelf van de leidende voorraad af.
Getest met tests en nagebootste winkels; nog niet met twee echte winkels en nog niet op Windows of Mac.

v0.24.16: Kortere, overzichtelijke pagina's. In Instellingen klapt elk blok in en staat alleen het eerste open
(AI & Agents is nu ongeveer een zevende zo lang); de AI-diensten staan als tegels naast elkaar. Voice Studio
toont meteen de taal en Snel/Nauwkeurig, de Webshop en Koppelingen zijn korter, en bij de agentinstellingen
staan de technische velden onder "Meer". Onderaan elke pagina valt niets meer achter de balk met knoppen.
Er is niets weggehaald: ingeklapte blokken werken gewoon. Getest met tests en in de demo; nog niet op
Windows of Mac.
Ook nieuw: een agent krijgt alleen nog een taak bij een AI die echt gekoppeld is. Instellingen → AI & Agents →
"AI-modellen: wat werkt nu" toont per AI-dienst of die werkt (gratis te controleren; gebeurt ook vanzelf bij het
opstarten en na het opslaan van een sleutel). Werkt de AI van een agent niet, dan neemt een andere gekoppelde AI
het over: gratis Ollama en de AI uit Instellingen altijd, een andere betaalde AI alleen met jouw vinkje, en geen
betaalde AI als de agent een geldbudget heeft. Bij Agents zet je agents met een AI die niet gekoppeld is in één
keer om (eerst het voorstel, dan pas wijzigen). Getest met tests en nagebootste AI-diensten; nog niet met echte
AI-diensten en nog niet op Windows of Mac.

v0.24.17: Nieuw onder Webshop: Aanvullen. ARNET laat zien welke producten binnenkort op raken en hoeveel je
ongeveer moet bijbestellen (op basis van je Shopify-verkoop van 30 dagen en de levertijd van je leverancier).
ARNET bestelt en betaalt niets. Elke winkelactie staat nu live in het venster onder het neurale web, met de
stappen die echt gebeurden: klaargezet, wacht op jou of routine, uitvoeren, gecontroleerd. Getest met tests en
in de demo; nog niet met je echte winkel en nog niet op Windows of Mac.

v0.24.18: Het aanvulvoorstel (Webshop → Aanvullen) telt nu ook je verkoop op bol.com en WooCommerce mee, op
dezelfde productcode (SKU; bij bol.com je referentie). bol.com laat bestellingen maar 48 uur zien; ARNET bewaart ze
elk kwartier, dus bol.com telt mee vanaf het koppelen. Bij elk voorstel staat waar de verkoop vandaan komt.
Getest met tests en nagebootste winkels; nog niet met je echte accounts en nog niet op Windows of Mac.

v0.24.19: Ollama (gratis AI op je eigen computer) installeer je nu ook vanuit Instellingen → AI & Agents.
ARNET doet eerst een computercheck en raadt één model aan, met één knop. Daaronder staat de lijst met andere
gratis modellen per familie (Qwen, Llama, Gemma, Mistral, DeepSeek-R1, Phi). Bij het downloaden van
spraakmodellen en stemmen zie je nu een laadbalk met MB's en percentage in plaats van "Bezig…". De ingebouwde
browser (ChatGPT, Claude) blijft weer binnen zijn vak bij grotere tekst, en knoppen met witte letters blijven wit
in het lichte thema. Getest met tests en in de demo; nog niet op Windows of Mac en nog niet met een echte download.

v0.24.20: AI Connect, Groei, Dashboard en Marketing zijn korter: wat je dagelijks gebruikt staat bovenaan,
kostencontroles, koppelinstructies en statusblokken zijn ingeklapt (één klik om te openen; niets weggehaald).
ARIA begrijpt nu "open die andere", "de laatste" en "de volgende" na het zoeken naar bestanden, en "lees het
voor" leest het bestand dat je net opende. Een werkkopie meldt een mislukte codewijziging niet meer per
ongeluk als geslaagd. Getest met tests en in de demo; nog niet op Windows of Mac.
v0.24.21: Je ziet nu welke AI het werk deed. Neemt een andere AI een taak van een agent over (omdat de eigen AI
van die agent niet gekoppeld is of niet werkt), dan staat bij Agents → Alle agents "Laatste taak via …" met de
reden. Werkt de eigen AI weer, dan verdwijnt die melding. "Zoals iedereen" heet nu overal "Aanbevolen
(automatisch)". Getest met tests en nagebootste AI-diensten; nog niet met echte AI-diensten en nog niet op
Windows of Mac.

v0.24.22: Veiliger testen op Windows. Laat je een agent de tests van gedownloade code of van een werkkopie
draaien, dan krijgen die tests geen internet: ARNET zet daarvoor tijdelijk een regel in de Windows-firewall en
haalt die na de test weer weg. Windows vraagt daarvoor één keer per testrun om toestemming (kies Ja). Zeg je nee,
dan meldt ARNET eerlijk dat het internet niet dicht is. Getest op een Windows-computer van GitHub; de
toestemmingsvraag zelf en een echte testrun in de app nog niet op een gewone pc.

v0.24.23: ARIA komt tot leven. Bij Instellingen → Weergave kies je hoe ARIA eruitziet: 2D (vast portret),
2.5D (de goedgekeurde ARIA die ademt, knippert, rondkijkt en haar hoofd draait, met een mond die het echte
geluid volgt; de achtergrond staat stil) of 3D (personage). ARIA reageert op de stem en op het werk dat zij
uitzette (bezig, wacht op jou, klaar, fout). Nieuw: het ARNET Brain-web in 3D (Dashboard → Vergroten → 3D:
draaien, van boven en onder bekijken, zoomen), 3D-kwaliteit Eco/Balanced/Ultra en "3D testen op deze computer".
Verder strengere regels voor taken van agents (een schrijfactie naar buiten nooit dubbel). Getest met tests,
in de browser en in de app op Linux zonder grafische kaart; nog niet op Windows, Mac of met een echte
grafische kaart, en de mond nog niet met de echte stem.

v0.24.24: ARNET is betrouwbaarder geworden (Harness 2.0). Een taak is pas klaar na een controle;
een wijziging buiten ARNET (prijs, voorraad, webhook, GitHub) gebeurt nooit twee keer, ook niet na een
nieuwe poging of een herstart. Een fout in één taak legt de rest niet meer stil. Nieuw bij Instellingen →
AI & Agents: "Alleen gratis AI op deze computer" (dan nooit betaalde of online AI). Bij Agents zie je welk
AI-model de laatste taak deed en waarom; in AI Connect staan al het gereedschap en hoe snel het is.
Nieuw rechtenprofiel Ontwikkelaar (werken aan code; uitvoeren altijd met jouw goedkeuring). Het geheugen
waarschuwt voor tegenstrijdige of oude informatie. Bevat ook alles van 0.24.23. Getest met tests en in de
demo; nog niet op Windows of Mac.

v0.24.25: verbeteringen uit een klanttest (ARNET doorlopen als nieuwe webwinkelier). ARNET loopt door als
de sleutelkluis van je computer niet antwoordt (eerder stonden dan alle agents stil tot een herstart).
Voorbeeldcijfers dragen het label "Voorbeeld" bij het getal zelf, en een winkel die nog nooit is gelezen
toont een streepje in plaats van € 0,00. ARIA zegt niet meer dat zij iets ophaalt, opent of start als er
niets is gestart, en noemt de echte oorzaak als een winkelkoppeling mislukt (Shopify, WooCommerce, bol.com).
Een automatisering via ARIA wordt niet meer geweigerd op de lengte van de naam. Na wisselen van
AI-aanbieder blijft het oude model niet staan. Zonder videokaart raadt ARNET een kleiner lokaal model aan.
In de welkomstwizard neemt "Verder" het teamvoorstel over; de uitkomst van "Verbinding testen" staat bij de
knop; de kopjes bol.com en WooCommerce zijn weer zichtbaar. ARIA praat nu altijd uit (op Praat drukken
onderbreekt haar niet meer; Stop wel), met de nieuwe knop Gesprek praat je door zonder steeds te
drukken, en de spraakherkenning blijft in één taal (geen Nederlands en Engels door elkaar). De chat
toont geen dubbele teksten meer, blijft niet hangen en zet documenten en rapporten in duidelijke
kaarten. De witte snelknoppen hebben de huisstijlkleur. Bevat ook: ARIA zegt wie wat doet (zonder AI),
verharding van de winkelkoppelingen en extra stemmen (Jarvis, eigen Piper-stemmen), en alles van 0.24.23
en 0.24.24. De klanttest-verbeteringen zijn getest met tests, in de app op Linux, met een echt AI-model en
(WooCommerce) tegen een echte testwinkel; nog niet op Windows of Mac en niet met een echte Shopify-,
bol.com- of Meta-koppeling. Spraak en gesprek zijn getest met een nagebootste microfoon,
nog niet met een echte microfoon.

v0.24.26: herstel van de stem en verbeteringen uit de klanttest. Opgelost: na een gesprek deed de
microfoonknop soms niets meer en luisterde en praatte ARIA niet (ze bleef hangen op "denkt" of "praat",
bijvoorbeeld als ze niets had verstaan); ARIA komt daar nu vanzelf uit, en Stop maakt alles leeg. In het
gesprek zonder knop volgt ARIA jouw stem in plaats van het achtergrondgeluid: een ventilator, muziek of tv
die zachter is dan jij houdt je vraag niet meer open en wordt niet meegetypt (geen stemherkenning: iemand
die even hard en dichtbij praat, hoort ze nog steeds). ARIA voert zelf uit wat zij zegt: "haal mijn
bestellingen op" haalt de winkelgegevens echt op en meldt per winkel de uitkomst, en bij een bestand dat
niet bestaat zegt ze dat eerlijk. Een taak zonder gekoppelde AI is meteen geblokkeerd met uitleg. Op een
laptopscherm is het gesprek met ARIA ongeveer twee keer zo hoog en blijft de Praat-knop zichtbaar. Na de
welkomstwizard komt er geen voorbeeldwerk meer tussen je eigen werk. Getest met tests en in de app op
Linux; de stem alleen met nagebootste geluidsniveaus, nog niet met een echte microfoon, en niet op
Windows of Mac.

v0.24.29: de stem loopt niet meer vast na een lang gesprek. Twee oorzaken aangepakt: de stemmotor
kon eindeloos blijven wachten op één zin en hield dan alle volgende zinnen tegen (nu een tijdslimiet
per zin, daarna start hij opnieuw), en ARNET opende voor elke zin een nieuw geluidskanaal (nu één vast
kanaal voor praten en één voor luisteren). Bevat ook alles van 0.24.27 en 0.24.28. De stem is
getest met tests en een nagebootste geluidskaart, nog niet met de echte stemmotor of een echte
microfoon, en niet op Windows of Mac.

v0.24.30: nieuwe werkplek in de stijl van een professioneel desktopprogramma. Een strakke titelbalk met
eigen vensterknoppen (het venster heeft geen gewone titelbalk meer op Windows en Linux), vaste panelen
links en rechts, een donker werkvlak, scherpere letters (Inter en JetBrains Mono, zitten in de app) en
neongroene hoofdknoppen. Bij het openen verschijnt een startscherm met snelle acties, je agents, recente
werkruimtes en wat er echt in je bedrijf gebeurde; uit te zetten met "Niet meer tonen bij opstarten" en
altijd terug via de titelbalk. Alle functies zijn gebleven. Getest met tests, in de browser en in de app op
Linux; nog niet op Windows (scherpte bij 125%/150%) of Mac.

v0.24.31: computertoegang voor je agents, en een reeks verbeteringen uit de klanttest. Nieuw bij
Instellingen → AI & Agents → Computertoegang: je kiest zelf in welke mappen op je computer agents mogen
werken. Lezen mag in een vrijgegeven map; wijzigen alleen waar je dat per map aanzet, en dan vraagt ARNET
je goedkeuring voor elke wijziging. Niets wordt stil overschreven of gewist: er komt een reservekopie, die
je in hetzelfde scherm kunt terugzetten. Je kunt ook per programma (git, npm, node, python, cargo)
toestaan dat agents het draaien, alleen in vaste vormen en met goedkeuring per opdracht; geen vrije
opdrachten. Verder: WooCommerce koppelen met één knop "Opslaan en testen", foutmeldingen van WooCommerce,
bol.com en de sleutelopslag in gewone taal, ARNET Brain zegt of de noodstop of de demomodus aan staat, en
de startwizard slaat de lege stap "Account" over en zet een foutmelding bij het veld. Getest met tests op
Linux; de computertoegang is nog niet getest op Windows of Mac en nog niet met een echt AI-model.

v0.24.32: herstel en uitbreiding van de computertoegang, en de nieuwe pagina Sessies. Hersteld: in
0.24.31 werd "Wijzigen toestaan" aan- of uitzetten bij een map die al was vrijgegeven niet bewaard (het
scherm toonde de nieuwe stand, ARNET hield de oude). Nieuw: heeft een agent een map nodig, dan vraagt hij
dat zelf en verschijnt de vraag boven het gesprek met ARIA, met de map, het niveau, wat het betekent en
hoe je het terugdraait; jij tikt op Goedkeuren of Afwijzen. Ook de goedkeuringen voor het wijzigen van een
bestand en het draaien van een programma staan daar. Computertoegang is een eigen blok bij Instellingen →
AI & Agents. Agents kunnen via de computertoegang ook de tekst uit PDF, Word en Excel lezen (PDF alleen
waar pdftotext staat). Verder de pagina Sessies: gesprekken als losse sessies met zoeken, vastpinnen,
archiveren, bijlagen, een eigen AI-model per sessie, stoppen, en de echte werkstappen bij een antwoord.
Getest met tests op Linux; nog niet op Windows of Mac, en het vragen van toegang is nog niet getest met
een echt AI-model.

v0.24.33: een rustiger Dashboard en antwoorden zoals bij ChatGPT en Claude. Op het Dashboard staat nu de
grote chat met je sessies, waar eerst het neurale web stond. De rechterbalk is opgeruimd: een kleine kop
met ARIA, een nieuwe stem-visualizer in de huisstijl (groen als jij praat, paars als ARIA spreekt; hij beweegt
alleen op echt geluid), het neurale web (Vergroten toont alles) en je team. Op het Dashboard gaat wat je zegt
naar de grote chat; op andere pagina's staat het gesprek ingeklapt onderaan de balk. Toegangsverzoeken van
agents staan altijd bovenaan de balk. Bij een antwoord zie je de echte werkstappen (verbinden, schrijven,
controleren, team inzetten) en, als het model die meestuurt, de redenering. Verder: andere AI's (via de
AI-koppeling) mogen alleen lezen in mappen die je hebt vrijgegeven, als eigen recht dat standaard uit staat,
en voor gratis lokale AI kies je per rol (klein, midden, groot) een model. Op Linux (X11) kan een agent
nu ook een programma bedienen met muis en toetsenbord: hij laat je eerst de precieze stappen zien en doet
ze pas na jouw goedkeuring; het staat standaard uit (Instellingen → Computertoegang) en ARNET zelf en
wachtwoordvensters worden nooit bediend. Op Windows en Mac kan dat nog niet. Getest met tests en in de
demo; nog niet met een echte microfoon, op Windows of op Mac.

v0.24.34: afbeeldingen maken vanuit de chat, en de werkstappen blijven bewaard. Vraag ARIA om een
afbeelding, poster, logo of tekening: de Creative Director maakt hem in de Creative Studio (op je eigen
computer, gratis) en in het gesprek zie je de echte voortgang en daarna het beeld zelf; mislukt het, dan
staat de reden erbij. Daarvoor moeten de AI-motor en een beeldmodel in Studio → Modellen staan. Bij elk
antwoord blijven de werkstappen en de redenering van het model bewaard, ook na het herstarten van de app.
Verder: een agent kan, alleen met jouw goedkeuring per keer, een beeld van het venster van een toegestaan
programma aan zijn AI laten zien (meekijken; nooit ARNET zelf of een wachtwoordvenster); er is een
werkverslag per opdracht om te bewaren of te delen (gevoelige gegevens afgeschermd), en een vaste set
e-commercetaken om AI-modellen eerlijk te vergelijken. Getest met tests en in de demo; nog niet met een
echt beeldmodel of op Windows en Mac.

v0.24.36: bedienen en meekijken werken nu op Windows, Mac en Linux. Een agent kan een programma dat je
hebt toegestaan bedienen met muis en toetsenbord en ernaar kijken, altijd pas na jouw goedkeuring van de
precieze stappen of van het ene beeld; het staat standaard uit (Instellingen → Computertoegang) en ARNET
zelf en wachtwoordvensters worden nooit bediend of bekeken. Nieuw is de Mac. macOS vraagt daarvoor twee
toestemmingen: zet je de bediening aan, dan toont macOS zijn eigen vraag; geef ARNET toestemming bij
Systeeminstellingen → Privacy en beveiliging → Toegankelijkheid en Schermopname en start ARNET opnieuw.
Op de Mac betekent "ctrl" in een toetscombinatie de Command-toets. Rechtzetting bij v0.24.34: bedienen en
meekijken op Windows zaten al in die versie en waren toen al getest op een Windows-testmachine. Getest op
een virtueel Linux-scherm, een Windows-testmachine (Kladblok) en een Mac-testmachine (Teksteditor); nog
niet door een mens op een echte Windows-computer of Mac, en nog niet met een echt AI-model dat meekijkt.
Linux werkt alleen met X11, niet met Wayland.

v0.24.37: de chat werkt zoals bij ChatGPT en Claude, en ARIA voert opdrachten echt uit. Het antwoord
verschijnt woord voor woord. In het invoervak staat een plusknop (foto's uploaden, bestanden uploaden,
plugins) en rechts een microfoon voor het doorlopende gesprek met ARIA. Een foto bekijkt ARIA met een AI
die beelden kan zien; kan jouw AI dat niet, dan zegt ze dat eerlijk. ARIA opent nu zelf websites
("open browser en ga naar google", "open bol.com"), zoekt op Google, start programma's, opent schermen en
zoekt bestanden, ook een paar stappen na elkaar; veranderen, versturen, betalen en verwijderen vragen
altijd eerst jouw goedkeuring. De sessielijst is rustiger, met een menu achter de drie puntjes, en je
gesprek blijft open als je naar een andere pagina gaat en terugkomt. Rechts staat nu "Wat ARIA voor je
heeft": kaarten om doorheen te bladeren met het weer (met een bewegend weerbeeld), nieuws, je taken,
links en documenten. Getest met tests en in de demo; nog niet met een echte AI, een echte microfoon of
op Windows en Mac.

v0.24.38: herstel van het automatisch bijwerken op de Mac. Sinds v0.24.35 kregen Mac- en Linux-gebruikers
geen automatische update meer: door de nieuwe 3D-avatars (MicroDucks) waren de updatebestanden te groot
geworden voor het updatekanaal. De avatars nemen nu veel minder ruimte in (de app is ongeveer 25 MB kleiner
per systeem) en zien er precies hetzelfde uit. Sta je op een Mac of Linux nog op v0.24.34: daar zitten
bedienen en meekijken op de Mac (v0.24.36), de avatars (v0.24.35) en de vernieuwde chat (v0.24.37) nu ook in. Krijg je deze versie op
Linux niet vanzelf aangeboden, download dan de installer met de hand; de Linux-versie zat al dicht tegen de
grens en dat lossen we apart op. Getest: de avatars zijn byte voor byte gelijk aan de oorspronkelijke
modellen en verschijnen in de app in een browser; nog niet door een mens op Windows, Mac of Linux.

v0.24.39: ARIA kent je winkel. Ze krijgt prijzen, voorraad, maten en bestellingen uit je opgehaalde
winkelgegevens mee en vindt je winkelvoorwaarden in de kennisbibliotheek (Leren → Kennis). Eenvoudige
vragen ("wat kost de plaid?", "hoe staat bestelling 1003 ervoor?", "wat is uitverkocht?") beantwoordt
ARNET direct uit de winkelgegevens, zonder AI. Bij een klacht, een dreiging met een review of een belofte
namens de winkel zet ARIA de regel over de eigenaar uit je eigen voorwaarden erbij. ARIA zegt niet meer
dat ze een korting gaf, een prijs verlaagde of iets terugbetaalde: dat beslis jij. Getest met 100
winkelvragen op een nagebootste winkel: 12 goed in de vorige versie, 76 met het gratis lokale model
qwen2.5:7b. Niet getest met een echte winkel of een betaalde AI, en niet door een mens op Windows of Mac.

v0.24.40: wat op jou wacht, staat boven in de rechterkolom. Vraagt een agent je goedkeuring, dan zie je
daar wie, wat en het bedrag, met Goedkeuren en Afwijzen; staat werk stil tot jij iets doet (bijvoorbeeld
een ontbrekende koppeling), dan staat de reden erbij. De melding verdwijnt zodra er niets meer openstaat.
Leerbank: je kunt een opgeschoonde bijdrage nu zelf versturen (Instellingen → AI & Agents), alleen met
toestemming, ingelogd en per bijdrage; een verstuurde bijdrage kun je intrekken en wissen. Vragen over
regels die veranderen (belasting, platformregels) krijgen een vaste nacontrole: geen tarief of termijn
uit het taalmodel zelf, en bij "auto" gaan ze naar het grootste lokale model. De knoppen in de vergrote
weergave van het neurale web werken weer. Getest met de automatische tests en een nagebootste server;
niet tegen het echte leerbank-account en niet door een mens op Windows, Mac of Linux.

v0.24.41: meldingen onder "Wacht op jou" kun je zelf sluiten, met een kruisje per melding of "Alles
verbergen". Er wordt daarmee niets beslist: goedkeuringen blijven op de pagina Goedkeuringen en
vastgelopen werk bij Opdrachten. Een gesloten melding blijft weg; alleen wat daarna nieuw op je wacht,
verschijnt. In de chat kun je meteen door typen: je hoeft niet meer op het invoerveld te klikken, je kunt
al typen terwijl ARIA antwoordt, en daarna staat de cursor weer in het veld. Getest met de automatische
tests; niet door een mens op Windows, Mac of Linux.

v0.24.42: Nieuw onder Webshop: Amazon. Vul bij Instellingen → Webshop → Amazon de sleutels van je eigen
Amazon-ontwikkelaarsapp en je Verkopers-ID in; ARNET leest dan je listings en kan prijs en voorraad (eigen
verzending) aanpassen, met jouw goedkeuring of als routine binnen jouw grenzen. Amazon controleert elke
wijziging eerst; pas als Amazon "goed" zegt, past ARNET echt aan. Andere instellingen (zoals een aanbiedingsprijs
of je verzendtijd) blijven staan. Voorraad gelijk houden werkt ook met Amazon. Getest met tests en een
nagebootste Amazon; nog niet met een echt Amazon-account en nog niet op Windows of Mac.

v0.24.43: ARIA onthoudt het gesprek beter. Vervolgvragen zoals "En vergelijk dat met vorige week" of "maak dat
idee goedkoper" begrijpt ze nu: bij een online AI zoals GPT-4.1 gaat het gesprek als echte berichten mee.
Wat ARIA in het scherm deed (zoeken op internet, een pagina lezen, het weer, bestanden zoeken) staat met de
uitkomst in het gesprek, ook na herladen. En "zoek dat op internet" of "zijn die uitverkocht?" gaat over waar
je het net over had, in plaats van te zoeken naar het woord "dat". Getest met tests en met het echte GPT-4.1;
niet door een mens in de app op Windows, Mac of Linux.

v0.24.44: Webshop weet meer over je winkels. Nieuw is "Rechten per winkel": ARNET zegt per winkel wat het mag
(lezen, prijs, voorraad, publiceren) en wat er ontbreekt, vóórdat je iets probeert. Ook nieuw is
"Bedrijfscontext per winkel": per winkel de verkoop van 30 dagen, wat het best verkoopt, wat bijna op is,
wat op jou wacht en jouw doelen. Doelen voeg je daar zelf toe. ARIA en de agents gebruiken dit als basis
voor advies. Zonder gegevens staat er "geen gegevens", nooit 0. Getest met tests en een nagebootste
Shopify; nog niet met echte winkels en niet door een mens op Windows, Mac of Linux.

v0.24.45: ARIA nog betrouwbaarder in gesprekken. Zoekresultaten en tekst van websites gaan naar de AI als
informatie van buiten, niet meer alsof ARIA het zelf zei: een website kan de AI zo minder makkelijk sturen.
Biedt ARIA aan het team in te zetten en vraag je tussendoor eerst bijvoorbeeld het weer op, dan telt "ja" daarna
nog steeds. Getest met tests en met het echte GPT-4.1; niet door een mens in de app op Windows, Mac of Linux.

v0.24.46: Het team werkt samen aan je winkel. Nieuwe werkstroom "Winkeltaak met het team": Growth bekijkt de echte
cijfers, Finance toetst aan je doelen, de Shopify-agent zet één wijziging klaar die op jouw goedkeuring wacht, en de
directeur vat samen. Nieuw in Webshop: "Vanzelf bij lage voorraad" (standaard uit). Zet je het aan, dan start ARNET
zelf die werkstroom als een product bijna op raakt, hooguit één keer per week per product; je krijgt een
aanvulvoorstel en ARNET bestelt niets. Verder een rustigere app: een linkerkolom met zeven onderdelen, en niets meer
onder de onderbalk of buiten beeld. Getest met tests en in de demo; nog niet met je echte winkel en niet door een
mens op Windows, Mac of Linux.

v0.24.47: ARIA weet beter wat ARNET kan. Ze verzint geen koppelingen meer (zoals Twitch of CJ Dropshipping) en
ontkent niet meer wat ARNET wél kan (zoals op Instagram posten na goedkeuring of elke maandag een rapport). Ze noemt
geen verzonnen marktcijfers meer als feit, ziet onbetaalde bestellingen, en "pas die offerte aan" zet het team echt aan
het werk. Getest met tests en met 100 vragen aan het echte GPT-4.1; niet door een mens in de app.

v0.24.48: De vereenvoudigde app is nu ook op een smal venster en in de lichte weergave goed te gebruiken. Op een
smal scherm (of een laptop met grote letters) tik je op een pictogram en zie je alles wat eronder valt; eerder
ontbrak daar het menu. In de lichte weergave is het noodstop-venster weer goed leesbaar. Zoeken op een oude naam
(zoals "AI Connect" of "Dashboard") vindt de pagina onder de nieuwe naam, en de AI-status bovenin zegt hetzelfde
als ARIA. Getest met de automatische tests en in de browserversie; niet door een mens op Windows, Mac of Linux.

