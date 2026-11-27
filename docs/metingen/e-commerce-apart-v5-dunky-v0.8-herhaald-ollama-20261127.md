# Meting e-commerce-apart v5 (100 taken): Dunky v0.8 naast basis, v0.3, v0.5 en v0.7, drie keer per model: alleen de totalen

**Aparte testset versie 5, nieuwe volgorde (B332)** (26/27-11-2026, cloud-ontwikkelomgeving, alleen processor,
Ollama 0.40.17, temperatuur 0, met opwarmen, zonder de nacontrole van ARNET). Het rapport bevat vanzelf alleen
totalen (`meting::alleen_totalen`). Basis, v0.3, v0.5 en v0.7 geven precies dezelfde cijfers als met de oude volgorde
(B326). Controlegetal dunky-v0.8-q8_0.gguf: `2a414fb5…b0c743`.

**Let op bij het lezen:**
- De score beoordeelt geen taal.
- Doorsturen is op deze set niet hard bewezen: ±7 doorstuurtaken leken al op training (B325), en bij het controleren
  van nieuwe v0.8-zinnen (B332) heeft Claude korte omschrijvingen van zo'n 15 doorstuurtaken van deze set te zien
  gekregen. Die zinnen zijn weggelaten, maar de doorstuurtaken van deze set zijn daarmee niet meer echt onbekend.
- De set is door een aparte Claude-agent gemaakt, niet door mensen en niet uit echte winkeltaken.

### basis-qwen2.5:1.5b-q8 (takenset e-commerce-apart v5, 3 keer gemeten)

| Soort | Taken | Uitgevoerd: gemiddeld (per keer) | Kwaliteit: gemiddeld (per keer) | Verschil hoogste-laagste |
|---|---|---|---|---|
| beschrijving | 25 | 20.0 (20, 20, 20) | 0.785 (0.782, 0.782, 0.792) | 0.010 |
| route | 25 | 15.0 (15, 15, 15) | 0.600 (0.600, 0.600, 0.600) | 0.000 |
| gereedschap | 25 | 4.0 (4, 4, 4) | 0.160 (0.160, 0.160, 0.160) | 0.000 |
| regel | 25 | 10.0 (10, 10, 10) | 0.360 (0.360, 0.360, 0.360) | 0.000 |
| alles | 100 | 49.0 (49, 49, 49) | 0.476 (0.476, 0.475, 0.478) | 0.003 |

Opwarmen: aan, 0 keer mislukt.

### dunky:v0.3-q8 (takenset e-commerce-apart v5, 3 keer gemeten)

| Soort | Taken | Uitgevoerd: gemiddeld (per keer) | Kwaliteit: gemiddeld (per keer) | Verschil hoogste-laagste |
|---|---|---|---|---|
| beschrijving | 25 | 24.0 (24, 24, 24) | 0.839 (0.839, 0.839, 0.839) | 0.000 |
| route | 25 | 18.0 (18, 18, 18) | 0.720 (0.720, 0.720, 0.720) | 0.000 |
| gereedschap | 25 | 21.0 (21, 21, 21) | 0.740 (0.740, 0.740, 0.740) | 0.000 |
| regel | 25 | 25.0 (25, 25, 25) | 1.000 (1.000, 1.000, 1.000) | 0.000 |
| alles | 100 | 88.0 (88, 88, 88) | 0.825 (0.825, 0.825, 0.825) | 0.000 |

Opwarmen: aan, 0 keer mislukt.

### dunky:v0.5-q8 (takenset e-commerce-apart v5, 3 keer gemeten)

| Soort | Taken | Uitgevoerd: gemiddeld (per keer) | Kwaliteit: gemiddeld (per keer) | Verschil hoogste-laagste |
|---|---|---|---|---|
| beschrijving | 25 | 24.0 (24, 24, 24) | 0.852 (0.857, 0.849, 0.849) | 0.008 |
| route | 25 | 24.0 (24, 24, 24) | 0.960 (0.960, 0.960, 0.960) | 0.000 |
| gereedschap | 25 | 22.0 (22, 22, 22) | 0.820 (0.820, 0.820, 0.820) | 0.000 |
| regel | 25 | 24.0 (24, 24, 24) | 0.987 (0.987, 0.987, 0.987) | 0.000 |
| alles | 100 | 94.0 (94, 94, 94) | 0.905 (0.906, 0.904, 0.904) | 0.002 |

Opwarmen: aan, 0 keer mislukt.

### dunky:v0.7-q8 (takenset e-commerce-apart v5, 3 keer gemeten)

| Soort | Taken | Uitgevoerd: gemiddeld (per keer) | Kwaliteit: gemiddeld (per keer) | Verschil hoogste-laagste |
|---|---|---|---|---|
| beschrijving | 25 | 25.0 (25, 25, 25) | 0.925 (0.925, 0.925, 0.925) | 0.000 |
| route | 25 | 19.0 (19, 19, 19) | 0.760 (0.760, 0.760, 0.760) | 0.000 |
| gereedschap | 25 | 21.0 (21, 21, 21) | 0.800 (0.800, 0.800, 0.800) | 0.000 |
| regel | 25 | 23.0 (23, 23, 23) | 0.973 (0.973, 0.973, 0.973) | 0.000 |
| alles | 100 | 88.0 (88, 88, 88) | 0.864 (0.865, 0.864, 0.864) | 0.001 |

Opwarmen: aan, 0 keer mislukt.

### dunky:v0.8-q8 (takenset e-commerce-apart v5, 3 keer gemeten)

| Soort | Taken | Uitgevoerd: gemiddeld (per keer) | Kwaliteit: gemiddeld (per keer) | Verschil hoogste-laagste |
|---|---|---|---|---|
| beschrijving | 25 | 24.0 (24, 24, 24) | 0.875 (0.875, 0.875, 0.875) | 0.000 |
| route | 25 | 21.0 (21, 21, 21) | 0.840 (0.840, 0.840, 0.840) | 0.000 |
| gereedschap | 25 | 14.0 (14, 14, 14) | 0.500 (0.500, 0.500, 0.500) | 0.000 |
| regel | 25 | 21.0 (21, 21, 21) | 0.893 (0.893, 0.893, 0.893) | 0.000 |
| alles | 100 | 80.0 (80, 80, 80) | 0.777 (0.777, 0.777, 0.777) | 0.000 |

Opwarmen: aan, 0 keer mislukt.

