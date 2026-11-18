# ARIA als autonome ontwikkelaar (B161)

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
| 2 | Internetonderzoek (zoekmachine-adapter) | 🔄 basis: `web.zoeken` voor agents (Brave/Wikipedia uit `zoeken.rs`) + `web.lezen` + `github.zoeken` | takenmotortest; vergelijken met bronvermelding nog niet apart gebouwd |
| 3 | Downloadbeheer (broncode-archief, padcontrole, quarantaine) | ✅ code + tests; zie beperkingen | 4 tests `broncode.rs` + 1 takenmotortest; echt gedownload |
| 4 | Code-index (symbolen, afhankelijkheden) | ⏳ | — |
| 5 | Codeerlus in afgeschermde kopie | ⏳ | — |
| 6 | Gecontroleerde zelfuitbreiding (vaardigheden) | ⏳ | — |
| 7 | Samenwerking agents | ⏳ (basis bestaat: takenmotor + teambord) | — |
| 8 | Computer- en appbediening | ⏳ (deels: ARIA-acties B102, B131) | — |
| 9 | Dashboard | ⏳ (GitHub-stappen lichten nu op bij "Webonderzoek") | — |
| 10 | Beveiliging en herstel | ⏳ | — |
| 11 | Eind-tot-eindtests en native tests (Windows/macOS) | ⏳ | — |
| 12 | Integratie en oplevering | ⏳ | — |

**Totaal: 3 van 13 fasen klaar, fase 2 deels (±25%).** Niet meer beweren dan dit.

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

## Fase 3: broncode downloaden (`crates/arnet-core/src/broncode.rs`)

Gereedschap `github.downloaden` (bestanden: schrijven; zonder goedkeuring vanaf autonomie 2, want er
wordt niets uitgevoerd of naar buiten gestuurd). Een openbare repository komt als `tar.gz` (geen
`git clone`: geen hooks of submodules) in `Projecten/gh-<eigenaar>-<repo>-<commit>`, en is daarna te
lezen met `project.bestanden/lezen/zoeken`.

- Alleen van de GitHub-API en `codeload.github.com`; elke doorverwijzing vooraf gecontroleerd.
- Archief max. 50 MB, uitgepakt max. 200 MB / 20.000 bestanden, alle `gh-`-mappen samen max. 1 GB.
- `..` of absoluut pad in het archief = hele archief geweigerd; links, apparaten en sleutelbestanden
  overgeslagen; bestanden zonder uitvoerrecht; er wordt nooit iets gestart. Tests draaien in zo'n map
  voert code van buiten uit en blijft dus altijd achter een goedkeuring (`project.testen`).
- Alles of niets via een verborgen tijdelijke map; kapot of afgekapt archief laat niets achter.
- Nooit overschrijven: zelfde inhoud = "al aanwezig"; een eigen map met die naam blijft onaangeroerd.
- Herkomst in `.arnet/herkomst.json`: bron, versie, tak, licentie (zonder licentie: duidelijke
  waarschuwing), gearchiveerd, SHA-256, groottes, aantal overgeslagen, tijd.

Getest: 4 tests (veilig uitpakken incl. `..`, absoluut pad, symlink, `.env`, kapot en afgekapt archief;
download met doorverwijzing, herkomst, dubbel, nooit overschrijven; doorverwijzing naar 192.168.1.1
geweigerd zonder die te benaderen; te groot) en 1 takenmotortest (zoeken → downloaden → lezen; een
kwaadaardige `build.rs` wordt niet uitgevoerd). **Echt** (18-11): `MrAdo88/ArnetOs-E-commerce-edition`
gedownload (954 bestanden, 36 MB, 1 overgeslagen, "GEEN licentie" correct gemeld). Andere repo's
blokkeerde de proxy van de cloudomgeving.

Beperkingen: alleen de standaardtak; geen pauzeren/hervatten (een download is max. 50 MB en wordt in
één keer gedaan, met time-out van 2 minuten); bijwerken naar een nieuwere versie = nieuwe map naast de oude.

## Volgende stap

Fase 5 (codeerlus): een agent past code aan in een **kopie** van een project (nooit het origineel),
met een diff als uitkomst, gevolgd door de bestaande testopdracht na goedkeuring. Daarna fase 4
(code-index) voor grotere projecten.
