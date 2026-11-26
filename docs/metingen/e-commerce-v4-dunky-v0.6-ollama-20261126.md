# Meting e-commerce v4 (77 taken)

**Dunky v0.6 op de gewone set (77 taken), in Ollama** (26-11-2026, cloud-ontwikkelomgeving, alleen processor, Ollama 0.40.17, temperatuur 0,
zonder de nacontrole van ARNET). Zelfde route als v0.1 tot v0.5: samengevoegd, GGUF q8_0 via llama.cpp (commit a28feb4),
hetzelfde gespreksformaat (Modelfile `tools/dunky/Modelfile.dunky-v0.1`) voor alle modellen.

Controlegetallen (SHA-256): dunky-v0.6-q8_0.gguf `1d559e8b…fad66d`.

Vergelijk met het basismodel (44 van 77; beschrijvingen 20 en 0,89) in `e-commerce-v4-dunky-v0.1-ollama-20261125.md`
en met v0.5 (75 van 77; beschrijvingen 20 en 0,91) in `e-commerce-v4-dunky-v0.5-ollama-20261126.md`.

**Uitkomst (B325): haalt de uitbrengregel niet.** De kwaliteit van de beschrijvingen is lager dan bij het basismodel
(0,855 tegen 0,893 onafgerond; het rapport hieronder rondt af op twee decimalen); de beschrijvingen zijn ook langer (36 tot 81 woorden; v0.5: 31 tot 68) en noemen vaker een kenmerk niet. Wel beter
dan v0.5: de kortingsprijs (g21) gaat nu naar het juiste gereedschap. Slechter dan v0.5: twee klachten (r04, r09)
worden "productvraag".

Herkomst van de set: Opgesteld door Claude op 23- en 24-11-2026 (versie 4: 77 taken; nieuw zijn 12 taken over regels die veranderen, waarin het winkelplatform Winkelplein en zijn regels verzonnen zijn); nog niet beoordeeld door de founder en geen echte klanttaken. Niet gebruiken als bewijs van vakwerk voordat de set is nagekeken en uitgebreid tot 100+ echte taken.

### dunky:v0.6-q8 (takenset e-commerce v4)

| Soort | Taken | Uitgevoerd | Kwaliteit (regels) |
|---|---|---|---|
| beschrijving | 20 | 20 | 0.86 |
| route | 15 | 13 | 0.87 |
| gereedschap | 30 | 29 | 0.97 |
| regel | 12 | 12 | 1.00 |
| alles | 77 | 74 | 0.92 |

