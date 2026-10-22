# ARNET Administratie

Een eigen, Exact-achtige administratie in het Command Center: alles lokaal, zonder abonnement, en
samen met de agents, goedkeuringen en het actielogboek. Gebouwd in fasen (B35).

| Fase | Onderdeel | Status |
|---|---|---|
| 1 | **Relaties** (klanten en leveranciers) en **offertes** | ✅ gebouwd en getest |
| 2 | Bankafschriften inlezen (ING, Rabobank, ABN AMRO) en betalingen koppelen aan facturen | wacht op akkoord |
| 3 | Grootboek (dubbel boekhouden), balans en winst-en-verliesrekening | later |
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
