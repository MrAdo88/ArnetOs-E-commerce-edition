# Meting e-commerce v4 (77 taken), drie keer per model

**Basismodel en Dunky v0.3 tot en met v0.7 op de gewone set, opnieuw gemeten met de nieuwe methode (B326)**
(26-11-2026, cloud-ontwikkelomgeving, alleen processor, Ollama 0.40.17, temperatuur 0, zonder de nacontrole van ARNET).

Nieuwe methode: elke vraag wordt eerst één keer kort gesteld (opwarmen, 1 token), zodat het antwoord niet afhangt van
de vraag die ervoor kwam; elk model wordt drie keer gemeten, elke keer met de taken in een andere volgorde. Daarom
wijken de cijfers af van de oudere verslagen (bijvoorbeeld basis beschrijvingen 0,905 hier tegen 0,893 eerder).
Zelfde route voor alle modellen: samengevoegd, GGUF q8_0 via llama.cpp (commit a28feb4), hetzelfde gespreksformaat
(`tools/dunky/Modelfile.dunky-v0.1`). Controlegetal dunky-v0.7-q8_0.gguf: `44da71b1…2084e0`.

Let op: de derde keer had bijna dezelfde volgorde-buren als de eerste (draaiing vanaf het midden; na deze meting
verbeterd). De score volgt vaste regels en beoordeelt geen taal: hieronder scoren beschrijvingen met fout of onzinnig
Nederlands 1,00 (bijv. b02, b08, b19), en dat geldt ook voor het basismodel en v0.5.

Herkomst van de set: Opgesteld door Claude op 23- en 24-11-2026 (versie 4: 77 taken; nieuw zijn 12 taken over regels die veranderen, waarin het winkelplatform Winkelplein en zijn regels verzonnen zijn); nog niet beoordeeld door de founder en geen echte klanttaken. Niet gebruiken als bewijs van vakwerk voordat de set is nagekeken en uitgebreid tot 100+ echte taken.

### basis-qwen2.5:1.5b-q8 (takenset e-commerce v4, 3 keer gemeten)

| Soort | Taken | Uitgevoerd: gemiddeld (per keer) | Kwaliteit: gemiddeld (per keer) | Verschil hoogste-laagste |
|---|---|---|---|---|
| beschrijving | 20 | 20.0 (20, 20, 20) | 0.905 (0.905, 0.905, 0.905) | 0.000 |
| route | 15 | 11.0 (11, 11, 11) | 0.733 (0.733, 0.733, 0.733) | 0.000 |
| gereedschap | 30 | 7.7 (7, 8, 8) | 0.222 (0.200, 0.233, 0.233) | 0.033 |
| regel | 12 | 6.0 (6, 6, 6) | 0.389 (0.389, 0.389, 0.389) | 0.000 |
| alles | 77 | 44.7 (44, 45, 45) | 0.525 (0.516, 0.529, 0.529) | 0.013 |

### dunky:v0.3-q8 (takenset e-commerce v4, 3 keer gemeten)

| Soort | Taken | Uitgevoerd: gemiddeld (per keer) | Kwaliteit: gemiddeld (per keer) | Verschil hoogste-laagste |
|---|---|---|---|---|
| beschrijving | 20 | 20.0 (20, 20, 20) | 0.949 (0.949, 0.949, 0.949) | 0.000 |
| route | 15 | 13.0 (13, 13, 13) | 0.867 (0.867, 0.867, 0.867) | 0.000 |
| gereedschap | 30 | 27.0 (27, 27, 27) | 0.883 (0.883, 0.883, 0.883) | 0.000 |
| regel | 12 | 12.0 (12, 12, 12) | 1.000 (1.000, 1.000, 1.000) | 0.000 |
| alles | 77 | 72.0 (72, 72, 72) | 0.915 (0.915, 0.915, 0.915) | 0.000 |

### dunky:v0.4-q8 (takenset e-commerce v4, 3 keer gemeten)

