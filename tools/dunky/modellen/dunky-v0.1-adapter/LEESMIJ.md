# Dunky v0.1: adapter

Dit is **geen volledig model**, maar een kleine aanvulling (LoRA-adapter, 74 MB) op het open basismodel
`Qwen/Qwen2.5-1.5B-Instruct`, revisie `989aa7980e4cf806f80c7fef2b1adb7bc71aa306` (Apache-2.0). Zonder dat
basismodel doet dit bestand niets.

- Getraind op 25-11-2026 op de processor van de cloud-ontwikkelomgeving, 2 rondes, 91 minuten.
- Verslag, instellingen en controlegetallen: `../../trainingsverslag-v0.1.json`.
- Controlegetal van `adapter_model.safetensors` (SHA-256):
  `fabcd8f19c54d6d4b1f6d6d196aafe2ebab8b5f76a43a718b4bc3938d00748b5`
- Meting tegen het basismodel: `docs/metingen/e-commerce-v4-dunky-v0.1-20261125.md`.

**Stand: getraind en gemeten, niet uitgebracht.** Niet gebruiken in de app voordat het in Ollama gemeten is.

In `adapter_config.json` is alleen `base_model_name_or_path` aangepast: het was het lokale pad van de
trainingscomputer en is nu de naam van het basismodel. De gewichten zijn ongewijzigd.

Licentie: het basismodel valt onder Apache-2.0; deze adapter is daarvan afgeleid en ook Apache-2.0.
