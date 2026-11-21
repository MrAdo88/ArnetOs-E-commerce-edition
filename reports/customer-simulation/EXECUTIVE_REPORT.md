# Managementrapport klantsimulatie ARNET, E-commerce Edition

Datum: 21-11-2026 · Ronde 1 · Getest: de echte Desktop-app (versie 0.24.23, Linux) als de fictieve webwinkel
"Nova Commerce", met een lege testgebruiker.

## Het oordeel in het kort

**ARNET is nog niet klaar voor een betalende klant zonder technische kennis.** De basis is degelijk en eerlijk: de
app start snel, bewaart alles, verzint niets, bewaart sleutels veilig en heeft een noodstop die werkt. Maar een
nieuwe klant loopt in het eerste kwartier vast op twee dingen die hij niet zelf kan oplossen: een AI aan de praat
krijgen, en zijn winkel koppelen. En zolang er geen AI is, kan ARIA hem daar niet bij helpen.

Van de vooraf vastgestelde eisen is **51% bewezen gehaald**; van **36% weten we het nog niet**, omdat er in de
testomgeving geen AI-model en geen testaccounts waren (zie `PROGRESS_DASHBOARD.md`). Dat laatste is belangrijk: het
hart van het product, ARIA en de agents met een echt model, is in deze ronde **niet** beoordeeld.

In deze ronde zijn 26 punten gevonden. **10 zijn hersteld en opnieuw getest in de echte app**, waaronder de drie
zwaarste softwarefouten. 15 staan open; daarvan vragen er 5 een besluit van jou.

## De vragen uit de opdracht

| Vraag | Antwoord |
|---|---|
| Kan een beginner zelfstandig starten? | **Deels.** De welkomstwizard lukt zonder hulp (ongeveer 5 minuten, 25 klikken). Daarna niet: voor AI moet je buiten ARNET iets installeren of een betaalde sleutel regelen |
| Werken de verkoopkanalen? | **Onbekend.** De koppelschermen voor Shopify, WooCommerce, bol.com en Meta bestaan en geven goede foutmeldingen. Lezen en schrijven zijn niet getest: er waren geen testaccounts. Shopify koppelen vraagt nu werk dat een ontwikkelaar doet |
| Werkt ARIA als bedrijfsassistent? | **Niet te beoordelen** zonder AI-model. Wel vastgesteld: ARIA verzint niets, en helpt een vastgelopen klant niet |
| Werken de agents echt? | **Niet te beoordelen** zonder AI-model. Aanmaken, modelkeuze, status en stoppen werken |
| Kan de klant zijn bedrijf centraal beheren? | **Nog niet aangetoond.** Zonder gekoppelde winkel toont het dashboard voorbeeldcijfers |

## Grootste frustraties van de klant

1. **Geen AI, dus geen ARIA.** Elke vraag eindigt in "er is nog geen AI gekoppeld", ook vragen waarvan het antwoord
   in ARNET zelf staat.
2. **Shopify koppelen is te technisch.** Zelf een app maken in het Shopify Dev Dashboard met vijf rechten.
3. **Het gesprek met ARIA is één regel hoog** op een gewoon laptopscherm.
4. **Voorbeelden door echt werk heen.** Steeds nieuwe voorbeeldvoorstellen ("€ 30 extra advertentiebudget",
   "12 facturen versturen") terwijl de klant nog niets heeft gekoppeld.
5. **Kleine struikelpunten in de wizard en instellingen** (deels hersteld).

## Grootste risico's

| Risico | Stand |
|---|---|
| De agentdienst viel stil als de sleutelkluis van de computer niet antwoordde; alleen een herstart hielp | **Hersteld en hertest** |
| Voorbeeldcijfers en "€ 0,00" konden voor echte cijfers worden aangezien | **Hersteld en hertest** |
| Het belangrijkste deel van het product (ARIA en agents met een model, echte winkels) is niet getest | **Open**: vraagt jouw akkoord voor een AI-model en testaccounts |
| Windows en macOS zijn niet getest | **Open** |

## De vijf belangrijkste verbeteringen

1. **ARIA laten helpen zonder AI** bij status- en hulpvragen, met een knop naar het juiste scherm.
2. **Winkel koppelen zonder ontwikkelaar**: eerst een stappenhulp met plaatjes, daarna "Inloggen met Shopify".
3. **AI instellen binnen ARNET**, zonder de app te verlaten.
4. **Het gesprek met ARIA leesbaar maken** op laptopschermen.
5. **Voorbeeldwerk stoppen na de wizard**, zodat alleen echt werk in beeld staat.

## Wat er in deze ronde is hersteld

Agentdienst blijft lopen bij een hangende sleutelkluis · voorbeeldcijfers dragen een label bij het getal · geen
"€ 0,00" voor een winkel die nooit gelezen is · statusbalk werkt bij na het opslaan van een sleutel · ARIA zegt
kort wat je moet doen als er geen AI is · geen te groot AI-model meer aangeraden zonder videokaart · de wizard
neemt het teamvoorstel over · de uitkomst van "Verbinding testen" staat bij de knop · kopjes bol.com en
WooCommerce zichtbaar · WooCommerce-adres leesbaar. Details: `FIX_LOG.md`.

## Advies over productiegeschiktheid

- **Nu uitbrengen aan klanten zonder technische kennis: nee.**
- **Geschikt voor:** een begeleide proef met een klant die je zelf helpt bij AI en winkelkoppeling.
- **Eerst nodig:** ronde 2 met een AI-model en minstens één testwinkel, en daarna de punten 2.1 tot en met 2.4 uit
  `ROADMAP_TO_100.md`.

## Wat ik van jou nodig heb

1. **Akkoord voor een AI-model in de testomgeving**: gratis lokaal (Ollama, klein model, ongeveer 2 tot 5 GB
   downloaden, geen kosten), of een tijdelijke betaalde sleutel met een laag plafond.
2. **Testaccounts** voor de kanalen die je wilt laten testen; je vult de sleutels zelf in de app in.
3. **Besluiten** over ARIA zonder AI, het gespreksvak, en voorbeeldwerk na de wizard.
4. **Akkoord om de reparaties samen te voegen** met de hoofdversie (ze staan nu op een aparte werktak).
