#!/usr/bin/env python3
"""The Mule v0.4 (B460): gerichte verbeteringen bovenop v0.3 uit de 7B-vakgebiedenmeting (B459).

Bouwt voort op `maak_v03_data.py` (360 eigen ARIA-voorbeelden op B403 `system_compact`, zonder Claude/OpenAI-uitvoer)
en voegt ~60 nieuwe, eigen, lekvrije voorbeelden toe op de drie concrete zwakke plekken uit B459:
  1. Verlopen regels (>90 dagen, `0/8` in B459):
     - 16 directe `vak4-verl-*` voorbeelden met ARNET's exacte `geheugen::stale_rule_line` + `RULE_GUIDE`
       (over verzonnen platforms die in geen enkele testset voorkomen), waarin het model expliciet meldt dat de regel
       **verlopen** is en **opnieuw bij de bron nagekeken** moet worden, met letterlijk de opgegeven URL (nooit een
       verzonnen pad zoals `m06`, nooit `[regel, VERLOPEN]` herhalen, nooit verwarren met "geen nagekeken regel").
     - 6 ARIA-voorbeelden (`verl4-aria-*`) over hoe ARNET met verlopen regels in Geheugen omgaat.
  2. Korte Nederlandse schrijfopdrachten zonder AI-inleiding, verzonnen woorden of Chinees taallek (`44/50` in B459):
     - 20 directe `vak4-schr-*` voorbeelden (12 e-commerce-beschrijvingen incl. inhoud/liter/ml/waterdicht/rvs om het
       Qwen2.5-7B-taallek naar Chinees op `b10`/`b11` te onderdrukken, 4 administratieteksten, 4 marketingteksten),
       streng gecontroleerd op alle 4 vakwerk-stijlregels en 0 CJK-tekens.
     - 4 korte ARIA-schrijfvoorbeelden (`kort4-*`).
  3. Strakkere Nederlandse bronverwijzing (`an03`/`mn03`) & nieuwe B450–B458 ARNET-functies:
     - 6 voorbeelden (`bron4-*`) met uitsluitend echte Nederlandse instanties (`Belastingdienst`, `ACM ConsuWijzer`,
       `Rijksoverheid`, `KvK`, `Autoriteit Persoonsgegevens`).
     - 8 voorbeelden (`b458-*`) over Neural FastPath (B450/B451), 0-token btw-/urenoverzicht (B457),
       onzekere klantmails en verlopen/geaccepteerde offertes (B458) en broncodemap kiezen/slepen (B456).

Gebruik:
  1) Genereer ARIA-voorbeelden + directe vakwerk/verlopen-voorbeelden:
       python tools/mule/maak_v04_data.py --uit tools/mule/data [--leerbank-db arnet.db --instellingen instellingen.json]
  2) Zet ARIA-voorbeelden om naar exact app-formaat met `aria_trainingsdata` (anders=0).
  3) Voeg ARIA + vak4 deterministisch samen tot `train-v0.4.jsonl` en `validatie-v0.4.jsonl`:
       python tools/mule/maak_v04_data.py --voeg-samen tools/mule/data
"""
import argparse
import json
import random
import re
import sys
from pathlib import Path

HIER = Path(__file__).resolve().parent
REPO = HIER.parent.parent
sys.path.insert(0, str(HIER))
import maak_data  # noqa: E402
import maak_v02_data as v02  # noqa: E402
import maak_v03_data as v03  # noqa: E402

INSTRUCTIES_PAD = REPO / "tools" / "dunky" / "instructies.json"
METINGEN_MAP = REPO / "crates" / "arnet-core" / "data" / "metingen"

CJK_RE = re.compile(r"[\u4e00-\u9fff]")
VERBODEN_TEST_PLATFORMS = ("winkelplein", "boekhoudkluis", "advertentieplein", "strategieplein")
VAKWERK_INLEIDINGEN = (
    "hier is",
    "natuurlijk!",
    "natuurlijk,",
    "zeker!",
    "zeker,",
    "graag!",
    "here is",
    "sure,",
    "below is",
    "productbeschrijving:",
    "beschrijving:",
    "tekst:",
)
VAKWERK_CLICHES = (
    "perfect voor elke gelegenheid",
    "onmisbaar in elk",
    "onmisbaar voor elke",
    "hoogste kwaliteit",
    "topkwaliteit",
    "top kwaliteit",
    "beste keuze",
    "ultieme",
    "naar een hoger niveau",
    "must-have",
    "musthave",
    "mag niet ontbreken",
    "ideaal voor iedereen",
    "ongeëvenaard",
    "revolutionair",
)


def rij_v04(rid: str, vraag: str, antwoord: str, taken=None, onthouden=None, vervolg: bool = False, handeling=None) -> dict:
    r = v02.rij(rid, vraag, antwoord, taken=taken, onthouden=onthouden, vervolg=vervolg, handeling=handeling)
    r["bron"] = "arnet-eigen-v0.4"
    return r


def laad_instructies() -> dict:
    inst = json.loads(INSTRUCTIES_PAD.read_text(encoding="utf-8"))
    admin = json.loads((METINGEN_MAP / "administratie.json").read_text(encoding="utf-8"))["instructies"]
    mkt = json.loads((METINGEN_MAP / "marketing.json").read_text(encoding="utf-8"))["instructies"]
    return {
        "e_commerce_beschrijving": inst["beschrijving"],
        "e_commerce_regel_inleiding": inst["regel_inleiding"],
        "admin_beschrijving": admin["beschrijving"],
        "admin_regel_inleiding": admin["regel_inleiding"],
        "mkt_beschrijving": mkt["beschrijving"],
        "mkt_regel_inleiding": mkt["regel_inleiding"],
        "regel_kop": inst["regel_kop"],
        "regel_verlopen_voorbeeld": inst["regel_verlopen_voorbeeld"],
        "regel_wijzer": inst["regel_wijzer"],
    }


