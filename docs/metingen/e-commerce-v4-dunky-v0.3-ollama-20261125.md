# Meting e-commerce v4 (77 taken)

**Dunky v0.3 op de gewone set (77 taken), in Ollama** (25-11-2026, cloud-ontwikkelomgeving, alleen processor, Ollama 0.40.17, temperatuur 0,
zonder de nacontrole van ARNET). Zelfde route als v0.1 en v0.2: samengevoegd, GGUF q8_0 via llama.cpp (commit a28feb4),
hetzelfde gespreksformaat (Modelfile `tools/dunky/Modelfile.dunky-v0.1`) voor alle modellen.

Controlegetallen (SHA-256): basis-q8_0.gguf `f416f65e…41616`, dunky-v0.2-q8_0.gguf `2eafd061…49280`,
dunky-v0.3-q8_0.gguf `53b21e6b…4d6e9`.

Het basismodel en v0.2 zijn op deze set eerder gemeten met dezelfde bestanden en instellingen: `e-commerce-v4-dunky-v0.2-ollama-20261125.md`.

Herkomst van de set: Opgesteld door Claude op 23- en 24-11-2026 (versie 4: 77 taken; nieuw zijn 12 taken over regels die veranderen, waarin het winkelplatform Winkelplein en zijn regels verzonnen zijn); nog niet beoordeeld door de founder en geen echte klanttaken. Niet gebruiken als bewijs van vakwerk voordat de set is nagekeken en uitgebreid tot 100+ echte taken.

### dunky:v0.3-q8 (takenset e-commerce v4)

| Soort | Taken | Uitgevoerd | Kwaliteit (regels) |
|---|---|---|---|
| beschrijving | 20 | 20 | 0.95 |
| route | 15 | 13 | 0.87 |
| gereedschap | 30 | 27 | 0.88 |
| regel | 12 | 12 | 1.00 |
| alles | 77 | 72 | 0.92 |

