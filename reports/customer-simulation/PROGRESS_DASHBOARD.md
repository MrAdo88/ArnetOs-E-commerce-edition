# Voortgang: gemeten, niet geschat

Stand 21-11-2026 na ronde 1. Tien onderdelen, elk 10%. Per onderdeel staan de eisen vooraf vast. Een eis telt
alleen als **geslaagd** wanneer hij in de echte app is gedaan en gelukt. Geblokkeerd of niet uitgevoerd telt
**niet** als geslaagd.

Twee getallen per onderdeel:
- **Bewezen** = geslaagde eisen gedeeld door alle eisen.
- **Dekking** = hoeveel eisen überhaupt getest konden worden. Een lage dekking betekent: we weten het nog niet.

| Onderdeel | Bewezen | Geslaagd | Gezakt | Geblokkeerd / niet getest | Dekking |
|---|---|---|---|---|---|
| 1. Eerste installatie en onboarding | 67% | 6 | 2 | 1 | 89% |
| 2. Shopify | 38% | 3 | 1 | 4 | 50% |
| 3. WooCommerce | 50% | 4 | 0 | 4 | 50% |
| 4. bol.com | 43% | 3 | 0 | 4 | 43% |
| 5. Meta Ads | 43% | 3 | 1 | 3 | 57% |
| 6. ARIA | 27% | 3 | 3 | 5 | 55% |
| 7. Agents | 63% | 5 | 1 | 2 | 75% |
| 8. Automatiseringen over kanalen | 50% | 3 | 1 | 2 | 67% |
| 9. Gebruiksgemak en toegankelijkheid | 50% | 4 | 2 | 2 | 75% |
| 10. Stabiliteit, beveiliging, regressie | 78% | 7 | 0 | 2 | 78% |
| **Totaal (gemiddelde)** | **51%** | 41 | 11 | 29 | 64% |

Lees dit zo: ongeveer de helft van alle eisen is aantoonbaar gehaald. Van ruim een derde weten we het nog niet,
vooral omdat er geen AI-model en geen testaccounts waren. Dit is **geen** oordeel dat de helft van ARNET werkt;
het is wat er bewezen is.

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
- ❌ Een leek kan de winkel koppelen zonder ontwikkelaarsstappen (SHOPIFY-001)
- ⛔ Producten, voorraad, prijzen lezen · ⛔ Bestellingen lezen · ⛔ Product maken of voorraad wijzigen met goedkeuring · ⛔ Opdracht via ARIA of een agent

### 3. WooCommerce
- ✅ Te vinden · ✅ Koppelscherm met uitleg en leesbaar adresveld (hersteld) · ✅ Vier foutgevallen begrijpelijk · ✅ Ingetrokken of foute sleutel wordt als zodanig gemeld
- ⛔ Producten en varianten · ⛔ Voorraad · ⛔ Bestellingen · ⛔ Synchronisatie

### 4. bol.com
- ✅ Te vinden, met eigen kopje (hersteld) · ✅ Ontbrekende gegevens gemeld · ✅ Foute sleutel begrijpelijk gemeld
- ⛔ Aanbod lezen · ⛔ Bestellingen · ⛔ Prijs of voorraad wijzigen met goedkeuring · ⛔ Meetellen in voorraad gelijk houden

### 5. Meta Ads
- ✅ Te vinden · ✅ Ontbrekende en foute sleutel begrijpelijk gemeld · ✅ Geen uitgave zonder akkoord (koppeling kan alleen lezen; voorbeeldvoorstel vroeg om akkoord)
- ❌ Campagne of concept aanmaken in Meta (bestaat niet)
- ⛔ Account kiezen · ⛔ Campagnes en resultaten lezen · ⛔ Advertentieteksten laten voorbereiden

### 6. ARIA
- ✅ Verzint niets als zij niet kan werken · ✅ Directe opdracht werkt zonder AI ("Open instellingen") · ✅ Geen stille betaalde AI
- ❌ Helpt een vastgelopen klant verder zonder AI (ARIA-001; de melding zelf is wel hersteld) · ❌ Gesprek leesbaar op een laptopscherm (UX-006) · ❌ Kan een probleem zelf onderzoeken
- ⛔ Taalbegrip · ⛔ Geheugen · ⛔ Tools gebruiken en delegeren · ⛔ Internet · ⛔ Stem

### 7. Agents
- ✅ Aanmaken via wizard · ✅ Modelkeuze: aanbevolen, één voor alle, per agent · ✅ Niet-gekoppelde AI wordt herkend en niet gebruikt · ✅ Status klopt · ✅ Veilig stoppen (noodstop) en hervatten
- ❌ Echt werk en voorbeeldwerk zijn goed uit elkaar te houden (UX-007)
- ⛔ Een echte taak uitvoeren · ⛔ Samenwerken zonder dubbel werk

### 8. Automatiseringen over kanalen
- ✅ Automatisering aangemaakt en zichtbaar met tijdstip · ✅ "Nu uitvoeren" loopt eerlijk af (zonder AI: "Mislukt na 3 pogingen" met de reden) · ✅ Agentdienst blijft lopen als de sleutelkluis hangt (hersteld, CORE-001)
- ❌ Zonder AI direct melden in plaats van drie pogingen (AUTO-002)
- ⛔ Voorraad gelijk houden tussen winkels · ⛔ Een briefing met echte inhoud

### 9. Gebruiksgemak en toegankelijkheid
- ✅ Foutmeldingen begrijpelijk · ✅ Uitkomst staat bij de knop (hersteld) · ✅ Voorbeeldcijfers gelabeld bij het getal (hersteld) · ✅ Toetsenbordfocus zichtbaar (steekproef)
- ❌ Gesprek met ARIA leesbaar op een laptop (UX-006) · ❌ Geen vakjargon in klantschermen (UX-011)
- ⏳ Kleinere schermen · ⏳ Contrastmeting

### 10. Stabiliteit, beveiliging, regressie
- ✅ Geen crash tijdens de hele sessie · ✅ Herstart bewaart alles · ✅ Noodstop werkt en wordt vastgelegd · ✅ Sleutels alleen in de sleutelkluis (gecontroleerd op schijf en in het logboek) · ✅ Actielogboek legt handelingen vast · ✅ Agentdienst overleeft een hangende sleutelkluis en herstelt vanzelf (hersteld) · ✅ Alle automatische tests slagen na de reparaties (zie `FIX_LOG.md`)
- ⏳ Windows · ⏳ macOS
