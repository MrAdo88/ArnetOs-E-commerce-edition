# Leerbank: stand, het lokale leerlogboek en het voorstel voor delen

Doel van de founder: één plek waar alles wordt bewaard waarvan ARNET Brain, ARIA en de agents kunnen
leren, zodat verbeteringen bij alle gebruikers terechtkomen.

Stand (24-11-2026, B287, B290 en B291): de leerbank bestond **deels**. Alles wat lokaal nodig is staat nu vast
(deel A), de toestemming met het opschoonfilter is er (deel B, stap 1), de tabel in Supabase is aangemaakt en
de gebruiker kan een bijdrage **met de hand** versturen (deel B, stap 3; zie 2c). Het gebruiken van de
bijdragen (export) is **niet gebouwd**.

## 1. Wat er al was (nagekeken in de code)

| Vraag | Uitkomst | Waar |
|---|---|---|
| a. Wat bewaart ARNET per opdracht? | Bestaat en heeft tests: opdracht, plan (deelopdrachten), elke stap met gereedschap, invoer, uitkomst en gelukt/mislukt, resultaat en bewijs | `work_items`, `work_steps` (`db.rs` V26, `werk.rs`) |
| | Bestaat: actielogboek (wie/wat/wanneer/waarom) als vrije tekst, niet gekoppeld aan een opdracht | `store.rs` (`actielogboek.jsonl`) |
| | Bestaat en heeft tests: lessen, verbetervoorstellen, evaluaties, groeilessen, geheugen; per agent, zonder vaste koppeling aan één opdracht | `leren.rs`, `verbetering.rs`, `evaluatie.rs`, `growth_memory.rs`, `geheugen.rs` |
| | Bestaat en heeft tests: verbruik per agent per dag (geen opdracht) en de laatste modelkeuze per agent (één regel, wordt overschreven) | `ai_usage`, `ai_model_choices` |
| b. Staat alles vast om van te leren? | Vraag, plan, gereedschap, resultaat, controle en fout: ja. **Ontbrak:** het oordeel van de gebruiker, en het AI-model per stap (stond alleen als losse tekst, afgeleid van de laatste keuze per agent) | `werk.rs` |
| c. Wat doet Supabase? | Alleen inloggen en lezen van lidmaatschappen. Er gaat verder niets van de computer naar Supabase. Back-up bestaat als versleuteld bestand op de eigen computer; synchronisatie is niet gebouwd | `account.rs`, `backup.rs` |
| d. Gegevens van meerdere gebruikers samenbrengen? | Ontbreekt. Er is alleen de omgekeerde richting (centrale kennis naar gebruikers, offline), en die accepteert nog niets omdat er geen vertrouwde uitgever is ingesteld | `brain_shared.rs`, `brain_sync.rs` |
| e. Toestemming en filter? | Toestemming bestaat alleen voor een **lokaal** trainingsbestand (standaard uit). Het filter haalt weg: sleutels en wachtwoorden, e-mailadressen, telefoonnummers, IBAN's en kaartnummers. **Niet:** namen, adressen en bestelnummers | `store.rs` (`training_toestemming`), `gevoelig.rs`, `werkverslag.rs` |

## 2. Wat er nu bij is gekomen: het lokale leerlogboek (deel A, B287)

Geen nieuwe module en geen tweede geheugen (B208): de bestaande tabellen zijn uitgebreid (database V72).

- **Per stap het AI-model.** `work_steps.provider` en `work_steps.model`: de aanbieder en het model waarvan
  het antwoord tot die stap leidde. Dit komt rechtstreeks uit de AI-aanroep zelf, niet meer uit "de laatste
  keuze van de agent". Stappen zonder AI-antwoord (een goedkeuring, een annulering) en stappen van vóór het
  leerlogboek hebben een leeg model.
- **Het merk "niet voor modeltraining".** Uitvoer van elke online AI-dienst krijgt dit merk
  (`werk::training_mark`). Alleen AI op de eigen computer (Ollama, ARNET LLM) krijgt het niet. Een eigen
  adres telt als online dienst, omdat ARNET de voorwaarden daarvan niet kent.
