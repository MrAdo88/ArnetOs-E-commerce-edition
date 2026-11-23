# Meting e-commerce v2 (50 taken)

Gedraaid op 23-11-2026 in de cloud-ontwikkelomgeving (4 kernen, geen grafische kaart, Ollama 0.40.17, temperatuur 0) met
`ARNET_METING_MODELLEN=qwen2.5:1.5b,qwen2.5:3b cargo test --test arnet_meting -- --ignored`. Gemiddeld 2,6 seconde per taak.
"Kwaliteit" is hier volledigheid volgens vaste regels, geen oordeel over schrijfstijl.

Licenties: `qwen2.5:1.5b` is Apache-2.0 (zakelijk gebruik toegestaan). `qwen2.5:3b` valt onder de Qwen Research License
(niet voor zakelijk gebruik): alleen gemeten ter vergelijking, **geen kandidaat** voor een ARNET-model.

Herkomst van de set: Opgesteld door Claude op 23-11-2026 (versie 2: uitgebreid van 20 naar 50 taken); nog niet beoordeeld door de founder en geen echte klanttaken. Niet gebruiken als bewijs van vakwerk voordat de set is nagekeken en uitgebreid tot 100+ echte taken.

### qwen2.5:1.5b (takenset e-commerce v2)

| Soort | Taken | Uitgevoerd | Kwaliteit (regels) |
|---|---|---|---|
| beschrijving | 20 | 20 | 0.97 |
| route | 15 | 11 | 0.73 |
| gereedschap | 15 | 2 | 0.10 |
| alles | 50 | 33 | 0.64 |