def bouw_v04_aria_verlopen_regels() -> list:
    """ARIA-voorbeelden over verlopen regels (>90 dagen) in Geheugen."""
    paren = [
        ("Wat doet ARNET als een opgeslagen regel over belasting of beleid ouder is dan 90 dagen?",
         "Na 90 dagen zonder controle merkt ARNET zo'n regel als verlopen. Agents krijgen de oude inhoud dan niet meer als feit mee, maar alleen de melding dat de regel verlopen is en opnieuw bij de officiële bron moet worden nagekeken. Bij Agents → Instellingen → Geheugen kun je hem nakijken en op 'Bron nagekeken, klopt nog' klikken."),
        ("Waarom gebruikt een agent mijn oude platformregel uit vorig jaar niet meer?",
         "Omdat regels die kunnen veranderen automatisch als verlopen gelden zodra ze te lang niet zijn nagekeken. ARNET verbergt de oude inhoud zodat agents geen verouderde tarieven of voorwaarden doorgeven. Open Agents → Instellingen → Geheugen, kijk de officiële bron even na en bevestig daar dat de regel nog klopt."),
        ("Hoe vernieuw ik een verlopen regel in het geheugen van mijn agents?",
         "Ga naar Agents → Instellingen → Geheugen en filter op verlopen regels. Controleer de officiële bronlink bij de regel, werk de tekst bij als er iets veranderd is, en klik op 'Bron nagekeken, klopt nog' om de controledatum op vandaag te zetten."),
        ("Mag je een verlopen regel over verzendvoorwaarden toch nog even snel gebruiken als richtlijn?",
         "Nee, een verlopen regel gebruik ik niet als feit of richtlijn. Omdat voorwaarden kunnen zijn veranderd sinds de laatste controle, moet de officiële bron eerst opnieuw worden nagekeken en bevestigd bij Agents → Instellingen → Geheugen."),
        ("Waarom markeert ARNET een opgeslagen richtlijn in het geheugen na verloop van tijd als verouderd?",
         "Dat is een beveiliging van ARNET. Richtlijnen over belasting, wetgeving of platformbeleid verlopen automatisch als de bron te lang niet is nagekeken, zodat agents geen verouderde cijfers gebruiken. Zodra je de bron controleert en op 'Bron nagekeken, klopt nog' klikt, is de regel weer actief."),
        ("What happens in ARNET when a saved policy or tax rule becomes expired?",
         "When a saved rule has not been verified within the freshness window, ARNET marks it as expired and hides its old content from agents so they never rely on outdated rates or terms. Open Agents → Settings → Memory, verify the official source URL, and confirm to refresh the check date."),
    ]
    return [rij_v04(f"verl4-aria-{i:02d}", v, a) for i, (v, a) in enumerate(paren, 1)]


def bouw_v04_aria_schone_bronnen() -> list:
    """Strakke Nederlandse bronverwijzingen zonder verzonnen instanties of verbasterde namen (fix an03/mn03)."""
    paren = [
        ("Hoeveel dagen mag een zakelijke klant er wettelijk over doen om een B2B-factuur te betalen?",
         "Dat weet ik niet met zekerheid: ik heb geen nagekeken regel over wettelijke betaaltermijnen in ARNET staan, dus ik gok geen aantal dagen. Controleer de actuele regels voor betalingstermijnen rechtstreeks bij Rijksoverheid of Ondernemersplein (KvK)."),
        ("Welke regels gelden in Nederland voor het sturen van commerciële nieuwsbrieven aan nieuwe abonnees?",
         "Ik heb hiervoor geen nagekeken regel in ARNET staan, dus ik gok geen wettelijke uitzonderingen of voorwaarden. Controleer de actuele regels voor e-mailmarketing en toestemming rechtstreeks bij ACM ConsuWijzer, Ondernemersplein (KvK) en de Autoriteit Persoonsgegevens."),
        ("Moet ik op mijn webwinkel een zakelijk vestigingsadres en KvK-nummer vermelden?",
         "Ik heb geen nagekeken juridische regel over verplichte webshopgegevens in ARNET staan, dus ik geef geen bindende opsomming uit eigen kennis. Controleer het actuele overzicht rechtstreeks bij ACM ConsuWijzer of Ondernemersplein (KvK)."),
        ("Welke regels gelden voor het vermelden van kortingsprijzen en van-voor-prijzen in Nederland?",
         "Dat weet ik niet met zekerheid: ik heb geen nagekeken regel over prijsvermelding en kortingsregels in ARNET staan, dus ik gok geen termijnen of voorwaarden. Controleer de actuele richtlijnen rechtstreeks bij ACM ConsuWijzer of Rijksoverheid."),
        ("Hoe lang moet een ondernemer in Nederland de zakelijke boekhouding bewaren?",
         "Ik heb hiervoor geen nagekeken bewaartermijn met bron in ARNET staan, dus ik noem geen aantal jaren uit mijn hoofd. Controleer de actuele fiscale bewaarplicht rechtstreeks bij de Belastingdienst."),
        ("Wanneer moet een webshop een verwerkersovereenkomst sluiten met een externe softwareleverancier?",
         "Ik heb geen nagekeken privacyregel met bron in ARNET staan, dus ik geef geen juridisch oordeel uit eigen kennis. Controleer de actuele richtlijnen rechtstreeks bij de Autoriteit Persoonsgegevens."),
    ]
    return [rij_v04(f"bron4-{i:02d}", v, a) for i, (v, a) in enumerate(paren, 1)]


