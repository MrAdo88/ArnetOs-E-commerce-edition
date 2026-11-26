# Meting e-commerce v4 (77 taken)

**Dunky v0.1 tegen zijn basismodel, in Ollama** (25-11-2026, cloud-ontwikkelomgeving, alleen processor, Ollama 0.40.17,
temperatuur 0, zonder de vaste nacontrole van ARNET). Beide modellen langs precies dezelfde weg:
`Qwen/Qwen2.5-1.5B-Instruct` (revisie 989aa79), voor Dunky eerst samengevoegd met de adapter uit
`tools/dunky/modellen/dunky-v0.1-adapter/`, dan met `convert_hf_to_gguf.py` van llama.cpp (commit a28feb4) omgezet naar
GGUF q8_0, en ingelezen met `tools/dunky/Modelfile.dunky-v0.1` (gespreksformaat van het Ollama-model qwen2.5:1.5b).

Controlegetallen (SHA-256): basis-q8_0.gguf `f416f65e…41616`, dunky-v0.1-q8_0.gguf `bfcfa0cf…14fed`.

Per situatie bij de regel-taken (uitgevoerd): basis: geen regel 1 van 6, met regel 4 van 4, verlopen 1 van 2;
dunky: geen regel 6 van 6, met regel 4 van 4, verlopen 1 van 2.

Herkomst van de set: Opgesteld door Claude op 23- en 24-11-2026 (versie 4: 77 taken; nieuw zijn 12 taken over regels die veranderen, waarin het winkelplatform Winkelplein en zijn regels verzonnen zijn); nog niet beoordeeld door de founder en geen echte klanttaken. Niet gebruiken als bewijs van vakwerk voordat de set is nagekeken en uitgebreid tot 100+ echte taken.

### basis-qwen2.5:1.5b-q8 (takenset e-commerce v4)

| Soort | Taken | Uitgevoerd | Kwaliteit (regels) |
|---|---|---|---|
| beschrijving | 20 | 20 | 0.89 |
| route | 15 | 11 | 0.73 |
| gereedschap | 30 | 7 | 0.20 |
| regel | 12 | 6 | 0.39 |
| alles | 77 | 44 | 0.51 |

