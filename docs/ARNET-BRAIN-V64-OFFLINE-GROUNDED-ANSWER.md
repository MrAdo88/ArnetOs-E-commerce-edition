# ARNET Brain V64 — offline Vraag & Antwoord met bestaande openbare kennis

**Alleen Draft, gestapeld op PR #207. Geen merge, Ready, deployment of productiesleutels.**

## Wat er nu voor de gebruiker werkt

Het onderdeel **ARNET Brain · algemene kennis** in *Bronnen zoeken* heeft
nu ook **Stel een vraag aan ARNET Brain**.

- De gebruiker voert een vraag in (maximaal 200 tekens) in het Nederlands
  of Engels en klikt op *Toon kennisfragment*.
- ARNET selecteert één sterk passend kennisitem uit de bestaande
  publieke, offline bibliotheek. Het resultaat toont de al aanwezige
  **letterlijke uitleg**, titel, categorie en juiste herkomst.
- De interface waarschuwt duidelijk dat het een **bestaand
  kennisfragment** is, geen door AI gegenereerd antwoord, en dat het
  de precieze vraag mogelijk niet volledig beantwoordt.
- Bij geen voldoende sterk passend item verschijnt een duidelijke
  ontbrekende-kennisstatus. Er wordt **geen antwoord bedacht** en
  er is geen automatische betaalde/cloud-fallback.
- Het wijzigen van de vraag verwijdert verouderde resultaten; trage
  antwoorden worden met een request-ID genegeerd.
- Er wordt niet gescand op andere documenten, persoonlijke gesprekken
  of agentgeheugens. De vragen worden uitsluitend lokaal gezocht en
  niet opgeslagen of naar de cloud verstuurd.

## Implementatie

- `brain_shared::answer_knowledge_localized` hergebruikt de
  relevance-ranked publieke zoekfunctie, na V50–V63-hierkomstcontroles.
  De geselecteerde hit moet bovendien een titel- of trefwoordovereenkomst
  hebben (inclusief begrensde prefix-match). Een toevallig woord
  in een verklarende alinea is onvoldoende voor een vraagantwoord.
- `brain::answer_public_question` accepteert geen lege vraag en geeft
  `Option<KnowledgeHit>` terug. Geen AI-model, geprivilegieerde acties,
  netwerkverzoeken of wijzigingen aan de database.
- Tauri-opdracht `brain_answer`, getypeerde `Backend.brainAnswer`,
  React-component `PublicKnowledgeAnswer` en mockimplementatie
  gebruiken dezelfde zichtbare output en strikte selectiecriteria.
- De interface bewaart geen privé-informatie; de demo toont nooit
  fictieve signed-cachebronnen. Externe URL's bij daadwerkelijk
  goedgekeurde publieke notities worden alleen als tekst gepresenteerd,
  niet geopend bij het stellen van de vraag.
- De aparte `/brain`-AI-aanroep, expliciete provider-toestemming en
  limieten voor betaalde modellen blijven ongewijzigd.

## Acceptatie en grenzen

- Rust-tests: Nederlandse/Engelse letterlijke selectie, leeg/niet
  passend, ongeldige invoer en uitlegmatches die worden geweigerd.
- Vitest: gelijkheid van demo-antwoord en openbare kenniszoekresultaten,
  onbekende vragen, control-input en meertaligheid.
- React-tests: werkelijk invoeren van een vraag, tonen van bronlabel,
  geen-matchstatus, lege vraag en verwijderen van verouderde output.
- Reguliere CI + Windows 2025/macOS 15/Ubuntu 24.04 core/frontend
  acceptatie moet op dezelfde actuele head geslaagd zijn.
- De huidige ingebouwde bibliotheek bevat **20 onderwerpen**,
  geen volledige encyclopedie. Dit is een zoekgestuurde
  kennisfragmentfunctie, geen echte generatieve Q&A en geen garantie
  van feitelijke waarheid. Ook een correct ondertekende bron kan
  inhoudelijk fout zijn.
- Productierelease vereist onafhankelijk feiten- en securityreview,
  echte verpakte desktop-E2E en aanvullende model-evaluatie. Geen
  externe uitgeverssleutels of live centrale kennissynchronisatie.

Geen merges, publicaties, live Supabase-wijzigingen, betaalde
AI-calls of wijzigingen buiten de E-commerce repository.
