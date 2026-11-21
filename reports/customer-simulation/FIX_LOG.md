# Reparatielogboek ronde 1

Datum: 21-11-2026 · Werktak: `claude/arnet-os-customer-qa-d4ea0n` · Basis: `main` op `297ffba`.
Niets is samengevoegd met `main`, er is niets uitgebracht en er is niets gewijzigd bij een externe dienst.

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

Bijgewerkt in de documentatie: `docs/BESLISSINGEN.md` (B234) en `docs/VOORTGANG.md`.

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

- Samenvoegen van deze werktak met `main` (CLAUDE.md: mergen alleen met akkoord zolang GitHub Actions niet draait).
- Een nieuwe versie uitbrengen.
- Alles wat een extern account raakt, en het downloaden van een AI-model voor ronde 2.
