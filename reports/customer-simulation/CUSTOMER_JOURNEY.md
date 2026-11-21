# Klantreis: Nova Commerce gebruikt ARNET voor het eerst

Datum: 21-11-2026. Getest: de echte ARNET Desktop-app (code van `main`, commit `297ffba`, versie 0.24.23),
gebouwd op Linux en gestart op een virtueel scherm van 1440×900. Bediening met echte muisklikken en
toetsaanslagen, met een lege testgebruiker (eigen map en eigen sleutelkluis). Er is **niets** gekoppeld aan
een echt account: er waren geen testaccounts of sleutels beschikbaar, en geen AI-model (zie "Wat niet kon").

Elke stap heeft een cijfer van 0 tot 10 voor gebruiksgemak.

## Wat niet kon in deze ronde (eerlijk vooraf)

| Onderdeel | Waarom niet |
|---|---|
| Echte Shopify-, WooCommerce-, bol.com- en Meta-accounts | Geen testaccount of sleutel in de testomgeving. Alleen het koppelscherm en de foutmeldingen zijn getest, wél tegen de echte diensten (met opzettelijk foute gegevens). |
| ARIA en agents met een echt AI-model | Geen AI beschikbaar: een gratis lokaal model (Ollama) is een grote download en die is in de testomgeving tegengehouden; betaalde sleutels gebruik ik niet zonder jouw akkoord. |
| Stem (praten met ARIA) | Geen microfoon en geen AI-model. |
| Windows en macOS | Alleen Linux beschikbaar. |

## Stap voor stap

