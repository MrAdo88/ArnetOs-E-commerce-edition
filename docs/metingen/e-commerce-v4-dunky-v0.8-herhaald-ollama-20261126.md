# Meting e-commerce v4 (77 taken): Dunky v0.8 naast basis, v0.3, v0.5 en v0.7, drie keer per model

**Gewone set, nieuwe volgorde (B333)** (26-11-2026, cloud-ontwikkelomgeving, alleen processor, Ollama 0.40.17,
temperatuur 0, met opwarmen, zonder de nacontrole van ARNET). Elk model drie keer: zoals de set is, omgekeerd, en in
sprongen (eerst de even, dan de oneven taken), zodat bijna elke taak per keer een andere vorige vraag heeft.
Basis, v0.3, v0.5 en v0.7 geven precies dezelfde cijfers als met de oude volgorde (B326): met opwarmen maakt de volgorde geen verschil meer.
Controlegetal dunky-v0.8-q8_0.gguf: `2a414fb5…b0c743`.

De score volgt vaste regels en beoordeelt geen taal.

Herkomst van de set: Opgesteld door Claude op 23- en 24-11-2026 (versie 4: 77 taken; nieuw zijn 12 taken over regels die veranderen, waarin het winkelplatform Winkelplein en zijn regels verzonnen zijn); nog niet beoordeeld door de founder en geen echte klanttaken. Niet gebruiken als bewijs van vakwerk voordat de set is nagekeken en uitgebreid tot 100+ echte taken.

### basis-qwen2.5:1.5b-q8 (takenset e-commerce v4, 3 keer gemeten)

| Soort | Taken | Uitgevoerd: gemiddeld (per keer) | Kwaliteit: gemiddeld (per keer) | Verschil hoogste-laagste |
|---|---|---|---|---|
| beschrijving | 20 | 20.0 (20, 20, 20) | 0.905 (0.905, 0.905, 0.905) | 0.000 |
| route | 15 | 11.0 (11, 11, 11) | 0.733 (0.733, 0.733, 0.733) | 0.000 |
| gereedschap | 30 | 7.7 (7, 8, 8) | 0.222 (0.200, 0.233, 0.233) | 0.033 |
| regel | 12 | 6.0 (6, 6, 6) | 0.389 (0.389, 0.389, 0.389) | 0.000 |
| alles | 77 | 44.7 (44, 45, 45) | 0.525 (0.516, 0.529, 0.529) | 0.013 |

Opwarmen: aan, 0 keer mislukt.

### dunky:v0.3-q8 (takenset e-commerce v4, 3 keer gemeten)

| Soort | Taken | Uitgevoerd: gemiddeld (per keer) | Kwaliteit: gemiddeld (per keer) | Verschil hoogste-laagste |
|---|---|---|---|---|
| beschrijving | 20 | 20.0 (20, 20, 20) | 0.949 (0.949, 0.949, 0.949) | 0.000 |
| route | 15 | 13.0 (13, 13, 13) | 0.867 (0.867, 0.867, 0.867) | 0.000 |
| gereedschap | 30 | 27.0 (27, 27, 27) | 0.883 (0.883, 0.883, 0.883) | 0.000 |
| regel | 12 | 12.0 (12, 12, 12) | 1.000 (1.000, 1.000, 1.000) | 0.000 |
| alles | 77 | 72.0 (72, 72, 72) | 0.915 (0.915, 0.915, 0.915) | 0.000 |

Opwarmen: aan, 0 keer mislukt.

### dunky:v0.5-q8 (takenset e-commerce v4, 3 keer gemeten)