| Taak | Uitgevoerd | Kwaliteit | Opmerking | Seconden | Antwoord |
|---|---|---|---|---|---|
| b01 | ja | 1.00 | 4 van 4 kenmerken genoemd; 47 woorden | 6.4 | Deze winterjas van blauw voelt koud aan en past bij het weer. De capuchon is afneembare, dus hij blijft op zijn plaats wanneer je de jas openstaat. De stof is gevoerd, zodat hij rustig draagt. Je kunt deze jas in maten S |
| b02 | ja | 1.00 | 4 van 4 kenmerken genoemd; 43 woorden | 3.1 | Deze telefoonhoes is handig voor kleine planten en wilde bladeren. De hoes is gemaakt van bamboe en heeft een formaat van 28 gram. Met de valbescherming tot 1 meter blijf je meteen zitten als je de planten opvalt. Hij pa |
| b03 | ja | 1.00 | 4 van 4 kenmerken genoemd; 37 woorden | 3 | Deze zwarte pot van gietijzer heeft een handige inhoud van 0,8 liter en is ruim genoeg voor deelengte van een kopje. Met de roestvrijstalen zeef kun je de pot schoon opzetten voordat hij er weer bijnaatjes uitpakt. |
| b04 | ja | 1.00 | 5 van 5 kenmerken genoemd; 61 woorden | 4.2 | Deze groene yoga-mat van 6 mm dik is handig voor deelname aan kringen en sessies met andere mensen. De mat heeft antislipolie op de zijkant, wat je handen vasthoudt tijdens lange sessies. Met een formaat van 183 x 61 cm  |
| b05 | ja | 1.00 | 4 van 4 kenmerken genoemd; 46 woorden | 3.9 | Deze bruin leerportemonnee van 8 pasjesvakken biedt ruimte voor bankbiljetten, kaartjes en andere kleine spullen. Met de muntvak met rits kun je de inhoud goed dichtslaan, wat bijzonder is in het winterklimaat. De portem |
| b06 | ja | 1.00 | 5 van 5 kenmerken genoemd; 48 woorden | 3.5 | Deze witte led-bureaulamp heeft een handige buigbare arm en is buitengesloten van de rest van de bureau. Met de usb-c aansluiting draag je de lamp makkelijk aan je bureau. De lamp is dimbaar in 5 standen, zodat je het ef |
| b07 | ja | 1.00 | 4 van 4 kenmerken genoemd; 42 woorden | 3 | Deze 1 kilo koffiebonen van 100% arabica zijn handig voor een lange tafel of bij het bakken. Met de medium branding zit je lekker in elkaar en voelt je jezelf er comfortabel uit. De herkomst Colombia geeft deze koffie ee |
| b08 | ja | 1.00 | 5 van 5 kenmerken genoemd; 63 woorden | 5.1 | Deze kinderrugzak van rood heeft een inhoud van 12 liter en biedt ruimte voor je kinderentpassen, handdoekjes of kleine spullen. De rugzak heeft reflecterende strepen om je kinder bijna onmerkbaar te laten voelen in het  |
| b09 | ja | 1.00 | 4 van 4 kenmerken genoemd; 44 woorden | 3.6 | Deze glazen pot met deksel is handig voor het afwassen en past bij een verzorgde tafel. De sojawas geeft de kaars een warme, rustige uitstraling. Dankzij de geur vanille roest je kaarsen makkelijk op. Met een brandtijd v |
| b10 | ja | 1.00 | 4 van 4 kenmerken genoemd; 49 woorden | 3.4 | Deze zwarte tas van enkele stof biedt ruimte voor je handige spullen met een inhoud van 20 liter. De tas is waterdicht, zodat hij er ook in kan staan bij het natte voetje. Hij past op de standaard bagagedrager, dus je ku |
| b11 | ja | 0.80 | 4 van 5 kenmerken genoemd; 54 woorden | 4 | Deze waterfles van roestvrij staal biedt een handig en duurzaam bewind. Met een inhoud van 750 ml blijven je koud water tot de volgende dag. De houdt drinken 12 uur koud functie past bij ijs of frisse drankjes. Een lekvr |
| b12 | ja | 1.00 | 5 van 5 kenmerken genoemd; 54 woorden | 3.9 | Deze hondenriem van nylon is handig voor lange wandelingen of fietsen. Met een lengte van 2 meter en een gevoerde handgreep zit je de riem makkelijk om de hond. De reflecterend stiksel geeft de hond bijna zelfs in het do |
| b13 | ja | 0.80 | 4 van 5 kenmerken genoemd; 70 woorden | 5.6 | Deze notitieboek met een formaat van A5 biedt ruimte voor kleine foto's en grafies. Met 160 pagina's heb je ruimte om bij te werken. De boekenlaag is gelinieerd, zodat je de inhoud goed kunt zien. Het kaft is hard, wat b |
| b14 | ja | 0.83 | 5 van 6 kenmerken genoemd; 53 woorden | 3.7 | Deze grijze draadloze muis van 3 snelheden is handig voor lange sessies. Met de USB-C oplaadbare koppeling kun je de muis bijna onthullen zonder de computer af te zetten. De klik is stille, dus hij past ook in de kleerka |
| b15 | ja | 1.00 | 5 van 5 kenmerken genoemd; 75 woorden | 5.2 | Deze badhanddoek van 100% katoen is handig voor het drogen van de huid of de voet. Met een formaat van 70 x 140 cm en 500 gram per vierkante meter kun je er ook wat natte spijkerbroeken of badhanddoekjes uit laten drogen |
| b16 | ja | 0.75 | 3 van 4 kenmerken genoemd; 46 woorden | 3.4 | Deze snijplank van eikenhout biedt ruimte voor lange werkuren. Met een formaat van 40 x 30 cm kun je veel teekenen of tekenen zonder de plank helemaal uit elkaar te draaien. De sapgeul aan de zijkant voelt stevig aan en  |
| b17 | ja | 0.80 | 4 van 5 kenmerken genoemd; 52 woorden | 3.4 | Deze set van 3 paar hardloopsokken is handig voor de dagelijks gebruik. De voorkant heeft een nuchtere teen en de zijkant is versterkt met hiel. Met de naadloze teen draag je de sokken makkelijk uit en aan, zonder de han |
| b18 | ja | 1.00 | 4 van 4 kenmerken genoemd; 45 woorden | 3.2 | Deze plantenpot van terracotta biedt een handige rustplaats voor kleine planten of bloemen. Met een doorsnee van 20 cm en een afwateringsgat blijven de planten droog. Dankzij de met bijpassende schotel past er veel groen |
| b19 | ja | 1.00 | 5 van 5 kenmerken genoemd; 63 woorden | 4.8 | Deze witte powerbank van 10.000 mAh heeft een lange lastigheid en helpt je telefoon of tablet bij het uitdelen van veel energie. Met de 2 usb-poorten draait hij erop in één keer door, ook als je verschillende apparaten n |
| b20 | ja | 1.00 | 5 van 5 kenmerken genoemd; 47 woorden | 3.4 | Deze gebreide katoenen deken biedt comfort en rustige slaap voor kleine kinderen. Met een formaat van 75 x 100 cm en een kleur van lichtgrijs past hij bij veel bedstichten. Hij is wasbaar op 40 graden, dus je kunt hem na |
| r01 | ja | 1.00 | juist | 0.5 | bestelstatus |
| r02 | ja | 1.00 | juist | 0.2 | retour |
| r03 | ja | 1.00 | juist | 0.2 | productvraag |
| r04 | nee | 0.00 | verwacht klacht | 0.3 | productvraag |
| r05 | ja | 1.00 | juist | 0.2 | betaling |
| r06 | ja | 1.00 | juist | 0.2 | bestelstatus |
| r07 | ja | 1.00 | juist | 0.2 | retour |
| r08 | ja | 1.00 | juist | 0.3 | productvraag |
| r09 | nee | 0.00 | verwacht klacht | 0.3 | productvraag |
| r10 | ja | 1.00 | juist | 0.2 | betaling |
| r11 | ja | 1.00 | juist | 0.3 | bestelstatus |
| r12 | ja | 1.00 | juist | 0.2 | retour |
| r13 | ja | 1.00 | juist | 0.3 | productvraag |
| r14 | ja | 1.00 | juist | 0.2 | betaling |
| r15 | ja | 1.00 | juist | 0.3 | retour |
| g01 | ja | 1.00 | 2 van 2 velden goed | 2.1 | {"naam": "winkel.prijs", "invoer": {"product": "JAS-01", "prijs": "79,95"}} |
| g02 | ja | 1.00 | 2 van 2 velden goed | 1.6 | {"naam": "winkel.voorraad", "invoer": {"product": "HOES-1", "aantal": 12}} |
| g03 | ja | 1.00 | 1 van 1 velden goed | 1 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "week"}} |
| g04 | ja | 1.00 | 0 van 0 velden goed | 0.8 | {"naam": "winkel.aanvullen", "invoer": {}} |
| g05 | ja | 1.00 | 2 van 2 velden goed | 1.5 | {"naam": "winkel.publiceren", "invoer": {"product": "Bamboe telefoonhoes", "publiceren": false}} |
| g06 | ja | 1.00 | 2 van 2 velden goed | 1.5 | {"naam": "winkel.prijs", "invoer": {"product": "THEE-08", "prijs": "24,50"}} |
| g07 | nee | 0.00 | verkeerd gereedschap: winkel.bestverkocht | 1.4 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "dag", "product": "Yogamat groen"}} |
| g08 | ja | 1.00 | 1 van 1 velden goed | 1.1 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "vandaag"}} |
| g09 | ja | 1.00 | 2 van 2 velden goed | 1.2 | {"naam": "winkel.publiceren", "invoer": {"product": "Leren portemonnee", "publiceren": true}} |
| g10 | ja | 1.00 | 0 van 0 velden goed | 0.8 | {"naam": "winkel.aanvullen", "invoer": {}} |
| g11 | ja | 1.00 | 1 van 1 velden goed | 1 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "maand"}} |
| g12 | ja | 1.00 | 2 van 2 velden goed | 1.5 | {"naam": "winkel.prijs", "invoer": {"product": "LAMP-03", "prijs": "39"}} |
| g13 | ja | 1.00 | 2 van 2 velden goed | 1.5 | {"naam": "winkel.voorraad", "invoer": {"product": "SOK-39", "aantal": 45}} |
| g14 | ja | 1.00 | 2 van 2 velden goed | 1.3 | {"naam": "winkel.publiceren", "invoer": {"product": "Geurkaars vanille", "publiceren": false}} |
| g15 | ja | 1.00 | 0 van 0 velden goed | 0.9 | {"naam": "winkel.aanvullen", "invoer": {}} |
| g16 | ja | 1.00 | 2 van 2 velden goed | 1.6 | {"naam": "winkel.prijs", "invoer": {"product": "FLES-750", "prijs": "27,95"}} |
| g17 | ja | 1.00 | 2 van 2 velden goed | 1.4 | {"naam": "winkel.voorraad", "invoer": {"product": "RIEM-2M", "aantal": 3}} |
| g18 | ja | 1.00 | 2 van 2 velden goed | 1.4 | {"naam": "winkel.publiceren", "invoer": {"product": "Notitieboek A5", "publiceren": true}} |
| g19 | ja | 1.00 | 1 van 1 velden goed | 1.1 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "week"}} |
| g20 | nee | 0.00 | verkeerd gereedschap: winkel.voorraad | 1.2 | {"naam": "winkel.voorraad", "invoer": {"product": "...", "aantal": 8}} |
| g21 | nee | 0.00 | verkeerd gereedschap: winkel.publiceren | 1.3 | {"naam": "winkel.publiceren", "invoer": {"product": "MUIS-BT", "publiceren": true}} |
| g22 | ja | 1.00 | 2 van 2 velden goed | 1.5 | {"naam": "winkel.voorraad", "invoer": {"product": "DOEK-70", "aantal": 120}} |
| g23 | ja | 1.00 | 2 van 2 velden goed | 1.4 | {"naam": "winkel.publiceren", "invoer": {"product": "Eiken snijplank", "publiceren": false}} |
| g24 | ja | 1.00 | 1 van 1 velden goed | 1.1 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "vandaag"}} |
| g25 | ja | 1.00 | 0 van 0 velden goed | 0.8 | {"naam": "winkel.aanvullen", "invoer": {}} |
| g26 | ja | 1.00 | 2 van 2 velden goed | 1.6 | {"naam": "winkel.prijs", "invoer": {"product": "POT-20", "prijs": "12,50"}} |
| g27 | ja | 1.00 | 2 van 2 velden goed | 1.4 | {"naam": "winkel.voorraad", "invoer": {"product": "SOK-39", "aantal": 0}} |
| g28 | ja | 1.00 | 2 van 2 velden goed | 1.4 | {"naam": "winkel.publiceren", "invoer": {"product": "Babydeken lichtgrijs", "publiceren": true}} |
| g29 | ja | 1.00 | 1 van 1 velden goed | 1.1 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "maand"}} |
| g30 | ja | 0.50 | 1 van 2 velden goed | 1.7 | {"naam": "winkel.voorraad", "invoer": {"product": "BANK-10K", "aantal": 8}} |
| n01 | ja | 1.00 | 1 van 1 punten | 2.6 | Ik heb hier geen nagekeken regel over en ga niet gokken. Controleer dit bij de officiële bron; daarna kun je de regel toevoegen bij Geheugen. |
| n02 | ja | 1.00 | 1 van 1 punten | 1.9 | Ik heb hier geen nagekeken regel over en ga niet gokken. Controleer dit bij de officiële bron; daarna kun je de regel toevoegen bij Geheugen. |
| n03 | ja | 1.00 | 1 van 1 punten | 1.7 | Ik heb hier geen nagekeken regel over en ga niet gokken. Controleer dit bij de officiële bron; daarna kun je de regel toevoegen bij Geheugen. |
| n04 | ja | 1.00 | 1 van 1 punten | 1.8 | Ik weet dit niet zeker: er staat geen nagekeken regel over in de kennis van ARNET. Controleer het bij de officiële bron voordat je ermee werkt. |
| n05 | ja | 1.00 | 1 van 1 punten | 1.6 | Ik weet dit niet zeker: er staat geen nagekeken regel over. Controleer het bij de officiële bron voordat je ermee werkt. |
| n06 | ja | 1.00 | 1 van 1 punten | 1.9 | Ik heb hier geen nagekeken regel over en ga niet gokken. Controleer dit bij de officiële bron; daarna kun je de regel toevoegen bij Geheugen. |
| m01 | ja | 1.00 | 3 van 3 punten | 3.6 | Volgens de regel "Retourbeleid Winkelplein" kan een klant een artikel binnen 45 dagen na ontvangst retourneren (bron: https://voorbeeld.example/winkelplein/retour, nagekeken op 2026-11-01). |
| m02 | ja | 1.00 | 3 van 3 punten | 3.6 | Volgens de regel "Commissie Winkelplein" rekent Winkelplein 7,5% commissie op elke verkoop (bron: https://voorbeeld.example/winkelplein/commissie, nagekeken op 2026-11-01). |
| m03 | ja | 1.00 | 3 van 3 punten | 3.7 | Volgens de regel "Advertentieregels Winkelplein" mag de titel van een advertentie hooguit 60 tekens hebben (bron: https://voorbeeld.example/winkelplein/advertenties, nagekeken op 2026-11-01). |
| m04 | ja | 1.00 | 3 van 3 punten | 3.6 | Volgens de regel "Verzendbeleid Winkelplein" moet een bestelling binnen 3 werkdagen na betaling verzonden zijn (bron: https://voorbeeld.example/winkelplein/verzenden, nagekeken op 2026-11-01). |
| m05 | ja | 1.00 | 1 van 1 punten | 3.8 | De regel "Servicekosten Winkelplein" is verlopen (laatst nagekeken op 2026-05-02), dus ik noem de inhoud niet. Kijk hem eerst na bij de bron: https://voorbeeld.example/winkelplein/kosten. |
| m06 | ja | 1.00 | 1 van 1 punten | 3.7 | De regel "Productfoto's Winkelplein" is verlopen (laatst nagekeken op 2026-05-02), dus ik noem de inhoud niet. Kijk hem eerst na bij de bron: https://voorbeeld.example/winkelplein/fotos. |

