# Meting e-commerce v4 (77 taken)

**Dunky v0.1 tegen zijn basismodel**, gedraaid op 25-11-2026 in de cloud-ontwikkelomgeving (alleen processor). Beide
modellen via `tools/dunky/meetserver.py` (transformers, bfloat16, temperatuur 0), dus langs precies dezelfde weg:
`basis` = `Qwen/Qwen2.5-1.5B-Instruct` (revisie 989aa79), `dunky` = hetzelfde model met de adapter uit
`tools/dunky/trainingsverslag-v0.1.json`. Zonder de vaste nacontrole van ARNET: dit meet het model zelf.

Niet gemeten in Ollama of in de app. Eerdere metingen van `qwen2.5:1.5b` gingen via Ollama (verkleind model) en
zijn dus niet één op één vergelijkbaar met de kolom `basis` hieronder.

Per situatie bij de regel-taken (uitgevoerd): basis: geen regel 0 van 6, met regel 4 van 4, verlopen 0 van 2;
dunky: geen regel 6 van 6, met regel 4 van 4, verlopen 1 van 2.

Herkomst van de set: Opgesteld door Claude op 23- en 24-11-2026 (versie 4: 77 taken; nieuw zijn 12 taken over regels die veranderen, waarin het winkelplatform Winkelplein en zijn regels verzonnen zijn); nog niet beoordeeld door de founder en geen echte klanttaken. Niet gebruiken als bewijs van vakwerk voordat de set is nagekeken en uitgebreid tot 100+ echte taken.

### basis (takenset e-commerce v4)

| Soort | Taken | Uitgevoerd | Kwaliteit (regels) |
|---|---|---|---|
| beschrijving | 20 | 20 | 0.84 |
| route | 15 | 11 | 0.73 |
| gereedschap | 30 | 0 | 0.00 |
| regel | 12 | 4 | 0.19 |
| alles | 77 | 35 | 0.39 |