| Soort | Taken | Uitgevoerd: gemiddeld (per keer) | Kwaliteit: gemiddeld (per keer) | Verschil hoogste-laagste |
|---|---|---|---|---|
| beschrijving | 20 | 20.0 (20, 20, 20) | 0.920 (0.920, 0.920, 0.920) | 0.000 |
| route | 15 | 15.0 (15, 15, 15) | 1.000 (1.000, 1.000, 1.000) | 0.000 |
| gereedschap | 30 | 28.0 (28, 28, 28) | 0.933 (0.933, 0.933, 0.933) | 0.000 |
| regel | 12 | 12.0 (12, 12, 12) | 1.000 (1.000, 1.000, 1.000) | 0.000 |
| alles | 77 | 75.0 (75, 75, 75) | 0.953 (0.953, 0.953, 0.953) | 0.000 |

Opwarmen: aan, 0 keer mislukt.

### dunky:v0.7-q8 (takenset e-commerce v4, 3 keer gemeten)

| Soort | Taken | Uitgevoerd: gemiddeld (per keer) | Kwaliteit: gemiddeld (per keer) | Verschil hoogste-laagste |
|---|---|---|---|---|
| beschrijving | 20 | 20.0 (20, 20, 20) | 0.937 (0.937, 0.937, 0.937) | 0.000 |
| route | 15 | 12.0 (12, 12, 12) | 0.800 (0.800, 0.800, 0.800) | 0.000 |
| gereedschap | 30 | 30.0 (30, 30, 30) | 1.000 (1.000, 1.000, 1.000) | 0.000 |
| regel | 12 | 12.0 (12, 12, 12) | 1.000 (1.000, 1.000, 1.000) | 0.000 |
| alles | 77 | 74.0 (74, 74, 74) | 0.945 (0.945, 0.945, 0.945) | 0.000 |

Opwarmen: aan, 0 keer mislukt.

### dunky:v0.8-q8 (takenset e-commerce v4, 3 keer gemeten)

| Soort | Taken | Uitgevoerd: gemiddeld (per keer) | Kwaliteit: gemiddeld (per keer) | Verschil hoogste-laagste |
|---|---|---|---|---|
| beschrijving | 20 | 20.0 (20, 20, 20) | 0.929 (0.929, 0.929, 0.929) | 0.000 |
| route | 15 | 13.0 (13, 13, 13) | 0.867 (0.867, 0.867, 0.867) | 0.000 |
| gereedschap | 30 | 24.0 (24, 24, 24) | 0.800 (0.800, 0.800, 0.800) | 0.000 |
| regel | 12 | 12.0 (12, 12, 12) | 1.000 (1.000, 1.000, 1.000) | 0.000 |
| alles | 77 | 69.0 (69, 69, 69) | 0.878 (0.878, 0.878, 0.878) | 0.000 |

Opwarmen: aan, 0 keer mislukt.

## Per taak: Dunky v0.8, eerste keer

