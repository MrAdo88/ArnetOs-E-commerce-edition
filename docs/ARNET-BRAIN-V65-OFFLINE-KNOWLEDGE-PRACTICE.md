# ARNET Brain V65 — oefenen met publieke kennis, zonder AI-tokens

**Gestapelde Draft op PR #208 (V64); geen merge, Ready of deployment.**

## Gebouwd voor eindgebruikers

Naast de bestaande publieke kenniskluis en offline Vraag & Antwoord
verschijnt **Test je kennis / Practice your knowledge** in
**Bronnen zoeken → ARNET Brain**.

- 12 vaste oefenvragen in het Nederlands en Engels over de bestaande
  openbare, lokaal ingebouwde kennis: drie voor rekenen, biologie,
  natuurwetenschap en technologie.
- Keuze tussen alle onderwerpen en vier categorieën. Oefenen gaat met
  drie antwoordknoppen, direct zichtbare feedback, een letterlijke
  uitleg uit de reeds meegeleverde publieke kenniscatalogus, een
  teller per vraag en een eindscore. Herstarten werkt zonder aanmelden.
- Bij een taalwissel of categoriewissel begint de sessie opnieuw; een
  oud antwoord hoort niet bij een nieuwe vraag.
- De sessiescore is **uitsluitend React-geheugen**. Er wordt niets
  naar een server gestuurd en er wordt geen account-, quiz- of
  persoonlijke gebruikershistorie opgeslagen.
- De uitleg vermeldt expliciet dat het om meegeleverde ARNET-basiskennis
  gaat en niet om onafhankelijk gecontroleerde, levende bronnen.

## Gebouwde techniek

- 12 handmatig opgestelde, statische tweetalige quizkaarten in
  `crates/arnet-core/data/brain-public-practice-v65.json`.
- Rust `arnet_core::brain_practice::public_practice_questions` leest
  uitsluitend meegecompileerde JSON. De inhoud is vormgevalideerd:
  maximaal honderd unieke quiz-IDs, exact drie verschillende opties,
  begrensde tekst, geen stuurtekens, geldige antwoordindex.
- Elk quizonderwerp moet aantoonbaar bestaan in de onveranderlijke
  20-onderwerpen catalogus. De feedbackuitleg is **niet** door het
  quizbestand te vervangen, maar wordt uit de bestaande openbare
  kennisbundel gehaald.
- Tauri `brain_practice`, TypeScript `Backend.brainPractice`,
  dezelfde JSON-catalogus in de mockbackend en een toegankelijke
  React-component `PublicKnowledgePractice`.
- API kan alleen `nl`, `en` en de vier publieke rubrieken teruggeven.
  Geen privéagentgeheugen, SQLite-mutaties, signed-public-cache,
  provider-routing, modeldownload, netwerk- of betaalde API-aanroep.
- Rust-, Vitest- en React-tests voor taal en rubriek, correcte
  antwoorden, foutfeedback, score, dubbelklikpreventie, reset,
  herstart en behoud van de publieke bronvertrouwensgrens.

## Niet geïmplementeerd of niet bewezen

Deze oefening heeft 12 vaste vragen en geen gepersonaliseerd
adaptief onderwijs, interactieve generatieve tutor, leerprofiel,
gedeelde cloudkennisdatabase of volledige encyclopedie.
Kennisfeiten en vragen zijn nog niet onafhankelijk redactioneel
gevalideerd. Meer inhoud en leerrechten verdienen een aparte fase.

GitHub CI met Rust, TypeScript en Windows 2025 / macOS 15 /
Ubuntu 24.04 test de implementatie, maar dit is nog **geen**
volledig verpakte desktop-E2E met echte Ollama, WebView en OAuth.
Onafhankelijke security review blijft noodzakelijk voor release.

**Geen merges, deployments, productie-credentials, betaalde
providers, live Supabase-datawijzigingen of andere repositories.**
