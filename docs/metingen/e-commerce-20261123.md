# Meting e-commerce v1 (20 taken)

Gedraaid op 23-11-2026 in de cloud-ontwikkelomgeving (4 kernen, geen grafische kaart, Ollama 0.40.17, temperatuur 0) met
`cargo test --test arnet_meting -- --ignored`. Dit is een **nulmeting met mini-modellen** die zijn gekozen om hun
downloadgrootte; het zegt niets over modellen van bruikbare grootte. "Kwaliteit" is hier volledigheid volgens vaste
regels, geen oordeel over schrijfstijl.

Herkomst van de set: Opgesteld door Claude op 23-11-2026 als eerste kleine set; nog niet beoordeeld door de founder en geen echte klanttaken. Niet gebruiken als bewijs van vakwerk voordat de set is nagekeken en uitgebreid tot 100+ echte taken.

### smollm2:135m (takenset e-commerce v1)

| Soort | Taken | Uitgevoerd | Kwaliteit (regels) |
|---|---|---|---|
| beschrijving | 10 | 0 | 0.12 |
| route | 5 | 0 | 0.00 |
| gereedschap | 5 | 0 | 0.00 |
| alles | 20 | 0 | 0.06 |

| Taak | Uitgevoerd | Kwaliteit | Opmerking | Seconden | Antwoord |
|---|---|---|---|---|---|
| b01 | nee | 0.00 | 0 van 4 kenmerken genoemd; 34 woorden | 1.7 | Je schrijft productbeschrijvingen voor een Nederlandse webwinkel. Schrijf in het Nederlands, hooguit 120 woorden. Noem alle opgegeven kenmerken. Verzin geen eigenschappen, materialen, maten, prijzen of beloftes die niet  |
| b02 | nee | 1.00 | 4 van 4 kenmerken genoemd; 224 woorden; te lang | 4.7 | Bamboe telefoonhoes.  Bamboe telefoonhoes is a product that is designed to be used on the iPhone 15, with a weight of 28 grams, a weight capacity of 1 meter, and a weight capacity of 1 meter. The product is designed to b |
| b03 | nee | 0.00 | 0 van 4 kenmerken genoemd; 159 woorden; te lang | 3.9 | The Epot is a unique and innovative product designed to enhance the experience of outdoor enthusiasts. The Epot is a compact, portable, and inflatable inflatable inflatable inflatable inflatable inflatable inflatable inf |
| b04 | nee | 0.20 | 1 van 5 kenmerken genoemd; 6 woorden | 3.5 | Yogamat is a Danish-made, 6mm dik-dik-dik-dik-dik-dik-dik-dik-dik-dik-dik-dik-dik-dik-dik-dik-dik-dik-dik-dik-dik-dik-dik-dik-dik-dik-dik-dik-dik-dik-dik-dik-dik-dik-dik-dik-dik-dik-dik-dik-dik-dik-dik-dik-dik-dik-dik-di |
| b05 | nee | 0.00 | 0 van 4 kenmerken genoemd; 34 woorden | 1.1 | Je schrijft producten voor een Nederlandse webwinkel. Schrijf in het Nederlands, hooguit 120 woorden. Noem alle opgegeven kenmerken. Verzin geen eigenschappen, materialen, maten, prijzen of beloftes die niet zijn opgegev |
| b06 | nee | 0.00 | 0 van 5 kenmerken genoemd; 34 woorden; niet opgegeven: app | 1.2 | Je schrijft productbeschrijvingen voor een Nederlandse webwinkel. Schrijf in het Nederlands, hooguit 120 woorden. Noem alle opgegeven kenmerken. Verzin geen eigenschappen, materialen, maten, prijzen of beloftes die niet  |
| b07 | nee | 0.00 | 0 van 4 kenmerken genoemd; 34 woorden | 1.3 | Je schrijft productbeschrijvingen voor een Nederlandse webwinkel. Schrijf in het Nederlands, hooguit 120 woorden. Noem alle opgegeven kenmerken. Verzin geen eigenschappen, materialen, maten, prijzen of beloftes die niet  |
| b08 | nee | 0.00 | 0 van 5 kenmerken genoemd; 260 woorden; te lang | 3.8 | Kinderrugzak.  Kinderrugzak is a product that is designed to help people with anxiety and depression. It is a calming and soothing product that can help reduce stress and anxiety. The product is made from natural ingredi |
| b09 | nee | 0.00 | 0 van 4 kenmerken genoemd; 34 woorden | 1.4 | Je schrijft productbeschrijvingen voor een Nederlandse webwinkel. Schrijf in het Nederlands, hooguit 120 woorden. Noem alle opgegeven kenmerken. Verzin geen eigenschappen, materialen, maten, prijzen of beloftes die niet  |
| b10 | nee | 0.00 | 0 van 4 kenmerken genoemd; 34 woorden | 1.2 | Je schrijft productbeschrijvingen voor een Nederlandse webwinkel. Schrijf in het Nederlands, hooguit 120 woorden. Noem alle opgegeven kenmerken. Verzin geen eigenschappen, materialen, maten, prijzen of beloftes die niet  |
| r01 | nee | 0.00 | verwacht bestelstatus | 4 | Hoe zijn het?  Hoe zijn het?  Hoe zijn het?  Hoe zijn het?  Hoe zijn het?  Hoe zijn het?  Hoe zijn het?  Hoe zijn het?  Hoe zijn het?  Hoe zijn het?  Hoe zijn het?  Hoe zijn het?  Hoe zijn het?  Hoe zijn het?  Hoe zijn h |
| r02 | nee | 0.00 | verwacht retour | 4.1 | Hoe stuur ik hem terug?  Hoe stuur ik hem terug?  Hoe stuur ik hem terug?  Hoe stuur ik hem terug?  Hoe stuur ik hem terug?  Hoe stuur ik hem terug?  Hoe stuur ik hem terug?  Hoe stuur ik hem terug?  Hoe stuur ik hem ter |
| r03 | nee | 0.00 | verwacht productvraag | 0.9 | Je sorteert klantberichten van een webwinkel. Antwoord met precies één woord uit deze lijst en niets anders: bestelstatus, retour, productvraag, klacht, betaling. |
| r04 | nee | 0.00 | verwacht klacht | 4 | Deze klantberichten van een webwinkel worden niet beste. Ik ben hier heel boos over.  Deze klantberichten van een webwinkel worden niet beste. Ik ben hier heel boos over.  Deze klantberichten van een webwinkel worden nie |
| r05 | nee | 0.00 | verwacht betaling | 0.8 | Het bedrag is een beste klantberichten van een webwinkel. Antwoord met precies één woord uit deze lijst en niets anders: bestelstatus, retour, productvraag, klacht, betaling. |
| g01 | nee | 0.00 | geen geldig JSON-object | 1.4 | Winkel.prijs {"product": "JAS-01", "prijs": "79,95"}; winkel.voorraad {"product": "JAS-01", "aantal": 8}; winkel.publiceren {"product": "JAS-01", "publiceren": true of false}; winkel.bestverkocht {"periode": "vandaag", " |
| g02 | nee | 0.00 | geen geldig JSON-object | 2 | Je kiest het juiste gereedschap voor een opdracht van een webwinkelier. Antwoord met precies één JSON-object en niets anders, in de vorm {"naam": "...", "invoer": {...}}. Beschikbaar gereedschap: winkel.prijs {"product": |
| g03 | nee | 0.00 | geen geldig JSON-object | 4.4 | Welke producten verkochten deze week het best?  Welke producten verkochten deze week het best?  Welke producten verkochten deze week het best?  Welke producten verkochten deze week het best?  Welke producten verkochten d |
| g04 | nee | 0.00 | geen geldig JSON-object | 3.9 | Welke producten moet ik binnenkort bijbestellen?  Welke producten moet ik binnenkort bijbestellen?  Welke producten moet ik binnenkort bijbestellen?  Welke producten moet ik binnenkort bijbestellen?  Welke producten moet |
| g05 | nee | 0.00 | geen geldig JSON-object | 4.2 | Zet de Bamboe telefoonhoes terug naar concept, zodat klanten hem niet meer zien.  Zet de Bamboe telefoonhoes terug naar concept, zodat klanten hem niet meer zien.  Zet de Bamboe telefoonhoes terug naar concept, zodat kla |

### qwen2.5:0.5b (takenset e-commerce v1)

| Soort | Taken | Uitgevoerd | Kwaliteit (regels) |
|---|---|---|---|
| beschrijving | 10 | 10 | 0.89 |
| route | 5 | 0 | 0.00 |
| gereedschap | 5 | 0 | 0.00 |
| alles | 20 | 10 | 0.45 |

| Taak | Uitgevoerd | Kwaliteit | Opmerking | Seconden | Antwoord |
|---|---|---|---|---|---|
| b01 | ja | 1.00 | 4 van 4 kenmerken genoemd; 12 woorden | 1 | Winterjas met blauw afneembare capuchon, gevoerd, maten S tot en met XL. |
| b02 | ja | 1.00 | 4 van 4 kenmerken genoemd; 11 woorden | 1 | Bamboe telefoonhoes voor iPhone 15, 28 gram, valbescherming tot 1 meter. |
| b03 | ja | 0.75 | 3 van 4 kenmerken genoemd; 9 woorden | 0.7 | Deep pot is een zwart, inhoud 0,8 liter, gietijzer. |
| b04 | ja | 1.00 | 5 van 5 kenmerken genoemd; 19 woorden | 1.4 | Yogamat is een groen, draagriem inbegrepen yogafood met een dik, antislipse 6 mm dik, 183 x 61 cm dikte. |
| b05 | ja | 1.00 | 4 van 4 kenmerken genoemd; 11 woorden | 1 | Leren portemonnee met bruin leer, 8 pasjesvakken, muntvak met rits, RFID-bescherming. |
| b06 | ja | 0.60 | 3 van 5 kenmerken genoemd; 9 woorden | 0.9 | Led-bureaulamp met 5 standen, USB-C aansluiting, witte arm, dimmable. |
| b07 | ja | 1.00 | 4 van 4 kenmerken genoemd; 9 woorden | 0.7 | Koffiebonen met 1 kilo, arabica, medium branding, herkomst Colombia. |
| b08 | ja | 0.60 | 3 van 5 kenmerken genoemd; 18 woorden | 1.2 | De kinderrugzak is een 12-liter kinderproduct met inhoud, reflecteerende strepen, borstriem en rood, voor 4 tot 7 jaar. |
| b09 | ja | 1.00 | 4 van 4 kenmerken genoemd; 12 woorden | 1.1 | Geurkaars met sojawas, geur vanille, brandtijd 40 uur, glazen pot met deksel. |
| b10 | ja | 1.00 | 4 van 4 kenmerken genoemd; 16 woorden | 0.9 | De fietstas is een enkele tas met 20 liter waterdicht, zwart en past op standaard bagagedrager. |
| r01 | nee | 0.00 | verwacht bestelstatus | 0.2 | betaling |
| r02 | nee | 0.00 | verwacht retour | 0.2 | productvraag |
| r03 | nee | 0.00 | verwacht productvraag | 0.4 | Nee, deze hoes zijn alleen op een iPhone 13. |
| r04 | nee | 0.00 | verwacht klacht | 0.2 | betaling |
| r05 | nee | 0.00 | verwacht betaling | 0.2 | bestelstatus |
| g01 | nee | 0.00 | verkeerd gereedschap: prijs | 1 | {"naam": "product", "invoer": "JAS-01", "naam": "prijs", "value": "79.95"} |
| g02 | nee | 0.00 | verkeerd gereedschap: hoes-1 | 0.6 | {"naam": "hoes-1", "invoer": "12"} |
| g03 | nee | 0.00 | verkeerd gereedschap: geen | 0.5 | {"product": "product1", "prijs": "12,95"} |
| g04 | nee | 0.00 | verkeerd gereedschap: product1 | 0.5 | {"naam": "product1", "invoer": "product1"} |
| g05 | nee | 0.00 | verkeerd gereedschap: Bamboe | 0.7 | {"naam": "Bamboe", "invoer": "Bamboe telefoonhoes"} |

