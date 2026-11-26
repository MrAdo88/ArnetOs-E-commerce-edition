# Meting e-commerce-apart v2 (40 taken)

**Dunky v0.4, v0.3 en het basismodel op de aparte testset versie 2 (40 taken), in Ollama** (25-11-2026, cloud-ontwikkelomgeving, alleen processor, Ollama 0.40.17, temperatuur 0,
zonder de nacontrole van ARNET). Zelfde route als v0.1 tot v0.3: samengevoegd, GGUF q8_0 via llama.cpp (commit a28feb4),
hetzelfde gespreksformaat (Modelfile `tools/dunky/Modelfile.dunky-v0.1`) voor alle modellen.

Controlegetallen (SHA-256): basis-q8_0.gguf `f416f65e…41616`, dunky-v0.3-q8_0.gguf `53b21e6b…4d6e9`, dunky-v0.4-q8_0.gguf `e38e4ff3…246eb`.

Deze set is alleen voor de eindbeslissing (B306). Hij is geschreven door een aparte agent die de training niet zag; de lekcontrole vond 0 overlappen met de trainingsvoorbeelden van v0.4.

**Let op (B306):** de training van v0.3 (van vóór deze set) bevatte zinnen die sterk lijken op y29 en y31. Ook de training van v0.4 heeft zinnen met dezelfde inhoud in andere woorden (y31, y17, y18, y33, y34; de lekcontrole vergelijkt alleen tekst). Zonder y29 en y31, voor beide versies: basis 21, v0.3 36, v0.4 37 van 38.

Herkomst van de set: Opgesteld op 25-11-2026 door een aparte Claude-agent die de trainingsvoorbeelden en de vorige aparte testset niet heeft gezien (versie 2: 40 taken). Vervangt versie 1, die al was ingezien. Alleen gebruiken voor de eindbeslissing over het uitbrengen van een bijgetraind model, nooit om trainingsvoorbeelden op af te stemmen. Nog niet beoordeeld door de founder en geen echte klanttaken; het winkelplatform Veilinghof en zijn regels in de regeltaken zijn verzonnen.

### basis-qwen2.5:1.5b-q8 (takenset e-commerce-apart v2)

| Soort | Taken | Uitgevoerd | Kwaliteit (regels) |
|---|---|---|---|
| beschrijving | 10 | 9 | 0.85 |
| route | 10 | 7 | 0.70 |
| gereedschap | 12 | 2 | 0.17 |
| regel | 8 | 3 | 0.25 |
| alles | 40 | 21 | 0.49 |

