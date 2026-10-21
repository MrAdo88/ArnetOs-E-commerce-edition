# Fase 6 — de Finance-agent testen

De Finance-agent **rekent alleen**. Hij gebruikt:

- de winkelgegevens van de Shopify-agent (bestellingen en orderregels van de laatste 30 dagen);
- de **inkoopprijzen** die jij per product invult (die staan alleen op je eigen computer);
- de uitgaven van de agents die zijn goedgekeurd (demo-uitgaven tellen niet mee).

Hij doet **geen betalingen** en verandert niets in je winkel.

| Onderdeel | Wat je ziet |
|---|---|
| Omzet 30 dagen | Omzet en aantal bestellingen (geannuleerde bestellingen tellen niet mee) |
| Brutowinst (schatting) | Omzet min inkoopprijs × aantal, alleen voor producten met een inkoopprijs |
| Uitgaven agents | Goedgekeurde echte uitgaven van de laatste 30 dagen |
| Prognose 30 dagen | Gemiddelde omzet per dag van de laatste 14 volledige dagen × 30, met de trend van de laatste week t.o.v. de week ervoor |
| Dagoverzicht | Eén keer per dag een korte samenvatting; komt ook in de briefing van de CEO-agent |

Bedragen uit je winkel staan in de valuta van je winkel. Je testwinkel `arnet-test` staat op
dollars (US$). Wil je euro's, zet dan in Shopify-admin bij **Settings → Store details → Store
currency** de valuta op EUR.

![Financiën met voorbeeldgegevens](img/fase6-finance.png)

*Schermafbeelding met voorbeeldgegevens (nep-winkel), niet je eigen winkel.*

## Voorbereiding (eenmalig)

1. Voeg in Shopify-admin van `arnet-test` een paar **producten** toe met een prijs.
2. Maak een paar **testbestellingen**: **Orders → Create order**, voeg producten toe en kies
   **Collect payment → Mark as paid**.
3. Command Center → **Webshop → Nu ophalen**.

## Checklist

- [ ] **Financiën** (menu) toont de omzet en het aantal bestellingen van de laatste 30 dagen
- [ ] Bij "Winst per product" staan je verkochte producten met aantal en omzet
- [ ] Vul bij een product de **inkoopprijs per stuk** in (bijv. `12,50`) → **Opslaan** →
      winst en marge verschijnen; marge onder 20% wordt rood
- [ ] **Brutowinst** bovenaan telt alleen producten met een inkoopprijs
- [ ] Ongeldige invoer (bijv. `abc`) geeft "Vul een bedrag in, bijv. 12,50"
- [ ] **Agents → Finance** toont **Actief · rekent alleen**
- [ ] **Taken** toont "Financieel dagoverzicht" (zonder label "Demo"); de volgende dag noemt
      de CEO-briefing het overzicht
- [ ] **Actielogboek** toont "Inkoopprijs ingesteld" en "Financieel dagoverzicht gemaakt"

## Voor technici

```sh
sqlite3 ~/.local/share/arnet-os/arnet.db 'SELECT * FROM product_costs'
sqlite3 ~/.local/share/arnet-os/arnet.db 'SELECT day, text FROM finance_reports ORDER BY day DESC LIMIT 3'
```
