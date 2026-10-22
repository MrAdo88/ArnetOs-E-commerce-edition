# ARNET Administratie

Een eigen, Exact-achtige administratie in het Command Center: alles lokaal, zonder abonnement, en
samen met de agents, goedkeuringen en het actielogboek. Gebouwd in fasen (B35).

| Fase | Onderdeel | Status |
|---|---|---|
| 1 | **Relaties** (klanten en leveranciers) en **offertes** | ✅ gebouwd en getest |
| 2 | **Bankafschriften** inlezen en betalingen koppelen aan facturen | ✅ gebouwd en getest |
| 3 | **Grootboek** (dubbel boekhouden), balans en winst-en-verliesrekening | ✅ gebouwd en getest |
| 4 | **Inkoopfacturen** en crediteuren (wat moet jij nog betalen) | ✅ gebouwd en getest |
| 5 | Btw-aangifte per rubriek en auditfile (XAF) voor de accountant | wacht op akkoord |

Wat er al was: facturen (met goedkeuring versturen, herinneringen), kasboek met categorieën,
btw-overzicht per kwartaal met CSV-export, urenregistratie.

ARNET is een hulpmiddel en geen gecertificeerd boekhoudpakket: de agent dient nooit zelf een
aangifte in en betaalt niets. Laat je jaarcijfers controleren door je boekhouder.

## Fase 1: relaties en offertes

![Relaties](img/administratie-relaties.png)

**Relaties** (menu → Relaties): klanten en leveranciers met contactpersoon, e-mail, telefoon, adres,
KvK-nummer (8 cijfers), btw-nummer (Nederlandse nummers worden precies gecontroleerd), IBAN
(controlecijfers), betaaltermijn en notities. Zoeken op naam, e-mail of KvK. Een relatie wordt nooit
verwijderd, alleen gearchiveerd (facturen en offertes blijven ernaar verwijzen). Met **Klanten uit
facturen overnemen** worden klanten van eerdere facturen in één keer relaties. Bij Facturen en Uren
worden e-mail en adres automatisch ingevuld als de klant een relatie is.

**Offertes** (menu → Offertes): een offerte hoort bij een klant, krijgt meteen een nummer
(OF-2026-0001) en is standaard 30 dagen geldig. Je bewaart hem als **PDF** (zelfde huisstijl als de
factuur) en stuurt hem zelf; ARNET verstuurt offertes niet. Daarna zet je hem op **Verstuurd**,
**Akkoord** of **Afgewezen**. Een verstuurde offerte die over de geldigheid is, krijgt het label
"verlopen". Bij akkoord maakt **Factuur maken** een conceptfactuur met dezelfde regels; versturen
gaat via Facturen en wacht op jouw goedkeuring. Verwijder je die conceptfactuur, dan staat de offerte
weer op geaccepteerd.

![Offerte als PDF](img/administratie-offerte-pdf.png)
![Offerte gefactureerd](img/administratie-offertes.png)

Waar: Business, Developer, Marketing en E-commerce Edition (niet in Creators).

## Fase 2: bank

![Bank](img/administratie-bank.png)

**Bank** (menu → Bank): download een afschrift in je bankapp en lees het in met **Bestand kiezen**.

- Formaten: **CAMT.053** (XML; ING, Rabobank, ABN AMRO, bunq, Knab, Triodos), de **CSV van ING**
  (puntkomma of komma) en de **CSV van Rabobank** (ook oude exports in Latin-1).
- ARNET heeft **geen verbinding met je bank** en kan dus nooit geld overmaken.
- Hetzelfde afschrift (of een overlappend afschrift) nog eens inlezen zet niets dubbel.
- Het saldo komt uit het afschrift (eindsaldo bij CAMT, "saldo na mutatie" bij CSV).
- Een binnenkomende betaling met **precies het factuurbedrag én het factuurnummer** in de
  omschrijving wordt automatisch gekoppeld: de factuur gaat op **betaald** en krijgt geen
  herinneringen meer. Het nummer wordt ook herkend met spaties of zonder streepje.
- Alleen hetzelfde bedrag? Met **Factuur** zie je de openstaande facturen met dat bedrag (eerst die
  met het nummer of de naam van de betaler) en koppel je met één klik. Deelbetalingen koppelt ARNET
  nog niet. Een verkeerde koppeling maak je ongedaan; de factuur staat dan weer open.
- Alles zonder factuur (bankkosten, huur, een leverancier) **boek** je met één klik in het kasboek:
  categorie en btw kies je zelf. Een transactie wordt nooit twee keer geboekt.

![Afschrift ingelezen, betaling automatisch gekoppeld](img/administratie-bank-inlezen.png)

Waar: E-commerce, Creators (sponsorbetalingen), Developer, Marketing en Business.

## Fase 3: grootboek

![Balans](img/administratie-balans.png)

**Grootboek** (menu → Grootboek): je administratie in dubbel boekhouden, zoals een boekhouder hem
ziet. ARNET maakt de boekingen **zelf** uit wat er al is, je typt niets over:

| Wat | Debet | Credit |
|---|---|---|
| Verstuurde factuur | Debiteuren (incl. btw) | Omzet facturen + Te betalen btw |
| Betaling van die factuur (op de boekdatum van de bank) | Bank | Debiteuren |
| Uitgave met btw | Kostenrekening + Voorbelasting | Bank |
| Uitgave met verlegde btw (bijv. Meta uit Ierland) | Kosten + Voorbelasting | Bank + Btw verlegd (per saldo 0) |
| Shopify-verkoop | Te ontvangen van Shopify | Omzet webshop + btw |
| Inkomst zonder factuur | Bank | Opbrengst + btw |

- **Winst en verlies** per jaar of kwartaal (bedragen zonder btw).
- **Balans** op een datum: activa en passiva met het resultaat tot nu toe. Debet is altijd gelijk aan
  credit, dus de balans sluit vanzelf; ARNET laat het zien als dat (door een fout) niet zo is.
- **Grootboekkaart** per rekening met alle mutaties en het lopende saldo.
- **Memoriaal**: zelf boeken wat niet via kasboek, facturen of bank gaat (privé-opname, lening,
  afschrijving). Met **Beginbalans invullen** zet je het banksaldo op de startdatum tegenover het
  eigen vermogen. Een boeking wordt alleen opgeslagen als debet en credit gelijk zijn.
- **Aansluiting bank**: ARNET vergelijkt het saldo van rekening 1100 Bank met het eindsaldo van je
  laatste afschrift en zegt of het klopt (zo niet: beginbalans of onverwerkte transacties).
- Bij **Bank** kun je een transactie nu ook **op een grootboekrekening** boeken (bijv. de
  btw-betaling op 1500 Te betalen btw, of een privé-opname op 0510 Privé).

Rekeningschema: een eenvoudige, Nederlandse indeling (0xxx vaste activa en eigen vermogen, 1xxx
bank, debiteuren, btw en crediteuren, 4xxx kosten, 7000 inkoop, 8xxx omzet, 9000 financieel).

![Winst en verlies](img/administratie-winst-verlies.png)

## Fase 4: inkoopfacturen en crediteuren

![PDF van de leverancier gelezen](img/administratie-inkoop-pdf-gelezen.png)

**Inkoop** (menu → Inkoop): de facturen van je leveranciers.

- **Toevoegen**: kies de leverancier (uit Relaties), vul het factuurnummer, de datum en per regel de
  categorie, het bedrag zonder btw en het tarief in. ARNET rekent de btw uit; staat er op de factuur
  een paar cent anders (afronding), vul dan het btw-bedrag van de factuur in. Een btw-bedrag dat
  niet bij het tarief past, wordt geweigerd. De vervaldatum is de factuurdatum plus de
  betaaltermijn van de leverancier, tenzij je zelf een datum kiest.
- **PDF van de leverancier**: ARNET leest de tekst uit de PDF en vult in wat het herkent:
  leverancier (op IBAN of naam), factuurnummer, factuurdatum, vervaldatum en bedrag. **Jij
  controleert altijd**; de PDF wordt bij de factuur bewaard en is later met één klik te openen.
  Een gescande PDF zonder tekst kun je eerst doorzoekbaar maken met OCRmyPDF (zit in de Business
  Edition).
- **Boeken**: elke regel komt in het **kasboek** (herkomst "Inkoopfactuur"), dus de btw telt mee
  als **voorbelasting** in je btw-overzicht, in het kwartaal van de factuurdatum. In het
  **grootboek** staat het bedrag op **1600 Crediteuren** tot het betaald is. Bij verlegde btw
  (EU-leverancier) betaal je de leverancier zonder btw; de btw staat dan zowel bij "verlegd" als
  bij voorbelasting.
- **Betalen** doe je zelf in je bankapp; ARNET maakt **nooit** geld over. Lees daarna je
  **bankafschrift** in: een afschrijving met precies het bedrag én het factuurnummer wordt vanzelf
  gekoppeld en de factuur gaat op betaald (op de boekdatum van de bank). Anders kies je bij Bank →
  **Inkoopfactuur** de juiste uit de voorstellen (zelfde bedrag; leverancier op IBAN of naam eerst).
  Je kunt een factuur ook zelf op betaald zetten met een datum.
- **Overzicht**: nog te betalen, te laat, binnen 7 dagen, en de ouderdom (0–30, 31–60, 61–90 en
  meer dagen). Op het dashboard van de Business Edition staat "Te betalen".
- **Verwijderen** kan alleen zolang de factuur niet betaald is; de kasboekregels gaan mee weg.

| Wat | Debet | Credit |
|---|---|---|
| Inkoopfactuur ontvangen | Kosten + Voorbelasting | Crediteuren |
| Inkoopfactuur betaald (boekdatum bank) | Crediteuren | Bank |

![Te laat](img/administratie-inkoop-te-laat.png)
![Bank koppelt de betaling](img/administratie-inkoop-bank-gekoppeld.png)
![Balans na betaling](img/administratie-inkoop-balans.png)

