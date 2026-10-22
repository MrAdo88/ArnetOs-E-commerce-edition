# ARNET Administratie

Een eigen, Exact-achtige administratie in het Command Center: alles lokaal, zonder abonnement, en
samen met de agents, goedkeuringen en het actielogboek. Gebouwd in fasen (B35).

| Fase | Onderdeel | Status |
|---|---|---|
| 1 | **Relaties** (klanten en leveranciers) en **offertes** | ✅ gebouwd en getest |
| 2 | **Bankafschriften** inlezen en betalingen koppelen aan facturen | ✅ gebouwd en getest |
| 3 | Grootboek (dubbel boekhouden), balans en winst-en-verliesrekening | wacht op akkoord |
| 4 | Inkoopfacturen en crediteuren (wat moet jij nog betalen) | later |
| 5 | Btw-aangifte per rubriek en auditfile (XAF) voor de accountant | later |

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
