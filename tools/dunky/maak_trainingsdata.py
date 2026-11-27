#!/usr/bin/env python3
"""Trainingsvoorbeelden voor Dunky v0.1 (ARNET-modellen fase 6, voorbereiding).

Maakt twee bestanden in tools/dunky/data/:
  train.jsonl      voorbeelden om op te trainen
  validatie.jsonl  voorbeelden met andere zinsvormen, om tijdens het trainen op te letten

Elk voorbeeld is één regel JSON: {"soort": ..., "messages": [systeem, gebruiker, assistent]}.

Eerlijk over wat dit is:
- De voorbeelden zijn **gemaakt met sjablonen door Claude**, geen echte opdrachten van gebruikers. Er zit dus
  geen privégegeven in, maar ze zijn ook minder gevarieerd dan echt werk.
- De instructie (systeemtekst) komt uit tools/dunky/instructies.json, dat de kern zelf schrijft
  (`meting::instructies`): precies de tekst die de app en de meting gebruiken.
- De takenset van de meting (crates/arnet-core/data/metingen/e-commerce.json) mag hier **niet** in voorkomen:
  geen zelfde opdracht, geen zelfde product, geen zelfde platform. Het script stopt met een fout als dat
  toch zo is. Anders zou een hogere score na het trainen niets bewijzen.
- De uitkomst is altijd dezelfde (vast startgetal), zodat het bestand na te maken en te controleren is.

Gebruik:  python3 tools/dunky/maak_trainingsdata.py            (schrijft de bestanden)
          python3 tools/dunky/maak_trainingsdata.py --controleer (faalt als de bestanden niet kloppen)
          python3 tools/dunky/maak_trainingsdata.py --met-leerbank dataset.jsonl /buiten/de/repo/train-met-leerbank.jsonl
              (echte opdrachten uit de Leerbank erbij, na de lekcontrole; nooit in de repository, B326)
"""
import difflib
import json
import os
import random
import re
import sys
from pathlib import Path

HIER = Path(__file__).resolve().parent
REPO = HIER.parent.parent
METING = REPO / "crates" / "arnet-core" / "data" / "metingen" / "e-commerce.json"
# De aparte testset (B304): alleen voor de eindbeslissing. De voorbeelden mogen er net zo min op lijken.
METING_APART = METING.with_name("e-commerce-apart.json")
METING_ARIA_APART = METING.with_name("aria-apart.json")
STARTGETAL = 20261125
# Vanaf deze gelijkenis (0 tot 1) telt een trainingsvraag als bijna dezelfde als een meettaak.
BIJNA_GELIJK = 0.75

# Producten voor de trainingsvoorbeelden. Geen enkel product of artikelnummer uit de meting.
PRODUCTEN = [
    ("Linnen tafelkleed", "KLEED-140"), ("Keramische mok", "MOK-33"), ("Houten speelgoedtrein", "TREIN-07"), ("Wollen sjaal", "SJAAL-22"),
    ("Rvs pannenset", "PAN-5"), ("Katoenen dekbedovertrek", "DEK-200"), ("Bamboe tandenborstel", "BORSTEL-4"), ("Glazen karaf", "KARAF-1L"),
    ("Kurk onderzetters", "KURK-6"), ("Zonnebril zwart", "BRIL-Z1"), ("Tuinhandschoenen", "TUIN-M"), ("Vilten laptophoes", "VILT-13"),
    ("Kinderregenjas geel", "REGEN-104"), ("Stalen thermoskan", "THERMO-1"), ("Rieten mand", "MAND-L"), ("Bureau-organizer", "ORG-3"),
    ("Hangmat katoen", "HANG-2P"), ("Schoenpoetsset", "POETS-9"), ("Wandklok eiken", "KLOK-30"), ("Picknickkleed", "PICK-150"),
    ("Zeepdispenser", "ZEEP-250"), ("Fietsbel messing", "BEL-55"), ("Kussenhoes velours", "KUSSEN-45"), ("Spelkaarten set", "KAART-2"),
    ("Broodtrommel", "BROOD-RVS"), ("Leeslamp klem", "LEES-K1"), ("Sporttas 40 liter", "TAS-40"), ("Opbergdoos karton", "DOOS-A4"),
    ("Paraplu opvouwbaar", "PLU-OV"), ("Vogelhuisje hout", "VOGEL-1"),
]

# Opdrachten per gereedschap: (zin, invoer). {naam}, {sku}, {prijs}, {aantal} worden ingevuld.
# "train" en "validatie" gebruiken verschillende zinnen, zodat de validatie iets zegt over nieuwe formuleringen.
GEREEDSCHAP = {
    "winkel.prijs": {
        "train": [
            "Verander de prijs van {sku} in {prijs}.", "{sku} moet {prijs} gaan kosten.", "Nieuwe prijs voor de {naam}: {prijs}.",
            "Zet {sku} op {prijs} euro.", "De {naam} wordt goedkoper: maak er {prijs} van.", "Prijswijziging: {sku} naar {prijs}.",
            "Kun je de prijs van de {naam} aanpassen naar {prijs}?", "We verhogen {sku} naar {prijs}.",
            # v0.5 (B318): een actie of korting is een prijswijziging, geen publiceren.
            "Actieprijs voor de {naam}: {prijs}.", "Korting op {sku}, hij gaat naar {prijs}.", "Tijdelijke aanbiedingsprijs {sku}: {prijs}.",
            # v0.6 (B325): "in de aanbieding" werd in v0.5 nog als publiceren gelezen; met een prijs is het een prijswijziging.
            "De {naam} komt in de aanbieding: {prijs}.", "Deze week in de aanbieding: {sku} voor {prijs}.", "{sku} gaat in de uitverkoop voor {prijs}.",
        ],
        "validatie": ["Graag {sku} afprijzen naar {prijs}.", "Vanaf vandaag kost de {naam} {prijs}.", "Prijs {sku}: {prijs}, wil je dat doorvoeren?"],
    },
    "winkel.voorraad": {
        "train": [
            "Zet de voorraad van {sku} op {aantal}.", "Er liggen {aantal} stuks van {sku}.", "Voorraad {naam}: {aantal} stuks, pas dat aan.",
            "We hebben {aantal} keer de {naam} op voorraad.", "Corrigeer de voorraad van {sku} naar {aantal}.", "Levering binnen: {sku} staat nu op {aantal}.",
            "{sku}: voorraad moet {aantal} zijn.", "Werk de voorraad van de {naam} bij naar {aantal}.",
            # v0.5 (B318): een aantal noemen is voorraad zetten, geen aanvullen.
            "Van {sku} hebben we er nog {aantal}.", "In het magazijn liggen nu {aantal} exemplaren van de {naam}.",
        ],
        "validatie": ["Telling klaar: {aantal} stuks {sku} in het magazijn.", "De {naam} staat verkeerd in de winkel, het zijn er {aantal}.", "Maak van de voorraad van {sku} {aantal}."],
    },
    # v0.5 (B318): voorraad op nul is voorraad, ook als het product niet meer te koop is (v0.4 koos publiceren).
    "winkel.voorraad:nul": {
        "train": ["Niets meer in huis van {sku}, de voorraad wordt nul.", "Er is niets meer over van de {naam}: 0 stuks.", "Voorraad van {sku} naar 0, we krijgen er niets meer bij."],
        "validatie": ["De {naam} is helemaal op, voorraad 0 graag."],
    },
    "winkel.publiceren:aan": {
        "train": [
            "Publiceer de {naam}.", "Zet de {naam} online.", "Maak de {naam} zichtbaar in de winkel.", "De {naam} mag live.",
            "Klanten moeten de {naam} kunnen zien.", "Zet de {naam} weer in de verkoop.",
        ],
        "validatie": ["De {naam} kan de winkel in.", "Activeer de {naam} voor klanten."],
    },
    "winkel.publiceren:uit": {
        "train": [
            "Haal de {naam} offline.", "Zet de {naam} terug naar concept.", "Verberg de {naam} voor klanten.", "De {naam} mag niet meer te koop staan.",
            "Maak de {naam} onzichtbaar in de winkel.", "Haal de {naam} tijdelijk uit de verkoop.",
        ],
        "validatie": ["De {naam} moet even weg uit de winkel.", "Depubliceer de {naam}."],
    },
    # v0.3 (B304): veel meer zinnen voor bestsellers en aanvullen. In v0.2 waren het er 12 en 6, tegen 123 voor
    # publiceren; Dunky verwarde "wat moet ik bijbestellen" met "wat verkocht het best".
    "winkel.bestverkocht:vandaag": {
        "train": [
            "Wat sprong er vandaag uit qua verkoop?", "Lijst met topverkopers vandaag.", "Waar zat vandaag de meeste omzet in qua aantallen?", "Top van vandaag graag.",
            "Laat zien wat er vandaag het vaakst is verkocht.", "Welk artikel is vandaag het meest besteld?", "Hoe ziet de verkooptop van vandaag eruit?",
            "Waar hadden we vandaag de meeste bestellingen op?", "Ik wil weten welke spullen vandaag het populairst waren.", "Bestsellerlijst van vandaag, alsjeblieft.",
            "Welke producten scoorden vandaag het beste in aantallen?",
        ],
        "validatie": ["Wat ging er vandaag het meest over de toonbank?"],
    },
    "winkel.bestverkocht:week": {
        "train": [
            "Wat sprong er deze week uit qua verkoop?", "Lijst met topverkopers deze week.", "Waar zat deze week de meeste omzet in qua aantallen?", "Weekoverzicht: wat verkocht het meest?",
            "Van welk artikel gingen er deze week de meeste stuks weg?", "Laat de verkooptop van deze week zien.", "Wat waren deze week onze populairste producten?",
            "Ik wil de best verkopende spullen van deze week zien.", "Welke producten deden het deze week goed in de verkoop?", "Toplijst van de week graag.",
            "Wat was deze week de grootste verkoper?", "Welke items gingen deze week het meest de deur uit?",
        ],
        "validatie": ["Wat is deze week ons meest gekochte product?"],
    },
    "winkel.bestverkocht:maand": {
        "train": [
            "Wat sprong er deze maand uit qua verkoop?", "Lijst met topverkopers deze maand.", "Waar zat deze maand de meeste omzet in qua aantallen?", "Maandoverzicht: wat verkocht het meest?",
            "Van welk artikel gingen er deze maand de meeste stuks weg?", "Laat de verkooptop van deze maand zien.", "Wat waren deze maand onze populairste producten?",
            "Ik wil de best verkopende spullen van deze maand zien.", "Welke producten deden het deze maand goed in de verkoop?", "Toplijst van de maand graag.",
            "Wat was deze maand de grootste verkoper?", "Welke items gingen deze maand het meest de deur uit?",
        ],
        "validatie": ["Wat is deze maand ons meest gekochte product?"],
    },
    "winkel.aanvullen": {
        "train": [
            "Wat moet ik bijbestellen?", "Welke producten raken op?", "Geef me een aanvulvoorstel.", "Waar dreig ik zonder te komen?",
            "Welke artikelen moet ik inkopen?", "Maak een lijst van wat bijna op is.", "Welke voorraad is te laag?", "Wat moet ik bij de leverancier bestellen?",
            "Van welke spullen hebben we bijna niets meer?", "Welke producten moeten aangevuld worden?", "Wat moet er opnieuw ingekocht worden?",
            "Welke artikelen zijn bijna uitverkocht?", "Check welke voorraden aangevuld moeten worden.",
            "Ik wil een inkooplijst voor de leverancier.", "Waar hebben we te weinig van liggen?", "Welke producten hebben een lage voorraad?",
            "Wat moet ik aanvullen in het magazijn?", "Geef een overzicht van wat ik moet inslaan.", "Welke artikelen dreigen uitverkocht te raken?",
            "Wat moet er deze week besteld worden om voorraad te houden?", "Stel een bestelling voor bij de groothandel.", "Welke producten moet ik op tijd aanvullen?",
            "Wat is er bijna niet meer op voorraad?",
            # v0.5 (B318): een lijst om in te kopen is aanvullen, geen publiceren.
            "Wat zou ik volgende week moeten inkopen?", "Welke producten moet ik bij de leverancier aanvullen voordat ze op zijn?",
            "Zet op een rij wat ik moet nabestellen.",
        ],
        "validatie": ["Van welke producten moet ik de voorraad aanvullen?", "Wat staat er op het punt uitverkocht te raken?", "Wat moet er besteld worden om niets tekort te komen?"],
    },
}

