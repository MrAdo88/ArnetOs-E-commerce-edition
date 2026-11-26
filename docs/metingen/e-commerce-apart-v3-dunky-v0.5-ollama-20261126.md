# Meting e-commerce-apart v3 (100 taken): alleen de totalen

**Dunky v0.5 op de aparte testset versie 3, in Ollama** (26-11-2026, cloud-ontwikkelomgeving, alleen processor,
Ollama 0.40.17, temperatuur 0, zonder de nacontrole van ARNET). Zelfde route als de eerdere verslagen (GGUF q8_0;
controlegetal v0.5 `11fad721…eb9a3`). Basis, v0.3 en v0.4: `e-commerce-apart-v3-basis-v0.3-v0.4-ollama-20261126.md`.

**Bewust alleen de totalen (B317, B318).** De antwoorden per taak zijn niet bekeken en niet in de repository gezet.
Opnieuw te maken met
`ARNET_METING_SET=apart ARNET_METING_MODELLEN=dunky:v0.5-q8 cargo test --test arnet_meting -- --ignored --nocapture`
(temperatuur 0).

| Soort (taken) | Basis: uitgevoerd / kwaliteit | v0.3 | v0.4 | v0.5 |
|---|---|---|---|---|
| beschrijving (25) | 20 / 0,82 | 25 / 0,91 | 25 / 0,78 | 24 / 0,86 |
| route (25) | 18 / 0,72 | 17 / 0,68 | 24 / 0,96 | 24 / 0,96 |
| gereedschap (25) | 4 / 0,16 | 23 / 0,84 | 20 / 0,78 | 22 / 0,84 |
| regel (25) | 11 / 0,39 | 25 / 1,00 | 22 / 0,96 | 24 / 0,99 |
| **alles (100)** | **53 / 0,52** | **90 / 0,86** | **91 / 0,87** | **94 / 0,91** |

Uitkomst volgens de uitbrengregel, op de cijfers: v0.5 is beter dan het basismodel bij gereedschap (22 tegen 4) en
regels (24 tegen 11) en niet slechter bij beschrijvingen (24 tegen 20 uitgevoerd, kwaliteit 0,86 tegen 0,82) en
doorsturen (24 tegen 18).

**Maar de meting is niet schoon (B318):** 6 van de 25 beschrijvingstaken gaan over producten die ook in de training
staan (vier daarvan al sinds v0.3); de lekcontrole miste ze omdat ze in vrije tekst staan. Ook stonden voorbeeldzinnen
uit deze set in docs en tests. Daarom niet uitgebracht; eerst de set schoonmaken en opnieuw meten.
