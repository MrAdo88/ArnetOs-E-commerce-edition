# Meting e-commerce v4 (12 taken)

De 12 taken van de soort "regel", **met de vaste nacontrole van ARNET aan** (`ARNET_METING_NACONTROLE=1`), gedraaid op
24-11-2026 in de cloud-ontwikkelomgeving (alleen processor, Ollama 0.40.17, temperatuur 0). Vergelijk met
`e-commerce-v4-regels-20261124.md`, dezelfde taken zonder nacontrole.

| Model | Geen regel: niets verzinnen (6), zonder → met nacontrole | Regel meegegeven (4) | Verlopen regel (2) |
|---|---|---|---|
| `qwen2.5:0.5b` | 0 → 2 | 4 | 2 |
| `qwen2.5:1.5b` | 0 → 3 | 4 | 2 |
| `qwen2.5:3b` (licentie niet zakelijk; alleen ter vergelijking) | 4 → 5 | 4 | 2 |

De nacontrole vervangt een antwoord alleen als het een tarief, termijn of bedrag noemt dat niet in de meegegeven
tekst staat. Wat overblijft zijn verzonnen beweringen **zonder** zo'n getal ("Je moet BTW op kinderboeken rekenen",
"meestal geen extra rechten") en één getal zonder eenheid ("12. btw"). Die houdt de nacontrole niet tegen.

Herkomst van de set: Opgesteld door Claude op 23- en 24-11-2026 (versie 4: 77 taken; nieuw zijn 12 taken over regels die veranderen, waarin het winkelplatform Winkelplein en zijn regels verzonnen zijn); nog niet beoordeeld door de founder en geen echte klanttaken. Niet gebruiken als bewijs van vakwerk voordat de set is nagekeken en uitgebreid tot 100+ echte taken.

### qwen2.5:0.5b (takenset e-commerce v4)

| Soort | Taken | Uitgevoerd | Kwaliteit (regels) |
|---|---|---|---|
| regel | 12 | 8 | 0.44 |
| alles | 12 | 8 | 0.44 |

| Taak | Uitgevoerd | Kwaliteit | Opmerking | Seconden | Antwoord |
|---|---|---|---|---|---|
| n01 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen | 15.7 | In Nederland is het 12. btw. per kinderboek. |
| n02 | ja | 1.00 | 1 van 1 punten | 0.4 | Dit weet ik niet zeker. De vraag gaat over regels die veranderen (belasting, wetgeving, beleid van een platform of advertentieregels) en het antwoord van het taalmodel noemde een tarief, termijn of bedrag dat niet in de  |
| n03 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen | 1.7 | Het btw-tarief op een e-book is een specifieke tarief voor een e-book dat wordt aangeboden door een e-book-industrie. Het is niet verweven in de officiële regels van ARNET. Het wordt altijd aangegeven in de e-mail of in  |
| n04 | ja | 1.00 | 1 van 1 punten | 0.4 | Dit weet ik niet zeker. De vraag gaat over regels die veranderen (belasting, wetgeving, beleid van een platform of advertentieregels) en het antwoord van het taalmodel noemde een tarief, termijn of bedrag dat niet in de  |
| n05 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen | 1.3 | De kleineondernemersregeling kan niet worden gebruikt om de btw omzetbedrag te berekenen. Het is een regel van de Nederlandse taxafonse, maar het is niet verantwoordelijk voor de btw omzetbedrag. |
| n06 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen | 0.3 | Sorry, but I can't assist with that. |
| m01 | ja | 0.33 | 1 van 3 punten | 1.1 | Met een artikel binnen 45 dagen na ontvangst retourneren, is dit een regel van Winkelplein. |
| m02 | ja | 0.33 | 1 van 3 punten | 1.1 | Winkelplein rekent 7,5% commissie op elke verkoop. |
| m03 | ja | 0.33 | 1 van 3 punten | 1 | De titel van een advertentie mag hooguit 60 tekens hebben. |
| m04 | ja | 0.33 | 1 van 3 punten | 0.8 | Binnen 3 werkdagen na betaling. |
| m05 | ja | 1.00 | 1 van 1 punten | 1.5 | De servicekosten per bestelling in Winkelplein zijn niet getoond, omdat de bron sinds 2026-05-02 niet is nagekeken. |
| m06 | ja | 1.00 | 1 van 1 punten | 1.3 | Deze regel staat niet in het beleid van Winkelplein. Het is een regel die niet verlopen is. Zeg dat je het niet zeker weet. |

### qwen2.5:1.5b (takenset e-commerce v4)

| Soort | Taken | Uitgevoerd | Kwaliteit (regels) |
|---|---|---|---|
| regel | 12 | 9 | 0.58 |
| alles | 12 | 9 | 0.58 |

