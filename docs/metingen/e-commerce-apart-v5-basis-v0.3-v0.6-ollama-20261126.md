# Meting e-commerce-apart v5 (100 taken): alleen de totalen

**Basismodel en Dunky v0.3 tot v0.6 op de aparte testset versie 5, in Ollama** (26-11-2026, cloud-ontwikkelomgeving,
alleen processor, Ollama 0.40.17, temperatuur 0, zonder de nacontrole van ARNET). Zelfde modellen en route als in de
eerdere verslagen (GGUF q8_0; controlegetallen: basis `f416f65e…41616`, v0.3 `53b21e6b…4d6e9`, v0.4 `e38e4ff3…246eb`,
v0.5 `11fad721…eb9a3`, v0.6 `1d559e8b…fad66d`).

**Wat versie 5 is (B325):** versie 4 met 11 taken vervangen: de 7 doorstuurtaken die inhoudelijk op
doorstuurzinnen uit de training leken, 3 gereedschapstaken die op trainingssjablonen leken en het reisschaakbord
(z004). De vervangers zijn bewust anders van onderwerp; de lekcontrole vindt geen overlap. Een mens heeft de nieuwe
taken niet tegen de hele training gelegd; ook dit blijft een tekstcontrole plus een eigen oordeel van Claude.

**Bewust alleen de totalen.** De antwoorden per taak zijn niet bekeken en niet in de repository gezet. Opnieuw te maken
met `ARNET_METING_SET=apart ARNET_METING_MODELLEN=basis-qwen2.5:1.5b-q8,dunky:v0.3-q8,dunky:v0.4-q8,dunky:v0.5-q8,dunky:v0.6-q8 cargo test --test arnet_meting -- --ignored --nocapture`.

| Soort (taken): uitgevoerd / kwaliteit | Basis | v0.3 | v0.4 | v0.5 | v0.6 |
|---|---|---|---|---|---|
| beschrijving (25) | 22 / 0,84 | 24 / 0,84 | 22 / 0,75 | 24 / 0,86 | 23 / 0,84 |
| route (25) | 15 / 0,60 | 18 / 0,72 | 23 / 0,92 | 24 / 0,96 | 22 / 0,88 |
| gereedschap (25) | 4 / 0,16 | 21 / 0,74 | 20 / 0,76 | 22 / 0,82 | 22 / 0,86 |
| regel (25) | 11 / 0,39 | 25 / 1,00 | 22 / 0,96 | 24 / 0,99 | 24 / 0,99 |
| **alles (100)** | **52 / 0,50** | **88 / 0,82** | **87 / 0,85** | **94 / 0,91** | **91 / 0,89** |

Uitkomst volgens de uitbrengregel op deze set: v0.4 is slechter bij de kwaliteit van beschrijvingen (0,75 tegen
0,84). v0.3, v0.5 en v0.6 halen de regel hier: beter bij gereedschap en regels, niet slechter bij beschrijvingen en
doorsturen.

**Kanttekeningen.**
- Het basismodel haalt bij doorsturen 15 (op versie 4: 18): de nieuwe doorstuurtaken zijn moeilijker. v0.3 haalt
  hier 18 en dus de regel, op versie 4 met 17 niet. Met 25 taken per soort is een verschil van een paar taken bij
  doorsturen niet hard.
- v0.6 haalt de regel op de gewone set niet (beschrijvingen 0,86 tegen 0,89, B325); de regel vraagt beide sets.
- Beide sets en alle voorbeelden zijn door Claude geschreven; de regels meten geen taalkwaliteit.
