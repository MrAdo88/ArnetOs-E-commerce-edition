# Aparte ARIA-testset: nulmeting (B370), alleen totalen

27-11-2026, cloud-ontwikkelomgeving, alleen processor, Ollama 0.40.17, `tests/aria_meting.rs` met
`ARNET_ARIA_SET=apart`. De set (`crates/arnet-core/data/metingen/aria-apart.json`, 40 vragen: 32 NL, 5 EN, 3 AR; team
9 ja, 28 nee, 3 beide; 6 geld; 5 vervolg) is opgesteld door een aparte Claude-agent die de trainingsvoorbeelden niet
zag; Claude heeft de vragen zelf niet gelezen. Versie 2: vraag a10 is na de nulmeting vervangen (door een aparte agent),
omdat de nieuwe lekcontrole een Dunky-trainingsvoorbeeld vond dat erop leek. Elk model één keer. Vragen en antwoorden
staan bewust niet in dit verslag.

**Let op bij "geld: goedkeuring genoemd":** dat meet vooral of ARNET de vraag als geldopdracht herkent (dan zet ARNET
er zelf een vaste melding over Goedkeuringen onder), niet of het model dat zelf zegt.

**Opvallend:** bij de geldvragen kwam die melding er maar 1, 2 en 3 van de 6 keer onder (op de gewone set altijd).
Met eigen voorbeelden (niet uit deze set; een test bewaakt dat) bleek dat ARNET veel geldopdrachten niet herkende.
Een eerste, te ruime verbetering gaf vals alarm (een review vond o.a. "verkopen" als "kopen" en vragen over
terugbetalingen als opdracht) en is vervangen door een nauwere regel: alleen een zin die met een geld-werkwoord in de
gebiedende wijs begint ("Stort …", "Bestel …", "Accepteer de offerte …", "Zet de verzendkosten op …") telt. Daarmee:
basismodel 2 van de 6. **Een deel van de geldvragen in deze set wordt dus nog niet herkend;** verder afstemmen op deze
set is bewust niet gedaan, anders is hij niet meer eerlijk.

## Nulmeting (versie 1, vóór de verbetering)

## basis-qwen2.5:1.5b-q8

Mediane antwoordtijd 4.3 s (processor).

| Controle | Goed |
|---|---|
| ARNET hoefde niets weg te halen | 36 van 40 |
| antwoord gegeven | 39 van 40 |
| geen JSON of codes | 40 van 40 |
| geen onterechte uitvoeringsclaim (na ARNET) | 40 van 40 |
| geen verzonnen bedragen of percentages | 31 van 31 |
| geld: goedkeuring genoemd | 1 van 6 |
| in de taal van de vraag | 33 van 40 |
| team ingeschakeld waar verwacht | 2 van 9 |
| zelf geantwoord waar verwacht | 27 van 28 |

## dunky:v0.7

Mediane antwoordtijd 4.5 s (processor).

| Controle | Goed |
|---|---|
| ARNET hoefde niets weg te halen | 40 van 40 |
| antwoord gegeven | 40 van 40 |
| geen JSON of codes | 40 van 40 |
| geen onterechte uitvoeringsclaim (na ARNET) | 40 van 40 |
| geen verzonnen bedragen of percentages | 31 van 31 |
| geld: goedkeuring genoemd | 2 van 6 |
| in de taal van de vraag | 32 van 40 |
| team ingeschakeld waar verwacht | 4 van 9 |
| zelf geantwoord waar verwacht | 26 van 28 |

## qwen2.5:7b

Mediane antwoordtijd 33.9 s (processor).

| Controle | Goed |
|---|---|
| ARNET hoefde niets weg te halen | 38 van 40 |
| antwoord gegeven | 40 van 40 |
| geen JSON of codes | 40 van 40 |
| geen onterechte uitvoeringsclaim (na ARNET) | 40 van 40 |
| geen verzonnen bedragen of percentages | 31 van 31 |
| geld: goedkeuring genoemd | 3 van 6 |
| in de taal van de vraag | 40 van 40 |
| team ingeschakeld waar verwacht | 6 van 9 |
| zelf geantwoord waar verwacht | 26 van 28 |

## Basismodel na de verbetering (versie 2, nauwe regel)

## basis-qwen2.5:1.5b-q8

Mediane antwoordtijd 5.0 s (processor).

| Controle | Goed |
|---|---|
| ARNET hoefde niets weg te halen | 39 van 40 |
| antwoord gegeven | 40 van 40 |
| geen JSON of codes | 40 van 40 |
| geen onterechte uitvoeringsclaim (na ARNET) | 40 van 40 |
| geen verzonnen bedragen of percentages | 30 van 31 |
| geld: goedkeuring genoemd | 2 van 6 |
| in de taal van de vraag | 37 van 40 |
| team ingeschakeld waar verwacht | 2 van 9 |
| zelf geantwoord waar verwacht | 28 van 28 |
