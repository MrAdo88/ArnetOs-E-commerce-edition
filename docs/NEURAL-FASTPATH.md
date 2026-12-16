# Neural FastPath

Doel: ARNET en ARIA merkbaar sneller en zuiniger maken op gewone computers, zonder zwaarder model. Het is een laag op
wat er al is (B208, één brein): geen tweede geheugen, router of beheer van AI-modellen.

| Fase | Onderdeel | Stand |
|---|---|---|
| 0 | Onderzoek en nulmeting | ✅ 7-12-2026 |
| 1 | Resourcemonitor, geheugen- en videokaartbeveiliging (B440) | ✅ gebouwd |
| 2 | Sessiegeheugen en antwoordcache (B450) | ✅ gebouwd |
| 3 | Intentrouter (B451) | ✅ gebouwd |
| 4 | Lokale AI sneller, via Ollama (B465) | ✅ gebouwd |
| 5 | Laatste gesprekken klaarzetten, zonder AI (B475) | ✅ gebouwd |
| 6 | Benchmark met een echt model (B476) | ✅ gemeten, onder geheugendruk |

**Let op bij versies van vóór B475:** een losse FastPath-schakelaar omzetten werd daar niet bewaard. Alles bleef dan uit.

**Testscenario's uit de opdracht**

| Test | Waar |
|---|---|
| A herhaalde vraag zonder AI | `fastpath::a_herhaalde_vraag_zonder_ai` |
| B sessie terug na opnieuw openen | `fastpath::b_en_j_sessie_en_cache_overleven_een_herstart`, `SessieKaart.test.tsx` |
| C moeilijke vraag naar de AI | `fastpath::router_antwoordt_zelf_alleen_als_het_zeker_is` |
| D weinig geheugen | `fastpath::d_weinig_geheugen_laat_de_cache_krimpen`, `voorbereiden_is_rustig_lokaal_en_per_stuk` |
| E en F geen of te kleine videokaart | `resourcemonitor::te_kleine_of_uitgevallen_kaart_geeft_alleen_de_processor` |
| G verouderd antwoord | `fastpath::g_verouderd_antwoord_wordt_ververst` |
| H vragen tegelijk | `fastpath_lokaal::achtergrond_slaat_rondes_over_maar_nooit_eindeloos` (Ollama verdeelt de vragen zelf) |
| I bestaande functies | de volledige kern- en schermtests |
| J herstart van de app | als B |

## Fase 1: resourcemonitor (`resourcemonitor.rs`)

**Meten** gebeurt altijd en leest alleen. AI Connect → "Geheugen en snelheid" toont vrij werkgeheugen, processor,
NVIDIA-kaart, geladen Ollama-modellen, eigen caches, lopende lokale AI-vragen, achtergrondwerk en de tijden van het
laatste lokale antwoord. Wat niet te meten is, heet "onbekend" en is nooit 0.

**Wat het opleverde** (B495) staat op hetzelfde scherm, geteld sinds ARNET startte: hoeveel vragen zonder AI beantwoord zijn
(vaste vragen en eerdere antwoorden), hoe vaak een herbruikbare vraag een geldig eerder antwoord vond, hoe lang de laatste
vraag herkennen en het laatste gesprek terughalen duurde, en hoeveel klaargezette gesprekken bij het openen nog klopten.
Het zijn tellers in het werkgeheugen: geen vraagtekst, niets op de schijf, en na een herstart weer nul. Antwoorden die ARNET
al vóór FastPath zonder AI gaf (zoals een directe productvraag) tellen niet mee.

| Vrij werkgeheugen (aan te passen) | Niveau | Met bescherming aan |
|---|---|---|
| meer dan 4096 MB | normaal | niets |
| 3072 tot en met 4096 MB | voorzichtig | niets |
| 2048 tot 3072 MB | geen voorspelling | niets (fase 5 zet vanaf hier niets meer vooraf klaar, ook met bescherming uit) |
| 1024 tot 2048 MB | opruimen | eigen caches leeg, regel in het logboek |
| minder dan 1024 MB | nood | ook: achtergrondwerk dat een lokaal model moet laden wacht |

- **Schakelaar:** `geheugen_bescherming`, standaard uit. Uit = alleen meten.
- **Herstel:** een slechter niveau geldt meteen, een beter niveau pas met 256 MB ruimte boven de drempel.
- **Wachten is geen mislukking:** werk blijft in de wachtrij en verbruikt geen poging. Is er al een model geladen, dan gaat
  het door; anders zou ARNET door zijn eigen model in de noodstand raken en stil blijven staan. Loopt er een
  lokale AI-vraag in hetzelfde proces, dan gaat die voor. Het kleine zoekmodel telt niet als geladen model.
