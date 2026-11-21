# Foutenregister klantsimulatie

Stand 21-11-2026, na ronde 1 (testen, repareren, opnieuw testen). Getest op Linux in de echte app; Windows en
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
| ARIA-001 | ARIA | Zonder AI geen enkel antwoord, ook niet op vragen over ARNET zelf | ontbreekt | High | Open |
| SHOPIFY-001 | Shopify koppelen | Vraagt dat je zelf een app maakt in het Shopify Dev Dashboard | ontwerp | High | Open |
| UX-006 | ARIA-paneel | Gespreksvak één regel hoog op een laptopscherm | ontwerp | High | Open (jouw besluit nodig) |
| CORE-002 | Statusbalk | Blijft "Nog geen API-sleutel ingesteld" zeggen na opslaan | defect | Medium | Hersteld en hertest |
| ARIA-002 | ARIA | Lange dubbele foutregel als er geen AI is | defect | Medium | Hersteld en hertest |
| ARIA-004 | AI instellen | Raadt een 8,8 GB-model aan op een computer zonder videokaart | defect | Medium | Hersteld en hertest |
| UX-003 | Wizard | Teamvoorstel vraagt extra klik; "Verder" geeft een fout | ontwerp | Medium | Hersteld en hertest |
| UX-005 | AI instellen | Uitkomst "Verbinding testen" staat buiten beeld | ontwerp | Medium | Hersteld en hertest |
| INT-001 | Instellingen | Kopjes "bol.com" en "WooCommerce" onzichtbaar | defect | Medium | Hersteld en hertest |
| UX-007 | Taken, Goedkeuringen | Voorbeeldvoorstellen en voorbeeldtaken blijven komen bij een nieuwe klant | ontwerp | Medium | Open (jouw besluit nodig) |
| META-001 | Meta Ads | Alleen lezen; sleutel van een "systeemgebruiker" nodig | ontbreekt | Medium | Open |
| AUTO-002 | Automatisering | Probeert drie keer (±1,5 minuut) terwijl er geen AI gekoppeld is | ontwerp | Low | Open |
| CORE-003 | Statusbalk | Een door de aanbieder geweigerde sleutel telt als "klaar" | defect | Low | Open |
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

Totaal: 26 geregistreerd · 10 hersteld en hertest · 15 open · 1 lag aan de testomgeving.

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

### ARIA-001: zonder AI helpt ARIA niet (open)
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
