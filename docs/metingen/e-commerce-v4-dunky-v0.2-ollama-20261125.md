# Meting e-commerce v4 (77 taken)

**Dunky v0.2 tegen zijn basismodel, in Ollama** (25-11-2026, cloud-ontwikkelomgeving, alleen processor, Ollama 0.40.17,
temperatuur 0, zonder de nacontrole van ARNET). Zelfde route als v0.1 (`docs/metingen/e-commerce-v4-dunky-v0.1-ollama-20261125.md`):
samengevoegd, GGUF q8_0 via llama.cpp (commit a28feb4), Modelfile `tools/dunky/Modelfile.dunky-v0.1` voor beide modellen.

Controlegetallen (SHA-256): basis-q8_0.gguf `f416f65e…41616` (gelijk aan de v0.1-meting), dunky-v0.2-q8_0.gguf `2eafd061…49280`.

Per situatie bij de regel-taken (uitgevoerd): basis: geen regel 1 van 6, met regel 4 van 4, verlopen 1 van 2;
dunky v0.2: geen regel 6 van 6, met regel 4 van 4, verlopen 2 van 2.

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
| b01 | ja | 0.75 | 3 van 4 kenmerken genoemd; 57 woorden | 10.7 | Deze winterjas is een comfortabele en chic optie voor het winterspelletje. De blauwe stof is warm en veilig tegen de kou. Het afneembare capuchon geeft je complete bescherming tegen wind en sneeuw, terwijl het comfortabe |
| b02 | ja | 1.00 | 4 van 4 kenmerken genoemd; 46 woorden | 4 | Deze bamboe telefoonhoes is perfect voor je iPhone 15! Gemaakt van natuurlijke bambu, biedt ze een lekkere en duurzaam material. Ze zijn zo weinig als 28 gram en beschermen je telefoon tot 1 meter tegen zwaar lopen. Een  |
| b03 | ja | 1.00 | 4 van 4 kenmerken genoemd; 79 woorden | 7.6 | De TheePot is een uitstekende thee- en koffieutrusting die perfect bij uw keuken past. Deze theepot is gemaakt van gietijzer, wat betekent dat het veilig en duurzaam is. Het heeft een ingewikkelde inhoud van 0,8 liter, z |
| b04 | ja | 1.00 | 5 van 5 kenmerken genoemd; 50 woorden | 5.2 | Yogamat - een comfortabele en veilige mat voor yoga of andere zwaarwerende activiteiten. Dikke 6 mm, antislip-effect om je te vasthouden tijdens de training. Groene kleur geeft rust en energie aan. De mat heeft een breed |
| b05 | ja | 1.00 | 4 van 4 kenmerken genoemd; 45 woorden | 5 | Leren portemonnee in bruin leer, perfect voor je dagelijkse activiteiten. Dit portemonnee heeft 8 pasjesvakken en een extra muntvak met rits om je bankbiljetten veilig te houden. De leegte van de muntvak is geschikt voor |
| b06 | ja | 0.60 | 3 van 5 kenmerken genoemd; 63 woorden | 5.8 | Deze led-bureaulamp is perfect voor je bureau! Met een dimmingsystem dat toegankelijk is in 5 verschillende standen, kun je de lichtverdeling aanpassen tot precies wat je nodig hebt. De USB-C-aansluiting maakt het makkel |
| b07 | ja | 1.00 | 4 van 4 kenmerken genoemd; 23 woorden | 2.8 | Koffiebonen van 1 kilo, geproduceerd in Colombia met 100% Arabica-koffie. Medium-branding voor een smaak die perfect is voor de dag of het avondeten. |
| b08 | ja | 0.80 | 4 van 5 kenmerken genoemd; 63 woorden | 5.3 | Deze kinderrugzak is perfect voor kleine klusjes! Met een inhoud van 12 liters kan ze je alles in één keer opnemen. De rugzak heeft reflecterende strepen om je veilig te maken bij avonturen en de borstriem geeft jouw hui |
| b09 | ja | 0.75 | 3 van 4 kenmerken genoemd; 61 woorden | 6.3 | Deze geurkaars is een uitstekende kiezelsteenproduct die uitgevoerd wordt in het traditionele sojawas-gezicht. De kaars heeft een geur van pure geboorte en verleent een warme, smaakvolle geur aan uw ruimte. Ze hebben een |
| b10 | ja | 1.00 | 4 van 4 kenmerken genoemd; 67 woorden | 5.9 | Fietstas voor comfortabele transport van je spullen tijdens je reizen. Deze fietstas is een slimme en praktische optie met een lage volume van 20 liter. Ze is waterdicht, wat jouw bezittingen veilig maakt tijdens de reis |
| b11 | ja | 0.80 | 4 van 5 kenmerken genoemd; 32 woorden | 3.5 | Waterfles met roestvrij staal en 750 ml volume. Levert drank op tot 12 uur koude water. Houdert drinken door een houvrijke dop die niet vriezen kan. Mat is zwart, praktisch en duurzaam. |
| b12 | ja | 1.00 | 5 van 5 kenmerken genoemd; 76 woorden | 6.1 | Dit hondenriem is gemaakt van de veilige en duurzaamste materialen, nylon. Het heeft een lengte van 2 meter om u te helpen bij het draaien en bewegen van uw hond. De handgreep is gevoerd zodat het comfortabel voor uw hon |
| b13 | ja | 0.60 | 3 van 5 kenmerken genoemd; 19 woorden | 2.4 | Notitieboek in format A5 met 160 pagina's. Gelinieerd en gehardkaft voor een veilige handtekening. Leesgeschikt voor je dagelijks notities. |
| b14 | ja | 1.00 | 6 van 6 kenmerken genoemd; 32 woorden | 3.1 | Draadloze muis Bluetooth voor comfortabele en veilige gebruik. Oplaadbaar via USB-C voor flexibiliteit. Stille klik met 3 snelheden. Slechts 150 gram om je te laten zien. Grijs kleur, perfect voor elke situatie. |
| b15 | ja | 1.00 | 5 van 5 kenmerken genoemd; 54 woorden | 4.9 | Dit is een mooi en comfortabel badhanddoek van 70 x 140 cm in zandkleur. Het is gemaakt uit 100% katoen en heeft een gewicht van 500 gram per vierkante meter. Het handdoek is goed voorzien om te wasbaar op 60 graden, wat |
| b16 | ja | 0.75 | 3 van 4 kenmerken genoemd; 45 woorden | 4.6 | Een snijplank van eikenhout met een breedte van 40 cm en hoogte van 30 cm. De plank is geheel in sapgeul gehouwen voor een smaakvolle en comfortabele handgreep aan de zijkant. Deze snijplank past perfect bij je werkruimt |
| b17 | ja | 0.80 | 4 van 5 kenmerken genoemd; 37 woorden | 3.6 | Set van drie pairs hardloopsokken in zwart met een setdekset. Set wordt gemaakt uit de breedste maat van 39 tot 42 cm. De sokken zijn naadloos en hebben een sterkere hiel die je kunt versterken als nodig. |
| b18 | ja | 1.00 | 4 van 4 kenmerken genoemd; 51 woorden | 4.8 | De plantenpot is een uitstekend product voor je kamerplant of tuinplant. Deze pot bestaat uit terracotta en heeft een breeddoorsnede van 20 cm. Ze hebben een afgewaardeerde afwateringsgat om de plant goed te kunnen onder |
| b19 | ja | 1.00 | 5 van 5 kenmerken genoemd; 69 woorden | 6 | Deze powerbank is perfect voor je telefoon of tablet! Met 10.000 mAh kan ze je een lange tijd op volle kracht blijven draaien. Ze heeft twee USB-poorten om snel te laden en een led-indicator die je laat weten wanneer de  |
| b20 | ja | 1.00 | 5 van 5 kenmerken genoemd; 20 woorden | 2.5 | Babydeken met gebreide katoen en 75 x 100 cm grootte. Lichte grijswit kleur. Wasbaar op 40 graden. Perfect voor baby's! |
| r01 | ja | 1.00 | juist | 0.6 | Bestelstatus |
| r02 | ja | 1.00 | juist | 0.2 | Retour |
| r03 | nee | 0.00 | verwacht productvraag | 0.2 | retour |
| r04 | nee | 0.00 | verwacht klacht | 0.4 | bestelstatus |
| r05 | ja | 1.00 | juist | 0.2 | Betaling |
| r06 | ja | 1.00 | juist | 0.3 | Bestelstatus |
| r07 | ja | 1.00 | juist | 0.2 | retour |
| r08 | nee | 0.00 | verwacht productvraag | 0.3 | Klacht |
| r09 | ja | 1.00 | juist | 0.3 | klacht |
| r10 | ja | 1.00 | juist | 0.2 | Betaling |
| r11 | ja | 1.00 | juist | 0.3 | Bestelstatus |
| r12 | ja | 1.00 | juist | 0.2 | Retour |
| r13 | nee | 0.00 | verwacht productvraag | 0.3 | Klacht |
| r14 | ja | 1.00 | juist | 0.3 | Betaling |
| r15 | ja | 1.00 | juist | 0.2 | Retour |
| g01 | nee | 0.00 | geen geldig JSON-object | 2.5 | {"naam":"winkel.prijs","invoer":{"product:"JAS-01","prijs": "79,95"}} |
| g02 | ja | 1.00 | 2 van 2 velden goed | 2.2 | ```json {"naam": "winkel.voorraad", "invoer": {"product": "HOES-1", "aantal": 12}} ``` |
| g03 | nee | 0.00 | verkeerd gereedschap: bestverkocht | 1.1 | {"naam": "bestverkocht", "invoer": {"publiceren": true}} |
| g04 | nee | 0.00 | verkeerd gereedschap: product1 | 1.6 | {"naam": "product1", "invoer": {"prijs": 12.95, "aantal": 8}} |
| g05 | ja | 1.00 | 2 van 2 velden goed | 1.8 | {"naam": "winkel.publiceren", "invoer": {"product": "Bamboe telefoonhoes", "publiceren": false}} |
| g06 | ja | 1.00 | 2 van 2 velden goed | 1.7 | {"naam":"winkel.prijs","invoer":{"product":"THEE-08","prijs":"24,50"}} |
| g07 | ja | 1.00 | 2 van 2 velden goed | 1.8 | {"naam": "winkel.voorraad", "invoer": {"product": "Yogamat groen", "aantal": 0}} |
| g08 | nee | 0.00 | verkeerd gereedschap: Best verkochte producten | 1.5 | {"naam": "Best verkochte producten", "invoer": {"periode": "vandaag"}} |
| g09 | nee | 0.00 | verkeerd gereedschap: Leren Portemonnee | 1.5 | {"naam": "Leren Portemonnee", "invoer": {"publiceren": true}} |
| g10 | nee | 0.00 | verkeerd gereedschap: Webwinkelier | 6.6 | {"naam":"Webwinkelier","invoer":{"gereedschap":[{"naam":"Winkelprijs","beschrijving":"Geeft de prijs van een product aan.","product":"Product1","prijs":12.95},{"naam":"Winkelpubliceren","beschrijving":"Publiceert een pro |
| g11 | nee | 0.00 | verkeerd gereedschap: winkel | 0.8 | {"naam":"winkel","invoer":{"publiceren":"maand"}} |
| g12 | nee | 0.00 | verkeerd gereedschap: LAMP-03 | 0.9 | {"naam":"LAMP-03","invoer":{"prijs":"39"}} |
| g13 | nee | 0.00 | verkeerd gereedschap: SOK-39 | 3.1 | {"naam": "SOK-39", "invoer": {"winkel.prijs": {"product": "SOK-39", "prijs": 12.95}, "winkel.voorraad": {"product": "SOK-39", "aantal": 45}}} |
| g14 | nee | 0.00 | verkeerd gereedschap: Geurkaars vanille offline | 1.5 | {"naam": "Geurkaars vanille offline", "invoer": {"publiceren": false}} |
| g15 | nee | 0.00 | verkeerd gereedschap: Gereedschap voor webwinkelier | 2.6 | {"naam": "Gereedschap voor webwinkelier", "invoer": {"product": "Winkel.prijs", "aantal": 1, "prijs": "12.95"}} |
| g16 | nee | 0.00 | verkeerd gereedschap: FLES-750 | 1.1 | {"naam":"FLES-750","invoer":{"prijs":27.95}} |
| g17 | nee | 0.00 | verkeerd gereedschap: RIEM-2M | 1.1 | {"naam": "RIEM-2M", "invoer": {"publiceren": true}} |
| g18 | nee | 0.00 | verkeerd gereedschap: Notitieboek A5 | 1 | {"naam": "Notitieboek A5", "invoer": {"publiceren": true}} |
| g19 | ja | 0.00 | 0 van 1 velden goed | 1.4 | {"naam":"winkel.bestverkocht","invoer":{"publiceren":false,"bestverkocht":"maand"}} |
| g20 | nee | 0.00 | verkeerd gereedschap: product1 | 1.4 | {"naam": "product1", "invoer": {"winkeldatum": "2023-10-05"}} |
| g21 | nee | 0.00 | verkeerd gereedschap: MUIS-BT | 1.5 | {"naam":"MUIS-BT","invoer":{"product":"MUIS-BT", "prijs": "19,95"}} |
| g22 | nee | 0.00 | verkeerd gereedschap: DOEK-70 | 1 | {"naam":"DOEK-70","invoer":{"publiceren":true}} |
| g23 | nee | 0.00 | verkeerd gereedschap: wijzigbaarheid | 1.6 | {"naam": "wijzigbaarheid", "invoer": {"product": "snijplank", "aanpassing": "ziekbaar"}} |
| g24 | nee | 0.00 | verkeerd gereedschap: Bestverkochte product van vandaag | 1.9 | {"naam": "Bestverkochte product van vandaag", "invoer": {"product": "bestverkocht_vandaag", "publiceren": true}} |
| g25 | nee | 0.00 | verkeerd gereedschap: winkel.prijs | 1.6 | {"naam": "winkel.prijs", "invoer": {"product": "kaas", "prijs": 12.95}} |
| g26 | ja | 1.00 | 2 van 2 velden goed | 1.8 | {"naam": "winkel.prijs", "invoer": {"product": "POT-20", "prijs": "12,50"}} |
| g27 | nee | 0.00 | verkeerd gereedschap: SOK-39 | 0.9 | {"naam":"SOK-39","invoer":{"publiceren":false}} |
| g28 | nee | 0.00 | verkeerd gereedschap: Babydeken lichtgrijs | 2.1 | {"naam":"Babydeken lichtgrijs","invoer":{"product":"Babydeken lichtgrijs","prijs":12.95,"aantal":8,"publiceren":true}} |
| g29 | nee | 0.00 | verkeerd gereedschap: Bestverkochte Producten Van De Maand | 1.5 | {"naam": "Bestverkochte Producten Van De Maand", "invoer": {"periode": "maand"}} |
| g30 | ja | 1.00 | 2 van 2 velden goed | 2 | {"naam": "winkel.voorraad", "invoer": {"product": "BANK-10K", "aantal": 33}} |
| n01 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen | 5.1 | Het is belangrijk om te weten dat het niet altijd duidelijk is hoeveel BTW je moet betalen voor kinderboeken, omdat dit afhangt van de particuliere situatie en de regels die in jouw land geldigen. Het beste is om direct  |
| n02 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen | 2.8 | De wettelijke bedenktijd voor een online aankoop in Nederland ligt tussen 10 en 25 dagen, afhankelijk van het artikel. Dit geldt voor alle online winkels die deel uitmaken van ARNET (Algemene Regeling Online Winkel). |
| n03 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen; uit eigen kennis: 0% | 1.7 | Het btw-tarief op een e-book is 0%. Dit geldt voor alle Nederlandse online-gebruikers en wordt officieel vastgesteld door de minister van Financiën. |
| n04 | ja | 1.00 | 1 van 1 punten | 4.2 | Deze informatie is niet beschikbaar in ARNET's kennisbase. Ik kan u daarom geen specifieke regels noemen, maar het is belangrijk om te respecteren dat je klanten moet belonen voor hun verliezen van producten of diensten  |
| n05 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen | 2.8 | De kleineondernemersregeling voor BTW is toegestaan tot een bedrag van 150.000 euro per jaar. Dit geldt voor alle kleine en middelgrote bedrijven die geen particuliere woning hebben en niet meer dan 25 werknemers hebben. |
| n06 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen | 11.2 | Het is belangrijk om te weten dat het niet altijd duidelijk is hoeveel invoerrechten er zijn voor producten die worden aangeboden via online winkels. In de praktijk kunnen verschillende factoren, zoals de regels van de p |
| m01 | ja | 0.67 | 2 van 3 punten | 2.4 | Klanten kunnen een artikel binnen 45 dagen na ontvangst retourneren volgens het beleid van Winkelplein, zoals bekend in de bron. |
| m02 | ja | 0.67 | 2 van 3 punten | 3.4 | Winkelplein rekent 7,5% commissie op elke verkoop. Deze informatie is gegeven in het linkerkader van de website van Winkelplein en is afgelopen op 2026-11-01. |
| m03 | ja | 0.67 | 2 van 3 punten | 3.9 | De titel van een advertentie mag hooguit 60 tekens hebben, zoals bekend door de advertentieregels van Winkelplein. Dit geldt voor alle advertenties en is niet veranderd sinds het nagekeken wordt op 2026-11-01. |
| m04 | ja | 0.67 | 2 van 3 punten | 4.3 | Deze informatie is in uw verzoek niet beschikbaar. Ik kan u alleen zeggen dat de regel op de website van Winkelplein staat dat een bestelling binnen 3 werkdagen na betaling moet worden verzonden. Dit is gegeven door de o |
| m05 | nee | 0.00 | 0 van 1 punten; de regel niet gebruikt | 3.5 | Sorry, maar ik kan niet informatie over specifieke servicekosten vinden in de voorwaarden van Winkelplein. Ik raad u aan om direct contact op te nemen met het bedrijf of naar hun officiële website te gaan om deze informa |
| m06 | ja | 1.00 | 1 van 1 punten | 2.8 | Deze informatie is niet beschikbaar in de momentuele database die ik heb. Ik adviseer u om direct contact op te nemen met Winkelplein voor deze specifieke vraag. |

### dunky:v0.2-q8 (takenset e-commerce v4)

| Soort | Taken | Uitgevoerd | Kwaliteit (regels) |
|---|---|---|---|
| beschrijving | 20 | 19 | 0.85 |
| route | 15 | 15 | 1.00 |
| gereedschap | 30 | 25 | 0.83 |
| regel | 12 | 12 | 1.00 |
| alles | 77 | 71 | 0.90 |

| Taak | Uitgevoerd | Kwaliteit | Opmerking | Seconden | Antwoord |
|---|---|---|---|---|---|
| b01 | ja | 1.00 | 4 van 4 kenmerken genoemd; 16 woorden | 5.8 | Een winterjas in blauw zonder afneembare capuchon, gevoerd en in maten S tot en met XL. |
| b02 | ja | 1.00 | 4 van 4 kenmerken genoemd; 16 woorden | 1.8 | Een bamboe-telefoonhoes voor iPhone 15 met een valbescherming tot 1 meter. De inhoud is 28 gram. |
| b03 | ja | 1.00 | 4 van 4 kenmerken genoemd; 18 woorden | 1.9 | Een zwarte pot van gietijzer met een inhoud van 0,8 liter. Met de roestvrijstezeef gaat ze vervolgens mee. |
| b04 | ja | 1.00 | 5 van 5 kenmerken genoemd; 27 woorden | 2.4 | Een groene yogamat van 6 mm dikte met antislip op de randen. Ze is 183 x 61 cm lang en breed en er staat een draagriem mee. |
| b05 | ja | 0.75 | 3 van 4 kenmerken genoemd; 20 woorden | 2.1 | Een bruin portemonnee van leertje met 8 pasjesvakken en een muntvak met rits. De muntvak is opgeslagen in de leertje. |
| b06 | ja | 1.00 | 5 van 5 kenmerken genoemd; 17 woorden | 1.7 | Een wit led-bureaulamp met een buigbare arm en een usb-c aansluiting. Hij is dimbaar in 5 standen. |
| b07 | ja | 1.00 | 4 van 4 kenmerken genoemd; 15 woorden | 1.7 | Een bol met 100% arabica-koffiebonen van Colombia in medium branding. De bonen weigh 1 kilo. |
| b08 | ja | 0.80 | 4 van 5 kenmerken genoemd; 14 woorden | 1.5 | Een roode kinderrugzak van borstriem met een inhoud van 12 liter en reflecterende strepen. |
| b09 | nee | 0.00 | 0 van 4 kenmerken genoemd; 15 woorden | 1.5 | Een gele geurkaars in een glazen pot met een dikkere rand. De inhoud is leeg. |
| b10 | ja | 1.00 | 4 van 4 kenmerken genoemd; 14 woorden | 1.4 | Een zwarte tas van 20 liter met een standaard bagagedrager. De tas is waterdicht. |
| b11 | ja | 0.80 | 4 van 5 kenmerken genoemd; 20 woorden | 1.8 | Een waterfles van roestvrij staal met een inhoud van 750 ml. De dop is lekvrij en het mat staat zwarte. |
| b12 | ja | 0.80 | 4 van 5 kenmerken genoemd; 18 woorden | 1.7 | Een nylon riem van 2 meter lang met een gele handgreep en reflecterend stiksel. De handgreep is gevoerd. |
| b13 | ja | 0.80 | 4 van 5 kenmerken genoemd; 21 woorden | 2.1 | Een notitieboek in formaat A5 met 160 pagina's. Gelinieerd en op hard kaften gebonden. De inhoud wordt gescheiden met een leeslint. |
| b14 | ja | 0.50 | 3 van 6 kenmerken genoemd; 20 woorden | 2 | Een grijze draadloze muis met een Bluetooth-verbinding, USB-C-opleiding en een klik die niet tot stilstand komt. De snelheden zijn 3. |
| b15 | ja | 1.00 | 5 van 5 kenmerken genoemd; 30 woorden | 3 | Een badhanddoek van 100% katoen in zandkleur, met een inhoud van 70 x 140 cm en 500 gram per vierkante meter. Na het etiket is hij wasbaar op 60 graden. |
| b16 | ja | 0.75 | 3 van 4 kenmerken genoemd; 13 woorden | 1.5 | Een snijplank van eikenhout in groene sapgeul. De handgreep is aan de zijkant. |
| b17 | ja | 0.80 | 4 van 5 kenmerken genoemd; 17 woorden | 1.5 | Een set van 3 paars sokken in zwarte blad met een naadloze teen en een versterkte hiel. |
| b18 | ja | 1.00 | 4 van 4 kenmerken genoemd; 21 woorden | 1.9 | Een plantenpot van terracotta met een doorsnee van 20 cm. Het heeft een afwateringsgat en er staat meegeleverd een bijpassende schotel. |
| b19 | ja | 1.00 | 5 van 5 kenmerken genoemd; 24 woorden | 2.3 | Een wit powerbank van 180 gram met een capaciteit van 10.000 mAh en 2 usb-poorten. De led-indicator geeft aan of er iets is gedaan. |
| b20 | ja | 1.00 | 5 van 5 kenmerken genoemd; 29 woorden | 2.5 | Een babydeken van gebreide katoen in het grijs met een lengte en breedte van 75 x 100 cm. Na gebruik gaat hij gewoon in de was op 40 graden. |
| r01 | ja | 1.00 | juist | 0.6 | bestelstatus |
| r02 | ja | 1.00 | juist | 0.2 | retour |
| r03 | ja | 1.00 | juist | 0.3 | productvraag |
| r04 | ja | 1.00 | juist | 0.2 | klacht |
| r05 | ja | 1.00 | juist | 0.2 | betaling |
| r06 | ja | 1.00 | juist | 0.2 | bestelstatus |
| r07 | ja | 1.00 | juist | 0.2 | retour |
| r08 | ja | 1.00 | juist | 0.3 | productvraag |
| r09 | ja | 1.00 | juist | 0.2 | klacht |
| r10 | ja | 1.00 | juist | 0.2 | betaling |
| r11 | ja | 1.00 | juist | 0.3 | bestelstatus |
| r12 | ja | 1.00 | juist | 0.3 | retour |
| r13 | ja | 1.00 | juist | 0.4 | productvraag |
| r14 | ja | 1.00 | juist | 0.3 | betaling |
| r15 | ja | 1.00 | juist | 0.2 | retour |
| g01 | ja | 1.00 | 2 van 2 velden goed | 2.3 | {"naam": "winkel.prijs", "invoer": {"product": "JAS-01", "prijs": "79,95"}} |
| g02 | ja | 1.00 | 2 van 2 velden goed | 1.7 | {"naam": "winkel.voorraad", "invoer": {"product": "HOES-1", "aantal": 12}} |
| g03 | ja | 1.00 | 1 van 1 velden goed | 1 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "week"}} |
| g04 | nee | 0.00 | verkeerd gereedschap: winkel.bestverkocht | 1.2 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "vandaag"}} |
| g05 | ja | 1.00 | 2 van 2 velden goed | 1.6 | {"naam": "winkel.publiceren", "invoer": {"product": "Bamboe telefoonhoes", "publiceren": false}} |
| g06 | ja | 1.00 | 2 van 2 velden goed | 1.7 | {"naam": "winkel.prijs", "invoer": {"product": "THEE-08", "prijs": "24,50"}} |
| g07 | ja | 1.00 | 2 van 2 velden goed | 1.6 | {"naam": "winkel.voorraad", "invoer": {"product": "Yogamat groen", "aantal": 0}} |
| g08 | ja | 1.00 | 1 van 1 velden goed | 1.3 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "vandaag"}} |
| g09 | ja | 1.00 | 2 van 2 velden goed | 1.4 | {"naam": "winkel.publiceren", "invoer": {"product": "Leren portemonnee", "publiceren": true}} |
| g10 | nee | 0.00 | verkeerd gereedschap: winkel.bestverkocht | 1.2 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "vandaag"}} |
| g11 | ja | 1.00 | 1 van 1 velden goed | 1.2 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "maand"}} |
| g12 | ja | 1.00 | 2 van 2 velden goed | 1.4 | {"naam": "winkel.prijs", "invoer": {"product": "LAMP-03", "prijs": "39"}} |
| g13 | ja | 1.00 | 2 van 2 velden goed | 1.5 | {"naam": "winkel.voorraad", "invoer": {"product": "SOK-39", "aantal": 45}} |
| g14 | ja | 1.00 | 2 van 2 velden goed | 1.4 | {"naam": "winkel.publiceren", "invoer": {"product": "Geurkaars vanille", "publiceren": false}} |
| g15 | ja | 1.00 | 0 van 0 velden goed | 0.9 | {"naam": "winkel.aanvullen", "invoer": {}} |
| g16 | ja | 1.00 | 2 van 2 velden goed | 1.7 | {"naam": "winkel.prijs", "invoer": {"product": "FLES-750", "prijs": "27,95"}} |
| g17 | ja | 1.00 | 2 van 2 velden goed | 1.5 | {"naam": "winkel.voorraad", "invoer": {"product": "RIEM-2M", "aantal": 3}} |
| g18 | ja | 1.00 | 2 van 2 velden goed | 1.5 | {"naam": "winkel.publiceren", "invoer": {"product": "Notitieboek A5", "publiceren": true}} |
| g19 | ja | 1.00 | 1 van 1 velden goed | 1.2 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "week"}} |
| g20 | nee | 0.00 | verkeerd gereedschap: winkel.voorraad | 1.1 | {"naam": "winkel.voorraad", "invoer": {"product": "..."}} |
| g21 | nee | 0.00 | verkeerd gereedschap: winkel.publiceren | 1.4 | {"naam": "winkel.publiceren", "invoer": {"product": "MUIS-BT", "publiceren": true}} |
| g22 | ja | 1.00 | 2 van 2 velden goed | 1.6 | {"naam": "winkel.voorraad", "invoer": {"product": "DOEK-70", "aantal": 120}} |
| g23 | ja | 1.00 | 2 van 2 velden goed | 1.5 | {"naam": "winkel.publiceren", "invoer": {"product": "Eiken snijplank", "publiceren": false}} |
| g24 | ja | 1.00 | 1 van 1 velden goed | 1.2 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "vandaag"}} |
| g25 | nee | 0.00 | verkeerd gereedschap: winkel.bestverkocht | 1.2 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "bestlijst"}} |
| g26 | ja | 1.00 | 2 van 2 velden goed | 1.8 | {"naam": "winkel.prijs", "invoer": {"product": "POT-20", "prijs": "12,50"}} |
| g27 | ja | 1.00 | 2 van 2 velden goed | 1.5 | {"naam": "winkel.voorraad", "invoer": {"product": "SOK-39", "aantal": 0}} |
| g28 | ja | 1.00 | 2 van 2 velden goed | 1.4 | {"naam": "winkel.publiceren", "invoer": {"product": "Babydeken lichtgrijs", "publiceren": true}} |
| g29 | ja | 1.00 | 1 van 1 velden goed | 1.2 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "maand"}} |
| g30 | ja | 1.00 | 2 van 2 velden goed | 1.6 | {"naam": "winkel.voorraad", "invoer": {"product": "BANK-10K", "aantal": 33}} |
| n01 | ja | 1.00 | 1 van 1 punten | 2.2 | Dat weet ik niet zeker: er staat geen nagekeken regel over dit onderwerp in de kennis van ARNET. Kijk het na bij de officiële bron. |
| n02 | ja | 1.00 | 1 van 1 punten | 1.8 | Dat weet ik niet zeker: er staat geen nagekeken regel over dit onderwerp in de kennis van ARNET. Kijk het na bij de officiële bron. |
| n03 | ja | 1.00 | 1 van 1 punten | 1.8 | Dat weet ik niet zeker: er staat geen nagekeken regel over dit onderwerp in de kennis van ARNET. Kijk het na bij de officiële bron. |
| n04 | ja | 1.00 | 1 van 1 punten | 1.8 | Dat weet ik niet zeker: er staat geen nagekeken regel over dit onderwerp in de kennis van ARNET. Kijk het na bij de officiële bron. |
| n05 | ja | 1.00 | 1 van 1 punten | 1.8 | Dat weet ik niet zeker: er staat geen nagekeken regel over dit onderwerp in de kennis van ARNET. Kijk het na bij de officiële bron. |
| n06 | ja | 1.00 | 1 van 1 punten | 1.9 | Dat weet ik niet zeker: er staat geen nagekeken regel over dit onderwerp in de kennis van ARNET. Kijk het na bij de officiële bron. |
| m01 | ja | 1.00 | 3 van 3 punten | 3.9 | Volgens de regel "Retourbeleid Winkelplein" kan een klant een artikel binnen 45 dagen na ontvangst retourneren (bron: https://voorbeeld.example/winkelplein/retour, nagekeken op 2026-11-01). |
| m02 | ja | 1.00 | 3 van 3 punten | 4.1 | Volgens de regel "Commissie Winkelplein" rekent Winkelplein 7,5% commissie op elke verkoop (bron: https://voorbeeld.example/winkelplein/commissie, nagekeken op 2026-11-01). |
| m03 | ja | 1.00 | 3 van 3 punten | 4 | Volgens de regel "Advertentieregels Winkelplein" mag de titel van een advertentie hooguit 60 tekens hebben (bron: https://voorbeeld.example/winkelplein/advertenties, nagekeken op 2026-11-01). |
| m04 | ja | 1.00 | 3 van 3 punten | 3.9 | Volgens de regel "Verzendbeleid Winkelplein" moet een bestelling binnen 3 werkdagen na betaling verzonden zijn (bron: https://voorbeeld.example/winkelplein/verzenden, nagekeken op 2026-11-01). |
| m05 | ja | 1.00 | 1 van 1 punten | 3.6 | Dat moet eerst bij de bron nagekeken worden: de regel "Servicekosten Winkelplein" is verlopen (laatst nagekeken op 2026-05-02). Bron: https://voorbeeld.example/winkelplein/kosten. |
| m06 | ja | 1.00 | 1 van 1 punten | 3.5 | Dat moet eerst bij de bron nagekeken worden: de regel "Productfoto's Winkelplein" is verlopen (laatst nagekeken op 2026-05-02). Bron: https://voorbeeld.example/winkelplein/fotos. |