- **Het oordeel van de gebruiker.** Bij een afgeronde hoofdopdracht: goed of niet goed, met een korte
  toelichting (`work_items.user_rating`, `user_feedback`, `rated_at`; `werk::rate`). In de app: Agents →
  Werkstromen → de opdracht openklikken. Een nieuw oordeel vervangt het vorige; het staat in het actielogboek.
- **Geen sleutels of wachtwoorden.** Een toelichting waarin een sleutel of wachtwoord lijkt te staan wordt
  geweigerd. Het leerlogboek lees je via het werkverslag (`werkverslag.rs`), dat sleutels, e-mailadressen,
  telefoonnummers, IBAN's en kaartnummers afschermt.
- **Het trainingsbestand houdt zich eraan.** `werkverslag::export_training` slaat een opdracht over als een
  stap het merk draagt of als onbekend is welk model het werk deed, en zegt hoeveel er zijn overgeslagen.

Wat het leerlogboek per opdracht bevat (werkverslag versie 2): doel, plan, per stap het gereedschap met invoer
en uitkomst, gelukt of mislukt, aanbieder, model en merk; het resultaat en bewijs; de controle; het oordeel en
de toelichting van de gebruiker; en of de opdracht geschikt is voor training, met de reden als dat niet zo is.

Eerlijk over de grenzen:
- De ruwe werkgegevens in de lokale database zijn niet opgeschoond; het afschermen gebeurt bij het lezen via
  het werkverslag.
- Verbruik (tokens, kosten) staat nog per agent per dag, niet per opdracht.
- Namen, adressen en bestelnummers worden nog niet herkend. Voor lokaal gebruik is dat geen probleem; vóór
  delen moet dat er wel zijn (zie deel B).

## 2b. Deel B, stap 1: toestemming en opschonen, alleen lokaal (B290)

Gebouwd na het akkoord van de founder. `leerbank.rs` verstuurt niets en bevat geen netwerkcode (een test
bewaakt dat); versturen staat apart (zie 2c).

- **Toestemming.** Instellingen → AI & Agents → "Bijdragen aan de leerbank". Standaard uit, en los van de
  toestemming voor het lokale trainingsbestand. Uitzetten wist de lijst van de computer.
- **Opschonen** (`leerbank::opschonen`), bovenop het bestaande filter (sleutels, e-mailadressen,
  telefoonnummers, IBAN's, kaartnummers, de eigen gebruikersmap):
  - de namen, adressen en nummers die ARNET zelf kent, letterlijk weggestreept: relaties (naam,
    contactpersoon, adres, KvK, btw-nummer), facturen (klantnaam, adres, nummer), offertenummers,
    bestelnummers uit Shopify, afzenders van klantberichten, en het eigen bedrijf (naam, adres, KvK,
    btw-nummer, winkeladres);
  - patronen: Nederlandse postcodes, straat met huisnummer, en nummers achter woorden als bestelling,
    order, factuur, offerte, klantnummer, plus `#1234`.
- **Bij twijfel niet.** Staat er daarna nog een apenstaartje, een getal van negen cijfers of meer, of een
  woord als "t.a.v.", "dhr", "BSN" of "geboortedatum" in, dan wordt de opdracht niet klaargezet, met de reden.
- **Geen AI voor het opschonen.**
- **Werk van een betaalde, gesloten AI-dienst gaat nooit mee.** Van zo'n opdracht (en van een opdracht
  met een onbekend model) blijft alleen de vraag van de gebruiker over, zonder stappen en zonder antwoord.
- **De lijst** (`leerbank_bijdragen`, database V73): per hoofdopdracht één bijdrage. De gebruiker ziet de
  opgeschoonde tekst, kan een bijdrage weghouden (de tekst wordt dan gewist) en alles wissen.

Eerlijk over de grenzen van dit filter:
- Een naam die ARNET niet kent (iemand die alleen in een opdrachttekst voorkomt) wordt niet herkend. Daarom
  ziet de gebruiker elke bijdrage vooraf, en daarom is dit geen garantie maar een vangnet.
