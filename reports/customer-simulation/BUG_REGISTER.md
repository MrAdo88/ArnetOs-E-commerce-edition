# Foutenregister klantsimulatie

Stand 21-11-2026, na ronde 1 (zonder AI) en ronde 2 (ARIA en agents met een echt AI-model). In ronde 3 (WooCommerce tegen een
echte testwinkel) zijn geen nieuwe fouten gevonden. Getest op Linux in de echte app; Windows en
macOS zijn **niet** getest.

Soort: **defect** = softwarefout · **ontbreekt** = functie bestaat niet · **ontwerp** = werkt, maar onhandig voor de
klant · **omgeving** = lag aan de testopstelling, niet aan ARNET.
Status: **Hersteld en hertest** = opgelost, automatische test erbij waar dat kon, en de klantstap opnieuw gedaan in de
echte app · **Open** = nog niet opgelost.

## Overzicht

| ID | Onderdeel | Korte omschrijving | Soort | Ernst | Status |
|---|---|---|---|---|---|
| CORE-001 | Agentdienst | Bevriest voorgoed als de sleutelkluis niet antwoordt | defect | High | Hersteld en hertest |
| HONEST-001 | Dashboard | Voorbeeldcijfers (€ 86.420) zonder label bij het getal | defect | High | Hersteld en hertest |
| HONEST-002 | Webshop | "Omzet vandaag € 0,00" bij een winkel die nooit gelezen is | defect | High | Hersteld en hertest |
| ARIA-006 | ARIA | Zegt "ik haal je Shopify-bestellingen op" terwijl er niets gebeurt (ronde 2) | defect | High | Hersteld en hertest |
| ARIA-007 | ARIA | Kan een koppelprobleem niet zelf benoemen; vraagt de klant om de foutmelding (ronde 2) | ontbreekt | High | Hersteld en hertest |
| AUTO-003 | ARIA, automatisering | Automatisering via ARIA geweigerd: "De naam … is 1 tot 80 tekens" (ronde 2) | defect | High | Hersteld en hertest |
| ARIA-001 | ARIA | Zonder AI geen enkel antwoord, ook niet op vragen over ARNET zelf | ontbreekt | High | Open |
| SHOPIFY-001 | Shopify koppelen | Vraagt dat je zelf een app maakt in het Shopify Dev Dashboard | ontwerp | High | Open |
| UX-006 | ARIA-paneel | Gespreksvak één regel hoog op een laptopscherm | ontwerp | High | Deels hersteld en hertest (ronde 5): 34 → 67 punten en de Praat-knop blijft zichtbaar; nog steeds krap |
| ARIA-005 | ARIA | Noemt een winkel die niet gevonden werd "gekoppeld" (ronde 2) | defect | Medium | Hersteld en hertest |
| CORE-004 | AI instellen | Na wisselen van aanbieder blijft het oude model staan; elke vraag faalt met "model 'gpt-6-luna' not found" (ronde 2) | defect | Medium | Hersteld en hertest |
| ARIA-008 | ARIA | "Ik open verkooprapport-2025.xlsx" voor een bestand dat niet bestaat (ronde 2) | defect | Medium | Hersteld en hertest (ronde 4): "Ik kan geen bestand vinden … Er is niets geopend" |
| ARIA-010 | ARIA | Laat de klant een opdracht herhalen ("Zeg: 'Haal mijn bestellingen op'") in plaats van het te doen (ronde 2) | ontwerp | Medium | Hersteld (ronde 4): ophalen en bestand openen doet ARIA nu zelf, hertest in de echte app; het aanvragen door de AI bij een vrije formulering is alleen met tests bewezen |
| AUTO-004 | ARIA, automatisering | De aangemaakte automatisering is een onderzoeksopdracht ("Onderzoek de mogelijkheden…"), niet de gevraagde dagelijkse controle (ronde 2) | ontwerp | Medium | Open |
| ARIA-009 | Lokale AI | Gratis lokaal model op een computer zonder videokaart: ruim 3 minuten per antwoord, mager antwoord (ronde 2) | ontwerp | Medium | Open (verwachting eerlijk tonen) |
| CORE-002 | Statusbalk | Blijft "Nog geen API-sleutel ingesteld" zeggen na opslaan | defect | Medium | Hersteld en hertest |
| ARIA-002 | ARIA | Lange dubbele foutregel als er geen AI is | defect | Medium | Hersteld en hertest |
| ARIA-004 | AI instellen | Raadt een 8,8 GB-model aan op een computer zonder videokaart | defect | Medium | Hersteld en hertest |
| UX-003 | Wizard | Teamvoorstel vraagt extra klik; "Verder" geeft een fout | ontwerp | Medium | Hersteld en hertest |
| UX-005 | AI instellen | Uitkomst "Verbinding testen" staat buiten beeld | ontwerp | Medium | Hersteld en hertest |
| INT-001 | Instellingen | Kopjes "bol.com" en "WooCommerce" onzichtbaar | defect | Medium | Hersteld en hertest |
| UX-007 | Taken, Goedkeuringen | Voorbeeldvoorstellen en voorbeeldtaken blijven komen bij een nieuwe klant | ontwerp | Medium | Hersteld en hertest (ronde 5): geen voorbeeldwerk tijdens of na de wizard |
| META-001 | Meta Ads | Alleen lezen; sleutel van een "systeemgebruiker" nodig | ontbreekt | Medium | Open |
| AUTO-002 | Automatisering | Probeert drie keer (±1,5 minuut) terwijl er geen AI gekoppeld is | ontwerp | Low | Hersteld (test geslaagd; nog niet opnieuw gedaan in de echte app; staat op de werktak) |
| CORE-003 | Statusbalk | Een door de aanbieder geweigerde sleutel telt als "klaar" | defect | Low | Open |
| FIN-001 | Kosten | AI-gebruik "onbekend" voor gpt-6-luna: geen prijs bekend, dus een limiet werkt niet (ronde 2) | ontbreekt | Low | Open |
| TEST-001 | Tests | Een kerntest faalt als er op de bouwcomputer een Ollama draait (ronde 2) | defect | Low | Hersteld (staat op de werktak) |
| WOO-001 | WooCommerce | Winkeladres als wachtwoordveld met bolletjes | ontwerp | Low | Hersteld en hertest |
| WOO-002 | WooCommerce | Drie velden met elk een eigen Opslaan-knop | ontwerp | Low | Open |
| UX-001 | Wizard | Stap "Account" waar je niets kunt doen | ontwerp | Low | Open |
| UX-002 | Wizard | Foutmelding onderaan, veld boven buiten beeld | ontwerp | Low | Open |
| UX-004 | Zijbalk | Naam en tellingen kloppen even niet direct na de wizard | defect | Low | Open |
| UX-008 | Menu | "Analytics" opent Groei, geen verkoopcijfers | ontwerp | Low | Open |
| UX-010 | ARIA-paneel | Tweede, anders uitziend poppetje onder het ARIA-portret | ontwerp | Low | Open |
| UX-011 | Meldingen | Technische tekst ("DBus error", "/brain", "Client-ID", voorvoegsel "Lezen:") | ontwerp | Low | Open |
| ARIA-003 | ARIA | "/brain": "gepauzeerd of staat in demomodus" zegt niet wat je moet doen | ontwerp | Low | Open |
| AUTO-001 | Automatisering | Briefing een uur later dan de wizard zei | omgeving | - | Geen fout in ARNET |