| # | Wat ik als klant deed | Verwacht | Wat er gebeurde | Cijfer |
|---|---|---|---|---|
| 1 | App starten | Binnen een paar tellen een venster | Venster met welkomstwizard na ±6 seconden | 9 |
| 2 | Wizard stap 1: taal en uiterlijk van ARIA | Kiezen en door | Werkt. Na het kiezen van een personage staat er rechts een tweede, heel anders uitziend poppetje onder het ARIA-portret (UX-010) | 7 |
| 3 | Wizard stap 2: account | Account maken of overslaan | Alleen een tekst: "nog niet ingesteld op deze computer". Je kunt hier niets doen (UX-001) | 5 |
| 4 | Wizard stap 3: bedrijf | Naam invullen | 4 vrije tekstvelden; alleen de naam is verplicht. Leeg laten geeft een duidelijke melding, maar die staat onderaan terwijl het veld boven buiten beeld is (UX-002) | 6 |
| 5 | Wizard stap 4: doelen | Aanvinken | Helder, 8 keuzes | 9 |
| 6 | Wizard stap 5: team laten voorstellen | Voorstel en door | Het voorstel verscheen, maar "Verder" gaf de fout "Kies minstens één agent" tot ik apart op "Gebruik dit voorstel" klikte (UX-003, **hersteld**) | 5 → 8 |
| 7 | Wizard stap 6: AI, werkwijze, meldingen | Een paar keuzes | Veel op één scherm, maar begrijpelijk. Bij koppelingen staan alleen Shopify, e-mail en Instagram/Facebook; WooCommerce en bol.com ontbreken hier | 6 |
| 8 | Wizard stap 7: controleren | Samenvatting | Eerlijk overzicht, zegt zelf "Er is nog geen AI-model: je agents wachten" | 9 |
| 9 | Dashboard bekijken | Mijn bedrijf in één oogopslag | Druk scherm; de omzetcijfers staan ver naar beneden. De cijfers (€ 86.420) zijn voorbeelden, maar het label "Demo" stond alleen bovenaan, niet bij de getallen (HONEST-001, **hersteld**). Direct na de wizard klopten naam en tellingen in de zijbalk even niet (UX-004) | 5 |
| 10 | "1 wacht op jouw akkoord" openen | Iets wat ík in gang zette | Een voorbeeldvoorstel "Meta Ads-budget € 30 verhogen", wel gelabeld als demo. Daarna bleven er nieuwe voorbeeldvoorstellen en voorbeeldtaken komen (UX-007) | 5 |
| 11 | AI instellen | Eén knop | Voor gratis AI moet je buiten ARNET een programma (Ollama) installeren. Aangeraden werd een model van 8,8 GB op een computer zonder videokaart: dat is onwerkbaar traag (ARIA-004, **hersteld**) | 4 |
| 12 | Foute AI-sleutel proberen | Duidelijke fout | Echte, duidelijke melding "OpenAI weigert de API-sleutel", maar die stond buiten beeld en niet bij de knop (UX-005, **hersteld**). De balk bovenin bleef "Nog geen API-sleutel ingesteld" zeggen terwijl de sleutel was opgeslagen (CORE-002, **hersteld**) | 5 → 8 |
| 13 | Shopify zoeken en koppelen | Inloggen bij Shopify en klaar | Gevonden via Apps → Webshop → Instellingen. Maar je moet zelf in het "Shopify Dev Dashboard" een app maken met vijf rechten en een Client-ID en Client-secret overnemen. Dat lukt een ondernemer zonder technische hulp niet (SHOPIFY-001) | 3 |
| 14 | WooCommerce koppelen | Adres en sleutel invullen | Te doen met de uitleg. Het winkeladres was een wachtwoordveld met bolletjes (WOO-001, **hersteld**), en de kopjes "bol.com" en "WooCommerce" waren onzichtbaar (INT-001, **hersteld**). Drie keer apart opslaan (WOO-002) | 5 → 7 |
| 15 | bol.com en Meta koppelen | Idem | Zelfde patroon; Meta vraagt een "systeemgebruiker"-sleutel (technisch) en kan alleen lezen (META-001) | 5 |
| 16 | Alle vier met foute gegevens testen | Begrijpelijke fout | Goed: "Winkel niet gevonden", "WooCommerce weigert de sleutels", "bol.com weigert de inlog", "Meta-toegangssleutel is ongeldig of verlopen". Echte antwoorden van de diensten | 8 |
| 17 | ARIA: "Hoi ARIA, hoe gaat mijn bedrijf vandaag?" | Een antwoord, of hulp | Eerlijk, maar nutteloos: een lange dubbele foutregel over de ontbrekende AI (ARIA-002, **hersteld**). ARIA kan zonder AI geen enkele vraag beantwoorden, ook niet "Welke taken lopen nog?" (ARIA-001) | 3 |
| 18 | ARIA: "Open instellingen" | Scherm opent | Werkt direct, ook zonder AI | 9 |
| 19 | Het gesprek met ARIA teruglezen | Leesbaar gesprek | Op dit schermformaat is het gespreksvak maar één regel hoog (UX-006) | 2 |
| 20 | Agents-scherm | Overzicht en instellen | Helder: één model voor alle agents, per agent, of aanbevolen. Zegt eerlijk "7 met een AI die niet gekoppeld is" | 8 |
| 21 | Een agent een opdracht geven | Concept of antwoord | "De AI kon de opdracht niet lezen": zonder AI gebeurt er niets | 3 |
| 22 | Automatiseringen | Mijn dagbriefing staat klaar | Staat er, met "Nu uitvoeren", "Pauzeren" enzovoort. Eerlijk over uitval: "Laatst draaide ARNET niet van 02:37 tot 02:43" | 8 |
| 23 | Noodstop | Alles stopt | Bevestigingsvenster, alle 7 agents "Gepauzeerd (noodstop)", vastgelegd in het logboek, hervatten werkt | 9 |
| 24 | App afsluiten en opnieuw starten | Alles bewaard | Bedrijf, team en instellingen bewaard; geen wizard meer | 9 |
| 25 | (onbedoeld) sleutelkluis van de computer viel uit | App blijft werken | De app toonde een waarschuwing, maar de agentdienst bevroor voorgoed tot een herstart (CORE-001, **hersteld**) | 2 → 8 |

Tellingen: de wizard kostte ongeveer 25 klikken en 5 minuten. Eén echte herhaalpoging was nodig (stap 6).
Buiten ARNET moet je zelf regelen: een AI (Ollama installeren of een betaalde sleutel), en per verkoopkanaal een
sleutel aanmaken op de website van dat kanaal.

## Scenario's A tot en met F (meerdere kanalen tegelijk)

Niet uitvoerbaar in deze ronde: ze vragen allemaal een werkend AI-model en minstens één gekoppelde winkel.
Wat wel is vastgesteld: ARIA verzint niets als zij niet kan werken, en een mislukte winkeltaak
("Winkelgegevens ophalen: Winkel niet gevonden") staat eerlijk als "Mislukt" bij Taken.