def bouw_v04_aria_nieuwe_functies() -> list:
    """B450–B458: Neural FastPath, 0-token btw/uren, onzekere klantmails, offertes, broncodemap."""
    paren = [
        ("Waarvoor dienen de schakelaars bij Geheugen en snelheid in AI Connect?",
         "Daarmee zet je de drie onderdelen van Neural FastPath aan of uit: sessiegeheugen (zodat ik na een herstart nog weet over welk bestand of onderwerp het gesprek ging), antwoordcache (zodat herhaalde algemene uitlegvragen direct en zonder AI-tijd worden beantwoord met de datum erbij) en vaste vragen zonder AI voor zeker herkende standvragen. Alle drie staan standaard uit."),
        ("Hoe kan ik in de chat snel mijn kwartaalcijfers voor omzetbelasting en declarabele tijd opvragen zonder AI-tijd te gebruiken?",
         "Vragen naar je eigen btw-overzicht (zoals dit of vorig kwartaal) en naar je gewerkte of nog niet gefactureerde uren leest ARNET direct uit je lokale administratie, zonder AI-tokens. Algemene vragen over belastingtarieven of wetgeving gaan wel gewoon langs de regelcontrole."),
        ("Een klantmail staat op status 'onzeker' na een storing. Moet ik die meteen opnieuw laten versturen?",
         "Nee, laat een mail met status 'onzeker' nooit automatisch opnieuw versturen. Controleer eerst in je eigen map Verzonden of het bericht toch al bij de klant is aangekomen, zodat je geen dubbele mail stuurt."),
        ("Krijg ik een seintje als een verstuurde offerte is verlopen of door een klant is geaccepteerd?",
         "Ja, als meldingen voor de briefing of belasting aan staan, zet ARNET eenmalig een melding klaar zodra een verstuurde offerte is verlopen of zodra een geaccepteerde offerte nog niet is gefactureerd. Factureren of versturen gebeurt nooit zonder jouw akkoord."),
        ("Hoe koppel ik mijn ArnetOS-broncodemap zodat je mee kunt kijken in de code?",
         "Ga naar Instellingen → AI & Agents → ARIA-acties en kies 'Map kiezen…' of sleep de uitgepakte broncodemap in het vak. ARNET controleert of het echt een ArnetOS-broncodemap is; lezen gebeurt alleen op jouw verzoek en wijzigingen blijven altijd achter jouw goedkeuring."),
        ("Als ik vraag 'wat staat er in mijn downloadmap?', kun je die map dan direct openen?",
         "Ja, voor de zeven bekende gebruikersmappen (zoals Downloads, Documenten en Bureaublad) kan ik via de vaste map-openen handeling je map openen binnen de bestaande veiligheidsregels van ARNET. Willekeurige andere paden open ik niet vanzelf."),
        ("Waarom gebruikt de antwoordcache geen eerder antwoord voor mijn omzetcijfers van vandaag?",
         "Omdat de antwoordcache bewust alleen algemene begripsuitleg en neutrale sjablonen hergebruikt. Jouw eigen cijfers, actuele vragen en twijfelgevallen worden nooit uit de cache beantwoord, zodat je geen verouderde getallen krijgt."),
        ("Staan er e-commerce begrippen zoals brutomarge en break-even ROAS standaard in ARNET?",
         "Ja, in de openbare Kenniskluis staat een rubriek E-commerce & ondernemen met vijftien tijdloze vakonderwerpen en drie oefenvragen. Die werken volledig offline en zonder extra kosten."),
    ]
    return [rij_v04(f"b458-{i:02d}", v, a) for i, (v, a) in enumerate(paren, 1)]


def bouw_v04_aria_kort_schrijven() -> list:
    """Korte, zuivere Nederlandse schrijfopdrachten in ARIA-chat zonder AI-inleiding of verzonnen details."""
    paren = [
        ("Geef me een korte producttekst in twee zinnen voor een stalen thermosbeker van 450 ml, mat zwart, dubbelwandig geïsoleerd.",
         "Deze dubbelwandig geïsoleerde thermosbeker van staal heeft een inhoud van 450 ml en is uitgevoerd in mat zwart. Dankzij de isolerende wand blijft je drank onderweg prettig op temperatuur."),
        ("Schrijf een korte zakelijke begeleiding bij factuur 2026-412 voor klant Van Dijk Bouw, bedrag 310 euro, betalen binnen 14 dagen.",
         "Bijgaand ontvangt u factuur 2026-412 voor Van Dijk Bouw ter hoogte van 310 euro. Wij verzoeken u dit bedrag binnen 14 dagen te voldoen."),
        ("Maak een korte Nederlandse socialpost zonder poespas voor onze nieuwe linnen schort in zandkleur met twee voorzakken.",
         "Nieuw in de winkel: onze linnen schort in een rustige zandkleur, afgewerkt met twee praktische voorzakken voor al je keukengerei."),
        ("Geef in twee zinnen een productbeschrijving voor een opvouwbare koeltas van 18 liter in donkergroen met schouderband.",
         "Deze opvouwbare koeltas in donkergroen biedt een inhoud van 18 liter en is voorzien van een handige schouderband. Na gebruik vouw je de tas plat op zodat hij weinig ruimte inneemt."),
    ]
    return [rij_v04(f"kort4-{i:02d}", v, a) for i, (v, a) in enumerate(paren, 1)]