Totaal: 37 geregistreerd · 15 hersteld en hertest in de echte app · 1 deels hersteld · 20 open · 1 lag aan de testomgeving.

## Details van de zwaarste fouten

### CORE-001: agentdienst bevriest als de sleutelkluis niet antwoordt
- **Testscenario:** gewoon gebruik; de sleutelkluis van de computer viel uit en kwam vergrendeld terug.
- **Verwacht:** een melding, en de rest van ARNET werkt door.
- **Werkelijk:** de agentdienst stond stil (laatste tik 01:37:25, meer dan 6 minuten); "Systeem niet actief"; geen
  agents, automatiseringen of goedkeuringen tot een herstart.
- **Reproductie:** start de app op Linux; vergrendel de sleutelkluis; laat het wachtwoordvenster openstaan.
- **Bewijs:** `bewijs/CORE-001-agentdienst-vast-stack.txt`.
- **Oorzaak:** lezen uit de sleutelkluis zonder tijdslimiet, in de lus van de agentdienst (`secrets.rs`, `runtime.rs`).
- **Oplossing:** tijdslimiet per aanroep; daarna direct een nette fout tot de kluis weer antwoordt.
- **Hertest:** zelfde situatie opnieuw gemaakt (wachtwoordvenster open, zie
  `bewijs/na-107-wachtwoordvenster-sleutelkluis.png`): de dienst tikte door (02:03:02 → 02:03:52 → 02:04:37 →
  02:05:37). Na het invullen van het wachtwoord werkte alles vanzelf weer, twee keer achter elkaar.
  Bewijs: `bewijs/CORE-001-hertest-agentdienst-loopt-door.txt`. Twee nieuwe automatische tests.
- **Niet getest:** Windows en macOS (daar werkt de sleutelkluis anders; de limiet geldt er ook).

### HONEST-001: voorbeeldcijfers zonder label
- **Verwacht:** bij elk verzonnen getal staat dat het een voorbeeld is.
- **Werkelijk:** "Omzet (30 dagen) € 86.420 +24,8%", "Bestellingen 1.842", "Conversie 3,92%" en de grafiek zonder
  label; alleen bovenaan de pagina stond "Demo". Bewijs: `bewijs/voor-060-omzet.png`.
- **Hertest:** elk van de drie getallen en de grafiek tonen "Voorbeeld" (`bewijs/na-101-na-omzet.png`). Automatische
  test in `App.test.tsx`.

