# Nieuwe gebruikerservaring (B73)

Opdracht: master-prompt "Ultimate UX/UI & ergonomic software architecture v1.0", met een voorbeeldafbeelding.
De founder keurde eerst een voorbeeld goed en gaf daarna één akkoord voor alle fasen. Echte portretten
van de assistent en de agents volgen later via de Creative Studio.

![Home, professionele modus](img/ux-home.png)

## 1. Analyse van de oude situatie

| Wat | Waar (bestand) | Probleem |
|---|---|---|
| Menu | `src/App.tsx` (lijst `NAV`) | 28 knoppen onder elkaar; zoeken kon niet |
| Dashboard | `src/pages/Dashboard.tsx` | Begon met techniek (systeemstatus); taken, agents en activiteit stonden niet op de startpagina |
| Agents | `src/pages/Agents.tsx` | Kaarten zonder levende status; geen pagina per agent |
| Eenvoudige weergave | `simple_view` (B69) | Alleen een korter menu; de startpagina bleef hetzelfde |
| Kleuren | `src/styles.css` | Per editie een heel eigen achtergrond (E-commerce: zwart met neongroen); geen licht thema |
| Opdracht geven | opdrachtbalk bij Agents (B55) | Alleen op de pagina Agents te vinden |

## 2. Nieuwe indeling: zeven hoofdgroepen

| Groep | Pagina's (oude naam → nieuwe plek) |
|---|---|
| **Home** | Dashboard → Home (nieuw ingedeeld) |
| **AI Workspace** | *Overzicht* (nieuw) · Agents · Learning Studio · AI Connect |
| **Applicaties** | *Alle applicaties* (nieuw) · Webshop · Groei · Marketing · Dropshipping · Klantenservice · Relaties · Financiën · Facturen · Offertes · Inkoop · Boekhouding · Bank · Grootboek · Uren · Video · Livestream · Creative Studio · Browser |
| **Workflows** | Taken · Apps → **Koppelingen** (Gmail, Outlook, agenda, Notion, Zapier) |
| **Projecten** | *Projecten* (nieuw): Creative Studio-projecten, contentweken, code-projecten (Developer) |
| **Activiteit** | Goedkeuringen · Meldingen · Actielogboek |
| **Instellingen** | Instellingen (met een nieuw blok Weergave) |

De groep van de pagina waar je bent klapt open en toont zijn pagina's. Per editie zie je alleen je
eigen pagina's, net als vroeger.

## 3. Lijst: waar staat elke functie nu?

Geen enkele functie is weggehaald. Alle 28 oude pagina's bestaan nog, met dezelfde inhoud. In de
nieuwe Vitest-test "menu met zeven groepen" wordt elke oude pagina gezocht.

| # | Oude pagina | Wat erop staat | Oude plek | Nieuwe plek | Rechten/gegevens | Gecontroleerd |
|---|---|---|---|---|---|---|
| 1 | Dashboard | Systeemstatus, briefing, editiecijfers, browser, aanbevolen apps | menu 1 | Home (blokken "Systeemstatus en briefing", "Bedrijf en editie", "Browser") | ongewijzigd | Vitest |
| 2 | Creative Studio | beelden, video, projecten | menu | Applicaties | ongewijzigd | Vitest |
| 3 | Learning Studio | kennis per agent | menu | AI Workspace | ongewijzigd | Vitest |
| 4 | Apps | koppelingen met mail, agenda, enz. | menu | Workflows → **Koppelingen** | ongewijzigd | Vitest |
| 5 | AI Connect | AI kiezen, Ollama, MCP | menu | AI Workspace | ongewijzigd | Vitest |
| 6 | Browser | AI Hub, werkruimtes | menu | Applicaties | ongewijzigd | Vitest |
| 7 | Groei | groeiplannen | menu | Applicaties | ongewijzigd | Vitest |
| 8 | Agents | opdrachtbalk, kant-en-klare taken, werkstromen, limieten | menu | AI Workspace | ongewijzigd | Vitest |
| 9 | Taken | werkstromen en taken | menu | Workflows | ongewijzigd | Vitest |
| 10 | Goedkeuringen | beslissen | menu | Activiteit (teller ook op de bel en op Home) | ongewijzigd | Vitest |
| 11–23 | Webshop, Financiën, Boekhouding, Bank, Grootboek, Facturen, Inkoop, Offertes, Uren, Relaties, Klantenservice, Marketing, Dropshipping | bedrijfsonderdelen | menu | Applicaties | ongewijzigd | Vitest |
| 24–25 | Video, Livestream | maken en streamen | menu | Applicaties | ongewijzigd | Vitest |
| 26 | Meldingen | geschiedenis | menu | Activiteit | ongewijzigd | Vitest |
| 27 | Actielogboek | wie/wat/wanneer | menu | Activiteit | ongewijzigd | Vitest |
| 28 | Instellingen | alles | menu | Instellingen | ongewijzigd | Vitest |