- **Wat wacht er:** werk uit de wachtrij, de verbeterlus, de dagelijkse briefing en (met AI-concepten aan) het ophalen van
  klantmail. Die mails blijven op de server en komen daarna binnen. **Wat gaat door:** acties die je al goedkeurde, herstel
  na een onderbreking, opruimen en het antwoord van het team in je gesprek.
- **Nooit:** een vraag van de gebruiker weigeren, zelf een model uitladen, of naar een andere (betaalde) AI wisselen.
- **Zuinig:** de runtime leest per ronde (15 s) alleen het werkgeheugen. `nvidia-smi` draait alleen als het scherm open
  is of de videokaartbeveiliging aan staat, hooguit één keer per minuut. Het scherm ververst elke 30 seconden en alleen als het zichtbaar is.
- **Videokaart:** `nvidia-smi` kan ontbreken ("geen"), een meting geven ("gezond") of melden dat de kaart is uitgevallen
  ("GPU is lost"). Windows toont zo'n uitgevallen kaart gewoon als aanwezig. Antwoordt `nvidia-smi` niet op tijd, dan blijft
  de vorige stand gelden; is er nog geen stand, dan is hij "onbekend". Een vraag wacht hooguit 2 seconden op de eerste meting.

**Videokaartbeveiliging** (`gpu_beveiliging`, standaard uit). Ollama zet soms een model van ruim 4 GB op een kaart van 2 GB;
in de nulmeting eindigde dat bijna altijd in een fout na minuten. Met de schakelaar aan geeft ARNET `num_gpu: 0` mee
(alleen de processor) als de NVIDIA-kaart is uitgevallen, geen bruikbare meting geeft of minder dan 4000 MB heeft. Dat is
dezelfde grens als in het modeladvies. Bij een ruime, gezonde kaart, zonder NVIDIA-kaart of met Ollama op een andere
computer verandert er niets. Dit geldt voor chat, agents, de snelheidstest en zoeken op betekenis; niet voor de
losse lokale beoordeling (`efficient_ollama.rs`).

**Terugdraaien:** zet de schakelaars uit. Er is geen databasemigratie.

**Beperkingen**
- Staat `nvidia-smi` nog op een computer met alleen een AMD- of Intel-kaart, dan is de stand "onbekend" en kiest de
  videokaartbeveiliging ook daar voor de processor. Laat de schakelaar dan uit.
- AMD- en Intel-kaarten: geen meting van vrij videogeheugen. macOS: geen processorbelasting.
- Op Linux met `arnet-agentd` telt elk proces zijn eigen AI-vragen; de achtergronddienst ziet een chat in de app niet.
- Werk van een agent met een eigen betaalde AI wacht in de noodstand ook, zolang Ollama de standaard-AI is.

## Fase 2: sessiegeheugen en antwoordcache (`fastpath.rs`)

Eén klein bestand naast de database, `fastpath-cache.db`, dat ARNET altijd opnieuw kan maken. Gesprekken blijven alleen in
`arnet.db` staan. Er is dus geen databasemigratie. Is het bestand beschadigd of van een andere versie, dan begint het leeg.

**Sessiegeheugen** (`fastpath_sessie`, standaard uit)
- Per gesprek: de eerste en laatste vragen, het laatste antwoord, duidelijke besluiten in de eigen woorden van de gebruiker,
  en de laatst gevonden bestanden en links. Zonder AI gemaakt (B344) en bijgewerkt met alleen de nieuwe berichten.
- Bij openen, ook na een herstart, toont de chat "Waar we waren" en werken "open het" en "open link 1" weer.
- Open werk wordt altijd vers gelezen. Bevestigingen, goedkeuringen, formulieren en opdrachten gaan er nooit in.
- Het overzicht gaat niet mee naar de AI; de AI krijgt het gesprek zoals voorheen.
- Hooguit 200 sessies. Een oudere sessie krijgt bij openen een nieuw overzicht, zonder de oude bestanden en links.

**Antwoordcache** (`fastpath_cache`, standaard uit)