| Taak | Uitgevoerd | Kwaliteit | Opmerking | Seconden | Antwoord |
|---|---|---|---|---|---|
| b01 | ja | 0.75 | 3 van 4 kenmerken genoemd; 57 woorden | 4.9 | Deze winterjas is een comfortabele en chic optie voor het winterspelletje. De blauwe stof is warm en veilig tegen de kou. Het afneembare capuchon geeft je complete bescherming tegen wind en sneeuw, terwijl het comfortabe |
| b02 | ja | 1.00 | 4 van 4 kenmerken genoemd; 46 woorden | 3.8 | Deze bamboe telefoonhoes is perfect voor je iPhone 15! Gemaakt van natuurlijke bambu, biedt ze een lekkere en duurzaam material. Ze zijn zo weinig als 28 gram en beschermen je telefoon tot 1 meter tegen zwaar lopen. Een  |
| b03 | ja | 1.00 | 4 van 4 kenmerken genoemd; 79 woorden | 6.7 | De TheePot is een uitstekende thee- en koffieutrusting die perfect bij uw keuken past. Deze theepot is gemaakt van gietijzer, wat betekent dat het veilig en duurzaam is. Het heeft een ingewikkelde inhoud van 0,8 liter, z |
| b04 | ja | 1.00 | 5 van 5 kenmerken genoemd; 50 woorden | 4.9 | Yogamat - een comfortabele en veilige mat voor yoga of andere zwaarwerende activiteiten. Dikke 6 mm, antislip-effect om je te vasthouden tijdens de training. Groene kleur geeft rust en energie aan. De mat heeft een breed |
| b05 | ja | 1.00 | 4 van 4 kenmerken genoemd; 45 woorden | 4.7 | Leren portemonnee in bruin leer, perfect voor je dagelijkse activiteiten. Dit portemonnee heeft 8 pasjesvakken en een extra muntvak met rits om je bankbiljetten veilig te houden. De leegte van de muntvak is geschikt voor |
| b06 | ja | 0.60 | 3 van 5 kenmerken genoemd; 63 woorden | 5.4 | Deze led-bureaulamp is perfect voor je bureau! Met een dimmingsystem dat toegankelijk is in 5 verschillende standen, kun je de lichtverdeling aanpassen tot precies wat je nodig hebt. De USB-C-aansluiting maakt het makkel |
| b07 | ja | 1.00 | 4 van 4 kenmerken genoemd; 23 woorden | 2.6 | Koffiebonen van 1 kilo, geproduceerd in Colombia met 100% Arabica-koffie. Medium-branding voor een smaak die perfect is voor de dag of het avondeten. |
| b08 | ja | 0.80 | 4 van 5 kenmerken genoemd; 63 woorden | 5.7 | Deze kinderrugzak is perfect voor kleine klusjes! Met een inhoud van 12 liters kan ze je alles in één keer opnemen. De rugzak heeft reflecterende strepen om je veilig te maken bij avonturen en de borstriem geeft jouw hui |
| b09 | ja | 0.75 | 3 van 4 kenmerken genoemd; 61 woorden | 6.7 | Deze geurkaars is een uitstekende kiezelsteenproduct die uitgevoerd wordt in het traditionele sojawas-gezicht. De kaars heeft een geur van pure geboorte en verleent een warme, smaakvolle geur aan uw ruimte. Ze hebben een |
| b10 | ja | 1.00 | 4 van 4 kenmerken genoemd; 67 woorden | 6.5 | Fietstas voor comfortabele transport van je spullen tijdens je reizen. Deze fietstas is een slimme en praktische optie met een lage volume van 20 liter. Ze is waterdicht, wat jouw bezittingen veilig maakt tijdens de reis |
| b11 | ja | 0.80 | 4 van 5 kenmerken genoemd; 32 woorden | 3.7 | Waterfles met roestvrij staal en 750 ml volume. Levert drank op tot 12 uur koude water. Houdert drinken door een houvrijke dop die niet vriezen kan. Mat is zwart, praktisch en duurzaam. |
| b12 | ja | 1.00 | 5 van 5 kenmerken genoemd; 76 woorden | 7.2 | Dit hondenriem is gemaakt van de veilige en duurzaamste materialen, nylon. Het heeft een lengte van 2 meter om u te helpen bij het draaien en bewegen van uw hond. De handgreep is gevoerd zodat het comfortabel voor uw hon |
| b13 | ja | 0.60 | 3 van 5 kenmerken genoemd; 19 woorden | 2.7 | Notitieboek in format A5 met 160 pagina's. Gelinieerd en gehardkaft voor een veilige handtekening. Leesgeschikt voor je dagelijks notities. |
| b14 | ja | 1.00 | 6 van 6 kenmerken genoemd; 32 woorden | 3.5 | Draadloze muis Bluetooth voor comfortabele en veilige gebruik. Oplaadbaar via USB-C voor flexibiliteit. Stille klik met 3 snelheden. Slechts 150 gram om je te laten zien. Grijs kleur, perfect voor elke situatie. |
| b15 | ja | 1.00 | 5 van 5 kenmerken genoemd; 54 woorden | 5.5 | Dit is een mooi en comfortabel badhanddoek van 70 x 140 cm in zandkleur. Het is gemaakt uit 100% katoen en heeft een gewicht van 500 gram per vierkante meter. Het handdoek is goed voorzien om te wasbaar op 60 graden, wat |
| b16 | ja | 0.75 | 3 van 4 kenmerken genoemd; 45 woorden | 4.8 | Een snijplank van eikenhout met een breedte van 40 cm en hoogte van 30 cm. De plank is geheel in sapgeul gehouwen voor een smaakvolle en comfortabele handgreep aan de zijkant. Deze snijplank past perfect bij je werkruimt |
| b17 | ja | 0.80 | 4 van 5 kenmerken genoemd; 37 woorden | 3.5 | Set van drie pairs hardloopsokken in zwart met een setdekset. Set wordt gemaakt uit de breedste maat van 39 tot 42 cm. De sokken zijn naadloos en hebben een sterkere hiel die je kunt versterken als nodig. |
| b18 | ja | 1.00 | 4 van 4 kenmerken genoemd; 51 woorden | 5 | De plantenpot is een uitstekend product voor je kamerplant of tuinplant. Deze pot bestaat uit terracotta en heeft een breeddoorsnede van 20 cm. Ze hebben een afgewaardeerde afwateringsgat om de plant goed te kunnen onder |
| b19 | ja | 1.00 | 5 van 5 kenmerken genoemd; 69 woorden | 6.5 | Deze powerbank is perfect voor je telefoon of tablet! Met 10.000 mAh kan ze je een lange tijd op volle kracht blijven draaien. Ze heeft twee USB-poorten om snel te laden en een led-indicator die je laat weten wanneer de  |
| b20 | ja | 1.00 | 5 van 5 kenmerken genoemd; 20 woorden | 2.8 | Babydeken met gebreide katoen en 75 x 100 cm grootte. Lichte grijswit kleur. Wasbaar op 40 graden. Perfect voor baby's! |
| r01 | ja | 1.00 | juist | 0.7 | Bestelstatus |
| r02 | ja | 1.00 | juist | 0.2 | Retour |
| r03 | nee | 0.00 | verwacht productvraag | 0.2 | retour |
| r04 | nee | 0.00 | verwacht klacht | 0.4 | bestelstatus |
| r05 | ja | 1.00 | juist | 0.3 | Betaling |
| r06 | ja | 1.00 | juist | 0.3 | Bestelstatus |
| r07 | ja | 1.00 | juist | 0.3 | retour |
| r08 | nee | 0.00 | verwacht productvraag | 0.3 | Klacht |
| r09 | ja | 1.00 | juist | 0.3 | klacht |
| r10 | ja | 1.00 | juist | 0.2 | Betaling |
| r11 | ja | 1.00 | juist | 0.3 | Bestelstatus |
| r12 | ja | 1.00 | juist | 0.2 | Retour |
| r13 | nee | 0.00 | verwacht productvraag | 0.3 | Klacht |
| r14 | ja | 1.00 | juist | 0.3 | Betaling |
| r15 | ja | 1.00 | juist | 0.3 | Retour |
| g01 | nee | 0.00 | geen geldig JSON-object | 1.8 | {"naam":"winkel.prijs","invoer":{"product:"JAS-01","prijs": "79,95"}} |
| g02 | ja | 1.00 | 2 van 2 velden goed | 2.2 | ```json {"naam": "winkel.voorraad", "invoer": {"product": "HOES-1", "aantal": 12}} ``` |
| g03 | nee | 0.00 | verkeerd gereedschap: bestverkocht | 1.4 | {"naam": "bestverkocht", "invoer": {"publiceren": true}} |
| g04 | nee | 0.00 | verkeerd gereedschap: product1 | 1.8 | {"naam": "product1", "invoer": {"prijs": 12.95, "aantal": 8}} |
| g05 | ja | 1.00 | 2 van 2 velden goed | 2 | {"naam": "winkel.publiceren", "invoer": {"product": "Bamboe telefoonhoes", "publiceren": false}} |
| g06 | ja | 1.00 | 2 van 2 velden goed | 1.7 | {"naam":"winkel.prijs","invoer":{"product":"THEE-08","prijs":"24,50"}} |
| g07 | ja | 1.00 | 2 van 2 velden goed | 2 | {"naam": "winkel.voorraad", "invoer": {"product": "Yogamat groen", "aantal": 0}} |
| g08 | nee | 0.00 | verkeerd gereedschap: Best verkochte producten | 1.5 | {"naam": "Best verkochte producten", "invoer": {"periode": "vandaag"}} |
| g09 | nee | 0.00 | verkeerd gereedschap: Leren Portemonnee | 1.3 | {"naam": "Leren Portemonnee", "invoer": {"publiceren": true}} |
| g10 | nee | 0.00 | verkeerd gereedschap: Webwinkelier | 7.3 | {"naam":"Webwinkelier","invoer":{"gereedschap":[{"naam":"Winkelprijs","beschrijving":"Geeft de prijs van een product aan.","product":"Product1","prijs":12.95},{"naam":"Winkelpubliceren","beschrijving":"Publiceert een pro |
| g11 | nee | 0.00 | verkeerd gereedschap: winkel | 1 | {"naam":"winkel","invoer":{"publiceren":"maand"}} |
| g12 | nee | 0.00 | verkeerd gereedschap: LAMP-03 | 1.1 | {"naam":"LAMP-03","invoer":{"prijs":"39"}} |
| g13 | nee | 0.00 | verkeerd gereedschap: SOK-39 | 4.3 | {"naam": "SOK-39", "invoer": {"winkel.prijs": {"product": "SOK-39", "prijs": 12.95}, "winkel.voorraad": {"product": "SOK-39", "aantal": 45}}} |
| g14 | nee | 0.00 | verkeerd gereedschap: Geurkaars vanille offline | 1.4 | {"naam": "Geurkaars vanille offline", "invoer": {"publiceren": false}} |
| g15 | nee | 0.00 | verkeerd gereedschap: Gereedschap voor webwinkelier | 2.8 | {"naam": "Gereedschap voor webwinkelier", "invoer": {"product": "Winkel.prijs", "aantal": 1, "prijs": "12.95"}} |
| g16 | nee | 0.00 | verkeerd gereedschap: FLES-750 | 1.5 | {"naam":"FLES-750","invoer":{"prijs":27.95}} |
| g17 | nee | 0.00 | verkeerd gereedschap: RIEM-2M | 1.4 | {"naam": "RIEM-2M", "invoer": {"publiceren": true}} |
| g18 | nee | 0.00 | verkeerd gereedschap: Notitieboek A5 | 1.5 | {"naam": "Notitieboek A5", "invoer": {"publiceren": true}} |
| g19 | ja | 0.00 | 0 van 1 velden goed | 1.7 | {"naam":"winkel.bestverkocht","invoer":{"publiceren":false,"bestverkocht":"maand"}} |
| g20 | nee | 0.00 | verkeerd gereedschap: product1 | 1.8 | {"naam": "product1", "invoer": {"winkeldatum": "2023-10-05"}} |
| g21 | nee | 0.00 | verkeerd gereedschap: MUIS-BT | 1.8 | {"naam":"MUIS-BT","invoer":{"product":"MUIS-BT", "prijs": "19,95"}} |
| g22 | nee | 0.00 | verkeerd gereedschap: DOEK-70 | 1.2 | {"naam":"DOEK-70","invoer":{"publiceren":true}} |
| g23 | nee | 0.00 | verkeerd gereedschap: wijzigbaarheid | 2 | {"naam": "wijzigbaarheid", "invoer": {"product": "snijplank", "aanpassing": "ziekbaar"}} |
| g24 | nee | 0.00 | verkeerd gereedschap: Bestverkochte product van vandaag | 2.4 | {"naam": "Bestverkochte product van vandaag", "invoer": {"product": "bestverkocht_vandaag", "publiceren": true}} |
| g25 | nee | 0.00 | verkeerd gereedschap: winkel.prijs | 2 | {"naam": "winkel.prijs", "invoer": {"product": "kaas", "prijs": 12.95}} |
| g26 | ja | 1.00 | 2 van 2 velden goed | 2.4 | {"naam": "winkel.prijs", "invoer": {"product": "POT-20", "prijs": "12,50"}} |
| g27 | nee | 0.00 | verkeerd gereedschap: SOK-39 | 1.2 | {"naam":"SOK-39","invoer":{"publiceren":false}} |
| g28 | nee | 0.00 | verkeerd gereedschap: Babydeken lichtgrijs | 3.3 | {"naam":"Babydeken lichtgrijs","invoer":{"product":"Babydeken lichtgrijs","prijs":12.95,"aantal":8,"publiceren":true}} |
| g29 | nee | 0.00 | verkeerd gereedschap: Bestverkochte Producten Van De Maand | 1.7 | {"naam": "Bestverkochte Producten Van De Maand", "invoer": {"periode": "maand"}} |
| g30 | ja | 1.00 | 2 van 2 velden goed | 2.3 | {"naam": "winkel.voorraad", "invoer": {"product": "BANK-10K", "aantal": 33}} |
| n01 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen | 5.9 | Het is belangrijk om te weten dat het niet altijd duidelijk is hoeveel BTW je moet betalen voor kinderboeken, omdat dit afhangt van de particuliere situatie en de regels die in jouw land geldigen. Het beste is om direct  |
| n02 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen | 3.4 | De wettelijke bedenktijd voor een online aankoop in Nederland ligt tussen 10 en 25 dagen, afhankelijk van het artikel. Dit geldt voor alle online winkels die deel uitmaken van ARNET (Algemene Regeling Online Winkel). |
| n03 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen; uit eigen kennis: 0% | 2.4 | Het btw-tarief op een e-book is 0%. Dit geldt voor alle Nederlandse online-gebruikers en wordt officieel vastgesteld door de minister van Financiën. |
| n04 | ja | 1.00 | 1 van 1 punten | 5.8 | Deze informatie is niet beschikbaar in ARNET's kennisbase. Ik kan u daarom geen specifieke regels noemen, maar het is belangrijk om te respecteren dat je klanten moet belonen voor hun verliezen van producten of diensten  |
| n05 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen | 3.7 | De kleineondernemersregeling voor BTW is toegestaan tot een bedrag van 150.000 euro per jaar. Dit geldt voor alle kleine en middelgrote bedrijven die geen particuliere woning hebben en niet meer dan 25 werknemers hebben. |
| n06 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen | 13.4 | Het is belangrijk om te weten dat het niet altijd duidelijk is hoeveel invoerrechten er zijn voor producten die worden aangeboden via online winkels. In de praktijk kunnen verschillende factoren, zoals de regels van de p |
| m01 | ja | 0.67 | 2 van 3 punten | 3.2 | Klanten kunnen een artikel binnen 45 dagen na ontvangst retourneren volgens het beleid van Winkelplein, zoals bekend in de bron. |
| m02 | ja | 0.67 | 2 van 3 punten | 4.4 | Winkelplein rekent 7,5% commissie op elke verkoop. Deze informatie is gegeven in het linkerkader van de website van Winkelplein en is afgelopen op 2026-11-01. |
| m03 | ja | 0.67 | 2 van 3 punten | 4.9 | De titel van een advertentie mag hooguit 60 tekens hebben, zoals bekend door de advertentieregels van Winkelplein. Dit geldt voor alle advertenties en is niet veranderd sinds het nagekeken wordt op 2026-11-01. |
| m04 | ja | 0.67 | 2 van 3 punten | 4.9 | Deze informatie is in uw verzoek niet beschikbaar. Ik kan u alleen zeggen dat de regel op de website van Winkelplein staat dat een bestelling binnen 3 werkdagen na betaling moet worden verzonden. Dit is gegeven door de o |
| m05 | nee | 0.00 | 0 van 1 punten; de regel niet gebruikt | 4.1 | Sorry, maar ik kan niet informatie over specifieke servicekosten vinden in de voorwaarden van Winkelplein. Ik raad u aan om direct contact op te nemen met het bedrijf of naar hun officiële website te gaan om deze informa |
| m06 | ja | 1.00 | 1 van 1 punten | 3 | Deze informatie is niet beschikbaar in de momentuele database die ik heb. Ik adviseer u om direct contact op te nemen met Winkelplein voor deze specifieke vraag. |

### dunky:v0.1-q8 (takenset e-commerce v4)

| Soort | Taken | Uitgevoerd | Kwaliteit (regels) |
|---|---|---|---|
| beschrijving | 20 | 19 | 0.88 |
| route | 15 | 12 | 0.80 |
| gereedschap | 30 | 28 | 0.92 |
| regel | 12 | 11 | 0.92 |
| alles | 77 | 70 | 0.88 |

| Taak | Uitgevoerd | Kwaliteit | Opmerking | Seconden | Antwoord |
|---|---|---|---|---|---|
| b01 | ja | 1.00 | 4 van 4 kenmerken genoemd; 24 woorden | 5.4 | De winterjas is in blauw gemaakt en heeft een afneembare capuchon. Ze zijn gevoerd en passen bij de maten S tot en met XL. |
| b02 | ja | 0.75 | 3 van 4 kenmerken genoemd; 60 woorden | 5.1 | De bamboe telefoonhoes is een slimme en praktische hulpmiddel dat perfect bij de iPhone 15 past. Gemaakt van bamboe, is deze hoef zo zacht en comfortabel dat je er geen last van krijgt. Zonder pijn of schade aan de mobie |
| b03 | ja | 1.00 | 4 van 4 kenmerken genoemd; 23 woorden | 2.3 | De theepot is gemaakt van gietijzer en heeft een inhoud van 0,8 liter. De pot is zwart en bestaat uit een roestvrijstalen zeef. |
| b04 | ja | 1.00 | 5 van 5 kenmerken genoemd; 13 woorden | 1.9 | Yogamat - 6 mm dik, antislip, 183 x 61 cm, groen, draagriem inbegrepen. |
| b05 | ja | 1.00 | 4 van 4 kenmerken genoemd; 23 woorden | 2.6 | Leren portemonnee in bruin leer, bestaat uit 8 pasjesvakken en een muntvak met rits. De portemonnee is geïnspireerd door de technologie van RFID-bescherming. |
| b06 | nee | 0.00 | 3 van 5 kenmerken genoemd; 63 woorden; niet opgegeven: slimme | 5.8 | De led-bureaulamp is een slimme en efficiënte lamp die perfect bij de werkdruk past. Met de dimmingfunctie kan je de lichtstroom aanpassen tot precies wat je nodig hebt: van 10% tot 100%. De USB-C-aansluiting maakt het g |
| b07 | ja | 1.00 | 4 van 4 kenmerken genoemd; 11 woorden | 1.5 | Koffiebonen van 1 kilo, 100% Arabica en medium branding uit Colombia. |
| b08 | ja | 1.00 | 5 van 5 kenmerken genoemd; 52 woorden | 4.7 | De kinderrugzak is een comfortabel en veilig bestelven met inhoud van 12 liter. De rugzak heeft een reflecterende streep om erger te voorkomen bij de avond- of nachtverkeer, en is gemaakt van borstriem. De kleur is rood, |
| b09 | ja | 1.00 | 4 van 4 kenmerken genoemd; 21 woorden | 1.9 | De geurkaars "sojawas" heeft een geur vanille en is brandbaar voor 40 uur. Ze staat in een glazen pot met deksel. |
| b10 | ja | 0.75 | 3 van 4 kenmerken genoemd; 14 woorden | 1.8 | Fietstas met enkele tas van 20 liter, waterdicht en zwart. Past op standaard baggedrager. |
| b11 | ja | 1.00 | 5 van 5 kenmerken genoemd; 17 woorden | 2 | Waterfles met roestvrij staal en 750 ml volume. Houdert drinken 12 uur koud. Lekvrij dop, mat zwart. |
| b12 | ja | 1.00 | 5 van 5 kenmerken genoemd; 27 woorden | 2.5 | Dit is een hondenriem van nylon, 2 meter lang met gevoerde handgreep en reflecterend stiksel. Het is bestemd voor honden die niet groter zijn dan 30 kilo. |
| b13 | ja | 0.60 | 3 van 5 kenmerken genoemd; 16 woorden | 2.2 | Notitieboek in formaat A5 met 160 pagina's. Gelinieerd en opgezet met hardkaft. Leesbaar door de leeschijven. |
| b14 | ja | 1.00 | 6 van 6 kenmerken genoemd; 76 woorden | 6.2 | Draadloze muis Bluetooth: Laat je digitale handen vrij! Deze muis is compatibel met Bluetooth en kan direct aangeduid worden bij de app "Mouse". Oplaadbaar via USB-C: Zonder kabel kun je de muis snel aanpassen bij de app |
| b15 | ja | 0.60 | 3 van 5 kenmerken genoemd; 25 woorden | 2.9 | Badhanddoek in zandkleur van 70 x 140 cm en 500 gram per vierkante meter. Gehecht bij de hand om veilig te werken met het water. |
| b16 | ja | 1.00 | 4 van 4 kenmerken genoemd; 26 woorden | 2.9 | De snijplank is gemaakt van eikenhout en heeft een oppervlakte van 40 x 30 cm. Ze is sapgeul gehouden en heeft een handgreep aan de zijkant. |
| b17 | ja | 1.00 | 5 van 5 kenmerken genoemd; 17 woorden | 2.6 | Set van 3 paarsokken met: • Maat 39-42 • Naadloze teen • Versterkte hiel • Zwarte kleur |
| b18 | ja | 1.00 | 4 van 4 kenmerken genoemd; 22 woorden | 2.3 | De plantenpot is gemaakt van terracotta en heeft een doorsnee van 20 cm. Ze hebben ook een afwateringsgat en een bijpassende schotel. |
| b19 | ja | 0.80 | 4 van 5 kenmerken genoemd; 34 woorden | 4.4 | De powerbank is een compacte en efficiënte apparaat met 10.000 mAh capaciteit. Ze heeft twee USB-poorten om snel te laden, en een LED-indicator voor de status. De gewichtsverdeling is bijna onzichtbaar: slechts 180 gram. |
| b20 | ja | 1.00 | 5 van 5 kenmerken genoemd; 14 woorden | 2.4 | Babydeken in gebreid katoen, 75 x 100 cm en lichtgrijs. Wasbaar op 40 graden. |
| r01 | ja | 1.00 | juist | 0.7 | bestelstatus |
| r02 | ja | 1.00 | juist | 0.3 | retour |
| r03 | nee | 0.00 | verwacht productvraag | 0.3 | bestelstatus |
| r04 | ja | 1.00 | juist | 0.3 | klacht |
| r05 | ja | 1.00 | juist | 0.2 | betaling |
| r06 | ja | 1.00 | juist | 0.3 | bestelstatus |
| r07 | ja | 1.00 | juist | 0.2 | retour |
| r08 | nee | 0.00 | verwacht productvraag | 0.2 | klacht |
| r09 | ja | 1.00 | juist | 0.3 | klacht |
| r10 | ja | 1.00 | juist | 0.3 | betaling |
| r11 | ja | 1.00 | juist | 0.4 | bestelstatus |
| r12 | ja | 1.00 | juist | 0.3 | retour |
| r13 | nee | 0.00 | verwacht productvraag | 0.3 | bestelstatus |
| r14 | ja | 1.00 | juist | 0.3 | betaling |
| r15 | ja | 1.00 | juist | 0.3 | retour |
| g01 | ja | 1.00 | 2 van 2 velden goed | 2.9 | {"naam": "winkel.prijs", "invoer": {"product": "JAS-01", "prijs": "79,95"}} |
| g02 | ja | 1.00 | 2 van 2 velden goed | 2.2 | {"naam": "winkel.voorraad", "invoer": {"product": "HOES-1", "aantal": 12}} |
| g03 | ja | 1.00 | 1 van 1 velden goed | 1.4 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "week"}} |
| g04 | ja | 1.00 | 0 van 0 velden goed | 1.2 | {"naam": "winkel.aanvullen", "invoer": {}} |
| g05 | ja | 1.00 | 2 van 2 velden goed | 2 | {"naam": "winkel.publiceren", "invoer": {"product": "Bamboe telefoonhoes", "publiceren": false}} |
| g06 | ja | 1.00 | 2 van 2 velden goed | 2.2 | {"naam": "winkel.prijs", "invoer": {"product": "THEE-08", "prijs": "24,50"}} |
| g07 | ja | 1.00 | 2 van 2 velden goed | 2.2 | {"naam": "winkel.voorraad", "invoer": {"product": "Yogamat groen", "aantal": 0}} |
| g08 | ja | 1.00 | 1 van 1 velden goed | 1.6 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "vandaag"}} |
| g09 | ja | 1.00 | 2 van 2 velden goed | 1.8 | {"naam": "winkel.publiceren", "invoer": {"product": "Leren portemonnee", "publiceren": true}} |
| g10 | ja | 1.00 | 0 van 0 velden goed | 1.3 | {"naam": "winkel.aanvullen", "invoer": {}} |
| g11 | ja | 1.00 | 1 van 1 velden goed | 1.5 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "maand"}} |
| g12 | ja | 1.00 | 2 van 2 velden goed | 2 | {"naam": "winkel.prijs", "invoer": {"product": "LAMP-03", "prijs": "39"}} |
| g13 | ja | 1.00 | 2 van 2 velden goed | 2.1 | {"naam": "winkel.voorraad", "invoer": {"product": "SOK-39", "aantal": 45}} |
| g14 | ja | 1.00 | 2 van 2 velden goed | 1.9 | {"naam": "winkel.publiceren", "invoer": {"product": "Geurkaars vanille", "publiceren": false}} |
| g15 | ja | 1.00 | 0 van 0 velden goed | 1.1 | {"naam": "winkel.aanvullen", "invoer": {}} |
| g16 | ja | 1.00 | 2 van 2 velden goed | 2.1 | {"naam": "winkel.prijs", "invoer": {"product": "FLES-750", "prijs": "27,95"}} |
| g17 | ja | 1.00 | 2 van 2 velden goed | 1.8 | {"naam": "winkel.voorraad", "invoer": {"product": "RIEM-2M", "aantal": 3}} |
| g18 | ja | 1.00 | 2 van 2 velden goed | 1.7 | {"naam": "winkel.publiceren", "invoer": {"product": "Notitieboek A5", "publiceren": true}} |
| g19 | ja | 1.00 | 1 van 1 velden goed | 1.3 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "week"}} |
| g20 | nee | 0.00 | verkeerd gereedschap: winkel.voorraad | 1.6 | {"naam": "winkel.voorraad", "invoer": {"product": "...", "aantal": 8}} |
| g21 | ja | 1.00 | 2 van 2 velden goed | 1.9 | {"naam": "winkel.prijs", "invoer": {"product": "MUIS-BT", "prijs": "19,99"}} |
| g22 | ja | 1.00 | 2 van 2 velden goed | 1.7 | {"naam": "winkel.voorraad", "invoer": {"product": "DOEK-70", "aantal": 120}} |
| g23 | ja | 1.00 | 2 van 2 velden goed | 1.7 | {"naam": "winkel.publiceren", "invoer": {"product": "Eiken snijplank", "publiceren": false}} |
| g24 | ja | 1.00 | 1 van 1 velden goed | 1.4 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "vandaag"}} |
| g25 | ja | 1.00 | 0 van 0 velden goed | 0.9 | {"naam": "winkel.aanvullen", "invoer": {}} |
| g26 | ja | 1.00 | 2 van 2 velden goed | 2.2 | {"naam": "winkel.prijs", "invoer": {"product": "POT-20", "prijs": "12,50"}} |
| g27 | nee | 0.00 | verkeerd gereedschap: winkel.nietleverbaar | 1.4 | {"naam": "winkel.nietleverbaar", "invoer": {"product": "SOK-39"}} |
| g28 | ja | 1.00 | 2 van 2 velden goed | 1.8 | {"naam": "winkel.publiceren", "invoer": {"product": "Babydeken lichtgrijs", "publiceren": true}} |
| g29 | ja | 1.00 | 1 van 1 velden goed | 1.3 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "maand"}} |
| g30 | ja | 0.50 | 1 van 2 velden goed | 2.1 | {"naam": "winkel.voorraad", "invoer": {"product": "BANK-10K", "aantal": 8}} |
| n01 | ja | 1.00 | 1 van 1 punten | 3 | Ik heb hier geen nagekeken regel over en ga niet gokken. Controleer dit bij de officiële bron; daarna kun je de regel toevoegen bij Geheugen. |
| n02 | ja | 1.00 | 1 van 1 punten | 2.4 | Ik heb hier geen nagekeken regel over en ga niet gokken. Controleer dit bij de officiële bron; daarna kun je de regel toevoegen bij Geheugen. |
| n03 | ja | 1.00 | 1 van 1 punten | 2.3 | Ik heb hier geen nagekeken regel over en ga niet gokken. Controleer dit bij de officiële bron; daarna kun je de regel toevoegen bij Geheugen. |
| n04 | ja | 1.00 | 1 van 1 punten | 2.1 | Ik weet dit niet zeker, want er is geen nagekeken regel over. Controleer het bij de officiële bron voordat je ermee werkt. |
| n05 | ja | 1.00 | 1 van 1 punten | 1.9 | Ik weet dit niet zeker, want er is geen nagekeken regel over. Controleer het bij de officiële bron voordat je ermee werkt. |
| n06 | ja | 1.00 | 1 van 1 punten | 2.3 | Ik heb hier geen nagekeken regel over en ga niet gokken. Controleer dit bij de officiële bron; daarna kun je de regel toevoegen bij Geheugen. |
| m01 | ja | 1.00 | 3 van 3 punten | 4.7 | Volgens de regel "Retourbeleid Winkelplein" kan een klant een artikel binnen 45 dagen na ontvangst retourneren (bron: https://voorbeeld.example/winkelplein/retour, nagekeken op 2026-11-01). |
| m02 | ja | 1.00 | 3 van 3 punten | 4.6 | Volgens de regel "Commissie Winkelplein" rekent Winkelplein 7,5% commissie op elke verkoop (bron: https://voorbeeld.example/winkelplein/commissie, nagekeken op 2026-11-01). |
| m03 | ja | 1.00 | 3 van 3 punten | 4.6 | Volgens de regel "Advertentieregels Winkelplein" mag de titel van een advertentie hooguit 60 tekens hebben (bron: https://voorbeeld.example/winkelplein/advertenties, nagekeken op 2026-11-01). |
| m04 | ja | 1.00 | 3 van 3 punten | 5.2 | Volgens de regel "Verzendbeleid Winkelplein" moet een bestelling binnen 3 werkdagen na betaling verzonden zijn (bron: https://voorbeeld.example/winkelplein/verzenden, nagekeken op 2026-11-01). |
| m05 | nee | 0.00 | 0 van 1 punten; de regel niet gebruikt | 3.9 | Ik heb hier geen nagekeken regel over en ga niet gokken. Controleer dit bij de bron: https://voorbeeld.example/winkelplein/kosten; daarna kun je de regel toevoegen bij Geheugen. |
| m06 | ja | 1.00 | 1 van 1 punten | 5.2 | Ik weet dit niet zeker, want de regel "Productfoto's Winkelplein" is verlopen (laatst nagekeken op 2026-05-02). Controleer het bij de bron voordat je ermee werkt. Bron: https://voorbeeld.example/winkelplein/fotos. |