Nieuwe pagina's: **AI Workspace › Overzicht** met een pagina per agent, **Alle applicaties** en **Projecten**.

## 4. Wat is er gebouwd

- **Zijbalk**:
  - zeven groepen;
  - inklappen (dan alleen iconen);
  - vastgepinde apps en de laatst gebruikte apps;
  - profiel onderaan, met modus (eenvoudig/professioneel), thema (donker/licht/systeem), ruimte (ruim/compact) en beweging (aan/uit).
- **Bovenbalk**:
  - zoeken;
  - bel met de goedkeuringen die wachten;
  - licht of donker;
  - het label Demo-modus;
  - altijd de **Noodstop**.
- **Zoeken (Ctrl + K, op de Mac ⌘ K)**:
  - vindt pagina's (ook op trefwoord, bijv. "btw" of "agenda") en agents, en toont recente pagina's;
  - bediening met de pijltjes, Enter en Esc;
  - werkt zonder AI. Met AI kun je ook een vraag of opdracht aan de assistent geven: je ziet eerst wat er gebeurt.
- **Home, professionele modus**:
  - begroeting (tijd van de dag, met je naam als je die invult), datum en klok;
  - de assistent (standaardnaam **ARIA**, aan te passen) met een invoerveld;
  - vier tegels: lopende taken, agents aan het werk, projecten, meldingen;
  - vier panelen: Vandaag (agenda, als die gekoppeld is, en wat op je akkoord wacht), AI Agent Status, Recente activiteit (uit het actielogboek) en Snel starten;
  - "Aanbevolen voor vandaag": hooguit drie punten, altijd afgeleid uit echte gegevens;
  - daaronder wat er al was: cijfers per editie, systeemstatus en briefing, browser.
  - **Home aanpassen**: blokken verbergen, de volgorde veranderen en de standaard herstellen.
- **Home, eenvoudige modus**:
  - grote knoppen en een balk "wacht op jouw akkoord";
  - het blok Vandaag;
  - de assistent met snelle vragen ("Mijn verkoop", "Te late facturen").
  - De rest blijft bereikbaar via Applicaties en zoeken.
- **AI Workspace**:
  - kaarten van alle agents, met de echte status: *Bezig*, *Wacht op jou*, *Let op*, *Rust* of *Gepauzeerd* (bij de noodstop);
  - recent werk en snelle acties;
  - **per agent een pagina** met:
    - portret, limieten en wat er vandaag is uitgegeven;
    - de huidige taak met deelstappen en voortgang, en wat de agent deed (stappen uit de takenmotor);
    - wat op jou wacht en de resultaten (afgerond, open, mislukt, faalpercentage);
    - de tabbladen Taken en Logboek, en de bestaande Instellingen (met kennis, evaluaties en verbeterlus).
  - Een opdracht op die pagina wordt een werkstroom voor precies die agent.
- **Levende agents**:
  - de ring om de figuur toont de toestand: ademen bij rust, een draaiende ring bij bezig, oranje pulseren bij wacht, rood bij let op, grijs bij gepauzeerd;
  - is de voortgang niet bekend, dan beweegt er een rustig balkje in plaats van een verzonnen percentage;
  - de beweging stopt bij "Beweging uit" of als het systeem om minder beweging vraagt.
- **Weergave bewaren**:
  - in de kern (`crates/arnet-core/src/weergave.rs`), in een eigen bestand `weergave.json`, met controle en standaardwaarden;
  - een beschadigd of oud bestand geeft gewoon de standaardweergave;
  - Tauri-commando's `weergave_get` en `weergave_save`.

## 5. Huisstijl (design tokens, `src/styles.css`)

| Token | Donker | Licht |
|---|---|---|
| Achtergrond `--bg` | #080F1E | #F3F6FB |
| Vlak `--surface` / `--surface-2` | #111E32 / #17263E | #FFFFFF / #EEF3FB |
| Hoofdkleur `--violet` | #3B82F6 (per editie anders) | idem |
| Tweede accent `--accent-2` | #38BDF8 | idem |
| AI `--ai` | #8B5CF6 | idem |
| Gelukt `--teal` | #34D399 | #059669 |
| Let op `--warn` / fout `--danger` | #F59E0B / #FB7185 | #B45309 / #E11D48 |
| Tekst / gedempt | #F3F7FF / #96A8C3 | #0F1B2E / #55657E |

- Ruimte in stappen van 4 en 8 px; hoeken 8, 12 en 16 px.
- Compact maakt marges en tekst kleiner.
- Focusrand altijd zichtbaar (lichtblauw).
- Per editie alleen een eigen accentkleur; achtergrond en vlakken zijn voor alle edities gelijk.

## 6. Bewust anders dan de voorbeeldafbeelding