| Soort vraag | Beleid |
|---|---|
| Uitleg van een begrip ("wat is SEO?") | 7 dagen (aan te passen, 1 tot 30) |
| Algemeen sjabloon, zonder eigen gegevens | 1 dag |
| Werkstroom of opdracht | nooit; de stand komt uit Werkstromen |
| Geld, verkoop, voorraad, bestellingen, klanten, mail | nooit; altijd vers uit de database |
| Over de gebruiker, het bedrijf of ARNET | nooit |
| Prijzen, nieuws, weer, regels, "nu", "nieuwste" | nooit |
| Niet zeker herkend | nooit |

- **Bewaren** mag alleen bij de eerste vraag van een gesprek met ARIA, zonder bijlage of werkmap, zonder cijfers of eigen
  kennis in de opdracht, als er niets is gestart en ARNET het antwoord niet hoefde te corrigeren. Een antwoord met een
  bedrag, percentage of jaartal wordt nooit bewaard.
- **Hergebruiken** mag alleen als er ook nu niets over de vraag in de eigen gegevens staat.
- **Sleutel:** een vingerafdruk van de vraag en de taal; de vraag zelf staat er niet in.
- **Vervalt** door de tijd, een nieuwe app-versie, andere instructies, team, rechten, model of instellingen, en bij elke
  wijziging in het geheugen, de kennisbronnen of de openbare kennis. Ook bij "Opnieuw genereren", "dat was fout", en als
  het gesprek waar het uit kwam wordt gewist.
- **Zichtbaar:** bij zo'n antwoord staat "Eerder antwoord van" met de datum en het model.
- **Grenzen:** 500 antwoorden en 10 MB, aan te passen. De langst niet gebruikte gaan eerst weg.
- **Weinig geheugen** (met `geheugen_bescherming`): de cache krimpt naar een kwart. Niet helemaal leeg: tussen vragen staat er
  niets van in het werkgeheugen, en een bewaard antwoord voorkomt juist dat er een model van enkele GB's geladen wordt.

**Gemeten** (7-12-2026, testlaptop onder zware belasting, ontwikkelversie zonder optimalisatie, 100 metingen, 500 antwoorden en
een gesprek van 2000 berichten):

| Onderdeel | Doel | Midden | P95 | Traagste |
|---|---|---|---|---|
| Antwoord opzoeken in de cache | < 100 ms | 10 ms | 27 ms | 86 ms |
| Sessie herstellen | < 250 ms | 12 ms | 25 ms | 31 ms |
| Sessie herstellen met nieuwe databaseverbinding | < 250 ms | 84 ms | 145 ms | 187 ms |
| Hele vraag uit de cache, met opslaan en controles | geen | 103 ms | 186 ms | 229 ms |

De allereerste keer dat een gesprek van 2000 berichten een overzicht krijgt, duurde 786 ms. Dat is boven het doel, maar gebeurt
één keer, nadat het gesprek al in beeld staat.

**Terugdraaien:** zet de schakelaars uit; ARNET wist dan wat erbij hoorde. `fastpath-cache.db` mag ook gewoon weg.

## Fase 3: intentrouter (`intentie.rs`)

Er komt geen tweede router bij. De gedeelde wegwijzer (`intentie::route`, B240) krijgt een zekerheid erbij:

| Zekerheid | Wanneer | Wat er gebeurt |
|---|---|---|
| zeker | het onderwerp is herkend én elk woord van de vraag is bekend | ARNET antwoordt zelf, uit de eigen gegevens |
| twijfel | onderwerp herkend, maar er staat iets bij ("van Jansen", "vorige week", "in dollars") | naar de AI |
| onbekend | geen bekend onderwerp, of een open vraag ("waarom daalt mijn omzet?") | naar de AI |

- **Schakelaar:** `fastpath_router`, standaard uit. Uit = zoals B245: alleen als de AI niet kan antwoorden, antwoordt ARNET zelf.
- **Alleen** in een gesprek met ARIA, in het Nederlands, zonder bijlage of werkmap, en niet als de vraag terugwijst ("en die?").
- **Zichtbaar:** bij het antwoord staat "ARNET zelf (zonder AI)". "Opnieuw genereren" stuurt de vraag wel naar de AI.
- **Geldt ook met de schakelaar uit:** open vragen (waarom, mening, advies, "hoe schrijf ik") tellen niet meer als vraag naar
  de stand, ook niet in de opdrachtbalk en Task Commander. Vroeger kreeg "waarom daalt mijn omzet?" daar alleen een omzetcijfer.
