# ARNET LLM fase 5C — releasevalidatie

De dedicated workflow .github/workflows/arnet-llm-phase5c-release-gate.yml draait uitsluitend op de geïsoleerde releasevalidatiebranch of via handmatige dispatch. Hij maakt GEEN release, tag, deployment, updatekanaal of merge.

## Bewijsvereisten
- Exacte commit SHA; gerichte UI-typecheck en unit tests op Windows, macOS en Linux.
- Windows x64 en Apple Silicon: officiële llama.cpp b12038 archieven plus echte GGUF met vaste SHA-256, telkens minimaal drie aparte native subprocess-inferenties en drie offline-agenttaken in dezelfde workflowrun. Iedere crash is FAIL.
- Windows NSIS, macOS ARM64 DMG, Linux DEB en AppImage: echte Tauri installer bouwen, installeren, starten met actieve noodstop, levende runtime heartbeat en native screenshot.
- Bewijs: screenshots, runtime.json, logs en checksums; GitHub Actions bewaart artifacts vijf dagen.

## Grenzen en besluit
Een groene hosted-runner workflow is NIET hetzelfde als fysieke gebruikersacceptatie: geen langdurige Windows-stabiliteitstest, fysieke touchpadtest, live OAuth, code signing/notarization, macOS Intel-inferentie, GPU/Metal, volledige interactieve agentinterface of native Linux ARNET LLM installatie.
De eerdere Windows native heap-crash 0xc0000374 blijft een stabiliteitsrisico zelfs als drie opeenvolgende herhalingen groen zijn.
GO voor beperkte interne CPU-preview vereist volledige groene release-gate plus menselijke controle van UI/installer en veiligheidsbeleid.
NO-GO voor brede publieke cross-platform release zolang ontbrekende platforms, echte metering, fysieke duurtests en ondertekening niet aantoonbaar zijn gevalideerd.
Dit document beschrijft de gate, niet de nog onbekende uitkomst.