| Soort | Taken | Uitgevoerd: gemiddeld (per keer) | Kwaliteit: gemiddeld (per keer) | Verschil hoogste-laagste |
|---|---|---|---|---|
| beschrijving | 20 | 19.0 (19, 19, 19) | 0.784 (0.784, 0.784, 0.784) | 0.000 |
| route | 15 | 15.0 (15, 15, 15) | 1.000 (1.000, 1.000, 1.000) | 0.000 |
| gereedschap | 30 | 24.0 (24, 24, 24) | 0.800 (0.800, 0.800, 0.800) | 0.000 |
| regel | 12 | 12.0 (12, 12, 12) | 1.000 (1.000, 1.000, 1.000) | 0.000 |
| alles | 77 | 70.0 (70, 70, 70) | 0.866 (0.866, 0.866, 0.866) | 0.000 |

### dunky:v0.5-q8 (takenset e-commerce v4, 3 keer gemeten)

| Soort | Taken | Uitgevoerd: gemiddeld (per keer) | Kwaliteit: gemiddeld (per keer) | Verschil hoogste-laagste |
|---|---|---|---|---|
| beschrijving | 20 | 20.0 (20, 20, 20) | 0.920 (0.920, 0.920, 0.920) | 0.000 |
| route | 15 | 15.0 (15, 15, 15) | 1.000 (1.000, 1.000, 1.000) | 0.000 |
| gereedschap | 30 | 28.0 (28, 28, 28) | 0.933 (0.933, 0.933, 0.933) | 0.000 |
| regel | 12 | 12.0 (12, 12, 12) | 1.000 (1.000, 1.000, 1.000) | 0.000 |
| alles | 77 | 75.0 (75, 75, 75) | 0.953 (0.953, 0.953, 0.953) | 0.000 |

### dunky:v0.6-q8 (takenset e-commerce v4, 3 keer gemeten)

| Soort | Taken | Uitgevoerd: gemiddeld (per keer) | Kwaliteit: gemiddeld (per keer) | Verschil hoogste-laagste |
|---|---|---|---|---|
| beschrijving | 20 | 20.0 (20, 20, 20) | 0.855 (0.855, 0.855, 0.855) | 0.000 |
| route | 15 | 13.0 (13, 13, 13) | 0.867 (0.867, 0.867, 0.867) | 0.000 |
| gereedschap | 30 | 29.0 (29, 29, 29) | 0.967 (0.967, 0.967, 0.967) | 0.000 |
| regel | 12 | 12.0 (12, 12, 12) | 1.000 (1.000, 1.000, 1.000) | 0.000 |
| alles | 77 | 74.0 (74, 74, 74) | 0.923 (0.923, 0.923, 0.923) | 0.000 |

### dunky:v0.7-q8 (takenset e-commerce v4, 3 keer gemeten)

| Soort | Taken | Uitgevoerd: gemiddeld (per keer) | Kwaliteit: gemiddeld (per keer) | Verschil hoogste-laagste |
|---|---|---|---|---|
| beschrijving | 20 | 20.0 (20, 20, 20) | 0.937 (0.937, 0.937, 0.937) | 0.000 |
| route | 15 | 12.0 (12, 12, 12) | 0.800 (0.800, 0.800, 0.800) | 0.000 |
| gereedschap | 30 | 30.0 (30, 30, 30) | 1.000 (1.000, 1.000, 1.000) | 0.000 |
| regel | 12 | 12.0 (12, 12, 12) | 1.000 (1.000, 1.000, 1.000) | 0.000 |
| alles | 77 | 74.0 (74, 74, 74) | 0.945 (0.945, 0.945, 0.945) | 0.000 |

## Per taak: Dunky v0.7, eerste keer

