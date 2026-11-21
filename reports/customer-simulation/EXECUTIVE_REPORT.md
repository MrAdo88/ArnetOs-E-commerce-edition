# Managementrapport klantsimulatie ARNET, E-commerce Edition

Datum: 21-11-2026 · Ronde 1 en 2 · Getest: de echte Desktop-app (versie 0.24.23, Linux) als de fictieve webwinkel
"Nova Commerce", met een lege testgebruiker.

## Het oordeel in het kort

**ARNET is nog niet klaar voor een betalende klant zonder technische kennis, maar de kern werkt beter dan ronde 1
kon laten zien.** In ronde 2 is ARIA getest met een echt AI-model (OpenAI gpt-6-luna). ARIA begrijpt gewone taal,
gebruikt echte gegevens uit ARNET, verzint geen cijfers, zet agents in een logische volgorde aan het werk en vraagt
bij geld altijd om akkoord. De agents leverden eerlijk werk af: een marketingplan dat begint met wat er niet bekend is.

Wat een klant nog tegenhoudt: zelf een AI regelen, zijn winkel koppelen (te technisch), en een gespreksvak dat op
een laptop één regel hoog is. En er zat een ernstige fout in ARIA: zij zei twee keer dat zij iets deed terwijl er
niets gebeurde. Die is hersteld voor de gevonden gevallen, maar blijft een aandachtspunt.

Van de vooraf vastgestelde eisen is nu **62% bewezen gehaald** (na ronde 1: 51%, na ronde 2: 59%); van **23% weten we het nog
niet**, vooral omdat er geen testaccounts voor Shopify, WooCommerce, bol.com en Meta waren.

In twee rondes zijn 37 punten gevonden. **15 zijn hersteld en opnieuw getest in de echte app**, 1 deels, 20 staan
open; daarvan vragen er 5 een besluit van jou.

## De vragen uit de opdracht

| Vraag | Antwoord |
|---|---|
| Kan een beginner zelfstandig starten? | **Deels.** De welkomstwizard lukt zonder hulp. Een AI koppelen niet: gratis lokale AI installeer je buiten ARNET en is op een computer zonder videokaart erg traag (ruim 3 minuten per antwoord); een betaalde sleutel moet je zelf regelen |
| Werken de verkoopkanalen? | **WooCommerce: ja, in de kern** (ronde 3: lezen en schrijven tegen een echte testwinkel; nog niet via het scherm). **De rest onbekend.** Koppelschermen en foutmeldingen zijn goed. Lezen en schrijven zijn niet getest: geen testaccounts. Shopify koppelen vraagt werk voor een ontwikkelaar |
| Werkt ARIA als bedrijfsassistent? | **Ja, met een goed AI-model**, binnen wat zij kan zien: snel (3 tot 11 seconden), eerlijk en begrijpelijk. Zij kan agents aansturen maar zelf weinig uitvoeren, en zei twee keer ten onrechte dat zij iets deed (hersteld) |
| Werken de agents echt? | **Ja, voor denk- en schrijfwerk.** Echte taken, logische volgorde, eerlijke uitkomsten. Werk op een echte winkel is niet getest |
| Kan de klant zijn bedrijf centraal beheren? | **Nog niet aangetoond**: dat vraagt een gekoppelde winkel |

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
| ARIA zei dat zij iets deed terwijl er niets gebeurde | **Hersteld voor de gevonden gevallen**; de controle is op woorden, dus niet waterdicht |
| Echte winkels en advertentieaccounts zijn niet getest | **Open**: vraagt testaccounts |
| De OpenAI-sleutel staat leesbaar in de chat | **Jouw actie**: trek hem in bij OpenAI en maak een nieuwe |
| Windows en macOS zijn niet getest | **Open** |

## De vijf belangrijkste verbeteringen

1. **ARIA laten helpen zonder AI** bij status- en hulpvragen, met een knop naar het juiste scherm.
2. **Winkel koppelen zonder ontwikkelaar**: eerst een stappenhulp met plaatjes, daarna "Inloggen met Shopify".
3. **AI instellen binnen ARNET**, zonder de app te verlaten.
4. **Het gesprek met ARIA leesbaar maken** op laptopschermen.
5. **Voorbeeldwerk stoppen na de wizard**, zodat alleen echt werk in beeld staat.

## Wat er is hersteld

**Ronde 2:** ARIA zegt niet meer dat zij iets ophaalt, opent of start als er niets is gestart · ARIA kent de echte
stand van Shopify, WooCommerce en bol.com en noemt de oorzaak van een mislukte koppeling · een automatisering via
ARIA wordt niet meer geweigerd op de lengte van de naam · na wisselen van AI-aanbieder blijft het oude model niet
staan.

**Ronde 1:** 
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

1. **Trek de OpenAI-sleutel in** die in de chat staat en maak een nieuwe aan. De app staat nu weer op de gratis
   lokale AI; er gaat niets meer naar OpenAI.
2. **Testaccounts** voor de kanalen die je wilt laten testen; je vult de sleutels zelf in de app in.
3. **Besluiten** over: ARIA zelf laten uitvoeren (winkel ophalen, bestand openen), ARIA laten helpen zonder AI, het
   gespreksvak op laptops, en voorbeeldwerk na de wizard.
4. **Akkoord voor een nieuwe versie**, als je de reparaties bij klanten wilt hebben. Ze zijn samengevoegd met de
   hoofdversie (PR #421 en #422), maar nog niet uitgebracht.
