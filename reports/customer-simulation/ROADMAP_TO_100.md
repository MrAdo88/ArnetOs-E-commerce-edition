# Wat er nog moet gebeuren

Op volgorde van belang. Bij elk punt: wat het is, wat ervoor nodig is, wanneer het klaar is, en of het al
getest is. Punten met **(jouw besluit)** kan ik niet zelf afmaken.

## 1. Eerst: zorgen dat er getest kán worden

| # | Wat | Nodig | Klaar als | Status |
|---|---|---|---|---|
| 1.1 | Een AI-model in de testomgeving | Gedaan in ronde 2: Ollama met qwen2.5:3b, en OpenAI gpt-6-luna met jouw sleutel | ARIA geeft een echt antwoord | ✅ Getest in ronde 2 |
| 1.2 | Testaccounts voor de verkoopkanalen **(jouw actie)** | Shopify-testwinkel, WooCommerce-proefsite, bol.com-sleutel, Meta-leessleutel; je vult ze zelf in de app in | Per kanaal één geslaagde "Verbinding testen" | Niet getest: geblokkeerd |
| 1.3 | Windows en macOS | Een handmatige build (kost Actions-budget) of een test op jouw eigen computer | De klantreis is op elk systeem één keer doorlopen | Niet getest |

Zonder 1.2 blijven de vier verkoopkanalen grotendeels ongetest.

## 2. Blokkades voor een nieuwe klant

| # | Fout | Wat te doen | Klaar als | Afhankelijk van |
|---|---|---|---|---|
| 2.1 | ARIA-001 | ARIA beantwoordt status- en hulpvragen zonder AI ("Welke taken lopen nog?", "Wat wacht op mij?", "Is mijn winkel gekoppeld?", "Hoe koppel ik Shopify?") uit de gegevens van ARNET zelf, met een knop naar het juiste scherm | Deze vier vragen geven zonder AI een juist antwoord; test in de kern en in de echte app | ✅ gedaan (B245, B247): alle vier de vragen, getest in de kern; nog niet in de echte app |
| 2.2 | SHOPIFY-001 | Stap 1: stappenhulp met plaatjes in de app. Stap 2: "Inloggen met Shopify" | Een niet-technische tester koppelt een testwinkel zonder hulp | Stap 2: Shopify Partner-account **(jouw actie)** |
| 2.3 | AI instellen | Ollama vanuit ARNET installeren of een duidelijke stappenhulp; nu moet de klant het buiten ARNET doen | Van "geen AI" naar een eerste antwoord zonder de app te verlaten | 1.1 |
| 2.4 | UX-006 | Gespreksvak leesbaar op een laptop: tweede personage inklappen op lage schermen, of het bovenste deel laten scrollen met de Praat-knop vast | Minstens vier regels gesprek zichtbaar op 1366×768 en 1440×900, Praat-knop blijft in beeld | **Jouw besluit** (raakt je keuze van 19-11) |

## 2b. Nieuw uit ronde 2: ARIA moet doen wat zij zegt

| # | Fout | Wat te doen | Klaar als |
|---|---|---|---|
| 2.5 | ARIA-010, ARIA-008 | ARIA kan zelf de winkel laten ophalen, een bestand openen en een scherm tonen, en meldt de echte uitkomst (ook "dat bestand bestaat niet"). Nu laat zij de klant de opdracht herhalen **(jouw besluit: welke handelingen)** | "Haal mijn bestellingen op" start echt een ophaalactie en ARIA meldt het resultaat |
| 2.6 | ARIA-006 | De controle "zeg niet dat je iets doet zonder dat het gebeurt" is nu op woorden. Structureel: ARIA mag alleen een handeling noemen die het systeem zelf heeft bevestigd | Een meting met 50 opdrachten geeft nul onware "ik doe het"-zinnen |
| 2.7 | ARIA-009 | Bij lokale AI zonder videokaart vooraf eerlijk zeggen hoe traag het wordt, met de snelheidstest die al in de app zit | De klant ziet de verwachte wachttijd vóór hij kiest — ✅ gedaan (B253), getest met tests; nog niet hertest in de echte app |
| 2.8 | FIN-001 | Prijs van nieuwe modellen (zoals gpt-6-luna) bekend maken, anders werkt een uitgavenlimiet niet | AI-gebruik toont een bedrag in plaats van "onbekend" |
| 2.9 | TEST-001 | De test die faalt als er een Ollama op de bouwcomputer draait, los maken van de echte computer | Alle tests slagen met en zonder Ollama |

