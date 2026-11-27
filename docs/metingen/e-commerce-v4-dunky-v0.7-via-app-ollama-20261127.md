# Meting e-commerce v4 (77 taken): Dunky v0.7 toegevoegd zoals de app het doet (B341)

27-11-2026, cloud-ontwikkelomgeving, alleen processor, Ollama 0.40.17, temperatuur 0, met opwarmen, drie keer.
Het model `dunky:v0.7` is aangemaakt met `ollama_beheer::eigen_model_toevoegen` (dezelfde functie als de knop in de
app), uit het bestand `dunky-v0.7-q8_0.gguf` met controlegetal `44da71b1…2084e0`, via `/api/blobs` en `/api/create`.
Doel: controleren dat dit hetzelfde model is als het gemeten `dunky:v0.7-q8` (B326, B333).

Uitkomst: precies gelijk aan v0.7 in `e-commerce-v4-dunky-v0.8-herhaald-ollama-20261126.md` (alles 74 van 77,
beschrijvingen 0,937), elke keer.

De score volgt vaste regels en beoordeelt geen taal.

### dunky:v0.7 (takenset e-commerce v4, 3 keer gemeten)

| Soort | Taken | Uitgevoerd: gemiddeld (per keer) | Kwaliteit: gemiddeld (per keer) | Verschil hoogste-laagste |
|---|---|---|---|---|
| beschrijving | 20 | 20.0 (20, 20, 20) | 0.937 (0.937, 0.937, 0.937) | 0.000 |
| route | 15 | 12.0 (12, 12, 12) | 0.800 (0.800, 0.800, 0.800) | 0.000 |
| gereedschap | 30 | 30.0 (30, 30, 30) | 1.000 (1.000, 1.000, 1.000) | 0.000 |
| regel | 12 | 12.0 (12, 12, 12) | 1.000 (1.000, 1.000, 1.000) | 0.000 |
| alles | 77 | 74.0 (74, 74, 74) | 0.945 (0.945, 0.945, 0.945) | 0.000 |

Opwarmen: aan, 0 keer mislukt.