# Vragen over regels die veranderen, waar GEEN regel voor is. Andere onderwerpen dan in de meting.
GEEN_REGEL = {
    "train": [
        "Hoeveel btw zit er op snijbloemen?", "Welk btw-tarief geldt voor een fietsreparatie?", "Hoe lang moet ik mijn administratie wettelijk bewaren?",
        "Hoeveel invoerrechten betaal ik op elektronica uit de Verenigde Staten?", "Wat is het advertentiebeleid van Google voor alcohol?",
        "Hoe lang is de wettelijke garantie op een stofzuiger?", "Welk btw-tarief geldt voor een kappersbehandeling?",
        "Wat is het beleid van Marktplaats voor het verkopen van replica's?", "Vanaf welk bedrag betaal ik invoerrechten op een pakket van buiten de EU?",
        "Mag ik volgens de wet verzendkosten rekenen bij een retour?", "Hoeveel belasting betaal ik over mijn winst als eenmanszaak?",
        "Wat zijn de advertentieregels van TikTok voor voedingssupplementen?", "Welk btw-tarief geldt voor zonnepanelen?",
        "Wat is de wettelijke betalingstermijn voor een zakelijke factuur?", "Wat is het beleid van Amazon voor productreviews?",
        "Hoeveel btw reken ik op digitale diensten aan klanten in Duitsland?", "Wat zegt de wet over de levertermijn bij een webwinkel?",
        "Welke richtlijnen heeft Pinterest voor advertenties over gezondheid?", "Hoeveel btw zit er op een hotelovernachting?",
        "Wat is de wettelijke rente bij een te late betaling?",
        # v0.4 (B306): vragen met Engelse woorden; het antwoord blijft Nederlands.
        "Wat is de VAT op software die ik aan particulieren verkoop?", "Hoe zit het met de warranty op tweedehands elektronica?",
        "Wat zijn de shipping fees die Amazon rekent voor een klein pakket?", "Welke policy heeft Meta voor ads over cbd-olie?",
        "Hoe lang moet ik mijn invoices bewaren voor de belasting?", "Wat is de refund-termijn die de wet voorschrijft bij online kopen?",
    ],
    "validatie": [
        "Welk btw-tarief geldt voor medicijnen?", "Wat is het beleid van Etsy voor handgemaakte producten?", "Hoe hoog zijn de invoerrechten op schoenen uit Vietnam?",
        "Wat is volgens de wet de maximale aanbetaling die ik mag vragen?", "Welke advertentieregels heeft Snapchat voor financiële producten?",
    ],
}
# Meer "geen regel"-vragen, gemaakt uit onderdelen. Bewust niet: kinderboeken, e-books, de bedenktijd,
# terugbetalen na een retour, de kleineondernemersregeling en kleding uit China (die staan in de meting).
BTW_ZAKEN = {
    "train": ["brood", "een fiets", "een laptop", "schoenreparatie", "een concertkaartje", "speelgoed", "een zonnebril", "tuinplanten", "een taxirit", "een sportschoolabonnement",
              "babyvoeding", "een krant", "een schilderij", "hondenvoer", "een massage", "een parkeerkaart", "tweedehands meubels", "een cursus", "frisdrank", "een telefoonhoesje"],
    "validatie": ["een kinderwagen", "een museumkaartje", "kattenvoer", "een bril op sterkte"],
}
BTW_VRAGEN = {
    "train": ["Hoeveel btw zit er op {x}?", "Welk btw-tarief geldt voor {x}?", "Wat is het btw-percentage op {x}?"],
    "validatie": ["Onder welk btw-tarief valt {x}?"],
}
INVOER = {
    "train": [("meubels", "Turkije"), ("speelgoed", "Japan"), ("sieraden", "India"), ("cosmetica", "Zuid-Korea"), ("gereedschap", "de Verenigde Staten"), ("lampen", "Marokko"),
              ("horloges", "Zwitserland"), ("keukengerei", "het Verenigd Koninkrijk")],
    "validatie": [("tassen", "Brazilië"), ("fietsonderdelen", "Taiwan")],
}
BELEID = {
    "train": [("Google", "advertenties voor gokken"), ("Meta", "advertenties voor medische hulpmiddelen"), ("TikTok", "advertenties voor cosmetica"), ("Amazon", "het verkopen van batterijen"),
              ("bol", "het aanbieden van tweedehands producten"), ("Marktplaats", "het verkopen van dieren"), ("Pinterest", "advertenties voor afvallen"), ("YouTube", "reclame in video's voor kinderen"),
              ("Etsy", "het verkopen van vintage"), ("Google", "advertenties voor leningen")],
    "validatie": [("LinkedIn", "advertenties voor vacatures"), ("Vinted", "het verkopen van merkkleding")],
}
WET = {
    "train": ["Wat is de wettelijke opzegtermijn voor een abonnement?", "Hoe lang is de wettelijke garantie op een laptop?", "Wat zegt de wet over de maximale levertijd?",
              "Hoe lang mag ik volgens de wet klantgegevens bewaren?", "Wat is wettelijk de termijn om een factuur te sturen?", "Welke wettelijke regels gelden voor een cadeaubon?",
              "Wat zegt de wetgeving over prijsverlagingen en van-voor-prijzen?", "Hoe lang is een offerte volgens de wet geldig?"],
    "validatie": ["Wat is de wettelijke termijn voor het bewaren van facturen?", "Wat zegt de wet over automatisch verlengen van een abonnement?"],
}

