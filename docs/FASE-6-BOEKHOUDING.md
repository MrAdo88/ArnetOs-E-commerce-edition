# Fase 6 — de Boekhouding-agent testen

De Boekhouding-agent houdt een **kasboek** bij op je eigen computer en maakt per kwartaal een
**btw-overzicht** in de rubrieken van de Nederlandse btw-aangifte.

> **Belangrijk:** de agent **boekt alleen**. Hij dient **nooit** zelf een aangifte in en betaalt
> niets. Het overzicht is een hulpmiddel: laat het bij twijfel controleren door je boekhouder.

![Boekhouding met voorbeeldgegevens](img/fase6-boekhouding.png)

*Schermafbeelding met voorbeeldgegevens (nep-winkel met 39 bestellingen), niet je eigen winkel.*

## Wat wordt er vanzelf geboekt?

| Bron | Hoe |
|---|---|
| Bestellingen uit Shopify | Als inkomst "Omzet webshop", gesplitst per btw-tarief (21%, 9%, 0%). Een geannuleerde bestelling wordt weer uit het kasboek gehaald. |
| Verkopen met een ander tarief (bijv. 19% Duitsland) | Apart, als "buitenlands tarief" — die horen niet in 1a/1b maar mogelijk in de **OSS**-aangifte |
| Goedgekeurde advertentie-uitgaven (Meta, Google, TikTok) | Als uitgave "Advertenties" met **btw verlegd** (rubriek 4b, en dezelfde btw als voorbelasting in 5b) |
| Goedgekeurde inkoop bij leveranciers | Als uitgave "Inkoop" **zonder** voorbelasting, tot je de factuur controleert |

Demo-uitgaven tellen nooit mee.

## Zelf boeken

Bij **Boekhouding → Zelf boeken** voeg je bijvoorbeeld een factuur van een leverancier,
verzendkosten of bankkosten toe. Vul het bedrag **inclusief** btw in; bij "btw verlegd" het
bedrag zonder btw, zoals op de factuur staat. De categorie wordt voorgesteld op basis van de
omschrijving ("PostNL" → Verzendkosten, "Shopify abonnement" → Software & abonnementen); je
kunt hem altijd wijzigen, ook bij bestaande boekingen.

## Btw-overzicht

| Rubriek | Wat |
|---|---|
| 1a | Verkopen met 21% btw |
| 1b | Verkopen met 9% btw |
| 1e | Verkopen met 0% of niet bij jou belast |
| 4b | Diensten uit andere EU-landen (btw verlegd), bijv. advertenties |
| 5b | Voorbelasting: btw op je uitgaven + de verlegde btw |
| Te betalen | 1a + 1b + 4b min 5b (negatief = terug te krijgen) |

Alleen boekingen in **euro** tellen mee. Je testwinkel `arnet-test` staat op dollars; die
boekingen zie je wel in het kasboek, maar niet in het btw-overzicht. Zet de winkelvaluta op EUR
(Shopify-admin → Settings → Store details) als je het overzicht wilt testen met je winkel.

**Exporteer voor je boekhouder (CSV)** zet alle boekingen en het overzicht in
`~/Documenten/ARNET/arnet-btw-<kwartaal>.csv` (of `~/ARNET/` als er geen documentenmap is), te
openen in LibreOffice Calc of Excel.

In de maand na elk kwartaal stuurt de Executive Assistant een herinnering, bijvoorbeeld
"Btw-aangifte 2026-Q3 moet uiterlijk 31-10-2026 binnen zijn". Uitzetten kan bij
**Instellingen → Meldingen → Herinnering btw-aangifte**.

## Checklist

- [ ] **Boekhouding** (menu) toont het btw-overzicht van het huidige kwartaal
- [ ] Boek een uitgave "PostNL verzendlabels", € 60,50, 21% → categorie **Verzendkosten**,
      voorbelasting (5b) € 10,50
- [ ] Boek een inkomst € 121,00, 21% → 1a: € 100,00 omzet, € 21,00 btw; **Te betalen: € 10,50**
- [ ] Bij een inkomst kun je geen "btw verlegd" kiezen
- [ ] Wijzig de categorie van een boeking → het overzicht per categorie past zich aan
- [ ] Verwijder een eigen boeking (prullenbak); boekingen uit Shopify kun je niet verwijderen
- [ ] **Exporteer (CSV)** → het bestand staat in `Documenten/ARNET` (het pad staat onder de knop) en opent in LibreOffice
- [ ] Testbestellingen in je winkel → na **Webshop → Nu ophalen** staan ze bij Boekhouding
      (bron "Shopify"); **Taken** toont "Transacties boeken"
- [ ] **Agents → Boekhouding** toont **Actief · boekt alleen**
- [ ] **Actielogboek**: "Boeking toegevoegd", "Categorie gewijzigd", "Btw-overzicht geëxporteerd"

## Voor technici

```sh
sqlite3 ~/.local/share/arnet-os/arnet.db 'SELECT day, kind, category, gross_cents, vat_cents, vat_code, source FROM transactions ORDER BY day DESC LIMIT 20'
```
