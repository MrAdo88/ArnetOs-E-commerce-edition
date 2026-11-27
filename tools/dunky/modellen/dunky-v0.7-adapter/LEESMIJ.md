# Dunky v0.7: adapter

Dit is **geen volledig model**, maar een kleine aanvulling (LoRA-adapter, 71 MB) op het open basismodel
`Qwen/Qwen2.5-1.5B-Instruct`, revisie `989aa7980e4cf806f80c7fef2b1adb7bc71aa306` (Apache-2.0). Zonder dat
basismodel doet dit bestand niets.

- Getraind op 26-11-2026 op de processor van de cloud-ontwikkelomgeving, 2 rondes, 66 minuten.
- Verslag, instellingen en controlegetallen: `../../trainingsverslag-v0.7.json`.
- Controlegetal van `adapter_model.safetensors` (SHA-256):
  `0e79b90db2171895c8c198dcfe7a4d844178b84d1a9041c7c9ad29a08caf6bb0`
- Metingen: `docs/ARNET_MODELS_PROGRESS.md` (B326, B332).

**Stand: getraind en gemeten, niet uitgebracht.** Haalt de uitbrengregel op beide sets met de nieuwe meetmethode, met de grootste voorsprong bij beschrijvingen; zwakker in doorsturen. Bewaard op verzoek van de founder
(B334), zodat de uitkomst van het taaloordeel later nog kan worden uitgebracht. Uitbrengen vraagt apart akkoord.

In `adapter_config.json` is alleen `base_model_name_or_path` aangepast: het was het lokale pad van de
trainingscomputer en is nu de naam van het basismodel. De gewichten zijn ongewijzigd.

Licentie: het basismodel valt onder Apache-2.0; deze adapter is daarvan afgeleid en ook Apache-2.0.