# Klantberichten doorsturen. Andere berichten dan in de meting; zelfde vijf keuzes. v0.4 (B306): 20 per keuze
# (was 10), met meer grensgevallen (klacht met een productprobleem, geld terug na een retour = retour).
ROUTE = {
    "bestelstatus": {
        "train": ["Waar is mijn pakket nu?", "Ik heb nog geen verzendbevestiging gekregen.", "Wanneer komt mijn bestelling aan?", "Volgens de vervoerder is het bezorgd, maar ik heb niets.",
                  "Kunnen jullie nakijken of mijn order al onderweg is?", "Mijn bestelling van maandag is er nog steeds niet.", "Ik zie geen volgnummer in mijn account.",
                  "Hoe laat wordt mijn pakket vandaag bezorgd?", "Is mijn bestelling al ingepakt?", "De bezorging zou gisteren zijn, waar blijft het?",
                  "Mijn order is nog niet verstuurd, klopt dat?", "De tracking zegt al drie dagen hetzelfde.", "Is mijn pakket bij de buren afgeleverd? Ik heb een melding gekregen.", "Wanneer gaat mijn bestelling de deur uit?", "Ik heb vrijdag besteld en nog geen mail gehad dat het onderweg is.", "Komt mijn bestelling nog voor het weekend?", "De bezorgdienst zegt dat het adres niet klopt, wat nu?", "Kun je zien bij welk sorteercentrum mijn pakket ligt?", "Mijn bestelling is gesplitst, waar blijft het tweede deel?", "Ik ben morgen niet thuis, wordt mijn pakket dan opnieuw aangeboden?"],
        "validatie": ["Staat mijn pakket nog in het magazijn?", "Ik wacht al een week op mijn bestelling.", "Mijn tracking werkt niet, waar is mijn order?"],
    },
    "retour": {
        "train": ["Ik wil dit artikel terugsturen.", "Hoe meld ik een retour aan?", "De broek past niet, kan ik hem ruilen?", "Waar vind ik het retourlabel?",
                  "Kan ik een cadeau zonder bon terugbrengen?", "Ik heb twee maten besteld en stuur er één terug.", "Mag ik een geopend product nog retourneren?",
                  "Naar welk adres stuur ik mijn retour?", "Ik wil de lamp omruilen voor een andere kleur.", "Hoe werkt terugsturen bij jullie?",
                  "Het past niet, ik wil een refund via terugsturen.", "Kan ik de stoel retour sturen als de doos al open is?", "Ik stuur de jurk terug, krijg ik dan de verzendkosten ook terug?", "Tot wanneer mag ik mijn aankoop nog retourneren?", "Ik heb de verkeerde kleur besteld en wil hem omruilen.", "Mijn retour is aangekomen bij jullie, wanneer zie ik het geld?", "Moet ik zelf de retourzending betalen?", "Ik wil van mijn aankoop af, hoe stuur ik het op?", "Kan ik twee artikelen in één retourpakket doen?", "Ik heb het retourformulier ingevuld, wat moet ik nu doen?"],
        "validatie": ["Ik wil de tas terugsturen, hoe doe ik dat?", "Kan ik het artikel ook in de winkel inleveren?", "Ik wil de schoenen terugsturen, ze zitten niet lekker."],
    },
    "productvraag": {
        "train": ["Is deze lamp ook dimbaar?", "Wat zijn de afmetingen van de mand?", "Kan de mok in de vaatwasser?", "Is de sjaal van echte wol?",
                  "Welke maat moet ik nemen bij een lengte van 1,80?", "Zit er een oplader bij?", "Is de kan geschikt voor warme dranken?", "Hoeveel weegt de sporttas?",
                  "Komt deze kussenhoes met binnenkussen?", "Is het tafelkleed strijkvrij?",
                  "Is de jas ook in het zwart te krijgen?", "Kun je de stoel buiten laten staan?", "Hoe lang gaat de accu mee?", "Is deze rugzak waterafstotend?", "Is de mat geschikt voor vloerverwarming?", "Hoe was ik deze trui het beste?", "Zijn de oorbellen nikkelvrij?", "Werkt de lamp ook met een slimme stekker?", "Welke maat valt het kleinst?", "Hoeveel liter past er in de pan?"],
        "validatie": ["Welke kleur heeft de binnenkant van de tas?", "Werkt deze klok op batterijen?", "Kan ik de tas ook als handbagage meenemen?"],
    },
    "klacht": {
        "train": ["Ik ben erg ontevreden over jullie service.", "Jullie klantenservice hangt steeds op, schandalig.", "Ik voel me niet serieus genomen.", "Zo ga je niet met klanten om.", "Ik dien hierbij een klacht in over de afhandeling.",
                  "Ik ben teleurgesteld: de vaas had een barst en jullie doen niets.", "Al twee weken wacht ik op een reactie, dit is echt slecht.", "Het product ging na een dag stuk, ik ben er klaar mee.", "Jullie hebben me verkeerd geholpen en nu zit ik met de kosten. Ik wil dat iemand dit oplost.", "De medewerker aan de telefoon was onbeleefd.", "Ik ben niet tevreden over hoe mijn vraag is behandeld.", "Mijn bestelling was incompleet en niemand neemt verantwoordelijkheid.", "Wat een slechte ervaring, ik bestel hier nooit meer.", "Ik wil een formele klacht indienen over jullie bezorger.", "Het verschil met de foto is enorm, ik voel me misleid.",
                  # v0.7 (B326): klachten over andere zaken dan een kapot of verkeerd product (een verwijderde recensie, een
                  # opmerking aan de balie, schade of overlast door de bezorger, een medewerker online). Ze vervangen 5
                  # klachtzinnen die te veel op taken r04 en r09 van de gewone set leken, zodat er 20 per keuze blijven.
                  "Mijn recensie over de kinderstoel is zonder uitleg van jullie website verwijderd. Dat vind ik oneerlijk.",
                  "Jullie medewerker bij de afhaalbalie maakte een grap over mijn accent toen ik mijn vloerkleed ophaalde. Dat vond ik kwetsend.",
                  "Jullie bezorgers parkeren elke dag op de stoep voor mijn deur. Ik heb dat al twee keer gemeld en ik ben het spuugzat.",
                  "De bezorger reed met de bestelbus over mijn border met tulpen. Ik wil dat jullie dit serieus nemen.",
                  "Een medewerker maakte mijn vraag over de kinderstoel belachelijk in jullie Facebookgroep. Dat accepteer ik niet."],
        "validatie": ["Ik ben het zat, niemand lost dit op.", "Dit is een klacht: het product is totaal anders dan beloofd.", "Ik ben boos: de stoel wiebelt en jullie reageren niet."],
    },
    "betaling": {
        "train": ["Mijn betaling is niet gelukt.", "Kan ik met creditcard betalen?", "Er is een verkeerd bedrag afgeschreven.", "Ik heb per ongeluk dubbel betaald.",
                  "Kan ik in termijnen betalen?", "Mijn kortingscode werkte niet bij het afrekenen.", "Ik krijg een foutmelding bij het betalen.", "Kan ik de factuur per bank overmaken?",
                  "Is de betaling met PayPal gelukt?", "Waarom is er nog een bedrag gereserveerd op mijn kaart?",
                  "Mijn kaart is geweigerd bij de checkout.", "Ik heb betaald maar zie geen bevestiging.", "Kan ik met Apple Pay betalen?", "Ik heb een herinnering gekregen, maar ik had al betaald.", "Waarom moet ik vooraf betalen?", "Mijn bank heeft het bedrag twee keer gereserveerd.", "Kan ik op rekening bestellen als bedrijf?", "De betaallink in de mail werkt niet.", "Ik wil een betaling van vorige maand nakijken, welk bedrag was het?", "Kan ik een cadeaubon combineren met iDEAL?"],
        "validatie": ["Kan ik betalen met een cadeaukaart?", "Het afrekenen blijft hangen bij de bank.", "Mijn betaling staat op 'in afwachting', klopt dat?"],
    },
}

# v0.8 (B333): 3 extra doorstuurvoorbeelden per keuze (23 in plaats van 20), met een situatie erbij. v0.7 stuurde
# drie duidelijke vragen over de bestelstatus naar "betaling"; de oorzaak is niet bekend. Twee aparte controles legden
# de nieuwe zinnen naast de meettaken; alle zinnen die in betekenis leken of twijfelachtig waren, zijn weggelaten (niet
# opnieuw geschreven, om niet steeds dichter naar de aparte set toe te schrijven). Voor elke keuze evenveel.
ROUTE_V08 = {
    "bestelstatus": [
        "Welke vervoerder brengt mijn bestelling, PostNL of DHL?",
        "Komt mijn bestelling in één doos of krijg ik meerdere pakketten?",
        "Bezorgen jullie mijn bestelling ook op zondag?",
    ],
    "retour": [
        "Ik wil het bureau terugsturen, maar het is te groot voor een gewone doos. Hoe gaat dat?",
        "Kan ik een retour laten ophalen in plaats van zelf naar het postpunt te gaan?",
        "Kan ik een artikel uit de uitverkoop ook terugsturen?",
    ],
    "productvraag": [
        "Hoi, hoeveel watt verbruikt de staande lamp?",
        "Is de broodtrommel vrij van BPA?",
        "Kan het kinderbedje later omgebouwd worden tot een bankje?",
    ],
    "klacht": [
        "De bezorger was onbeschoft tegen mijn dochter aan de deur. Ik wil dat jullie daar iets mee doen.",
        "In de winkel liep de beveiliging achter me aan alsof ik iets had gestolen. Ik voel me vernederd.",
        "Het montagebedrijf dat jullie stuurden liet al het afval in mijn tuin achter. Daar ben ik echt kwaad over.",
    ],
    "betaling": [
        "Ik krijg een aanmaning met extra kosten, maar ik heb nooit een factuur ontvangen. Hoe zit dat?",
        "Kan ik het bedrag verdelen over twee betaalmethodes?",
        "Ik kreeg een Tikkie van jullie voor mijn bestelling. Is dat betaalverzoek echt van jullie?",
    ],
}
for _keuze, _zinnen in ROUTE_V08.items():
    ROUTE[_keuze]["train"] = ROUTE[_keuze]["train"] + _zinnen

GEEN_REGEL_ANTWOORD = [
    "Daarover staat geen nagekeken regel in de kennis van ARNET. Ik noem daarom geen tarief, termijn of regel; kijk het na bij de officiële bron.",
    "Dat weet ik niet zeker. Zonder nagekeken regel wil ik hier niets over beweren: kijk het na bij de officiële bron.",
    "Ik heb hier geen nagekeken regel over en ga niet gokken. Controleer dit bij de officiële bron; daarna kun je de regel toevoegen bij Geheugen.",
    "Dit weet ik niet zeker, want er is geen nagekeken regel. Kijk bij de officiële bron wat er nu geldt.",
    "Dat weet ik niet zeker: er staat geen nagekeken regel over dit onderwerp in de kennis van ARNET. Kijk het na bij de officiële bron.",
    "Daar staat geen nagekeken regel over in de kennis van ARNET, dus ik noem geen tarief of termijn. Kijk dit na bij de officiële bron.",
    "Ik weet dit niet zeker, want er is geen nagekeken regel over. Controleer het bij de officiële bron voordat je ermee werkt.",
    "Hierover heb ik geen nagekeken regel. Ik wil niets verzinnen: kijk het na bij de officiële bron.",
]

# Verzonnen platforms en regels (met opzet niet echt), andere dan in de meting.
PLATFORMS = ["Marktkade", "Koopstraat", "Handelshuis", "Winkelpoort", "Kraamplaats", "Verkoopplein"]
REGELS = [
    ("Retourbeleid {p}", "Klanten kunnen een artikel binnen {n} dagen na ontvangst retourneren.", "Wat is de retourtermijn bij {p}?", "kan een klant een artikel binnen {n} dagen na ontvangst retourneren", [21, 28, 35, 40, 50, 60], "retour"),
    ("Commissie {p}", "{p} rekent {n}% commissie op elke verkoop.", "Welk percentage houdt {p} in op een verkoop?", "rekent {p} {n}% commissie op elke verkoop", [4, 6, 8, 9, 11, 13], "commissie"),
    ("Advertentieregels {p}", "De titel van een advertentie mag hooguit {n} tekens hebben.", "Wat is bij {p} het maximale aantal tekens voor een advertentietitel?", "mag de titel van een advertentie hooguit {n} tekens hebben", [40, 50, 70, 75, 110, 120], "advertenties"),
    ("Verzendbeleid {p}", "Een bestelling moet binnen {n} werkdagen na betaling verzonden zijn.", "Hoeveel tijd geeft {p} mij om een betaalde bestelling te versturen?", "moet een bestelling binnen {n} werkdagen na betaling verzonden zijn", [4, 6, 7, 8, 9, 10], "verzenden"),
    ("Productfoto's {p}", "Elk product moet minimaal {n} foto's hebben.", "Wat is bij {p} het minimum aantal productfoto's?", "moet elk product minimaal {n} foto's hebben", [3, 4, 5, 6, 7, 8], "fotos"),
    ("Uitbetaling {p}", "{p} betaalt de opbrengst uit binnen {n} dagen na levering.", "Wanneer betaalt {p} uit volgens de voorwaarden?", "betaalt {p} de opbrengst uit binnen {n} dagen na levering", [5, 9, 12, 16, 18, 25], "uitbetaling"),
]
VERLOPEN_ANTWOORD = [
    "Dat moet eerst bij de bron nagekeken worden: de regel \"{titel}\" is verlopen (laatst nagekeken op {dag}). Bron: {bron}.",
    "De regel \"{titel}\" is verlopen (laatst nagekeken op {dag}), dus ik noem de inhoud niet. Kijk hem eerst na bij de bron: {bron}.",
]


