# Reparatielogboek ronde 1 en 2

Datum: 21-11-2026 · Werktak: `claude/arnet-os-customer-qa-d4ea0n` · Basis: `main` op `297ffba`.
Ronde 1 en 2 zijn samengevoegd met `main` via PR #421 en ronde 3 via PR #422, beide met akkoord van de founder.
Er is niets uitgebracht en er is niets gewijzigd bij een externe dienst.

## De tien reparaties

Bij elke reparatie: de automatische test, en wat opnieuw is gedaan in de echte app.

| Fout | Wat is veranderd | Bestanden | Automatische test | Opnieuw gedaan in de echte app |
|---|---|---|---|---|
| CORE-001 | Elke aanroep op de sleutelkluis heeft een tijdslimiet (lezen 20 s, opslaan/verwijderen 90 s). Hangt de kluis, dan direct een nette melding tot hij weer antwoordt | `crates/arnet-core/src/secrets.rs` | `hanging_keyring_never_blocks_the_caller`, `keyring_answer_within_the_limit_is_passed_through`; ook de bestaande test tegen een echte sleutelkluis gedraaid (`keyring_round_trip`: geslaagd) | Kluis vergrendeld met open wachtwoordvenster: agentdienst tikte door (4 metingen in 2,5 minuut). Wachtwoord ingevuld: alles werkte vanzelf weer. Twee keer gedaan |
| HONEST-001 | Label "Voorbeeld" bij Omzet, Bestellingen, Conversie en de grafiek | `src/pages/Home.tsx`, `src/styles.css` | Uitgebreid: "Command Workspace (B92): eerlijke cijfers…" | Dashboard toont het label bij alle vier |
| HONEST-002 | Winkel nooit gelezen: streepje en "Nog geen gegevens" in plaats van € 0,00 en 0 | `src/pages/Webshop.tsx`, `src/lib/rules.ts` | `src/lib/readOrDash.test.ts` | Webshop-pagina met een niet-bestaande winkel toont streepjes |
| CORE-002 | Statusbalk en ARIA-paneel lezen opnieuw zodra een sleutel is opgeslagen of verwijderd | `src/lib/events.ts` (nieuw), `src/lib/api.ts`, `src/lib/mock.ts`, `src/pages/Dashboard.tsx` | `DashboardStatus.test.tsx`: "werkt de AI-status bij zodra een sleutel is opgeslagen" | Sleutel opgeslagen: balk werkte bij zonder van scherm te wisselen (na enkele seconden; de kluis lezen kost tijd) |
| ARIA-002 | Eén duidelijke zin met de plek en een opdracht die zonder AI werkt; ook in het Engels en Arabisch | `crates/arnet-core/src/assistent.rs`, `modelregister.rs` | `zonder_gekoppelde_ai_legt_aria_uit_wat_je_moet_doen` | ARIA gaf de nieuwe tekst op "Hoi ARIA, hoe gaat mijn bedrijf vandaag?" |
| ARIA-004 | Zonder videokaart is de aanrader hooguit een middelgroot model; grotere blijven kiesbaar | `crates/arnet-core/src/ollama_beheer.rs` | Uitgebreid: `aanbevelingen_passen_bij_de_hardware` | Zelfde computer: aanrader is nu qwen2.5:7b (4,6 GB) in plaats van 14b (8,8 GB) |
| UX-003 | "Verder" neemt het getoonde teamvoorstel over; de foutmelding verdwijnt zodra er een team is | `src/pages/Onboarding.tsx` | `Teams.test.tsx`: "wizard: Verder neemt het getoonde teamvoorstel over". Gecontroleerd dat deze test zonder de reparatie faalt | Verse gebruiker: stap 5 → Verder → stap 6 zonder fout; team stond in de samenvatting |
| UX-005 | Uitkomst van "Verbinding testen" staat ook direct onder de knop | `src/pages/SettingsPage.tsx` | Bestaande test aangepast (de melding staat nu bewust op twee plekken) | "OpenAI weigert de API-sleutel" stond onder de knop |
| INT-001 | Kopjes "bol.com (Retailer API)" en "WooCommerce" zichtbaar; zoeken op "bol" en "woocommerce" vindt het blok | `src/styles.css`, `src/components/SettingsHome.tsx` | Niet automatisch te testen (opmaak; de testomgeving past geen opmaak toe) | Beide kopjes gemeten als zichtbaar |
| WOO-001 | Winkeladres leesbaar tijdens het typen, met voorbeeld | `src/pages/SettingsPage.tsx` | Typecontrole; geen aparte test | Veld is tekst met "https://jouwwinkel.nl" |

