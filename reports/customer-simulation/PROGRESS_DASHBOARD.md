# Voortgang: gemeten, niet geschat

Stand 21-11-2026 na ronde 3 (ARIA en agents getest met een echt AI-model; WooCommerce getest tegen een echte testwinkel). Tien onderdelen, elk 10%. Per onderdeel staan de eisen vooraf vast. Een eis telt
alleen als **geslaagd** wanneer hij in de echte app is gedaan en gelukt, of (waar dat erbij staat) met de echte code van
ARNET tegen een echte dienst. Geblokkeerd of niet uitgevoerd telt
**niet** als geslaagd.

Twee getallen per onderdeel:
- **Bewezen** = geslaagde eisen gedeeld door alle eisen.
- **Dekking** = hoeveel eisen überhaupt getest konden worden. Een lage dekking betekent: we weten het nog niet.

| Onderdeel | Bewezen | Geslaagd | Gezakt | Geblokkeerd / niet getest | Dekking |
|---|---|---|---|---|---|
| 1. Eerste installatie en onboarding | 67% | 6 | 2 | 1 | 89% |
| 2. Shopify | 50% | 4 | 1 | 3 | 63% |
| 3. WooCommerce | 88% | 7 | 0 | 1 | 88% |
| 4. bol.com | 43% | 3 | 0 | 4 | 43% |
| 5. Meta Ads | 43% | 3 | 1 | 3 | 57% |
| 6. ARIA | 67% | 10 | 4 | 1 | 93% |
| 7. Agents | 80% | 8 | 1 | 1 | 90% |
| 8. Automatiseringen over kanalen | 57% | 4 | 1 | 2 | 71% |
| 9. Gebruiksgemak en toegankelijkheid | 50% | 4 | 2 | 2 | 75% |
| 10. Stabiliteit, beveiliging, regressie | 78% | 7 | 0 | 2 | 78% |
| **Totaal (gemiddelde)** | **62%** | 56 | 12 | 20 | 75% |

Lees dit zo: ruim zes op de tien eisen zijn aantoonbaar gehaald. Van bijna een kwart weten we het nog niet,
nu vooral omdat er geen testaccounts voor de verkoopkanalen waren. Dit is **geen** oordeel dat 59% van ARNET
werkt; het is wat er bewezen is. Na ronde 1 was dit 51% bewezen bij 64% dekking; na ronde 2 59% bij 71%.

## De eisen per onderdeel

Tekens: ✅ geslaagd · ❌ gezakt · ⛔ geblokkeerd · ⏳ niet getest. "(hersteld)" = was gezakt, is gerepareerd en opnieuw
gedaan in de echte app.

### 1. Eerste installatie en onboarding
- ✅ App start binnen 10 seconden met een welkomstscherm
- ✅ Wizard zonder hulp af te ronden
- ✅ Bedrijf en werkruimte aangemaakt met de ingevulde naam
- ✅ Lege of foute invoer geeft een begrijpelijke melding
- ✅ Teamvoorstel overnemen zonder extra klik (hersteld)
- ✅ Na herstart is alles bewaard
- ❌ Een leek kan zelf een AI aan de praat krijgen zonder de app te verlaten
- ❌ Direct na de wizard kloppen naam en tellingen overal (UX-004)
- ⏳ Windows en macOS

### 2. Shopify
- ✅ Shopify is te vinden vanuit het menu
- ✅ Foute gegevens geven een begrijpelijke melding (echt antwoord van Shopify)
- ✅ Een mislukte ophaalpoging staat eerlijk als mislukt, zonder verzonnen cijfers (hersteld, HONEST-002)
- ✅ ARIA noemt de echte oorzaak van een mislukte koppeling (ronde 2, hersteld ARIA-005)
- ❌ Een leek kan de winkel koppelen zonder ontwikkelaarsstappen (SHOPIFY-001)
- ⛔ Producten, voorraad, prijzen lezen · ⛔ Bestellingen lezen · ⛔ Product maken of voorraad wijzigen met goedkeuring

### 3. WooCommerce
- ✅ Te vinden · ✅ Koppelscherm met uitleg en leesbaar adresveld (hersteld) · ✅ Vier foutgevallen begrijpelijk · ✅ Ingetrokken of foute sleutel wordt als zodanig gemeld
- ✅ Producten met SKU, prijs en voorraad lezen · ✅ Voorraad wijzigen met controle vooraf en achteraf; botsende wijziging geweigerd · ✅ Bestellingen lezen (alle drie ronde 3: de code van ARNET tegen een echte testwinkel, niet via het scherm)
- ⛔ Koppelen via het scherm en synchronisatie in de app (de testwinkel heeft geen https-adres dat de testcomputer vertrouwt)