- **Alleen lezen.** De router kiest een route; rechten, noodstop, bevestigingen en goedkeuringen blijven waar ze waren.

| Route | Waar dat gebeurt |
|---|---|
| Directe functie (schermopdrachten) | bestaand: `ariaActies.ts` |
| Vast antwoord uit eigen gegevens | bestaand: `winkelfeiten::direct_antwoord`, "wie doet wat", openstaande facturen en verlopen regels (B434); nieuw: `own_answer` bij "zeker" |
| Cache | fase 2: `fastpath::zoek` |
| Sessiegeheugen | fase 2: `fastpath::sessie` |
| Bestaande werkstroom | bestaand: planner en werkstromen via de AI of de opdrachtbalk |
| Kennis, model, extern gereedschap | bestaand: de AI met kennis, en ARIA's handelingen met hun eigen toestemming |

**Beperkingen:** alleen Nederlands. "Deze week" is in het vaste antwoord de afgelopen 7 dagen en "deze maand" de afgelopen
30 dagen; dat staat erbij. "Best verkocht" en "welke taken staan open" gaan naar de AI, omdat het vaste antwoord niet alles dekt.
"Wie doet wat" en directe productvragen kwamen al zonder AI (B235, B288); daar verandert niets, ook niet bij opnieuw genereren.

**Gemeten** (7-12-2026, zelfde testlaptop, ontwikkelversie zonder optimalisatie): de route kiezen kost 0,042 ms. Een heel antwoord
zonder AI, met opslaan en controles, duurt in het midden 34 ms en op zijn traagst 56 ms.

**Terugdraaien:** zet de schakelaar uit. De strengere herkenning van open vragen blijft dan staan.

## Fase 4: lokale AI sneller (`fastpath_lokaal.rs`)

Er komt geen nieuwe weg naar het model: chat en agents blijven via `ai.rs` en `agentconfig.rs` gaan. Twee schakelaars,
allebei standaard uit; uit = precies dezelfde aanvraag als voorheen. Betaalde en online AI verandert niet.

| Schakelaar | Wat er gebeurt | Waarom |
|---|---|---|
| `fastpath_context` | Elke vraag noemt een contextvenster, en dat wordt per model niet kleiner zolang Ollama het warm houdt (30 minuten) | Een ander venster laat het model opnieuw laden: 10 tot 47 s in de nulmeting |
| | Bij modelkeuze "auto" telt de laadtijd mee: een groter of even groot model dat al geladen is, gaat voor als wisselen en terugwisselen langer duurt | Idem |
| | De modellenlijst wordt bij "auto" een minuut bewaard | 0,2 tot 6,5 s per vraag |
| `fastpath_wachtrij` | Is Ollama de standaard-AI, dan slaat achtergrondwerk met AI een ronde over zolang de gebruiker op een lokaal antwoord wacht, en tot 10 seconden erna | Ollama doet hier één vraag tegelijk |

- **Geheugen:** een venster van 16384 wordt niet vastgehouden. Met geheugenbescherming aan en weinig geheugen vrij kiest ARNET
  weer het kleinste venster dat past.
- **"Auto" wisselt nooit** naar een kleiner model, en alleen met gemeten antwoord- en laadtijden. Laadtijden blijven bewaard tot
  ARNET sluit. Een model dat je zelf voor een rol koos, een code-model en vragen over regels die veranderen blijven zoals ze waren.
- **De tekst van de opdracht verandert niet.**
- **Na een fout** of uitladen begint het contextvenster weer klein, zodat een venster dat niet past niet blijft terugkomen.
- **Wachten** gebruikt dezelfde plek als de geheugennoodstand van fase 1: werk blijft in de wachtrij en verbruikt geen poging.
  Na hooguit 2 minuten gaat er een ronde door. Wat al loopt, gaat door en wordt niet afgebroken.

**Beperkingen**
- De modellenlijst kan een minuut achterlopen als je een model buiten ARNET toevoegt of verwijdert. Na een fout wordt hij ververst.
- Voorrang geldt binnen één programma. Op Linux met `arnet-agentd` ziet de achtergronddienst een chat in de app niet.
- Zoeken op betekenis (het kleine zoekmodel) wacht niet mee, en het teamantwoord in je gesprek ook niet.
- De snelheidstest en de losse lokale beoordeling noemen geen contextvenster en kunnen het model dus nog laten herladen.
- Na een fout, ook een antwoord dat te lang duurt (300 s), begint het venster weer klein; de volgende vraag kan dan herladen.
- Threads en batchgrootte stuurt ARNET niet: daar is nog geen schone meting van.

