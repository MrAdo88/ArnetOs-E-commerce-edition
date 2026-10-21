# Fase 6 — de Dropshipping-agent testen (stap 1)

De Dropshipping-agent **bewaakt** je bestellingen, marges en levertijden. Hij laat zien wat je bij
welke leverancier moet bestellen en waarschuwt als iets blijft liggen.

> **Veiligheid**
> - De agent **bestelt niets** bij leveranciers en verandert niets in je winkel. Hij leest alleen.
> - Jij bestelt zelf en vinkt in ARNET aan dat het besteld is. Dat is alleen een aantekening.
> - Bestellen bij een leverancier via ARNET komt pas in stap 2. Dan vraagt elke bestelling eerst
>   jouw goedkeuring, met een harde limiet. Die limiet blijft **€0** tot jij een bedrag instelt.

![Dropshipping-pagina](img/fase6-dropshipping.png)

## Instellen

1. **Webshop** gekoppeld en opgehaald (zie [`FASE-4-TESTEN.md`](FASE-4-TESTEN.md)).
2. **Financiën**: vul per product de inkoopprijs in. Die geldt ook voor Dropshipping.
3. **Dropshipping** → bij elk product **Invullen**: leverancier, link, verzendkosten per stuk en
   levertijd tot de klant (dagen).
4. Optioneel bij **Instellingen → Dropshipping**:
   - melding als een bestelling zoveel dagen niet besteld is (standaard **2**);
   - waarschuwing onder deze marge (standaard **15%**);
   - levertijd die je klanten belooft (standaard **10 dagen**).
5. Optioneel bij **Meldingen**: zet **Bestelling ligt stil (dropshipping)** aan of uit.

## Wat de agent doet

| Onderdeel | Wat |
|---|---|
| Nog te bestellen | Per leverancier: welke producten, hoeveel stuks, voor welke bestellingen, met een link naar het product en de geschatte inkoop. |
| Bestellingen | Betaalde bestellingen die nog niet verzonden zijn, met hun status: *Nog bestellen*, *Ligt stil*, *Besteld bij leverancier* of *Levertijd voorbij*. |
| Meldingen | Een betaalde bestelling is na 2 dagen nog niet besteld, of de levertijd van de leverancier is voorbij en de bestelling is nog niet verzonden. Je krijgt per bestelling één melding. |
| Marge | Prijs zonder 21% btw − inkoop − verzending − gemiddelde advertentiekosten per bestelling (als de Marketing-agent gekoppeld is). Waarschuwing bij verlies of onder 15%. |
| Levertijd | Waarschuwing als de leverancier langer nodig heeft dan je klanten belooft. |
| Dagelijkse controle | Eén keer per dag een samenvatting in **Taken** en het **Actielogboek**. |

**Voorbeeld marge:** een product van €24,95 kost zonder btw €20,62. Na €8 inkoop en €2,50
verzending blijft €10,12 over. Dat is een marge van 49%.

## Zelf testen

1. Maak in je testwinkel (arnet-test) een testbestelling. Gebruik de **Bogus Gateway** of markeer
   een conceptbestelling als betaald. Verzend hem nog niet.
2. **Webshop → Nu ophalen** en open **Dropshipping**. De bestelling staat bij *Nog te bestellen*.
3. Vul bij het product een leverancier in. De inkooplijst toont nu die leverancier.
4. Klik bij de bestelling op **Besteld**, eventueel met het bestelnummer van de leverancier. De
   bestelling verdwijnt van de inkooplijst en staat in het **Actielogboek**.
5. Markeer de bestelling in Shopify als verzonden en haal opnieuw op. Hij verdwijnt uit de lijst.
6. Vul een hoge inkoopprijs in. Bij het product verschijnt "Verlies van …".
7. **Noodstop** aan: de agent doet niets meer tot je hem weer uitzet.

## Wat nog niet kan

- Automatisch bestellen bij een leverancier (stap 2, alleen met goedkeuring en limieten).
- Track & trace van de leverancier ophalen. Verzonden markeer je zoals altijd in Shopify.
- Productonderzoek (welke producten verkopen goed). Dat kan later.
