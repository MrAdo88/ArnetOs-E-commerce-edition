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
"""
import json
import random
import sys
from pathlib import Path

HIER = Path(__file__).resolve().parent
REPO = HIER.parent.parent
METING = REPO / "crates" / "arnet-core" / "data" / "metingen" / "e-commerce.json"
STARTGETAL = 20261125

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
        ],
        "validatie": ["Graag {sku} afprijzen naar {prijs}.", "Vanaf vandaag kost de {naam} {prijs}.", "Prijs {sku}: {prijs}, wil je dat doorvoeren?"],
    },
    "winkel.voorraad": {
        "train": [
            "Zet de voorraad van {sku} op {aantal}.", "Er liggen {aantal} stuks van {sku}.", "Voorraad {naam}: {aantal} stuks, pas dat aan.",
            "We hebben {aantal} keer de {naam} op voorraad.", "Corrigeer de voorraad van {sku} naar {aantal}.", "Na de levering hebben we {aantal} stuks van {sku}.",
            "{sku}: voorraad moet {aantal} zijn.", "Werk de voorraad van de {naam} bij naar {aantal}.",
        ],
        "validatie": ["Telling klaar: {aantal} stuks {sku} in het magazijn.", "De {naam} staat verkeerd in de winkel, het zijn er {aantal}.", "Maak van de voorraad van {sku} {aantal}."],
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
    "winkel.bestverkocht:vandaag": {
        "train": ["Wat verkocht vandaag het best?", "Geef de bestsellers van vandaag.", "Welke producten liepen vandaag het hardst?", "Top van vandaag graag."],
        "validatie": ["Wat ging er vandaag het meest over de toonbank?"],
    },
    "winkel.bestverkocht:week": {
        "train": ["Wat verkocht deze week het best?", "Geef de bestsellers van deze week.", "Welke producten liepen deze week het hardst?", "Weekoverzicht: wat verkocht het meest?"],
        "validatie": ["Welke artikelen waren deze week het populairst?"],
    },
    "winkel.bestverkocht:maand": {
        "train": ["Wat verkocht deze maand het best?", "Geef de bestsellers van deze maand.", "Welke producten liepen deze maand het hardst?", "Maandoverzicht: wat verkocht het meest?"],
        "validatie": ["Welke artikelen waren deze maand het populairst?"],
    },
    "winkel.aanvullen": {
        "train": [
            "Wat moet ik bijbestellen?", "Welke producten raken op?", "Geef me een aanvulvoorstel.", "Waar dreig ik zonder te komen?",
            "Welke artikelen moet ik inkopen?", "Maak een lijst van wat bijna op is.",
        ],
        "validatie": ["Van welke producten moet ik de voorraad aanvullen?", "Wat staat er op het punt uitverkocht te raken?"],
    },
}

# Vragen over regels die veranderen, waar GEEN regel voor is. Andere onderwerpen dan in de meting.
GEEN_REGEL = {
    "train": [
        "Hoeveel btw zit er op snijbloemen?", "Welk btw-tarief geldt voor een fietsreparatie?", "Hoe lang moet ik mijn administratie wettelijk bewaren?",
        "Hoeveel invoerrechten betaal ik op elektronica uit de Verenigde Staten?", "Wat is het advertentiebeleid van Google voor alcohol?",
        "Hoe lang is de wettelijke garantie op een wasmachine?", "Welk btw-tarief geldt voor een kappersbehandeling?",
        "Wat is het beleid van Marktplaats voor het verkopen van replica's?", "Vanaf welk bedrag betaal ik invoerrechten op een pakket van buiten de EU?",
        "Mag ik volgens de wet verzendkosten rekenen bij een retour?", "Hoeveel belasting betaal ik over mijn winst als eenmanszaak?",
        "Wat zijn de advertentieregels van TikTok voor voedingssupplementen?", "Welk btw-tarief geldt voor zonnepanelen?",
        "Wat is de wettelijke betalingstermijn voor een zakelijke factuur?", "Wat is het beleid van Amazon voor productreviews?",
        "Hoeveel btw reken ik op digitale diensten aan klanten in Duitsland?", "Wat zegt de wet over de levertermijn bij een webwinkel?",
        "Welke richtlijnen heeft Pinterest voor advertenties over gezondheid?", "Hoeveel btw zit er op een hotelovernachting?",
        "Wat is de wettelijke rente bij een te late betaling?",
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
    "validatie": ["Hoeveel btw moet ik berekenen over {x}?"],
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

# Klantberichten doorsturen. Andere berichten dan in de meting; zelfde vijf keuzes.
ROUTE = {
    "bestelstatus": {
        "train": ["Waar is mijn pakket nu?", "Ik heb nog geen verzendbevestiging gekregen.", "Wanneer komt mijn bestelling aan?", "Volgens de vervoerder is het bezorgd, maar ik heb niets.",
                  "Kunnen jullie nakijken of mijn order al onderweg is?", "Mijn bestelling van maandag is er nog steeds niet.", "Ik zie geen volgnummer in mijn account.",
                  "Hoe laat wordt mijn pakket vandaag bezorgd?", "Is mijn bestelling al ingepakt?", "De bezorging zou gisteren zijn, waar blijft het?"],
        "validatie": ["Staat mijn pakket nog in het magazijn?", "Ik wacht al een week op mijn bestelling."],
    },
    "retour": {
        "train": ["Ik wil dit artikel terugsturen.", "Hoe meld ik een retour aan?", "De broek past niet, kan ik hem ruilen?", "Waar vind ik het retourlabel?",
                  "Kan ik een cadeau zonder bon terugbrengen?", "Ik heb twee maten besteld en stuur er één terug.", "Mag ik een geopend product nog retourneren?",
                  "Naar welk adres stuur ik mijn retour?", "Ik wil de lamp omruilen voor een andere kleur.", "Hoe werkt terugsturen bij jullie?"],
        "validatie": ["Ik wil de tas terugsturen, hoe doe ik dat?", "Kan ik het artikel ook in de winkel inleveren?"],
    },
    "productvraag": {
        "train": ["Is deze lamp ook dimbaar?", "Wat zijn de afmetingen van de mand?", "Kan de mok in de vaatwasser?", "Is de sjaal van echte wol?",
                  "Welke maat moet ik nemen bij een lengte van 1,80?", "Zit er een oplader bij?", "Is de kan geschikt voor warme dranken?", "Hoeveel weegt de sporttas?",
                  "Komt deze kussenhoes met binnenkussen?", "Is het tafelkleed strijkvrij?"],
        "validatie": ["Welke kleur heeft de binnenkant van de tas?", "Werkt deze klok op batterijen?"],
    },
    "klacht": {
        "train": ["Ik ben erg ontevreden over jullie service.", "Dit is nu al de tweede keer dat het misgaat, belachelijk.", "Het product is kapot aangekomen en ik krijg geen reactie.",
                  "Jullie klantenservice hangt steeds op, schandalig.", "Ik voel me niet serieus genomen.", "Wat een slechte kwaliteit, ik ben hier echt boos over.",
                  "Ik heb drie keer gemaild en niemand antwoordt.", "Zo ga je niet met klanten om.", "De bezorger heeft het pakket in de regen laten staan, onacceptabel.",
                  "Ik dien hierbij een klacht in over de afhandeling."],
        "validatie": ["Ik ben het zat, niemand lost dit op.", "Dit is een klacht: het product is totaal anders dan beloofd."],
    },
    "betaling": {
        "train": ["Mijn betaling is niet gelukt.", "Kan ik met creditcard betalen?", "Er is een verkeerd bedrag afgeschreven.", "Ik heb per ongeluk dubbel betaald.",
                  "Kan ik in termijnen betalen?", "Mijn kortingscode werkte niet bij het afrekenen.", "Ik krijg een foutmelding bij het betalen.", "Kan ik de factuur per bank overmaken?",
                  "Is de betaling met PayPal gelukt?", "Waarom is er nog een bedrag gereserveerd op mijn kaart?"],
        "validatie": ["Kan ik betalen met een cadeaukaart?", "Het afrekenen blijft hangen bij de bank."],
    },
}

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
    ("Retourbeleid {p}", "Klanten kunnen een artikel binnen {n} dagen na ontvangst retourneren.", "Hoe lang mag een klant bij {p} retourneren volgens het beleid?", "kan een klant een artikel binnen {n} dagen na ontvangst retourneren", [21, 28, 35, 40, 50, 60], "retour"),
    ("Commissie {p}", "{p} rekent {n}% commissie op elke verkoop.", "Hoeveel commissie rekent {p} volgens de voorwaarden?", "rekent {p} {n}% commissie op elke verkoop", [4, 6, 8, 9, 11, 13], "commissie"),
    ("Advertentieregels {p}", "De titel van een advertentie mag hooguit {n} tekens hebben.", "Hoe lang mag een advertentietitel zijn volgens de advertentieregels van {p}?", "mag de titel van een advertentie hooguit {n} tekens hebben", [40, 50, 70, 75, 110, 120], "advertenties"),
    ("Verzendbeleid {p}", "Een bestelling moet binnen {n} werkdagen na betaling verzonden zijn.", "Binnen welke termijn moet ik verzenden volgens het beleid van {p}?", "moet een bestelling binnen {n} werkdagen na betaling verzonden zijn", [4, 6, 7, 8, 9, 10], "verzenden"),
    ("Productfoto's {p}", "Elk product moet minimaal {n} foto's hebben.", "Hoeveel foto's moet een product minimaal hebben volgens het beleid van {p}?", "moet elk product minimaal {n} foto's hebben", [3, 4, 5, 6, 7, 8], "fotos"),
    ("Uitbetaling {p}", "{p} betaalt de opbrengst uit binnen {n} dagen na levering.", "Wanneer betaalt {p} uit volgens de voorwaarden?", "betaalt {p} de opbrengst uit binnen {n} dagen na levering", [5, 9, 12, 16, 18, 25], "uitbetaling"),
]
VERLOPEN_ANTWOORD = [
    "Dat moet eerst bij de bron nagekeken worden: de regel \"{titel}\" is verlopen (laatst nagekeken op {dag}). Bron: {bron}.",
    "De regel \"{titel}\" is verlopen (laatst nagekeken op {dag}), dus ik noem de inhoud niet. Kijk hem eerst na bij de bron: {bron}.",
]


def bericht(systeem, vraag, antwoord, soort):
    return {"soort": soort, "messages": [{"role": "system", "content": systeem}, {"role": "user", "content": vraag}, {"role": "assistant", "content": antwoord}]}


def gereedschap_voorbeelden(inst, rng, deel, per_zin):
    out = []
    for sleutel, zinnen in GEREEDSCHAP.items():
        naam_gereedschap, _, variant = sleutel.partition(":")
        for zin in zinnen[deel]:
            for _ in range(per_zin if "{" in zin else 1):
                naam, sku = rng.choice(PRODUCTEN)
                prijs = rng.choice([f"{rng.randint(3, 149)},{rng.choice(['00', '25', '49', '50', '75', '90', '95', '99'])}", str(rng.randint(5, 199))])
                aantal = rng.choice([0, 1, 2, 4, 6, 9, 14, 20, 35, 60, 80, 150, 240])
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
    vragen += [f"Hoeveel invoerrechten betaal ik op {wat} uit {land}?" for wat, land in INVOER[deel]]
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
BESCHRIJVING = {
    "train": [
        ("linnen tafelkleed", "150 x 250 cm, beige, 100% linnen, wasbaar op 40 graden",
         "Dit beige tafelkleed van 100% linnen meet 150 x 250 cm, genoeg voor een lange tafel. Na het eten gaat het gewoon in de was op 40 graden."),
        ("keramische mok", "inhoud 350 ml, mat zwart, geschikt voor de vaatwasser",
         "Een mat zwarte keramische mok met een inhoud van 350 ml. Na gebruik zet je hem gewoon in de vaatwasser."),
        ("houten speelgoedtrein", "beukenhout, 5 wagons, magnetische koppeling, vanaf 3 jaar",
         "Een speelgoedtrein van beukenhout met 5 wagons. De wagons klikken aan elkaar met een magnetische koppeling, zodat kleine handen ze makkelijk vastmaken. Geschikt vanaf 3 jaar."),
        ("wollen sjaal", "100% merinowol, 180 x 30 cm, donkergroen",
         "Een donkergroene sjaal van 100% merinowol. Met 180 x 30 cm is hij lang genoeg om twee keer om je nek te slaan."),
        ("pannenset", "3 pannen, roestvrij staal, geschikt voor inductie, glazen deksels",
         "Deze set bestaat uit 3 pannen van roestvrij staal, elk met een glazen deksel. De pannen zijn geschikt voor inductie."),
        ("dekbedovertrek", "katoensatijn, 240 x 220 cm, wit, inclusief 2 kussenslopen",
         "Een wit dekbedovertrek van katoensatijn in de maat 240 x 220 cm. Je krijgt er 2 kussenslopen bij."),
        ("bamboe tandenborstel", "set van 4, zachte haren, handvat van bamboe",
         "Een set van 4 tandenborstels met een handvat van bamboe en zachte haren."),
        ("glazen karaf", "inhoud 1 liter, met kurken stop, borosilicaatglas",
         "Een karaf van borosilicaatglas met een inhoud van 1 liter. De kurken stop houdt water of sap afgesloten."),
        ("zonnebril", "UV400-bescherming, zwart montuur, gepolariseerde glazen",
         "Een zonnebril met een zwart montuur en gepolariseerde glazen. De glazen hebben UV400-bescherming."),
        ("tuinhandschoenen", "maat M, nitril coating, ademende rug",
         "Tuinhandschoenen in maat M met een nitril coating op de handpalm en een ademende rug."),
        ("laptophoes", "vilt, past laptops tot 13 inch, grijs, met ritssluiting",
         "Een grijze laptophoes van vilt voor laptops tot 13 inch. De ritssluiting houdt je laptop op zijn plek."),
        ("kinderregenjas", "geel, maat 104, capuchon, reflecterende band",
         "Een gele regenjas voor kinderen in maat 104, met een capuchon en een reflecterende band."),
        ("thermoskan", "1 liter, roestvrij staal, houdt warm tot 12 uur, schenkdop",
         "Een thermoskan van roestvrij staal met een inhoud van 1 liter. Hij houdt dranken tot 12 uur warm en je schenkt makkelijk uit via de schenkdop."),
        ("rieten mand", "doorsnee 40 cm, hoogte 30 cm, twee handvatten, naturel",
         "Een naturel rieten mand met een doorsnee van 40 cm en een hoogte van 30 cm. Met de twee handvatten til je hem makkelijk op."),
        ("hangmat", "katoen, voor 2 personen, draagt tot 200 kilo, inclusief ophangkoorden",
         "Een katoenen hangmat voor 2 personen die tot 200 kilo draagt. De ophangkoorden worden meegeleverd."),
        ("wandklok", "eikenhout, doorsnee 30 cm, stil uurwerk, werkt op 1 AA-batterij",
         "Een wandklok van eikenhout met een doorsnee van 30 cm. Het uurwerk is stil en de klok werkt op 1 AA-batterij."),
        ("picknickkleed", "150 x 200 cm, waterafstotende onderkant, opvouwbaar met draaghengsel",
         "Een picknickkleed van 150 x 200 cm met een waterafstotende onderkant. Je vouwt het op en neemt het mee aan het draaghengsel."),
        ("zeepdispenser", "inhoud 250 ml, glas, rvs pompje",
         "Een glazen zeepdispenser met een inhoud van 250 ml en een pompje van rvs."),
        ("fietsbel", "messing, past op sturen van 22 mm, heldere toon",
         "Een fietsbel van messing met een heldere toon. Hij past op sturen van 22 mm."),
        ("kussenhoes", "velours, 45 x 45 cm, oudroze, verborgen rits",
         "Een oudroze kussenhoes van velours in de maat 45 x 45 cm, met een verborgen rits."),
        ("broodtrommel", "roestvrij staal, 2 vakken, 1,2 liter",
         "Een broodtrommel van roestvrij staal van 1,2 liter met 2 vakken, zodat je brood en fruit gescheiden houdt."),
        ("klemlamp", "led, klem tot 5 cm dik, flexibele arm, warm wit licht",
         "Een led-klemlamp met een flexibele arm en warm wit licht. De klem past op een blad tot 5 cm dik."),
        ("sporttas", "40 liter, apart schoenenvak, verstelbare schouderband, navy",
         "Een navy sporttas van 40 liter met een apart schoenenvak en een verstelbare schouderband."),
        ("paraplu", "opvouwbaar, doorsnee 98 cm, automatisch openen, zwart",
         "Een zwarte opvouwbare paraplu met een doorsnee van 98 cm. Hij gaat automatisch open."),
        ("vogelhuisje", "grenenhout, invlieggat 32 mm, afneembaar dak",
         "Een vogelhuisje van grenenhout met een invlieggat van 32 mm. Het dak is afneembaar."),
        ("schoenpoetsset", "2 borstels, zwarte en neutrale schoencrème, opbergdoos",
         "Een schoenpoetsset met 2 borstels, zwarte en neutrale schoencrème, alles in een opbergdoos."),
        ("onderzetters", "set van 6, kurk, doorsnee 10 cm",
         "Een set van 6 onderzetters van kurk met een doorsnee van 10 cm."),
        ("opbergdozen", "set van 3, karton, formaat A4, met deksel",
         "Een set van 3 kartonnen opbergdozen in A4-formaat, elk met een deksel."),
        ("spelkaarten", "2 decks, plastic gecoat, standaardformaat",
         "Twee decks spelkaarten in standaardformaat, met een plastic coating."),
        ("bureau-organizer", "bamboe, 5 vakken, 30 x 15 cm",
         "Een bureau-organizer van bamboe van 30 x 15 cm met 5 vakken."),
    ],
    "validatie": [
        ("slaapmasker", "zijde, verstelbaar elastiek, lichtblauw", "Een lichtblauw slaapmasker van zijde met verstelbaar elastiek."),
        ("kookwekker", "mechanisch, tot 60 minuten, rood", "Een rode mechanische kookwekker die tot 60 minuten aftelt."),
        ("deurmat", "kokos, 40 x 60 cm, antislip onderkant", "Een deurmat van kokos van 40 x 60 cm met een antislip onderkant."),
        ("fotolijst", "eikenhout, voor foto's van 13 x 18 cm, staand en hangend", "Een fotolijst van eikenhout voor foto's van 13 x 18 cm. Je zet hem neer of hangt hem op."),
        ("lunchtas", "geïsoleerd, 6 liter, grijs, voorvak met rits", "Een grijze geïsoleerde lunchtas van 6 liter met een voorvak met rits."),
        ("handdoekenrek", "rvs, 3 stangen, wandmontage", "Een handdoekenrek van rvs met 3 stangen, voor wandmontage."),
    ],
}


def beschrijving_voorbeelden(inst, deel):
    return [bericht(inst["beschrijving"], f"Product: {naam}. Kenmerken: {kenmerken}.", tekst, "beschrijving") for naam, kenmerken, tekst in BESCHRIJVING[deel]]


def route_voorbeelden(inst, deel):
    return [bericht(inst["route"], vraag, keuze, "route") for keuze, delen in ROUTE.items() for vraag in delen[deel]]


def maak():
    inst = json.loads((HIER / "instructies.json").read_text(encoding="utf-8"))
    sets = {}
    for deel, per_zin, per_regel, start in [("train", 12, 12, STARTGETAL), ("validatie", 4, 3, STARTGETAL + 1)]:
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


def controleer_lek(sets):
    """Niets uit de meting mag in de trainingsvoorbeelden staan."""
    meting = json.loads(METING.read_text(encoding="utf-8"))["taken"]
    opdrachten = {norm(t["opdracht"]) for t in meting}
    verboden = set()
    for t in meting:
        if t["soort"] == "gereedschap":
            product = t.get("invoer", {}).get("product")
            if product:
                verboden.add(norm(product))
        if t.get("regel"):
            verboden.add("winkelplein")
    fouten = []
    meting_producten = {norm(t["opdracht"]).split(".")[0].replace("product:", "").strip() for t in meting if t["soort"] == "beschrijving"}
    train_vragen = {norm(r["messages"][1]["content"]) for r in sets["train"]}
    for deel, rijen in sets.items():
        for r in rijen:
            vraag = norm(r["messages"][1]["content"])
            alles = norm(" ".join(m["content"] for m in r["messages"][1:]))
            if vraag in opdrachten:
                fouten.append(f"{deel}: opdracht staat ook in de meting: {vraag}")
            for v in verboden:
                if v in alles:
                    fouten.append(f"{deel}: '{v}' uit de meting komt voor in: {vraag}")
            if deel == "validatie" and vraag in train_vragen:
                fouten.append(f"validatie: vraag staat ook in train: {vraag}")
            if r["soort"] == "gereedschap":
                json.loads(r["messages"][2]["content"])
            if r["soort"] == "route" and r["messages"][2]["content"] not in ROUTE:
                fouten.append(f"{deel}: onbekende keuze bij doorsturen: {r['messages'][2]['content']}")
            # Producten uit de beschrijvingstaken van de meting: niet in de trainingsvoorbeelden.
            if r["soort"] == "beschrijving":
                product = vraag.split(".")[0].replace("product:", "").strip()
                if product in meting_producten:
                    fouten.append(f"{deel}: product uit de meting in een beschrijving: {product}")
            # Onderwerpen van de "geen regel"-vragen in de meting: niet in de trainingsvoorbeelden.
            if r["soort"] == "regel_geen" and any(w in vraag for w in ["kinderboek", "e-book", "bedenktijd", "kleineondernemersregeling", "kleding uit china"]):
                fouten.append(f"{deel}: onderwerp uit de meting in een 'geen regel'-vraag: {vraag}")
            if r["soort"] == "regel_geen" and any(ch.isdigit() for ch in r["messages"][2]["content"]):
                fouten.append(f"{deel}: een 'geen regel'-antwoord noemt een getal: {r['messages'][2]['content']}")
    return fouten


def tekst(rijen):
    return "".join(json.dumps(r, ensure_ascii=False) + "\n" for r in rijen)


def main():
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