Bijgewerkt in de documentatie: `docs/BESLISSINGEN.md` (B236, B237) en `docs/VOORTGANG.md`.

## Wat is gedraaid vóór de commit

Dezelfde stappen als de CI (`.github/workflows/command-center.yml`), lokaal op Linux, allemaal geslaagd:

| Stap | Uitkomst |
|---|---|
| Kern: `cargo test` | 1129 geslaagd, 0 mislukt, 30 overgeslagen (die vragen echte diensten) |
| Kern: `cargo test` met tijdzone Europe/Amsterdam | geslaagd |
| Interface: `npm run typecheck` | geslaagd |
| Interface: `npm test` | 532 geslaagd in 59 bestanden |
| Interface: `npm run build` (als deel van de app-build) | geslaagd |
| Desktop-kant: `cargo test` in `src-tauri` | geslaagd |
| Agentdienst: `cargo build` in `runtime` | geslaagd |
| `cargo clippy --all-targets -- -D warnings` in kern, `src-tauri` en `runtime` | geslaagd |
| De echte app gebouwd en gestart op een virtueel scherm | geslaagd |

**Niet gedraaid:** `cargo audit` (er zijn geen afhankelijkheden gewijzigd), GitHub Actions (bewust, om budget te
sparen), en builds of tests op Windows en macOS.

## Ronde 2: vijf reparaties (ARIA en agents met een echt AI-model)

Getest met OpenAI gpt-6-luna (sleutel en akkoord van de founder) in de echte app.

| Fout | Wat is veranderd | Bestanden | Automatische test | Opnieuw gedaan in de echte app |
|---|---|---|---|---|
| ARIA-006 (en ARIA-008 deels) | Zinnen waarin ARIA zegt dat zij zelf iets ophaalt, opent of start verdwijnen als er geen werk is gestart; ARIA zet erbij "er is hiervoor nog niets gestart" (drie talen) | `crates/arnet-core/src/assistent.rs` | `aria_zegt_niet_dat_zij_iets_ophaalt_als_er_niets_is_gestart` | Zelfde gesprek ("Ja, doe maar."): geen onware zin, wel de eerlijke regel. Bij het niet-bestaande bestand is de onware zin weg, maar ARIA zegt nog niet dat het bestand ontbreekt |
| ARIA-005 | Winkel ingesteld maar ophalen nooit gelukt: ARIA krijgt de laatste fout mee in plaats van "gekoppeld" | `crates/arnet-core/src/opdracht.rs` | Uitgebreid: `verkoop_zonder_webshop_is_geen_nul_en_met_webshop_uit_de_bestellingen` | "De laatste foutmelding is 'Winkel niet gevonden'. Controleer de winkelnaam via Instellingen → Webshop" |
| ARIA-007 | ARIA krijgt de echte stand van WooCommerce en bol.com mee als het gesprek erover gaat | `crates/arnet-core/src/assistent.rs` | `stand_van_een_verkoopkanaal_is_eerlijk` | "WooCommerce wijst de Consumer key of Consumer secret af" in plaats van "welke foutmelding zie je?" |
| AUTO-003 | Naam van een automatisering wordt op 80 tekens ingekort inclusief het beletselteken (was 81) | `crates/arnet-core/src/assistent.rs` | `een_lange_opdracht_wordt_ook_een_automatisering` | Automatisering aangemaakt en zichtbaar bij Automatiseringen (`bewijs/ronde2-206-na-automatisering.png`) |
| CORE-004 | Bij wisselen van AI-aanbieder gaat het model terug naar standaard (kern, demo-versie en scherm) | `crates/arnet-core/src/store.rs`, `src/lib/mock.ts`, `src/pages/SettingsPage.tsx` | `wissel_van_ai_aanbieder_neemt_het_oude_model_niet_mee` | OpenAI → Ollama: balk toont "standaardmodel", geen "model not found" meer |

