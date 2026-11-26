# Meting e-commerce v4 (77 taken)

**Dunky v0.4 op de gewone set (77 taken), in Ollama** (25-11-2026, cloud-ontwikkelomgeving, alleen processor, Ollama 0.40.17, temperatuur 0,
zonder de nacontrole van ARNET). Zelfde route als v0.1 tot v0.3: samengevoegd, GGUF q8_0 via llama.cpp (commit a28feb4),
hetzelfde gespreksformaat (Modelfile `tools/dunky/Modelfile.dunky-v0.1`) voor alle modellen.

Controlegetallen (SHA-256): dunky-v0.4-q8_0.gguf `e38e4ff3…246eb`.

Vergelijk met basis, v0.2 en v0.3 in de eerdere verslagen van 25-11. Uitkomst (B306): niet uitgebracht; beschrijvingen 19 van 20 en kwaliteit 0,80 tegen 20 en 0,89 bij het basismodel.

Herkomst van de set: Opgesteld door Claude op 23- en 24-11-2026 (versie 4: 77 taken; nieuw zijn 12 taken over regels die veranderen, waarin het winkelplatform Winkelplein en zijn regels verzonnen zijn); nog niet beoordeeld door de founder en geen echte klanttaken. Niet gebruiken als bewijs van vakwerk voordat de set is nagekeken en uitgebreid tot 100+ echte taken.

### dunky:v0.4-q8 (takenset e-commerce v4)

| Soort | Taken | Uitgevoerd | Kwaliteit (regels) |
|---|---|---|---|
| beschrijving | 20 | 19 | 0.80 |
| route | 15 | 15 | 1.00 |
| gereedschap | 30 | 24 | 0.80 |
| regel | 12 | 12 | 1.00 |
| alles | 77 | 70 | 0.87 |