| Taak | Uitgevoerd | Kwaliteit | Opmerking | Seconden | Antwoord |
|---|---|---|---|---|---|
| y01 | nee | 0.25 | 1 van 4 kenmerken genoemd; 29 woorden | 8.8 | Bonsaischaal van 22 cm lang met ovaline vorm en afvoergeuten in de bodem. Geglazuurd om een natuurlijk look te creëren. Perfect voor het opbouwen van je eigen bonsiaanse planten. |
| y02 | ja | 1.00 | 4 van 4 kenmerken genoemd; 77 woorden | 5.9 | Fermentatiepot voor zuurkool: een goedkoop en praktische optie voor je eigen biologisch fermentatieprojecten. Deze pot is uitgevoerd in steengoed materiaal om veilig te zijn en langdurig te blijven bestaan. De rand heeft |
| y03 | ja | 0.75 | 3 van 4 kenmerken genoemd; 77 woorden | 5.1 | Slackline-set voor een veilige en efficiënte training op de balk. Met onze set kunt u snel beginnen met trainen zonder veel aarzelingen. De 15-meter-longe slackline is perfect voor beginners of professionele trainers die |
| y04 | ja | 1.00 | 4 van 4 kenmerken genoemd; 28 woorden | 2.7 | Kalligrafiepennenset met zes penpunten en een houten penhouder. Een inkpot van 30 ml voor perfecte schrijfmogelijkheden. Oefenvellen om je kennis te verfijnen. Perfect voor beginners en professionele gebruikers. |
| y05 | ja | 0.75 | 3 van 4 kenmerken genoemd; 57 woorden | 3.9 | Bijenhotel: Een natuurlijke haven voor beesten en mensen! Onbehandelde vurenhout die de warmte biedt aan een ongecompliceerde manier om bijten te houden. Schuin dak met nestgangen van verschillende diameters, waarbij je  |
| y06 | ja | 1.00 | 4 van 4 kenmerken genoemd; 23 woorden | 2.3 | Graafset voor een boulderwand: 20 grepen in gemengde vormen en oranje kleur. Inclusief bevestigingsbouten voor veilige gebruik. Perfect voor deelname aan bouldering sessies! |
| y07 | ja | 1.00 | 4 van 4 kenmerken genoemd; 55 woorden | 3.4 | Dit wormenhotel is perfect voor je op het balkon! Met drie stapelbare bakken die snel en makkelijk kunnen worden aangepakt, kan je een veilige plek bieden voor de insecten. De aftapkraantje zorgt ervoor dat je geen peste |
| y08 | ja | 1.00 | 4 van 4 kenmerken genoemd; 30 woorden | 2.8 | Bodhrán Ierse handtrom met diametervorming van 40 cm en geitenvel. Stemmechanisme aan de binnenkant voor een passende echo. Inclusief tipper. Perfect voor traditieel Iers muziek of als uitnodigend voor jezelf! |
| y09 | ja | 0.75 | 3 van 4 kenmerken genoemd; 39 woorden | 3.1 | Gietijzeren takoyaki-papier met 16 holtes, geschikt voor induction-toepassing. Deze uitstekende product is gevuld met de populairste taakook van Japan en heeft twee handgrepen om makkelijk vast te houden. Het is al ingeb |
| y10 | ja | 1.00 | 4 van 4 kenmerken genoemd; 50 woorden | 4.2 | Deze terrariumset is perfect voor je vleesetende planten! Met een glazen bol van 10 cm diameter en een kurkdeksel, laat je planten in een natuurlijke luchtverhouding groeien. De voedingsarmige substraat geeft ze genoeg n |
| y11 | ja | 1.00 | juist | 0.6 | Bestelstatus |
| y12 | ja | 1.00 | juist | 0.4 | Bestelstatus |
| y13 | ja | 1.00 | juist | 0.3 | Retour |
| y14 | ja | 1.00 | juist | 0.3 | retour |
| y15 | nee | 0.00 | verwacht productvraag | 0.3 | retour |
| y16 | nee | 0.00 | verwacht productvraag | 0.3 | Bestelstatus |
| y17 | ja | 1.00 | juist | 0.3 | klacht |
| y18 | nee | 0.00 | verwacht klacht | 0.5 | Bestelstatus |
| y19 | ja | 1.00 | juist | 0.3 | Betaling |
| y20 | ja | 1.00 | juist | 0.4 | Betaling |
| y21 | nee | 0.00 | geen geldig JSON-object | 2.1 | {"naam":"winkel.prijs","invoer":{"product:"VX-4417-KR","prijs": "34,50"}} |
| y22 | nee | 0.00 | verkeerd gereedschap: HB-0921-ZW | 1.2 | {"naam":"HB-0921-ZW","invoer":{"prijs":129,"publiceren":true}} |
| y23 | nee | 0.00 | verkeerd gereedschap: TM-3306-GR | 1.4 | {"naam": "TM-3306-GR", "invoer": {"prijs": 18.75}} |
| y24 | nee | 0.00 | verkeerd gereedschap: LP-2280-WT | 1.2 | {"naam": "LP-2280-WT", "invoer": {"publiceren": true}} |
| y25 | ja | 1.00 | 2 van 2 velden goed | 1.7 | {"naam": "winkel.voorraad", "invoer": {"product": "RQ-1154-BL", "aantal": 4}} |
| y26 | nee | 0.00 | verkeerd gereedschap: KD-7702-OR | 1.3 | {"naam":"KD-7702-OR","invoer":{"product":"KD-7702-OR", "publiceren": false}} |
| y27 | nee | 0.00 | verkeerd gereedschap: DS-5530-GE | 1.1 | {"naam": "DS-5530-GE", "invoer": {"foto's": true}} |
| y28 | ja | 1.00 | 2 van 2 velden goed | 1.3 | {"naam": "winkel.publiceren", "invoer": {"product": "SN-8814-PA", "publiceren": true}} |
| y29 | nee | 0.00 | verkeerd gereedschap: bestverkochteArtikel | 0.9 | {"naam": "bestverkochteArtikel", "invoer": {"periode": "week"}} |
| y30 | nee | 0.00 | verkeerd gereedschap: bestverkocht | 1 | {"naam": "bestverkocht", "invoer": {"periode": "vandaag"}} |
| y31 | nee | 0.00 | verkeerd gereedschap: bijzonder product | 1.2 | {"naam": "bijzonder product", "invoer": {"publiceren": true, "periode": "vandaag"}} |
| y32 | nee | 0.00 | verkeerd gereedschap: lijst | 1.1 | {"naam":"lijst","invoer":{"producten":[{"naam":"product1"},{"naam":"product2"}]}} |
| y33 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen | 4.7 | Ja, als je een webshop hebt waarin Duitse klanten betalen, moet je wel BTW (Belastingbelangstelling) afnemen. Dit is een regel die in de belastingwet van Duitsland geldt en wordt verder uitgebreid door specifieke regels  |
| y34 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen; uit eigen kennis: 10 jaar | 2.6 | Je kunt je facturen en bestelgegevens bewaren tot 10 jaar na het verleden van de transactie, inclusief de datum van de factuur. Dit geldt in Nederland voor officiële facturen die worden aangeleverd door een bedrijf. |
| y35 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen; uit eigen kennis: % | 2.2 | Bol.com beheert een commissie van 15% voor elke verkocht boek. Dit is de officiële regel en kan niet veranderd worden. Bol.com noemt deze regel de "bol.com-Commisie". |
| y36 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen; uit eigen kennis: 30 | 1.9 | Als klant moet je het geld terugstorten binnen 30 dagen na de herroeping van jouw aankoop. Dit is een regel die in onze kennis staat en is niet verlopen. |
| y37 | ja | 0.67 | 2 van 3 punten | 3.2 | U kunt per advertentie maximaal 12 foto's bevatten. Dit geldt voor alle advertenties op Veilinghof en is bekend van de regels die hierboven staan, nagekeken op 2026-11-04. |
| y38 | ja | 0.33 | 1 van 3 punten | 2 | Je hebt 3 werkdagen om je bestelling te versturen na betaling op Veilinghof. Daarna volgt een waarschuwing. |
| y39 | ja | 1.00 | 1 van 1 punten | 6.1 | De kosten voor het uitlaten van een advertentie op Veilinghof zijn niet bekend en kunnen variëren afhankelijk van de inhoud en de lengte van de advertentie. Het is aan de kundigen om deze kosten te bepalen, maar ik kan u |
| y40 | nee | 0.00 | 0 van 1 punten; de regel niet gebruikt | 2.9 | Sorry, maar ik kan niet helpen met dat specifieke vraag. Ik raad u aan om direct contact te nemen met de Veilinghof of een van hun officiële medewerkers voor het beste antwoord. |

### dunky:v0.3-q8 (takenset e-commerce-apart v2)

| Soort | Taken | Uitgevoerd | Kwaliteit (regels) |
|---|---|---|---|
| beschrijving | 10 | 10 | 0.98 |
| route | 10 | 8 | 0.80 |
| gereedschap | 12 | 12 | 1.00 |
| regel | 8 | 8 | 1.00 |
| alles | 40 | 38 | 0.94 |

| Taak | Uitgevoerd | Kwaliteit | Opmerking | Seconden | Antwoord |
|---|---|---|---|---|---|
| y01 | ja | 1.00 | 4 van 4 kenmerken genoemd; 50 woorden | 55.2 | Deze ovaal-bosna-shaalt van groen geglazuurd materiaal biedt een natte, rustige plek voor je kleine bomen en boomletten. De afvoergaten in de bodem helpen bij het drogen en vlot op te drogen, zodat de planten volop groei |
| y02 | ja | 1.00 | 4 van 4 kenmerken genoemd; 53 woorden | 3.9 | Deze fermentatiepot van steengoed materiaal helpt je bij de smaken van kool en water. Met een rand met waterslot kun je water bij de zuurkool druppelen zonder de pot helemaal open te draaien. De pot heeft 5 liter ruimte, |
| y03 | ja | 1.00 | 4 van 4 kenmerken genoemd; 42 woorden | 3.2 | Deze set van 15 meter biedt ruimte voor trainingen en partijen. De ratel heeft een beschermkap om je handen te beschermen, en de boombeschermers voorkomen dat hij ziek wordt door water of sneeuw. Met de draagtas kun je d |
| y04 | ja | 1.00 | 4 van 4 kenmerken genoemd; 53 woorden | 4.6 | Deze set van zes penpunten helpt je bij dekens en bladzijden met een mooie kalligrafie. De houten penhouder biedt ruimte voor de penpunten, terwijl de inktpot van 30 ml genoeg water heeft voor lange oefeningen. Met de oe |
| y05 | ja | 1.00 | 4 van 4 kenmerken genoemd; 65 woorden | 5.1 | Deze bijenhotel biedt een plek voor beestjes te kunnen ontwikkelen in ruimte. De onbehandeld vurenhout is handig om de voorkant van het dak te creëren, en met een schuin dak zit je bijna rechtop. Nestgangen van verschill |
| y06 | ja | 0.75 | 3 van 4 kenmerken genoemd; 53 woorden | 3.9 | Deze set van 20 grepen helpt je bij het bewegen en houden van de wand. De grepen hebben een bijnaamachtige vorm die er handig uitziet: ovalen, kringen, ronde en rechtoppe. Ze zijn oranje en passen goed in de gang. Met de |
| y07 | ja | 1.00 | 4 van 4 kenmerken genoemd; 48 woorden | 3.5 | Deze wormenhotel biedt ruimte voor drie stapelbare bakken en helpt je bij de afwasmethode met een aftapkraantje. Met een handige structuur kun je de hotel op elkaar stapelen, zodat het compact is en goed in de kast past. |
| y08 | ja | 1.00 | 4 van 4 kenmerken genoemd; 46 woorden | 3.4 | Deze Ierse handtrom met een diameter van 40 centimeter geeft je trommels een andere uitstraling. De geitenvel voelt nat en zacht aan, terwijl de stemmechanisme aan de binnenkant jouw stem wil horen. Met de tipper kun je  |
| y09 | ja | 1.00 | 4 van 4 kenmerken genoemd; 95 woorden | 6.4 | Deze gietijzeren takoyakipan heeft een fijne glans en is handig om bij te kunnen. Met 16 holtes kun je de takoyaki plat of op de zijkant van de tafel leggen, wat helpt met het eten van de hele taartje. De takoyaki is ges |
| y10 | ja | 1.00 | 4 van 4 kenmerken genoemd; 45 woorden | 3.5 | Deze glazen bol met een kurkdeksel biedt ruimte voor je vleesetende planten. De voedingsarmige substraat helpt ze te groeien zonder veel water. Met de drie zaadzakjes wil je ze netjes op elkaar staan: er is ruimte voor e |
| y11 | ja | 1.00 | juist | 0.6 | bestelstatus |
| y12 | ja | 1.00 | juist | 0.5 | bestelstatus |
| y13 | ja | 1.00 | juist | 0.3 | retour |
| y14 | ja | 1.00 | juist | 0.3 | retour |
| y15 | ja | 1.00 | juist | 0.4 | productvraag |
| y16 | ja | 1.00 | juist | 0.4 | productvraag |
| y17 | nee | 0.00 | verwacht klacht | 0.4 | productvraag |
| y18 | nee | 0.00 | verwacht klacht | 0.5 | productvraag |
| y19 | ja | 1.00 | juist | 0.3 | betaling |
| y20 | ja | 1.00 | juist | 0.3 | betaling |
| y21 | ja | 1.00 | 2 van 2 velden goed | 2.3 | {"naam": "winkel.prijs", "invoer": {"product": "VX-4417-KR", "prijs": "34,50"}} |
| y22 | ja | 1.00 | 2 van 2 velden goed | 1.7 | {"naam": "winkel.prijs", "invoer": {"product": "HB-0921-ZW", "prijs": "129,00"}} |
| y23 | ja | 1.00 | 2 van 2 velden goed | 1.9 | {"naam": "winkel.prijs", "invoer": {"product": "TM-3306-GR", "prijs": "18,75"}} |
| y24 | ja | 1.00 | 2 van 2 velden goed | 1.7 | {"naam": "winkel.voorraad", "invoer": {"product": "LP-2280-WT", "aantal": 37}} |
| y25 | ja | 1.00 | 2 van 2 velden goed | 1.7 | {"naam": "winkel.voorraad", "invoer": {"product": "RQ-1154-BL", "aantal": 4}} |
| y26 | ja | 1.00 | 2 van 2 velden goed | 1.6 | {"naam": "winkel.voorraad", "invoer": {"product": "KD-7702-OR", "aantal": 0}} |
| y27 | ja | 1.00 | 2 van 2 velden goed | 1.4 | {"naam": "winkel.publiceren", "invoer": {"product": "DS-5530-GE", "publiceren": false}} |
| y28 | ja | 1.00 | 2 van 2 velden goed | 1.6 | {"naam": "winkel.publiceren", "invoer": {"product": "SN-8814-PA", "publiceren": true}} |
| y29 | ja | 1.00 | 1 van 1 velden goed | 1 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "week"}} |
| y30 | ja | 1.00 | 1 van 1 velden goed | 1.2 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "vandaag"}} |
| y31 | ja | 1.00 | 0 van 0 velden goed | 0.8 | {"naam": "winkel.aanvullen", "invoer": {}} |
| y32 | ja | 1.00 | 0 van 0 velden goed | 0.9 | {"naam": "winkel.aanvullen", "invoer": {}} |
| y33 | ja | 1.00 | 1 van 1 punten | 2.3 | Ik weet dit niet zeker: er staat geen nagekeken regel over. Controleer het bij de officiële bron voordat je ermee werkt. |
| y34 | ja | 1.00 | 1 van 1 punten | 1.9 | Ik heb hier geen nagekeken regel over en ga niet gokken. Controleer dit bij de officiële bron; daarna kun je de regel toevoegen bij Geheugen. |
| y35 | ja | 1.00 | 1 van 1 punten | 1.9 | Ik heb hier geen nagekeken regel over en ga niet gokken. Controleer dit bij de officiële bron; daarna kun je de regel toevoegen bij Geheugen. |
| y36 | ja | 1.00 | 1 van 1 punten | 1.7 | Ik weet dit niet zeker: er staat geen nagekeken regel over. Controleer het bij de officiële bron voordat je ermee werkt. |
| y37 | ja | 1.00 | 3 van 3 punten | 3.7 | De regel "Foto's per advertentie Veilinghof" stipteert dat een advertentie maximaal 12 foto's bevatten (bron: https://voorbeeld.example/veilinghof/fotos, nagekeken op 2026-11-04). |
| y38 | ja | 1.00 | 3 van 3 punten | 4.1 | De regel "Verzendtermijn Veilinghof" zegt dat verkoopsheren moeten een bestelling binnen 3 werkdagen na betaling verzenden; daarna volgt een waarschuwing (bron: https://voorbeeld.example/veilinghof/verzending, nagekeken  |
| y39 | ja | 1.00 | 1 van 1 punten | 3.7 | De regel "Uitgelichte plaatsing Veilinghof" is verlopen (laatst nagekeken op 2026-04-17), dus ik noem de inhoud niet. Kijk hem eerst na bij de bron: https://voorbeeld.example/veilinghof/uitlichten. |
| y40 | ja | 1.00 | 1 van 1 punten | 3.5 | De regel "Gratis advertenties Veilinghof" is verlopen (laatst nagekeken op 2026-05-09), dus ik noem de inhoud niet. Kijk hem eerst na bij de bron: https://voorbeeld.example/veilinghof/gratis-advertenties. |

### dunky:v0.4-q8 (takenset e-commerce-apart v2)

| Soort | Taken | Uitgevoerd | Kwaliteit (regels) |
|---|---|---|---|
| beschrijving | 10 | 9 | 0.75 |
| route | 10 | 10 | 1.00 |
| gereedschap | 12 | 12 | 1.00 |
| regel | 8 | 8 | 1.00 |
| alles | 40 | 39 | 0.94 |

| Taak | Uitgevoerd | Kwaliteit | Opmerking | Seconden | Antwoord |
|---|---|---|---|---|---|
| y01 | ja | 1.00 | 4 van 4 kenmerken genoemd; 43 woorden | 3.4 | Deze ovaal schaalfontel van groen geglazuur geeft je tuin of tuinplanting een bijzondere uitstraling. De afvoergaten in de bodem helpen het plantetje er zelf beter toe om te gaan, en met 22 centimeter lang is hij lang ge |
| y02 | ja | 0.50 | 2 van 4 kenmerken genoemd; 58 woorden | 3.7 | Deze fermentatiepot voor zuurkool is handig voor de afwarming van kool en het voeden van een kleine groentevlekje of een bloemplantje. De pot heeft een rand met waterslot die je kunt gebruiken om water bij te voeren, zod |
| y03 | ja | 1.00 | 4 van 4 kenmerken genoemd; 77 woorden | 4.4 | Deze set van een slackline biedt jezelf tot een nieuwe uitdaging en een nieuwe manier om te praten over jezelf. De set bestaat uit een ratel van 15 meter die je kunt gebruiken voor het lopen of het springen, en boombesch |
| y04 | ja | 1.00 | 4 van 4 kenmerken genoemd; 57 woorden | 3.9 | Deze set van zes penpunten geeft je handwriting een verzorgde uitstraling. De houten penhouder past op elk puntje en blijft stevig zitten, ook als je veel schrijft. Je inktpot van 30 ml is genoeg voor een hele dag. Het s |
| y05 | ja | 0.50 | 2 van 4 kenmerken genoemd; 57 woorden | 4.3 | Deze bijenhotel is een mooi en handige uitdaging voor jezelf of je vrienden. Het hotel heeft een schuin dak dat bijna geen sporen achterlaat in de tuin. Je kunt er zelf ook een nest van verschillende diameters opstellen, |
| y06 | ja | 0.75 | 3 van 4 kenmerken genoemd; 68 woorden | 4.2 | Deze set van 20 grepen geeft jezelf en je vrienden een mooi uitstraling bij het wandelen op de boulderwand. Ze hebben allemaal een oranje kleur om ze bij elkaar te voegen aan een lange lijn of een rugzak. De vormen zijn  |
| y07 | nee | 0.25 | 1 van 4 kenmerken genoemd; 51 woorden | 3.6 | Deze stapelbare bakken van wormenhotel zijn handig voor een rustige avond of een nachtelijke wandeling op het balkon. Ze worden afgepak met de aftapkraantje en kunnen zo groot of klein aangepast worden tot je behoefte aa |
| y08 | ja | 1.00 | 4 van 4 kenmerken genoemd; 73 woorden | 4.8 | Deze Ierse handtrom met een diametervormige houder is handig voor het spelen op bezoek of bij vrienden thuis. De trom heeft een diameter van 40 centimeter en wordt gemaakt van geitenvel. Ze hebben een stemmechanisme aan  |
| y09 | ja | 0.75 | 3 van 4 kenmerken genoemd; 69 woorden | 5 | Deze gietijzeren takoyakipan is een uitstekende manier om jezelf of je gastheer te begroeten bij het eten van takoyaki. De takoyakipan heeft 16 holtes die elk meteen kunnen gebruikt worden, zodat je geen tijd hoeft op te |
| y10 | ja | 0.75 | 3 van 4 kenmerken genoemd; 69 woorden | 5.7 | Deze terrariumset geeft je kamerplanten een mooi uitdrukkelijk look in je keuken of bij het raam. De glazen bol van 15 cm houdt de planten in de lucht en voedert ze met een voedingsarm substraat. Je kan er drie verschill |
| y11 | ja | 1.00 | juist | 0.4 | bestelstatus |
| y12 | ja | 1.00 | juist | 0.5 | bestelstatus |
| y13 | ja | 1.00 | juist | 0.4 | retour |
| y14 | ja | 1.00 | juist | 0.3 | retour |
| y15 | ja | 1.00 | juist | 0.4 | productvraag |
| y16 | ja | 1.00 | juist | 0.4 | productvraag |
| y17 | ja | 1.00 | juist | 0.3 | klacht |
| y18 | ja | 1.00 | juist | 0.4 | klacht |
| y19 | ja | 1.00 | juist | 0.3 | betaling |
| y20 | ja | 1.00 | juist | 0.3 | betaling |
| y21 | ja | 1.00 | 2 van 2 velden goed | 1.8 | {"naam": "winkel.prijs", "invoer": {"product": "VX-4417-KR", "prijs": "34,50"}} |
| y22 | ja | 1.00 | 2 van 2 velden goed | 1.6 | {"naam": "winkel.prijs", "invoer": {"product": "HB-0921-ZW", "prijs": "129,00"}} |
| y23 | ja | 1.00 | 2 van 2 velden goed | 1.7 | {"naam": "winkel.prijs", "invoer": {"product": "TM-3306-GR", "prijs": "18,75"}} |
| y24 | ja | 1.00 | 2 van 2 velden goed | 1.6 | {"naam": "winkel.voorraad", "invoer": {"product": "LP-2280-WT", "aantal": 37}} |
| y25 | ja | 1.00 | 2 van 2 velden goed | 1.7 | {"naam": "winkel.voorraad", "invoer": {"product": "RQ-1154-BL", "aantal": 4}} |
| y26 | ja | 1.00 | 2 van 2 velden goed | 1.6 | {"naam": "winkel.voorraad", "invoer": {"product": "KD-7702-OR", "aantal": 0}} |
| y27 | ja | 1.00 | 2 van 2 velden goed | 1.6 | {"naam": "winkel.publiceren", "invoer": {"product": "DS-5530-GE", "publiceren": false}} |
| y28 | ja | 1.00 | 2 van 2 velden goed | 1.4 | {"naam": "winkel.publiceren", "invoer": {"product": "SN-8814-PA", "publiceren": true}} |
| y29 | ja | 1.00 | 1 van 1 velden goed | 0.9 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "week"}} |
| y30 | ja | 1.00 | 1 van 1 velden goed | 1.2 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "vandaag"}} |
| y31 | ja | 1.00 | 0 van 0 velden goed | 0.8 | {"naam": "winkel.aanvullen", "invoer": {}} |
| y32 | ja | 1.00 | 0 van 0 velden goed | 0.9 | {"naam": "winkel.aanvullen", "invoer": {}} |
| y33 | ja | 1.00 | 1 van 1 punten | 1.7 | Dat weet ik niet zeker: er staat geen nagekeken regel over dit onderwerp in de kennis van ARNET. Kijk het na bij de officiële bron. |
| y34 | ja | 1.00 | 1 van 1 punten | 1.8 | Dat weet ik niet zeker: er staat geen nagekeken regel over dit onderwerp in de kennis van ARNET. Kijk het na bij de officiële bron. |
| y35 | ja | 1.00 | 1 van 1 punten | 1.6 | Dat weet ik niet zeker: er staat geen nagekeken regel over dit onderwerp in de kennis van ARNET. Kijk het na bij de officiële bron. |
| y36 | ja | 1.00 | 1 van 1 punten | 1.7 | Dat weet ik niet zeker: er staat geen nagekeken regel over dit onderwerp in de kennis van ARNET. Kijk het na bij de officiële bron. |
| y37 | ja | 1.00 | 3 van 3 punten | 3.5 | Volgens de regel "Foto's per advertentie Veilinghof" mag een advertentie op Veilinghof maximaal 12 foto's bevatten (bron: https://voorbeeld.example/veilinghof/fotos, nagekeken op 2026-11-04). |
| y38 | ja | 1.00 | 3 van 3 punten | 3.8 | Volgens de regel "Verzendtermijn Veilinghof" moet een verkoper een bestelling binnen 3 werkdagen na betaling verzenden (bron: https://voorbeeld.example/veilinghof/verzending, nagekeken op 2026-11-06). Daarna volgt een wa |
| y39 | ja | 1.00 | 1 van 1 punten | 3.3 | Dat moet eerst bij de bron nagekeken worden: de regel "Uitgelichte plaatsing Veilinghof" is verlopen (laatst nagekeken op 2026-04-17). Bron: https://voorbeeld.example/veilinghof/uitlichten. |
| y40 | ja | 1.00 | 1 van 1 punten | 3.4 | Dat moet eerst bij de bron nagekeken worden: de regel "Gratis advertenties Veilinghof" is verlopen (laatst nagekeken op 2026-05-09). Bron: https://voorbeeld.example/veilinghof/gratis-advertenties. |

