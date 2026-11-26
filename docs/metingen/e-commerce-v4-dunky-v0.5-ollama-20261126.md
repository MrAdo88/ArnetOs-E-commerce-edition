# Meting e-commerce v4 (77 taken)

**Dunky v0.5 op de gewone set (77 taken), in Ollama** (26-11-2026, cloud-ontwikkelomgeving, alleen processor, Ollama 0.40.17, temperatuur 0,
zonder de nacontrole van ARNET). Zelfde route als v0.1 tot v0.4: samengevoegd, GGUF q8_0 via llama.cpp (commit a28feb4),
hetzelfde gespreksformaat (Modelfile `tools/dunky/Modelfile.dunky-v0.1`) voor alle modellen.

Controlegetallen (SHA-256): dunky-v0.5-q8_0.gguf `11fad721…eb9a3`.

Vergelijk met het basismodel (44 van 77; beschrijvingen 20 en 0,89) in `e-commerce-v4-dunky-v0.1-ollama-20261125.md`.
Uitkomst (B318): de uitbrengregel is gehaald op deze set en op de aparte set versie 3; uitbrengen vraagt apart akkoord.

**Let op:** de gereedschapsvoorbeelden van v0.5 zijn gericht op fouten die v0.4 op déze set maakte (actie- en kortingsprijs,
voorraad naar nul, inkooplijst). De score op gereedschap hier is daardoor minder betrouwbaar dan die op de aparte set.

Herkomst van de set: Opgesteld door Claude op 23- en 24-11-2026 (versie 4: 77 taken; nieuw zijn 12 taken over regels die veranderen, waarin het winkelplatform Winkelplein en zijn regels verzonnen zijn); nog niet beoordeeld door de founder en geen echte klanttaken. Niet gebruiken als bewijs van vakwerk voordat de set is nagekeken en uitgebreid tot 100+ echte taken.

### dunky:v0.5-q8 (takenset e-commerce v4)

| Soort | Taken | Uitgevoerd | Kwaliteit (regels) |
|---|---|---|---|
| beschrijving | 20 | 20 | 0.91 |
| route | 15 | 15 | 1.00 |
| gereedschap | 30 | 28 | 0.93 |
| regel | 12 | 12 | 1.00 |
| alles | 77 | 75 | 0.95 |