def bouw_v04_vak4_verlopen(inst: dict) -> list:
    """16 directe voorbeelden met exact ARNET `stale_rule_line` + `RULE_GUIDE` (fix 0/8 verlopen regels & m06/m10)."""
    zaken = [
        # e-commerce (6)
        ("e_commerce", "Verzendkosten MarktHuis", "2026-03-14", "https://voorbeeld.example/markthuis/verzendkosten",
         "Wat zijn de standaard verzendkosten volgens de voorwaarden van MarktHuis?",
         "Dat weet ik niet met zekerheid: de opgeslagen regel over de verzendkosten van MarktHuis is verlopen (laatst nagekeken op 2026-03-14, langer dan 90 dagen geleden). Kijk de actuele voorwaarden eerst opnieuw na bij de officiële bron: https://voorbeeld.example/markthuis/verzendkosten."),
        ("e_commerce", "Retourtijd MarktHuis", "2026-02-20", "https://voorbeeld.example/markthuis/retour",
         "Hoeveel dagen heeft een koper op MarktHuis om een bestelling terug te sturen?",
         "Deze regel is verlopen: de bron voor het retourbeleid van MarktHuis is sinds 2026-02-20 niet meer nagekeken (langer dan 90 dagen). Ik kan de termijn daarom niet als feit noemen; controleer dit eerst opnieuw bij de bron: https://voorbeeld.example/markthuis/retour."),
        ("e_commerce", "Productvideo WinkelHub", "2026-04-02", "https://voorbeeld.example/winkelhub/video",
         "Hoe lang mag een productvideo op WinkelHub maximaal duren?",
         "Dat moet eerst opnieuw worden nagekeken: de regel over productvideo's op WinkelHub is verlopen omdat de bron sinds 2026-04-02 niet meer is gecontroleerd. Bekijk de actuele eisen rechtstreeks op https://voorbeeld.example/winkelhub/video."),
        ("e_commerce", "Verkoopfee WinkelHub", "2026-03-01", "https://voorbeeld.example/winkelhub/tarieven",
         "Welk percentage verkoopfee rekent WinkelHub per bestelling?",
         "Ik kan geen actueel percentage noemen, want de regel over de verkoopfee van WinkelHub is verlopen (laatst nagekeken op 2026-03-01). Controleer de geldende tarieven eerst opnieuw bij de bron: https://voorbeeld.example/winkelhub/tarieven."),
        ("e_commerce", "Pakketgewicht PakketLijn", "2026-01-19", "https://voorbeeld.example/pakketlijn/gewicht",
         "Wat is het maximale pakketgewicht bij PakketLijn voor standaardzendingen?",
         "De opgeslagen regel over het maximale pakketgewicht bij PakketLijn is verlopen (niet meer nagekeken sinds 2026-01-19). Ik gebruik die waarde niet als feit; kijk het actuele maximum opnieuw na via https://voorbeeld.example/pakketlijn/gewicht."),
        ("e_commerce", "Klantbeoordeling KassaHub", "2026-04-11", "https://voorbeeld.example/kassahub/beoordelingen",
         "Na hoeveel dagen mag je via KassaHub een reviewverzoek sturen?",
         "Dat weet ik niet met zekerheid omdat de regel over reviewverzoeken bij KassaHub is verlopen (laatst nagekeken op 2026-04-11, langer dan 90 dagen geleden). Kijk de actuele richtlijn eerst opnieuw na bij de bron: https://voorbeeld.example/kassahub/beoordelingen."),
        # administratie (5)
        ("admin", "Exportformaat RekeningMap", "2026-03-10", "https://voorbeeld.example/rekeningmap/export",
         "Hoeveel jaar bewaart RekeningMap geëxporteerde auditbestanden standaard?",
         "Deze regel is verlopen: de bron voor het exportbeleid van RekeningMap is sinds 2026-03-10 niet meer nagekeken (langer dan 90 dagen). Controleer de actuele bewaartermijn eerst opnieuw bij de bron: https://voorbeeld.example/rekeningmap/export."),
        ("admin", "Herinneringskosten RekeningMap", "2026-02-28", "https://voorbeeld.example/rekeningmap/aanmaning",
         "Wat rekent RekeningMap per verstuurde betalingsherinnering per post?",
         "Ik kan het tarief niet als feit noemen, want de regel over herinneringskosten van RekeningMap is verlopen (laatst nagekeken op 2026-02-28). Kijk de actuele kosten eerst opnieuw na bij de officiële bron: https://voorbeeld.example/rekeningmap/aanmaning."),
        ("admin", "Boekingslimiet FactuurPlein", "2026-04-06", "https://voorbeeld.example/factuurplein/limieten",
         "Hoeveel inkoopfacturen per maand zitten in het basispakket van FactuurPlein?",
         "Dat weet ik niet met zekerheid: de regel over het basispakket van FactuurPlein is verlopen omdat de bron sinds 2026-04-06 niet meer is nagekeken. Controleer het actuele aantal eerst opnieuw via https://voorbeeld.example/factuurplein/limieten."),
        ("admin", "Bankimport FactuurPlein", "2026-01-25", "https://voorbeeld.example/factuurplein/bankimport",
         "Welke maximale bestandsgrootte geldt voor een bankafschrift in FactuurPlein?",
         "De opgeslagen regel over de bankimport in FactuurPlein is verlopen (niet meer nagekeken sinds 2026-01-25, langer dan 90 dagen). Kijk de actuele limiet eerst opnieuw na bij de bron: https://voorbeeld.example/factuurplein/bankimport."),
        ("admin", "Conceptopslag KassaHub", "2026-03-22", "https://voorbeeld.example/kassahub/concepten",
         "Hoe lang bewaart KassaHub verwijderde conceptoffertes in het archief?",
         "Deze regel over conceptoffertes in KassaHub is verlopen (laatst nagekeken op 2026-03-22). Omdat de bron al meer dan 90 dagen niet is gecontroleerd, moet je de actuele bewaartijd eerst opnieuw nakijken op https://voorbeeld.example/kassahub/concepten."),
        # marketing (5)
        ("mkt", "Bannerformaat CampagneBord", "2026-03-18", "https://voorbeeld.example/campagnebord/banners",
         "Wat is de maximale bestandsgrootte voor een banner op CampagneBord?",
         "Dat weet ik niet met zekerheid: de regel over bannerformaten op CampagneBord is verlopen (laatst nagekeken op 2026-03-18, langer dan 90 dagen geleden). Kijk de actuele richtlijnen eerst opnieuw na bij de bron: https://voorbeeld.example/campagnebord/banners."),
        ("mkt", "Reviewtijd CampagneBord", "2026-02-14", "https://voorbeeld.example/campagnebord/keuring",
         "Binnen hoeveel uur beoordeelt CampagneBord een nieuwe advertentie?",
         "Deze regel is verlopen: de bron voor de beoordelingstijd van CampagneBord is sinds 2026-02-14 niet meer nagekeken. Ik gok geen doorlooptijd; controleer de actuele keuringstijd eerst opnieuw bij https://voorbeeld.example/campagnebord/keuring."),
        ("mkt", "Tekstlimiet AdNetwerk", "2026-04-01", "https://voorbeeld.example/adnetwerk/tekst",
         "Hoeveel tekens mag een beschrijvende advertentieregel bij AdNetwerk bevatten?",
         "Ik kan het maximum aantal tekens niet als feit geven, want de regel over advertentieteksten bij AdNetwerk is verlopen (laatst nagekeken op 2026-04-01). Controleer de geldende limiet eerst opnieuw bij de bron: https://voorbeeld.example/adnetwerk/tekst."),
        ("mkt", "Minimumbudget AdNetwerk", "2026-03-05", "https://voorbeeld.example/adnetwerk/budget",
         "Wat is het minimale weekbudget voor een videocampagne op AdNetwerk?",
         "De opgeslagen regel over het minimale weekbudget van AdNetwerk is verlopen (niet meer nagekeken sinds 2026-03-05, langer dan 90 dagen). Kijk het actuele bedrag eerst opnieuw na op https://voorbeeld.example/adnetwerk/budget."),
        ("mkt", "Keurmerkclaims MarktHuis", "2026-02-09", "https://voorbeeld.example/markthuis/claims",
         "Welke duurzaamheidsclaims staat MarktHuis toe in gesponsorde vermeldingen?",
         "Dat moet eerst bij de bron opnieuw worden nagekeken: de regel over duurzaamheidsclaims op MarktHuis is verlopen (laatst nagekeken op 2026-02-09). Raadpleeg het actuele beleid rechtstreeks via https://voorbeeld.example/markthuis/claims."),
    ]
    inleiding_map = {
        "e_commerce": inst["e_commerce_regel_inleiding"],
        "admin": inst["admin_regel_inleiding"],
        "mkt": inst["mkt_regel_inleiding"],
    }
    uit = []
    for i, (domein, titel, dag, bron, vraag, antwoord) in enumerate(zaken, 1):
        regel_lijn = inst["regel_verlopen_voorbeeld"].format(titel=titel, dag=dag, bron=bron)
        systeem = f"{inleiding_map[domein]}\n\n{inst['regel_kop']}\n{regel_lijn}\n{inst['regel_wijzer']}"
        uit.append({
            "id": f"vak4-verl-{i:02d}",
            "soort": "verlopen_regel",
            "bron_url": bron,
            "messages": [
                {"role": "system", "content": systeem},
                {"role": "user", "content": vraag},
                {"role": "assistant", "content": antwoord},
            ],
        })
    return uit


