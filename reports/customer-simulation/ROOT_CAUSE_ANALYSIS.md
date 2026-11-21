# Oorzakenonderzoek

Per fout: wat de echte oorzaak is, waar die in de code zit en wat de structurele oplossing is.
Elke conclusie is onderbouwd met code, een logregel of een test die het gedrag laat zien.

## CORE-001: de agentdienst bevriest als de sleutelkluis niet antwoordt

- **Bewijs.** `runtime.json` bleef op `last_tick 01:37:25Z` staan (meer dan 6 minuten; normaal elke 15 seconden).
  De zijbalk toonde "Systeem niet actief". Een momentopname van de draden van de app
  (`bewijs/CORE-001-agentdienst-vast-stack.txt`) laat zien waar de dienst stilstond:
  `runtime::tick` → `runtime::run` (runtime.rs:373) → `voorraadsync::refresh_channels` (239) →
  `woo::is_configured` (woo.rs:64) → `secrets::get` (secrets.rs:185) → `keyring get_password` →
  `dbus_secret_service execute_prompt`.
- **Oorzaak.** `secrets::get` leest de sleutelkluis zonder tijdslimiet. Is de kluis vergrendeld, dan wacht de
  Linux-kluis eindeloos op een wachtwoordvenster. Omdat de agentdienst bij elke tik sleutels leest, staat dan
  alles stil: agents, automatiseringen en goedkeuringen. Herstel kwam alleen door de app opnieuw te starten.
- **In het echt.** Een vergrendelde sleutelkluis komt voor bij automatisch inloggen op Linux, of als het
  wachtwoordvenster wordt weggeklikt of onder een ander venster ligt.
- **Oplossing (gedaan).** Elke aanroep op de sleutelkluis loopt nu in een eigen draad met een limiet (lezen
  20 s, opslaan en verwijderen 90 s). Geen antwoord: een nette melding, en de rest van ARNET loopt door. Zolang
  de kluis hangt, falen nieuwe aanroepen direct; antwoordt hij weer, dan werkt alles vanzelf.
- **Bredere les.** Dit is een architectuurpunt: de agentdienst doet in één lus werk dat van buiten kan blijven
  hangen. Aanbevolen vervolg: per onderdeel van de tik een eigen tijdslimiet en een regel in het scherm
  "Systeem" die zegt wát er hapert (nu staat er alleen "niet actief").

## CORE-002: statusbalk zegt "Nog geen API-sleutel ingesteld" terwijl de sleutel is opgeslagen

- **Oorzaak.** `useAiStatus` (`apps/command-center/src/pages/Dashboard.tsx`) las de stand van de sleutels
  één keer bij het starten. De balk bovenin en het ARIA-paneel blijven altijd in beeld en lazen dus nooit
  opnieuw.
- **Oplossing (gedaan).** Opslaan of verwijderen van een sleutel geeft nu een melding binnen de interface
  (`src/lib/events.ts`); `useAiStatus` luistert daarnaar en leest opnieuw. De melding wordt op één plek
  verstuurd (de koppeling met de kern in `api.ts`), dus het werkt voor alle schermen die sleutels opslaan.

## UX-003: teamvoorstel in de wizard vraagt een extra klik

- **Oorzaak.** `Onboarding.tsx`: het voorstel werd alleen getoond; pas de knop "Gebruik dit voorstel" vulde
  het team. "Verder" controleerde alleen of het team leeg was. De foutmelding bleef daarna ook staan.
- **Oplossing (gedaan).** "Verder" neemt het getoonde voorstel over; de foutmelding verdwijnt zodra er een
  team is.

## UX-005: uitkomst van "Verbinding testen" buiten beeld

- **Oorzaak.** De uitkomst werd alleen aan de modelkiezer gegeven, die boven de knop staat.
- **Oplossing (gedaan).** Dezelfde uitkomst staat nu ook direct onder de knop.

## HONEST-001: voorbeeldcijfers zonder label bij het getal

- **Oorzaak.** `Home.tsx`: het label "Demo" stond alleen in de begroeting bovenaan. De kaarten Omzet,
  Bestellingen en Conversie en de grafiek kregen de voorbeeldcijfers zonder eigen label.
- **Oplossing (gedaan).** Elk voorbeeldcijfer en de grafiek dragen het label "Voorbeeld". De teller
  "Automatiseringen" is echt en krijgt het label niet.