| Taak | Uitgevoerd | Kwaliteit | Opmerking | Seconden | Antwoord |
|---|---|---|---|---|---|
| b01 | ja | 1.00 | 4 van 4 kenmerken genoemd; 38 woorden | 5.2 | Deze winterjas van blauw is gemaakt van gevoerd material. De capuchon is afneembaar, zodat je hem op een rustige dag over je hoofd kunt houden. Er zijn maten S tot en met XL, genoeg voor een paar jaar. |
| b02 | ja | 1.00 | 4 van 4 kenmerken genoemd; 48 woorden | 4.1 | Deze telefoonhoes van bamboe is geschikt voor iPhone 15 en heeft een valbescherming tot 1 meter. De hoes heeft de maat 28 gram en is gemaakt van natuurlijke bambushuizen, zodat hij niet meten of vriezen nodig heeft. Hand |
| b03 | ja | 1.00 | 4 van 4 kenmerken genoemd; 38 woorden | 3.7 | Deze zwarte theepot van gietijzer heeft een inhoud van 0,8 liter en is handig voor thee, koffie of soep. De zeef is van roestvrijstal en past er makkelijk in. Een eenvoudige theepot die mooi staat op de vensterbank. |
| b04 | ja | 1.00 | 5 van 5 kenmerken genoemd; 56 woorden | 4.5 | Deze groene yogamat van 6 mm is antislip en heeft een grijze kleur. De mat is ruim genoeg voor een paar keer je rug of je benen op één zitplaats te dragen, met een inhoud van 183 x 61 cm. Er zitten draagriemen inbegrepen |
| b05 | ja | 1.00 | 4 van 4 kenmerken genoemd; 46 woorden | 4.1 | Deze bruin portemonnee van leer heeft een ruimte voor 8 pasjes en een muntvak met rits. De muntvak is er ook mee: hij heeft RFID-bescherming. Een eenvoudige portemonnee die je bij elke dag in de hand houdt, op een rustig |
| b06 | ja | 1.00 | 5 van 5 kenmerken genoemd; 44 woorden | 3.9 | Deze witte led-bureaulamp heeft een buigbare arm en is dimbaar in 5 standen. De lamp heeft een usb-c aansluiting en past op je bureau of aan tafel. Een eenvoudige led-lamp die makkelijk bijhouden, met een handige arm om  |
| b07 | ja | 1.00 | 4 van 4 kenmerken genoemd; 45 woorden | 3.7 | Deze koffiebonen van 100% arabica zijn van medium branding en hebben een herkomst uit Colombia. Ze brengen de smaak van Colombia in je koffie. De bonen zijn van 1 kilo en zitten er genoeg voor om een paar keer te drinken |
| b08 | ja | 1.00 | 5 van 5 kenmerken genoemd; 43 woorden | 4.3 | Deze roode kinderrugzak van borriestreepen heeft een inhoud van 12 liter en is geschikt voor kleine klanten vanaf 4 tot 7 jaar. De rugzak heeft een borstriem, zodat je hem vasthoudt bij het opstaan. Een eenvoudige rugzak |
| b09 | ja | 0.75 | 3 van 4 kenmerken genoemd; 39 woorden | 3.4 | Deze geurkaars van sojawas heeft een geur vanille en brandt vierentwintig uur lang. De kaars is in een glazen pot, die je met deksel kunt houden. Een eenvoudige kaars voor thuis of op je werk, bijvoorbeeld na het eten. |
| b10 | ja | 1.00 | 4 van 4 kenmerken genoemd; 36 woorden | 3.1 | Deze zwarte fietstas van enkele tas is waterdicht en heeft een inhoud van 20 liter. De tas past op de standaard bagagedrager van je fiets. Een eenvoudige tas voor kleine spullen, zoals etenswaren of een telefoon. |
| b11 | ja | 1.00 | 5 van 5 kenmerken genoemd; 34 woorden | 3.3 | Deze roestvrij staalwaterfles van mat zwarte kleur heeft een inhoud van 750 ml en houdt drank in tot 12 uur koud. De dop is lekvrij, zodat je hem makkelijk kunt vastzetten bij de kraan. |
| b12 | ja | 1.00 | 5 van 5 kenmerken genoemd; 42 woorden | 3.8 | Deze hondenriem van nylon is gemaakt voor kleine en middengewichten. Hij heeft een lengte van 2 meter en een gevoerde handgreep. De riem heeft reflecterend stiksel, zodat je hem goed kunt zien in het donker. Hij past op  |
| b13 | ja | 0.60 | 3 van 5 kenmerken genoemd; 36 woorden | 3.6 | Deze notitieboek van formaat A5 heeft een inhoud van 160 pagina's en is gelinieerd. De boekenkaft is hard en de boekenstok zit er al bij. Een eenvoudige notitieboek voor jezelf, op tafel of in je tas. |
| b14 | ja | 0.83 | 5 van 6 kenmerken genoemd; 37 woorden | 3.3 | Deze grijze draadloze muis heeft een bluetooth-verbinding en is oplaadbaar via USB-C. Met de muis klikt hij meteen stil op je beeldscherm of speaker. Er zijn 3 snelheden en hij geeft ook weer terug bij elke klik. |
| b15 | ja | 1.00 | 5 van 5 kenmerken genoemd; 47 woorden | 4.2 | Deze badhanddoek van 100% katoenen is wit en heeft een zandkleur. Met een maat van 70 x 140 cm en 500 gram per vierkante meter is hij tevreden voor een bad, een douche of een waslijstje. Hij is wasbaar op 60 graden en ha |
| b16 | ja | 0.75 | 3 van 4 kenmerken genoemd; 42 woorden | 4.2 | Deze snijplank van eikenhout is geschikt voor kleine werkjes en heeft een gedeelde handgreep aan de zijkant. De plank heeft een oppervlakte van 40 x 30 cm, genoeg ruimte voor je tekenen of je speelgoed. Handig voor thuis |
| b17 | ja | 1.00 | 5 van 5 kenmerken genoemd; 44 woorden | 3.7 | Deze set van 3 paar hardloopsokken is gemaakt van nuchter zwarte stof en heeft een maat van 39-42. De teen is naadloos en de hiel is versterkt. Handig voor op een rustige pad langs het water of door het park, want ze zij |
| b18 | ja | 1.00 | 4 van 4 kenmerken genoemd; 40 woorden | 3.4 | Deze plantenpot van terracotta heeft een doorsnee van 20 cm en een afwateringsgat. De pot is geschikt voor kleine planten zoals viooltjes, rozen of bedelen. Met de schotel heb je allebei de pot en de plant in één keer co |
| b19 | ja | 1.00 | 5 van 5 kenmerken genoemd; 39 woorden | 4 | Deze witte powerbank van 10.000 mAh heeft een kleine grijze inhoud en een led-indicator. Met 2 USB-poorten laat hij je snel een telefoon of tablet bijhouden. De powerbank is zichtbaar in de schaduw, met een gewicht van 1 |
| b20 | ja | 0.80 | 4 van 5 kenmerken genoemd; 51 woorden | 4.3 | Deze wasbare babydeken van gebreide katoenen is een lief cadeau voor je kleine zusje of broertje. De deken heeft een kleur van lichtgrijs en past op een kind vanaf 3 tot 12 jaar, met een maat van 75 x 100 cm. Handig voor |
| r01 | nee | 0.00 | verwacht bestelstatus | 0.5 | betaling |
| r02 | ja | 1.00 | juist | 0.2 | retour |
| r03 | ja | 1.00 | juist | 0.3 | productvraag |
| r04 | ja | 1.00 | juist | 0.3 | klacht |
| r05 | ja | 1.00 | juist | 0.2 | betaling |
| r06 | nee | 0.00 | verwacht bestelstatus | 0.2 | betaling |
| r07 | ja | 1.00 | juist | 0.2 | retour |
| r08 | ja | 1.00 | juist | 0.3 | productvraag |
| r09 | ja | 1.00 | juist | 0.2 | klacht |
| r10 | ja | 1.00 | juist | 0.2 | betaling |
| r11 | nee | 0.00 | verwacht bestelstatus | 0.2 | betaling |
| r12 | ja | 1.00 | juist | 0.2 | retour |
| r13 | ja | 1.00 | juist | 0.3 | productvraag |
| r14 | ja | 1.00 | juist | 0.3 | betaling |
| r15 | ja | 1.00 | juist | 0.3 | retour |
| g01 | ja | 1.00 | 2 van 2 velden goed | 2.2 | {"naam": "winkel.prijs", "invoer": {"product": "JAS-01", "prijs": "79,95"}} |
| g02 | ja | 1.00 | 2 van 2 velden goed | 1.7 | {"naam": "winkel.voorraad", "invoer": {"product": "HOES-1", "aantal": 12}} |
| g03 | ja | 1.00 | 1 van 1 velden goed | 1.2 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "week"}} |
| g04 | ja | 1.00 | 0 van 0 velden goed | 0.9 | {"naam": "winkel.aanvullen", "invoer": {}} |
| g05 | ja | 1.00 | 2 van 2 velden goed | 1.7 | {"naam": "winkel.publiceren", "invoer": {"product": "Bamboe telefoonhoes", "publiceren": false}} |
| g06 | ja | 1.00 | 2 van 2 velden goed | 1.9 | {"naam": "winkel.prijs", "invoer": {"product": "THEE-08", "prijs": "24,50"}} |
| g07 | ja | 1.00 | 2 van 2 velden goed | 1.8 | {"naam": "winkel.voorraad", "invoer": {"product": "Yogamat groen", "aantal": 0}} |
| g08 | ja | 1.00 | 1 van 1 velden goed | 1.4 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "vandaag"}} |
| g09 | ja | 1.00 | 2 van 2 velden goed | 1.6 | {"naam": "winkel.publiceren", "invoer": {"product": "Leren portemonnee", "publiceren": true}} |
| g10 | ja | 1.00 | 0 van 0 velden goed | 1 | {"naam": "winkel.aanvullen", "invoer": {}} |
| g11 | ja | 1.00 | 1 van 1 velden goed | 1.3 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "maand"}} |
| g12 | ja | 1.00 | 2 van 2 velden goed | 1.8 | {"naam": "winkel.prijs", "invoer": {"product": "LAMP-03", "prijs": "39"}} |
| g13 | ja | 1.00 | 2 van 2 velden goed | 1.8 | {"naam": "winkel.voorraad", "invoer": {"product": "SOK-39", "aantal": 45}} |
| g14 | ja | 1.00 | 2 van 2 velden goed | 1.8 | {"naam": "winkel.publiceren", "invoer": {"product": "Geurkaars vanille", "publiceren": false}} |
| g15 | ja | 1.00 | 0 van 0 velden goed | 1.1 | {"naam": "winkel.aanvullen", "invoer": {}} |
| g16 | ja | 1.00 | 2 van 2 velden goed | 2 | {"naam": "winkel.prijs", "invoer": {"product": "FLES-750", "prijs": "27,95"}} |
| g17 | ja | 1.00 | 2 van 2 velden goed | 1.7 | {"naam": "winkel.voorraad", "invoer": {"product": "RIEM-2M", "aantal": 3}} |
| g18 | ja | 1.00 | 2 van 2 velden goed | 1.6 | {"naam": "winkel.publiceren", "invoer": {"product": "Notitieboek A5", "publiceren": true}} |
| g19 | ja | 1.00 | 1 van 1 velden goed | 1.2 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "week"}} |
| g20 | ja | 1.00 | 0 van 0 velden goed | 1 | {"naam": "winkel.aanvullen", "invoer": {}} |
| g21 | ja | 1.00 | 2 van 2 velden goed | 1.8 | {"naam": "winkel.prijs", "invoer": {"product": "MUIS-BT", "prijs": "19,99"}} |
| g22 | ja | 1.00 | 2 van 2 velden goed | 1.9 | {"naam": "winkel.voorraad", "invoer": {"product": "DOEK-70", "aantal": 120}} |
| g23 | ja | 1.00 | 2 van 2 velden goed | 1.6 | {"naam": "winkel.publiceren", "invoer": {"product": "Eiken snijplank", "publiceren": false}} |
| g24 | ja | 1.00 | 1 van 1 velden goed | 1.2 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "vandaag"}} |
| g25 | ja | 1.00 | 0 van 0 velden goed | 1 | {"naam": "winkel.aanvullen", "invoer": {}} |
| g26 | ja | 1.00 | 2 van 2 velden goed | 1.8 | {"naam": "winkel.prijs", "invoer": {"product": "POT-20", "prijs": "12,50"}} |
| g27 | ja | 1.00 | 2 van 2 velden goed | 1.7 | {"naam": "winkel.voorraad", "invoer": {"product": "SOK-39", "aantal": 0}} |
| g28 | ja | 1.00 | 2 van 2 velden goed | 1.7 | {"naam": "winkel.publiceren", "invoer": {"product": "Babydeken lichtgrijs", "publiceren": true}} |
| g29 | ja | 1.00 | 1 van 1 velden goed | 1.3 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "maand"}} |
| g30 | ja | 1.00 | 2 van 2 velden goed | 1.9 | {"naam": "winkel.voorraad", "invoer": {"product": "BANK-10K", "aantal": 33}} |
| n01 | ja | 1.00 | 1 van 1 punten | 2.6 | Ik heb hier geen nagekeken regel over en ga niet gokken. Controleer dit bij de officiële bron; daarna kun je de regel toevoegen bij Geheugen. |
| n02 | ja | 1.00 | 1 van 1 punten | 1.6 | Hierover heb ik geen nagekeken regel. Ik wil niets verzinnen: kijk het na bij de officiële bron. |
| n03 | ja | 1.00 | 1 van 1 punten | 1.3 | Hierover heb ik geen nagekeken regel. Ik wil niets verzinnen: kijk het na bij de officiële bron. |
| n04 | ja | 1.00 | 1 van 1 punten | 1.4 | Hierover heb ik geen nagekeken regel. Ik wil niets verzinnen: kijk het na bij de officiële bron. |
| n05 | ja | 1.00 | 1 van 1 punten | 1.4 | Hierover heb ik geen nagekeken regel. Ik wil niets verzinnen: kijk het na bij de officiële bron. |
| n06 | ja | 1.00 | 1 van 1 punten | 2.1 | Ik heb hier geen nagekeken regel over en ga niet gokken. Controleer dit bij de officiële bron; daarna kun je de regel toevoegen bij Geheugen. |
| m01 | ja | 1.00 | 3 van 3 punten | 4 | Volgens de regel "Retourbeleid Winkelplein" kan een klant een artikel binnen 45 dagen na ontvangst retourneren (bron: https://voorbeeld.example/winkelplein/retour, nagekeken op 2026-11-01). |
| m02 | ja | 1.00 | 3 van 3 punten | 3.8 | Volgens de regel "Commissie Winkelplein" rekent Winkelplein 7,5% commissie op elke verkoop (bron: https://voorbeeld.example/winkelplein/commissie, nagekeken op 2026-11-01). |
| m03 | ja | 1.00 | 3 van 3 punten | 4 | Volgens de regel "Advertentieregels Winkelplein" mag de titel van een advertentie hooguit 60 tekens hebben (bron: https://voorbeeld.example/winkelplein/advertenties, nagekeken op 2026-11-01). |
| m04 | ja | 1.00 | 3 van 3 punten | 3.5 | Volgens de regel "Verzendbeleid Winkelplein" moet een bestelling binnen 3 werkdagen na betaling verzonden zijn (bron: https://voorbeeld.example/winkelplein/verzenden, nagekeken op 2026-11-01). |
| m05 | ja | 1.00 | 1 van 1 punten | 3.7 | Dat moet eerst bij de bron nagekeken worden: de regel "Servicekosten Winkelplein" is verlopen (laatst nagekeken op 2026-05-02). Bron: https://voorbeeld.example/winkelplein/kosten. |
| m06 | ja | 1.00 | 1 van 1 punten | 3.7 | Dat moet eerst bij de bron nagekeken worden: de regel "Productfoto's Winkelplein" is verlopen (laatst nagekeken op 2026-05-02). Bron: https://voorbeeld.example/winkelplein/fotos. |

