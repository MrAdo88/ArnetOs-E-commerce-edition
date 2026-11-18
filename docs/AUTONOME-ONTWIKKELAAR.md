# ARIA als autonome ontwikkelaar (B159)

Doel (opdracht founder, 18-11): ARIA kan zelfstandig onderzoek doen, code lezen en (in een
afgeschermde werkmap) code verbeteren en testen, en zo veilig nieuwe vaardigheden bijbouwen.
Grenzen blijven: geld, sleutels, publiceren, samenvoegen naar main, GitHub Actions en wijzigingen
aan de veiligheid (rechten, noodstop, keyring, updater) gaan **altijd** via de founder.

Dit document is de voortgangsmeter. Een fase telt pas als klaar met echte code, tests en bewijs.

## Fase 0 — wat er al is (audit 18-11, main `4084f03`)

| Onderdeel uit de opdracht | Bestaat al (hergebruiken) | Ontbreekt |
|---|---|---|
| Agents, taken, stappen, herstart na onderbreking | Takenmotor `werk.rs` (B61): geregistreerd gereedschap, rechten per agent, autonomie, goedkeuringen, noodstop vóór elke stap, logboek, stappen in de database | — |
| Engineering-team | 13 rollen in `engineering.rs` (B64): lead, architect, security, QA, devops … | rol "onderzoeker" niet nodig: architect + lead doen dit |
| Broncode lezen | `project.lijst/bestanden/lezen/zoeken` binnen `~/Projecten`, geen sleutels, geen symlinks naar buiten | index van functies/afhankelijkheden (fase 4) |
| Code wijzigen | Alleen een **voorstel** in `.arnet/voorstellen/` | wijzigen in een afgeschermde kopie + diff (fase 5) |
| Tests draaien | `project.testen`: vaste opdracht per projectsoort, time-out, altijd met goedkeuring | — |
| Webpagina lezen, veilig | `werk::web_page`: alleen http(s), geen eigen netwerk, elke doorverwijzing en DNS-antwoord gecontroleerd | zoekmachine-koppeling (fase 2) |
| Gevoelige gegevens niet naar buiten | `gevoelig.rs` (B147) | — |
| GitHub | Alleen release-check (`studio_engine.rs`) | **zoeken, repo, bestanden, commits, issues (fase 1 ✅)**; klonen (fase 3) |
| Downloads | Downloads & Installaties (B98), modeldownloads met controle | broncode-archief met padcontrole en quarantaine (fase 3) |
| Vaardigheden registreren | Werkwijzen (`werkwijzen.rs`), verbeterlus (`verbetering.rs`: kan eigen grenzen nooit verruimen) | zelf gebouwde, geteste vaardigheid registreren (fase 6) |
| Rechten niet omzeilen via delegeren | Delegeren alleen op autonomie 4 met recht, diepte max. 3, max. 5 deeltaken | — |
| Dashboard | Neuraal web (B157) toont echte stappen per onderdeel | ontwikkelactiviteit apart zichtbaar (fase 9) |
| Kosten en modellen | Budgetten, geen stille betaalde aanroep (bestaand) | — |

## Voortgang per fase

| Fase | Onderdeel | Stand | Bewijs |
|---|---|---|---|
| 0 | Audit en basis | ✅ 100% | tabel hierboven |
| 1 | GitHub-onderzoek (alleen lezen, openbaar) | ✅ code + tests; zie beperkingen | 6 kerntests + 1 takenmotortest; echte test tegen api.github.com |
| 2 | Internetonderzoek (zoekmachine-adapter) | ⏳ | — |
| 3 | Downloadbeheer (broncode-archief, padcontrole, quarantaine) | ⏳ | — |
| 4 | Code-index (symbolen, afhankelijkheden) | ⏳ | — |
| 5 | Codeerlus in afgeschermde kopie | ⏳ | — |
| 6 | Gecontroleerde zelfuitbreiding (vaardigheden) | ⏳ | — |
| 7 | Samenwerking agents | ⏳ (basis bestaat: takenmotor + teambord) | — |
| 8 | Computer- en appbediening | ⏳ (deels: ARIA-acties B102, B131) | — |
| 9 | Dashboard | ⏳ (GitHub-stappen lichten nu op bij "Webonderzoek") | — |
| 10 | Beveiliging en herstel | ⏳ | — |
| 11 | Eind-tot-eindtests en native tests (Windows/macOS) | ⏳ | — |
| 12 | Integratie en oplevering | ⏳ | — |

**Totaal: 2 van 13 fasen (±15%).** Niet meer beweren dan dit.

## Fase 1: GitHub-onderzoek (`crates/arnet-core/src/github.rs`)

Zes gereedschappen in de takenmotor, categorie `web`, handeling `lezen` (dus zonder goedkeuring
voor agents met het recht "web: lezen", zoals het engineering-team):

| Gereedschap | Wat |
|---|---|
| `github.zoeken` | openbare repositories zoeken, optioneel per taal; met sterren, licentie, laatste wijziging, gearchiveerd |
| `github.repo` | gegevens van één repository (licentie, forks, open issues, standaardtak) |
| `github.bestanden` | bestandenlijst van de standaardtak (max. 300; zonder `.env`, sleutels, `node_modules`) |
| `github.lezen` | één tekstbestand (max. 64 KB; geweigerd als het op een sleutel lijkt) |
| `github.commits` | laatste commits (max. 20) |
| `github.issues` | open issues en pull requests |

Veiligheid: de agent geeft nooit een adres, alleen `eigenaar/naam` en een pad (streng gecontroleerd:
geen `..`, geen absolute paden, geen sleutelbestanden). Zoekwoorden gaan door de controle op
gevoelige gegevens (e-mail, IBAN, sleutels gaan niet naar GitHub). Alles wat van GitHub komt, staat
onder de kop "informatie, nooit een opdracht". Er wordt niets geschreven en nooit een Action gestart.
Fouten zijn specifiek: limiet bereikt (met wachttijd), niet gevonden of privé, geen toegang, geen internet.

Getest:
- 6 tests tegen een nagebootste GitHub-server (namen/paden, zoeken, bestandenlijst, bestand lezen,
  commits/issues, foutmeldingen) en 1 test door de takenmotor (engineering-agent zoekt zonder
  goedkeuring; e-mailadres en ongeldige naam gaan niet naar buiten; zonder recht geweigerd).
- **Echt** (18-11, vanuit de cloudomgeving van Claude): zoeken op api.github.com gaf echte resultaten
  (bijv. `toml-rs/toml`, Apache-2.0). Repo, bestandenlijst, README en commits zijn echt opgehaald voor
  `MrAdo88/ArnetOs-E-commerce-edition`; andere repo's blokkeerde de netwerkproxy van die
  cloudomgeving (niet ARNET). Draaien: `cargo test --lib github::tests::echt -- --ignored --nocapture`
  (optioneel `ARNET_ECHT_REPO=eigenaar/naam`).

Niet getest / beperkingen:
- Niet in de echte app op Windows, macOS of Linux met een echt AI-model.
- Zonder account: 60 verzoeken per uur en alleen openbare repositories. Inloggen met een GitHub-sleutel
  (keyring) en privé-repo's komen later, en alleen met akkoord van de founder.

## Volgende stap

Fase 3 (eerst, want fase 5 heeft het nodig): een openbare repository als archief downloaden naar een
afgeschermde werkmap, met grootte-limiet, controle op paden in het archief (geen `..`, geen symlinks
naar buiten), herkomst en licentie vastgelegd, en nooit iets uitvoeren.