**Gemeten** (8-12-2026, testlaptop, alleen processor, `mule:v0.3`, 3 rondes, een antwoord van één woord): een gewone vraag na een
vraag met een groter venster duurde 12,1 tot 12,6 s zonder en 1,2 tot 1,4 s met `fastpath_context`. De winst is het herladen
(ongeveer 7 s) en het opnieuw starten. De eerste vraag en de vraag met het grotere venster zelf worden niet sneller, en blijft
het venster toch al gelijk, dan is er geen winst. De keuze bij "auto" en de voorrang zijn alleen met tests gecontroleerd.

**Geprobeerd en niet ingevoerd:** het gesprek vóór de feiten zetten, zodat Ollama meer zou hergebruiken. In een echt gesprek met
`mule:v0.3` (2 rondes van 5 vragen) werd het lezen van de vraag juist trager: 51 tot 71 s in plaats van 24 tot 41 s. De feiten
blijven tussen gewone vragen meestal gelijk, terwijl het gesprek elke keer groeit. Ook zonder die wijziging gaven 3 van de
5 vragen op deze laptop geen antwoord binnen 300 s; deze fase lost dat niet op.

**Terugdraaien:** zet de schakelaars uit. Er is geen databasemigratie.

## Fase 5: voorbereiden (`fastpath::bereid_voor`)

De eerste keer dat een lang gesprek een overzicht krijgt, kost tijd (786 ms bij 2000 berichten, zie fase 2). Met deze fase maakt
ARNET dat overzicht vooraf.

- **Schakelaar:** `fastpath_voorspelling`, standaard uit. Werkt alleen samen met het sessiegeheugen (`fastpath_sessie`).
- **Wat:** hooguit één gesprek per ronde van de runtime, uit de laatste tien, en alleen als het overzicht ontbreekt of achterloopt.
- **Wanneer:** meer vrij werkgeheugen dan de tweede drempel (standaard 3072 MB) en geen lopende lokale AI-vraag. Is het geheugen
  niet te meten, dan gebeurt er niets.
- **Nooit:** een AI-vraag, een model laden, internet, of iets in het gesprek veranderen. Er komt geen nieuwe opslag bij.
- **Wissen** werkt als bij fase 2: sessiegeheugen uit, of het gesprek weg, en het overzicht is ook weg.

**Beperking:** de winst is klein en alleen merkbaar bij lange gesprekken van voor het aanzetten. Het model alvast laden zou meer
tijd schelen, maar kost gigabytes geheugen voor een vraag die misschien niet komt; dat doet ARNET daarom niet.

**Terugdraaien:** zet de schakelaar uit. Er is geen databasemigratie.

## Fase 6: meten met een echt model (`tests/fastpath_meting.rs`)

Een meting die ARNET gebruikt zoals de app: dezelfde negen vragen via de gewone chat, met een tijdelijke database en een
lokaal model, in drie standen: **uit**, **alleen videokaartbeveiliging** en **alles aan** (geheugenbescherming en alle
FastPath-schakelaars). Elke stand drie rondes, in wisselende volgorde, en voor elke stand wordt het model uit het geheugen
gehaald. Draait alleen met de hand (`--ignored`); uitleg staat bovenin het bestand.

Gemeten op 9-12-2026 met `dunky:v0.7` op de processor. Volledige uitkomst en de antwoorden:
`docs/metingen/fastpath-meting-dunky-v0.7-20261209.md`.

| Vraag | uit | alles aan |
|---|---|---|
| Vaste vraag ("Welke taken lopen nog?") | 16,6 s | 0,1 s, zonder AI |
| Vaste vraag als eerste vraag ("Hoeveel omzet heb ik vandaag?") | 104,9 s (incl. model laden) | 0,1 s, zonder AI |
| Eerste echte AI-vraag daarna ("Wat is SEO?") | 24,1 s | 115,2 s (nu met model laden) |
| Dezelfde uitleg nog een keer | 28,9 s | 0,1 s in ronde 1, 38,6 en 42,3 s in ronde 2 en 3 |
| Open vragen en vervolgvraag | 14,7 tot 36,1 s | 13,4 tot 41,4 s |
| Hele ronde van 9 vragen, gemiddeld | 651,8 s | 628,3 s |
| Gelukt | 26 van 27 | 26 van 27 |