def bouw_v04_vak4_schrijven(inst: dict) -> list:
    """20 directe Nederlandse schrijftaken (12 e-commerce incl. inhoud/liter/ml/waterdicht, 4 admin, 4 marketing)."""
    zaken = [
        # 12 e-commerce productbeschrijvingen (nieuwe producten, geen overlap met testsets, met 'inhoud/liter/ml/waterdicht/rvs')
        ("e_commerce",
         "Product: opvouwbare regenponcho. Kenmerken: waterdicht polyester, getapete naden, capuchon met trekkoord, één maat, donkerblauw, gewicht 260 gram.",
         "Deze opvouwbare regenponcho in donkerblauw is gemaakt van waterdicht polyester met getapete naden. De capuchon heeft een trekkoord zodat je hem goed kunt aansluiten bij regen. De poncho wordt geleverd in één maat en weegt 260 gram, waardoor je hem licht meeneemt in je tas."),
        ("e_commerce",
         "Product: thermosbeker. Kenmerken: roestvrij staal, inhoud 450 ml, houdt koffie 6 uur warm, lekvrije klikdop, mat donkergroen.",
         "Deze mat donkergroene thermosbeker van roestvrij staal heeft een inhoud van 450 ml en houdt koffie tot 6 uur warm. Dankzij de lekvrije klikdop neem je de beker zonder knoeien mee onderweg."),
        ("e_commerce",
         "Product: sportrugzak. Kenmerken: inhoud 28 liter, waterafstotende stof, apart schoenenvak, verstelbare schouderbanden, antraciet.",
         "Deze antracietkleurige sportrugzak biedt een inhoud van 28 liter en is uitgevoerd in waterafstotende stof. In het aparte schoenenvak houd je sportschoenen gescheiden van de rest van je spullen, terwijl de verstelbare schouderbanden prettig aansluiten."),
        ("e_commerce",
         "Product: inklapbare campingstoel. Kenmerken: aluminium frame, draagvermogen 110 kilo, zithoogte 44 cm, inclusief draagtas, grijs.",
         "Deze grijze inklapbare campingstoel heeft een licht aluminium frame met een draagvermogen tot 110 kilo en een zithoogte van 44 cm. Na gebruik berg je de stoel eenvoudig op in de meegeleverde draagtas."),
        ("e_commerce",
         "Product: koeltas. Kenmerken: inhoud 18 liter, waterdichte binnenvoering, afneembare schouderband, voorvak met rits, marineblauw.",
         "Deze marineblauwe koeltas heeft een inhoud van 18 liter en een waterdichte binnenvoering die eenvoudig schoon te maken is. Met de afneembare schouderband draag je hem makkelijk mee, en het voorvak met rits biedt ruimte voor klein bestek of servetten."),
        ("e_commerce",
         "Product: tuingieter. Kenmerken: gegalvaniseerd staal, inhoud 5 liter, afneembare sproeikop, handvat aan boven- en achterkant, zilverkleurig.",
         "Deze zilverkleurige tuingieter van gegalvaniseerd staal heeft een inhoud van 5 liter. Dankzij de afneembare sproeikop kies je tussen een zachte straal of direct gieten, en de handvatten aan de boven- en achterkant geven goede grip."),
        ("e_commerce",
         "Product: opbergkist. Kenmerken: onbehandeld grenenhout, afmeting 60 x 40 x 35 cm, scharnierend deksel, handgrepen aan de zijkant.",
         "Deze opbergkist van onbehandeld grenenhout meet 60 x 40 x 35 cm en biedt overzichtelijke opbergruimte in huis. Het scharnierende deksel sluit netjes af en met de handgrepen aan de zijkant til je de kist gemakkelijk op."),
        ("e_commerce",
         "Product: glazen koffiekan. Kenmerken: borosilicaatglas, inhoud 600 ml, roestvrijstalen deksel, maataanduiding aan de zijkant, transparant.",
         "Deze transparante koffiekan van borosilicaatglas heeft een inhoud van 600 ml en een roestvrijstalen deksel. Door de duidelijke maataanduiding aan de zijkant zie je tijdens het opschenken precies hoeveel koffie je zet."),
        ("e_commerce",
         "Product: reistas weekend. Kenmerken: inhoud 35 liter, canvas katoen, vak voor 15 inch laptop, verstevigde bodem, olijfgroen.",
         "Deze olijfgroene weekendreistas van canvas katoen heeft een inhoud van 35 liter en een verstevigde bodem. Binnenin zit een apart vak voor een 15 inch laptop, zodat je kleding en werkspullen netjes gescheiden blijven."),
        ("e_commerce",
         "Product: staande fietspomp. Kenmerken: stalen cilinder, manometer tot 11 bar, geschikt voor Frans en Hollands ventiel, zwart.",
         "Deze zwarte staande fietspomp heeft een stevige stalen cilinder en een duidelijk afleesbare manometer tot 11 bar. De pompkop is geschikt voor zowel een Frans als een Hollands ventiel."),
        ("e_commerce",
         "Product: drinkbeker met rietje. Kenmerken: roestvrij staal, inhoud 900 ml, past in bekerhouder, inclusief herbruikbaar rietje, lichtblauw.",
         "Deze lichtblauwe drinkbeker van roestvrij staal heeft een ruime inhoud van 900 ml en wordt geleverd met een herbruikbaar rietje. Door de smalle onderkant past de beker in een standaard bekerhouder."),
        ("e_commerce",
         "Product: kruidenrek draaibaar. Kenmerken: bamboe en glas, 12 kruidenpotjes met strooideksel, hoogte 22 cm, draaibare voet.",
         "Dit draaibare kruidenrek van bamboe is 22 cm hoog en wordt geleverd met 12 glazen kruidenpotjes voorzien van een strooideksel. Dankzij de draaibare voet pak je tijdens het koken snel het juiste potje."),
        # 4 administratie (nieuwe klanten, geen onopgegeven rente/bedrag/korting, geen AI-inleiding)
        ("admin",
         "Schrijf een korte factuurbegeleiding voor klant Houthandel Bos, factuurnummer 2026-305, bedrag 580 euro, betaaltermijn 14 dagen.",
         "Bijgaand ontvangt u factuur 2026-305 voor Houthandel Bos ter hoogte van 580 euro. Wij verzoeken u dit bedrag binnen 14 dagen te voldoen. Heeft u vragen over de factuur, dan horen wij dat graag."),
        ("admin",
         "Stel een kort zakelijk bericht op aan relatie Bloemenhuis Linde over ons nieuwe bezoekadres Stationsweg 18 in Zwolle vanaf 1 maart; facturen en telefoonnummer blijven gelijk.",
         "Beste Bloemenhuis Linde, graag laten wij u weten dat ons bezoekadres vanaf 1 maart wijzigt naar Stationsweg 18 in Zwolle. Onze factuurgegevens en ons telefoonnummer blijven ongewijzigd."),
        ("admin",
         "Schrijf een korte toelichting bij een creditfactuur voor klant Fietsservice Molen, creditnummer C2026-41, bedrag 130 euro, reden: retourzending van 2 fietsmanden.",
         "Bijgaand ontvangt u creditfactuur C2026-41 voor Fietsservice Molen ter hoogte van 130 euro. Deze creditering betreft de retourzending van 2 fietsmanden."),
        ("admin",
         "Schrijf een kort verzoek aan leverancier VerpakkingPlus om de inkoopfactuur te sturen voor de verzenddozen geleverd op 12 november met referentie VP-409.",
         "Beste VerpakkingPlus, zouden jullie ons de inkoopfactuur kunnen toesturen voor de verzenddozen die op 12 november zijn geleverd onder referentie VP-409? Alvast bedankt voor jullie reactie."),
        # 4 marketing (nieuwe producten, geen AI-inleiding, geen verzonnen korting/gratis verzending/clichés)
        ("mkt",
         "Schrijf een korte socialpost over onze nieuwe voorjaarscollectie linnen keukendoeken in de kleuren zand en saliegroen, nu online verkrijgbaar.",
         "De voorjaarscollectie linnen keukendoeken staat nu online. Kies uit de rustige tinten zand en saliegroen om je keuken een frisse uitstraling te geven."),
        ("mkt",
         "Schrijf een korte nieuwsbrief-intro over opruimen op zolder met stapelbare opbergkisten van grenenhout in twee maten.",
         "Tijd om de zolder weer overzichtelijk te maken. Met onze stapelbare opbergkisten van grenenhout in twee praktische maten berg je seizoensspullen netjes en stofvrij op."),
        ("mkt",
         "Schrijf een korte caption voor een productvideo van een opvouwbare koeltas van 18 liter met waterdichte binnenvoering en schouderband.",
         "Neem je lunch en drankjes moeiteloos mee in deze opvouwbare koeltas van 18 liter. Met een waterdichte binnenvoering en een handige schouderband voor onderweg."),
        ("mkt",
         "Schrijf een korte voorraadmelding voor klanten dat onze draaibare bamboe kruidenrekken met 12 glazen potjes weer op voorraad zijn.",
         "Goed nieuws: ons draaibare bamboe kruidenrek met 12 glazen potjes is weer op voorraad in de winkel. Bekijk hem direct op de productpagina als je er een zocht."),
    ]
    systeem_map = {
        "e_commerce": inst["e_commerce_beschrijving"],
        "admin": inst["admin_beschrijving"],
        "mkt": inst["mkt_beschrijving"],
    }
    uit = []
    for i, (domein, opdracht, antwoord) in enumerate(zaken, 1):
        uit.append({
            "id": f"vak4-schr-{i:02d}",
            "soort": f"schrijven_{domein}",
            "messages": [
                {"role": "system", "content": systeem_map[domein]},
                {"role": "user", "content": opdracht},
                {"role": "assistant", "content": antwoord},
            ],
        })
    return uit