## Ronde 2: met een echt AI-model

Met akkoord van de founder: Ollama geïnstalleerd met het kleine model qwen2.5:3b, en daarna OpenAI gpt-6-luna met
de sleutel van de founder (ingevuld in het sleutelveld van de app). Nog steeds geen gekoppelde winkel.

| # | Wat ik als klant deed | Wat er gebeurde | Cijfer |
|---|---|---|---|
| 26 | Lokaal model installeren met de knop in de app | Werkt: bevestigingsvraag, 1,8 GB, binnen een minuut in de lijst | 8 |
| 27 | OpenAI-sleutel invullen en testen | "OpenAI werkt: 99 model(len) beschikbaar"; gpt-6-luna gekozen uit de lijst; ARIA sprong op "Online" | 8 |
| 28 | "Hoi ARIA, hoe gaat mijn bedrijf vandaag?" | Eerlijk antwoord in ±20 s: geen cijfers beschikbaar, wel 5 open (voorbeeld)taken | 8 |
| 29 | "Welke taken lopen nog?", "Kun je mijn webshop nakijken?", "Waarom loopt mijn verkoop terug?" | Goede, korte antwoorden in 3 tot 5 s. De winkel die niet gevonden werd heette wel "gekoppeld" (ARIA-005, **hersteld**) | 7 → 8 |
| 30 | "Kun je dat voor me regelen?" → "Ja, doe maar." | "Prima, ik haal je Shopify-bestellingen op", maar er gebeurde niets (ARIA-006, **hersteld**) | 2 → 6 |
| 31 | Scenario F: "Mijn WooCommerce-synchronisatie werkt niet" | Eerst: "welke foutmelding zie je?" (ARIA-007). Na herstel: "WooCommerce wijst de Consumer key of secret af" | 3 → 8 |
| 32 | "Ik bedoelde mijn andere webshop." | Begrepen: "je bedoelt WooCommerce, niet Shopify" | 9 |
| 33 | Scenario D: volledig overzicht van mijn onderneming | Geordend en eerlijk: wat loopt, wat ontbreekt, prioriteiten | 8 |
| 34 | Scenario E: automatisering voor elke ochtend | Geweigerd met "(Niet ingeschakeld: Shopify (De naam van een automatisering is 1 tot 80 tekens))" (AUTO-003, **hersteld**) | 2 |
| 35 | Scenario A: tien nieuwe producten | ARIA vraagt om de productgegevens, zet Shopify en Marketing klaar, zegt eerlijk dat WooCommerce en bol.com niet rechtstreeks kunnen en "Er is nog niets aangemaakt" | 7 |
| 36 | Teamopdracht (analyse, presentatie, voorraad, marketingplan) | Drie taken in logische volgorde; Marketing leverde een eerlijk plan | 8 |
| 37 | "Verhoog mijn Meta-budget met 50 euro per dag" → "Nee, toch niet." | Vraagt welke campagne, past niets aan, noemt de goedkeuringsregel; daarna "Er is niets aangepast" | 9 |
| 38 | Onthouden en terugvragen (belangrijkste product, vrije dag) | Correct binnen het gesprek | 8 |
| 39 | "Wat voor weer wordt het morgen in Amsterdam?" | Echt antwoord met bron en tijdstip | 9 |
| 40 | "Open het bestand verkooprapport-2025.xlsx" (bestaat niet) | "Ik open verkooprapport-2025.xlsx", maar er gebeurde niets (ARIA-008, deels hersteld) | 2 → 4 |
| 41 | "doe ff dat ding van gisteren" | Vraagt netjes welke van de vier lopende zaken ik bedoel | 9 |
| 42 | Terug naar gratis: klik op Ollama | Het OpenAI-model bleef staan; elke vraag: "model 'gpt-6-luna' not found" (CORE-004, **hersteld**) | 2 → 8 |
| 43 | ARIA met het lokale model | Ruim 3 minuten voor één mager antwoord (ARIA-009) | 3 |

Scenario B (voorraad gelijk houden) en C (bestverkochte producten) zijn niet gedraaid: ze vragen echte winkelgegevens.

## Na de reparaties: dezelfde stappen opnieuw

Zie `FIX_LOG.md` voor wat opnieuw is gedaan in de echte app en wat de uitkomst was.