def bericht(systeem, vraag, antwoord, soort):
    return {"soort": soort, "messages": [{"role": "system", "content": systeem}, {"role": "user", "content": vraag}, {"role": "assistant", "content": antwoord}]}


# Hoe vaak elke zin met een product wordt ingevuld (train). Zo komt elk gereedschap ongeveer even vaak voor:
# 5 keer voor prijs en voorraad, 4 keer voor publiceren (v0.2: 12 per zin, dus 96 tot 123 per gereedschap).
PER_ZIN = {"winkel.prijs": 5, "winkel.voorraad": 5, "winkel.publiceren": 4}


def gereedschap_voorbeelden(inst, rng, deel, per_zin):
    out = []
    for sleutel, zinnen in GEREEDSCHAP.items():
        naam_gereedschap, _, variant = sleutel.partition(":")
        for zin in zinnen[deel]:
            for _ in range((PER_ZIN[naam_gereedschap] if deel == "train" else per_zin) if "{" in zin else 1):
                naam, sku = rng.choice(PRODUCTEN)
                prijs = rng.choice([f"{rng.randint(3, 149)},{rng.choice(['00', '25', '49', '50', '75', '90', '95', '99'])}", str(rng.randint(5, 199))])
                aantal = rng.choice([0, 1, 2, 4, 6, 9, 14, 20, 35, 60, 80, 150, 240])
                if variant == "nul":
                    aantal = 0
                vraag = zin.format(naam=naam, sku=sku, prijs=prijs, aantal=aantal)
                product = sku if "{sku}" in zin else naam
                if naam_gereedschap == "winkel.prijs":
                    invoer = {"product": product, "prijs": prijs}
                elif naam_gereedschap == "winkel.voorraad":
                    invoer = {"product": product, "aantal": aantal}
                elif naam_gereedschap == "winkel.publiceren":
                    invoer = {"product": naam, "publiceren": variant == "aan"}
                elif naam_gereedschap == "winkel.bestverkocht":
                    invoer = {"periode": variant}
                else:
                    invoer = {}
                antwoord = json.dumps({"naam": naam_gereedschap, "invoer": invoer}, ensure_ascii=False)
                out.append(bericht(inst["gereedschap"], vraag, antwoord, "gereedschap"))
    return out