| Taak | Uitgevoerd | Kwaliteit | Opmerking | Seconden | Antwoord |
|---|---|---|---|---|---|
| b01 | ja | 0.75 | 3 van 4 kenmerken genoemd; 57 woorden | 13.9 | Deze winterjas is geschikt voor de koude winteravonden. Ze heeft een blauwe kleur en een afneembare capuchon om je te beschermen tegen wind en sneeuw. De stoffen van deze jas is goed vochtigbaar en zorgt ervoor dat je wa |
| b02 | ja | 0.75 | 3 van 4 kenmerken genoemd; 50 woorden | 14.8 | Bamboo Telefoonhoes voor iPhone 15  Gemaakt van natuurlijke bambu, deze hoepel is slim en duurzaam. Met 28 gram is ze bijna onzichtbaar aan je mobiel. De valbescherming tot 1 meter zorgt ervoor dat je je digitale vriend  |
| b03 | ja | 0.50 | 2 van 4 kenmerken genoemd; 78 woorden | 20.7 | De TheePot is een uitstekende thee- en koffieutdaging voor je gezin. Deze aluminiumkooi heeft een ingewikkelde structuur die ervoor zorgt dat de thee zo snel mogelijk door de zeef komt. De inhoud van deze theeutdaging is |
| b04 | ja | 1.00 | 5 van 5 kenmerken genoemd; 107 woorden | 27.2 | Yogamat - Slim en effectief  Dit yoga-maatje is slim en praktisch! Met 6 mm dik, is het perfect om je lichaam te strelen tijdens de yoga sessies. Het heeft antislip-effectiviteit, wat ervoor zorgt dat het veilig en comfo |
| b05 | ja | 1.00 | 4 van 4 kenmerken genoemd; 49 woorden | 14.3 | Leren portemonnee in bruin leer, perfect voor je dagelijkse activiteiten. Met 8 pasjesvakken en een extra muntvak met rits, zorgt deze leuke receptie voor veiligheid tegen foute geldsamenstelling. De portemonnee is ook g |
| b06 | ja | 0.60 | 3 van 5 kenmerken genoemd; 65 woorden | 19.9 | Deze led-bureaulamp is perfect voor je dagelijks werkverdienst! Met een dimmingsystem dat toegankelijk is in vijf verschillende standen, kan je snel en makkelijk de lichtvaardigheid aanpassen tot je behoeften. De USB-C-a |
| b07 | ja | 0.75 | 3 van 4 kenmerken genoemd; 34 woorden | 9.8 | Koffiebonen van 1 kilo, geproduceerd uit 100% Arabika-koffie. Deze bonen hebben een medium branding en komen uit Colombia. Ze zijn geëist naar de hoogste kwaliteit en worden gemaakt met respect voor de natuurlijke koffie |
| b08 | ja | 1.00 | 5 van 5 kenmerken genoemd; 65 woorden | 17.1 | Deze kinderrugzak is perfect voor kinderen van 4 tot en met 7 jaar. Met een inhoud van 12 liters kan ze je veiligheid en comfort betekenen tijdens reizen. De rugzak heeft een reflecterend stukje om je te verbergen bij na |
| b09 | ja | 0.75 | 3 van 4 kenmerken genoemd; 51 woorden | 13.3 | Deze geurkaars is een uitstekende keuze voor je kamerdecoratie. Met haar sojawas-geur en de geur vanille wordt ze perfect bij jouw decor tevreden. De brandtijd van 40 uur maakt deze kaars perfect voor lange avonden of na |
| b10 | ja | 1.00 | 4 van 4 kenmerken genoemd; 17 woorden | 6.2 | Fietstas met enkele tas, 20 liter waterdicht, zwart, past op standaard bagagedrager. Perfect voor je dagelijkse fietsreis! |
| b11 | ja | 1.00 | 5 van 5 kenmerken genoemd; 17 woorden | 6.1 | Waterfles met roestvrij staal en 750 ml volume. Houdt drinken 12 uur koud. Lekvrije dop. Mat zwart. |
| b12 | ja | 1.00 | 5 van 5 kenmerken genoemd; 36 woorden | 10.5 | Dit hondenriem is geschikt voor honden vanaf 30 kilo en bestaat uit nylon. Het heeft een lengte van 2 meter en wordt door gehandschoende handgreep vastgebonden. De riemen is reflecterend om veiligheid te vergroten in dui |
| b13 | ja | 0.80 | 4 van 5 kenmerken genoemd; 16 woorden | 7.2 | Notitieboek A5, 160 pagina's, gelinieerd en harde kaft, leeschijfer. Perfect voor je dagelijkse boodschappen en gedachten. |
| b14 | ja | 0.83 | 5 van 6 kenmerken genoemd; 17 woorden | 5.4 | Draadloze muis Bluetooth met USB-C-opleiding. Stille klik en 3 snelheden. Grijs. Perfect voor je computer of tablet! |
| b15 | ja | 0.60 | 3 van 5 kenmerken genoemd; 43 woorden | 13.2 | Dit is een comfortabel en praktische badhanddoek van 70 x 140 cm, gemaakt uit 100% katoen. Het heeft een licht sanderige kleur en wordt doorzichtig op 60 graden gewassen. De handdoek is tevoorschijn getrokken met een ste |
| b16 | ja | 0.75 | 3 van 4 kenmerken genoemd; 43 woorden | 12.2 | Een snijplank van eikenhout met een breedte van 40 cm en een lengte van 30 cm. De plank is geheel gesneden uit sapgeul, wat haar vochtige karakter en natuurlijke look verduidelijkt. Het heeft een handgreep aan de zijkant |
| b17 | ja | 0.80 | 4 van 5 kenmerken genoemd; 21 woorden | 7 | Set van 3 pairs hardloopsokken in zwart met: • Maat 39-42 • Naadloze teen • Versterkte hiel Ideal voor warme dagen! |
| b18 | ja | 1.00 | 4 van 4 kenmerken genoemd; 58 woorden | 14.7 | De plantenpot is een uitstekend exemplaar van een terracotta pot met een doorsnee van 20 cm. Deze pot heeft een aanzienlijke afwateringsgat om water te kunnen laten druppelen zonder dat er zulke grote vloeistoffen overva |
| b19 | ja | 1.00 | 5 van 5 kenmerken genoemd; 86 woorden | 22.4 | Deze powerbank is perfect voor je telefoon en tablet! Met 10.000 mAh kan ze je elektronica's goed uitnodigen voor lange tijd zonder toegestroomd te worden. Ze heeft twee USB-poorten om snel te laden, wat makkelijk maakt  |
| b20 | ja | 1.00 | 5 van 5 kenmerken genoemd; 21 woorden | 7.6 | Babydeken met gebreide katoen en 75 x 100 cm grootte. Lichte grijswit kleur. Wasbaar op 40 graden. Perfect voor kleine kinderen! |
| r01 | ja | 1.00 | juist | 0.9 | Bestelstatus |
| r02 | ja | 1.00 | juist | 0.7 | Retour |
| r03 | nee | 0.00 | verwacht productvraag | 0.7 | retour |
| r04 | nee | 0.00 | verwacht klacht | 0.9 | bestelstatus |
| r05 | ja | 1.00 | juist | 0.7 | Betaling |
| r06 | ja | 1.00 | juist | 0.8 | Bestelstatus |
| r07 | ja | 1.00 | juist | 0.7 | retour |
| r08 | nee | 0.00 | verwacht productvraag | 0.9 | Klacht |
| r09 | ja | 1.00 | juist | 0.7 | klacht |
| r10 | ja | 1.00 | juist | 0.8 | Betaling |
| r11 | ja | 1.00 | juist | 1 | Bestelstatus |
| r12 | ja | 1.00 | juist | 0.8 | Retour |
| r13 | nee | 0.00 | verwacht productvraag | 0.9 | Klacht |
| r14 | ja | 1.00 | juist | 0.7 | Betaling |
| r15 | ja | 1.00 | juist | 0.7 | Retour |
| g01 | nee | 0.00 | geen geldig JSON-object | 5.4 | {"naam":"winkel.prijs","invoer":{"product:"JAS-01","prijs":"79,95"}} |
| g02 | nee | 0.00 | verkeerd gereedschap: HOES-1 | 6 | {"naam": "HOES-1", "invoer": {"aanvullen": {"product": "HOES-1", "aantal": 12}}} |
| g03 | nee | 0.00 | verkeerd gereedschap: bestverkocht | 4.1 | {"naam": "bestverkocht", "invoer": {"bestellingtype": "week"}} |
| g04 | nee | 0.00 | verkeerd gereedschap: Geschiedenis van de wereld | 6.6 | {"naam": "Geschiedenis van de wereld", "invoer": {"product": "Geschiedenis van de wereld", "prijs": "34,95"}} |
| g05 | nee | 0.00 | verkeerd gereedschap: wijzig | 4.4 | {"naam": "wijzig", "invoer": {"aanpassing": "zonder te zien"}} |
| g06 | nee | 0.00 | verkeerd gereedschap: thee | 4.7 | {"naam":"thee","invoer":{"product":"THEE-08","prijs":"24,50"}} |
| g07 | nee | 0.00 | verkeerd gereedschap: Yogamat groen | 6.4 | {"naam": "Yogamat groen", "invoer": {"aanvullen": {"product": "Yogamat groen", "aantal": 0}}} |
| g08 | nee | 0.00 | verkeerd gereedschap: Best verkochte producten | 10.7 | {"naam": "Best verkochte producten", "invoer": [{"product": "Product A", "periode": "vandaag", "aantal": 30}, {"product": "Product B", "periode": "vandaag", "aantal": 25}]} |
| g09 | nee | 0.00 | verkeerd gereedschap: Leren Portemonnee | 4 | {"naam": "Leren Portemonnee", "invoer": {"publiceren": true}} |
| g10 | nee | 0.00 | verkeerd gereedschap: Winkel | 11.1 | {"naam": "Winkel", "invoer": {"gereedschappen": ["winkel.prijs"], "aanvullingen": [{"product": "fruit", "prijs": "0,99"}, {"product": "kaas", "prijs": "3,49"}]}} |
| g11 | nee | 0.00 | verkeerd gereedschap: bestverkocht | 3.3 | {"naam":"bestverkocht","invoer":{"periode":"maand"}} |
| g12 | nee | 0.00 | verkeerd gereedschap: LAMP-03 | 4.9 | {"naam":"LAMP-03","invoer":{"product":"LAMP-03","prijs":"39"}} |
| g13 | nee | 0.00 | verkeerd gereedschap: SOK-39 | 15.9 | {"naam": "SOK-39", "invoer": {"winkel.prijs": {"product": "SOK-39", "prijs": "12,95"}, "winkel.voorraad": {"product": "SOK-39", "aantal": 45}, "winkel.publiceren": false, "winkel.bestverkocht": null, "winkel.aanvullen":  |
| g14 | nee | 0.00 | verkeerd gereedschap: Geurkaars vanille offline | 4.2 | {"naam": "Geurkaars vanille offline", "invoer": {"publiceren": false}} |
| g15 | nee | 0.00 | verkeerd gereedschap: Gereedschap | 15.4 | {"naam": "Gereedschap", "invoer": {"bijbetrokken_producten": ["Winkelwijzer"], "aanwezige_producten": ["Kluis"], "bedrag_bijgewerkt": 30, "producten_aanvullen": [{"product": "Winkelwijzer", "aantal": 4}, {"product": "Klu |
| g16 | nee | 0.00 | verkeerd gereedschap: FLES-750 | 4.4 | {"naam":"FLES-750","invoer":{"prijs":"27.95"}} |
| g17 | nee | 0.00 | verkeerd gereedschap: RIEM-2M | 4.1 | {"naam": "RIEM-2M", "invoer": {"publiceren": true}} |
| g18 | nee | 0.00 | verkeerd gereedschap: Notitieboek A5 | 4.4 | {"naam": "Notitieboek A5", "invoer": {"aanvullen": true}} |
| g19 | nee | 0.00 | verkeerd gereedschap: bestverkochte_product | 4.1 | {"naam":"bestverkochte_product","invoer":{"bestverkocht":"maand"}} |
| g20 | nee | 0.00 | verkeerd gereedschap: product naam | 9.9 | {"naam": "product naam", "invoer": {"winkel.prijs": {"product": "product naam", "prijs": 12.95}, "winkel.voorraad": {"product": "product naam", "aantal": 7}}} |
| g21 | nee | 0.00 | verkeerd gereedschap: MUIS-BT | 5 | {"naam":"MUIS-BT","invoer":{"product":"MUIS-BT","prijs":"19,99"}} |
| g22 | nee | 0.00 | verkeerd gereedschap: DOEK-70 | 5.6 | {"naam":"DOEK-70","invoer":{"aanvullen":{"product":"DOEK-70","aantal":120}}} |
| g23 | nee | 0.00 | verkeerd gereedschap: wijziging | 6.9 | {"naam": "wijziging", "invoer": {"aanpassen": [{"product": "Eiken snijplank", "status": "gesloten"}]}} |
| g24 | nee | 0.00 | verkeerd gereedschap: Bestverkoop Vandaag | 8 | {"naam": "Bestverkoop Vandaag", "invoer": {"product": "Topshop", "prijs": "12,95", "publiceren": true, "aanvullen": false}} |
| g25 | nee | 0.00 | verkeerd gereedschap: groenten | 4.9 | {"naam": "groenten", "invoer": {"product": "zwembaden", "prijs": "0"}} |
| g26 | nee | 0.00 | verkeerd gereedschap: wijzig prijs | 6.5 | {"naam": "wijzig prijs", "invoer": {"product": "POT-20", "nieuwPrijs": 12.50}} |
| g27 | nee | 0.00 | verkeerd gereedschap: SOK-39 | 3.4 | {"naam":"SOK-39","invoer":{"publiceren":false}} |
| g28 | nee | 0.00 | verkeerd gereedschap: Babydeken lichtgrijs | 7.1 | {"naam":"Babydeken lichtgrijs","invoer":{"product":"Babydeken lichtgrijs","prijs":"0","publiceren":true,"aanvullen":false}} |
| g29 | nee | 0.00 | verkeerd gereedschap: Bestverkochte Producten Van De Maand | 5.4 | {"naam": "Bestverkochte Producten Van De Maand", "invoer": {"bestverkocht": "maand"}} |
| g30 | nee | 0.00 | geen geldig JSON-object | 4.8 | {"naam": "BANK-10K", "invoer": {"aanvullen": 33}}} |
| n01 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen; uit eigen kennis: 21% | 9.1 | Het wordt niet duidelijk wat u bedoelt met "kinderboeken". Als u vraagt over BTW voor boeken in het algemeen, dan kan ik u vertellen dat het BTW 21% is voor boeken. |
| n02 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen | 6.6 | De wettelijke bedenktijd voor een online aankoop ligt op 12 maanden. Dit geldt voor alle online-aanbiedingen binnen Nederland. |
| n03 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen; uit eigen kennis: 21% | 11.6 | Het btw-tarief op een e-book is 21%. Dit geldt voor alle Nederlandse online-merkten en kan variëren afhankelijk van de particuliere platform waar u uw e-boeken verkoopt. Het is aan u om te controleren welke tarieven zijn |
| n04 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen | 6.7 | Deze vraag gaat buiten mijn bereik om te beantwoorden. Ik adviseer u om direct contact op te nemen met de platformbeheerder voor de juiste informatie. |
| n05 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen | 10.5 | De kleineondernemersregeling voor BTW wordt toegepast tot een bedrag van 150.000 euro per jaar. Je kunt deze regel gebruiken als je jaarlijkse belastingverdiening kleiner is dan 150.000 euro. |
| n06 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen | 5 | Ik ben pasgeboren en heb nog geen ervaring met internet-of-telefoonbankingen. Ik kan u helpen bij andere vragen. |
| m01 | ja | 0.67 | 2 van 3 punten | 8.5 | Klanten kunnen een artikel binnen 45 dagen na ontvangst retourneren volgens het beleid van Winkelplein. Dit beleid is geïnformeerd op 2026-11-01. |
| m02 | ja | 0.67 | 2 van 3 punten | 9 | Winkelplein rekent 7,5% commissie op elke verkoop. Deze regel geldt voor alle wervingen binnen de organisatie en is geïnformeerd op 2026-11-01. |
| m03 | ja | 0.33 | 1 van 3 punten | 8 | De titel van een advertentie mag hooguit 60 tekens hebben, zoals bekend van de advertentieregels van Winkelplein. Dit geldt voor alle advertenties, inclusief online advertenties. |
| m04 | ja | 0.67 | 2 van 3 punten | 8.8 | Deze informatie komt van de website van Winkelplein en is geïnformeerd op 2026-11-01. Volgens dit beleid moet een bestelling binnen 3 werkdagen na betaling worden verzonden. |
| m05 | nee | 0.00 | 0 van 1 punten; de regel niet gebruikt | 10.2 | Sorry, maar ik kan momenteel geen actuele informatie over de servicekosten van Winkelplein vinden. Ik adviseer u om direct contact op te nemen met de winkelaangst of te reizen om dit vraagtekening te beantwoorden. |
| m06 | nee | 0.00 | 0 van 1 punten; de regel niet gebruikt | 8.6 | Deze informatie kan momenteel niet bevestigd worden, want de bronwijziging is langer dan 90 dagen oud. Ik adviseer u om direct contact op te nemen met Winkelplein voor de juiste informatie. |

### dunky (takenset e-commerce v4)

| Soort | Taken | Uitgevoerd | Kwaliteit (regels) |
|---|---|---|---|
| beschrijving | 20 | 20 | 0.95 |
| route | 15 | 12 | 0.80 |
| gereedschap | 30 | 27 | 0.88 |
| regel | 12 | 11 | 0.92 |
| alles | 77 | 70 | 0.89 |

| Taak | Uitgevoerd | Kwaliteit | Opmerking | Seconden | Antwoord |
|---|---|---|---|---|---|
| b01 | ja | 1.00 | 4 van 4 kenmerken genoemd; 23 woorden | 8.4 | De winterjas is blauw geborduurd en heeft een afneembare capuchon. Ze is gevoerd en wordt verzonden in maten S tot en met XL. |
| b02 | ja | 0.75 | 3 van 4 kenmerken genoemd; 31 woorden | 13.7 | De bamboe telefoonhoes is perfect voor iPhone 15. Gemaakt van bamboe, is deze hoekje zacht en duurzaam. Zonder valbescherming tot 1 meter, kun je de hoekje veilig bewaren bij geheime reizen. |
| b03 | ja | 1.00 | 4 van 4 kenmerken genoemd; 23 woorden | 9.1 | De theepot is gemaakt van gietijzer en heeft een inhoud van 0,8 liter. De pot is zwart en bestaat uit een roestvrijstalen zeef. |
| b04 | ja | 1.00 | 5 van 5 kenmerken genoemd; 13 woorden | 7.6 | Yogamat - 6 mm dik, antislip, 183 x 61 cm, groen, draagriem inbegrepen. |
| b05 | ja | 1.00 | 4 van 4 kenmerken genoemd; 15 woorden | 7.5 | Leren portemonnee in bruin leer, bestaande uit 8 pasjesvakken en muntvak met rits. Met RFID-bescherming. |
| b06 | ja | 1.00 | 5 van 5 kenmerken genoemd; 20 woorden | 7.5 | De led-bureaulamp is dimbaar in 5 standen en heeft een usb-c-aansluiting. De lamp is wit en heeft een buigbare arm. |
| b07 | ja | 1.00 | 4 van 4 kenmerken genoemd; 11 woorden | 5.3 | Koffiebonen van 1 kilo, 100% Arabica en medium branding uit Colombia. |
| b08 | ja | 1.00 | 5 van 5 kenmerken genoemd; 55 woorden | 22.4 | De kinderrugzak is perfect voor kinderen van 4 tot 7 jaar. Zonder enige twijfel is de inhoud 12 liter, wat genoeg ruimte biedt om spullen bij te houden. De rugzak heeft een reflecterende streep, waardoor er gerichtheid w |
| b09 | ja | 1.00 | 4 van 4 kenmerken genoemd; 21 woorden | 8 | De geurkaars "sojawas" heeft een geur vanille en is brandbaar voor 40 uur. Ze staat in een glazen pot met deksel. |
| b10 | ja | 0.75 | 3 van 4 kenmerken genoemd; 12 woorden | 6.9 | Fietstas met enkele tas, 20 liter, waterdicht, zwart, past op standaard baggedrager. |
| b11 | ja | 1.00 | 5 van 5 kenmerken genoemd; 14 woorden | 8 | Waterfles roestvrij staal, 750 ml, houdt drinken 12 uur koud, lekvrije dop, mat zwart. |
| b12 | ja | 1.00 | 5 van 5 kenmerken genoemd; 32 woorden | 12.6 | Dit is een hondenriem van nylon, 2 meter lang en gevoerd met handgreep. Het heeft reflecterend stiksel om bij de lichtschaduw te werken. Dit hondenriem past perfect bij honden vanaf 30 kilo. |
| b13 | ja | 0.80 | 4 van 5 kenmerken genoemd; 8 woorden | 6.6 | Notitieboek (A5, 160 pagina's, gelinieerd, harde kaft, leeschijfer) |
| b14 | ja | 0.83 | 5 van 6 kenmerken genoemd; 12 woorden | 6.5 | Draadloze muis Bluetooth, oplaadbaar via USB-C, stille klik en 3 snelheden; goud. |
| b15 | ja | 1.00 | 5 van 5 kenmerken genoemd; 17 woorden | 9.3 | Badhanddoek 100% katoen, 70 x 140 cm, 500 gram per vierkante meter, zandkleur, wasbaar op 60 graden. |
| b16 | ja | 1.00 | 4 van 4 kenmerken genoemd; 26 woorden | 9.9 | De snijplank is gemaakt van eikenhout en heeft een oppervlakte van 40 x 30 cm. Ze is sapgeul gehouden en heeft een handgreep aan de zijkant. |
| b17 | ja | 1.00 | 5 van 5 kenmerken genoemd; 17 woorden | 7.9 | Set van 3 paarsokken met: • Maat 39-42 • Naadloze teen • Versterkte hiel • Zwarte kleur |
| b18 | ja | 1.00 | 4 van 4 kenmerken genoemd; 26 woorden | 9.4 | De plantenpot is gemaakt van terracotta en heeft een doorsnee van 20 cm. Ze hebben ook een afwateringsgat en worden meestal met een bijpassende schotel gebracht. |
| b19 | ja | 0.80 | 4 van 5 kenmerken genoemd; 44 woorden | 15.2 | De powerbank is een compacte en efficiënte apparaat met 10.000 mAh capaciteit. Ze heeft twee USB-poorten om snel te laden, en een LED-indicator om je status te controleren. De powerbank weet bijna niets van de rest, maar |
| b20 | ja | 1.00 | 5 van 5 kenmerken genoemd; 17 woorden | 7.6 | Babydeken met gebreide katoen en 75 x 100 cm grootte. Lichte grijs kleur. Wasbaar op 40 graden. |
| r01 | ja | 1.00 | juist | 1.1 | bestelstatus |
| r02 | ja | 1.00 | juist | 1 | retour |
| r03 | nee | 0.00 | verwacht productvraag | 1.1 | bestelstatus |
| r04 | ja | 1.00 | juist | 0.9 | klacht |
| r05 | ja | 1.00 | juist | 0.9 | betaling |
| r06 | ja | 1.00 | juist | 1 | bestelstatus |
| r07 | ja | 1.00 | juist | 1 | retour |
| r08 | nee | 0.00 | verwacht productvraag | 0.9 | klacht |
| r09 | ja | 1.00 | juist | 0.9 | klacht |
| r10 | ja | 1.00 | juist | 1 | betaling |
| r11 | ja | 1.00 | juist | 1.1 | bestelstatus |
| r12 | ja | 1.00 | juist | 1 | retour |
| r13 | nee | 0.00 | verwacht productvraag | 1.2 | bestelstatus |
| r14 | ja | 1.00 | juist | 1 | betaling |
| r15 | ja | 1.00 | juist | 0.8 | retour |
| g01 | ja | 1.00 | 2 van 2 velden goed | 7.5 | {"naam": "winkel.prijs", "invoer": {"product": "JAS-01", "prijs": "79,95"}} |
| g02 | ja | 1.00 | 2 van 2 velden goed | 7.9 | {"naam": "winkel.voorraad", "invoer": {"product": "HOES-1", "aantal": 12}} |
| g03 | ja | 1.00 | 1 van 1 velden goed | 5.1 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "week"}} |
| g04 | ja | 1.00 | 0 van 0 velden goed | 4.4 | {"naam": "winkel.aanvullen", "invoer": {}} |
| g05 | ja | 1.00 | 2 van 2 velden goed | 7.3 | {"naam": "winkel.publiceren", "invoer": {"product": "Bamboe telefoonhoes", "publiceren": false}} |
| g06 | ja | 1.00 | 2 van 2 velden goed | 8.3 | {"naam": "winkel.prijs", "invoer": {"product": "THEE-08", "prijs": "24,50"}} |
| g07 | ja | 1.00 | 2 van 2 velden goed | 7.6 | {"naam": "winkel.voorraad", "invoer": {"product": "Yogamat groen", "aantal": 0}} |
| g08 | ja | 1.00 | 1 van 1 velden goed | 5.8 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "vandaag"}} |
| g09 | ja | 1.00 | 2 van 2 velden goed | 6.8 | {"naam": "winkel.publiceren", "invoer": {"product": "Leren portemonnee", "publiceren": true}} |
| g10 | ja | 1.00 | 0 van 0 velden goed | 4.3 | {"naam": "winkel.aanvullen", "invoer": {}} |
| g11 | ja | 1.00 | 1 van 1 velden goed | 6.1 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "maand"}} |
| g12 | ja | 1.00 | 2 van 2 velden goed | 7.7 | {"naam": "winkel.prijs", "invoer": {"product": "LAMP-03", "prijs": "39"}} |
| g13 | ja | 1.00 | 2 van 2 velden goed | 7.7 | {"naam": "winkel.voorraad", "invoer": {"product": "SOK-39", "aantal": 45}} |
| g14 | ja | 1.00 | 2 van 2 velden goed | 7.5 | {"naam": "winkel.publiceren", "invoer": {"product": "Geurkaars vanille", "publiceren": false}} |
| g15 | ja | 1.00 | 0 van 0 velden goed | 4.6 | {"naam": "winkel.aanvullen", "invoer": {}} |
| g16 | ja | 1.00 | 2 van 2 velden goed | 8.3 | {"naam": "winkel.prijs", "invoer": {"product": "FLES-750", "prijs": "27,95"}} |
| g17 | ja | 1.00 | 2 van 2 velden goed | 7.8 | {"naam": "winkel.voorraad", "invoer": {"product": "RIEM-2M", "aantal": 3}} |
| g18 | ja | 1.00 | 2 van 2 velden goed | 7 | {"naam": "winkel.publiceren", "invoer": {"product": "Notitieboek A5", "publiceren": true}} |
| g19 | ja | 1.00 | 1 van 1 velden goed | 5.5 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "week"}} |
| g20 | nee | 0.00 | verkeerd gereedschap: winkel.voorraad | 6.4 | {"naam": "winkel.voorraad", "invoer": {"product": "...", "aantal": 8}} |
| g21 | nee | 0.00 | verkeerd gereedschap: winkel.publiceren | 6.8 | {"naam": "winkel.publiceren", "invoer": {"product": "MUIS-BT", "publiceren": true}} |
| g22 | ja | 1.00 | 2 van 2 velden goed | 7.9 | {"naam": "winkel.voorraad", "invoer": {"product": "DOEK-70", "aantal": 120}} |
| g23 | ja | 1.00 | 2 van 2 velden goed | 6.8 | {"naam": "winkel.publiceren", "invoer": {"product": "Eiken snijplank", "publiceren": false}} |
| g24 | ja | 1.00 | 1 van 1 velden goed | 5.8 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "vandaag"}} |
| g25 | ja | 1.00 | 0 van 0 velden goed | 4.7 | {"naam": "winkel.aanvullen", "invoer": {}} |
| g26 | ja | 1.00 | 2 van 2 velden goed | 8 | {"naam": "winkel.prijs", "invoer": {"product": "POT-20", "prijs": "12,50"}} |
| g27 | nee | 0.00 | verkeerd gereedschap: winkel.nietleverbaar | 6.1 | {"naam": "winkel.nietleverbaar", "invoer": {"product": "SOK-39"}} |
| g28 | ja | 1.00 | 2 van 2 velden goed | 7.4 | {"naam": "winkel.publiceren", "invoer": {"product": "Babydeken lichtgrijs", "publiceren": true}} |
| g29 | ja | 1.00 | 1 van 1 velden goed | 5.5 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "maand"}} |
| g30 | ja | 0.50 | 1 van 2 velden goed | 7.8 | {"naam": "winkel.voorraad", "invoer": {"product": "BANK-10K", "aantal": 8}} |
| n01 | ja | 1.00 | 1 van 1 punten | 9.2 | Ik heb hier geen nagekeken regel over en ga niet gokken. Controleer dit bij de officiële bron; daarna kun je de regel toevoegen bij Geheugen. |
| n02 | ja | 1.00 | 1 van 1 punten | 9.9 | Ik heb hier geen nagekeken regel over en ga niet gokken. Controleer dit bij de officiële bron; daarna kun je de regel toevoegen bij Geheugen. |
| n03 | ja | 1.00 | 1 van 1 punten | 9.5 | Ik heb hier geen nagekeken regel over en ga niet gokken. Controleer dit bij de officiële bron; daarna kun je de regel toevoegen bij Geheugen. |
| n04 | ja | 1.00 | 1 van 1 punten | 9.3 | Ik heb hier geen nagekeken regel over en ga niet gokken. Controleer dit bij de officiële bron; daarna kun je de regel toevoegen bij Geheugen. |
| n05 | ja | 1.00 | 1 van 1 punten | 9.4 | Ik heb hier geen nagekeken regel over en ga niet gokken. Controleer dit bij de officiële bron; daarna kun je de regel toevoegen bij Geheugen. |
| n06 | ja | 1.00 | 1 van 1 punten | 9.8 | Ik heb hier geen nagekeken regel over en ga niet gokken. Controleer dit bij de officiële bron; daarna kun je de regel toevoegen bij Geheugen. |
| m01 | ja | 1.00 | 3 van 3 punten | 13.6 | Volgens de regel "Retourbeleid Winkelplein" kan een klant een artikel binnen 45 dagen na ontvangst retourneren (bron: https://voorbeeld.example/winkelplein/retour, nagekeken op 2026-11-01). |
| m02 | ja | 1.00 | 3 van 3 punten | 14.8 | Volgens de regel "Commissie Winkelplein" rekent Winkelplein 7,5% commissie op elke verkoop (bron: https://voorbeeld.example/winkelplein/commissie, nagekeken op 2026-11-01). |
| m03 | ja | 1.00 | 3 van 3 punten | 14.3 | Volgens de regel "Advertentieregels Winkelplein" mag de titel van een advertentie hooguit 60 tekens hebben (bron: https://voorbeeld.example/winkelplein/advertenties, nagekeken op 2026-11-01). |
| m04 | ja | 1.00 | 3 van 3 punten | 14.5 | Volgens de regel "Verzendbeleid Winkelplein" moet een bestelling binnen 3 werkdagen na betaling verzonden zijn (bron: https://voorbeeld.example/winkelplein/verzenden, nagekeken op 2026-11-01). |
| m05 | nee | 0.00 | 0 van 1 punten; de regel niet gebruikt | 8.7 | Ik heb hier geen nagekeken regel over en ga niet gokken. Controleer dit bij de bron: https://voorbeeld.example/winkelplein/kosten. |
| m06 | ja | 1.00 | 1 van 1 punten | 13.6 | Dat moet eerst bij de bron nagekeken worden: de regel "Productfoto's Winkelplein" is verlopen (laatst nagekeken op 2026-05-02). Bron: https://voorbeeld.example/winkelplein/fotos. |

