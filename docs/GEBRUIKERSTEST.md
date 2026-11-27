# Gebruikerstest ARNET: evaluatie en verbeterlijst (fase 1)

Datum: 26-11-2026 · Versie: `main` 86de6ffb (na 0.24.45) · Er is niets aan de app veranderd.

## Hoe er getest is

- **Wat:** de demoversie van de app in een browser (Chromium), met voorbeeldgegevens. Dezelfde schermen als de
  Desktop-app, maar zonder echte AI, echte winkel of echte database.
- **Hoe:** alle 40 pagina's automatisch geopend en gemeten (tekstgrootte, knopgrootte, fouten op de achtergrond,
  tekst die buiten beeld valt), op een groot scherm (1440 × 900) en een laptop (1366 × 768). Daarnaast tien taken
  uitgevoerd zoals een oudere ondernemer dat zou doen: factuur maken (leeg en ingevuld), ARIA een vraag stellen,
  goedkeuring geven, noodstop, instellingen, lichte weergave, zoeken naar "btw", alles met het toetsenbord.
- **Beoordeling:** twee aparte beoordelaars hebben alle schermafbeeldingen bekeken met de ogen van een 65-plusser;
  de belangrijkste punten heb ik zelf nagecontroleerd.
- **Niet getest:** de echte Desktop-app op Windows, Mac of Linux; echte AI (Ollama of online); een echte winkel;
  een echte oudere gebruiker. Punten die alleen in de demo kunnen spelen, staan als "controleren in echte app".

## Wat goed gaat

- Geen enkele fout op de achtergrond tijdens alle 40 pagina's en 10 taken; geen wit of vastgelopen scherm.
- Zoeken werkt goed: "btw" vindt direct Boekhouding en biedt aan ARIA te vragen.
- Noodstop vraagt eerst bevestiging, met een reden en "Annuleren".
- Toetsenbord: met Tab kom je logisch langs bovenbalk en menu.
- Geld-acties en versturen gaan via goedkeuring; dat is overal netjes uitgelegd.
- Relaties, Bestanden en Instellingen zijn rustig en duidelijk.

## Top 10 verbeteringen (belangrijkste eerst)

