# Meting e-commerce-apart v5 (100 taken), drie keer per model: alleen de totalen

**Basismodel en Dunky v0.3 tot en met v0.7 op de aparte testset versie 5, opnieuw gemeten met de nieuwe methode (B326)**
(26-11-2026, cloud-ontwikkelomgeving, alleen processor, Ollama 0.40.17, temperatuur 0, zonder de nacontrole van ARNET).
Zelfde modellen en route als in `e-commerce-apart-v5-basis-v0.3-v0.6-ollama-20261126.md`; nieuw is v0.7
(GGUF q8_0, controlegetal `44da71b1…2084e0`).

Nieuwe methode: elke vraag wordt eerst één keer kort gesteld (opwarmen, 1 token); elk model drie keer gemeten, elke
keer met de taken in een andere volgorde. Antwoorden per taak staan hier bewust niet in: de set blijft apart.

**Let op bij het lezen:**
- De methode maakt verschil. Met opwarmen is de beschrijvingskwaliteit van het basismodel 0,785; zonder opwarmen was
  die eerder 0,842 (B325), een verschil van 0,057. De Dunky-versies veranderden nauwelijks. v0.5 (+0,067) en v0.7
  (+0,140) hebben meer voorsprong dan dat verschil, v0.3 (+0,054) niet; met de oude methode haalde v0.3 de regel niet.
- Binnen de nieuwe methode verschillen de drie keer hoogstens 0,016 per soort. De derde keer had hier nog bijna
  dezelfde volgorde-buren als de eerste (draaiing vanaf het midden); dat is na deze meting verbeterd (B326).
- De score beoordeelt geen taal; zie het verslag van de gewone set voor voorbeelden.
- Op set v5 lijken nog ongeveer 7 doorstuurtaken inhoudelijk op trainingsvoorbeelden (review B325); doorsturen is
  hier niet hard bewezen.
- De set is door een aparte Claude-agent gemaakt, niet door mensen en niet uit echte winkeltaken.

### basis-qwen2.5:1.5b-q8 (takenset e-commerce-apart v5, 3 keer gemeten)

| Soort | Taken | Uitgevoerd: gemiddeld (per keer) | Kwaliteit: gemiddeld (per keer) | Verschil hoogste-laagste |
|---|---|---|---|---|
| beschrijving | 25 | 20.0 (20, 20, 20) | 0.785 (0.782, 0.782, 0.792) | 0.010 |
| route | 25 | 15.0 (15, 15, 15) | 0.600 (0.600, 0.600, 0.600) | 0.000 |
| gereedschap | 25 | 4.0 (4, 4, 4) | 0.160 (0.160, 0.160, 0.160) | 0.000 |
| regel | 25 | 10.0 (10, 10, 10) | 0.360 (0.360, 0.360, 0.360) | 0.000 |
| alles | 100 | 49.0 (49, 49, 49) | 0.476 (0.476, 0.475, 0.478) | 0.003 |

### dunky:v0.3-q8 (takenset e-commerce-apart v5, 3 keer gemeten)

| Soort | Taken | Uitgevoerd: gemiddeld (per keer) | Kwaliteit: gemiddeld (per keer) | Verschil hoogste-laagste |
|---|---|---|---|---|
| beschrijving | 25 | 24.0 (24, 24, 24) | 0.839 (0.839, 0.839, 0.839) | 0.000 |
| route | 25 | 18.0 (18, 18, 18) | 0.720 (0.720, 0.720, 0.720) | 0.000 |
| gereedschap | 25 | 21.0 (21, 21, 21) | 0.740 (0.740, 0.740, 0.740) | 0.000 |
| regel | 25 | 25.0 (25, 25, 25) | 1.000 (1.000, 1.000, 1.000) | 0.000 |
| alles | 100 | 88.0 (88, 88, 88) | 0.825 (0.825, 0.825, 0.825) | 0.000 |

### dunky:v0.4-q8 (takenset e-commerce-apart v5, 3 keer gemeten)

| Soort | Taken | Uitgevoerd: gemiddeld (per keer) | Kwaliteit: gemiddeld (per keer) | Verschil hoogste-laagste |
|---|---|---|---|---|
| beschrijving | 25 | 23.0 (23, 23, 23) | 0.749 (0.758, 0.744, 0.744) | 0.014 |
| route | 25 | 23.0 (23, 23, 23) | 0.920 (0.920, 0.920, 0.920) | 0.000 |
| gereedschap | 25 | 20.0 (20, 20, 20) | 0.760 (0.760, 0.760, 0.760) | 0.000 |
| regel | 25 | 22.0 (22, 22, 22) | 0.960 (0.960, 0.960, 0.960) | 0.000 |
| alles | 100 | 88.0 (88, 88, 88) | 0.847 (0.850, 0.846, 0.846) | 0.004 |

### dunky:v0.5-q8 (takenset e-commerce-apart v5, 3 keer gemeten)

| Soort | Taken | Uitgevoerd: gemiddeld (per keer) | Kwaliteit: gemiddeld (per keer) | Verschil hoogste-laagste |
|---|---|---|---|---|
| beschrijving | 25 | 24.0 (24, 24, 24) | 0.852 (0.857, 0.849, 0.849) | 0.008 |
| route | 25 | 24.0 (24, 24, 24) | 0.960 (0.960, 0.960, 0.960) | 0.000 |
| gereedschap | 25 | 22.0 (22, 22, 22) | 0.820 (0.820, 0.820, 0.820) | 0.000 |
| regel | 25 | 24.0 (24, 24, 24) | 0.987 (0.987, 0.987, 0.987) | 0.000 |
| alles | 100 | 94.0 (94, 94, 94) | 0.905 (0.906, 0.904, 0.904) | 0.002 |

### dunky:v0.6-q8 (takenset e-commerce-apart v5, 3 keer gemeten)

| Soort | Taken | Uitgevoerd: gemiddeld (per keer) | Kwaliteit: gemiddeld (per keer) | Verschil hoogste-laagste |
|---|---|---|---|---|
| beschrijving | 25 | 23.3 (24, 23, 23) | 0.853 (0.864, 0.848, 0.848) | 0.016 |
| route | 25 | 22.0 (22, 22, 22) | 0.880 (0.880, 0.880, 0.880) | 0.000 |
| gereedschap | 25 | 22.0 (22, 22, 22) | 0.860 (0.860, 0.860, 0.860) | 0.000 |
| regel | 25 | 23.0 (23, 23, 23) | 0.973 (0.973, 0.973, 0.973) | 0.000 |
| alles | 100 | 90.3 (91, 90, 90) | 0.891 (0.894, 0.890, 0.890) | 0.004 |

### dunky:v0.7-q8 (takenset e-commerce-apart v5, 3 keer gemeten)

| Soort | Taken | Uitgevoerd: gemiddeld (per keer) | Kwaliteit: gemiddeld (per keer) | Verschil hoogste-laagste |
|---|---|---|---|---|
| beschrijving | 25 | 25.0 (25, 25, 25) | 0.925 (0.925, 0.925, 0.925) | 0.000 |
| route | 25 | 19.0 (19, 19, 19) | 0.760 (0.760, 0.760, 0.760) | 0.000 |
| gereedschap | 25 | 21.0 (21, 21, 21) | 0.800 (0.800, 0.800, 0.800) | 0.000 |
| regel | 25 | 23.0 (23, 23, 23) | 0.973 (0.973, 0.973, 0.973) | 0.000 |
| alles | 100 | 88.0 (88, 88, 88) | 0.864 (0.865, 0.864, 0.864) | 0.001 |