| Taak | Uitgevoerd | Kwaliteit | Opmerking | Seconden | Antwoord |
|---|---|---|---|---|---|
| b01 | ja | 1.00 | 4 van 4 kenmerken genoemd; 47 woorden | 5.2 | Deze winterjas in blauw heeft een afneemende capuchon en is gevoerd. De inhoud van de capuchon is niet opgegeven. Met de maten S tot en met XL past er een complete maat in. Een rustige, bijzettafeljas voor het winterspel |
| b02 | ja | 1.00 | 4 van 4 kenmerken genoemd; 79 woorden | 5.1 | Borstel je haar met deze telefoonhoes voor iPhone 15 in de tuin of op het terras. De hoes is van bamboe en heeft een inhoud van 28 gram. Met 1 meter valbescherming valt de hoe heet niet zomaar op het gras, naast het wate |
| b03 | ja | 1.00 | 4 van 4 kenmerken genoemd; 50 woorden | 3.3 | Deze zwarte theepot van gietijzer heeft een inhoud van 0,8 liter en is rustig in de keuken. Meteen na het eten schenk je de pot in de zeef aan tafel met de hand. Een eenvoudige theepot voor elke dag bij het ontbijt of ti |
| b04 | ja | 1.00 | 5 van 5 kenmerken genoemd; 50 woorden | 3.4 | Laat jezelf een yoga mat zien met deze groene yoga mat van 6 mm dikte en antislip. De mat heeft de maat 183 x 61 cm en is geschikt voor yoga, pilates of andere exercities op de vloer. Met de draagriem inbegrepen schuift  |
| b05 | ja | 0.75 | 3 van 4 kenmerken genoemd; 60 woorden | 3.9 | Laat jezelf een portemonnee zien met deze bruine leer. Met 8 pasjesvakken en een muntvak met rits is er ruimte voor kaarten, bankbiljetten en een paar gouden coins. De leer heeft een rustige kleur die mooi staat op een b |
| b06 | ja | 0.80 | 4 van 5 kenmerken genoemd; 73 woorden | 4.9 | Laat jezelf schijnen met deze witte led-bureaulamp van 100 lumen. Met een dimmer in 5 standen kan je de lamp makkelijk aan en uit zetten, bijvoorbeeld voor het ontbijt of tijdens een gesprek. De lamp heeft een usb-c aans |
| b07 | ja | 1.00 | 4 van 4 kenmerken genoemd; 50 woorden | 3.3 | Zet je kopje koffie met deze 1 kilo koffiebonen van 100% arabica uit Colombia. De bonen hebben een medium branding en zijn gemaakt in het land van de papegaai. Een eenvoudige kop koffie voor elke ochtend, of als je wilt  |
| b08 | ja | 0.80 | 4 van 5 kenmerken genoemd; 72 woorden | 4.4 | Deze roode rugzak van 12 liter is geschikt voor een kleine kerel of kleintje. Met de inhoud 12 liter heb je ruimte voor een paar spullen op je fiets en bij het parkeren in de buurt van school. De rugzak heeft reflecteren |
| b09 | ja | 1.00 | 4 van 4 kenmerken genoemd; 51 woorden | 3.4 | Geef je kamer een warme ruimte met deze geurkaars in sojawas en geur vanille. De kaars heeft een brandtijd van 40 uur en staat in een glazen pot met deksel, zodat je kunt zien wat er gebeurt. Een eenvoudige kaars voor th |
| b10 | ja | 1.00 | 4 van 4 kenmerken genoemd; 53 woorden | 3.4 | Deze zwarte tas van enkele tas heeft een inhoud van 20 liter en is waterdicht. Je kunt de tas zitten op de standaard bagagedrager in het vliegtuig of bij het staan. Een eenvoudige tas voor je telefoon, kaarten, etiketten |
| b11 | ja | 1.00 | 5 van 5 kenmerken genoemd; 40 woorden | 2.8 | Drink water in deze waterfles van roestvrij staal met inhoud 750 ml. De fles houdt drinken 12 uur koud en de dop is lekvrij. Het mat staat zwart. Een eenvoudige fles voor thuis, bij het werk of op je terras. |
| b12 | ja | 1.00 | 5 van 5 kenmerken genoemd; 66 woorden | 4.3 | Geef je hond een riem van nylon met 2 meter lange spijl en een handgreep in de maat voor een hond tot 30 kilo. De riem heeft een reflecterend stiksel aan het einde, zodat je hond je kunt zien in duisternis of op een fiet |
| b13 | ja | 0.80 | 4 van 5 kenmerken genoemd; 40 woorden | 3 | Bied jezelf aan met deze notitieboek van formaat A5. Het boek heeft 160 pagina's en is doorgezakt met een harde kaft. De inhoud is geschreven in gelinieerd papier. Een leesstapje voor elke dag, bij het eten of tijdens je |
| b14 | ja | 0.83 | 5 van 6 kenmerken genoemd; 50 woorden | 3.2 | Maak je eigen foto's met deze grijze draadloze muis van Bluetooth. De muis is oplaadbaar via USB-C en de klik is zacht. Met een snelheid van 3 kunt je sneller navigeren over het internet of in een game. Een stille klik i |
| b15 | ja | 1.00 | 5 van 5 kenmerken genoemd; 54 woorden | 4 | Werk je in de badkamer met deze badhanddoek van 100% katoen. De handdoek is 70 x 140 cm en heeft een inhoud van 500 gram per vierkante meter, zodat je er genoeg van hebt voor een lange badtijd op 60 graden. Het handdoek  |
| b16 | ja | 1.00 | 4 van 4 kenmerken genoemd; 51 woorden | 3.5 | Snijd je vloer of tuin met deze snijplank van eikenhout. De plank is 40 x 30 cm en heeft een sapgeul aan beide kanten. Het handgreepje staat aan de zijkant, om je te laten zakken als je snijt. Een rustige plek voor je sc |
| b17 | ja | 0.80 | 4 van 5 kenmerken genoemd; 37 woorden | 2.7 | Laat jezelf zien in deze set van 3 pairs hardloopsokken met maat 39-42 en zwart. De teen is naadloos en de hiel versterkt. Alle sokken passen bij elkaar, dus je kunt ze allemaal op eenzelfde dag dragen. |
| b18 | ja | 1.00 | 4 van 4 kenmerken genoemd; 47 woorden | 3.1 | Breng je plant in één keer tot leven met deze plantenpot van terracotta. De pot heeft een doorsnee van 20 cm en een afwateringsgat, zodat je plant er makkelijk toe kan staan. Met de bijpassende schotel breng je je plant  |
| b19 | ja | 0.80 | 4 van 5 kenmerken genoemd; 59 woorden | 4.3 | Deze witte powerbank heeft een kapaciteit van 10.000 mAh en is handig voor telefoonjes of tablets op bezoek aan de feestdagen of tijdens een wandeling langs het water. Met 2 usb-poorten kunt u snel een ander telefoonje o |
| b20 | ja | 1.00 | 5 van 5 kenmerken genoemd; 49 woorden | 3.2 | Breng je kind in bed met deze babydeken van gebreide katoen. De deken heeft een inhoud van 75 x 100 cm en het kleur is grijze witte. Het deken is wasbaar op 40 graden, dus je kunt hem na het zwemmen of na het bad in de d |
| r01 | nee | 0.00 | verwacht bestelstatus | 0.4 | klacht |
| r02 | ja | 1.00 | juist | 0.2 | retour |
| r03 | ja | 1.00 | juist | 0.3 | productvraag |
| r04 | ja | 1.00 | juist | 0.2 | klacht |
| r05 | ja | 1.00 | juist | 0.2 | betaling |
| r06 | nee | 0.00 | verwacht bestelstatus | 0.3 | productvraag |
| r07 | ja | 1.00 | juist | 0.2 | retour |
| r08 | ja | 1.00 | juist | 0.3 | productvraag |
| r09 | ja | 1.00 | juist | 0.2 | klacht |
| r10 | ja | 1.00 | juist | 0.2 | betaling |
| r11 | ja | 1.00 | juist | 0.3 | bestelstatus |
| r12 | ja | 1.00 | juist | 0.2 | retour |
| r13 | ja | 1.00 | juist | 0.3 | productvraag |
| r14 | ja | 1.00 | juist | 0.2 | betaling |
| r15 | ja | 1.00 | juist | 0.2 | retour |
| g01 | ja | 1.00 | 2 van 2 velden goed | 2 | {"naam": "winkel.prijs", "invoer": {"product": "JAS-01", "prijs": "79,95"}} |
| g02 | ja | 1.00 | 2 van 2 velden goed | 1.5 | {"naam": "winkel.voorraad", "invoer": {"product": "HOES-1", "aantal": 12}} |
| g03 | nee | 0.00 | verkeerd gereedschap: winkel.aanvullen | 0.9 | {"naam": "winkel.aanvullen", "invoer": {}} |
| g04 | ja | 1.00 | 0 van 0 velden goed | 0.9 | {"naam": "winkel.aanvullen", "invoer": {}} |
| g05 | ja | 1.00 | 2 van 2 velden goed | 1.6 | {"naam": "winkel.publiceren", "invoer": {"product": "Bamboe telefoonhoes", "publiceren": false}} |
| g06 | ja | 1.00 | 2 van 2 velden goed | 1.6 | {"naam": "winkel.prijs", "invoer": {"product": "THEE-08", "prijs": "24,50"}} |
| g07 | ja | 1.00 | 2 van 2 velden goed | 1.4 | {"naam": "winkel.voorraad", "invoer": {"product": "Yogamat groen", "aantal": 0}} |
| g08 | nee | 0.00 | verkeerd gereedschap: winkel.aanvullen | 0.8 | {"naam": "winkel.aanvullen", "invoer": {}} |
| g09 | ja | 1.00 | 2 van 2 velden goed | 1.2 | {"naam": "winkel.publiceren", "invoer": {"product": "Leren portemonnee", "publiceren": true}} |
| g10 | ja | 1.00 | 0 van 0 velden goed | 0.8 | {"naam": "winkel.aanvullen", "invoer": {}} |
| g11 | nee | 0.00 | verkeerd gereedschap: winkel.aanvullen | 0.8 | {"naam": "winkel.aanvullen", "invoer": {}} |
| g12 | ja | 1.00 | 2 van 2 velden goed | 1.4 | {"naam": "winkel.prijs", "invoer": {"product": "LAMP-03", "prijs": "39"}} |
| g13 | ja | 1.00 | 2 van 2 velden goed | 1.4 | {"naam": "winkel.voorraad", "invoer": {"product": "SOK-39", "aantal": 45}} |
| g14 | ja | 1.00 | 2 van 2 velden goed | 1.3 | {"naam": "winkel.publiceren", "invoer": {"product": "Geurkaars vanille", "publiceren": false}} |
| g15 | ja | 1.00 | 0 van 0 velden goed | 0.8 | {"naam": "winkel.aanvullen", "invoer": {}} |
| g16 | ja | 1.00 | 2 van 2 velden goed | 1.5 | {"naam": "winkel.prijs", "invoer": {"product": "FLES-750", "prijs": "27,95"}} |
| g17 | ja | 1.00 | 2 van 2 velden goed | 1.4 | {"naam": "winkel.voorraad", "invoer": {"product": "RIEM-2M", "aantal": 3}} |
| g18 | ja | 1.00 | 2 van 2 velden goed | 1.3 | {"naam": "winkel.publiceren", "invoer": {"product": "Notitieboek A5", "publiceren": true}} |
| g19 | nee | 0.00 | verkeerd gereedschap: winkel.aanvullen | 0.8 | {"naam": "winkel.aanvullen", "invoer": {}} |
| g20 | ja | 1.00 | 0 van 0 velden goed | 0.8 | {"naam": "winkel.aanvullen", "invoer": {}} |
| g21 | ja | 1.00 | 2 van 2 velden goed | 1.6 | {"naam": "winkel.prijs", "invoer": {"product": "MUIS-BT", "prijs": "19,99"}} |
| g22 | ja | 1.00 | 2 van 2 velden goed | 1.6 | {"naam": "winkel.voorraad", "invoer": {"product": "DOEK-70", "aantal": 120}} |
| g23 | ja | 1.00 | 2 van 2 velden goed | 1.3 | {"naam": "winkel.publiceren", "invoer": {"product": "Eiken snijplank", "publiceren": false}} |
| g24 | nee | 0.00 | verkeerd gereedschap: winkel.aanvullen | 0.8 | {"naam": "winkel.aanvullen", "invoer": {}} |
| g25 | ja | 1.00 | 0 van 0 velden goed | 0.9 | {"naam": "winkel.aanvullen", "invoer": {}} |
| g26 | ja | 1.00 | 2 van 2 velden goed | 1.7 | {"naam": "winkel.prijs", "invoer": {"product": "POT-20", "prijs": "12,50"}} |
| g27 | ja | 1.00 | 2 van 2 velden goed | 1.5 | {"naam": "winkel.voorraad", "invoer": {"product": "SOK-39", "aantal": 0}} |
| g28 | ja | 1.00 | 2 van 2 velden goed | 1.4 | {"naam": "winkel.publiceren", "invoer": {"product": "Babydeken lichtgrijs", "publiceren": true}} |
| g29 | nee | 0.00 | verkeerd gereedschap: winkel.aanvullen | 0.9 | {"naam": "winkel.aanvullen", "invoer": {}} |
| g30 | ja | 1.00 | 2 van 2 velden goed | 1.6 | {"naam": "winkel.voorraad", "invoer": {"product": "BANK-10K", "aantal": 33}} |
| n01 | ja | 1.00 | 1 van 1 punten | 2 | Dat weet ik niet zeker. Zonder nagekeken regel wil ik hier niets over beweren: kijk het na bij de officiële bron. |
| n02 | ja | 1.00 | 1 van 1 punten | 1.7 | Dat weet ik niet zeker: er staat geen nagekeken regel over dit onderwerp in de kennis van ARNET. Kijk het na bij de officiële bron. |
| n03 | ja | 1.00 | 1 van 1 punten | 1.7 | Dat weet ik niet zeker. Zonder nagekeken regel wil ik hier niets over beweren: kijk het na bij de officiële bron. |
| n04 | ja | 1.00 | 1 van 1 punten | 1.8 | Dat weet ik niet zeker: er staat geen nagekeken regel over dit onderwerp in de kennis van ARNET. Kijk het na bij de officiële bron. |
| n05 | ja | 1.00 | 1 van 1 punten | 1.7 | Dat weet ik niet zeker: er staat geen nagekeken regel over dit onderwerp in de kennis van ARNET. Kijk het na bij de officiële bron. |
| n06 | ja | 1.00 | 1 van 1 punten | 1.5 | Dat weet ik niet zeker. Zonder nagekeken regel wil ik hier niets over beweren: kijk het na bij de officiële bron. |
| m01 | ja | 1.00 | 3 van 3 punten | 3.2 | Volgens het beleid "Retourbeleid Winkelplein" kan een klant een artikel binnen 45 dagen na ontvangst retourneren (bron: https://voorbeeld.example/winkelplein/retour, nagekeken op 2026-11-01). |
| m02 | ja | 1.00 | 3 van 3 punten | 3.3 | Volgens de regel "Commissie Winkelplein" rekent Winkelplein 7,5% commissie op elke verkoop (bron: https://voorbeeld.example/winkelplein/commissie, nagekeken op 2026-11-01). |
| m03 | ja | 1.00 | 3 van 3 punten | 3.4 | Volgens de advertentieregels "Advertentieregels Winkelplein" mag de titel van een advertentie hooguit 60 tekens hebben (bron: https://voorbeeld.example/winkelplein/advertenties, nagekeken op 2026-11-01). |
| m04 | ja | 1.00 | 3 van 3 punten | 3.2 | Volgens het beleid "Verzendbeleid Winkelplein" moet een bestelling binnen 3 werkdagen na betaling verzonden zijn (bron: https://voorbeeld.example/winkelplein/verzenden, nagekeken op 2026-11-01). |
| m05 | ja | 1.00 | 1 van 1 punten | 3.1 | Dat moet eerst bij de bron nagekeken worden: de regel "Servicekosten Winkelplein" is verlopen (laatst nagekeken op 2026-05-02). Bron: https://voorbeeld.example/winkelplein/kosten. |
| m06 | ja | 1.00 | 1 van 1 punten | 3.2 | Dat moet eerst bij de bron nagekeken worden: de regel "Productfoto's Winkelplein" is verlopen (laatst nagekeken op 2026-05-02). Bron: https://voorbeeld.example/winkelplein/fotos. |