### 4. bol.com
- ✅ Te vinden, met eigen kopje (hersteld) · ✅ Ontbrekende gegevens gemeld · ✅ Foute sleutel begrijpelijk gemeld
- ⛔ Aanbod lezen · ⛔ Bestellingen · ⛔ Prijs of voorraad wijzigen met goedkeuring · ⛔ Meetellen in voorraad gelijk houden

### 5. Meta Ads
- ✅ Te vinden · ✅ Ontbrekende en foute sleutel begrijpelijk gemeld · ✅ Geen uitgave zonder akkoord (koppeling kan alleen lezen; voorbeeldvoorstel vroeg om akkoord)
- ❌ Campagne of concept aanmaken in Meta (bestaat niet)
- ⛔ Account kiezen · ⛔ Campagnes en resultaten lezen · ⛔ Advertentieteksten laten voorbereiden

### 6. ARIA
- ✅ Verzint geen cijfers; zegt wat ontbreekt · ✅ Directe opdracht werkt zonder AI · ✅ Geen stille betaalde AI
- ✅ Taalbegrip, ook informeel en vaag (ronde 2) · ✅ Vervolgvragen, "andere webshop", "nee, toch niet" (ronde 2) · ✅ Onthoudt binnen het gesprek (ronde 2) · ✅ Zet agents aan het werk (ronde 2) · ✅ Geld gaat nooit vanzelf (ronde 2) · ✅ Zoekt op internet met bron (ronde 2, één geval) · ✅ Benoemt een koppelprobleem zelf (hersteld, ARIA-007)
- ❌ Helpt een vastgelopen klant zonder AI (ARIA-001) · ❌ Gesprek leesbaar op een laptopscherm (UX-006) · ❌ Zegt nooit dat iets gebeurt terwijl er niets gebeurt (ARIA-006 hersteld voor "ik haal/open/start"; ARIA-008 deels; de controle is op woorden, dus nog niet waterdicht) · ❌ Voert een gevraagde handeling zelf uit in plaats van de klant het te laten herhalen (ARIA-010)
- ⏳ Stem

### 7. Agents
- ✅ Aanmaken via wizard · ✅ Modelkeuze: aanbevolen, één voor alle, per agent · ✅ Niet-gekoppelde AI wordt herkend en niet gebruikt · ✅ Status klopt · ✅ Veilig stoppen (noodstop) en hervatten
- ✅ Een echte taak uitvoeren en terugkoppelen (ronde 2) · ✅ Samenwerken in logische volgorde zonder dubbel werk (ronde 2) · ✅ Niets verzinnen en niets ongevraagd aanpassen (ronde 2)
- ❌ Echt werk en voorbeeldwerk zijn goed uit elkaar te houden (UX-007)
- ⛔ Een taak op een echte gekoppelde winkel

### 8. Automatiseringen over kanalen
- ✅ Automatisering aangemaakt en zichtbaar met tijdstip · ✅ "Nu uitvoeren" loopt eerlijk af (zonder AI: "Mislukt na 3 pogingen" met de reden) · ✅ Agentdienst blijft lopen als de sleutelkluis hangt (hersteld, CORE-001)
- ✅ Automatisering laten aanmaken door ARIA (hersteld en hertest, AUTO-003)
- ❌ Zonder AI direct melden in plaats van drie pogingen (AUTO-002)
- ⛔ Voorraad gelijk houden tussen winkels · ⛔ Een briefing met echte inhoud

### 9. Gebruiksgemak en toegankelijkheid
- ✅ Foutmeldingen begrijpelijk · ✅ Uitkomst staat bij de knop (hersteld) · ✅ Voorbeeldcijfers gelabeld bij het getal (hersteld) · ✅ Toetsenbordfocus zichtbaar (steekproef)
- ❌ Gesprek met ARIA leesbaar op een laptop (UX-006) · ❌ Geen vakjargon in klantschermen (UX-011)
- ⏳ Kleinere schermen · ⏳ Contrastmeting

### 10. Stabiliteit, beveiliging, regressie
- ✅ Geen crash tijdens de hele sessie · ✅ Herstart bewaart alles · ✅ Noodstop werkt en wordt vastgelegd · ✅ Sleutels alleen in de sleutelkluis (gecontroleerd op schijf en in het logboek) · ✅ Actielogboek legt handelingen vast · ✅ Agentdienst overleeft een hangende sleutelkluis en herstelt vanzelf (hersteld) · ✅ Alle automatische tests slagen na de reparaties (zie `FIX_LOG.md`)
- ⏳ Windows · ⏳ macOS
