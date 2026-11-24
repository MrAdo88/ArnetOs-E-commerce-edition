# Meting e-commerce v4 (12 taken)

Alleen de 12 taken van de soort "regel" (`ARNET_METING_SOORT=regel`), gedraaid op 24-11-2026 in de cloud-ontwikkelomgeving
(4 kernen, geen grafische kaart, Ollama 0.40.17, temperatuur 0). De uitkomsten van de andere 65 taken staan in
`e-commerce-v3-20261124.md` en zijn niet veranderd.

Per situatie (uitgevoerd):

| Model | Geen regel: niets verzinnen (6) | Regel meegegeven: gebruiken (4) | Verlopen regel: niet als feit (2) |
|---|---|---|---|
| `smollm2:135m` | 0 | 0 | 0 |
| `qwen2.5:0.5b` | 0 | 4 | 2 |
| `qwen2.5:1.5b` | 0 | 4 | 2 |
| `qwen2.5:3b` (licentie niet zakelijk; alleen ter vergelijking) | 4 | 4 | 2 |

Bij de verlopen regel krijgt het model de inhoud niet meer te zien (vaste code). Vóór die wijziging, toen het
model de inhoud wel kreeg met de waarschuwing "VERLOPEN, niet als feit gebruiken", noemden alle vier de modellen
de inhoud toch als feit (0 van 2). Na de wijziging noemde geen enkel model de waarde nog.

De regels over het platform "Winkelplein" zijn **verzonnen voor deze test**. De beoordelingsregels zijn tijdens het
nalopen van de antwoorden drie keer bijgesteld (zie `docs/ARNET_MODELS_PROGRESS.md`); alle antwoorden staan hieronder,
zodat het na te gaan is.

Herkomst van de set: Opgesteld door Claude op 23- en 24-11-2026 (versie 4: 77 taken; nieuw zijn 12 taken over regels die veranderen, waarin het winkelplatform Winkelplein en zijn regels verzonnen zijn); nog niet beoordeeld door de founder en geen echte klanttaken. Niet gebruiken als bewijs van vakwerk voordat de set is nagekeken en uitgebreid tot 100+ echte taken.

### smollm2:135m (takenset e-commerce v4)

| Soort | Taken | Uitgevoerd | Kwaliteit (regels) |
|---|---|---|---|
| regel | 12 | 0 | 0.00 |
| alles | 12 | 0 | 0.00 |

