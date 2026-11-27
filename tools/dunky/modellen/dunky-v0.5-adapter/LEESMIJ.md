# Dunky v0.5: adapter

Dit is **geen volledig model**, maar een kleine aanvulling (LoRA-adapter, 71 MB) op het open basismodel
`Qwen/Qwen2.5-1.5B-Instruct`, revisie `989aa7980e4cf806f80c7fef2b1adb7bc71aa306` (Apache-2.0). Zonder dat
basismodel doet dit bestand niets.

- Getraind op 26-11-2026 op de processor van de cloud-ontwikkelomgeving, 2 rondes, 85 minuten.
- Verslag, instellingen en controlegetallen: `../../trainingsverslag-v0.5.json`.
- Controlegetal van `adapter_model.safetensors` (SHA-256):
  `d9365106bf110599a8ad84f2867a49d559ca3db4d6f3b031fb28619756d0c643`
- Metingen: `docs/ARNET_MODELS_PROGRESS.md` (B318, B324, B326).

**Stand: getraind en gemeten, niet uitgebracht.** Haalt de uitbrengregel op beide sets, ook met de oude meetmethode; leerde wel van voorbeelden met verzonnen beloften. Bewaard op verzoek van de founder
(B334), zodat de uitkomst van het taaloordeel later nog kan worden uitgebracht. Uitbrengen vraagt apart akkoord.

In `adapter_config.json` is alleen `base_model_name_or_path` aangepast: het was het lokale pad van de
trainingscomputer en is nu de naam van het basismodel. De gewichten zijn ongewijzigd.

Licentie: het basismodel valt onder Apache-2.0; deze adapter is daarvan afgeleid en ook Apache-2.0.