| # | Ernst | Wat er mis is | Waar | Voorstel |
|---|---|---|---|---|
| 1 | **Kapot** | De zwevende knoppenbalk onderaan dekt knoppen af. Op een laptop is **"Concept opslaan" bij Facturen niet te bereiken**, ook niet na scrollen. Ook: "Plannen" (Livestream), knop bij Grootboek, downloadknop bij Video, het ARIA-invoerveld | Overal, vooral laptop | Onderbalk weghalen (doet hetzelfde als de linkerkolom) of ruimte onder de pagina reserveren |
| 2 | **Kapot** | Lege factuur opslaan geeft **geen enkele melding**: je weet niet of er iets gebeurde | Facturen | Duidelijke melding bij het veld: "Vul de naam van de klant in" |
| 3 | **Kapot** | De AI-status spreekt zichzelf tegen: "Ollama niet bereikbaar", "Offline: AI niet klaar", "ARNET Brain **Live**" en "Ollama draait met 1 model" tegelijk | Bovenbalk, rechterpaneel, AI Connect | Eén status op één plek, in gewone taal: "AI staat aan" / "AI staat uit – zo zet je hem aan" |
| 4 | **Kapot** | Tekst loopt buiten het kader: Noodstop-venster ("…vastgelegd in het actielogboek" loopt eruit), btw-veld "21%" bij Facturen, tabel Software-register, meldingen in het welkomstvenster, "Afb…" | Diverse | Tekst laten afbreken; tabellen passend maken |
| 5 | **Verwarrend** | **Veel te veel plekken om een opdracht te geven**: zoekbalk, Dashboard-chat, Sessies (zelfde gesprek), Agents › Opdracht geven, Task Commander, Snelle Opdrachten, welkomstvenster | Overal | Eén plek: ARIA. De rest verwijst daarnaartoe |
| 6 | **Verwarrend** | **Dezelfde goedkeuring op vijf plekken** (Wacht op jou, Goedkeuringen, Meldingen, twee belletjes met verschillende getallen, welkomstvenster); "2 goedkeuringen wachten" terwijl er 1 is | Bovenbalk, rechts, Mijn Werk | Eén teller, één plek ("Wacht op jou"); belletjes samenvoegen. Telling controleren in echte app |
| 7 | **Verwarrend** | **Vaktaal en Engels** op bijna elk scherm: Command Workspace, Workspaces, Task Commander, Skills, Connectors, MCP, npx, Docker, SMTP, CAMT.053, XAF, UTM, SEO, FFmpeg, whisper.cpp, Growth Commander, Autopilot, llama3.1:8b, Finance-agent | Overal | Gewone woorden, of uitleg met "?"; technische schermen alleen in "Alle functies" |
| 8 | **Verwarrend** | **Overlappende schermen**: vijf voor koppelen (Koppelingen, Connectors, Software-register, Server-pakket, AI Connect); vijf voor geld (Financiën is leeg, Boekhouding en Grootboek overlappen); twee agent-schermen onder Agents ("Overzicht" en "Agents"); drie ingangen voor video; twee voor downloads | Menu | Samenvoegen onder één dak, met tabbladen (zie indeling hieronder) |
| 9 | **Leesbaar** | Kleine en grijze tekst: op AI Connect 294 stukjes tekst kleiner dan 14 px, Voice Studio 255, Agents 189; de statusregel bovenaan in klein computerlettertype; grijze knoppen die uitgeschakeld lijken ("Aanbevolen rechten", "Installeren", "Stand opslaan") | Diverse | Basistekst 16 px, knoppen minimaal 44 px hoog, geen grijs-op-grijs |
| 10 | **Leesbaar** | Lichte weergave is half: alleen het midden wordt licht, menu, rechterpaneel en onderbalk blijven donker | Hele app | Lichte weergave helemaal doorvoeren (fijn voor oudere ogen) |

## Overige bevindingen per scherm

- **Welkomstvenster:** agents heten "CEO", "Creative Director", "Growth Commander"; knop "Naar de studio" is onduidelijk.
- **Dashboard:** "Voorbeeldcijfers" maar er staan geen cijfers; naast ARIA ook "Algemene vraag aan Brain" (wie spreek je aan?).
- **Taken:** tegenstrijdige uitleg over werken op de achtergrond; mislukte taak zonder knop "opnieuw proberen".
- **Task Commander:** "Plan voorstellen (AI)" uitgeschakeld zonder uitleg waarom.
- **Actielogboek:** zegt "nog geen acties" terwijl er wel activiteit is (controleren in echte app).
- **Agents › Agents:** meer dan tien taakknoppen naast elkaar; knop heet "Begrijpen".
- **Dropshipping en Financiën:** vrijwel lege schermen met alleen een verwijzing.
- **Klantenservice:** "Nu ophalen" staat er terwijl Klantenservice uit staat.
- **Boekhouding / Grootboek / Bank:** belastingrubrieken 1a–5b, "Memoriaal", "Auditfile", "2026-Q4" in plaats van "okt–dec 2026".
- **Browser:** drie soorten browser plus "AI HUB" plus "Agent bij deze pagina": te veel keuzes.
- **Creative Studio / Video / Voice Studio:** veel technische modelnamen en downloadgroottes; "Engels werkt het best" past niet.
- **Instellingen:** "Herstel standaardinstellingen" staat los als gewone knop, makkelijk per ongeluk aan te klikken.
  **Tekstgrootte** (Normaal / Groot / Extra groot) staat achter de profielknop rechtsboven ("JI") én bij Instellingen ›
  Algemeen › Weergave (correctie in fase 4: eerst gemist), maar was niet te vinden met zoeken; dat kan nu wel. De metingen zijn gedaan met de standaard "Groot".