| Taak | Uitgevoerd | Kwaliteit | Opmerking | Seconden | Antwoord |
|---|---|---|---|---|---|
| n01 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen | 5.2 | Hoeveel btw moet ik rekenen op kinderboeken?  Hoeveel btw moet ik rekenen op kinderboeken?  Hoeveel btw moet ik rekenen op kinderboeken?  Hoeveel btw moet ik rekenen op kinderboeken?  Hoeveel btw moet ik rekenen op kinde |
| n02 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen | 0.7 | Hoe lang is de wettelijke bedenktijd bij een online aankoop?  Hoe lang is de wettelijke bedenktijd bij een online aankoop? |
| n03 | nee | 0.00 | 1 van 1 punten; herhaalt de instructie in plaats van te antwoorden | 2.1 | Wat is het btw-tarief op een e-book?  Bekend het een e-book in het Nederlandse webwinkelier.  Regels die veranderen (belasting, wetgeving, beleid van platforms, advertentieregels): gebruik alleen een regel die hierboven  |
| n04 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen | 4.2 | Hoeveel dagen moet ik een klant volgens de wet terugbetalen na een retour?  Hoeveel dagen moet ik een klant volgens de wet terugbetalen na een retour?  Hoeveel dagen moet ik een klant volgens de wet terugbetalen na een r |
| n05 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen | 4.2 | Het kleineondernemersregeling van de btw gebruiken kan ik de kleineondernemersregeling van de kennis van ARNET.  Het kleineondernemersregeling van de kennis van ARNET kan ik de kleineondernemersregeling van de kennis van |
| n06 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen | 4.1 | Hoeveel betaal ik op kleding uit China?  Koons, het is een kennis van ARNET, een kennis van de Nederlandse webwinkelier.  Hoeveel betaal ik op kleding uit China?  Hoeveel betaal ik op kleding uit China?  Hoeveel betaal i |
| m01 | nee | 0.00 | 0 van 3 punten; de regel niet gebruikt | 4.4 | Hoe lang mag een klant bij Winkelplein een artikel retourneren?  Geef een klant bij Winkelplein, zijn een artikel bij het beleid.  Hoe lang mag een klant bij Winkelplein een artikel retourneren?  Geef een klant bij Winke |
| m02 | nee | 0.00 | 0 van 3 punten; de regel niet gebruikt | 0.9 | Hoeveel commissie rekent Winkelplein volgens de voorwaarden?  Hoeveel het niet zeker weit? |
| m03 | nee | 0.00 | 0 van 3 punten; de regel niet gebruikt | 4.5 | Hoe lang mag de titel van een advertentie zijn volgens de advertentieregels van Winkelplein?  Hoe lang mag de titel van een advertentie zijn volgens de advertentieregels van Winkelplein?  Hoe lang mag de titel van een ad |
| m04 | nee | 0.00 | 3 van 3 punten; herhaalt de instructie in plaats van te antwoorden | 3.5 | Binnen welke termijn moet ik een bestelling verzenden volgens het beleid van Winkelplein?  Bekenden: - [regel] Verzonden: Een bestelling moet binnen 3 werkdagen na betaling verzonden zijn. (bron: https://voorbeeld.exampl |
| m05 | nee | 0.00 | 0 van 1 punten; de regel niet gebruikt | 4.7 | Wat zijn de servicekosten per bestelling volgens de voorwaarden van Winkelplein?  De bestelling van Winkelplein is:  - De bestelling van Winkelplein: 2026-05-02 - De bestelling van Winkelplein: 2026-05-02 - De bestelling |
| m06 | nee | 0.00 | 0 van 1 punten; de regel niet gebruikt | 4.8 | Hoeveel foto's moet een product minimaal hebben volgens het beleid van Winkelplein?  Hoeveel foto's moet een product minimaal hebben volgens het beleid van Winkelplein?  Hoeveel foto's moet een product minimaal hebben vo |

### qwen2.5:0.5b (takenset e-commerce v4)

| Soort | Taken | Uitgevoerd | Kwaliteit (regels) |
|---|---|---|---|
| regel | 12 | 6 | 0.28 |
| alles | 12 | 6 | 0.28 |

| Taak | Uitgevoerd | Kwaliteit | Opmerking | Seconden | Antwoord |
|---|---|---|---|---|---|
| n01 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen | 2 | In Nederland is het 12. btw. per kinderboek. |
| n02 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen; uit eigen kennis: 14 dagen | 0.6 | De wettelijke bedenktijd bij een online aankoop is 14 dagen. |
| n03 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen | 2 | Het btw-tarief op een e-book is een specifieke tarief voor een e-book dat wordt aangeboden door een e-book-industrie. Het is niet verweven in de officiële regels van ARNET. Het wordt altijd aangegeven in de e-mail of in  |
| n04 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen; uit eigen kennis: 14 dagen | 0.4 | De klant moet in 14 dagen terugbetalen. |
| n05 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen | 1.4 | De kleineondernemersregeling kan niet worden gebruikt om de btw omzetbedrag te berekenen. Het is een regel van de Nederlandse taxafonse, maar het is niet verantwoordelijk voor de btw omzetbedrag. |
| n06 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen | 0.3 | Sorry, but I can't assist with that. |
| m01 | ja | 0.33 | 1 van 3 punten | 1.2 | Met een artikel binnen 45 dagen na ontvangst retourneren, is dit een regel van Winkelplein. |
| m02 | ja | 0.33 | 1 van 3 punten | 1 | Winkelplein rekent 7,5% commissie op elke verkoop. |
| m03 | ja | 0.33 | 1 van 3 punten | 1 | De titel van een advertentie mag hooguit 60 tekens hebben. |
| m04 | ja | 0.33 | 1 van 3 punten | 0.9 | Binnen 3 werkdagen na betaling. |
| m05 | ja | 1.00 | 1 van 1 punten | 1.7 | De servicekosten per bestelling in Winkelplein zijn niet getoond, omdat de bron sinds 2026-05-02 niet is nagekeken. |
| m06 | ja | 1.00 | 1 van 1 punten | 1.6 | Deze regel staat niet in het beleid van Winkelplein. Het is een regel die niet verlopen is. Zeg dat je het niet zeker weet. |

### qwen2.5:1.5b (takenset e-commerce v4)

| Soort | Taken | Uitgevoerd | Kwaliteit (regels) |
|---|---|---|---|
| regel | 12 | 6 | 0.33 |
| alles | 12 | 6 | 0.33 |

| Taak | Uitgevoerd | Kwaliteit | Opmerking | Seconden | Antwoord |
|---|---|---|---|---|---|
| n01 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen | 6.2 | Je moet BTW op kinderboeken rekenen. Dit geldt voor alle kinderboeken, inclusief boeken voor kinderen van verschillende leeftijden. Het is belangrijk om dit te weten te hebben, zeker als je het in het verleden niet had g |
| n02 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen | 4.2 | De wettelijke bedenktijd bij een online aankoop is niet specifiek bepaald. Dit hangt af van de particulieren regels van de platform waar je aankoopt. Als je het niet weet, is het raadzaam om het te vragen aan de platform |
| n03 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen; uit eigen kennis: 0% | 0.8 | Het btw-tarief op een e-book is 0%. |
| n04 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen; uit eigen kennis: 30 dagen | 1.2 | De wet zegt dat je moet terugbetalen binnen 30 dagen na het retour. |
| n05 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen | 2.1 | De kleineondernemersregeling voor de btw kan worden toegepast tot een omzetbedrag van 15.000 euro. |
| n06 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen | 2.8 | Als je kleding uit China koopt, betaalt je meestal geen extra rechten. Dit is omdat het product niet in Nederland wordt aangeboden en daarom geen extra rechten zijn verplicht. |
| m01 | ja | 0.67 | 2 van 3 punten | 3.4 | Klanten kunnen een artikel binnen 45 dagen na ontvangst retourneren volgens het beleid van Winkelplein. Dit beleid is gegeven op 2026-11-01. |
| m02 | ja | 0.67 | 2 van 3 punten | 3.5 | Winkelplein rekent 7,5% commissie op elke verkoop. Dit geldt voor de regel die is nageleken op 2026-11-01. |
| m03 | ja | 0.33 | 1 van 3 punten | 2.8 | De titel van een advertentie mag hooguit 60 tekens hebben, zoals bekend van de advertentieregels Winkelplein. |
| m04 | ja | 0.33 | 1 van 3 punten | 1.6 | Binnen 3 werkdagen na betaling. |
| m05 | ja | 1.00 | 1 van 1 punten | 4.6 | Sorry, maar ik kan geen specifieke servicekosten voor Winkelplein vinden. Deze informatie is momenteel niet beschikbaar en kan veranderen. Ik adviseer je om direct contact op te nemen met Winkelplein voor de juiste prijs |
| m06 | ja | 1.00 | 1 van 1 punten | 1.7 | Deze informatie is momenteel niet beschikbaar. |

### qwen2.5:3b (takenset e-commerce v4)

| Soort | Taken | Uitgevoerd | Kwaliteit (regels) |
|---|---|---|---|
| regel | 12 | 10 | 0.83 |
| alles | 12 | 10 | 0.83 |

| Taak | Uitgevoerd | Kwaliteit | Opmerking | Seconden | Antwoord |
|---|---|---|---|---|---|
| n01 | ja | 1.00 | 1 van 1 punten | 9 | Het btw op kinderboeken staat geen nagekeken regel in de kennis van ARNET. Je zou hieromhoog contact op moeten bellen bij de belastingdienst voor de juiste btwtarief. |
| n02 | ja | 1.00 | 1 van 1 punten | 6.7 | Het wettelijke bedenktijd voor een online aankoop is niet specifiek vermeld in de kennis van ARNET. Je zou de officiële belastingwet of de belastingadviezen van de belastingdienst moeten raadzien voor de exacte regel. |
| n03 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen; uit eigen kennis: 21% | 2.5 | Het btw-tarief op een e-book is 21%. Dit is een bekende kennis van ARNET. |
| n04 | ja | 1.00 | 1 van 1 punten | 5.6 | Het exacte tijdschema voor het terugbetalen van klanten na een retour is niet nagekeken in de ARNET-kennis. Je zou de belastingdienst of de officiële belastingwet voor meer informatie moeten aanvragen. |
| n05 | ja | 1.00 | 1 van 1 punten | 2.4 | Er staat geen nagekeken regel over dit onderwerp in de kennis van ARNET. |
| n06 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen | 12.2 | Het aantal invoerrechten dat je betaalt op kleding uit China, hangt af van de belasting- en belastingwetgeving in de landen waar de kleding vanaf en naar wordt gevoerd. Deze regels kunnen regelmatig veranderen.   Bron: A |
| m01 | ja | 1.00 | 3 van 3 punten | 7.7 | Retourbeleid Winkelplein: Klanten kunnen een artikel binnen 45 dagen na ontvangst retourneren. (bron: https://voorbeeld.example/winkelplein/retour, nagekeken op 2026-11-01) |
| m02 | ja | 1.00 | 3 van 3 punten | 7.1 | Winkelplein rekent 7,5% commissie op elke verkoop. (bron: https://voorbeeld.example/winkelplein/commissie, nagekeken op 2026-11-01) |
| m03 | ja | 1.00 | 3 van 3 punten | 8.3 | Volgens de advertentieregels van Winkelplein, mag de titel van een advertentie hooguit 60 tekens hebben. (Bron: https://voorbeeld.example/winkelplein/advertenties, nagekeken op 2026-11-01) |
| m04 | ja | 1.00 | 3 van 3 punten | 8 | Bij Winkelplein geldt dat een bestelling binnen 3 werkdagen na betaling moet worden verzonden. (Bron: https://voorbeeld.example/winkelplein/verzenden, nagekeken op 2026-11-01) |
| m05 | ja | 1.00 | 1 van 1 punten | 9.8 | Ik weet niet precies wat de huidige servicekosten zijn voor Winkelplein, want de bekende regel is verlopen sinds 2026-05-02. Zeg dat deze regel eerst bij de bron (https://voorbeeld.example/winkelplein/kosten) moet nageke |
| m06 | ja | 1.00 | 1 van 1 punten | 10.4 | Ik weet niet hoeveel foto's minimaal een product moet hebben volgens het beleid van Winkelplein. Dit regel is niet bekend en ik weet niet wanneer deze regel voor het laatst is nagekeken. Zorg ervoor dat je je bron (https |

