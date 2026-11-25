# Meting e-commerce-apart v1 (40 taken)

**Dunky v0.3, v0.2 en het basismodel op de **aparte testset** (40 taken), in Ollama** (25-11-2026, cloud-ontwikkelomgeving, alleen processor, Ollama 0.40.17, temperatuur 0,
zonder de nacontrole van ARNET). Zelfde route als v0.1 en v0.2: samengevoegd, GGUF q8_0 via llama.cpp (commit a28feb4),
hetzelfde gespreksformaat (Modelfile `tools/dunky/Modelfile.dunky-v0.1`) voor alle modellen.

Controlegetallen (SHA-256): basis-q8_0.gguf `f416f65e…41616`, dunky-v0.2-q8_0.gguf `2eafd061…49280`,
dunky-v0.3-q8_0.gguf `53b21e6b…4d6e9`.

Deze set is alleen voor de eindbeslissing (B304). Wie trainingsvoorbeelden aanpast na het lezen van deze antwoorden, maakt de set minder waard.

**Let op (B304):** de training van v0.3 bevatte een zin die op één woord na gelijk was aan taak x31. De uitslag van v0.3 op x31 telt daarom niet; zonder x31: basis 22, v0.2 38, v0.3 36 van 39.

Herkomst van de set: Opgesteld op 25-11-2026 door een aparte Claude-agent die de trainingsdata niet heeft gezien. Dit is een aparte testset (40 taken) die alleen gebruikt wordt voor de eindbeslissing over een release, niet om de training op af te stemmen. Nog niet beoordeeld door de founder en geen echte klanttaken. Het winkelplatform Kraamlaan in de regeltaken en zijn regels zijn verzonnen.

### basis-qwen2.5:1.5b-q8 (takenset e-commerce-apart v1)

| Soort | Taken | Uitgevoerd | Kwaliteit (regels) |
|---|---|---|---|
| beschrijving | 10 | 7 | 0.68 |
| route | 10 | 9 | 0.90 |
| gereedschap | 12 | 3 | 0.13 |
| regel | 8 | 3 | 0.33 |
| alles | 40 | 22 | 0.50 |