### HONEST-002: € 0,00 voor een winkel die nooit gelezen is
- **Reproductie:** vul een winkelnaam in die niet bestaat; open Apps → Webshop.
- **Werkelijk:** "Laatste poging mislukt: Winkel niet gevonden" en toch "Omzet vandaag € 0,00 · Bestellingen 0 ·
  Bijna uitverkocht 0 van 0 producten". Dat is in strijd met de vaste regel "geen gegevens is geen 0".
- **Hertest:** nu een streepje met "Nog geen gegevens" (`bewijs/na-108-na-webshop-streepje.png`). Automatische test
  `readOrDash.test.ts`.

### ARIA-006: ARIA zegt dat zij iets doet terwijl er niets gebeurt (ronde 2)
- **Reproductie:** met gpt-6-luna: "Waarom loopt mijn verkoop terug?" → "Kun je dat voor me regelen?" → "Ja, doe maar."
- **Werkelijk:** "Prima, ik haal je Shopify-bestellingen op." In het actielogboek alleen "Vraag beantwoord"; geen
  taak, niets opgehaald.
- **Oorzaak:** de eerlijkheidscontrole in `assistent.rs` dekte geld en versturen, niet "ik haal/open/start …".
- **Oplossing:** zulke zinnen verdwijnen als er geen werk is gestart, met de regel "er is hiervoor nog niets gestart".
- **Hertest:** zelfde gesprek opnieuw: geen onware zin meer, wel de eerlijke regel
  (`bewijs/ronde2-204-aria-noemt-echte-oorzaak.png`). Test `aria_zegt_niet_dat_zij_iets_ophaalt_als_er_niets_is_gestart`.
- **Kanttekening:** dit is een controle op woorden; een andere formulering kan er nog doorheen.

### ARIA-007 en ARIA-005: ARIA kende de echte stand van de koppelingen niet (ronde 2)
- **Werkelijk:** op "Mijn WooCommerce-synchronisatie werkt niet" vroeg ARIA de klant om de foutmelding, terwijl
  ARNET die zelf had ("WooCommerce weigert de sleutels"). En een Shopify-winkel die niet gevonden werd, heette "gekoppeld".
- **Oplossing:** ARIA krijgt de echte stand van Shopify, WooCommerce en bol.com mee, inclusief de laatste fout.
- **Hertest:** "De foutmelding wijst erop dat WooCommerce de Consumer key of Consumer secret afwijst" en
  "De laatste foutmelding is 'Winkel niet gevonden'. Controleer de winkelnaam via Instellingen → Webshop."

### CORE-004: oud model blijft staan na wisselen van aanbieder (ronde 2)
- **Reproductie:** kies OpenAI met gpt-6-luna; klik daarna op Ollama.
- **Werkelijk:** balk toont "AI: Ollama (lokaal) · gpt-6-luna"; elke vraag: "Ollama gaf foutcode 404: model
  'gpt-6-luna' not found" (`bewijs/ronde2-205-voor-ollama-met-openai-model.png`).
- **Hertest:** na wisselen staat er "standaardmodel" en werkt het lokale model.

### ARIA-001: zonder AI helpt ARIA niet (open)
- **Stand na ronde 2:** mét een AI-model beantwoordt ARIA deze vragen goed. Zonder AI nog steeds niet.
- **Reproductie:** nieuwe gebruiker zonder AI; vraag "Welke taken lopen nog?" of "Hoe koppel ik Shopify?".
- **Werkelijk:** alleen de melding dat er geen AI is. Het antwoord staat in ARNET zelf; daar is geen model voor nodig.
- **Voorstel:** vaste antwoorden voor status- en hulpvragen zonder AI. Vraagt jouw ontwerpbesluit.

### SHOPIFY-001: koppelen is werk voor een ontwikkelaar (open)
- **Werkelijk:** de klant moet in het Shopify Dev Dashboard een app maken met de rechten `read_products`,
  `read_orders`, `write_products`, `read_inventory` en `write_inventory` en een Client-ID en Client-secret overnemen.
  Bewijs: `bewijs/voor-026-shopify-inst.png`.
- **Voorstel:** "Inloggen met Shopify" via een ARNET-app (vraagt een Shopify Partner-account), en tot die tijd een
  stappenhulp met plaatjes.

### UX-006: gespreksvak één regel hoog (open)
- **Werkelijk:** op 1440×900 met grote tekst is het gesprek 34 pixels hoog (gemeten). Bewijs:
  `bewijs/voor-035-brain.png`.
- **Waarom niet zelf hersteld:** de oorzaak is jouw keuze van 19-11 dat de Praat-knop altijd zichtbaar moet zijn.
  Een oplossing raakt die keuze; zie `ROADMAP_TO_100.md`.

## Wat goed ging (ook dat is een uitkomst)

- Foutmeldingen bij foute gegevens voor Shopify, WooCommerce, bol.com, Meta en OpenAI: begrijpelijk, en gebaseerd op
  het echte antwoord van de dienst.
- Sleutels staan alleen in de sleutelkluis; de testsleutels zijn in geen enkel bestand of logboek teruggevonden.
- Noodstop, herstart en het bewaren van instellingen werken.
- ARIA en de agents hebben niets verzonnen; een mislukte taak heet "Mislukt".