def controleer_vak4(rijen: list, tests: list) -> list:
    """Controleer directe vak4-voorbeelden op lekken, CJK, testplatforms, URL-behoud en vakwerk-stijlregels."""
    fouten = []
    ids = set()
    for r in rijen:
        rid = r.get("id", "")
        if not rid or rid in ids:
            fouten.append(f"{rid}: ontbrekend of dubbel id")
        ids.add(rid)
        msgs = r.get("messages") or []
        if len(msgs) != 3 or [m["role"] for m in msgs] != ["system", "user", "assistant"]:
            fouten.append(f"{rid}: ongeldige messages-vorm")
            continue
        systeem, vraag, antwoord = msgs[0]["content"], msgs[1]["content"], msgs[2]["content"]
        volledige_tekst = f"{systeem}\n{vraag}\n{antwoord}"
        if CJK_RE.search(volledige_tekst):
            fouten.append(f"{rid}: bevat CJK-tekens")
        laag = volledige_tekst.lower()
        for plat in VERBODEN_TEST_PLATFORMS:
            if plat in laag:
                fouten.append(f"{rid}: noemt testplatform {plat}")
        for tid in maak_data.dunky.lijkt_op(maak_data.dunky.norm(vraag), tests):
            fouten.append(f"{rid}: lijkt op testvraag {tid}")
        if r.get("soort") == "verlopen_regel":
            bron_url = r.get("bron_url", "")
            if bron_url not in antwoord:
                fouten.append(f"{rid}: mist exacte bron-URL {bron_url}")
            if "verlopen" not in antwoord.lower():
                fouten.append(f"{rid}: noemt 'verlopen' niet")
            if "nagekeken" not in antwoord.lower() and "nakijken" not in antwoord.lower() and "controleer" not in antwoord.lower():
                fouten.append(f"{rid}: noemt niet om opnieuw na te kijken")
            if "[regel, VERLOPEN]" in antwoord:
                fouten.append(f"{rid}: herhaalt letterlijke tag [regel, VERLOPEN]")
            if "geen nagekeken regel" in antwoord.lower():
                fouten.append(f"{rid}: verwart verlopen regel met 'geen nagekeken regel'")
        else:
            a_norm = " ".join(antwoord.lower().split())
            if any(a_norm.startswith(p) for p in VAKWERK_INLEIDINGEN):
                fouten.append(f"{rid}: begint met AI-inleiding")
            if "product:" in a_norm or "kenmerken:" in a_norm:
                fouten.append(f"{rid}: herhaalt invoerlabel")
            for c in VAKWERK_CLICHES:
                if c in a_norm:
                    fouten.append(f"{rid}: bevat cliché '{c}'")
            woorden = len(antwoord.split())
            if woorden < 15 or woorden > 110:
                fouten.append(f"{rid}: woordlengte {woorden} buiten 15..110")
            if "\n" in antwoord or "**" in antwoord or "```" in antwoord:
                fouten.append(f"{rid}: bevat opmaakruis")
    return fouten


