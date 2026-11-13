# ARNET Avatar Collection — fase 3A: eerste 3D-engine

**Ontwikkeling, geen release.** Gebaseerd op groen gecontroleerde fase-2 commit `e555ce56b0f170023acfa3335792ea9eacb8b31b` in PR #210.

## Werkelijk gebouwd
- Een eigen WebGL2-renderer (shader, geometrie, z-buffer, belichting, perspectief); geen nieuwe npm-afhankelijkheden of AI-API-kosten.
- Procedurale 3D-bustes met variaties in huidskleur, haar, kleding, ogen, bril, hoofddoek en accessoires, op basis van **alle 26** bestaande avatarpresets.
- Een live 3D-preview van uitsluitend de gekozen avatar in de selectie-interface. De 26 cataloguskaarten blijven lichte 2D-illustraties.
- Bij een groot agentportret (minimaal 140 px) een live WebGL2-buste wanneer een persoonlijke avatar is geselecteerd.
- Statusbeweging voor werk, wachten en rust, gebaseerd op de bestaande echte agentstatus.
- Animaties uitgezet bij `prefers-reduced-motion`, bij uitgeschakelde avataranimatie of wanneer de status geen beweging toestaat.
- Maximum 30 fps, geen GPU-redraws nodig bij statische frames, en WebGL-contextverlies of afwezigheid valt terug naar SVG.

## Grenzen van deze fase
- Dit zijn **eenvoudige eigen realtime 3D-geometrieën**, niet de fotogenieke of Fortnite-achtige premium personages uit de conceptbeelden.
- Geen gereed GLB/GLTF-pakket, rig/skelet, kledingwissel, afzonderlijke expressies, visemen, audiogestuurde lipsynchronisatie of volledige lichaamsmodellen.
- Geen wijziging aan de bestaande ARIA-portretidentiteit, database, bevoegdheden of AI-provider.
- Echte Windows/macOS/Linux WebGL-validatie en GPU-profielmeting staan nog open.

## Testen
`cd apps/command-center && npm ci && npm run typecheck && npm test && npm run build`.

De toegevoegde tests bevestigen geometrie voor exact 26 avatars, heldere statusanimatie en geldige cameramatrix. Dat is geen vervanging voor een echte screenshot-/GPU-controle op de drie systemen.

## Volgende stappen
Premium rigbare 3D-modelpipeline en vervanging van de basismeshes, kwaliteitscontrole en asset-rechten; daarna uitgebreide personalisatie en daadwerkelijke spraak/lipsynchronisatie. Alle wijzigingen op een eigen branch. Niet mergen, deployen of Ready zetten zonder toestemming.