- Buitenlandse postcodes en adressen zonder een herkenbaar straatwoord worden niet herkend.
- Het filter is niet getest op echte klantgegevens, alleen op voorbeelden in de tests.

## 2c. Deel B, stap 3: versturen, alleen met de hand (B291)

Gebouwd na "Akkoord versturen" van de founder. Die noemde geen keuze tussen "met de hand" en "vanzelf"; gekozen
is de veiligste, **met de hand**. Alles staat in `leerbank_versturen.rs`.

- **Er gaat niets vanzelf weg.** Bij elke bijdrage die klaarstaat staat een knop "Versturen". Alleen die ene
  bijdrage gaat, en alleen als "Bijdragen aan de leerbank" aan staat en de gebruiker is ingelogd bij zijn
  ARNET-account. Er is geen achtergrondtaak en geen agent die verstuurt (een test bewaakt dat de takenmotor
  en de runtime dit bestand niet aanroepen).
- **Wat er meegaat:** de opgeschoonde inhoud die de gebruiker op het scherm ziet, de soort (voorbeeld of
  vraag), het oordeel, de versie van de app en een eigen sleutel van de bijdrage. Geen naam, geen
  e-mailadres; de database vult zelf in van welk account de bijdrage is.
- **Hooguit één keer.** De sleutel staat lokaal vast vóór het verzoek vertrekt. Na een verbroken verbinding
  gebruikt een nieuwe poging dezelfde sleutel; staat hij er al, dan telt dat als aangekomen.
- **Eerlijk over de uitkomst.** "Verstuurd" pas na bevestiging van de server. Weigert de server (bijvoorbeeld
  de grens van 50 per dag), dan is er niets verstuurd en staat de reden erbij. Komt er geen antwoord, dan is
  het "niet zeker" en blijft de bijdrage klaarstaan.
- **Intrekken:** een verstuurde bijdrage wordt eerst gewist bij de leerbank en pas daarna op de computer.
  "Alles wissen" en het uitzetten van de toestemming doen hetzelfde voor alle bijdragen. Lukt het wissen bij
  de leerbank niet (geen verbinding, niet ingelogd, of verstuurd met een ander account), dan blijft de
  bijdrage in de lijst staan en zegt de app dat het **niet** gewist is.
- **Geen beheersleutel in de app.** Alleen de publieke sleutel van het project; de toegangsregels in de
  database doen de rest.

Eerlijk over de grenzen:
- Getest tegen de testserver in de kern, **niet tegen het echte Supabase**. In het project bestaat nog geen
  account en er is geen echte bijdrage verstuurd. De eerste echte proef is: zelf een account aanmaken,
  inloggen, één bijdrage versturen en weer intrekken.
- Vanzelf versturen en een oplopende pauze na een fout zijn niet gebouwd; bij "met de hand" probeert de
  gebruiker het zelf opnieuw.
- Wie de app opnieuw installeert zonder zijn gegevens ziet zijn eerder verstuurde bijdragen niet meer in de
  lijst. Ze staan dan nog wel bij de leerbank; daar is nu geen knop voor.

## 2d. Deel B, stap 4: gebruiken, de export voor de founder (B302)

Gebouwd na "Akkoord op alles" van de founder. Een los hulpscript, `tools/leerbank/export.py`, zonder netwerk en
zonder beheersleutel: de founder downloadt de tabel zelf uit het Supabase-dashboard en het script maakt er twee
bestanden van.

1. Supabase-dashboard → project `arnet-os` → Table Editor → `leerbank_bijdragen` → Export → "Export as CSV".
2. `python3 tools/leerbank/export.py <download.csv> <uitvoermap>`

- **`vragen-kandidaten.json`:** nieuwe vragen voor de e-commerce-vragenronde, in de vorm van
  `crates/arnet-core/src/testdata/aria_ecommerce_vragen.json`. Het juiste antwoord staat er bewust niet in: dat vul
  je zelf in (of laat je Claude invullen) voordat een vraag in de echte vragenlijst komt. Vragen die er al in staan,
  gaan niet mee.
