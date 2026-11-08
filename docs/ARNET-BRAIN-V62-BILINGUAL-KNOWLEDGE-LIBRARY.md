# ARNET Brain V62 — meertalige offline kennis en ontdekbare categorieën

**Gestapelde Draft op PR #205 (V61). Geen productierelease, merge of Ready.**

## Wat gebruikers krijgen

- **20 lokaal meegeleverde openbare kennisonderwerpen** in plaats van vijf:
  rekenen (procenten, breuken, gemiddelden, priemgetallen, kansberekening,
  driehoeken, binaire getallen), natuurwetenschap (seizoenen, waterkringloop,
  zwaartekracht, aggregatietoestanden, stroomkringen, behoud van energie,
  planeten), biologie (fotosynthese, cellen, ecosystemen) en technologie
  (algoritmen, versleuteling, computers).
- **Nederlands of Engels**, zowel titel als uitleg. De interface begint in
  het Nederlands; het oorspronkelijke Engelse zoek-API-formaat blijft geldig.
- **Rubrieken en tonen van meer resultaten** in het bestaande
  ARNET Brain-blok op de pagina *Bronnen zoeken*. Eerst acht kaarten en
  vervolgens telkens acht extra. Categorieën filteren lokaal en vragen
  geen internetverbinding.
- **Offline lokaal zoeken met meerdere herkenbare zoekwoorden**. De
  bestaande `/brain`-route kan ook de vijftien nieuwe kennisonderwerpen
  als informatiebron gebruiken via elke gekozen AI-provider. De bestaande
  bevestiging voor externe providers en budgetlimieten blijven intact.

## Implementatie

De enige inhoudsbron is
`crates/arnet-core/data/brain-public-knowledge-v62.json`. Rust neemt de
JSON met `include_str!` op in de binary en valideert de inhoud eenmalig.
De TypeScript mockbackend importeert dezelfde catalogus. De originele
vijf V47-feiten blijven afzonderlijk verankerd in het programma; een
afwijkende Engelstalige tekst of afwijkende zoekwoorden voor die feiten
veroorzaakt een fout in plaats van een stille overschrijving.

De 20 gebundelde items zijn **geen door een externe uitgever
onafhankelijk geverifieerde bronnen**. De interface noemt ze ingebouwde
basiskennis en toont daarom geen fictieve bron-URL of reviewdatum.
De uitgeverssleutels voor externe kennis blijven productiematig leeg.
In een toekomstige aparte fase kan ondertekende publieke kennis worden
toegevoegd, onder dezelfde bestaande handtekening-, checkpoint- en
bronveiligheidsregels.

Alle antwoorden blijven in het apparaat totdat de gebruiker zelf
een expliciete AI-vraag aan een provider stuurt. De offline zoekfunctie
kost geen AI-tokens en leest geen privé-account-, workspace- of
agentgeheugen.

## Test- en releasegrenzen

- Nederlandstalige en Engelstalige resultaten, rubrieken en aantallen,
  hele-woordzoekopdrachten, ongeldige taal/invoer en scheiding van
  persoonlijke gegevens zijn via Rust- en TypeScript-tests gecontroleerd.
- De Windows 2025, macOS 15 en Ubuntu 24.04 mock-integratie- en
  core-Rust-tests moeten groen zijn op dezelfde exacte HEAD SHA.
- **Nog niet gebouwd:** grote encyclopedie, online publicatie-/syncserver,
  semantische embeddings, automatische webcrawling, kennislicentie-pipeline,
  bijkomende talen of publiek gedeelde gebruikersdata.
- **Nog vereist voor release:** echte desktoppakket-E2E, onafhankelijk
  securityreview, reële AI-model/prompt-injection-evaluatie en controles
  op de feitelijke kwaliteit van uitbreidingscontent.

Geen merges, productiesleutels, betaalde AI-calls, live Supabase-mutaties,
deployments of wijzigingen aan andere repositories.
