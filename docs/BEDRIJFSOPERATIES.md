# Autonomous Business Operating System: plan en eerlijke stand

Opdracht: masterprompt v1.1 van de founder (19-11-2026). Doel: ARNET leest niet alleen, maar **past echt dingen aan**
in een gekoppelde winkel. Dat gebeurt altijd met jouw goedkeuring, of als routine binnen grenzen die jij zelf instelt.

## Vaste regels

- Een agent zet een wijziging klaar. Standaard **wacht die op jouw goedkeuring**.
- **Routinewerk** gaat zonder te vragen door, maar alleen als alles klopt:
  - de agent staat op autonomie 3 of hoger;
  - de agent heeft het recht "winkel: schrijven";
  - de regel voor die soort actie staat aan;
  - de wijziging blijft binnen jouw grenzen (prijs ±%, voorraad ±stuks, aantal per dag);
  - de pauzeknop staat uit en de noodstop is niet actief.
- **Nooit als routine:** geld (betalen, terugbetalen, budget), sleutels, verwijderen en grote bulkwijzigingen. Die
  vragen altijd apart om jouw goedkeuring.
- **Nooit dubbel:** elke wijziging heeft een vaste sleutel. Bij Shopify-voorraad stuurt ARNET ook het `@idempotent`-
  kenmerk en het verwachte oude aantal (`changeFromQuantity`) mee. Shopify verplicht beide sinds API-versie 2026-04.
- **Gecontroleerd:**
  - vooraf: klopt de oude waarde nog? Is er intussen iets veranderd, dan past ARNET niets aan;
  - achteraf: ARNET leest terug of de nieuwe waarde er echt staat. Alleen dan heet het "Gedaan". Anders "Onzeker:
    kijk in Shopify", nooit "gelukt".
- Alles staat in het actielogboek, met wie, wat, wanneer en waarom (routine of goedkeuring).

## Fasen

| # | Fase | Stand |
|---|---|---|
| 1 | Audit van wat er al is | ✅ Shopify: lezen + product als concept (B202). Geen bol.com, Amazon of WooCommerce. Routinewerk zonder te vragen bestond niet. |
| 2 | Bedrijfscontext per winkel | ✅ (B322) Webshop → Bedrijfscontext per winkel en gereedschap `winkel.overzicht`: per winkel verkoop (30 dagen), best verkocht, bijna op, wachtende en recente winkelacties, rechten en jouw doelen (uit het geheugen, project "Winkel"). Vers uitgerekend; geen gegevens = "geen gegevens". Amazon-verkopen worden nog niet gelezen. Getest in de kern en de demo. |
| 3 | Schrijfrechten ontdekken | ✅ (B321) Webshop → Rechten per winkel: Shopify-rechten worden uitgelezen (ja/nee per handeling, met wat ontbreekt). bol.com, WooCommerce en Amazon geven geen lijst: eerlijk "onbekend", of "nee" na een geweigerde wijziging. Getest tegen een nagebootste Shopify. |
| 4 | Rechten van het platform gekoppeld aan agents | ✅ Recht "winkel: schrijven" per agent, autonomie, routineregels (B204). |
| 5 | Business Action Orchestrator | ✅ `bedrijfsacties.rs` (B204). |
| 6 | Shopify-schrijfacties | ✅ Code: prijs, voorraad, publiceren/concept, nieuw product als concept. **Getest tegen een nagebootste Shopify-server, nog niet tegen je echte winkel.** |
| 7 | bol.com Retailer API | ✅ Code (B206): aanbiedingen lezen, prijs en voorraad aanpassen (Offer API v11), met dezelfde regels en controles als Shopify. **Getest tegen een nagebootste bol.com-server; echt bewijs wacht op je bol.com API-sleutels.** Automatisch elk kwartier ophalen volgt. |
| 8 | Amazon Seller (SP-API) | ✅ Code (B312): listings lezen, prijs en voorraad (eigen verzending), elke wijziging eerst door Amazon gecontroleerd. **Getest tegen een nagebootste Amazon; een echte test vraagt jouw ontwikkelaarsapp bij Amazon.** |
| 9 | WooCommerce | ✅ Code (B207): producten en varianten lezen, prijs, voorraad en publiceren, met dezelfde regels en controles. **Getest tegen een nagebootste WooCommerce-server; echt bewijs wacht op een REST-sleutel van een WooCommerce-winkel.** |
| 10 | Over platforms heen (voorraad gelijk houden) | ✅ Code (B212): één leidende winkel, koppelen op SKU, verschillen worden voorraadwijzigingen met de gewone regels. Eén richting. **Echt bewijs wacht op twee gekoppelde winkels.** |
| 11 | Doorlopend werk (24/7) | ✅ Code (B212): de agent-runtime leest Shopify, bol.com en WooCommerce elk kwartier en start "voorraad gelijk houden" vanzelf na nieuwe gegevens (als jij het aanzette), zolang ARNET of de achtergronddienst draait. Aanvulvoorstel bij lage voorraad (B222, alleen advies). |
| 12 | ARIA voert opdrachten in gewone taal uit | ✅ De agents hebben het gereedschap `winkel.prijs`, `winkel.voorraad` en `winkel.publiceren`. |
| 13 | Business Command Center | 🔄 Webshop: winkelacties, routineregels, pauze, bol.com, WooCommerce, voorraad gelijk houden en aanvullen. Winkelacties staan live in de Live Shell in het neurale web met hun echte stappen (B222). |
| 14 | Goedkeuring, beveiliging en limieten | ✅ Bestaande noodstop, goedkeuringen en logboek. Nieuw: routineregels, pauzeknop en controle tegen dubbel uitvoeren. |
| 15 | Eindtest (A–J) | ⏳ Zie hieronder. |

## Eindtest

| Test | Stand |
|---|---|
| A Koppelen | ✅ Shopify (al eerder met de echte testwinkel `arnet-test`) |
| B Lezen | ✅ Shopify (echt) |
| C Wijzigen | 🔄 Code klaar; akkoord voor één testwijziging gegeven. Webshop → Proefwijziging (B351) doet C, E en H in een paar klikken; wacht op jouw proef in de app en het Shopify-recht `write_inventory` |
| D Aanmaken | 🔄 Product als concept (B202), nu met teruglezen (B353); Webshop → Proefwijziging → "Testproduct als concept (D)". Wacht op jouw proef met de echte winkel |
| E Uitvoeren | 🔄 Zoals C |
| F Samenwerken | 🔄 Code (B328): werkstroom "Winkeltaak met het team" (Growth → Finance → Shopify-agent → directeur, via het teambord). Getest met vastgelegde AI-antwoorden; echt bewijs wacht op een ronde met een echt taalmodel en je winkel. |
| G Zelfstandig na een gebeurtenis | 🔄 Code (B331): lage voorraad start vanzelf de werkstroom "Winkeltaak met het team" (aan te zetten in Webshop, nooit dubbel, daglimiet); het team rondt af met een aanvulvoorstel en verhoogt de voorraad niet zonder echte nieuwe voorraad. Getest met vastgelegde AI-antwoorden; echt bewijs wacht op een echte winkel en een echt taalmodel. |
| H Controleren | ✅ in code (teruglezen na elke wijziging); echt bewijs zoals C |
| I Herstel | ✅ in code: afgebroken = "onzeker", nooit vanzelf opnieuw; vaste sleutel; getest tegen de nagebootste server |
| J Controle | ✅ Goedkeuring, routinegrenzen, pauze, noodstop en logboek zijn getest |

Nog niets hiervan is 100% klaar zolang C, D, E, G en H niet met een echte winkel zijn bewezen.