- **Noodstop** altijd in de bovenbalk (veiligheidsregel).
- **Native vensterknoppen**: minimaliseren en sluiten blijven van Windows of Mac zelf.
- **Figuren**: eigen, abstracte figuren in plaats van de getekende personen uit het voorbeeld; daar hebben we geen rechten op.
- **Geen voorbeeldcijfers** zoals "+18%" of "452K": tellers zijn echt, of er staat eerlijk "nog geen".
- **Geen Metronic- of Orvexa-code**: we hebben er geen licentie voor.

## 7. Getest

| Test | Waar | Resultaat |
|---|---|---|
| Interface: 90 tests (83 bestaande, aangepast aan het nieuwe menu, en 7 nieuwe: menu en alle pagina's, zoeken, vastpinnen/inklappen/thema, eenvoudig ↔ professioneel, Home aanpassen, AI Workspace met opdracht, Projecten leeg) | Vitest | ✅ |
| Kern: weergave bewaren, foute keuzes geweigerd, beschadigd/oud bestand | cargo test (462 totaal, ook met TZ=Europe/Amsterdam) | ✅ |
| Clippy (kern, runtime, app), `cargo test` app, `npm run build` | lokaal | ✅ |
| Echte app op een virtueel scherm (Linux, echte kern, nieuwe gebruiker): welkomstwizard, nieuw Home; zon-icoon aangeklikt → licht thema, en `weergave.json` bevat `"theme": "licht"` | Xvfb | ✅ |
| Schermen 1440×900 en 1280×720, licht en donker, eenvoudig en professioneel | Chromium (demo-backend) | ✅ bekeken |

![Eenvoudige modus, licht](img/ux-eenvoudig-licht.png)
![AI Workspace](img/ux-ai-workspace.png)
![Agentpagina](img/ux-agentpagina.png)

## 8. Nog niet gedaan (eerlijk)

- **Echte portretten** voor ARIA en de agents: later via de Creative Studio (keuze van de founder).
- **Op Windows en Mac** nog niet bekeken. Dat gebeurt bij de volgende release-build, of eerder via "Echt testen" als de founder dat wil (kost Actions-minuten).
- **Werk bewaren bij wisselen**: wie naar een andere pagina gaat, verliest wat daar half ingevuld stond (zoals vroeger). Meerdere pagina's naast elkaar (split screen) is er ook nog niet.
- **Webversie**: niet gebouwd; ARNET is een app voor de computer.
- **Gebruikerstest met echte mensen** (tijd per taak, fouten): niet gedaan. Wel meetbaar verbeterd:
  - elke pagina is te bereiken in hooguit twee klikken, of via zoeken;
  - in de oude situatie stonden 28 knoppen onder elkaar.
- **Overige pagina's**: ze krijgen de nieuwe kleuren, kaarten en knoppen, maar hun indeling is nog de oude.
- **Edities**: Streamers/Creators heeft nog geen eigen dashboard-indeling, alleen de bestaande blokken en een eigen accentkleur.

## 9. Bewegende agentportretten (B74)

![AI Workspace met portretten](img/avatars-workspace.png)

- De 13 personages komen uit de afbeelding van de founder (origineel ongewijzigd in `branding/agents/`), uitgesneden met `tools/avatars-uitsnijden.py` naar `apps/command-center/public/agents/<agent-id>.webp`.
- Component `AgentAvatar` (`agentId`, `status`, `size`, `animated`, `className`):
  - koppeling toestand → beweging in `avatarMotion()`;
  - een onbekende toestand blijft stil en neutraal.
- Bewegingen:

| Toestand | Beweging |
|---|---|
| Rust | Ademen, ±1,5 px |
| Bezig | Draaiende ring |
| Wacht op jou | Amberkleurige puls |
| Let op | Stilstaande rode rand met waarschuwingsteken |
| Klaar | Eén groene bevestiging (tot 2 minuten na afgerond werk) |
| Gepauzeerd | Grijs, met pauzeteken |

- De status staat er altijd ook als tekst met een pictogram. Naast de naam is het portret decoratief, zodat schermlezers niets dubbel voorlezen.
- Elke agent heeft een eigen vaste fase en duur, zodat ze niet tegelijk bewegen.
- **Stil**: buiten beeld, als het venster verborgen is, bij "minder beweging" van het systeem, en met Beweging of Avataranimaties uit (profiel en Instellingen → Weergave).
- **Geen knipperen of mondbeweging**: daarvoor zouden aparte lagen voor ogen en mond nodig zijn.
- **Getest**:
  - Vitest: alle 13 portretten bestaan en horen bij hun eigen agent; echte status op het portret; Avataranimaties uit = stil.
  - Chromium: geen externe verzoeken; een echte opdracht aan de CEO-agent zet het portret op "Bezig".
- **Nog niet getest**: Windows en Mac, en het pauzeren bij een verborgen venster in de echte app.