- **`dataset.jsonl`:** gesprekken in de vorm van `tools/dunky/data/train.jsonl`. Alleen bijdragen van de soort
  "voorbeeld", met het oordeel "goed", een resultaat, en uitsluitend stappen van AI op de eigen computer.
  Werk van een online AI-dienst of met een onbekend model gaat nooit mee.
- **Geen lek naar de meting:** een vraag die in de vragenronde of in de modelmeting staat, gaat niet in de dataset;
  anders zou een model trainen op de vragen waarmee we het meten.
- **Bij twijfel niet:** dezelfde controle als op de computer (apenstaartje, lange nummers, "t.a.v.", "BSN" en
  dergelijke) draait opnieuw; zo'n bijdrage gaat in geen van beide bestanden.
- Er wordt niets getraind. Bijtrainen vraagt apart akkoord.

Getest: met voorbeeldrijen en een nagebootste CSV-download in `tools/leerbank/test_export.py` (ook in de CI).
Niet getest: met een echte download, want de tabel is nog leeg.

## 3. Voorstel voor de rest van deel B (punt 4 is niet gebouwd en vraagt apart akkoord)

Het uitgewerkte ontwerp van de centrale laag (tabel, toegangsregels, grenzen van het abonnement) staat in
[`docs/LEERBANK-SUPABASE.md`](LEERBANK-SUPABASE.md). De tabel en de toegangsregels zijn aangemaakt; versturen kan met de hand
(zie 2c). Hieronder staat het oorspronkelijke voorstel, ter herinnering.

Uitgangspunten: budget nul, niets naar Supabase zonder uitdrukkelijk akkoord, en het privégeheugen van een
gebruiker (winkel, voorkeuren, gesprekken) verlaat de computer nooit via de leerbank.

1. **Toestemming en opschonen (eerst, en alleen lokaal).**
   - Een aparte instelling "Bijdragen aan de leerbank", standaard uit, los van de bestaande toestemming voor
     het lokale trainingsbestand.
   - Een scherm "Dit wordt gedeeld": de gebruiker ziet per bijdrage de opgeschoonde tekst vóór verzending,
     kan één bijdrage weghouden, de toestemming intrekken en om wissen vragen.
   - Het filter uitbreiden met namen, adressen, bestelnummers en betaalgegevens. Namen en adressen zijn niet
     met een vast patroon te vangen. Voorstel: wat ARNET lokaal al kent (klanten, relaties, de eigen winkel)
     letterlijk wegstrepen, plus patronen voor postcodes en bestelnummers, en in twijfel de bijdrage **niet**
     versturen. Geen AI-dienst gebruiken om op te schonen: dan zou de tekst alsnog de computer verlaten.
   - Alleen wat geschikt is: geen uitvoer met het merk "niet voor modeltraining" als trainingsmateriaal; die
     kan hooguit als vraag (zonder het antwoord) dienen.
2. **De centrale laag in het bestaande Supabase-project.** Eerst alleen het ontwerp op papier:
   - Tabellen: `leerbank_bijdragen` (id, eigenaar, versie van de app, soort, opgeschoonde inhoud, model,
     aanbieder, merk, oordeel, tijdstip) en `leerbank_verzoeken` (wissen).
   - Toegangsregels: een gebruiker mag alleen eigen rijen toevoegen, zien en wissen; alleen de founder leest
     het geheel. Nooit schrijven met een beheersleutel vanuit de app.
   - De grenzen van het huidige abonnement (opslag, aantal verzoeken, pauzeren bij inactiviteit) zoek ik op
     en leg ik voor; ik heb ze nu niet nagekeken en noem daarom geen getallen.
3. **Versturen.** Kleine pakketten met een eigen sleutel per bijdrage, zodat dezelfde bijdrage nooit twee keer
   aankomt; na een fout later opnieuw; getest tegen de testserver, niet tegen het echte Supabase.
4. **Gebruiken.** Een export naar nieuwe vragen voor de vragenronde, en een dataset-bestand voor later
   bijtrainen. Bijtrainen zelf start niet zonder apart akkoord.

Volgorde die ik voorstel: 1 (helemaal lokaal, geen risico) → ontwerp van 2 laten zien → pas dan 2 en 3 bouwen → 4.