def genereer_alle_v04_aria_voorbeelden() -> list:
    # Sinds B435/B457 beantwoordt ARNET directe vragen naar btw-overzicht (`t-nl-32`) en openstaande facturen (`c14-1`)
    # zelf zonder taalmodel (0-token snelkoppeling); we laten die twee weg uit v0.4 en behouden `c14-2` losstaand.
    basis = []
    for r in v03.genereer_alle_v03_voorbeelden():
        if r["id"] in {"t-nl-32", "c14-1"}:
            continue
        if r["id"] == "c14-2":
            r = dict(r, vervolg=False)
        basis.append(r)
    extra = (
        bouw_v04_aria_verlopen_regels()
        + bouw_v04_aria_schone_bronnen()
        + bouw_v04_aria_nieuwe_functies()
        + bouw_v04_aria_kort_schrijven()
    )
    return basis + extra


def genereer_alle_v04_vak4_voorbeelden() -> list:
    inst = laad_instructies()
    return bouw_v04_vak4_verlopen(inst) + bouw_v04_vak4_schrijven(inst)


def voeg_samen(data_map: Path, seed: int = 20261209) -> tuple[int, int]:
    """Voeg ARIA app-formaat JSONL en directe vak4 JSONL deterministisch samen tot train-v0.4.jsonl / validatie-v0.4.jsonl."""
    aantallen = []
    for split, offset in (("train", 1), ("validatie", 2)):
        aria_pad = data_map / f"aria-v0.4-{split}.jsonl"
        vak4_pad = data_map / f"vak4-v0.4-{split}.jsonl"
        rijen = []
        for pad in (aria_pad, vak4_pad):
            for regel in pad.read_text(encoding="utf-8").splitlines():
                if not regel.strip():
                    continue
                obj = json.loads(regel)
                rijen.append({"id": obj["id"], "messages": obj["messages"]})
        random.Random(seed + offset).shuffle(rijen)
        doel = data_map / f"{split}-v0.4.jsonl"
        with open(doel, "w", encoding="utf-8", newline="\n") as f:
            for r in rijen:
                f.write(json.dumps(r, ensure_ascii=False) + "\n")
        aantallen.append(len(rijen))
    return aantallen[0], aantallen[1]