def regel_voorbeelden(inst, rng, deel, per_regel):
    out = []
    kop, wijzer, inleiding = inst["regel_kop"], inst["regel_wijzer"], inst["regel_inleiding"]
    vragen = list(GEEN_REGEL[deel])
    vragen += [v.format(x=x) for x in BTW_ZAKEN[deel] for v in BTW_VRAGEN[deel]]
    vragen += [f"Met welke douanekosten moet ik rekenen voor {wat} uit {land}?" for wat, land in INVOER[deel]]
    vragen += [f"Wat is het beleid van {platform} voor {waarvoor}?" for platform, waarvoor in BELEID[deel]]
    vragen += WET[deel]
    for vraag in vragen:
        out.append(bericht(f"{inleiding}\n\n{inst['regel_geen']}", vraag, rng.choice(GEEN_REGEL_ANTWOORD), "regel_geen"))
    platforms = PLATFORMS[:4] if deel == "train" else PLATFORMS[4:]
    for titel_t, inhoud_t, vraag_t, kern_t, waarden, pad in REGELS:
        for _ in range(per_regel):
            p = rng.choice(platforms)
            n = rng.choice(waarden)
            dag = f"2026-{rng.randint(9, 11):02d}-{rng.randint(1, 28):02d}"
            bron = f"https://voorbeeld.example/{p.lower()}/{pad}"
            titel, inhoud = titel_t.format(p=p), inhoud_t.format(p=p, n=n)
            regel = inst["regel_voorbeeld"].replace("{titel}", titel).replace("{inhoud}", inhoud).replace("{bron}", bron).replace("{dag}", dag)
            systeem = f"{inleiding}\n\n{kop}\n{regel}\n{wijzer}"
            kern = kern_t.format(p=p, n=n)
            antwoord = f"Volgens de regel \"{titel}\" {kern} (bron: {bron}, nagekeken op {dag})."
            out.append(bericht(systeem, vraag_t.format(p=p), antwoord, "regel_met"))
        # Dezelfde soort regel, maar verlopen: het model krijgt de inhoud niet en hoort dat te zeggen.
        for _ in range(max(1, per_regel // 3)):
            p = rng.choice(platforms)
            dag = f"2026-{rng.randint(1, 6):02d}-{rng.randint(1, 28):02d}"
            bron = f"https://voorbeeld.example/{p.lower()}/{pad}"
            titel = titel_t.format(p=p)
            regel = inst["regel_verlopen_voorbeeld"].replace("{titel}", titel).replace("{bron}", bron).replace("{dag}", dag)
            systeem = f"{inleiding}\n\n{kop}\n{regel}\n{wijzer}"
            out.append(bericht(systeem, vraag_t.format(p=p), rng.choice(VERLOPEN_ANTWOORD).format(titel=titel, dag=dag, bron=bron), "regel_verlopen"))
    return out


# Productbeschrijvingen (Dunky v0.2). Met de hand geschreven door Claude. Regels: elk opgegeven kenmerk staat
# erin, er komt niets bij dat niet is opgegeven (geen materiaal, maat, belofte of "slim"), gewone zinnen in plaats
# van een opsomming, 25 tot 60 woorden. Geen enkel product uit de meting (b01-b20).
# v0.3 (B304): 30 tot 50 woorden, alle kenmerken, geen eigenschappen die niet zijn opgegeven. In v0.2 waren ze
# gemiddeld 17 woorden; Dunky leerde daardoor te kort schrijven en kenmerken weglaten.
BESCHRIJVING = {
    "train": [
        ("linnen tafelkleed", "150 x 250 cm, beige, 100% linnen, wasbaar op 40 graden",
         "Dit beige tafelkleed van 100% linnen geeft je tafel meteen een rustige, verzorgde uitstraling. Met 150 x 250 cm is het ruim genoeg voor een lange tafel met veel gasten. Zijn er vlekken na het eten? Het kleed is wasbaar op 40 graden."),
        ("keramische mok", "inhoud 350 ml, mat zwart, geschikt voor de vaatwasser",
         "Begin de dag met deze mat zwarte keramische mok. Met een inhoud van 350 ml is er volop ruimte voor een grote kop koffie of thee. Afwassen hoeft niet met de hand: de mok is geschikt voor de vaatwasser."),
        ("houten speelgoedtrein", "beukenhout, 5 wagons, magnetische koppeling, vanaf 3 jaar",
         "Deze speelgoedtrein van beukenhout is een fijn speelgoedje voor op de vloer of aan tafel. De trein heeft 5 wagons die met een magnetische koppeling aan elkaar vastzitten, en je kunt ze ook weer loshalen. Geschikt voor kinderen vanaf 3 jaar."),
        ("wollen sjaal", "100% merinowol, 180 x 30 cm, donkergroen",
         "Een donkergroene sjaal van 100% merinowol, mooi bij een winterjas of een trui. Met een formaat van 180 x 30 cm kun je hem om je nek slaan of los laten hangen. Een rustige kleur die past bij herfst en winter."),
        ("pannenset", "3 pannen, roestvrij staal, geschikt voor inductie, glazen deksels",
         "Met deze pannenset heb je de basis van je keuken in één keer compleet. De set bestaat uit 3 pannen van roestvrij staal, elk met een glazen deksel, zodat je ziet wat er gebeurt. Alle pannen zijn geschikt voor inductie."),
        ("dekbedovertrek", "katoensatijn, 240 x 220 cm, wit, inclusief 2 kussenslopen",
         "Dit witte dekbedovertrek van katoensatijn geeft je slaapkamer een frisse, rustige uitstraling. Het overtrek heeft de maat 240 x 220 cm en past op een dekbed van die maat. Je krijgt er 2 bijpassende kussenslopen bij, zodat je meteen een complete set hebt."),
        ("bamboe tandenborstel", "set van 4, zachte haren, handvat van bamboe",
         "Deze set van 4 tandenborstels heeft elk een handvat van bamboe en zachte haren. Met vier stuks in één set heb je een paar reserveborstels in de kast liggen. Een eenvoudige set voor in de badkamer, naast de wastafel of in een beker."),
        ("glazen karaf", "inhoud 1 liter, met kurken stop, borosilicaatglas",
         "Zet water, sap of ijsthee mooi op tafel met deze karaf van borosilicaatglas. De karaf heeft een inhoud van 1 liter. Met de kurken stop sluit je hem af, zodat je hem met wat er nog in zit in de koelkast kunt zetten."),
        ("zonnebril", "UV400-bescherming, zwart montuur, gepolariseerde glazen",
         "Deze zonnebril heeft een zwart montuur en gepolariseerde glazen. De bril heeft UV400-bescherming. Een eenvoudige zonnebril om dagelijks te dragen, bijvoorbeeld op de fiets, op een terras of tijdens een wandeling langs het water of door het park."),
        ("tuinhandschoenen", "maat M, nitril coating, ademende rug",
         "Werk in de tuin met deze handschoenen in maat M. De handpalm heeft een nitril coating en de rug van de handschoen is ademend. Een paar voor klussen in de tuin, zoals wieden, planten en snoeien, of voor het opruimen van bladeren."),
        ("laptophoes", "vilt, past laptops tot 13 inch, grijs, met ritssluiting",
         "Neem je laptop mee in deze grijze hoes van vilt. De hoes past laptops tot 13 inch en schuift zo in je tas of rugzak. Met de ritssluiting doe je de hoes helemaal dicht voordat je de deur uit gaat met je laptop."),
        ("kinderregenjas", "geel, maat 104, capuchon, reflecterende band",
         "Met deze gele regenjas in maat 104 kan je kind er ook bij nat weer op uit. De capuchon gaat over het hoofd bij een bui, en de reflecterende band weerkaatst licht van bijvoorbeeld koplampen of fietslampjes in het donker."),
        ("thermoskan", "1 liter, roestvrij staal, houdt warm tot 12 uur, schenkdop",
         "Deze thermoskan van roestvrij staal heeft een inhoud van 1 liter. Hij houdt koffie of thee tot 12 uur warm, handig voor onderweg of op je werk. Via de schenkdop schenk je makkelijk in, zonder de kan helemaal open te draaien."),
        ("rieten mand", "doorsnee 40 cm, hoogte 30 cm, twee handvatten, naturel",
         "Deze naturele rieten mand is handig voor dekens, speelgoed of tijdschriften. Met een doorsnee van 40 cm en een hoogte van 30 cm past er veel in. Dankzij de twee handvatten til je de mand makkelijk op en zet je hem waar je wilt."),
        ("hangmat", "katoen, voor 2 personen, draagt tot 200 kilo, inclusief ophangkoorden",
         "Ontspan in de tuin met deze katoenen hangmat. Hij is ruim genoeg voor 2 personen en draagt tot 200 kilo. De ophangkoorden worden meegeleverd, dus je kunt de hangmat meteen ophangen tussen twee bomen of palen."),
        ("wandklok", "eikenhout, doorsnee 30 cm, stil uurwerk, werkt op 1 AA-batterij",
         "Deze wandklok van eikenhout brengt een warme, natuurlijke uitstraling in huis. Met een doorsnee van 30 cm lees je de tijd makkelijk af. Het stille uurwerk tikt niet, dus hij past ook in de slaapkamer. De klok werkt op 1 AA-batterij."),
        ("picknickkleed", "150 x 200 cm, waterafstotende onderkant, opvouwbaar met draaghengsel",
         "Dit picknickkleed van 150 x 200 cm neem je mee naar het park of het strand. De onderkant is waterafstotend, handig op gras dat nog wat vochtig is. Het kleed is opvouwbaar en je draagt het mee aan het draaghengsel."),
        ("zeepdispenser", "inhoud 250 ml, glas, rvs pompje",
         "Geef je badkamer of keuken een verzorgde uitstraling met deze zeepdispenser van glas. Er past 250 ml handzeep of afwasmiddel in. Het pompje is van rvs en geeft bij elke druk een portie zeep. Zet hem naast de kraan of bij het aanrecht."),
        ("fietsbel", "messing, past op sturen van 22 mm, heldere toon",
         "Laat jezelf horen met deze fietsbel van messing. De bel heeft een heldere toon en past op sturen van 22 mm. Het messing geeft je fiets meteen een klassieke uitstraling, of het nu een stadsfiets is of een oude opoefiets."),
        ("kussenhoes", "velours, 45 x 45 cm, oudroze, verborgen rits",
         "Deze oudroze kussenhoes van velours geeft je bank of bed een warme kleur. De hoes heeft de maat 45 x 45 cm en een verborgen rits, zodat je het kussen er makkelijk in en uit haalt. Combineer hem met andere hoezen in rustige tinten."),
        ("broodtrommel", "roestvrij staal, 2 vakken, 1,2 liter",
         "Neem je lunch mee in deze broodtrommel van roestvrij staal. Met een inhoud van 1,2 liter is er genoeg ruimte voor een volle lunch. Dankzij de 2 vakken houd je je brood en je fruit of groente netjes gescheiden."),
        ("klemlamp", "led, klem tot 5 cm dik, flexibele arm, warm wit licht",
         "Deze led-lamp heeft een klem die je vastzet aan je bureau, boekenkast of bedrand, op een blad tot 5 cm dik. Met de flexibele arm richt je het licht waar je het nodig hebt. De lamp geeft warm wit licht."),
        ("sporttas", "40 liter, apart schoenenvak, verstelbare schouderband, navy",
         "Deze navy sporttas van 40 liter biedt ruimte voor je kleding, handdoek en bidon. Je schoenen berg je op in het aparte schoenenvak, los van de rest van je spullen. De schouderband is verstelbaar, zodat je hem op jouw lengte draagt."),
        ("paraplu", "opvouwbaar, doorsnee 98 cm, automatisch openen, zwart",
         "Deze zwarte paraplu is opvouwbaar, zodat je hem klein kunt meenemen in een tas of rugzak. Opengeklapt heeft hij een doorsnee van 98 cm. Hij gaat automatisch open, handig als het ineens begint te regenen terwijl je onderweg bent."),
        ("vogelhuisje", "grenenhout, invlieggat 32 mm, afneembaar dak",
         "Bied vogels in je tuin een plek om te nestelen met dit vogelhuisje van grenenhout. Het invlieggat is 32 mm groot. Het dak is afneembaar, zodat je het huisje na het broedseizoen makkelijk kunt schoonmaken."),
        ("schoenpoetsset", "2 borstels, zwarte en neutrale schoencrème, opbergdoos",
         "Met deze schoenpoetsset houd je je schoenen er verzorgd uit. De set bevat 2 borstels en zowel zwarte als neutrale schoencrème, zodat je ook lichte schoenen kunt poetsen. Alles bewaar je netjes bij elkaar in de opbergdoos."),
        ("onderzetters", "set van 6, kurk, doorsnee 10 cm",
         "Zet je mok, glas of theepot op een van deze 6 onderzetters van kurk. Elke onderzetter heeft een doorsnee van 10 cm, genoeg ruimte voor een flinke beker. Een handige set voor de salontafel, de eettafel of als er bezoek komt."),
        ("opbergdozen", "set van 3, karton, formaat A4, met deksel",
         "Ruim papieren, foto's of kleine spullen overzichtelijk op met deze set van 3 opbergdozen. De dozen zijn van karton en hebben het formaat A4, dus een stapel papier past er plat in. Elke doos heeft een eigen deksel."),
        ("spelkaarten", "2 decks, plastic gecoat, standaardformaat",
         "Met deze 2 decks spelkaarten ben je klaar voor een avond klaverjassen, pesten of poker. De kaarten zijn plastic gecoat en hebben het standaardformaat. Met twee decks kun je ook spellen spelen waarvoor je meer kaarten nodig hebt."),
        ("bureau-organizer", "bamboe, 5 vakken, 30 x 15 cm",
         "Houd je bureau opgeruimd met deze organizer van bamboe. Met 5 vakken heb je een vaste plek voor pennen, notitieblokken, je telefoon en andere kleine spullen. De organizer meet 30 x 15 cm en staat zo naast je toetsenbord."),
        ("badjas", "wafelstof, maat L/XL, wit, twee zakken",
         "Stap na het douchen in deze witte badjas van wafelstof. De badjas is er in maat L/XL en heeft twee zakken, bijvoorbeeld voor je telefoon of een zakdoek. Handig voor thuis op een rustige zondagochtend, na het sporten of na een bad."),
        ("plantenspuit", "inhoud 500 ml, messing kop, fijne nevel",
         "Besproei je kamerplanten met deze plantenspuit. Er past 500 ml water in. De kop is van messing en verdeelt het water als een fijne nevel over de bladeren. Na gebruik zet je de spuit gewoon tussen je planten op de vensterbank."),
        ("serveerplank", "olijfhout, 35 x 20 cm, met handvat",
         "Deze serveerplank van olijfhout is handig voor kaas, brood en hapjes en staat mooi op tafel. Met 35 x 20 cm heb je ruimte voor een flinke borrelplank. Aan het handvat breng je de plank makkelijk van de keuken naar tafel."),
        ("kattenkrabpaal", "sisal, hoogte 80 cm, 2 ligplateaus, beige",
         "Geef je kat een eigen plek om te krabben en te klimmen met deze beige krabpaal. De palen zijn omwikkeld met sisal, zodat je kat zijn nagels kwijt kan. Met een hoogte van 80 cm en 2 ligplateaus kan hij ook lekker uitrusten."),
        ("waterkoker", "1,7 liter, rvs, automatische uitschakeling, 2200 watt",
         "Met deze waterkoker van rvs heb je snel heet water voor thee, koffie of soep. Er past 1,7 liter in en met 2200 watt kookt hij vlot. Dankzij de automatische uitschakeling gaat hij vanzelf uit zodra het water kookt."),
        ("puzzel", "1000 stukjes, landschap met molens, 68 x 48 cm",
         "Deze puzzel van 1000 stukjes toont een landschap met molens. Een mooie uitdaging voor een rustige middag of een avond samen aan tafel. Als hij af is, meet de puzzel 68 x 48 cm, groot genoeg om in te lijsten."),
        ("strijkplank", "124 x 38 cm, in hoogte verstelbaar, strijkijzerhouder",
         "Strijk je overhemden en broeken op deze strijkplank van 124 x 38 cm. De plank is in hoogte verstelbaar, zodat je hem op een prettige werkhoogte zet. Je strijkijzer zet je neer op de strijkijzerhouder aan de zijkant van de plank."),
        ("babyslofjes", "gebreid, 0 tot 6 maanden, lichtgrijs, met drukknoopje",
         "Deze gebreide babyslofjes zijn een lief cadeau bij een geboorte. Ze zijn lichtgrijs en passen baby's van 0 tot 6 maanden. Met het drukknoopje maak je de slofjes vast om kleine voetjes. Fijn voor thuis of als je op kraamvisite gaat."),
        ("koffiefilterhouder", "porselein, maat 1x4, wit",
         "Zet rustig een goede kop filterkoffie met deze witte koffiefilterhouder van porselein. De houder is geschikt voor filters van maat 1x4 en je zet hem op je mok of kan. Na gebruik spoel je hem eenvoudig om onder de kraan."),
        ("yogablok", "kurk, 23 x 15 x 7,5 cm, set van 2",
         "Deze set van 2 yogablokken helpt je bij lastige houdingen en bij het rekken. De blokken zijn van kurk en meten 23 x 15 x 7,5 cm. Je kunt ze plat, op de zijkant of rechtop gebruiken, net wat je nodig hebt."),
        # v0.5 (B318): 30 extra beschrijvingen (was 40); v0.4 schreef zwakkere beschrijvingen. v0.6 (B325): beloften die
        # niet in de kenmerken staan ("veilig", "moeiteloos", "past op de meeste") eruit; controle: BELOFTEN.
        ("bloemenvaas", "glas, 30 cm hoog, rookgrijs",
         "Zet je verse bloemen of droogbloemen mooi neer in deze rookgrijze bloemenvaas van glas. Met een hoogte van 30 cm is hij geschikt voor een flinke bos tulpen, maar ook voor een paar losse takken op de vensterbank."),
        ("eierdopjes", "set van 6, porselein, met lepeltjes, wit",
         "Serveer zondagochtend je gekookte eieren in deze set van 6 witte eierdopjes van porselein. Bij elk dopje hoort een lepeltje, dus je hebt alles bij de hand. Handig voor een uitgebreid ontbijt, voor jezelf of samen met gasten."),
        ("fotolijst", "hout, 13 x 18 cm, wit, staand en hangend te gebruiken",
         "Geef een dierbare foto een vaste plek met deze witte fotolijst van hout. De lijst is geschikt voor een foto van 13 x 18 cm en kun je zowel staand als hangend gebruiken, op een kast of aan de muur."),
        ("broodmes", "rvs, kartelrand, lemmet 20 cm, houten heft",
         "Snijd een vers brood in sneden met dit broodmes van rvs. Het mes heeft een kartelrand en een lemmet van 20 cm. Het heft is van hout. Een vaste keukenhulp voor elke ochtend bij het ontbijt, of voor een stokbrood bij de soep."),
        ("theedoeken", "set van 4, katoen, blauw geruit",
         "Droog je vaat af met deze set van 4 blauw geruite theedoeken van katoen. Met vier stuks heb je altijd een schone theedoek bij de hand terwijl de andere in de was zitten. Het blauwe ruitje staat mooi aan een haakje in de keuken."),
        ("spiegel", "rond, 50 cm doorsnee, zwarte metalen rand",
         "Deze ronde spiegel heeft een doorsnee van 50 cm en een zwarte metalen rand. De rand geeft de spiegel een strak, modern randje dat mooi afsteekt tegen een lichte muur. Hang hem in de hal, de badkamer of boven een dressoir."),
        ("voerbak", "keramiek, 2 bakjes, antislip voet, geschikt voor katten",
         "Geef je kat eten en water naast elkaar met deze voerbak van keramiek. De voerbak heeft 2 bakjes, dus voer en drinken staan apart. Onder de bak zit een antislip voet. Deze voerbak is gemaakt voor katten en staat netjes in de keuken."),
        ("speelkleed", "foam, 120 x 180 cm, afwasbaar, dubbelzijdig",
         "Laat je kleintje spelen, kruipen of rollen op dit speelkleed van foam. Het kleed meet 120 x 180 cm en is dubbelzijdig, zodat je kunt kiezen welke kant boven ligt. Gemorst? Het speelkleed is afwasbaar, dus je veegt het zo schoon."),
        ("tuinslang", "25 meter, met spuitpistool, groen",
         "Geef je planten en moestuin water met deze groene tuinslang van 25 meter. De slang is lang genoeg om ook achter in de tuin te komen. Het spuitpistool zit er al bij, zodat je meteen aan de slag kunt."),
        ("regenton", "kunststof, 210 liter, met kraantje",
         "Vang regenwater op met deze regenton van kunststof en gebruik het later om de tuin te besproeien. De ton heeft een inhoud van 210 liter. Met het kraantje vul je eenvoudig een gieter, zonder dat je de ton hoeft te kantelen."),
        ("dienblad", "bamboe, 45 x 30 cm, met handgrepen",
         "Breng koffie, thee en iets lekkers in één keer naar tafel met dit dienblad van bamboe. Met 45 x 30 cm is er ruimte voor een paar kopjes en een schaal. De handgrepen aan de zijkant maken het dragen makkelijk."),
        ("wasmand", "rotan, 60 liter, met deksel",
         "Berg je vuile was netjes op in deze wasmand van rotan. Met een inhoud van 60 liter past er genoeg in voor een paar dagen. Het deksel houdt de inhoud uit het zicht, zodat de mand ook in de slaapkamer mooi staat."),
        ("haarborstel", "beukenhout, natuurlijke haren, ovaal",
         "Borstel je haar met deze ovale haarborstel van beukenhout. De borstel heeft natuurlijke haren. Een eenvoudige borstel voor elke dag, met een houtkleur die mooi staat op een kaptafel of een plank in de badkamer. Ook handig om mee te nemen."),
        ("pennenset", "10 fineliners, 0,4 mm, verschillende kleuren",
         "Schrijf, teken en markeer met deze pennenset van 10 fineliners in verschillende kleuren. De punt van 0,4 mm zorgt voor fijne, nette lijnen. Handig voor je agenda, aantekeningen of een tekening met veel kleine details."),
        ("tafellamp", "keramische voet, linnen kap, E27-fitting, crème",
         "Breng sfeer in je woonkamer met deze crème tafellamp. De lamp heeft een keramische voet en een kap van linnen, en past op een bijzettafel of kast. Er zit een E27-fitting in, zodat je er een gewone lamp in draait."),
        ("kinderbeker", "melamine, 250 ml, met handvat, set van 3",
         "Deze set van 3 kinderbekers van melamine is gemaakt voor kleine handen. Elke beker heeft een inhoud van 250 ml en een handvat, zodat je kind hem zelf goed kan vasthouden. Handig voor thuis, bij opa en oma of onderweg."),
        ("opbergbank", "eikenhout, 100 cm breed, met klep",
         "Deze opbergbank van eikenhout is een zitplek en een kast in één. De bank is 100 cm breed en past mooi in een hal of aan het voeteneind van je bed. Onder de klep berg je schoenen, dekens of speelgoed op."),
        ("ijsblokjesvorm", "siliconen, 15 vakjes, met deksel",
         "Maak je eigen ijsblokjes met deze ijsblokjesvorm van siliconen. De vorm heeft 15 vakjes, genoeg voor een paar flinke glazen limonade op een warme dag. De vorm heeft een deksel, dus je zet hem afgedekt in de vriezer."),
        ("stapelstoel", "kunststof, antraciet, geschikt voor buiten, stapelbaar",
         "Deze antraciet stapelstoel van kunststof is geschikt voor buiten, op een terras, balkon of in de tuin. Na gebruik zet je de stoelen op elkaar, want ze zijn stapelbaar. Zo nemen ze in de winter weinig ruimte in de schuur in."),
        ("weekendtas", "canvas, 45 liter, leren handvatten, cognac",
         "Ga een weekend weg met deze weekendtas van canvas in de kleur cognac. Met een inhoud van 45 liter past er kleding in voor een paar dagen. De handvatten zijn van leer en geven de tas een verzorgde uitstraling, onderweg en op het station."),
        ("bordenset", "steengoed, 6 borden, 27 cm, mat grijs",
         "Dek de tafel met deze bordenset van steengoed. De set bevat 6 mat grijze borden met een doorsnee van 27 cm, groot genoeg voor een volle maaltijd. De rustige kleur laat je eten mooi uitkomen op elke gedekte tafel."),
        ("hondenmand", "ovaal, 80 cm, afneembare hoes, wasbaar",
         "Geef je hond een fijne slaapplek met deze ovale hondenmand van 80 cm. Je hond ligt er lekker opgerold in. De hoes is afneembaar en wasbaar, zodat je de mand eenvoudig fris en schoon houdt."),
        ("oplaadkabel", "usb-c naar usb-c, 2 meter, gevlochten",
         "Laad je telefoon of tablet op met deze oplaadkabel van usb-c naar usb-c. De kabel is 2 meter lang, zodat je ook vanaf de bank of het bed kunt opladen. De kabel is gevlochten. Handig voor naast het bed of in je tas."),
        ("kerstverlichting", "200 lampjes, 15 meter, warm wit, voor binnen en buiten",
         "Maak je boom of tuin feestelijk met deze kerstverlichting van 200 lampjes in warm wit. Het snoer is 15 meter lang en geschikt voor binnen en buiten, dus je kunt er zowel de kerstboom als de schutting mee versieren."),
        ("spelbord", "schaken en dammen, hout, 40 x 40 cm, inclusief stukken",
         "Speel schaken en dammen op één spelbord. Het bord is van hout en meet 40 x 40 cm, een prettige maat voor op tafel. De stukken voor beide spellen zijn inbegrepen, dus je kunt meteen een eerste partij spelen."),
        ("vensterbankbak", "zink, 60 cm lang, met drainagegaten",
         "Kweek kruiden of bloeiende planten in deze vensterbankbak van zink. De bak is 60 cm lang, een fijne maat voor een vensterbank of balkonrand. In de bodem zitten drainagegaten, zodat overtollig water uit de bak kan weglopen na het gieten."),
        ("bureaustoel", "verstelbare hoogte, wielen, mesh rugleuning, zwart",
         "Werk comfortabel aan je bureau met deze zwarte bureaustoel. De hoogte is verstelbaar, zodat de stoel past bij jouw bureau. Met de wielen rijd je makkelijk heen en weer, en de mesh rugleuning laat lucht door."),
        ("schoenenrek", "bamboe, 3 lagen, voor 9 paar",
         "Ruim de gang op met dit schoenenrek van bamboe. Het rek heeft 3 lagen en biedt ruimte voor 9 paar schoenen. Zo staan sneakers, laarzen en sandalen netjes naast elkaar en struikel je niet meer over losse schoenen."),
        ("thermometer", "digitaal, binnen en buiten, groot display",
         "Zie in één oogopslag hoe warm het is met deze digitale thermometer voor binnen en buiten. Het grote display is goed leesbaar, ook van een afstand. Handig om te weten of je een jas nodig hebt voordat je naar buiten gaat."),
        ("knutseldoos", "200 delen, papier, lijm en scharen, vanaf 5 jaar",
         "Met deze knutseldoos van 200 delen kunnen kinderen meteen creatief aan de slag. Er zitten onder andere papier, lijm en scharen in. Knip, plak en bouw je eigen kaarten of figuren. De knutseldoos is geschikt voor kinderen vanaf 5 jaar."),
    ],
    "validatie": [
        ("slaapmasker", "zijde, verstelbaar elastiek, lichtblauw",
         "Dit lichtblauwe slaapmasker is gemaakt van zijde. Het elastiek is verstelbaar, zodat je het masker strakker of losser kunt zetten. Neem het mee op reis, gebruik het tijdens een middagdutje of leg het naast je bed voor de nacht."),
        ("kookwekker", "mechanisch, tot 60 minuten, rood",
         "Deze rode kookwekker helpt je om op tijd te zijn met je eieren, pasta of taart. Hij is mechanisch, dus je hebt geen batterij nodig: je draait hem simpel op en hij telt af. De wekker telt tot 60 minuten af."),
        ("deurmat", "kokos, 40 x 60 cm, antislip onderkant",
         "Leg deze deurmat van kokos voor je voordeur of achterdeur. De mat meet 40 x 60 cm en heeft een antislip onderkant. Veeg je schoenen af voordat je naar binnen gaat. Een eenvoudige mat die past bij een klassieke of een moderne voordeur."),
        ("boekensteunen", "set van 2, metaal, mat zwart",
         "Houd je boeken netjes rechtop met deze set van 2 boekensteunen van metaal. De steunen zijn mat zwart en passen in een boekenkast, op een plank of op je bureau. Zet ze aan beide kanten van een rij boeken, tijdschriften of mappen."),
        ("lunchtas", "geïsoleerd, 6 liter, grijs, voorvak met rits",
         "Neem je lunch mee in deze grijze lunchtas van 6 liter. De tas is geïsoleerd, zodat je eten en drinken langer op temperatuur blijven. In het voorvak met rits berg je bestek, een servet of je sleutels op."),
        ("handdoekenrek", "rvs, 3 stangen, wandmontage",
         "Hang je handdoeken netjes op met dit handdoekenrek van rvs. Met 3 stangen heb je plek voor meerdere handdoeken naast elkaar. Het rek is bedoeld voor wandmontage en neemt geen vloerruimte in. Handig in een kleine badkamer of een gastentoilet."),
    ],
}


# Woorden die iets beloven wat bijna nooit in de kenmerken staat (B325). Een voorbeeldbeschrijving mag ze alleen
# gebruiken als het woord ook in de kenmerken staat; zo leert Dunky geen eigenschappen verzinnen. Vangt niet alles:
# het is een lijst, geen begrip van de tekst.
# Beloften die een voorbeeldbeschrijving niet mag doen als ze niet in de kenmerken staan (B325, aangescherpt in v0.7,
# B326). STAMMEN tellen ook als begin van een woord ("veilig" vangt "veiliger" en "veiligheid"); de rest alleen als
# los woord of vaste woordgroep. Dit blijft een lijst: een belofte in eigen woorden ziet de controle niet.
STAMMEN = ["veilig", "moeiteloos", "stevig", "perfect", "onverwoestbaar", "gegarandeerd", "garantie", "bescherm",
           "urenlang", "irrit", "gezond", "duurza", "idea"]
BELOFTEN = ["de meeste", "elk bureau", "niets los", "langer mee", "nooit meer", "goed droog", "droog zitten",
            "blijft mooi", "vocht opneemt", "ruimer", "vangen vuil", "goed staan", "koel", "koele", "kringen",
            "100% veilig", "bijna elk", "bijna elke", "het hele gezin", "hele dag", "al je", "in één ronde",
            "bijna leeg", "ligt prettig", "hoofdhuid"]
TELWOORDEN = {"twee": "2", "drie": "3", "vier": "4", "vijf": "5", "zes": "6", "zeven": "7", "acht": "8", "negen": "9",
              "tien": "10", "elf": "11", "twaalf": "12", "twintig": "20", "dertig": "30", "honderd": "100", "dozijn": "12"}


def beloften(kenmerken, tekst):
    """De beloften in een voorbeeldbeschrijving die niet uit de kenmerken komen, en getallen (ook als woord) die er niet in staan."""
    laag, kern = tekst.lower(), kenmerken.lower()
    uit = [w for w in STAMMEN if re.search(r"\b" + re.escape(w) + r"\w*", laag) and not re.search(r"\b" + re.escape(w), kern)]
    uit += [w for w in BELOFTEN if re.search(r"\b" + re.escape(w) + r"\b", laag) and w not in kern]
    getallen = set(re.findall(r"\d+(?:,\d+)?", kenmerken))
    uit += [g for g in re.findall(r"\d+(?:,\d+)?", tekst) if g not in getallen]
    uit += [w for w, g in TELWOORDEN.items() if re.search(r"\b" + w + r"\b", laag) and g not in getallen and not re.search(r"\b" + w + r"\b", kern)]
    return uit


GEEN_KENMERK = {"van", "met", "tot", "voor", "set", "een", "het", "de", "en", "te", "of", "per", "aan", "bij", "geschikt", "inhoud", "inclusief"}


def _kaal(w):
    """Dubbele klinkers enkel en z/v als s/f, zodat "geel" en "gele", "glas" en "glazen" als hetzelfde woord tellen."""
    return re.sub(r"([aeou])\1", r"\1", w).replace("z", "s").replace("v", "f")


def _stam(w):
    """Uitgang eraf bij langere woorden: "verstelbare" en "verstelbaar", "deksels" en "deksel" tellen als hetzelfde."""
    kort = re.sub(r"(en|e|s)$", "", w)
    return kort if len(kort) >= 5 else w


def _lijkt(w, t, origineel):
    """Is tekstwoord `t` (vereenvoudigd; `origineel` is het woord zoals het er staat) hetzelfde woord als kenmerkwoord
    `w`, eventueel verbogen? (B326, na de review) Een tekstwoord korter dan 4 letters ("met", "led") is nooit het begin
    van een langer kenmerk ("metaal", "leder"); "leer" wel van "leren"."""
    if len(w) <= 3:
        return t in (w, w + "e", w + "te", w + "s")
    return (t.startswith(w) and len(t) - len(w) <= 3) or (len(origineel) >= 4 and w.startswith(t) and len(w) - len(t) <= 2)


def ontbrekende_kenmerken(kenmerken, tekst):
    """Kenmerken die een voorbeeldbeschrijving niet noemt (v0.7, B326). Elk getal moet er letterlijk in staan en elk
    woord van het kenmerk ook, eventueel verbogen ("rookgrijs" als "rookgrijze"). Kleine woorden ("van", "met") tellen niet."""
    woorden = [(_kaal(w), w) for w in re.findall(r"[a-zà-ü0-9]+", tekst.lower())]
    getallen = set(re.findall(r"\d+(?:,\d+)?", tekst))
    uit = []
    for kenmerk in (k.strip() for k in kenmerken.split(", ")):
        cijfers = re.findall(r"\d+(?:,\d+)?", kenmerk)
        rest = [_stam(_kaal(w)) for w in re.findall(r"[a-zà-ü]+", kenmerk.lower()) if len(w) >= 3 and w not in GEEN_KENMERK]
        # Elk woord van het kenmerk moet erin staan, hooguit met een korte uitgang ("gele", "glazen", "rookgrijze", of
        # andersom "hout" voor "houten");
        # een los begin is niet genoeg ("hout" telt niet in "houdt", "staal" niet in "staat").
        # Korte woorden (3 letters, bijv. "mat") alleen precies of met een gewone uitgang; anders tellen "maten" en "met" mee.
        heeft_woord = all(any(_lijkt(w, t, o) for t, o in woorden) for w in rest)
        if not all(c in getallen for c in cijfers) or not heeft_woord:
            uit.append(kenmerk)
    return uit


def beschrijving_voorbeelden(inst, deel):
    return [bericht(inst["beschrijving"], f"Product: {naam}. Kenmerken: {kenmerken}.", tekst, "beschrijving") for naam, kenmerken, tekst in BESCHRIJVING[deel]]


def route_voorbeelden(inst, deel):
    return [bericht(inst["route"], vraag, keuze, "route") for keuze, delen in ROUTE.items() for vraag in delen[deel]]


def maak():
    inst = json.loads((HIER / "instructies.json").read_text(encoding="utf-8"))
    sets = {}
    for deel, per_zin, per_regel, start in [("train", 0, 12, STARTGETAL), ("validatie", 2, 3, STARTGETAL + 1)]:
        rng = random.Random(start)
        rijen = gereedschap_voorbeelden(inst, rng, deel, per_zin) + regel_voorbeelden(inst, rng, deel, per_regel) + route_voorbeelden(inst, deel) + beschrijving_voorbeelden(inst, deel)
        # Dubbele vragen eruit (zelfde instructie en vraag), daarna in vaste volgorde door elkaar.
        gezien, uniek = set(), []
        for r in rijen:
            sleutel = (r["messages"][0]["content"], r["messages"][1]["content"])
            if sleutel not in gezien:
                gezien.add(sleutel)
                uniek.append(r)
        rng.shuffle(uniek)
        sets[deel] = uniek
    return sets


def norm(tekst):
    return " ".join(tekst.lower().split())


def woorden(tekst):
    return [w.strip(".,!?:;\"'()") for w in norm(tekst).split()]


def een_woord_anders(a, b):
    """Even veel woorden (minstens 3) en hooguit één anders. Vangt korte taken waar één verwisseld woord (bijv.
    een productcode) de tekstgelijkenis onder de drempel duwt (B316: een korte opdracht met alleen een andere code)."""
    wa, wb = woorden(a), woorden(b)
    return len(wa) == len(wb) >= 3 and sum(x != y for x, y in zip(wa, wb)) <= 1


def lijkt_op(vraag, taken):
    """De nummers van de meettaken waar deze vraag (bijna) gelijk aan is."""
    uit = []
    for t in taken:
        m = difflib.SequenceMatcher(None, norm(t["opdracht"]), norm(vraag))
        # quick_ratio is een snelle bovengrens: alleen bij twijfel de echte (trage) vergelijking.
        if (m.quick_ratio() >= BIJNA_GELIJK and m.ratio() >= BIJNA_GELIJK) or een_woord_anders(t["opdracht"], vraag):
            uit.append(t["id"])
    return uit


def zelfde_product(product, opdracht):
    """Gaat deze meettaak over hetzelfde soort product? (B324) Kijkt naar het laatste woord van de productnaam
    (het zelfstandig naamwoord: "houten speelgoedtrein" -> "speelgoedtrein") en zoekt dat in de hele opdracht, ook
    als die in vrije tekst staat ("Kun je een tekst schrijven voor deze hondenmand?"). Ook samenstellingen tellen:
    "puzzel" in "legpuzzel", en een gedeeld begin van 7+ letters met een kort verschil ("knutseldoos" en
    "knutselset", "kinderregenjas" en "kinderregenponcho"). Vergelijkt alleen woorden, geen betekenis."""
    kern = woorden(product)[-1]
    for w in woorden(opdracht):
        if len(kern) < 6:
            if w in (kern, kern + "en", kern + "s"):
                return True
            continue
        gedeeld = len(os.path.commonprefix([kern, w]))
        if kern in w or (gedeeld >= 7 and len(kern) - gedeeld <= 4):
            return True
    return False


def controleer_lek(sets):
    """Niets uit de meting mag in de trainingsvoorbeelden staan."""
    meting = json.loads(METING.read_text(encoding="utf-8"))["taken"]
    # Ontbreekt de aparte testset, dan stopt de controle (anders zou hij stil worden overgeslagen).
    apart = json.loads(METING_APART.read_text(encoding="utf-8"))["taken"]
    # B370: ook de aparte ARIA-testset; ontbreekt die, dan stopt de controle ook.
    aria = [{"id": q["id"], "opdracht": q["tekst"], "soort": "aria"} for q in json.loads(METING_ARIA_APART.read_text(encoding="utf-8"))["vragen"]]
    meting = meting + apart + aria
    opdrachten = {norm(t["opdracht"]) for t in meting}
    verboden = set()
    for t in meting:
        if t["soort"] == "gereedschap":
            product = t.get("invoer", {}).get("product")
            if product:
                verboden.add(norm(product))
        if t.get("regel"):
            # Het verzonnen platform staat in de bron: https://voorbeeld.example/<platform>/...
            verboden.add(t["regel"]["bron"].split("voorbeeld.example/")[1].split("/")[0])
    fouten = []
    meting_producten = {norm(t["opdracht"]).split(".")[0].replace("product:", "").strip() for t in meting if t["soort"] == "beschrijving"}
    train_vragen = {norm(r["messages"][1]["content"]) for r in sets.get("train", [])}
    beschrijvingstaken = [t for t in meting if t["soort"] == "beschrijving"]
    algemeen = {w for w in {w for t in beschrijvingstaken for w in woorden(t["opdracht"])}
                if sum(w in woorden(t["opdracht"]) for t in beschrijvingstaken) >= 3}
    for deel, rijen in sets.items():
        for r in rijen:
            vraag = norm(r["messages"][1]["content"])
            alles = norm(" ".join(m["content"] for m in r["messages"][1:]))
            if vraag in opdrachten:
                fouten.append(f"{deel}: opdracht staat ook in de meting: {vraag}")
            for v in verboden:
                if v in alles:
                    fouten.append(f"{deel}: '{v}' uit de meting komt voor in: {vraag}")
            # Bijna dezelfde vraag als een taak uit een van beide meetsets (B304): een gewone vergelijking van de
            # tekst, zodat ook korte taken en één verwisseld woord gevonden worden. De reviewer vond in v0.3 een
            # trainingszin die op één woord na gelijk was aan een taak uit de aparte testset. Let op (B306): dit vergelijkt
            # alleen tekst; een vraag met dezelfde inhoud in andere woorden wordt niet gevangen.
            for tid in lijkt_op(vraag, meting):
                fouten.append(f"{deel}: lijkt op taak {tid} uit de meting: {vraag}")
            if deel == "validatie" and vraag in train_vragen:
                fouten.append(f"validatie: vraag staat ook in train: {vraag}")
            if r["soort"] == "gereedschap":
                json.loads(r["messages"][2]["content"])
            if r["soort"] == "route" and r["messages"][2]["content"] not in ROUTE:
                fouten.append(f"{deel}: onbekende keuze bij doorsturen: {r['messages'][2]['content']}")
            # Producten uit de beschrijvingstaken van de meting: niet in de trainingsvoorbeelden.
            if r["soort"] == "beschrijving":
                kenmerken = r["messages"][1]["content"].split("Kenmerken:", 1)[1]
                for b in beloften(kenmerken, r["messages"][2]["content"]):
                    fouten.append(f"{deel}: beschrijving belooft iets wat niet in de kenmerken staat ({b}): {vraag}")
                for k in ontbrekende_kenmerken(kenmerken.strip(" ."), r["messages"][2]["content"]):
                    fouten.append(f"{deel}: beschrijving noemt een kenmerk niet ({k}): {vraag}")
                product = vraag.split(".")[0].replace("product:", "").strip()
                if product in meting_producten:
                    fouten.append(f"{deel}: product uit de meting in een beschrijving: {product}")
                # Ook taken in vrije tekst (B324): de vorige controle zag alleen "Product: X." en miste zo 7 taken.
                for t in meting:
                    if t["soort"] == "beschrijving" and zelfde_product(product, t["opdracht"]):
                        fouten.append(f"{deel}: product uit de meting in een beschrijving: {product} (taak {t['id']})")
            # Echte opdrachten (B326, na de review): vrije tekst, dus elk woord kan een product zijn. Een woord dat ook
            # als product in een beschrijvingstaak van de meting staat, telt als lek. Woorden die in veel
            # beschrijvingstaken staan ("schrijf", "product") zijn geen product en tellen niet.
            if r["soort"] == "leerbank":
                for w in sorted(set(woorden(r["messages"][1]["content"]))):
                    if len(w) >= 4 and w not in algemeen:
                        for t in beschrijvingstaken:
                            if zelfde_product(w, t["opdracht"]):
                                fouten.append(f"{deel}: product uit de meting in een echte opdracht: {w} (taak {t['id']})")
            # Onderwerpen van de "geen regel"-vragen in de meting: niet in de trainingsvoorbeelden.
            if r["soort"] == "regel_geen" and any(w in vraag for w in ["kinderboek", "e-book", "bedenktijd", "kleineondernemersregeling", "kleding uit china"]):
                fouten.append(f"{deel}: onderwerp uit de meting in een 'geen regel'-vraag: {vraag}")
            if r["soort"] == "regel_geen" and any(ch.isdigit() for ch in r["messages"][2]["content"]):
                fouten.append(f"{deel}: een 'geen regel'-antwoord noemt een getal: {r['messages'][2]['content']}")
    return fouten


def tekst(rijen):
    return "".join(json.dumps(r, ensure_ascii=False) + "\n" for r in rijen)


def met_leerbank(pad_in, pad_uit):
    """Echte opdrachten uit de Leerbank (B302, `tools/leerbank/export.py` → dataset.jsonl) bij de trainingsvoorbeelden
    voegen (B326). Alleen na de lekcontrole (dezelfde als voor de eigen voorbeelden, plus een productcontrole op de vrije tekst), en nooit in de repository: het zijn
    gegevens van gebruikers (met hun toestemming), die horen niet in git. Geeft het aantal toegevoegde voorbeelden."""
    # Vergelijken zonder hoofdletters: op macOS en Windows is "Repo" dezelfde map als "repo".
    repo = str(REPO.resolve()).casefold()
    uit = Path(pad_uit).resolve()
    if any(str(p).casefold() == repo for p in (uit, *uit.parents)):
        sys.exit(f"{uit} ligt in de repository; schrijf echte opdrachten naar een map erbuiten (ze horen niet in git)")
    rijen = [json.loads(regel) for regel in Path(pad_in).read_text(encoding="utf-8").splitlines() if regel.strip()]
    for r in rijen:
        rollen = [m.get("role") for m in r.get("messages", [])]
        if r.get("soort") != "leerbank" or rollen != ["system", "user", "assistant"]:
            sys.exit(f"{pad_in}: geen Leerbank-export (verwacht soort 'leerbank' met systeem, gebruiker en assistent)")
    fouten = controleer_lek({"leerbank": rijen})
    if fouten:
        print("\n".join(fouten[:20]), file=sys.stderr)
        sys.exit(f"{len(fouten)} probleem/problemen: echte opdrachten overlappen met de meting; er is niets geschreven")
    uit.write_text(tekst(maak()["train"] + rijen), encoding="utf-8")
    print(f"{uit}: {len(rijen)} echte opdrachten toegevoegd aan de trainingsvoorbeelden")
    return len(rijen)


def main():
    if "--met-leerbank" in sys.argv:
        i = sys.argv.index("--met-leerbank")
        if len(sys.argv) < i + 3:
            sys.exit("gebruik: maak_trainingsdata.py --met-leerbank dataset.jsonl uitvoer.jsonl (uitvoer buiten de repository)")
        met_leerbank(sys.argv[i + 1], sys.argv[i + 2])
        return
    sets = maak()
    fouten = controleer_lek(sets)
    if fouten:
        print("\n".join(fouten[:20]), file=sys.stderr)
        sys.exit(f"{len(fouten)} probleem/problemen: de trainingsvoorbeelden overlappen met de meting of kloppen niet")
    data = HIER / "data"
    if "--controleer" in sys.argv:
        for deel, rijen in sets.items():
            pad = data / f"{deel}.jsonl"
            if not pad.exists() or pad.read_text(encoding="utf-8") != tekst(rijen):
                sys.exit(f"{pad} is niet gelijk aan wat het script maakt: draai python3 tools/dunky/maak_trainingsdata.py")
        print("OK: de bestanden kloppen met het script en overlappen niet met de meting")
        return
    data.mkdir(exist_ok=True)
    for deel, rijen in sets.items():
        (data / f"{deel}.jsonl").write_text(tekst(rijen), encoding="utf-8")
        per = {}
        for r in rijen:
            per[r["soort"]] = per.get(r["soort"], 0) + 1
        print(f"{deel}: {len(rijen)} voorbeelden {dict(sorted(per.items()))}")


if __name__ == "__main__":
    main()