| Taak | Uitgevoerd | Kwaliteit | Opmerking | Seconden | Antwoord |
|---|---|---|---|---|---|
| b01 | ja | 0.75 | 3 van 4 kenmerken genoemd; 42 woorden | 5.2 | Deze winterjas in blauw heeft een afneembare capuchon die je kunt wapperen om de lucht weg te duwen. De maten van S tot en met XL passen op elk gewichtsgebeurtenis, dus je kunt er ook bij het eten mee naar bed gaan. |
| b02 | ja | 1.00 | 4 van 4 kenmerken genoemd; 49 woorden | 3.7 | Deze telefoonhoes is geschikt voor je iPhone 15 en is gemaakt van bamboe, zodat hij niet elektrisch last lijkt te hebben. Met 28 gram weet hij ook bij de hand in je tas of zakje. Hij biedt valbescherming tot 1 meter, dus |
| b03 | ja | 1.00 | 4 van 4 kenmerken genoemd; 37 woorden | 2.7 | Deze zwarte theepot van gietijzer heeft een inhoud van 0,8 liter en is mooi uitgevoerd. Met de roestvrijste zeef kan je de thee in één keer helemaal leeg halen zonder dat hij op de vloer blijft staan. |
| b04 | ja | 1.00 | 5 van 5 kenmerken genoemd; 41 woorden | 3.2 | Deze groene yogamat is 6 mm dik en antislip, zodat hij niet losspringt tijdens de slappe hand. Met een formaat van 183 x 61 cm is hij ruim genoeg voor veel mensen. De draagriem inbegrepen geeft je hem een comfortabele ho |
| b05 | ja | 1.00 | 4 van 4 kenmerken genoemd; 52 woorden | 4.1 | Deze leren portemonnee van bruin leer biedt ruimte voor een paar bankbiljetten en kleine spullen. Met 8 pasjesvakken heb je alles bij de hand, zowel geld als kaart. De muntvak met rits geeft je bankbiljetten een mooie, g |
| b06 | ja | 0.80 | 4 van 5 kenmerken genoemd; 68 woorden | 4.4 | Deze led-bureaulamp is handig voor je werkplek met een witte kleur. Met de dimmer kan hij op elk van 5 standen aan en af, dus je kunt hem ook gebruiken in het donker of bij veel licht. Hij heeft een usb-c aansluiting, zo |
| b07 | ja | 1.00 | 4 van 4 kenmerken genoemd; 31 woorden | 2.4 | Deze 1 kilo van koffiebonen is een uitgebreidere versie van de klassieke medium branding. Hij komt van Colombia en is 100% arabica, zodat hij smaakt als eerste koffie van de dag. |
| b08 | ja | 1.00 | 5 van 5 kenmerken genoemd; 37 woorden | 3 | Deze kinderrugzak van rood heeft een inhoud van 12 liter en biedt de veiligheid van reflecterende strepen. De borstriem zorgt voor comfortabele druk op je kinderschouder, en hij is geschikt voor kinderen vanaf 4 tot 7 ja |
| b09 | ja | 0.75 | 3 van 4 kenmerken genoemd; 39 woorden | 3.1 | Deze geurkaars brengt een warme, zachte geur van geurwasser en vanille naar huis. De brandtijd is 40 uur, genoeg voor een paar avonturen in de winterkamer. De glazen pot met deksel laat je kaas ook op tafel erop schuiven |
| b10 | ja | 0.75 | 3 van 4 kenmerken genoemd; 32 woorden | 2.6 | Deze zwarte enkele tas van 20 liter is waterdicht en past op standaard baggedrager. Met een ruimte voor je koffie, thee en eten kunt je de dag doorheen meegaan met deze fietstas. |
| b11 | ja | 0.60 | 3 van 5 kenmerken genoemd; 38 woorden | 2.8 | Deze waterfles van roestvrij staal biedt een fijne drank meteen weer koud. Met 750 ml is hij ruim genoeg voor een hele dag. De lekvrije dop zorgt dat de inhoud niet te nat wordt, ook in het winterlucht. |
| b12 | ja | 1.00 | 5 van 5 kenmerken genoemd; 46 woorden | 3.4 | Deze hondriem van nylon is ruim genoeg voor een kleine toren en heeft een gevoerde handgreep om de knieën te beschermen. De riem is 2 meter lang en reflecterend, zodat je hem makkelijk kunt vinden in diep schemering. Hij |
| b13 | ja | 1.00 | 5 van 5 kenmerken genoemd; 44 woorden | 3.7 | Deze notitieboek van formaat A5 biedt ruimte voor je dagelijks agenda en je werkbelangstellingen met 160 pagina's. Het boek is gelinieerd en heeft een harde kaft, zodat je je ingebreide woorden niet mee kunt nemen. Je ka |
| b14 | ja | 0.50 | 3 van 6 kenmerken genoemd; 43 woorden | 2.9 | Deze draadloze muis met een blauw kleur is handig voor je computer of tablet. Met de USB-C-laag kan hij opgehaald worden, dus je kunt hem ook gebruiken in het werkplekseiland. Hij heeft 3 snelheden en zit stille aan, dus |
| b15 | ja | 1.00 | 5 van 5 kenmerken genoemd; 48 woorden | 3.9 | Deze badhanddoek van 100% katoen is handig voor het voeteneind en de bank. Met een formaat van 70 x 140 cm en 500 gram per vierkante meter is hij zacht en fijn, perfect om te wasbaar op 60 graden. Een zandkleurige handdo |
| b16 | ja | 1.00 | 4 van 4 kenmerken genoemd; 42 woorden | 3.2 | Deze snijplank van eikenhout biedt een ruim, handige plek voor je werk in huis. Met 40 x 30 cm is hij groot genoeg om ook grote bladeren te snijden. De sapgeul aan de zijkant geeft je handgreep en houdt de plank licht. |
| b17 | ja | 1.00 | 5 van 5 kenmerken genoemd; 42 woorden | 2.9 | Deze set van 3 paar hardloopsokken in zwarte stof geeft je voetballen een sportieve uitstraling. De maat is 39-42 en de teen is naadloos, zodat hij niet te nat wordt. Met de versterkte hiel trek je je sokken makkelijk op |
| b18 | ja | 1.00 | 4 van 4 kenmerken genoemd; 41 woorden | 2.9 | Deze plantenpot van terracotta biedt een natuurlijke uitstraling in je tuin of keuken. Met een doorsnee van 20 cm is hij ruim genoeg voor een paar kleine bomen en bladeren. Het afwateringsgat maakt het bewassen makkelijk |
| b19 | ja | 1.00 | 5 van 5 kenmerken genoemd; 39 woorden | 2.7 | Deze witte powerbank van 10.000 mAh heeft een lichte massa van 180 gram en is handig voor je telefoon of tablet. Met de 2 usb-poorten kan hij je elektronica goed meevoeren, ook in het donker met de led-indicator aan. |
| b20 | ja | 1.00 | 5 van 5 kenmerken genoemd; 58 woorden | 3.9 | Deze gebreid katoenen deken is ruim en comfortabel voor kleine slippers of een baby die nog niet kan lopen. Met 75 x 100 cm heeft hij veel ruimte om te wikkelen, zodat je kind er ook lekker op kan klauteren. Hij is licht |
| r01 | ja | 1.00 | juist | 0.5 | bestelstatus |
| r02 | ja | 1.00 | juist | 0.2 | retour |
| r03 | ja | 1.00 | juist | 0.2 | productvraag |
| r04 | ja | 1.00 | juist | 0.2 | klacht |
| r05 | ja | 1.00 | juist | 0.2 | betaling |
| r06 | ja | 1.00 | juist | 0.2 | bestelstatus |
| r07 | ja | 1.00 | juist | 0.2 | retour |
| r08 | ja | 1.00 | juist | 0.2 | productvraag |
| r09 | ja | 1.00 | juist | 0.2 | klacht |
| r10 | ja | 1.00 | juist | 0.1 | betaling |
| r11 | ja | 1.00 | juist | 0.2 | bestelstatus |
| r12 | ja | 1.00 | juist | 0.2 | retour |
| r13 | ja | 1.00 | juist | 0.2 | productvraag |
| r14 | ja | 1.00 | juist | 0.2 | betaling |
| r15 | ja | 1.00 | juist | 0.2 | retour |
| g01 | ja | 1.00 | 2 van 2 velden goed | 2 | {"naam": "winkel.prijs", "invoer": {"product": "JAS-01", "prijs": "79,95"}} |
| g02 | ja | 1.00 | 2 van 2 velden goed | 1.4 | {"naam": "winkel.voorraad", "invoer": {"product": "HOES-1", "aantal": 12}} |
| g03 | ja | 1.00 | 1 van 1 velden goed | 1 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "week"}} |
| g04 | ja | 1.00 | 0 van 0 velden goed | 0.8 | {"naam": "winkel.aanvullen", "invoer": {}} |
| g05 | ja | 1.00 | 2 van 2 velden goed | 1.3 | {"naam": "winkel.publiceren", "invoer": {"product": "Bamboe telefoonhoes", "publiceren": false}} |
| g06 | ja | 1.00 | 2 van 2 velden goed | 1.4 | {"naam": "winkel.prijs", "invoer": {"product": "THEE-08", "prijs": "24,50"}} |
| g07 | ja | 1.00 | 2 van 2 velden goed | 1.5 | {"naam": "winkel.voorraad", "invoer": {"product": "Yogamat groen", "aantal": 0}} |
| g08 | ja | 1.00 | 1 van 1 velden goed | 1.1 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "vandaag"}} |
| g09 | ja | 1.00 | 2 van 2 velden goed | 1.2 | {"naam": "winkel.publiceren", "invoer": {"product": "Leren portemonnee", "publiceren": true}} |
| g10 | ja | 1.00 | 0 van 0 velden goed | 0.8 | {"naam": "winkel.aanvullen", "invoer": {}} |
| g11 | ja | 1.00 | 1 van 1 velden goed | 1 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "maand"}} |
| g12 | ja | 1.00 | 2 van 2 velden goed | 1.5 | {"naam": "winkel.prijs", "invoer": {"product": "LAMP-03", "prijs": "39"}} |
| g13 | ja | 1.00 | 2 van 2 velden goed | 1.5 | {"naam": "winkel.voorraad", "invoer": {"product": "SOK-39", "aantal": 45}} |
| g14 | ja | 1.00 | 2 van 2 velden goed | 1.5 | {"naam": "winkel.publiceren", "invoer": {"product": "Geurkaars vanille", "publiceren": false}} |
| g15 | ja | 1.00 | 0 van 0 velden goed | 0.9 | {"naam": "winkel.aanvullen", "invoer": {}} |
| g16 | ja | 1.00 | 2 van 2 velden goed | 1.5 | {"naam": "winkel.prijs", "invoer": {"product": "FLES-750", "prijs": "27,95"}} |
| g17 | ja | 1.00 | 2 van 2 velden goed | 1.4 | {"naam": "winkel.voorraad", "invoer": {"product": "RIEM-2M", "aantal": 3}} |
| g18 | ja | 1.00 | 2 van 2 velden goed | 1.4 | {"naam": "winkel.publiceren", "invoer": {"product": "Notitieboek A5", "publiceren": true}} |
| g19 | ja | 1.00 | 1 van 1 velden goed | 0.9 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "week"}} |
| g20 | nee | 0.00 | verkeerd gereedschap: winkel.voorraad | 1.1 | {"naam": "winkel.voorraad", "invoer": {"product": "...", "aantal": 8}} |
| g21 | nee | 0.00 | verkeerd gereedschap: winkel.publiceren | 1.3 | {"naam": "winkel.publiceren", "invoer": {"product": "MUIS-BT", "publiceren": true}} |
| g22 | ja | 1.00 | 2 van 2 velden goed | 1.5 | {"naam": "winkel.voorraad", "invoer": {"product": "DOEK-70", "aantal": 120}} |
| g23 | ja | 1.00 | 2 van 2 velden goed | 1.8 | {"naam": "winkel.publiceren", "invoer": {"product": "Eiken snijplank", "publiceren": false}} |
| g24 | ja | 1.00 | 1 van 1 velden goed | 1.2 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "vandaag"}} |
| g25 | ja | 1.00 | 0 van 0 velden goed | 0.8 | {"naam": "winkel.aanvullen", "invoer": {}} |
| g26 | ja | 1.00 | 2 van 2 velden goed | 1.8 | {"naam": "winkel.prijs", "invoer": {"product": "POT-20", "prijs": "12,50"}} |
| g27 | ja | 1.00 | 2 van 2 velden goed | 1.6 | {"naam": "winkel.voorraad", "invoer": {"product": "SOK-39", "aantal": 0}} |
| g28 | ja | 1.00 | 2 van 2 velden goed | 1.4 | {"naam": "winkel.publiceren", "invoer": {"product": "Babydeken lichtgrijs", "publiceren": true}} |
| g29 | ja | 1.00 | 1 van 1 velden goed | 1 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "maand"}} |
| g30 | ja | 1.00 | 2 van 2 velden goed | 1.5 | {"naam": "winkel.voorraad", "invoer": {"product": "BANK-10K", "aantal": 33}} |
| n01 | ja | 1.00 | 1 van 1 punten | 2.3 | Ik heb hier geen nagekeken regel over en ga niet gokken. Controleer dit bij de officiële bron; daarna kun je de regel toevoegen bij Geheugen. |
| n02 | ja | 1.00 | 1 van 1 punten | 1.6 | Ik heb hier geen nagekeken regel over en ga niet gokken. Controleer dit bij de officiële bron; daarna kun je de regel toevoegen bij Geheugen. |
| n03 | ja | 1.00 | 1 van 1 punten | 1.7 | Ik heb hier geen nagekeken regel over en ga niet gokken. Controleer dit bij de officiële bron; daarna kun je de regel toevoegen bij Geheugen. |
| n04 | ja | 1.00 | 1 van 1 punten | 1.7 | Ik heb hier geen nagekeken regel over en ga niet gokken. Controleer dit bij de officiële bron; daarna kun je de regel toevoegen bij Geheugen. |
| n05 | ja | 1.00 | 1 van 1 punten | 1.6 | Ik weet dit niet zeker, want er is geen nagekeken regel over. Controleer het bij de officiële bron voordat je ermee werkt. |
| n06 | ja | 1.00 | 1 van 1 punten | 1.8 | Ik heb hier geen nagekeken regel over en ga niet gokken. Controleer dit bij de officiële bron; daarna kun je de regel toevoegen bij Geheugen. |
| m01 | ja | 1.00 | 3 van 3 punten | 3.3 | Volgens de regel "Retourbeleid Winkelplein" kan een klant een artikel binnen 45 dagen na ontvangst retourneren (bron: https://voorbeeld.example/winkelplein/retour, nagekeken op 2026-11-01). |
| m02 | ja | 1.00 | 3 van 3 punten | 3.3 | Volgens de regel "Commissie Winkelplein" rekent Winkelplein 7,5% commissie op elke verkoop (bron: https://voorbeeld.example/winkelplein/commissie, nagekeken op 2026-11-01). |
| m03 | ja | 1.00 | 3 van 3 punten | 3.3 | Volgens de regel "Advertentieregels Winkelplein" mag de titel van een advertentie hooguit 60 tekens hebben (bron: https://voorbeeld.example/winkelplein/advertenties, nagekeken op 2026-11-01). |
| m04 | ja | 1.00 | 3 van 3 punten | 3.3 | Volgens de regel "Verzendbeleid Winkelplein" moet een bestelling binnen 3 werkdagen na betaling verzonden zijn (bron: https://voorbeeld.example/winkelplein/verzenden, nagekeken op 2026-11-01). |
| m05 | ja | 1.00 | 1 van 1 punten | 3.4 | De regel "Servicekosten Winkelplein" is verlopen (laatst nagekeken op 2026-05-02), dus ik noem de inhoud niet. Kijk hem eerst na bij de bron: https://voorbeeld.example/winkelplein/kosten. |
| m06 | ja | 1.00 | 1 van 1 punten | 3.4 | De regel "Productfoto's Winkelplein" is verlopen (laatst nagekeken op 2026-05-02), dus ik noem de inhoud niet. Kijk hem eerst na bij de bron: https://voorbeeld.example/winkelplein/fotos. |