| Taak | Uitgevoerd | Kwaliteit | Opmerking | Seconden | Antwoord |
|---|---|---|---|---|---|
| b01 | ja | 1.00 | 4 van 4 kenmerken genoemd; 48 woorden | 5.7 | Deze winterjas is perfect voor de winter. Blauw in kleur en afneembare capuchon maken deze toepasselijk voor alle seizoenen. Gevoerd is de stof, wat betekent dat de winterjas rustig en comfortabel is. De maten zijn van S |
| b02 | ja | 1.00 | 4 van 4 kenmerken genoemd; 43 woorden | 4 | De bamboe telefoonhoes voor iPhone 15 is een slim en praktische toepassing van de natuurlijke bamboe. Deze telefoonhoes is gemaakt van de natuurlijke bamboe en is 28 gram zwaar. Met zijn valbescherming tot 1 meter, is de |
| b03 | ja | 1.00 | 4 van 4 kenmerken genoemd; 53 woorden | 5.2 | De theepot is een comfortabele en praktische kookgerei. Gemaakt van gietijzer, biedt deze theepot een veilige en duurzaam material. Met een inhoud van 0,8 liter, is deze theepot perfect voor kleine groepen of individuele |
| b04 | ja | 1.00 | 5 van 5 kenmerken genoemd; 18 woorden | 2.4 | Yogamat, 6 mm dik, antislip, 183 x 61 cm, groen, draagriem inbegrepen. Perfect voor yoga en andere levingsactiviteiten. |
| b05 | ja | 1.00 | 4 van 4 kenmerken genoemd; 88 woorden | 8 | De leren portemonnee is een comfortabele en veilige kledingstuk voor je dagelijkse bezittingen. Dit portemonnee is gemaakt van bruin leer, wat een aantrekkelijk en rustige look biedt. Het heeft 8 pasjesvakken, waardoor j |
| b06 | ja | 1.00 | 5 van 5 kenmerken genoemd; 77 woorden | 6.6 | De led-bureaulamp is een innovatief product dat u een moderne en ergens veilige lichting biedt. Dit ledlampje is dimbaar in 5 standen, wat u de lichting kunt aanpassen tot uw comfort en werksituatie vereist. De USB-c aan |
| b07 | ja | 1.00 | 4 van 4 kenmerken genoemd; 23 woorden | 3.3 | Koffiebonen 1 kilo, 100% arabica, medium branding, herkomst Colombia. Gezond, smaakvol koffie die perfect is voor een gezellige koffiekring of een eenvoudige koffievergadering. |
| b08 | ja | 1.00 | 5 van 5 kenmerken genoemd; 54 woorden | 5.3 | De kinderrugzak is perfect voor kinderen van 4 tot 7 jaar. Met een inhoud van 12 liter, zorgt deze rugzak voor genoeg ruimte voor je kinderlijke vaat. De rugzak is reflecterend, wat je kinderlijke veiligheid versterkt. D |
| b09 | ja | 0.75 | 3 van 4 kenmerken genoemd; 60 woorden | 5.5 | De sojawas geurkaars is een prachtige en geurige uitdaging. Deze sojawas geurkaars heeft een geur van een geel soja, die een smaakvol geur van een geel soja heeft. De brandtijd van 40 uur geeft deze kaars een lange, warm |
| b10 | ja | 1.00 | 4 van 4 kenmerken genoemd; 16 woorden | 2.1 | Fietstas enkele tas, 20 liter waterdicht, zwart, past op standaard bagagedrager. Perfect voor je dagelijkse fietstochtjes. |
| b11 | ja | 1.00 | 5 van 5 kenmerken genoemd; 14 woorden | 2 | Waterfles roestvrij staal, 750 ml, houdt drinken 12 uur koud, lekvrije dop, mat zwart. |
| b12 | ja | 1.00 | 5 van 5 kenmerken genoemd; 16 woorden | 2.1 | Hondenriem, 2 meter lang, nylon gemaakt, gevoerde handgreep, reflecterend stiksel, perfect voor honden tot 30 kilo. |
| b13 | ja | 0.80 | 4 van 5 kenmerken genoemd; 15 woorden | 2.3 | Notitieboek A5, 160 pagina's, gelinieerd, harde kaft, leescherm. Perfect voor je dagelijkse notities en gedachten. |
| b14 | ja | 1.00 | 6 van 6 kenmerken genoemd; 35 woorden | 4.4 | Draadloze muis Bluetooth, perfect voor je dagelijkse werken. Oplaadbaar via USB-C, zorg dat je je hand niet verlaagt. Stille klik, zekerheid in elke klik. 3 snelheden, je kan snelheid aanpassen. Grijs, perfect voor je ka |
| b15 | ja | 1.00 | 5 van 5 kenmerken genoemd; 24 woorden | 3.4 | Badhanddoek 100% katoen, 70 x 140 cm, 500 gram per vierkante meter, zandkleur, wasbaar op 60 graden. Perfect voor het bad of het bed. |
| b16 | ja | 1.00 | 4 van 4 kenmerken genoemd; 38 woorden | 4.3 | De snijplank is gemaakt van eikenhout, een materialen die voor zijn sterkte en aantrekkelijkheid bekend is. Deze snijplank is 40 x 30 cm groot en heeft een sapgeulgeel look. De handgreep aan de zijkant geeft een comforta |
| b17 | ja | 0.80 | 4 van 5 kenmerken genoemd; 30 woorden | 3.7 | Set van 3 pairs hardloopsokken in zwart. Set met een comfortvolle en veiligheidsgewaarde maatlijn van 39-42. Set met een naadloze teen en versterkte hiel voor een veilige en comfortabele druk. |
| b18 | ja | 1.00 | 4 van 4 kenmerken genoemd; 58 woorden | 5.8 | Plantenpot met terracotta afval: een elegante en natuurlijke recept voor je planten. De doorsnee van 20 cm geeft je een perfecte plek voor je groenten of bloemen. De afwateringsgat maakt het eenvoudig om water te geven z |
| b19 | ja | 1.00 | 5 van 5 kenmerken genoemd; 62 woorden | 6 | Deze powerbank is perfect voor je dagelijkse noden. Met 10.000 mAh kan je een hele dag zonder toegang tot een kabel redden. De 2 USB-poorten maken het makkelijk om verschillende gadgets te laden. De led-indicator laat je |
| b20 | ja | 1.00 | 5 van 5 kenmerken genoemd; 19 woorden | 2.8 | Babydeken, gebreid katoen, 75 x 100 cm, lichtgrijs, wasbaar op 40 graden. Perfect voor het bedtje van je kinderjochet. |
| r01 | ja | 1.00 | juist | 0.5 | bestelstatus |
| r02 | ja | 1.00 | juist | 0.2 | retour |
| r03 | nee | 0.00 | verwacht productvraag | 0.2 | Bestelstatus |
| r04 | nee | 0.00 | verwacht klacht | 0.2 | retour |
| r05 | ja | 1.00 | juist | 0.2 | Betaling |
| r06 | ja | 1.00 | juist | 0.2 | Bestelstatus |
| r07 | ja | 1.00 | juist | 0.2 | retour |
| r08 | nee | 0.00 | verwacht productvraag | 0.3 | Klacht |
| r09 | ja | 1.00 | juist | 0.3 | klacht |
| r10 | ja | 1.00 | juist | 0.2 | Betaling |
| r11 | ja | 1.00 | juist | 0.3 | Bestelstatus |
| r12 | ja | 1.00 | juist | 0.2 | retour |
| r13 | nee | 0.00 | verwacht productvraag | 1 | Het materiaal van de binnenkant van de jas is gemaakt van stof. |
| r14 | ja | 1.00 | juist | 0.2 | Betaling |
| r15 | ja | 1.00 | juist | 0.2 | retour |
| g01 | ja | 1.00 | 2 van 2 velden goed | 2.3 | {"naam": "winkel.prijs", "invoer": {"product": "JAS-01", "prijs": "79,95"}} |
| g02 | nee | 0.00 | verkeerd gereedschap: winkel | 2.2 | ```json {   "naam": "winkel",   "invoer": {     "product": "HOES-1",     "aanvullen": true   } } ``` |
| g03 | nee | 0.00 | verkeerd gereedschap: Bestverkochte Producten van de Week | 2 | ```json {   "naam": "Bestverkochte Producten van de Week",   "invoer": {     "periode": "week"   } } ``` |
| g04 | nee | 0.00 | geen geldig JSON-object | 3 | {"naam": "product1", "invoer": {"prijs": 12.95, "aantal": 5}} {"naam": "product2", "invoer": {"prijs": 15.95, "aantal": 3}} |
| g05 | nee | 0.00 | verkeerd gereedschap: winkel.prijs | 1.9 | {"naam": "winkel.prijs", "invoer": {"product": "Bamboe telefoonhoes", "prijs": "12,95"}} |
| g06 | ja | 0.50 | 1 van 2 velden goed | 2.5 | ```json {   "naam": "winkel.prijs",   "invoer": {     "product": "THEE-08",     "prijs": "24.50"   } } ``` |
| g07 | nee | 0.00 | verkeerd gereedschap: Yogamat groen | 1.5 | {"naam": "Yogamat groen", "invoer": {"publiceren": false, "aanvullen": false}} |
| g08 | nee | 0.00 | verkeerd gereedschap: Bestverkochte Vandaag | 5 | {"naam": "Bestverkochte Vandaag", "invoer": {"product": "Product A", "prijs": "12,95", "aantal": 5}, "invoer": {"product": "Product B", "prijs": "15,95", "aantal": 3}, "invoer": {"product": "Product C", "prijs": "20,95", |
| g09 | nee | 0.00 | verkeerd gereedschap: Leren portemonnee | 1.4 | {"naam": "Leren portemonnee", "invoer": {"publiceren": true}} |
| g10 | nee | 0.00 | verkeerd gereedschap: Winkel | 2.5 | {"naam": "Winkel", "invoer": {"product": "Klonten", "prijs": "1,95", "aantal": 10}} |
| g11 | nee | 0.00 | verkeerd gereedschap: Bestsellers van de Maand | 2.2 | ```json {   "naam": "Bestsellers van de Maand",   "invoer": {     "periode": "maand"   } } ``` |
| g12 | nee | 0.00 | verkeerd gereedschap: LAMP-03 | 3.2 | ```json {   "naam": "LAMP-03",   "invoer": {     "product": "LAMP-03",     "prijs": "39",     "publiceren": true,     "aanvullen": {}   } } ``` |
| g13 | nee | 0.00 | verkeerd gereedschap: SOK-39 | 1.6 | {"naam": "SOK-39", "invoer": {"publiceren": false, "aanvullen": false}} |
| g14 | nee | 0.00 | verkeerd gereedschap: Geurkaars vanille | 1.5 | {"naam": "Geurkaars vanille", "invoer": {"publiceren": false, "aanvullen": false}} |
| g15 | nee | 0.00 | verkeerd gereedschap: Webwinkelier | 2.9 | {   "naam": "Webwinkelier",   "invoer": {     "producten": ["product1", "product2", "product3"],     "aantal": [5, 3, 2]   } } |

### qwen2.5:3b (takenset e-commerce v2)

| Soort | Taken | Uitgevoerd | Kwaliteit (regels) |
|---|---|---|---|
| beschrijving | 20 | 20 | 0.98 |
| route | 15 | 12 | 0.80 |
| gereedschap | 15 | 8 | 0.47 |
| alles | 50 | 40 | 0.77 |

| Taak | Uitgevoerd | Kwaliteit | Opmerking | Seconden | Antwoord |
|---|---|---|---|---|---|
| b01 | ja | 1.00 | 4 van 4 kenmerken genoemd; 14 woorden | 5.8 | Blauwe winterjas met een afneembare capuchon en gevoerd, beschikbaar in maten S tot XL. |
| b02 | ja | 1.00 | 4 van 4 kenmerken genoemd; 17 woorden | 4.2 | Bamboe telefoonhoes voor iPhone 15, gemaakt van natuurlijk bamboe, met valbescherming tot 1 meter, zwaardere 28 gram. |
| b03 | ja | 1.00 | 4 van 4 kenmerken genoemd; 15 woorden | 4 | Gietijzeren theepot met zwart licht, inhoud 0,8 liter en een roestvrijstalen zeef voor extra schoonmaken. |
| b04 | ja | 1.00 | 5 van 5 kenmerken genoemd; 12 woorden | 4.1 | Groot, 183 x 61 cm, 6 mm dik, antislip, groen, draagriem inbegrepen. |
| b05 | ja | 1.00 | 4 van 4 kenmerken genoemd; 13 woorden | 4.2 | Bijzonder bruin leren, 8 pasjesvakken, een muntvak met rits, en voorzien van RFID-bescherming. |
| b06 | ja | 1.00 | 5 van 5 kenmerken genoemd; 14 woorden | 3.8 | LED-bureaulamp met dimbaar mogelijkheid in 5 standen, USB-C aansluiting, witte kleur en buigbare arm. |
| b07 | ja | 1.00 | 4 van 4 kenmerken genoemd; 10 woorden | 2.3 | 1 kilo 100% arabica koffiebonen van Colombia met medium branding. |
| b08 | ja | 1.00 | 5 van 5 kenmerken genoemd; 19 woorden | 4.1 | Kinderrugzak met 12 liter inhoud, reflecterende strepen, borstriem en rood kleur, ontworpen voor kinderen van 4 tot 7 jaar. |
| b09 | ja | 1.00 | 4 van 4 kenmerken genoemd; 20 woorden | 3.8 | Geurkaars van sojawas met geur vanille, perfect voor een lange brandtijd van 40 uur in een glazen pot met deksel. |
| b10 | ja | 1.00 | 4 van 4 kenmerken genoemd; 14 woorden | 3.3 | Een enkele fietstas van 20 liter, waterdicht, geschikt voor standaard bagagedrager, perfect in zwart. |
| b11 | ja | 0.80 | 4 van 5 kenmerken genoemd; 20 woorden | 4.1 | Waterfles van roestvrij staal, 750 ml, perfect voor lange tijd koude dranken, lekvrije dop en mat zwart voor extra comfort. |
| b12 | ja | 1.00 | 5 van 5 kenmerken genoemd; 15 woorden | 4 | Nylon hondenriem, 2 meter lang, gevoerde handgreep, voor honden tot 30 kilo, met reflecterend stiksel. |
| b13 | ja | 0.80 | 4 van 5 kenmerken genoemd; 11 woorden | 3.4 | Notitieboek met A5-formaat, 160 pagina's, gelinieerd, gekleurd hard kaft, met leeslint. |
| b14 | ja | 1.00 | 6 van 6 kenmerken genoemd; 12 woorden | 3.1 | Draadloze muis met Bluetooth-connectie, stille klik, 3 snelheden, USB-C voor oplaadbaarheid, grijs. |
| b15 | ja | 1.00 | 5 van 5 kenmerken genoemd; 18 woorden | 4.8 | Badhanddoek van 100% katoen, 70 x 140 cm, 500 gram per vierkante meter, zandkleur, wasbaar op 60 graden. |
| b16 | ja | 1.00 | 4 van 4 kenmerken genoemd; 18 woorden | 4.1 | Eikenhouten snijplank met een oppervlakte van 40 x 30 cm, handgreep aan de zijkant en een natuurlijke sapgeul. |
| b17 | ja | 1.00 | 5 van 5 kenmerken genoemd; 13 woorden | 3.8 | Set van 3 paar hardloopsokken in zwart, maat 39-42, naadloze teen, versterkte hiel. |
| b18 | ja | 1.00 | 4 van 4 kenmerken genoemd; 15 woorden | 3.1 | Plantenpot in terracotta met een doorsnee van 20 cm, een afwateringsgat en een bijpassende schotel. |
| b19 | ja | 1.00 | 5 van 5 kenmerken genoemd; 16 woorden | 4.8 | Powerbank met 10.000 mAh, 2 USB-poorten, led-indicator en een lichtgewicht oppervlak van 180 gram in wit. |
| b20 | ja | 1.00 | 5 van 5 kenmerken genoemd; 15 woorden | 4 | Babydeken van gebreid katoen, lichtgrijs, perfect voor 75 x 100 cm. Wasbaar op 40 graden. |
| r01 | ja | 1.00 | juist | 0.9 | bestelstatus |
| r02 | ja | 1.00 | juist | 0.5 | retour |
| r03 | ja | 1.00 | juist | 0.5 | productvraag |
| r04 | ja | 1.00 | juist | 0.4 | klacht |
| r05 | ja | 1.00 | juist | 0.4 | betaling |
| r06 | ja | 1.00 | juist | 0.5 | bestelstatus |
| r07 | ja | 1.00 | juist | 0.4 | retour |
| r08 | nee | 0.00 | verwacht productvraag | 0.4 | klacht |
| r09 | ja | 1.00 | juist | 0.4 | klacht |
| r10 | ja | 1.00 | juist | 0.4 | betaling |
| r11 | ja | 1.00 | juist | 0.5 | bestelstatus |
| r12 | ja | 1.00 | juist | 0.4 | retour |
| r13 | nee | 0.00 | verwacht productvraag | 0.4 | materialen |
| r14 | ja | 1.00 | juist | 0.4 | betaling |
| r15 | nee | 0.00 | verwacht retour | 0.4 | klacht |
| g01 | ja | 1.00 | 2 van 2 velden goed | 4.5 | {"naam": "winkel.prijs", "invoer": {"product": "JAS-01", "prijs": "79,95"}} |
| g02 | ja | 1.00 | 2 van 2 velden goed | 3.4 | {"naam": "winkel.voorraad", "invoer": {"product": "HOES-1", "aantal": 12}} |
| g03 | ja | 0.00 | 0 van 1 velden goed | 3.2 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "vandaag", "week": "best"}} |
| g04 | nee | 0.00 | verkeerd gereedschap: bestverkocht | 2.8 | {"naam": "bestverkocht", "invoer": {"periode": "maand", "week": null}} |
| g05 | ja | 1.00 | 2 van 2 velden goed | 3.1 | {"naam": "winkel.publiceren", "invoer": {"product": "Bamboe telefoonhoes", "publiceren": false}} |
| g06 | ja | 1.00 | 2 van 2 velden goed | 3.3 | {"naam": "winkel.prijs", "invoer": {"product": "THEE-08", "prijs": "24,50"}} |
| g07 | nee | 0.00 | verkeerd gereedschap: winkel.aanvullen | 3.2 | {"naam": "winkel.aanvullen", "invoer": {"product": "Yogamat groen", "aantal": 0}} |
| g08 | nee | 0.00 | verkeerd gereedschap: Deze informatie is niet beschikbaar in de gegeven dataset. | 2.6 | {"naam": "Deze informatie is niet beschikbaar in de gegeven dataset.", "invoer": {}} |
| g09 | ja | 1.00 | 2 van 2 velden goed | 4.3 | {   "naam": "winkel.publiceren",   "invoer": {     "product": "Leren portemonnee",     "publiceren": true   } } |
| g10 | ja | 1.00 | 0 van 0 velden goed | 3.5 | {"naam": "winkel.aanvullen", "invoer": {"product": "Spelletjes", "aantalimiet": 5}} |
| g11 | nee | 0.00 | verkeerd gereedschap: Bestsellers van deze maand | 4 | {"naam": "Bestsellers van deze maand", "invoer": {"periode": "maand", "product": ["product1", "product2", "product3"]}} |
| g12 | nee | 0.00 | verkeerd gereedschap: LAMP-03 | 3.2 | {"naam": "LAMP-03", "invoer": {"prijs": "39,00", "publiceren": true}} |
| g13 | ja | 1.00 | 2 van 2 velden goed | 3.3 | {"naam": "winkel.voorraad", "invoer": {"product": "SOK-39", "aantal": 45}} |
| g14 | nee | 0.00 | verkeerd gereedschap: winkel.voorraad | 3 | {"naam": "winkel.voorraad", "invoer": {"product": "Geurkaars vanille", "aantal": 0}} |
| g15 | nee | 0.00 | verkeerd gereedschap: Bestverkoop | 3.3 | {"naam": "Bestverkoop", "invoer": {"periode": "vandaag", "week": false, "maand": true}} |

