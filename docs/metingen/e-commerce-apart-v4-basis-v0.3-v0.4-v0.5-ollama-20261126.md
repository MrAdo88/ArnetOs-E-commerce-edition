# Meting e-commerce-apart v4 (100 taken): alleen de totalen

**Basismodel, Dunky v0.3, v0.4 en v0.5 op de aparte testset versie 4, in Ollama** (26-11-2026, cloud-ontwikkelomgeving,
alleen processor, Ollama 0.40.17, temperatuur 0, zonder de nacontrole van ARNET). Zelfde modellen en route als in de
eerdere verslagen (GGUF q8_0; controlegetallen: basis `f416f65e…41616`, v0.3 `53b21e6b…4d6e9`, v0.4 `e38e4ff3…246eb`,
v0.5 `11fad721…eb9a3`).

**Wat versie 4 is (B324):** versie 3 met 11 taken vervangen door een nieuwe aparte agent: 7 beschrijvingen over
producten die ook in de training stonden (de oude lekcontrole miste ze omdat ze in vrije tekst staan) en 4
gereedschapstaken die in docs stonden of op nieuwe trainingszinnen van v0.5 leken. De verscherpte lekcontrole vindt
geen tekstuele overlap meer (zie de kanttekening onderaan).

**Bewust alleen de totalen.** De antwoorden per taak zijn niet bekeken en niet in de repository gezet. Opnieuw te maken
met `ARNET_METING_SET=apart ARNET_METING_MODELLEN=basis-qwen2.5:1.5b-q8,dunky:v0.3-q8,dunky:v0.4-q8,dunky:v0.5-q8 cargo test --test arnet_meting -- --ignored --nocapture`.

| Soort (taken) | Basis: uitgevoerd / kwaliteit | v0.3 | v0.4 | v0.5 |
|---|---|---|---|---|
| beschrijving (25) | 20 / 0,80 | 24 / 0,86 | 23 / 0,75 | 24 / 0,87 |
| route (25) | 18 / 0,72 | **17** / 0,68 | 24 / 0,96 | 24 / 0,96 |
| gereedschap (25) | 5 / 0,20 | 22 / 0,80 | 20 / 0,78 | 22 / 0,84 |
| regel (25) | 11 / 0,39 | 25 / 1,00 | 22 / 0,96 | 24 / 0,99 |
| **alles (100)** | **54 / 0,53** | **88 / 0,84** | **89 / 0,86** | **94 / 0,91** |

Uitkomst volgens de uitbrengregel: v0.3 blijft slechter bij doorsturen (17 tegen 18), v0.4 bij de kwaliteit van
beschrijvingen (0,75 tegen 0,80). **v0.5 haalt de regel op deze set:** beter bij gereedschap (22 tegen 5) en
regels (24 tegen 11), niet slechter bij beschrijvingen (24 / 0,87 tegen 20 / 0,80) en doorsturen (24 tegen 18).

**Niet helemaal schoon (tweede review, B324):** de lekcontrole vergelijkt alleen tekst. Een mens ziet nog: 7 van de 25 doorstuurtaken lijken inhoudelijk op doorstuurzinnen die sinds v0.4 in de training staan (bijv. een onbeleefde medewerker aan de telefoon, betalen met Apple Pay, een herinnering terwijl al betaald is); 3 gereedschapstaken lijken op trainingssjablonen (waaronder één vervanger, voorraad naar nul); en een reisschaakbord tegenover het spelbord (schaken en dammen) uit de training. Het verschil bij doorsturen (24 tegen 18) is daardoor niet hard: v0.3, zonder die zinnen, haalt 17. Het verschil bij gereedschap (22 tegen 5) en regels (24 tegen 11) is groot genoeg om dit te overleven.