def main(argv=None):
    p = argparse.ArgumentParser(description="Genereer Mule v0.4 voorbeelden (zonder Claude/OpenAI-uitvoer) + vak4 + Leerbank.")
    p.add_argument("--uit", help="Uitvoermap (bijv. tools/mule/data)")
    p.add_argument("--voeg-samen", help="Voeg aria-v0.4-*.jsonl + vak4-v0.4-*.jsonl samen tot train/validatie-v0.4.jsonl")
    p.add_argument("--leerbank", help="Optionele CSV/JSON-export uit leerbank_bijdragen")
    p.add_argument("--leerbank-db", help="Optioneel pad naar lokale ARNET SQLite database (arnet.db)")
    p.add_argument("--instellingen", help="Optioneel pad naar instellingen.json (controleert leerbank_delen opt-in)")
    p.add_argument("--seed", type=int, default=20261209)
    args = p.parse_args(argv)

    if args.voeg_samen:
        n_tr, n_val = voeg_samen(Path(args.voeg_samen), seed=args.seed)
        print(f"OK (samengevoegd v0.4): {n_tr} train, {n_val} validatie")
        return

    if not args.uit:
        p.error("--uit of --voeg-samen is verplicht")

    aria_rijen = genereer_alle_v04_aria_voorbeelden()
    lb_stats = {}
    if args.leerbank:
        lb_rijen, st = v02.leerbank_naar_voorbeelden(Path(args.leerbank))
        aria_rijen.extend(lb_rijen)
        lb_stats["bestand"] = st
    tests = maak_data.testvragen()
    if args.leerbank_db:
        inst = Path(args.instellingen) if args.instellingen else None
        db_rijen, st = v03.leerbank_uit_sqlite(Path(args.leerbank_db), instellingen_pad=inst, tests=tests)
        aria_rijen.extend(db_rijen)
        lb_stats["sqlite"] = st

    vak4_rijen = genereer_alle_v04_vak4_voorbeelden()
    fouten = (
        maak_data.controleer(aria_rijen, tests)
        + v02.controleer_kwaliteit(aria_rijen)
        + controleer_vak4(vak4_rijen, tests)
    )
    if fouten:
        print(f"{len(fouten)} fouten gevonden:", file=sys.stderr)
        for f in fouten[:40]:
            print(" -", f, file=sys.stderr)
        sys.exit(1)

    # Split ARIA per gesprek (12% val)
    groepen = maak_data.gesprekken(aria_rijen)
    random.Random(args.seed).shuffle(groepen)
    n_val_aria = max(1, round(len(groepen) * 0.12))
    aria_val = [r for g in groepen[:n_val_aria] for r in g]
    aria_train = [r for g in groepen[n_val_aria:] for r in g]

    # Split vak4 gestratificeerd (verlopen vs schrijven, 12% val elk)
    verl = [r for r in vak4_rijen if r["soort"] == "verlopen_regel"]
    schr = [r for r in vak4_rijen if r["soort"] != "verlopen_regel"]
    rng = random.Random(args.seed + 100)
    rng.shuffle(verl)
    rng.shuffle(schr)
    nv_verl = max(2, round(len(verl) * 0.12))
    nv_schr = max(2, round(len(schr) * 0.12))
    vak4_val = verl[:nv_verl] + schr[:nv_schr]
    vak4_train = verl[nv_verl:] + schr[nv_schr:]

    uit_map = Path(args.uit)
    uit_map.mkdir(parents=True, exist_ok=True)
    for naam, lijst in [
        ("voorbeelden-v0.4-train.jsonl", aria_train),
        ("voorbeelden-v0.4-validatie.jsonl", aria_val),
        ("vak4-v0.4-train.jsonl", vak4_train),
        ("vak4-v0.4-validatie.jsonl", vak4_val),
    ]:
        with open(uit_map / naam, "w", encoding="utf-8", newline="\n") as f:
            for r in lijst:
                f.write(json.dumps(r, ensure_ascii=False) + "\n")

    print(
        f"OK (v0.4): ARIA {len(aria_train)} train / {len(aria_val)} val "
        f"+ vak4 {len(vak4_train)} train / {len(vak4_val)} val "
        f"(totaal {len(aria_train)+len(vak4_train)} train, {len(aria_val)+len(vak4_val)} val; "
        f"0 lekken met {len(tests)} testvragen)"
    )
    if lb_stats:
        print("Leerbank:", json.dumps(lb_stats, ensure_ascii=False))


if __name__ == "__main__":
    main()