Wat dit zegt:

- **Vaste vragen** zijn het duidelijkste: van tientallen seconden naar een tiende seconde, met een eerlijk antwoord.
- **Model laden verschuift** naar de eerste vraag die wel AI nodig heeft. Een hele ronde is daardoor maar 4% sneller.
- **Antwoordcache:** werkte in ronde 1, maar niet in ronde 2 en 3. Oorzaak gevonden en hersteld in B485: het model stelde
  teamwerk voor, ARNET zette er een notitie onder, en een antwoord met een toevoeging van ARNET werd niet bewaard. Nu wordt
  de uitleg zelf bewaard, zonder die notitie.
- **Videokaartbeveiliging en de andere schakelaars** gaven geen meetbaar verschil. Het model draaide hier al op de processor.
- **De lange opdracht** ("Welke koppelingen heeft ARNET?") liep in alle standen tegen de grens van 300 s aan. Dat ligt aan
  het model en de computer, niet aan FastPath.

**Beperking, eerlijk:** dit is **niet** de schone meting op een rustige computer. Bij de start van een stand was er maar
184 tot 975 MB werkgeheugen vrij, omdat een ander programma (WinZip Background Tool) ongeveer 18 GB gebruikte. De
videokaart was ook niet beschikbaar ("GPU is lost", herstart nodig). Absolute tijden zijn daardoor veel te hoog; de
verschillen tussen de standen zijn wel bruikbaar. De herhaling op een rustige computer staat hieronder.

**Advies voor standaardstanden** (niet veranderd, dat beslist de founder): de intentrouter (`fastpath_router`) wint het
meest en gaf in deze meting geen fout antwoord. De andere schakelaars konden uit blijven tot de schone meting hieronder.

### Schone meting (13-12-2026)

Dezelfde meting op een rustige computer: minstens 5,4 GB werkgeheugen vrij en geen bouw- of testwerk gezien tijdens de meting.
Uitkomst en antwoorden: `docs/metingen/fastpath-meting-dunky-v0.7-20261213.md`.

| Vraag | uit | alles aan |
|---|---|---|
| Vaste vraag ("Welke taken lopen nog?") | 13,1 s | 0,1 s, zonder AI |
| Vaste vraag als eerste vraag ("Hoeveel omzet heb ik vandaag?") | 130,7 s (koude start) | 0,1 s, zonder AI |
| Eerste echte AI-vraag daarna ("Wat is SEO?") | 42,6 s | 146,5 s (nu met de koude start) |
| Dezelfde uitleg nog een keer | 35,6 s | 0,1 s, in alle drie de rondes |
| Open vragen en vervolgvraag (midden per vraag) | 19,1 tot 37,2 s | 22,2 tot 43,6 s |
| Hele ronde van 9 vragen, gemiddeld | 763,6 s | 673,3 s (12% sneller) |
| Gelukt | 24 van 27 | 24 van 27 |

- **Antwoordcache:** werkt nu in alle drie de rondes; het herstel uit B485 klopt dus ook met een echt model.
- **Hele ronde:** elke ronde met alles aan (650 tot 692 s) was sneller dan elke ronde met alles uit (734 tot 813 s). Het zijn
  maar drie rondes, dus zie 12% als een richting en niet als een vast getal.
- **Koude start:** bijna alle tijd gaat naar het lezen van de opdracht (ongeveer 2.100 tokens, rond de 2 minuten), niet naar
  het laden van het model (2 tot 5 s). FastPath maakt die eerste AI-vraag niet sneller; hij schuift alleen op.
- **Open vragen** werden niet sneller. Alleen de videokaartbeveiliging aanzetten gaf ook geen winst (771,7 s).
- **De lange opdracht** liep in alle 9 pogingen tegen de grens van 300 s aan, ook met alles uit.
- **De cache bewaart ook een matig antwoord:** hij herhaalt wat het model eerder zei en maakt het niet beter.
- Niet vergelijken met de absolute tijden van 9-12: Ollama staat sindsdien anders ingesteld.

**Advies** (niet veranderd, dat beslist de founder): zet de intentrouter (`fastpath_router`) standaard aan. De antwoordcache is
een goede tweede. De overige schakelaars gaven geen aantoonbare winst en kunnen uit blijven.

**Terugdraaien:** er is niets aan de app veranderd. Alleen de meting is toegevoegd, en twee meethulpjes van de
resourcemonitor zijn nu ook buiten tests te gebruiken.
