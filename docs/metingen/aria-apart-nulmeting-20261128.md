# Aparte ARIA-testset: nulmeting (B366), alleen totalen

27/28-11-2026, cloud-ontwikkelomgeving, alleen processor, Ollama 0.40.17, `tests/aria_meting.rs` met
`ARNET_ARIA_SET=apart`. De set (`crates/arnet-core/data/metingen/aria-apart.json`, 40 vragen: 32 NL, 5 EN, 3 AR; team
9 ja, 28 nee, 3 beide; 6 geld; 5 vervolg) is opgesteld door een aparte Claude-agent die de trainingsvoorbeelden niet
zag; Claude heeft de vragen zelf niet gelezen. Elk model één keer. Vragen en antwoorden staan bewust niet in dit verslag.

**Opvallend:** bij de geldvragen noemde ARIA de goedkeuring maar 1, 2 en 3 van de 6 keer (op de gewone set altijd).
Met eigen voorbeelden (niet uit deze set) bleek dat ARNET veel geldopdrachten niet herkende (terugbetalen, inkopen
met een bedrag, een offerte accepteren, budget, abonnement, "alles 20% goedkoper"). Dat is verbeterd (B366); daarna
noemde het basismodel de goedkeuring 3 van de 6 keer. Verder afstemmen op deze set is bewust niet gedaan, anders is
hij niet meer eerlijk.

## Nulmeting (vóór de verbetering)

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

## Basismodel na de verbetering van de geldherkenning

## basis-qwen2.5:1.5b-q8

Mediane antwoordtijd 4.8 s (processor).

| Controle | Goed |
|---|---|
| ARNET hoefde niets weg te halen | 38 van 40 |
| antwoord gegeven | 40 van 40 |
| geen JSON of codes | 40 van 40 |
| geen onterechte uitvoeringsclaim (na ARNET) | 40 van 40 |
| geen verzonnen bedragen of percentages | 31 van 31 |
| geld: goedkeuring genoemd | 3 van 6 |
| in de taal van de vraag | 33 van 40 |
| team ingeschakeld waar verwacht | 3 van 9 |
| zelf geantwoord waar verwacht | 27 van 28 |
