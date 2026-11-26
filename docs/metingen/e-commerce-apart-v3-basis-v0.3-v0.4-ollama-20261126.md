# Meting e-commerce-apart v3 (100 taken): alleen de totalen

**Basismodel, Dunky v0.3 en v0.4 op de aparte testset versie 3, in Ollama** (26-11-2026, cloud-ontwikkelomgeving,
alleen processor, Ollama 0.40.17, temperatuur 0, zonder de nacontrole van ARNET). Zelfde modellen en route als in
de eerdere verslagen (GGUF q8_0; controlegetallen: basis `f416f65e…41616`, v0.3 `53b21e6b…4d6e9`, v0.4 `e38e4ff3…246eb`).

**Bewust alleen de totalen (B312).** De antwoorden per taak zijn niet bekeken en niet in de repository gezet, zodat
de set ongezien blijft voor een volgende versie. Ze zijn opnieuw te maken met
`ARNET_METING_SET=apart ARNET_METING_MODELLEN=basis-qwen2.5:1.5b-q8,dunky:v0.3-q8,dunky:v0.4-q8 cargo test --test arnet_meting -- --ignored --nocapture`
(temperatuur 0).

| Soort (taken) | Basis: uitgevoerd / kwaliteit | v0.3 | v0.4 |
|---|---|---|---|
| beschrijving (25) | 20 / 0,82 | 25 / 0,91 | 25 / 0,78 |
| route (25) | 18 / 0,72 | **17 / 0,68** | 24 / 0,96 |
| gereedschap (25) | 4 / 0,16 | 23 / 0,84 | 20 / 0,78 |
| regel (25) | 11 / 0,39 | 25 / 1,00 | 22 / 0,96 |
| **alles (100)** | **53 / 0,52** | **90 / 0,86** | **91 / 0,87** |

Uitkomst volgens de uitbrengregel: v0.3 is slechter bij doorsturen (17 tegen 18), v0.4 bij de kwaliteit van
beschrijvingen (0,78 tegen 0,82). Geen van beide uitgebracht.