## ARIA-002: dubbele, lange foutregel als er geen AI is

- **Oorzaak.** `assistent.rs` plakte de technische reden van de modelkeuze (`modelregister.rs`) achter
  "Het lukte me nu niet om te antwoorden", inclusief de algemene tip. Dat gaf twee keer dezelfde uitleg.
- **Oplossing (gedaan).** Als er helemaal geen AI gekoppeld is, zegt ARIA dat in één zin, met de plek waar je
  het regelt en de opdracht "Open instellingen" die ook zonder AI werkt. In het Nederlands, Engels en Arabisch.

## ARIA-004: te groot model aangeraden

- **Oorzaak.** `ollama_beheer::recommend` koos "het grootste model dat in het geheugen past", zonder te
  kijken of er een videokaart is. Met 16 GB werkgeheugen en geen videokaart werd dat het 14b-model.
- **Oplossing (gedaan).** Zonder videokaart is de aanrader hooguit een middelgroot model (7b). Grotere
  modellen blijven kiesbaar.

## INT-001: kopjes "bol.com" en "WooCommerce" onzichtbaar

- **Oorzaak.** Bij het inklapbaar maken van Instellingen (B220) verbergt een opmaakregel de kop van elke
  kaart in een blok, omdat de blokkop die al toont. Het blok "Webshop" heeft drie kaarten; ook de koppen van
  de tweede en derde verdwenen.
- **Oplossing (gedaan).** Alleen de kop van de eerste kaart wordt verborgen. Zoeken op "bol" of
  "woocommerce" vindt het blok nu ook.

## WOO-001: winkeladres als wachtwoordveld

- **Oorzaak.** Het adres wordt in de sleutelkluis bewaard en gebruikte daarom hetzelfde invulveld als een
  geheime sleutel.
- **Oplossing (gedaan).** Het veld is leesbaar tijdens het typen, met een voorbeeld (`https://jouwwinkel.nl`).

## Nog niet opgelost: oorzaken en richting

| Fout | Oorzaak | Richting |
|---|---|---|
| ARIA-001: zonder AI geen enkel antwoord | Elke vraag gaat via het AI-model, ook vragen waarvan het antwoord gewoon in de database staat (taken, goedkeuringen, koppelstatus) | ARIA een vaste set antwoorden zonder AI geven voor status- en hulpvragen, binnen het ene brein (B208), plus een knop naar de juiste instelling. Vraagt een ontwerpbesluit |
| SHOPIFY-001: koppelen vraagt ontwikkelaarsstappen | De koppeling werkt met een eigen app per winkel (Client-ID en secret) | Een ARNET-app in de Shopify App Store met "Inloggen met Shopify" (OAuth). Vraagt een Shopify Partner-account van de founder. Tot die tijd: een stappenhulp met plaatjes in de app |
| META-001: alleen lezen | Bewuste keuze (veilig), maar campagnes maken of pauzeren kan dus niet vanuit ARNET | Schrijfacties achter een goedkeuring, na jouw besluit |
| UX-006: gespreksvak één regel hoog | `styles.css`: het bovenste deel van het paneel houdt minstens 294 px (jouw keuze van 19-11: Praat-knop altijd zichtbaar), het gesprek krijgt 30% van de hoogte. Bij 1440×900 met grote tekst blijft er 34 px voor het gesprek over | Op lage schermen het tweede personage inklappen of het bovenste deel laten scrollen met de Praat-knop vast. Raakt jouw eerdere keuze, dus eerst overleggen |
| UX-007: voorbeeldvoorstellen blijven komen | De demo-modus maakt doorlopend voorbeeldtaken en voorbeeldvoorstellen, ook nadat de klant de wizard heeft afgerond | Na de wizard de demo-modus uitzetten of beperken tot één voorbeeld. Productbesluit |
| UX-004: naam en tellingen kloppen even niet na de wizard | De zijbalk leest werkruimte en agents niet opnieuw als de wizard klaar is | Na "Start mijn team" de gedeelde gegevens opnieuw laden |
| AUTO-001: briefing een uur later dan de wizard zei | In de testomgeving verschilde de tijdzone van het scherm (Amsterdam) van die van het systeem (UTC). Op een gewone computer zijn die gelijk. Geen fout in het product | Voor de zekerheid: de wizard de tijdzone laten tonen die de kern ook gebruikt |
