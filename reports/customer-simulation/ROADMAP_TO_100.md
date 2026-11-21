# Wat er nog moet gebeuren

Op volgorde van belang. Bij elk punt: wat het is, wat ervoor nodig is, wanneer het klaar is, en of het al
getest is. Punten met **(jouw besluit)** kan ik niet zelf afmaken.

## 1. Eerst: zorgen dat er getest kán worden

| # | Wat | Nodig | Klaar als | Status |
|---|---|---|---|---|
| 1.1 | Een AI-model in de testomgeving **(jouw besluit)** | Akkoord voor een gratis lokaal model (Ollama, klein model, ongeveer 2 tot 5 GB downloaden, geen kosten), of een tijdelijke betaalde sleutel met een laag plafond die je zelf invult | ARIA geeft een echt antwoord op "Hoe gaat mijn bedrijf vandaag?" | Niet getest: geblokkeerd |
| 1.2 | Testaccounts voor de verkoopkanalen **(jouw actie)** | Shopify-testwinkel, WooCommerce-proefsite, bol.com-sleutel, Meta-leessleutel; je vult ze zelf in de app in | Per kanaal één geslaagde "Verbinding testen" | Niet getest: geblokkeerd |
| 1.3 | Windows en macOS | Een handmatige build (kost Actions-budget) of een test op jouw eigen computer | De klantreis is op elk systeem één keer doorlopen | Niet getest |

Zonder 1.1 en 1.2 blijven zes van de tien onderdelen grotendeels ongetest.

## 2. Blokkades voor een nieuwe klant

| # | Fout | Wat te doen | Klaar als | Afhankelijk van |
|---|---|---|---|---|
| 2.1 | ARIA-001 | ARIA beantwoordt status- en hulpvragen zonder AI ("Welke taken lopen nog?", "Wat wacht op mij?", "Is mijn winkel gekoppeld?", "Hoe koppel ik Shopify?") uit de gegevens van ARNET zelf, met een knop naar het juiste scherm | Deze vier vragen geven zonder AI een juist antwoord; test in de kern en in de echte app | **Jouw besluit** over de opzet (binnen het ene brein) |
| 2.2 | SHOPIFY-001 | Stap 1: stappenhulp met plaatjes in de app. Stap 2: "Inloggen met Shopify" | Een niet-technische tester koppelt een testwinkel zonder hulp | Stap 2: Shopify Partner-account **(jouw actie)** |
| 2.3 | AI instellen | Ollama vanuit ARNET installeren of een duidelijke stappenhulp; nu moet de klant het buiten ARNET doen | Van "geen AI" naar een eerste antwoord zonder de app te verlaten | 1.1 |
| 2.4 | UX-006 | Gespreksvak leesbaar op een laptop: tweede personage inklappen op lage schermen, of het bovenste deel laten scrollen met de Praat-knop vast | Minstens vier regels gesprek zichtbaar op 1366×768 en 1440×900, Praat-knop blijft in beeld | **Jouw besluit** (raakt je keuze van 19-11) |

## 3. Betrouwbaarheid en eerlijkheid

| # | Fout | Wat te doen | Klaar als |
|---|---|---|---|
| 3.1 | UX-007 | Na de wizard geen doorlopende voorbeeldvoorstellen en voorbeeldtaken meer; hooguit één duidelijk voorbeeld **(jouw besluit)** | Een nieuwe klant ziet onder Taken en Goedkeuringen alleen wat hijzelf of zijn agents echt deden |
| 3.2 | CORE-003 | Een door de aanbieder geweigerde sleutel telt niet als "klaar" in de statusbalk | Balk toont "sleutel geweigerd" na een mislukte test |
| 3.3 | AUTO-002 | Niet drie keer proberen als er geen AI gekoppeld is; direct eerlijk melden | "Nu uitvoeren" zonder AI geeft binnen een paar seconden de reden |
| 3.4 | CORE-001 vervolg | In het scherm Systeem tonen wát er hapert als de agentdienst stilstaat | Bij een hangende sleutelkluis staat dat er, met wat je moet doen |
| 3.5 | UX-004 | Na "Start mijn team" de zijbalk opnieuw laden | Naam en tellingen kloppen direct |

## 4. Gebruiksgemak

| # | Fout | Wat te doen |
|---|---|---|
| 4.1 | UX-001 | Stap "Account" overslaan zolang het account niet is ingesteld |
| 4.2 | UX-002 | Bij een fout naar het veld springen en de melding erbij zetten |
| 4.3 | WOO-002 | Eén knop "Opslaan en testen" voor adres, key en secret |
| 4.4 | UX-011, ARIA-003 | Technische woorden vervangen ("DBus error", "/brain", voorvoegsels "Lezen:" en "Inloggen:") |
| 4.5 | UX-008 | "Analytics" hernoemen of er verkoopcijfers achter zetten |
| 4.6 | UX-010 | Eén ARIA in het paneel in plaats van portret plus personage |
| 4.7 | META-001 | Campagnes maken of pauzeren achter een goedkeuring **(jouw besluit)** |
| 4.8 | Agents | Een agent voor technische problemen ("mijn synchronisatie werkt niet") **(jouw besluit)** |

## 5. Nog niet onderzocht in deze ronde

Schermformaten kleiner dan 1440×900, contrastmeting, volledige toetsenbordbediening per scherm, e-mailkoppeling,
Analytics-koppelingen, Facturen en de andere administratie-apps, stem, en alles onder 1.1 en 1.2.

## Voorstel voor de volgende stap

Jouw antwoord op 1.1 (AI-model in de testomgeving). Daarna draai ik ronde 2: ARIA en de agents met een echt model,
de scenario's A tot en met F, en waar je testaccounts hebt ingevuld ook de verkoopkanalen.