## 3. Betrouwbaarheid en eerlijkheid

| # | Fout | Wat te doen | Klaar als |
|---|---|---|---|
| 3.1 | UX-007 | Na de wizard geen doorlopende voorbeeldvoorstellen en voorbeeldtaken meer; hooguit één duidelijk voorbeeld **(jouw besluit)** | Een nieuwe klant ziet onder Taken en Goedkeuringen alleen wat hijzelf of zijn agents echt deden |
| 3.2 | CORE-003 | Een door de aanbieder geweigerde sleutel telt niet als "klaar" in de statusbalk | Balk toont "sleutel geweigerd" na een mislukte test — ✅ gedaan (B252), getest met tests; nog niet hertest in de echte app |
| 3.3 | AUTO-002 | Niet drie keer proberen als er geen AI gekoppeld is; direct eerlijk melden | "Nu uitvoeren" zonder AI geeft binnen een paar seconden de reden — ✅ gedaan in de kern (B250), nog niet hertest in de echte app |
| 3.4 | CORE-001 vervolg | In het scherm Systeem tonen wát er hapert als de agentdienst stilstaat | Bij een hangende sleutelkluis staat dat er, met wat je moet doen — ✅ gedaan (B254), getest met tests; nog niet hertest in de echte app |
| 3.5 | UX-004 | Na "Start mijn team" de zijbalk opnieuw laden | Naam en tellingen kloppen direct |

## 4. Gebruiksgemak

| # | Fout | Wat te doen |
|---|---|---|
| 4.1 | UX-001 | **Gedaan (B260):** de stap "Account" wordt overgeslagen zolang het account niet is ingesteld. Getest met schermtests, niet in de echte app |
| 4.2 | UX-002 | **Gedaan (B260)** voor de bedrijfsnaam in de wizard: melding bij het veld, veld in beeld, cursor erin. Getest met schermtests, niet in de echte app |
| 4.3 | WOO-002 | **Gedaan (B255):** één knop "Opslaan en testen" voor adres, key en secret, plus één knop "Koppeling verwijderen". Getest tegen de demo-backend, niet tegen een echte winkel |
| 4.4 | UX-011, ARIA-003 | **Gedaan (B257):** Brain zegt of het de noodstop of de demomodus is en wat je doet; fouten van WooCommerce/bol.com zijn gewone zinnen; een onleesbare sleutelopslag meldt zich in gewone taal. Getest met kern-tests, niet in de echte app. Nog open: het woord "/brain" zelf en "Client-ID" |
| 4.5 | UX-008 | "Analytics" hernoemen of er verkoopcijfers achter zetten |
| 4.6 | UX-010 | Eén ARIA in het paneel in plaats van portret plus personage |
| 4.7 | META-001 | Campagnes maken of pauzeren achter een goedkeuring **(jouw besluit)** |
| 4.8 | Agents | Een agent voor technische problemen ("mijn synchronisatie werkt niet") **(jouw besluit)** |

## 5. Nog niet onderzocht in deze ronde

Schermformaten kleiner dan 1440×900, contrastmeting, volledige toetsenbordbediening per scherm, e-mailkoppeling,
Analytics-koppelingen, Facturen en de andere administratie-apps, stem, en alles onder 1.1 en 1.2.

## Voorstel voor de volgende stap

Ronde 3, zodra je minstens één testwinkel hebt gekoppeld: de vier verkoopkanalen echt lezen en (met jouw akkoord)
schrijven, de scenario's A, B en C op echte gegevens, en punt 2.5 als jij besluit welke handelingen ARIA zelf mag doen.
