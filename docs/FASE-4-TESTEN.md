# Fase 4 — je Shopify-winkel koppelen (alleen lezen)

De Shopify-agent **leest alleen**: producten, voorraad en de bestellingen van de laatste 30
dagen. Hij kan niets in je winkel veranderen. De app vraagt bij Shopify alleen leesrechten,
en ARNET OS weigert zelf ook elk verzoek dat iets zou wijzigen.

Test eerst met een **dev-store** (gratis testwinkel), niet met je echte winkel.

## Stap 1 — Dev Dashboard-app en dev-store maken (in je browser)

Sinds 2026 maak je Shopify-apps in het **Dev Dashboard**, niet meer in de winkel-admin.

1. Ga naar <https://dev.shopify.com/dashboard> en log in (of maak een gratis account).
2. **Dev stores → Create dev store.** Kies een naam, bijvoorbeeld `arnet-test`.
   Vink **testgegevens** aan als dat kan (dan heb je meteen producten en bestellingen).
3. **Apps → Create app → Start from Dev Dashboard.** Naam: `ARNET OS`.
4. Bij **Versions → Create version**:
   - Scopes / toegangsrechten: alleen `read_products` en `read_orders`
   - **Release** de versie.
5. **Home → Install app** → kies je dev-store `arnet-test` → installeren.
6. Open **Settings** van de app. Daar staan de **Client ID** en het **Client secret**.

> Belangrijk: de app en de winkel moeten in **dezelfde organisatie** in het Dev Dashboard
> staan. Anders zegt Shopify "shop_not_permitted".

Deel de Client ID en het Client secret **nooit** in een chat of e-mail. Je vult ze alleen in
het Command Center in.

## Stap 2 — koppelen in ARNET OS

1. **Command Center → Instellingen → Webshop (Shopify)**
2. **Winkelnaam:** `arnet-test` (het deel vóór `.myshopify.com`)
3. **Client-ID:** plakken
4. **Shopify Client-secret:** plakken → **Opslaan**. Het secret gaat de systeem-keyring in.
   Het komt niet in een bestand terecht en ook niet in het logboek.
5. **Verbinding testen** → je ziet "Verbonden met … (….myshopify.com, EUR)"

![Instellingen → Webshop (Shopify)](img/fase4-instellingen.png)

## Checklist

- [ ] **Agents → Shopify** toont **Actief · alleen lezen**
- [ ] **Webshop → Nu ophalen** → je producten met prijs en voorraad verschijnen
- [ ] Een product met voorraad 5 of minder krijgt het rode label **Bijna op**
- [ ] Je bestellingen staan eronder, met de betaalstatus in het Nederlands
- [ ] Maak in Shopify een testbestelling (testbetaling: <https://help.shopify.com/manual/checkout-settings/test-orders>)
      → binnen 15 minuten, of meteen met **Nu ophalen**: **Dashboard → Bedrijf vandaag**
      toont **Echte winkelcijfers** met de omzet en het aantal bestellingen van vandaag
- [ ] **Taken** toont "Winkelgegevens ophalen (alleen lezen)" van de Shopify-agent (zonder label "Demo")
- [ ] **Actielogboek** toont wat er gelezen is (aantal producten en bestellingen)
- [ ] De volgende dag noemt de **CEO-briefing** je omzet en producten die bijna op zijn
- [ ] **Noodstop** → de Shopify-agent haalt niets meer op tot je hervat
- [ ] Fout testen: verwijder het secret bij Instellingen → **Nu ophalen** geeft een duidelijke
      Nederlandse foutmelding, en op de Webshop-pagina staat "Laatste poging mislukt"

![Webshop-pagina](img/fase4-webshop.png)

## Oudere winkel met een bestaande custom app?

Heb je vóór 2026 al een custom app in je winkel-admin gemaakt? Laat dan de Client-ID leeg,
open "Oudere winkel met een bestaand toegangstoken?" en plak daar de Admin API-sleutel
(`shpat_…`). Gebruik ook dan alleen leesrechten.

## Voor technici

```sh
sqlite3 ~/.local/share/arnet-os/arnet.db 'SELECT * FROM shopify_sync'
sqlite3 ~/.local/share/arnet-os/arnet.db 'SELECT title, inventory FROM shopify_products'
journalctl --user -u arnet-agentd -f
```