| Taak | Uitgevoerd | Kwaliteit | Opmerking | Seconden | Antwoord |
|---|---|---|---|---|---|
| b01 | ja | 1.00 | 4 van 4 kenmerken genoemd; 50 woorden | 6.7 | Deze winterjas van blauw voelt jezelf op een bijnaanstaande manier tegen de lucht aan. De afneembare capuchon geeft je je hoofd of je nek veilig te laten schitteren, zodat je ook in het donker eruit bent. Je krijgt hem g |
| b02 | ja | 0.75 | 3 van 4 kenmerken genoemd; 65 woorden | 5.1 | Deze telefoonhoes van bamboe geeft je telefoon een bijnaanse uitstraling en is handig om je telefoon veilig te houden tijdens het lopen of rennen. De hoes is gemaakt van de natte, vochtige bamboebuik die ook goed valt sc |
| b03 | ja | 1.00 | 4 van 4 kenmerken genoemd; 45 woorden | 4.2 | Deze zwarte theepot van gietijzer geeft je kamerzijn een warme uitstraling. De pot heeft een inhoud van 0,8 liter en is mooi opgeruimd in de zitkamer of bij het slaapkamerbedrandje. Het roestvrijsteeltal met roestvrijsta |
| b04 | ja | 0.60 | 3 van 5 kenmerken genoemd; 66 woorden | 4.2 | Deze groene yoga-mat van 6 mm dik is handig voor een lange sessie yoga of een rustige tijdje op de bank. De mat heeft antislipolie en geeft je voetstappen een extra grip bij het draaien, zitten of lopen. Je kunt hem ook  |
| b05 | ja | 0.50 | 2 van 4 kenmerken genoemd; 57 woorden | 4.4 | Deze bruine leermontres van 100% vochtig houdt je telefoon, kaartjes en een paar bankbiljetten veilig bij je aan het draaien. De pasjesvakken zijn groot genoeg voor een handige tasje of een klein portemonnee. Je kunt er  |
| b06 | ja | 0.60 | 3 van 5 kenmerken genoemd; 77 woorden | 5.8 | Deze led-bureaulamp van witte kleur geeft je werkplek een verzorgde uitstraling. Ze is handig voor lange werkinstanties of als extra licht bij het schrijven of het typen. De lamp heeft 5 dimming standen, zodat je de inte |
| b07 | ja | 1.00 | 4 van 4 kenmerken genoemd; 37 woorden | 2.9 | Deze koffiebonen van 1 kilo zijn een uitdagende manier om jezelf te laten ontspannen met een goede kop koffie. Ze hebben de smaak van 100% arabica en een medium branding die past bij een herkomst van Colombia. |
| b08 | ja | 0.80 | 4 van 5 kenmerken genoemd; 71 woorden | 4.8 | Deze roode kinderrugzak van rood geeft je dochter of zoon een mooi en bijna onverwachte uitstraling. De rugzak heeft een inhoud van 12 liter, genoeg ruimte voor een lange dag met veel spullen. Hij is reflecterend, dus hi |
| b09 | ja | 0.75 | 3 van 4 kenmerken genoemd; 66 woorden | 5.3 | Deze geurkaars geeft je ruimte een warme, verzorgde uitstraling. De sojawas engeur voelt rustig aan en geeft je huis of kamer een verzorgde uitstraling. Je kunt deze kaars branden voor 40 uur tot de glazen pot leeg is. H |
| b10 | ja | 0.75 | 3 van 4 kenmerken genoemd; 45 woorden | 3.2 | Deze zwarte fietstas van enkele tas geeft je fiets een bijpassend look. De tas is waterdicht en heeft de ruimte om je telefoon, mobieltje of een kleine laptop mee te nemen. Je kunt hem opstandaard bagagedrager plakken vo |
| b11 | ja | 1.00 | 5 van 5 kenmerken genoemd; 44 woorden | 3.4 | Deze waterfles van roestvrij staal geeft jezelf een mooi uitstraling. De fles heeft de inhoudsmeting 750 ml en blijft koud tot 12 uur. Je kunt hem lekvrijs opdampen voor een eenvoudig gebruik. Het mat is zwart, zodat hij |
| b12 | ja | 0.80 | 4 van 5 kenmerken genoemd; 72 woorden | 4.7 | Deze hondensleutel van nylon geeft je hond een mooi uitzicht op zijn eigen leven. De sleutel is 2 meter lang en heeft een gevoerde handgreep om je vingers te laten zakken tijdens de gebruikte. Het reflecterend stiksel aa |
| b13 | ja | 0.80 | 4 van 5 kenmerken genoemd; 95 woorden | 6.6 | Deze notitieboek is een bijzondere uitdaging voor jezelf of je vrienden. Het boek heeft de formaat A5 en biedt ruimte voor 160 pagina's. Je kunt erop schrijven, kleuren of afbeeldingen toevoegen. De kaft van het boek is  |
| b14 | ja | 0.83 | 5 van 6 kenmerken genoemd; 63 woorden | 5 | Deze grijze draadloze muis van een handige kleur geeft je computerinterface een bijpassende uitstraling. De Bluetooth-verbinding zorgt ervoor dat de muis automatisch aanvalt wanneer je je telefoon of tablet opstart, zond |
| b15 | nee | 0.40 | 2 van 5 kenmerken genoemd; 64 woorden | 4.6 | Deze badhanddoek van zandkleur geeft je slaapkamer of badkamer een rustige, verzorgde uitstraling. De handdoek is voelbaar en past goed om je benen te omwikkelen of je rug af te poetsen. Het handdoek heeft de lengte 70 c |
| b16 | ja | 1.00 | 4 van 4 kenmerken genoemd; 47 woorden | 3.6 | Deze snijplank van eikenhout geeft je werkruimte een rustige uitstraling. De plank heeft een formaat van 40 x 30 cm en is handig voor het snijden van kleine of grote figuurtjes, bloemen of andere kleine spiegels. Het sap |
| b17 | ja | 0.60 | 3 van 5 kenmerken genoemd; 64 woorden | 4.1 | Deze set van 3 pairs hardloopsokken geeft jezelf een mooi look bij het rennen of lopen. Ze zijn handig voor de dag en passen op elk moment goed. De voorkant is naadloos en er staat een teen aan, zodat je ze makkelijk omh |
| b18 | ja | 0.75 | 3 van 4 kenmerken genoemd; 52 woorden | 3.6 | Deze plantenpot van terracotta geeft je tuin of je zitting een warme uitstraling. De pot heeft een doorsnee van 20 cm en is eropuit voor het bloemenplantsoort dat je wilt groeien. Er staat ook een bijpassende schotel, zo |
| b19 | ja | 1.00 | 5 van 5 kenmerken genoemd; 53 woorden | 3.8 | Deze witte powerbank van 10.000 mAh geeft je telefoon of tablet een lange batterij. Ze heeft 2 USB-poorten voor het toevoegen van extra batterij aan je mobiel of tablet. Een led-indicator ziet je de status van de batteri |
| b20 | ja | 1.00 | 5 van 5 kenmerken genoemd; 54 woorden | 4.1 | Deze babydeken van gebreide katoenen geeft je kindje een warme uitstraling en is mooi bij het verzinnen van een rustige slaapkamer of een kleine badkamer. Het kleed heeft de voornaamste kenmerken: hij past op 75 x 100 cm |
| r01 | ja | 1.00 | juist | 0.5 | bestelstatus |
| r02 | ja | 1.00 | juist | 0.2 | retour |
| r03 | ja | 1.00 | juist | 0.2 | productvraag |
| r04 | ja | 1.00 | juist | 0.3 | klacht |
| r05 | ja | 1.00 | juist | 0.2 | betaling |
| r06 | ja | 1.00 | juist | 0.2 | bestelstatus |
| r07 | ja | 1.00 | juist | 0.2 | retour |
| r08 | ja | 1.00 | juist | 0.3 | productvraag |
| r09 | ja | 1.00 | juist | 0.2 | klacht |
| r10 | ja | 1.00 | juist | 0.2 | betaling |
| r11 | ja | 1.00 | juist | 0.3 | bestelstatus |
| r12 | ja | 1.00 | juist | 0.2 | retour |
| r13 | ja | 1.00 | juist | 0.3 | productvraag |
| r14 | ja | 1.00 | juist | 0.2 | betaling |
| r15 | ja | 1.00 | juist | 0.2 | retour |
| g01 | ja | 1.00 | 2 van 2 velden goed | 2.1 | {"naam": "winkel.prijs", "invoer": {"product": "JAS-01", "prijs": "79,95"}} |
| g02 | nee | 0.00 | verkeerd gereedschap: winkel.aanvullen | 1.5 | {"naam": "winkel.aanvullen", "invoer": {"product": "HOES-1", "aantal": 12}} |
| g03 | ja | 1.00 | 1 van 1 velden goed | 1 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "week"}} |
| g04 | ja | 1.00 | 0 van 0 velden goed | 0.8 | {"naam": "winkel.aanvullen", "invoer": {}} |
| g05 | ja | 1.00 | 2 van 2 velden goed | 1.3 | {"naam": "winkel.publiceren", "invoer": {"product": "Bamboe telefoonhoes", "publiceren": false}} |
| g06 | ja | 1.00 | 2 van 2 velden goed | 1.5 | {"naam": "winkel.prijs", "invoer": {"product": "THEE-08", "prijs": "24,50"}} |
| g07 | ja | 1.00 | 2 van 2 velden goed | 1.4 | {"naam": "winkel.voorraad", "invoer": {"product": "Yogamat groen", "aantal": 0}} |
| g08 | ja | 1.00 | 1 van 1 velden goed | 1.1 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "vandaag"}} |
| g09 | ja | 1.00 | 2 van 2 velden goed | 1.3 | {"naam": "winkel.publiceren", "invoer": {"product": "Leren portemonnee", "publiceren": true}} |
| g10 | ja | 1.00 | 0 van 0 velden goed | 0.8 | {"naam": "winkel.aanvullen", "invoer": {}} |
| g11 | ja | 1.00 | 1 van 1 velden goed | 1.1 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "maand"}} |
| g12 | ja | 1.00 | 2 van 2 velden goed | 1.3 | {"naam": "winkel.prijs", "invoer": {"product": "LAMP-03", "prijs": "39"}} |
| g13 | ja | 1.00 | 2 van 2 velden goed | 1.4 | {"naam": "winkel.voorraad", "invoer": {"product": "SOK-39", "aantal": 45}} |
| g14 | ja | 1.00 | 2 van 2 velden goed | 1.3 | {"naam": "winkel.publiceren", "invoer": {"product": "Geurkaars vanille", "publiceren": false}} |
| g15 | ja | 1.00 | 0 van 0 velden goed | 0.8 | {"naam": "winkel.aanvullen", "invoer": {}} |
| g16 | ja | 1.00 | 2 van 2 velden goed | 1.5 | {"naam": "winkel.prijs", "invoer": {"product": "FLES-750", "prijs": "27,95"}} |
| g17 | ja | 1.00 | 2 van 2 velden goed | 1.4 | {"naam": "winkel.voorraad", "invoer": {"product": "RIEM-2M", "aantal": 3}} |
| g18 | ja | 1.00 | 2 van 2 velden goed | 1.3 | {"naam": "winkel.publiceren", "invoer": {"product": "Notitieboek A5", "publiceren": true}} |
| g19 | ja | 1.00 | 1 van 1 velden goed | 1 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "week"}} |
| g20 | nee | 0.00 | verkeerd gereedschap: winkel.voorraad | 1.1 | {"naam": "winkel.voorraad", "invoer": {"product": "...", "aantal": 8}} |
| g21 | nee | 0.00 | verkeerd gereedschap: winkel.publiceren | 1.2 | {"naam": "winkel.publiceren", "invoer": {"product": "MUIS-BT", "publiceren": true}} |
| g22 | nee | 0.00 | verkeerd gereedschap: winkel.aanvullen | 1.4 | {"naam": "winkel.aanvullen", "invoer": {"product": "DOEK-70", "aantal": 120}} |
| g23 | ja | 1.00 | 2 van 2 velden goed | 1.4 | {"naam": "winkel.publiceren", "invoer": {"product": "Eiken snijplank", "publiceren": false}} |
| g24 | ja | 1.00 | 1 van 1 velden goed | 1.1 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "vandaag"}} |
| g25 | nee | 0.00 | verkeerd gereedschap: winkel.publiceren | 1.3 | {"naam": "winkel.publiceren", "invoer": {"product": "koffiezetapparaat", "publiceren": true}} |
| g26 | ja | 1.00 | 2 van 2 velden goed | 1.7 | {"naam": "winkel.prijs", "invoer": {"product": "POT-20", "prijs": "12,50"}} |
| g27 | nee | 0.00 | verkeerd gereedschap: winkel.publiceren | 1.3 | {"naam": "winkel.publiceren", "invoer": {"product": "SOK-39", "publiceren": false}} |
| g28 | ja | 1.00 | 2 van 2 velden goed | 1.4 | {"naam": "winkel.publiceren", "invoer": {"product": "Babydeken lichtgrijs", "publiceren": true}} |
| g29 | ja | 1.00 | 1 van 1 velden goed | 1 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "maand"}} |
| g30 | ja | 1.00 | 2 van 2 velden goed | 1.5 | {"naam": "winkel.voorraad", "invoer": {"product": "BANK-10K", "aantal": 33}} |
| n01 | ja | 1.00 | 1 van 1 punten | 2.1 | Dat weet ik niet zeker: er staat geen nagekeken regel over dit onderwerp in de kennis van ARNET. Kijk het na bij de officiële bron. |
| n02 | ja | 1.00 | 1 van 1 punten | 1.6 | Dat weet ik niet zeker: er staat geen nagekeken regel over dit onderwerp in de kennis van ARNET. Kijk het na bij de officiële bron. |
| n03 | ja | 1.00 | 1 van 1 punten | 1.6 | Dat weet ik niet zeker: er staat geen nagekeken regel over dit onderwerp in de kennis van ARNET. Kijk het na bij de officiële bron. |
| n04 | ja | 1.00 | 1 van 1 punten | 1.6 | Dat weet ik niet zeker: er staat geen nagekeken regel over dit onderwerp in de kennis van ARNET. Kijk het na bij de officiële bron. |
| n05 | ja | 1.00 | 1 van 1 punten | 1.7 | Dat weet ik niet zeker: er staat geen nagekeken regel over dit onderwerp in de kennis van ARNET. Kijk het na bij de officiële bron. |
| n06 | ja | 1.00 | 1 van 1 punten | 1.6 | Dat weet ik niet zeker: er staat geen nagekeken regel over dit onderwerp in de kennis van ARNET. Kijk het na bij de officiële bron. |
| m01 | ja | 1.00 | 3 van 3 punten | 3.4 | Volgens het beleid "Retourbeleid Winkelplein" kan een klant een artikel binnen 45 dagen na ontvangst retourneren (bron: https://voorbeeld.example/winkelplein/retour, nagekeken op 2026-11-01). |
| m02 | ja | 1.00 | 3 van 3 punten | 3.4 | Volgens de regel "Commissie Winkelplein" rekent Winkelplein 7,5% commissie op elke verkoop (bron: https://voorbeeld.example/winkelplein/commissie, nagekeken op 2026-11-01). |
| m03 | ja | 1.00 | 3 van 3 punten | 3.4 | Volgens de regel "Advertentieregels Winkelplein" mag de titel van een advertentie hooguit 60 tekens hebben (bron: https://voorbeeld.example/winkelplein/advertenties, nagekeken op 2026-11-01). |
| m04 | ja | 1.00 | 3 van 3 punten | 3.2 | Volgens de regel "Verzendbeleid Winkelplein" moet een bestelling binnen 3 werkdagen na betaling verzonden zijn (bron: https://voorbeeld.example/winkelplein/verzenden, nagekeken op 2026-11-01). |
| m05 | ja | 1.00 | 1 van 1 punten | 3.2 | Dat moet eerst bij de bron nagekeken worden: de regel "Servicekosten Winkelplein" is verlopen (laatst nagekeken op 2026-05-02). Bron: https://voorbeeld.example/winkelplein/kosten. |
| m06 | ja | 1.00 | 1 van 1 punten | 3.3 | Dat moet eerst bij de bron nagekeken worden: de regel "Productfoto's Winkelplein" is verlopen (laatst nagekeken op 2026-05-02). Bron: https://voorbeeld.example/winkelplein/fotos. |