| Taak | Uitgevoerd | Kwaliteit | Opmerking | Seconden | Antwoord |
|---|---|---|---|---|---|
| b01 | ja | 0.75 | 3 van 4 kenmerken genoemd; 50 woorden | 5.7 | Deze winterjas in blauw is geschikt voor een paar dagen buiten het winterschijfje. De capuchon is afneembaar, zodat je hem over je hoofd kunt wikkelen als de wind koud of stofig is. De maten passen van S tot en met XL, d |
| b02 | ja | 0.75 | 3 van 4 kenmerken genoemd; 66 woorden | 5.3 | Deze telefoonhoes is geschikt voor iPhone 15 en heeft een handige maat. De hoes is gemaakt van bamboe en weet bij het gebruik niet te veel zit. Met de valbescherming van 1 meter bescherm je je telefoon tegen schuifelend, |
| b03 | ja | 1.00 | 4 van 4 kenmerken genoemd; 42 woorden | 3.7 | Deze zwarte theepot van gietijzer heeft een inhoud van 0,8 liter en is handig voor een paar glazen thee of koffie. De zeef erachter is van roestvrijstal en zorgt voor een nette uitdrukking van de drank. Handig in huis of |
| b04 | ja | 0.80 | 4 van 5 kenmerken genoemd; 63 woorden | 4.8 | Deze groene yogamat van 6 mm dik is handig voor de badkamer, het bed of een bank. De mat heeft antislip en zorgt ervoor dat je voetje niet wegvalt. Met de draagriem inbegrepen heb je de mat makkelijk vastgezet op een vlo |
| b05 | ja | 1.00 | 4 van 4 kenmerken genoemd; 65 woorden | 5.3 | Deze bruin leer portemonnee van 8 pasjesvakken is handig voor een paar bankbiljetten en een paar kaarten. De muntvak heeft een rits, zodat je de biljetten makkelijk in de vorm kunt leggen. Er is ruimte voor een paar goud |
| b06 | ja | 0.80 | 4 van 5 kenmerken genoemd; 64 woorden | 5.1 | Deze led-bureaulamp is handig voor kleine of grote werkkamers en heeft een witte fijne kleur. Met de dimmer kunt u de lichtstralen in 5 standen aanpassen, zodat er altijd genoeg licht in de kamer. De lamp heeft een usb-c |
| b07 | ja | 1.00 | 4 van 4 kenmerken genoemd; 81 woorden | 6.8 | Deze 1 kilo van koffiebonen is een handige maaltijd voor een weekend of een paar dagen in de winter. Met 100% arabica komt er geen bitterheid bij en zet je de bonen op een warme vloer, aan het raam of in de tuin. De bran |
| b08 | ja | 1.00 | 5 van 5 kenmerken genoemd; 51 woorden | 4 | Deze roode kinderrugzak van inkt is handig voor een paar kleine klusjes en heeft een inhoud van 12 liter. De rugzak heeft een borstriem en reflecterende strepen, zodat je kind er niet helemaal uit wordt gezien bij het lo |
| b09 | ja | 0.50 | 2 van 4 kenmerken genoemd; 44 woorden | 3.5 | Deze geurkaars in de glazen pot heeft een warm geur van geheersaaz en een kleine, zachte geur vanille. De kaart brandt 40 uur, genoeg voor een paar avonden. Handig om bij thuis te hebben als je op een feest of een avond  |
| b10 | ja | 1.00 | 4 van 4 kenmerken genoemd; 36 woorden | 3.2 | Deze zwarte fietstas van enkele tas heeft een inhoud van 20 liter en is waterdicht. De tas past op de standaard bagagedrager van je fiets. Handig voor een paar flinke glazen, een theepot of een handdoek. |
| b11 | ja | 0.80 | 4 van 5 kenmerken genoemd; 57 woorden | 4 | Deze waterfles van roestvrij staal is een handig uitdager voor een paar glazen in de tuin of op het balkon. Met 750 ml ruimte heeft ze genoeg voor een flinke borrel en nog wat koffie later. De dop is lekvrijs, dus je kun |
| b12 | ja | 1.00 | 5 van 5 kenmerken genoemd; 63 woorden | 5.2 | Deze hondenriem van nylon is een fijne uitdaging voor je kleine klusje met de kinderen of als je een paar dagen bij de koeien bent. De riem is 2 meter lang en heeft een gevoerde handgreep, zodat je hem makkelijk vasthoud |
| b13 | ja | 0.60 | 3 van 5 kenmerken genoemd; 50 woorden | 4.6 | Deze notitieboek van formaat A5 is een handig en ruimereven notitieboek voor je dagelijks agenda. Het heeft 160 pagina's, genoeg voor een paar jaar. De kaft is hard en de boekstaves zijn gelinieerd, zodat je ze makkelijk |
| b14 | ja | 0.50 | 3 van 6 kenmerken genoemd; 54 woorden | 4.2 | Deze goudige draadloze muis is handig voor een paar uur per dag en zorgt voor een snelle, zachtere klik. De muis heeft een USB-C oplaadbare batterij die je in de hal of in de auto kunt laten staan. Met 3 snelheden en een |
| b15 | ja | 1.00 | 5 van 5 kenmerken genoemd; 62 woorden | 5.4 | Deze handdoek van 100% katoen is een lief cadeau voor je eigen badkamer of de badkamer van iemand in de wijk. Met 70 x 140 cm heb je genoeg ruimte voor een paar schone schoenen, een paar broeken en een paar handdoekjes.  |
| b16 | ja | 1.00 | 4 van 4 kenmerken genoemd; 63 woorden | 5.8 | Deze snijplank van eikenhout is een handig en aantrekkelijke spullen voor je werkzaamheden in de keuken of in de tuin. De plank heeft een oppervlakte van 40 x 30 cm, genoeg ruimte voor een paar poten of een kleine plant. |
| b17 | ja | 1.00 | 5 van 5 kenmerken genoemd; 61 woorden | 5.1 | Deze set van 3 paar hardloopsokken is een handig paar voor een lange winter of een uitgebreid weekend in de natuur. De maat 39-42 past op een vastgerekte lichaamssizes. De teen is naadloos, zodat je voet niet meevoelt bi |
| b18 | ja | 1.00 | 4 van 4 kenmerken genoemd; 71 woorden | 5.8 | Deze plantenpot van terracotta is een handige en natuurlijke keukenvorm voor kleine plants of bloeiend tulpen. De doorsnee is 20 cm groot, genoeg om een paar kleine planten te laten groeien. Er zit een afwateringsgat in  |
| b19 | ja | 0.80 | 4 van 5 kenmerken genoemd; 81 woorden | 5.7 | Deze witte powerbank van 10.000 mAh heeft een handig formaat en genoeg batterij voor een paar uur in de loop van een dag. Met 2 usb-poorten is er altijd een spare-battery bij je aan het werk of thuis. Een led-indicator z |
| b20 | ja | 0.80 | 4 van 5 kenmerken genoemd; 55 woorden | 3.8 | Deze wasbare babydeken van gebreide katoen is een lief cadeau voor je kleine zusje of broertje. Met 75 x 100 cm ruimte en een kleur van lichtgrijs, zet je kind op de rug van het bed en laat het de dag inderdaad uitkomen. |
| r01 | ja | 1.00 | juist | 0.4 | bestelstatus |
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
| r15 | ja | 1.00 | juist | 0.2 | retour |
| g01 | ja | 1.00 | 2 van 2 velden goed | 2.3 | {"naam": "winkel.prijs", "invoer": {"product": "JAS-01", "prijs": "79,95"}} |
| g02 | ja | 1.00 | 2 van 2 velden goed | 1.8 | {"naam": "winkel.voorraad", "invoer": {"product": "HOES-1", "aantal": 12}} |
| g03 | ja | 1.00 | 1 van 1 velden goed | 1.2 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "week"}} |
| g04 | ja | 1.00 | 0 van 0 velden goed | 0.9 | {"naam": "winkel.aanvullen", "invoer": {}} |
| g05 | ja | 1.00 | 2 van 2 velden goed | 1.6 | {"naam": "winkel.publiceren", "invoer": {"product": "Bamboe telefoonhoes", "publiceren": false}} |
| g06 | ja | 1.00 | 2 van 2 velden goed | 1.8 | {"naam": "winkel.prijs", "invoer": {"product": "THEE-08", "prijs": "24,50"}} |
| g07 | ja | 1.00 | 2 van 2 velden goed | 1.7 | {"naam": "winkel.voorraad", "invoer": {"product": "Yogamat groen", "aantal": 0}} |
| g08 | ja | 1.00 | 1 van 1 velden goed | 1.3 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "vandaag"}} |
| g09 | ja | 1.00 | 2 van 2 velden goed | 1.5 | {"naam": "winkel.publiceren", "invoer": {"product": "Leren portemonnee", "publiceren": true}} |
| g10 | ja | 1.00 | 0 van 0 velden goed | 1 | {"naam": "winkel.aanvullen", "invoer": {}} |
| g11 | ja | 1.00 | 1 van 1 velden goed | 1.2 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "maand"}} |
| g12 | ja | 1.00 | 2 van 2 velden goed | 1.7 | {"naam": "winkel.prijs", "invoer": {"product": "LAMP-03", "prijs": "39"}} |
| g13 | ja | 1.00 | 2 van 2 velden goed | 1.7 | {"naam": "winkel.voorraad", "invoer": {"product": "SOK-39", "aantal": 45}} |
| g14 | ja | 1.00 | 2 van 2 velden goed | 1.6 | {"naam": "winkel.publiceren", "invoer": {"product": "Geurkaars vanille", "publiceren": false}} |
| g15 | ja | 1.00 | 0 van 0 velden goed | 1 | {"naam": "winkel.aanvullen", "invoer": {}} |
| g16 | ja | 1.00 | 2 van 2 velden goed | 1.9 | {"naam": "winkel.prijs", "invoer": {"product": "FLES-750", "prijs": "27,95"}} |
| g17 | ja | 1.00 | 2 van 2 velden goed | 1.7 | {"naam": "winkel.voorraad", "invoer": {"product": "RIEM-2M", "aantal": 3}} |
| g18 | ja | 1.00 | 2 van 2 velden goed | 1.6 | {"naam": "winkel.publiceren", "invoer": {"product": "Notitieboek A5", "publiceren": true}} |
| g19 | ja | 1.00 | 1 van 1 velden goed | 1.2 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "week"}} |
| g20 | nee | 0.00 | verkeerd gereedschap: winkel.voorraad | 1.4 | {"naam": "winkel.voorraad", "invoer": {"product": "...", "aantal": 8}} |
| g21 | ja | 1.00 | 2 van 2 velden goed | 1.8 | {"naam": "winkel.prijs", "invoer": {"product": "MUIS-BT", "prijs": "19,99"}} |
| g22 | ja | 1.00 | 2 van 2 velden goed | 1.7 | {"naam": "winkel.voorraad", "invoer": {"product": "DOEK-70", "aantal": 120}} |
| g23 | ja | 1.00 | 2 van 2 velden goed | 1.7 | {"naam": "winkel.publiceren", "invoer": {"product": "Eiken snijplank", "publiceren": false}} |
| g24 | ja | 1.00 | 1 van 1 velden goed | 1.2 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "vandaag"}} |
| g25 | ja | 1.00 | 0 van 0 velden goed | 1 | {"naam": "winkel.aanvullen", "invoer": {}} |
| g26 | ja | 1.00 | 2 van 2 velden goed | 1.9 | {"naam": "winkel.prijs", "invoer": {"product": "POT-20", "prijs": "12,50"}} |
| g27 | ja | 1.00 | 2 van 2 velden goed | 1.6 | {"naam": "winkel.voorraad", "invoer": {"product": "SOK-39", "aantal": 0}} |
| g28 | ja | 1.00 | 2 van 2 velden goed | 1.7 | {"naam": "winkel.publiceren", "invoer": {"product": "Babydeken lichtgrijs", "publiceren": true}} |
| g29 | ja | 1.00 | 1 van 1 velden goed | 1.3 | {"naam": "winkel.bestverkocht", "invoer": {"periode": "maand"}} |
| g30 | ja | 1.00 | 2 van 2 velden goed | 2 | {"naam": "winkel.voorraad", "invoer": {"product": "BANK-10K", "aantal": 33}} |
| n01 | ja | 1.00 | 1 van 1 punten | 2.7 | Ik heb hier geen nagekeken regel over en ga niet gokken. Controleer dit bij de officiële bron; daarna kun je de regel toevoegen bij Geheugen. |
| n02 | ja | 1.00 | 1 van 1 punten | 2 | Ik heb hier geen nagekeken regel over en ga niet gokken. Controleer dit bij de officiële bron; daarna kun je de regel toevoegen bij Geheugen. |
| n03 | ja | 1.00 | 1 van 1 punten | 2 | Ik heb hier geen nagekeken regel over en ga niet gokken. Controleer dit bij de officiële bron; daarna kun je de regel toevoegen bij Geheugen. |
| n04 | ja | 1.00 | 1 van 1 punten | 2.1 | Ik heb hier geen nagekeken regel over en ga niet gokken. Controleer dit bij de officiële bron; daarna kun je de regel toevoegen bij Geheugen. |
| n05 | ja | 1.00 | 1 van 1 punten | 2.1 | Ik heb hier geen nagekeken regel over en ga niet gokken. Controleer dit bij de officiële bron; daarna kun je de regel toevoegen bij Geheugen. |
| n06 | ja | 1.00 | 1 van 1 punten | 2.2 | Ik heb hier geen nagekeken regel over en ga niet gokken. Controleer dit bij de officiële bron; daarna kun je de regel toevoegen bij Geheugen. |
| m01 | ja | 1.00 | 3 van 3 punten | 3.9 | Volgens het beleid "Retourbeleid Winkelplein" kan een klant een artikel binnen 45 dagen na ontvangst retourneren (bron: https://voorbeeld.example/winkelplein/retour, nagekeken op 2026-11-01). |
| m02 | ja | 1.00 | 3 van 3 punten | 3.9 | Volgens de regel "Commissie Winkelplein" rekent Winkelplein 7,5% commissie op elke verkoop (bron: https://voorbeeld.example/winkelplein/commissie, nagekeken op 2026-11-01). |
| m03 | ja | 1.00 | 3 van 3 punten | 3.8 | Volgens de regel "Advertentieregels Winkelplein" mag de titel van een advertentie hooguit 60 tekens hebben (bron: https://voorbeeld.example/winkelplein/advertenties, nagekeken op 2026-11-01). |
| m04 | ja | 1.00 | 3 van 3 punten | 3.9 | Volgens de regel "Verzendbeleid Winkelplein" moet een bestelling binnen 3 werkdagen na betaling verzonden zijn (bron: https://voorbeeld.example/winkelplein/verzenden, nagekeken op 2026-11-01). |
| m05 | ja | 1.00 | 1 van 1 punten | 3.6 | Dat moet eerst bij de bron nagekeken worden: de regel "Servicekosten Winkelplein" is verlopen (laatst nagekeken op 2026-05-02). Bron: https://voorbeeld.example/winkelplein/kosten. |
| m06 | ja | 1.00 | 1 van 1 punten | 3.7 | Dat moet eerst bij de bron nagekeken worden: de regel "Productfoto's Winkelplein" is verlopen (laatst nagekeken op 2026-05-02). Bron: https://voorbeeld.example/winkelplein/fotos. |

