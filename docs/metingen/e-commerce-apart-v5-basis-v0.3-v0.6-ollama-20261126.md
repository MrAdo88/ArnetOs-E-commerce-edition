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

Onafgeronde kwaliteit van de beschrijvingen (gemiddelde over de 25 taken, na de review berekend): basis 0,842,
v0.3 0,838, v0.4 0,748, v0.5 0,857, v0.6 0,836. Het rapport rondde af op twee decimalen; sinds B325 drie.

Uitkomst volgens de uitbrengregel op deze set, op deze ene meting: **alleen v0.5 haalt hem.** v0.3 (0,838) en v0.6
(0,836) zijn bij beschrijvingen net iets slechter dan het basismodel (0,842); afgerond leek dat gelijk. v0.4 is
duidelijk slechter (0,748).

**Kanttekeningen.**
- **De meting is niet precies herhaalbaar.** Dezelfde beschrijvingstaken opnieuw gedraaid (alleen totalen):
  basis 0,842, 0,850 en 0,840 (steeds 22 uitgevoerd), v0.6 0,836 en 0,812 (23 en 22 uitgevoerd; derde keer nog bezig). Ook bij temperatuur 0 verschillen de antwoorden per keer (waarschijnlijk
  rekenvolgorde op de processor). Verschillen van een paar honderdsten of één à twee taken zijn dus ruis; de
  uitkomst voor v0.3, v0.5 en v0.6 bij beschrijvingen valt binnen die ruis.
- Het basismodel haalt bij doorsturen 15 (op versie 4: 18). Dat kan door de nieuwe taken komen, maar ook ruis zijn.
  v0.3 haalt hier 18, op versie 4 17. Met 25 taken per soort is doorsturen niet hard te meten.
- **Nog inhoudelijke gelijkenis:** een review vond na de vervanging nog ongeveer 7 doorstuurtaken, 8
  gereedschapstaken en 5 regeltaken die inhoudelijk sterk op trainingsvoorbeelden lijken (een tekstcontrole ziet dat
  niet). De voorsprong bij gereedschap en regels is groot genoeg om dat te overleven; bij doorsturen niet zeker.
- v0.6 haalt de regel ook op de gewone set niet (beschrijvingen 0,855 tegen 0,893, B325); de regel vraagt beide sets.
- Beide sets en alle voorbeelden zijn door Claude geschreven; de regels meten geen taalkwaliteit.