Controles na ronde 2 (zelfde stappen als de CI, lokaal, allemaal geslaagd): kern 1133 tests geslaagd (30
overgeslagen), ook met tijdzone Europe/Amsterdam · interface 532 tests · typecontrole · clippy in alle drie de
onderdelen · builds · de echte app gebouwd en gestart.

Kanttekeningen bij ronde 2:
- Tijdens één tussentijdse controle faalden twee tests. Oorzaak: op de testcomputer draaide op dat moment Ollama, en
  één kerntest gaat ervan uit dat er geen lokale AI bereikbaar is (TEST-001); de andere liep uit de tijd door
  overbelasting. Met Ollama uit slaagde alles. De test zelf is nog niet aangepast.
- De OpenAI-sleutel is alleen in het sleutelveld van de app ingevuld en na afloop daar weer verwijderd
  (gecontroleerd: niet meer in de sleutelkluis, en in geen enkel bestand of rapport). Hij staat wél in de chat:
  intrekken bij OpenAI is nodig.
- De app toonde de kosten van gpt-6-luna als "onbekend" (FIN-001). Het bedrag staat in het OpenAI-account.

## Ronde 3: WooCommerce tegen een echte testwinkel

Met akkoord van de founder is in de testomgeving een echte winkel opgezet: WordPress met WooCommerce, 10 fictieve
Nova Commerce-producten en 3 bestellingen. Er is geen fout in ARNET gevonden en dus niets gerepareerd; wel is er
een test bijgekomen.

| Wat | Uitkomst |
|---|---|
| Nieuwe test `echte_woocommerce_lezen_en_schrijven` (`crates/arnet-core/src/woo.rs`) | Draait alleen op verzoek, tegen een echte winkel. Uitvoer: `bewijs/ronde3-woocommerce-echte-testwinkel.txt` |
| Lezen | 10 producten met SKU, prijs en voorraad; 3 bestellingen met status en totaal |
| Schrijven | Voorraad "Bamboe snijplank" 2 → 7, gecontroleerd in de winkel; daarna teruggezet naar 2 |
| Twee wijzigingen tegelijk | Geweigerd: "De voorraad is intussen veranderd (nu 7, verwacht 2); ARNET heeft niets aangepast" |
| Foute sleutel | "WooCommerce weigert de sleutels (Consumer key of secret klopt niet, of de sleutel is ingetrokken)" |

**Niet gelukt:** de testwinkel koppelen via het scherm van de app. De app eist https (bewuste veiligheidsregel,
niet aangepast); de testwinkel heeft een lokaal adres, en een eigen certificaat laten vertrouwen is op de
testcomputer tegengehouden. Daardoor zijn ook de Webshop-pagina, de synchronisatie in de app en opdrachten via
ARIA en agents op deze winkel **niet getest**.

## Eerlijke kanttekeningen

- De tijdslimiet op de sleutelkluis is op Linux bewezen. Op Windows en macOS geldt dezelfde code, maar het gedrag
  van die sleutelkluizen is niet getest.
- Tijdens de hertest wachtten er kort zes aanroepen tegelijk op de kluis (ze waren gelijktijdig gestart). Dat
  aantal groeit niet verder en verdween na het ontgrendelen.
- De sleutelkluis in de testomgeving viel een paar keer uit. Dat lag aan de testopstelling, niet aan ARNET, maar
  het bracht CORE-001 wel aan het licht.
- De testhulp klikte eerst naast de knoppen, omdat de app op 115% schaal draait. Daarna zijn echte muisklikken
  gebruikt. De wizard zelf had hier geen fout.
- Eén bestaande test is aangepast (UX-005) omdat het gedrag bewust is veranderd; er is geen test uitgezet.

## Wat akkoord van de founder vraagt

- Een nieuwe versie uitbrengen.
- Alles wat een extern account raakt.

Al gegeven en uitgevoerd: samenvoegen met `main` (PR #421 en #422), een AI-model voor ronde 2, en de
WooCommerce-testwinkel voor ronde 3.
