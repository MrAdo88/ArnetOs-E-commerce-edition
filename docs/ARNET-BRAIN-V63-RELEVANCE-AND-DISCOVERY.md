# ARNET Brain V63 — relevanter offline zoeken en verwante onderwerpen

**Gestapelde Draft op PR #206 (V62). Geen merge/Ready/deployment.**

## Tastbare gebruikersfunctionaliteit

- Zoekresultaten verschijnen op **trefwoordrelevantie** in plaats van een
  onverklaarde volgorde. Titels krijgen meer gewicht dan alternatieve
  trefwoorden, die weer sterker wegen dan toevallige woorden in een uitleg.
  Twee passende trefwoorden versterken elkaar.
- Vragen in het Nederlands of Engels zoals 'Wat is fotosynthese?' en
  'How does electricity work?' negeren veelvoorkomende stopwoorden en
  tonen de best passende onderwerpen.
- Bij **verkorte zoekwoorden** (minstens vier letters) kan een passend
  onderwerp verschijnen, bijvoorbeeld `photosyn` of `algoritm`.
  Er is **geen** onbegrensde fuzzy- of substringzoekfunctie; `binarytree`
  mag niet zomaar het item `binary` vinden.
- Bij geen overeenkomst toont de interface voorbeelden die direct
  een lokale zoekopdracht uitvoeren (geen internet of AI-verzoek).
- Elke kenniscard heeft **Ontdek meer over [rubriek]**. Dit opent
  gerelateerde onderwerpen in dezelfde categorie zonder netwerkverzoek.
  Een statusregel geeft aan dat de beste trefwoordovereenkomst bovenaan staat.
- Bestaande taalkeuze, categorieën, 20 artikelen en 'Toon meer' blijven.

## Techniek en vertrouwen

- In `arnet-core/src/brain_shared.rs` gebruikt alleen de
  **gebruikersgerichte offline zoekfunctie** een deterministische score.
  De bestaande /brain-instructiegrens, maximaal drie modelnotities,
  provider-toestemming en budgetlimieten blijven intact.
- De TypeScript-demo gebruikt dezelfde scorevoorkeursvolgorde in
  `src/lib/brain-search.ts`, met extra Vitest-tests voor beide talen.
- Alleen al eerder onafhankelijk geverifieerde Ed25519-gegevens en
  checkpoint-bevestigde openbare cache-items komen in aanmerking.
  Sorteren is geen nieuw vertrouwensbewijs: gesigneerde kennis is niet
  automatisch waar. De ingebouwde catalogus en de database worden niet
  gewijzigd door zoeken.
- Geen AI-tokens, API-credits, internetsearch, key-provisioning, privédata
  of productiemutaties. De 20 ingebouwde artikelen blijven de enige
  algemene kennis totdat een afzonderlijk reviewed distributiepad bestaat.

## Acceptatiegrenzen

CI/Rust + frontend en drie OS-runners (Windows, macOS, Ubuntu) moeten
dezelfde actuele commit testen. Native runner-smoke is **geen**
uitgebreide packaged desktop-E2E. Onafhankelijke beveiligingsreview en
praktijkvalidatie met echte modellen blijven nodig voor release.

Dit is trefwoordrangschikking, geen semantische vectorzoekmachine,
geen wereldwijde kennissync en geen gepersonaliseerde leerengine.