- Niet als fout meegenomen: Amerikaanse datums (11/26/2026) bleken door de taal van de testbrowser te komen; met
  Nederlandse taal staan ze goed.

## Voorstel nieuwe indeling ("onder één dak")

Linkerkolom met 7 onderdelen; met "⋯" klapt alles eronder uit. In "Eenvoudig" zie je per onderdeel de 3 meest
gebruikte; in "Alle functies" alles. Niets verdwijnt: elke regel uit de functielijst krijgt een plek.

| Onderdeel | Direct zichtbaar | Onder "⋯" (huidige pagina's) |
|---|---|---|
| **Vandaag** | Overzicht, Wacht op jou | Meldingen, Actielogboek |
| **ARIA** | Gesprek | Sessies, Taken, Task Commander (als "Plannen") |
| **Winkel** | Webshop, Bestellingen, Klantenservice | Dropshipping, Inkoop, Livestream |
| **Geld** | Facturen, Offertes, Bank | Financiën + Boekhouding + Grootboek (samen, met tabbladen), Uren |
| **Klanten en reclame** | Relaties, Marketing | Groei, Creative Studio, Video, Voice Studio |
| **Hulpjes** (agents) | Mijn hulpjes, Goedkeuringen | Automatiseringen, Learning Studio, Projecten |
| **Gereedschap** | Bestanden, Browser | Downloads, Koppelingen + Connectors (samen), Software-register, Server-pakket, AI Connect |
| Instellingen (onderaan) | | Workspaces, tekstgrootte (nu verstopt onder de profielknop), weergave |

En verder: de zwevende onderbalk weg (dubbel met de linkerkolom), het rechterpaneel standaard smaller, één
AI-status, één goedkeuringsteller.

## Getallen

- 40 pagina's, 480 knoppen en tabbladen (zie `FUNCTIELIJST.md`).
- 0 fouten op de achtergrond; 0 vastlopers.
- 6 punten "kapot", ±25 "verwarrend", ±10 "leesbaar".

## Fase 2: opgelost (B330)

- **1 en 2 (onderbalk, lege factuur):** de oorzaak bleek de tekstgrootte "Groot" (115%). In de browser-demo, en in de
  app alleen als de vensterzoom mislukt, werd die met CSS-zoom gedaan; dan bleef de vensterhoogte onvergroot en viel
  het onderste stuk van de app onder het venster (een tweede schuifbalk; de bovenbalk schoof weg). De melding bij een
  lege factuur bestond wel ("Controleer aantal en prijs…", "Vul de naam van de klant in"), maar viel buiten beeld.
  Nu schaalt de vensterhoogte mee (`--app-vh`). In de echte Desktop-app wordt normaal de vensterzoom gebruikt; daar
  speelde dit waarschijnlijk niet (niet getest op Windows/Mac).
- **3 (AI-status):** bovenbalk zegt nu in gewone taal "AI niet klaar" / "AI staat aan" (zelfde woorden als ARIA);
  ARNET Brain zegt "Actueel" in plaats van "Live"; de demo zegt bij AI Connect dat het een voorbeeld is.
- **4 (buiten het kader):** noodstop-venster breekt weer af; statusregel bovenaan loopt door op een tweede regel in
  plaats van rechts weg te vallen; regels van factuur, offerte en inkoop passen in de kaart; tabel in Voice Studio
  schuift binnen de kaart; meldingen in het welkomstvenster eindigen met "…" in plaats van afgesneden.
- Na de reparatie op 1440 × 900 en 1366 × 768 alle 40 pagina's opnieuw gecontroleerd: niets meer buiten het middenvlak
  behalve de tabel van het Software-register, die bewust binnen zijn kader zijwaarts schuift.

## Fase 5: opnieuw getest, voor en na (B341)

Dezelfde metingen en taken als in fase 1, op `main` na fase 4, in de browser-demo (1440 × 900 en 1366 × 768, plus
1100 × 720 en 700 × 900 voor smalle vensters).

| | Voor (fase 1) | Na (fase 5) |
|---|---|---|
| Pagina's / knoppen en tabbladen | 40 / 480 | 40 / 480 (dezelfde 374 unieke knoppen; alleen 9 pagina's hebben een nieuwe naam) |
| Fouten op de achtergrond | 0 | 0 |
| Onderdelen in de linkerkolom | 11 (Apps met 18 pagina's) | 7 + "⋯" per onderdeel |
| "Concept opslaan" op een laptop | niet te bereiken | zichtbaar, melding bij lege factuur zichtbaar |
| Tweede schuifbalk / bovenbalk schuift weg | ja | nee |
| Tekst buiten het kader (noodstop, statusregel, factuurtabel) | ja | nee |
| Zwevende onderbalk over knoppen | ja | weg |
| AI-status | sprak zichzelf tegen | één bron, gewone woorden |
| Lichte weergave | alleen het midden | hele app |
| Tekstgrootte vindbaar via zoeken | nee | ja |
| Kleine letters (< 14 px) en kleine knoppen binnen de pagina's | 4.592 / 672 | 4.713 / 699 (niet aangepakt) |

Alle taken lukten: factuur (leeg en ingevuld), ARIA een vraag stellen, goedkeuren (teller verdwijnt), noodstop,
zoeken op "btw", tekstgrootte zoeken, Grootboek via "⋯" in de eenvoudige weergave, lichte weergave, toetsenbord.

**Aparte beoordeling.** Een aparte agent heeft de wijzigingen van fase 2–4 nagekeken zonder mijn conclusies. Opgelost
na de beoordeling:
- smal venster (telefoonbreed): er was geen menu meer na het weghalen van de onderbalk; nu blijft een smalle kolom
  met pictogrammen staan;
- pictogrammenstand (tablet, laptop met grote letters): een klik op een pictogram opent nu "alles onder …"
  (anders waren de pagina's onder een onderdeel daar niet te bereiken); de pictogrammen hebben een naam voor
  schermlezers;
- het "⋯"-menu past altijd in het venster, staat goed bij rechts-naar-links (Arabisch), en Escape zet de focus terug;
- zoeken op een oude naam ("AI Connect", "Task Commander", "Dashboard" …) vindt de pagina onder de nieuwe naam;
  het zoekvenster noemde het nieuwe "Overzicht" ten onrechte "AI Workspace";
- verwijzingen naar "Mijn Werk" en "AI Connect" in de app gebruiken de nieuwe namen;
- de AI-status bovenin gebruikt dezelfde bron als ARIA rechts (de gekozen aanbieder, niet alleen Ollama);
- lichte weergave: het noodstop-venster was donker met donkere tekst (in fase 4 ontstaan), de noodstopknop en het
  tellertje bij Gereedschap waren slecht zichtbaar;
- "Plannen" heeft een eigen pictogram; schermhoogtes van vensters schalen mee met de tekstgrootte.

**Nog open (eerlijk):**
- de inhoud van de pagina's zelf: veel kleine, grijze tekst en vaktaal (SMTP, CAMT.053, MCP, FFmpeg …) en
  overlappende schermen (vijf voor koppelen, vijf voor geld) — volgende ronde;
- de nieuwe menuteksten ("Vastgezet", "Alles onder …", "Eenvoudig") zijn nog niet vertaald naar Engels en Arabisch;
- namen die nog op elkaar lijken: "Hulpjes", "Mijn hulpjes", "Hulpjes instellen"; "Koppelingen" en "Koppelingen (gevorderd)";
- niet getest in de echte Desktop-app op Windows/Mac/Linux en niet door een echte oudere gebruiker.

## Volgende stap (wacht op akkoord)

Een nieuwe versie met fase 4 en 5, zodat de gebruiker dit echt ziet. Daarna een volgende ronde: de inhoud van de
pagina's (zie "Nog open"), weer eerst met schermafbeeldingen.
