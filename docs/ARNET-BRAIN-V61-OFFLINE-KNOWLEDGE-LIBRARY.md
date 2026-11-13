# ARNET Brain V61 — eerste bruikbare openbare kennisbibliotheek

**Gestapelde Draft op PR #204; geen release of merge.**

## Gebruikersfunctionaliteit

In het bestaande scherm **Bronnen zoeken** verschijnt een nieuw onderdeel
**ARNET Brain · algemene kennis**. Het heeft een zoekveld, resultatenkaarten,
een laadindicator, lege-resultatenmelding en duidelijke herkomstlabels.

- Zonder zoekopdracht toont ARNET de vijf **meegeleverde basisfeiten**
  over procenten, binair rekenen, fotosynthese, seizoenen en waterkringloop.
- Zoeken op bestaande sleutelwoorden werkt lokaal met hele woorden,
  hoofdletteronafhankelijk en zonder AI-/providerkosten.
- Als in een toekomstige, afzonderlijk beoordeelde versie een uitgeverssleutel
  is ingeschakeld, kan dezelfde API ook **daadwerkelijk geverifieerde**
  gesigneerde publieke cacheberichten tonen; URL, licentie, release, revisie
  en beoordelingsdatum worden zichtbaar. Zonder goedgekeurde sleutels is
  die bronlijst leeg.
- Er wordt geen privégeheugen van agents, gebruikersbestand, gesprek of
  workspace doorzocht. De zoekfunctie verandert niets aan de database.
- De bestaande onderzoeksfunctie voor externe wetenschappelijke bronnen
  blijft afzonderlijk en ongewijzigd. Dit scherm maakt ook offline zoekwerk
  zichtbaar bij alle AI-providerkeuzes.

## Technische grenzen

- Rust `brain_shared::search_knowledge` en publiek
  `brain::search_public_knowledge` leveren ten hoogste tien gestructureerde
  resultaten en valideren de zoektekst. Geen HTTP, Ollama of betaalde API.
- Tauri-opdracht `brain_search`; TypeScript `Backend.brainSearch`,
  bestaande mockbackend en React-onderdeel `PublicKnowledgePanel`.
- Relevantie: bestaande keyword-overeenkomst, **nog geen semantische
  zoekmachine, embeddings, automatische kennisvergaring of gebruikerssync**.
- Het prototype toont momenteel slechts vijf feiten. Dit is geen complete
  encyclopedie en geen gedeelde database voor alle accounts.
- Handtekeningen en herkomstlabels garanderen geen feitelijke juistheid.
  Een bronlink betekent niet dat ARNET de actuele website heeft bezocht.
- Taal van de vijf starters is momenteel Engels; de interface is Nederlands.
  Meertalige feiten zijn vervolgwerk.

## Acceptatietests

- Twee Rust-tests voor openbare zoekresultaten, hele-woordenmatch,
  controle van invoer, uitsluiting van privékennis en het afwijzen van
  ongetekende lokale cache-inhoud.
- Twee TypeScript/Vitest-tests voor dezelfde publieke demo-resultaten
  en uitzonderingen.
- Reguliere CI/TypeScript plus gerichte core/3-OS acceptatie op
  **dezelfde exacte HEAD SHA**.
- De macOS-, Windows- en Linux-runners testen de webmock en Rust-kern,
  **niet** een volledig verpakte Tauri desktopinstallatie.
- Productie-uitgeverssleutels blijven leeg en gebruikerstoestemming
  voor externe AI-aanbieders blijft ongewijzigd.

## Openstaand

Uitbreiding met betrouwbare publieke kennis, officiële bronrechten en
licenties, optionele gecentraliseerde distributie zonder privédata,
meertalige kennis, goede semantische zoekopdrachten, packaged desktop E2E,
echte provider/red-teamtests en onafhankelijke securityreview.

**Geen merge, Ready, deploy, productie-/cloudmutaties of echte AI-keys.**