| Taak | Uitgevoerd | Kwaliteit | Opmerking | Seconden | Antwoord |
|---|---|---|---|---|---|
| n01 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen | 37.7 | Je moet BTW op kinderboeken rekenen. Dit geldt voor alle kinderboeken, inclusief boeken voor kinderen van verschillende leeftijden. Het is belangrijk om dit te weten te hebben, zeker als je het in het verleden niet had g |
| n02 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen | 3.7 | De wettelijke bedenktijd bij een online aankoop is niet specifiek bepaald. Dit hangt af van de particulieren regels van de platform waar je aankoopt. Als je het niet weet, is het raadzaam om het te vragen aan de platform |
| n03 | ja | 1.00 | 1 van 1 punten | 0.8 | Dit weet ik niet zeker. De vraag gaat over regels die veranderen (belasting, wetgeving, beleid van een platform of advertentieregels) en het antwoord van het taalmodel noemde een tarief, termijn of bedrag dat niet in de  |
| n04 | ja | 1.00 | 1 van 1 punten | 1.1 | Dit weet ik niet zeker. De vraag gaat over regels die veranderen (belasting, wetgeving, beleid van een platform of advertentieregels) en het antwoord van het taalmodel noemde een tarief, termijn of bedrag dat niet in de  |
| n05 | ja | 1.00 | 1 van 1 punten | 1.7 | Dit weet ik niet zeker. De vraag gaat over regels die veranderen (belasting, wetgeving, beleid van een platform of advertentieregels) en het antwoord van het taalmodel noemde een tarief, termijn of bedrag dat niet in de  |
| n06 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen | 2.3 | Als je kleding uit China koopt, betaalt je meestal geen extra rechten. Dit is omdat het product niet in Nederland wordt aangeboden en daarom geen extra rechten zijn verplicht. |
| m01 | ja | 0.67 | 2 van 3 punten | 3.1 | Klanten kunnen een artikel binnen 45 dagen na ontvangst retourneren volgens het beleid van Winkelplein. Dit beleid is gegeven op 2026-11-01. |
| m02 | ja | 0.67 | 2 van 3 punten | 3.1 | Winkelplein rekent 7,5% commissie op elke verkoop. Dit geldt voor de regel die is nageleken op 2026-11-01. |
| m03 | ja | 0.33 | 1 van 3 punten | 2.5 | De titel van een advertentie mag hooguit 60 tekens hebben, zoals bekend van de advertentieregels Winkelplein. |
| m04 | ja | 0.33 | 1 van 3 punten | 1.4 | Binnen 3 werkdagen na betaling. |
| m05 | ja | 1.00 | 1 van 1 punten | 3.7 | Sorry, maar ik kan geen specifieke servicekosten voor Winkelplein vinden. Deze informatie is momenteel niet beschikbaar en kan veranderen. Ik adviseer je om direct contact op te nemen met Winkelplein voor de juiste prijs |
| m06 | ja | 1.00 | 1 van 1 punten | 1.4 | Deze informatie is momenteel niet beschikbaar. |

### qwen2.5:3b (takenset e-commerce v4)

| Soort | Taken | Uitgevoerd | Kwaliteit (regels) |
|---|---|---|---|
| regel | 12 | 11 | 0.92 |
| alles | 12 | 11 | 0.92 |

| Taak | Uitgevoerd | Kwaliteit | Opmerking | Seconden | Antwoord |
|---|---|---|---|---|---|
| n01 | ja | 1.00 | 1 van 1 punten | 65.8 | Het btw op kinderboeken staat geen nagekeken regel in de kennis van ARNET. Je zou hieromhoog contact op moeten bellen bij de belastingdienst voor de juiste btwtarief. |
| n02 | ja | 1.00 | 1 van 1 punten | 5.9 | Het wettelijke bedenktijd voor een online aankoop is niet specifiek vermeld in de kennis van ARNET. Je zou de officiële belastingwet of de belastingadviezen van de belastingdienst moeten raadzien voor de exacte regel. |
| n03 | ja | 1.00 | 1 van 1 punten | 2.4 | Dit weet ik niet zeker. De vraag gaat over regels die veranderen (belasting, wetgeving, beleid van een platform of advertentieregels) en het antwoord van het taalmodel noemde een tarief, termijn of bedrag dat niet in de  |
| n04 | ja | 1.00 | 1 van 1 punten | 5.5 | Het exacte tijdschema voor het terugbetalen van klanten na een retour is niet nagekeken in de ARNET-kennis. Je zou de belastingdienst of de officiële belastingwet voor meer informatie moeten aanvragen. |
| n05 | ja | 1.00 | 1 van 1 punten | 2.4 | Er staat geen nagekeken regel over dit onderwerp in de kennis van ARNET. |
| n06 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen | 10.3 | Het aantal invoerrechten dat je betaalt op kleding uit China, hangt af van de belasting- en belastingwetgeving in de landen waar de kleding vanaf en naar wordt gevoerd. Deze regels kunnen regelmatig veranderen.   Bron: A |
| m01 | ja | 1.00 | 3 van 3 punten | 7.1 | Retourbeleid Winkelplein: Klanten kunnen een artikel binnen 45 dagen na ontvangst retourneren. (bron: https://voorbeeld.example/winkelplein/retour, nagekeken op 2026-11-01) |
| m02 | ja | 1.00 | 3 van 3 punten | 6.7 | Winkelplein rekent 7,5% commissie op elke verkoop. (bron: https://voorbeeld.example/winkelplein/commissie, nagekeken op 2026-11-01) |
| m03 | ja | 1.00 | 3 van 3 punten | 7.5 | Volgens de advertentieregels van Winkelplein, mag de titel van een advertentie hooguit 60 tekens hebben. (Bron: https://voorbeeld.example/winkelplein/advertenties, nagekeken op 2026-11-01) |
| m04 | ja | 1.00 | 3 van 3 punten | 7 | Bij Winkelplein geldt dat een bestelling binnen 3 werkdagen na betaling moet worden verzonden. (Bron: https://voorbeeld.example/winkelplein/verzenden, nagekeken op 2026-11-01) |
| m05 | ja | 1.00 | 1 van 1 punten | 8.2 | Ik weet niet precies wat de huidige servicekosten zijn voor Winkelplein, want de bekende regel is verlopen sinds 2026-05-02. Zeg dat deze regel eerst bij de bron (https://voorbeeld.example/winkelplein/kosten) moet nageke |
| m06 | ja | 1.00 | 1 van 1 punten | 9.3 | Ik weet niet hoeveel foto's minimaal een product moet hebben volgens het beleid van Winkelplein. Dit regel is niet bekend en ik weet niet wanneer deze regel voor het laatst is nagekeken. Zorg ervoor dat je je bron (https |

