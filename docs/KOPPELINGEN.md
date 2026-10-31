# Plan: koppelingen per editie

Status: **K1 en K7 gebouwd (31-10, B70)**. Opdracht founder: "Bouw alle belangrijke koppelingen die nodig zijn voor edities".
Elke stap hieronder is een fase; per fase meldt Claude de stand.

## Vaste regels (gelden voor elke koppeling)

- **Eerst lezen, dan pas schrijven.** Elke schrijfactie naar buiten (plaatsen, versturen, prijzen of
  voorraad wijzigen, geld uitgeven) gaat via een goedkeuring (`approvals.rs`) en staat in het logboek.
- **Sleutels alleen in de keyring** (`secrets.rs`), ingevuld door de gebruiker zelf in de app. Nooit in
  de chat, de code of het logboek.
- **Officiële API's.** Geen scraping van accounts, geen nagemaakte logins.
- **Eerlijke tests.** Elke koppeling wordt getest tegen een nagebootste server (`youtube::tests::server`
  of `ai::tests::serve`). Een echte test kan pas als de founder een eigen app of sleutel aanmaakt; dat
  staat er dan apart bij.
- **Alle drie de besturingssystemen** (B52): alleen `http::agent`, geen Linux-programma's.

## Fasen

| Fase | Koppeling | Edities | Wat de founder ervoor moet doen |
|---|---|---|---|
| **K1** ✅ | **AI-aanbieders**: Google Gemini, Mistral, OpenRouter, Groq en een eigen OpenAI-compatibel adres (LM Studio, vLLM, Azure), naast Ollama, OpenAI en Claude. "Verbinding testen" haalt de modellenlijst op (kost niets). Per agent te kiezen, met budget in tokens of euro's (bestond al, B60) | alle | Optioneel een API-sleutel bij de aanbieder aanmaken en in de app invullen |
| K2 | **E-mail en agenda**: Gmail en Outlook (Microsoft Graph) lezen en concepten maken; Google Agenda en CalDAV lezen en voorstellen. Versturen alleen na goedkeuring | Business, alle | Google Cloud-project bestaat al; voor Outlook een Microsoft-app (Entra) |
| K3 | **Meta (Instagram en Facebook)**: posts uit de contentkalender inplannen, alleen na goedkeuring per post | Marketing, E-commerce, Creators | Meta-app met toestemming `pages_manage_posts` / `instagram_content_publish` |
| K4 | **Webshop schrijven en marktplaatsen**: Shopify prijs, voorraad en product wijzigen (goedkeuring per wijziging); **bol.com** Retailer API eerst lezen (bestellingen, voorraad) | E-commerce | Shopify-app met schrijfrechten; bol.com-verkopersaccount met API-sleutel |
| K5 | **Dropshipping-leveranciers**: CJdropshipping, Printful en Printify lezen (producten, prijzen, bestelstatus) | E-commerce | Accounts en API-sleutels bij de leveranciers |
| K6 | **Advertenties lezen**: Google Ads en Merchant Center, TikTok Ads; alleen cijfers en advies | Marketing, E-commerce | Google Ads-managersaccount + developer token (wacht al); TikTok for Business |
| **K7** ✅ | **Onderzoek en onderwijs (gratis, geen sleutel)**: OpenAlex, Crossref, arXiv; export naar Anki en BibTeX (Zotero) | Education | Niets |
| K8 | **Streamen en video**: Twitch-chat modereren via de officiële API, TikTok plaatsen (code klaar, wacht op goedkeuring TikTok) | Creators, Media | Twitch-app; goedkeuring door TikTok |

Volgorde: K7 kan meteen echt getest worden (geen sleutels). K2–K6 kunnen gebouwd en nagebootst getest
worden, maar écht werken pas met de apps en sleutels van de founder.

## K1: wat is gebouwd (31-10)

- Kern `ai.rs`: lijst `COMPATIBLE` (adres + sleutelnaam per aanbieder), `compatible_with` (Chat
  Completions), `check` (modellenlijst ophalen, ook voor OpenAI en Claude). Foutmeldingen in gewone taal
  (sleutel geweigerd, tegoed op, niet bereikbaar).
- Instellingen: nieuw veld `ai_compat_url` (gecontroleerd; inlognaam/wachtwoord in het adres komen
  niet in het logboek), 5 nieuwe sleutels in de keyring. Een eigen adres mag zonder sleutel.
- Per agent te kiezen bij Agents → Instellingen (de lijst `agentconfig::PROVIDERS`).
- App: keuze bij Instellingen → AI-aanbieder, met uitleg dat opdrachten naar die aanbieder gaan,
  knop "Verbinding testen" en voorbeeldmodellen; dashboard toont de gekozen aanbieder.
- **Getest**: kerntests tegen een nagebootste server (verzoek, sleutel in de kop, zonder sleutel,
  fouten, modellenlijst, eigen adres via instellingen); Vitest (keuze, sleutel ontbreekt, eigen adres).
  **Niet getest** met echte sleutels van Gemini, Mistral, OpenRouter of Groq.

## K7: wat is gebouwd (31-10)

- Kern `onderzoek.rs`: zoeken in OpenAlex, Crossref en arXiv (gratis, zonder sleutel, alleen lezen),
  dubbele DOI's en titels één keer. Een bron die niet antwoordt stopt de zoekopdracht niet; de app
  meldt welke niet meedeed. Falen alle bronnen, dan een fout (geen lege lijst die op "niets gevonden" lijkt).
- **BibTeX** (Zotero, JabRef, LaTeX) en **Anki** (tekstbestand met tabs) in Lessen/Hand-outs; nooit
  iets overschrijven.
- **Antwoord met bronvermelding** door de Assistent: alleen de aangevinkte bronnen, verwijzingen [n];
  een verwijzing naar een bron die er niet is, of een antwoord zonder verwijzing, wordt gemeld.
- **Flashcards** uit geplakte lesstof (Assistent, JSON gecontroleerd).
- App: "Bronnen zoeken" op het dashboard van de Education-editie, naast Jouw lessen.
- **Getest**: kerntests tegen een nagebootste server; **echt** getest op 31-10 tegen de echte OpenAlex,
  Crossref en arXiv (`cargo test -- --ignored echte_bronnen`: 28 bronnen, alle drie deden mee).
  Antwoord en flashcards alleen met een nagebootste AI.

