# Koppelingen: wat werkt, wat niet, wat niet getest kon worden

Stand 21-11-2026. Betekenis: **PASS** = getest en goed · **FAIL** = getest en niet goed · **PARTIAL** = deels ·
**BLOCKED** = kon niet getest worden omdat er geen testaccount of AI-model was · **NOT TESTED** = niet aan toegekomen.

**Ronde 3:** voor WooCommerce is een echte testwinkel opgezet in de testomgeving (WordPress met WooCommerce, 10
fictieve producten, 3 bestellingen). De WooCommerce-code van ARNET is daar rechtstreeks tegen gedraaid: lezen en
schrijven werken. Dit ging via de kern van ARNET, **niet via het scherm van de app**: de app eist https en de
testwinkel heeft alleen een lokaal adres.

Voor de andere kanalen geldt: er is **geen echte winkel of advertentieaccount** gekoppeld. "PASS" in de kolom
Koppeling betekent hier alleen: het koppelscherm is gevonden, werkt, en geeft bij foute gegevens een begrijpelijke
melding op basis van het echte antwoord van de dienst. Dat bewijst niet dat lezen en schrijven werken.

| Platform | Koppeling (scherm en foutmeldingen) | Lezen | Schrijven | Agents | Bewijs |
|---|---|---|---|---|---|
| Shopify | PARTIAL: scherm werkt en meldt "Winkel niet gevonden — controleer de winkelnaam"; maar koppelen vraagt dat je zelf een app maakt in het Shopify Dev Dashboard (SHOPIFY-001) | BLOCKED | BLOCKED | BLOCKED | `bewijs/voor-026-shopify-inst.png`; taak "Winkelgegevens ophalen … Mislukt" in Taken |
| WooCommerce | PASS voor foutmeldingen; koppelen via het scherm met de lokale testwinkel BLOCKED (de app eist terecht https; een eigen certificaat vertrouwen is op de testcomputer tegengehouden) | **PASS** (ronde 3, echte testwinkel): 10 producten met SKU, prijs en voorraad; 3 bestellingen | **PASS** (ronde 3, echte testwinkel): voorraad 2 → 7 gewijzigd en gecontroleerd, botsende wijziging geweigerd, teruggezet | NOT TESTED | `bewijs/ronde3-woocommerce-echte-testwinkel.txt`; test `echte_woocommerce_lezen_en_schrijven` |
| bol.com | PASS: "Vul eerst je bol.com Client ID in" en "bol.com weigert de inlog (Client ID of secret klopt niet)" | BLOCKED | BLOCKED | BLOCKED | `bewijs/voor-027-bol-woo.png`, veldnotities |
| Meta Ads | PARTIAL: scherm werkt en meldt "De Meta-toegangssleutel is ongeldig of verlopen"; de koppeling kan alleen lezen (META-001) | BLOCKED | FAIL (bestaat niet: campagnes maken of aanpassen kan niet vanuit ARNET) | BLOCKED | veldnotities |
| E-mail (klantenservice, facturen) | NOT TESTED | NOT TESTED | NOT TESTED | NOT TESTED | Instelvelden gezien, niet ingevuld |
| Analytics (GA4, Search Console) | NOT TESTED | NOT TESTED | n.v.t. | NOT TESTED | Alleen het scherm Groei bekeken |
| Facebook/Instagram plaatsen | NOT TESTED | NOT TESTED | NOT TESTED | NOT TESTED | - |

## Gedrag bij problemen (wel getest)

| Situatie | Uitkomst | Oordeel |
|---|---|---|
| Niets gekoppeld | Webshop-pagina zegt per kanaal waar je de sleutel invult | PASS |
| Foute winkelnaam, daarna automatisch ophalen | Taak staat als "Mislukt" met de reden; niets wordt verzonnen | PASS |
| Winkel ingesteld maar nog nooit gelezen | Toonde "Omzet vandaag € 0,00" en "0 bestellingen" (HONEST-002). Hersteld: nu een streepje met "Nog geen gegevens" | FAIL → hersteld |
| Sleutels: waar staan ze? | Alleen in de sleutelkluis van de computer. Gecontroleerd: de ingevoerde testsleutels staan in geen enkel bestand van ARNET en niet in het logboek (alleen de naam van de sleutel) | PASS |
| Sleutelkluis antwoordt niet | Agentdienst bevroor (CORE-001). Hersteld en opnieuw getest | FAIL → hersteld |

## Wat er nodig is om de BLOCKED-vakjes te testen

1. Een Shopify-testwinkel met een app (Client-ID en secret), door jou zelf in de app ingevuld.
2. Een WooCommerce-testwinkel (bijvoorbeeld een gratis proefsite) met een REST-sleutel.
3. Een bol.com-verkopersaccount met Retailer API-sleutel (bol.com heeft geen vrije testomgeving voor iedereen).
4. Een Meta-advertentieaccount met een leessleutel.
5. Een AI-model (zie `ROADMAP_TO_100.md`, punt 1).

Sleutels plak je nooit in de chat; je vult ze zelf in de app in.