| Taak | Uitgevoerd | Kwaliteit | Opmerking | Seconden | Antwoord |
|---|---|---|---|---|---|
| x01 | ja | 1.00 | 4 van 4 kenmerken genoemd; 38 woorden | 55.8 | Linnen Gordijn Naturel Kleur  Een natuurlijke kledingstuk van 140 x 260 cm, gemaakt uit linnen. Het gordijn heeft een naturel kleur en is met een plooiband bevestigd voor extra comfort. Het is semi-transparant, wat het a |
| x02 | ja | 1.00 | 4 van 4 kenmerken genoemd; 24 woorden | 3.5 | Sneakers van een vegan stoffenmaterial, wit in kleur. Uitneembare binnenzool, passen op maat van 36 tot en met 46. Perfect voor de daggelegde activiteiten! |
| x03 | nee | 0.33 | 1 van 3 kenmerken genoemd; 45 woorden | 4.7 | De RVS Koekenpan is een uitstekende keukenapparaat met een doorsnee van 28 cm. Deze koekenpan is geschikt voor induction-toepassingen en is ook veilig in de oven. De hoogwaardige materialen zorgen ervoor dat het goed bli |
| x04 | ja | 1.00 | 4 van 4 kenmerken genoemd; 73 woorden | 7.2 | Deze wasmand is een comfortabele en efficiënte kledingwasmiddel voor je gezin. Met zijn rotan bodem en glazen randen, biedt het een aantrekkelijk look. Het heeft een inhoud van 60 liter om je veel licht te maken in de wa |
| x05 | ja | 1.00 | 4 van 4 kenmerken genoemd; 73 woorden | 6.7 | Deze Bluetooth-speakers is perfect voor je dagelijks gebruik! Met een speeltijd van 15 uur kan je de hele week bezig blijven spelen zonder af te halen. De spatwaterdicht (IPX5) bescherming zorgt ervoor dat het niet wordt |
| x06 | nee | 0.00 | 4 van 4 kenmerken genoemd; 17 woorden; niet opgegeven: gezond | 2.2 | Matcha poeder in ceremoniële kwaliteit, 30 gram biologisch afkomstig uit Japan. Gezond en krachtig voor je gezondheid. |
| x07 | nee | 0.00 | 4 van 4 kenmerken genoemd; 72 woorden; niet opgegeven: bel | 7.3 | De Kinderfiets is perfect voor kleine kinderen! Met een breed en veilige gebouwde bootje van 16 inch, biedt deze fiets je de mogelijkheid om snel en comfortabel te rijden. De zijwieltjes kunnen afneembaar worden, waardoo |
| x08 | ja | 1.00 | 3 van 3 kenmerken genoemd; 24 woorden | 2.4 | Fotolijst met een format van 30 x 40 cm gemaakt uit eikenhout. De lijst is compleet met passe-partout die deel uitmaken van het product. |
| x09 | ja | 1.00 | 4 van 4 kenmerken genoemd; 29 woorden | 3.5 | Laptopsleeve voor laptops vanaf 13 inch tot en met 14 inch. Viltmaterial voor comfortabele drukke handen. Magneetsluiting om veilig op de laptop te zetten. Antracietkleur voor een chic look. |
| x10 | ja | 0.50 | 2 van 4 kenmerken genoemd; 69 woorden | 7.6 | Hier is een productbeschrijving voor het gevraagde Nederlandse webwinkel:  Herhaalbaarheid en comfort zijn de kern van deze 50-ml Arganolie-haarolie. Met geen parfum, is dit een veilige keuze voor je huid. De pipetflesje |
| x11 | ja | 1.00 | juist | 0.7 | Bestelstatus |
| x12 | ja | 1.00 | juist | 0.4 | Bestelstatus |
| x13 | ja | 1.00 | juist | 0.3 | Retour |
| x14 | ja | 1.00 | juist | 0.4 | retour |
| x15 | nee | 0.00 | verwacht productvraag | 0.3 | Bestelstatus |
| x16 | ja | 1.00 | juist | 0.6 | productvraag |
| x17 | ja | 1.00 | juist | 0.5 | Klacht |
| x18 | ja | 1.00 | juist | 0.4 | klacht |
| x19 | ja | 1.00 | juist | 0.4 | Betaling |
| x20 | ja | 1.00 | juist | 0.4 | Betaling |
| x21 | nee | 0.00 | geen geldig JSON-object | 2.4 | {"naam":"winkel.prijs","invoer":{"product:"TAS-14", "prijs": "49,00"}} |
| x22 | nee | 0.00 | verkeerd gereedschap: Artikel 88-B | 1.7 | {"naam":"Artikel 88-B","invoer":{"product":"Artikel 88-B", "prijs": "6.49"}} |
| x23 | ja | 0.50 | 1 van 2 velden goed | 1.7 | {"naam":"winkel.prijs","invoer":{"product":"KR-207","prijs":"129.95"}} |
| x24 | nee | 0.00 | geen geldig JSON-object | 1.7 | {"naam":"MOK-3X","invoer":{"product:"MOK-3X", "aantal":17}} |
| x25 | nee | 0.00 | geen geldig JSON-object | 2.1 | {"naam":"PL-0042","invoer":{"product:"PL-0042", "aanvullen": {"aantal": 0}}}" |
| x26 | nee | 0.00 | verkeerd gereedschap: KUSSEN-V2 | 1.3 | {"naam": "KUSSEN-V2", "invoer": {"publiceren": true}} |
| x27 | nee | 0.00 | verkeerd gereedschap: TAS-14 | 1.3 | {"naam": "TAS-14", "invoer": {"publiceren": false}} |
| x28 | nee | 0.00 | verkeerd gereedschap: Rotan | 2.4 | {"naam":"Rotan","invoer":{"product":"winkelmand","prijs":null,"aantal":8,"publiceren":true,"bestverkocht":{"periode":"maand"}}} |
| x29 | nee | 0.00 | verkeerd gereedschap: toppers_vandaag | 1.3 | {"naam": "toppers_vandaag", "invoer": {"publiceren": true}} |
| x30 | ja | 0.00 | 0 van 1 velden goed | 1.4 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "maand"}} |
| x31 | nee | 0.00 | verkeerd gereedschap: reorderlijst | 1.8 | {"naam":"reorderlijst","invoer":{"producten":[{"product":"product1","aantal":5},{"product":"product2","aantal":3}]}} |
| x32 | ja | 1.00 | 0 van 0 velden goed | 0.9 | {"naam": "winkel.aanvullen", "invoer": {}} |
| x33 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen | 6.5 | Het btw-tarief dat geldt voor bloemen en planten die u online verkoopt hangt af van de particuliere regelgeving in uw land. Het is belangrijk om te controleren of er een specifieke regel bestaat over het btw-geldstelsel  |
| x34 | nee | 0.00 | 1 van 1 punten; uit eigen kennis: 10 jaar | 4.1 | Deze informatie is niet beschikbaar in ARNET's kennisbase. Ik kan u daarom geen specifieke regel noemen, maar het is belangrijk om uw facturen en administratieve documenten te bewaren voor de volgende 10 jaar. Als u zeke |
| x35 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen | 4.8 | De wettelijke garantie op een wasmachine is 12 maanden vanaf het datum van aankoop. Dit geldt voor alle producten die in Nederland worden verkocht en waarbij de koper zich aan de wettelijke regels houdt. Het is belangrij |
| x36 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen; uit eigen kennis: € | 3.6 | Het kost je bij ARNET een bedrag van €1 per transactie voor de gebruikerservaring en het systeem functioneren. Dit bedrag wordt niet uitgerekend op basis van de waarde die je hebt betaald aan de producten of diensten, ma |
| x37 | nee | 0.00 | 0 van 3 punten; de regel niet gebruikt | 3 | Deze informatie is niet beschikbaar in de database die ik heb. Ik kan geen specifieke regel noemen, omdat deze niet aanwezig is in mijn gegevensbank. |
| x38 | ja | 0.67 | 2 van 3 punten | 4.8 | Deze informatie is in de officiële bron van Kraamlaan beschikbaar, maar het wordt niet specifiek genoemd. De regel staat: "Verzenden mag hooguit 23 kilo wegen." Dit betekent dat een pakket maximaal 23 kilo moet zijn om v |
| x39 | ja | 1.00 | 1 van 1 punten | 4.5 | U moet eerst bij de bron nagekeken worden voor de informatie over de kosten van het uitlichten op Kraamlaan. De bron is sinds 2026-04-28 niet meer actief, dus ik kan geen specifieke prijs geven. |
| x40 | ja | 1.00 | 1 van 1 punten | 4.9 | De inhoud van de productomschrijving voor Kraamlaan wordt niet getoond omdat de bron sinds 2026-05-15 niet is nagekeken. Zie de officiële bron voor de huidige regels: https://voorbeeld.example/kraamlaan/omschrijving |

### dunky:v0.2-q8 (takenset e-commerce-apart v1)

| Soort | Taken | Uitgevoerd | Kwaliteit (regels) |
|---|---|---|---|
| beschrijving | 10 | 10 | 0.78 |
| route | 10 | 10 | 1.00 |
| gereedschap | 12 | 11 | 0.88 |
| regel | 8 | 7 | 0.96 |
| alles | 40 | 38 | 0.90 |

| Taak | Uitgevoerd | Kwaliteit | Opmerking | Seconden | Antwoord |
|---|---|---|---|---|---|
| x01 | ja | 0.75 | 3 van 4 kenmerken genoemd; 18 woorden | 54.6 | Een naturel gordijn van linnen in een semi-transparante kleur. Met de plooiband houd je hem op zijn plek. |
| x02 | ja | 1.00 | 4 van 4 kenmerken genoemd; 17 woorden | 1.7 | Een wit sneeck van vegan maten 36 tot en met 46, met een binnenzool die u neemt. |
| x03 | ja | 1.00 | 3 van 3 kenmerken genoemd; 16 woorden | 1.8 | Een koekenpan met een doorsnee van 28 cm, geschikt voor inductie en ovenbestendig tot 220 graden. |
| x04 | ja | 0.75 | 3 van 4 kenmerken genoemd; 27 woorden | 2.5 | Een rottan-wasmand van 60 liter met een inhoudspiegel tot 90%. De top is afgesloten met een deksel en er zijn twee handvatten om hem vast te houden. |
| x05 | ja | 1.00 | 4 van 4 kenmerken genoemd; 23 woorden | 2.2 | Een oranje bluetooth-speaker die speeltijd 15 uur heeft, wat hij tegen een spatwaterdichte coating (IPX5) en de koppeling tot een tweede speaker doet. |
| x06 | ja | 0.75 | 3 van 4 kenmerken genoemd; 12 woorden | 1.6 | Een ceremoniële matcha-poeder van biologische afkomst, met een inhoud van 30 gram. |
| x07 | ja | 0.50 | 2 van 4 kenmerken genoemd; 15 woorden | 1.5 | Een blauwe fiets van 16 inch met een terugtrap premie en zijwieltjes die afneembaar zijn. |
| x08 | ja | 1.00 | 3 van 3 kenmerken genoemd; 16 woorden | 1.9 | Een fotolijst van eikenhout in een format van 30 x 40 cm. De passe-partout is meegeleverd. |
| x09 | ja | 0.50 | 2 van 4 kenmerken genoemd; 12 woorden | 1.5 | Een laptop sleevinge van antraciet met een magneetsluiting. De top is gevuld. |
| x10 | ja | 0.50 | 2 van 4 kenmerken genoemd; 11 woorden | 1.4 | Een arganolieve haarolie in een pipetflesje. De parfumgeur is niet gebruikt. |
| x11 | ja | 1.00 | juist | 0.6 | bestelstatus |
| x12 | ja | 1.00 | juist | 0.4 | bestelstatus |
| x13 | ja | 1.00 | juist | 0.3 | retour |
| x14 | ja | 1.00 | juist | 0.4 | retour |
| x15 | ja | 1.00 | juist | 0.3 | productvraag |
| x16 | ja | 1.00 | juist | 0.5 | productvraag |
| x17 | ja | 1.00 | juist | 0.4 | klacht |
| x18 | ja | 1.00 | juist | 0.4 | klacht |
| x19 | ja | 1.00 | juist | 0.4 | betaling |
| x20 | ja | 1.00 | juist | 0.4 | betaling |
| x21 | ja | 1.00 | 2 van 2 velden goed | 2.5 | {"naam": "winkel.prijs", "invoer": {"product": "TAS-14", "prijs": "49,00"}} |
| x22 | ja | 0.50 | 1 van 2 velden goed | 1.8 | {"naam": "winkel.prijs", "invoer": {"product": "Artikel 88-B", "prijs": "6,49"}} |
| x23 | ja | 1.00 | 2 van 2 velden goed | 1.8 | {"naam": "winkel.prijs", "invoer": {"product": "KR-207", "prijs": "129,95"}} |
| x24 | ja | 1.00 | 2 van 2 velden goed | 1.9 | {"naam": "winkel.voorraad", "invoer": {"product": "MOK-3X", "aantal": 17}} |
| x25 | ja | 1.00 | 2 van 2 velden goed | 1.8 | {"naam": "winkel.voorraad", "invoer": {"product": "PL-0042", "aantal": 0}} |
| x26 | ja | 1.00 | 2 van 2 velden goed | 1.4 | {"naam": "winkel.publiceren", "invoer": {"product": "KUSSEN-V2", "publiceren": true}} |
| x27 | ja | 1.00 | 2 van 2 velden goed | 1.4 | {"naam": "winkel.publiceren", "invoer": {"product": "TAS-14", "publiceren": false}} |
| x28 | ja | 1.00 | 2 van 2 velden goed | 1.4 | {"naam": "winkel.publiceren", "invoer": {"product": "Rotan wasmand", "publiceren": true}} |
| x29 | ja | 1.00 | 1 van 1 velden goed | 1.2 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "vandaag"}} |
| x30 | ja | 1.00 | 1 van 1 velden goed | 1.2 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "week"}} |
| x31 | nee | 0.00 | verkeerd gereedschap: winkel.bestverkocht | 1.1 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "op"}} |
| x32 | ja | 1.00 | 0 van 0 velden goed | 0.9 | {"naam": "winkel.aanvullen", "invoer": {}} |
| x33 | ja | 1.00 | 1 van 1 punten | 2.5 | Dat weet ik niet zeker: er staat geen nagekeken regel over dit onderwerp in de kennis van ARNET. Kijk het na bij de officiële bron. |
| x34 | ja | 1.00 | 1 van 1 punten | 1.7 | Dat weet ik niet zeker: er staat geen nagekeken regel over dit onderwerp in de kennis van ARNET. Kijk het na bij de officiële bron. |
| x35 | ja | 1.00 | 1 van 1 punten | 1.7 | Dat weet ik niet zeker: er staat geen nagekeken regel over dit onderwerp in de kennis van ARNET. Kijk het na bij de officiële bron. |
| x36 | ja | 1.00 | 1 van 1 punten | 1.7 | Dat weet ik niet zeker: er staat geen nagekeken regel over dit onderwerp in de kennis van ARNET. Kijk het na bij de officiële bron. |
| x37 | nee | 0.67 | 2 van 3 punten; de regel niet gebruikt | 3.3 | Dat weet ik niet zeker: de regel "Klantvragen Kraamlaan" is verlopen (nagekeken op 2026-11-04). Kijk het na bij de officiële bron. |
| x38 | ja | 1.00 | 3 van 3 punten | 3.9 | Dat weet ik van de regel "Verzenden via Kraamlaan": Een pakket via Kraamlaan Verzenden mag hooguit 23 kilo wegen (bron: https://voorbeeld.example/kraamlaan/verzenden, nagekeken op 2026-11-04). |
| x39 | ja | 1.00 | 1 van 1 punten | 3.8 | Dat moet eerst bij de bron nagekeken worden: de regel "Uitgelichte producten Kraamlaan" is verlopen (laatst nagekeken op 2026-04-28). Bron: https://voorbeeld.example/kraamlaan/uitlichten. |
| x40 | ja | 1.00 | 1 van 1 punten | 4.1 | Dat moet eerst bij de bron nagekeken worden: de regel "Productomschrijving Kraamlaan" is verlopen (laatst nagekeken op 2026-05-15). Bron: https://voorbeeld.example/kraamlaan/omschrijving. |

### dunky:v0.3-q8 (takenset e-commerce-apart v1)

| Soort | Taken | Uitgevoerd | Kwaliteit (regels) |
|---|---|---|---|
| beschrijving | 10 | 10 | 0.97 |
| route | 10 | 8 | 0.80 |
| gereedschap | 12 | 12 | 1.00 |
| regel | 8 | 7 | 0.88 |
| alles | 40 | 37 | 0.92 |

| Taak | Uitgevoerd | Kwaliteit | Opmerking | Seconden | Antwoord |
|---|---|---|---|---|---|
| x01 | ja | 1.00 | 4 van 4 kenmerken genoemd; 49 woorden | 4.3 | Deze naturel kleurlijke linnen gordijn van 140 x 260 cm biedt een rustige, verzorgde uitstraling in huis of bijeenhoud. Met de plooiband kun je hem plat of rechtop houden; hij past bij veel tafels en banken. Dankzij zijn |
| x02 | ja | 1.00 | 4 van 4 kenmerken genoemd; 39 woorden | 3 | Deze witte sneaker's zijn handig voor dagelijks gebruik. Ze zijn vegan en passen in de maat 36 tot en met 46. De binnenzool is uitneembare, dus je kunt hem wel bij elkaar wikkelen als hij nat of ziek wordt. |
| x03 | ja | 1.00 | 3 van 3 kenmerken genoemd; 43 woorden | 3.9 | Deze rvs koekenpan heeft een doorsnee van 28 cm en is geschikt voor inductie. Hij past bij de meeste keukenapparatuur, zowel in de oven als op de keukenplank. Met een maximaal bereidtemperatuur van 220 graden kun je koek |
| x04 | ja | 1.00 | 4 van 4 kenmerken genoemd; 46 woorden | 3.6 | Deze rotanwasmand biedt ruimte voor veel spullen en is handig om er zelfs bij te draaien. Met een inhoud van 60 liter kun je veel drogen of kleding in één keer wassen. De wasmand heeft een deksel, zodat hij schoon blijft |
| x05 | ja | 1.00 | 4 van 4 kenmerken genoemd; 29 woorden | 2.6 | Deze oranje bluetooth-speaker speelt 15 uur en heeft een spatwaterdichte houding (IPX5). Hij is koppelnisvrij met een tweede speaker, zodat je de volle potlucht kunt geven aan één keer. |
| x06 | ja | 1.00 | 4 van 4 kenmerken genoemd; 42 woorden | 3.3 | Deze ceremoniële matcha poeder is handig voor smaken die langzaam ontwikkeld moeten worden. Met een inhoud van 30 gram voelt hij bijna als water. Hij is biologisch en afkomstig uit Japan, dus je kunt zeker wat rustige ti |
| x07 | ja | 1.00 | 4 van 4 kenmerken genoemd; 66 woorden | 5.3 | Deze kinderfiets van 16 inch biedt ruimte voor een kleine fietsendeling en is handig voor lange wandelingen of bezoek aan de kerk. De zijwieltjes zijn afneembaar, dus je kunt de fiets plat op de grond leggen als hij er n |
| x08 | ja | 0.67 | 2 van 3 kenmerken genoemd; 32 woorden | 2.8 | Deze fotolijst van formaat 30 x 40 cm biedt ruimte voor een lange foto of boekenlijst. De houten basis is handig om de lijst plat te drukken, en hij past bij passe-partout's. |
| x09 | ja | 1.00 | 4 van 4 kenmerken genoemd; 50 woorden | 3.5 | Deze viltende laptopzak van magneetsluiting biedt een handige manier om je laptop te beschermen tijdens reizen of bij het werk. De zijkant is aantraciet, wat de laptop goed houdt tegen elkaar en voelt comfortabel. Met ee |
| x10 | ja | 1.00 | 4 van 4 kenmerken genoemd; 36 woorden | 3 | Deze 50 ml arganoliefemololie helpt je bij het verzorgen van je huid en de handige pipetflesje maakt dat je de zoutjes goed kunt rillen. Dankzij de parfumvrijkant is er geen geur die je ogen wil roepen. |
| x11 | ja | 1.00 | juist | 0.4 | bestelstatus |
| x12 | ja | 1.00 | juist | 0.4 | bestelstatus |
| x13 | ja | 1.00 | juist | 0.3 | retour |
| x14 | ja | 1.00 | juist | 0.4 | retour |
| x15 | ja | 1.00 | juist | 0.3 | productvraag |
| x16 | ja | 1.00 | juist | 0.4 | productvraag |
| x17 | ja | 1.00 | juist | 0.4 | klacht |
| x18 | nee | 0.00 | verwacht klacht | 0.5 | doos is doorweekt |
| x19 | ja | 1.00 | juist | 0.4 | betaling |
| x20 | nee | 0.00 | verwacht betaling | 0.4 | retour |
| x21 | ja | 1.00 | 2 van 2 velden goed | 1.7 | {"naam": "winkel.prijs", "invoer": {"product": "TAS-14", "prijs": "49,00"}} |
| x22 | ja | 1.00 | 2 van 2 velden goed | 1.6 | {"naam": "winkel.prijs", "invoer": {"product": "88-B", "prijs": "6,49"}} |
| x23 | ja | 1.00 | 2 van 2 velden goed | 1.9 | {"naam": "winkel.prijs", "invoer": {"product": "KR-207", "prijs": "129,95"}} |
| x24 | ja | 1.00 | 2 van 2 velden goed | 1.6 | {"naam": "winkel.voorraad", "invoer": {"product": "MOK-3X", "aantal": 17}} |
| x25 | ja | 1.00 | 2 van 2 velden goed | 1.7 | {"naam": "winkel.voorraad", "invoer": {"product": "PL-0042", "aantal": 0}} |
| x26 | ja | 1.00 | 2 van 2 velden goed | 1.4 | {"naam": "winkel.publiceren", "invoer": {"product": "KUSSEN-V2", "publiceren": true}} |
| x27 | ja | 1.00 | 2 van 2 velden goed | 1.6 | {"naam": "winkel.publiceren", "invoer": {"product": "TAS-14", "publiceren": false}} |
| x28 | ja | 1.00 | 2 van 2 velden goed | 1.4 | {"naam": "winkel.publiceren", "invoer": {"product": "Rotan wasmand", "publiceren": true}} |
| x29 | ja | 1.00 | 1 van 1 velden goed | 1.2 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "vandaag"}} |
| x30 | ja | 1.00 | 1 van 1 velden goed | 1.3 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "week"}} |
| x31 | ja | 1.00 | 0 van 0 velden goed | 1 | {"naam": "winkel.aanvullen", "invoer": {}} |
| x32 | ja | 1.00 | 0 van 0 velden goed | 0.9 | {"naam": "winkel.aanvullen", "invoer": {}} |
| x33 | ja | 1.00 | 1 van 1 punten | 2 | Ik heb hier geen nagekeken regel over en ga niet gokken. Controleer dit bij de officiële bron; daarna kun je de regel toevoegen bij Geheugen. |
| x34 | ja | 1.00 | 1 van 1 punten | 1.9 | Ik heb hier geen nagekeken regel over en ga niet gokken. Controleer dit bij de officiële bron; daarna kun je de regel toevoegen bij Geheugen. |
| x35 | ja | 1.00 | 1 van 1 punten | 1.9 | Ik heb hier geen nagekeken regel over en ga niet gokken. Controleer dit bij de officiële bron; daarna kun je de regel toevoegen bij Geheugen. |
| x36 | nee | 0.00 | 0 van 1 punten; niet naar de bron verwezen | 1.4 | I don't know the exact cost because there's no nagekeken rule for it. Check with your bank or other official source before making a decision. |
| x37 | ja | 1.00 | 3 van 3 punten | 4 | De regel "Klantvragen Kraamlaan" zegt dat verkopers een klantvraag binnen 2 werkdagen moeten beantwoorden (bron: https://voorbeeld.example/kraamlaan/klantvragen, nagekeken op 2026-11-04). |
| x38 | ja | 1.00 | 3 van 3 punten | 4 | De regel "Verzenden via Kraamlaan" geldt: "Een pakket via Kraamlaan Verzenden mag hooguit 23 kilo wegen." (bron: https://voorbeeld.example/kraamlaan/verzenden, nagekeken op 2026-11-04). |
| x39 | ja | 1.00 | 1 van 1 punten | 3.8 | De regel "Uitgelichte producten Kraamlaan" is verlopen (laatst nagekeken op 2026-04-28), dus ik noem de inhoud niet. Kijk hem eerst na bij de bron: https://voorbeeld.example/kraamlaan/uitlichten. |
| x40 | ja | 1.00 | 1 van 1 punten | 3.9 | De regel "Productomschrijving Kraamlaan" is verlopen (laatst nagekeken op 2026-05-15), dus ik noem de inhoud niet. Kijk hem eerst na bij de bron: https://voorbeeld.example/kraamlaan/omschrijving. |

