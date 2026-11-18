# ARIA als autonome ontwikkelaar (B162)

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
| 4 | Code-index (symbolen, afhankelijkheden) | ✅ code + tests; zie beperkingen | 4 tests `codekaart.rs` (o.a. op de echte ARNET-broncode) + 1 takenmotortest |
| 5 | Codeerlus in afgeschermde kopie | ✅ code + tests; zie beperkingen | 5 tests `werkkopie.rs` (o.a. echte `cargo test` rood → groen) + TEST 06 door de takenmotor |
| 6 | Gecontroleerde zelfuitbreiding (vaardigheden) | ✅ code + tests; zie beperkingen | 3 tests `vaardigheden.rs` + TEST 07/08 door de takenmotor; schema V54 |
| 7 | Samenwerking agents | ✅ code + tests; zie beperkingen | `agents.ontwikkelplan` + samenwerkingstest door de takenmotor (5 agents, echte cargo test) |
| 8 | Computer- en appbediening | ⏳ (deels: ARIA-acties B102, B131) | — |
| 9 | Dashboard | ✅ code + tests; zie beperkingen | 2 kerntests `ontwikkeling.rs` + 4 Vitest-tests; zichtbaar in de rechterbalk (Team) |
| 10 | Beveiliging en herstel | 🔄 Linux klaar (afscherming + TEST 09/10); macOS en Windows nog niet afgeschermd (eerlijk gemeld) | 2 tests `werkkopie.rs` + TEST 09 door de takenmotor |
| 11 | Eind-tot-eindtests en native tests (Windows/macOS) | ⏳ | — |
| 12 | Integratie en oplevering | ⏳ | — |

**Totaal: 8 van 13 fasen klaar, fase 2 en 10 deels (±65%).** Niet meer beweren dan dit.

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

## Fase 5: codeerlus in een werkkopie (`crates/arnet-core/src/werkkopie.rs`)

Acht gereedschappen (categorie bestanden): `kopie.maken`, `kopie.lezen`, `kopie.zoeken` (lezen),
`kopie.vervangen`, `kopie.schrijven`, `kopie.voorstel` (schrijven), `kopie.verschil` (lezen) en
`kopie.testen` (uitvoeren = **altijd goedkeuring**).

- De kopie staat in de ARNET-gegevensmap (`werkkopieen/<project>-w<opdracht>`), niet in Projecten.
  Het origineel en de draaiende app worden nooit gewijzigd; terugdraaien = kopie weggooien.
- Eén kopie per project per hoofdopdracht: na een herstart gaat de agent verder met dezelfde kopie
  ("bestaat al"), er wordt niets dubbel gemaakt (TEST 13, deels).
- Zonder `.git`, `node_modules`, `target` e.d., sleutelbestanden en symlinks; max. 200 MB / 20.000 bestanden.
- Schrijven: alleen binnen de kopie (ook niet via een symlink een map erbuiten maken), geen sleutels,
  max. 256 KB per bestand. `kopie.vervangen` vervangt precies één unieke plek (anders een duidelijke melding).
- `kopie.verschil` geeft een diff; `kopie.voorstel` zet die als voorstel in `<project>/.arnet/voorstellen/`
  zodat de ontwikkelaar beslist (bestaande flow van B64).
- `kopie.testen`: vaste testopdracht per projectsoort (geen vrije commando's), time-out 10 minuten,
  **omgevingsvariabelen die op een sleutel lijken worden niet doorgegeven** (`*KEY*`, `*TOKEN*`,
  `*SECRET*`, `GITHUB_*`, `AWS_*` …).

Getest: 5 tests (kopie zonder sleutels, herstart, aparte kopieën per opdracht; schrijven binnen de kopie
incl. symlink-aanval; regelverschil; verschil/voorstel/weggooien; echte `cargo test` eerst MISLUKT, na
reparatie GESLAAGD, zonder `*TOKEN*` in de omgeving) en **TEST 06** door de takenmotor: de QA-agent
maakt een kopie, test (goedkeuring) → rood, leest, repareert, test (goedkeuring) → groen, slaat een
voorstel met diff op; origineel ongewijzigd; een agent zonder recht kan niet testen.

Beperkingen (eerlijk): tests van een project draaien **echte code**. Sinds fase 10 (B168) zijn ze op Linux
afgeschermd (geen netwerk, limieten); op macOS en Windows nog niet (dan staat "NIET afgeschermd" in de
uitkomst). Altijd: vaste opdrachten, time-out, sleutelvrije omgeving en jouw goedkeuring.
De AI-kant (een echt model dat zelf de bug vindt) is niet getest; de test gebruikt vaste AI-antwoorden.

## Fase 4: codekaart (`crates/arnet-core/src/codekaart.rs`)

Vier gereedschappen (bestanden: lezen, dus zonder goedkeuring): `code.zoeken` (waar staat de
definitie), `code.gebruik` (waar en binnen welke functie wordt iets gebruikt), `code.bestand`
(definities, "hangt af van" en "gebruikt door") en `code.overzicht` (talen, grootste bestanden en
dezelfde functienaam in meerdere bestanden = mogelijk dubbel werk). Met `"kopie": true` werkt het op de
werkkopie van de opdracht (eigen kaart).

- Rust, TypeScript/JavaScript, Python en Go, via regelpatronen: geen compiler of extra programma nodig.
- **Bijgewerkt bij elke vraag, alleen wat veranderde** (grootte + wijzigtijd per bestand); de kaart staat
  in `<gegevensmap>/codekaart/`. Uitkomst noemt altijd hoeveel nieuw/gewijzigd/verwijderd/ongewijzigd.
- Begrensd: max. 50 treffers, bestanden tot 512 KB, max. 20.000 bestanden; nooit sleutelbestanden,
  `node_modules`/`target`, symlinks; regels die op een sleutel lijken worden niet getoond.

Gemeten (18-11, op de echte broncode van de ARNET-kern): 144 bestanden, 5.272 definities; eerste keer
0,35 s, bijwerken zonder wijzigingen 0,014 s. Gevonden: `run_checks_at` in `engineering.rs`, gebruikt in
`werkkopie.rs` binnen `fn test`, en `werkkopie.rs` hangt af van `engineering.rs`.

Beperkingen: geen echte aanroepanalyse ("gebruik" = woordzoektocht met de omliggende functie);
methoden binnen TS-klassen, macro's en Go-imports in blokken worden niet volledig herkend; geen
semantisch zoeken (betekenis) — wel exact op naam en pad. Vergelijken van twee versies loopt via
`kopie.verschil` (fase 5) en `github.commits` (fase 1).

## Fase 6: gecontroleerde zelfuitbreiding (`crates/arnet-core/src/vaardigheden.rs`)

Een **vaardigheid** is een benoemde reeks bestaand **lees**-gereedschap met `{{parameters}}` en een
testgeval (opgeslagen in de database, schema V54, met versies). Gereedschap (categorie bestanden):

| Gereedschap | Handeling | Wat |
|---|---|---|
| `vaardigheid.zoeken` | lezen | eerst kijken of er al gereedschap of een vaardigheid voor is |
| `vaardigheid.lijst` | lezen | alle versies, status en testuitslag |
| `vaardigheid.voorstellen` | schrijven | nieuwe vaardigheid of nieuwe versie als concept |
| `vaardigheid.testen` | lezen | testgeval echt uitvoeren met de rechten van de agent |
| `vaardigheid.activeren` | **uitvoeren** | alleen een geslaagde versie; **altijd goedkeuring**; zet andere versies uit |
| `vaardigheid.uitzetten` | schrijven | actieve vaardigheid uit |
| `vaardigheid.gebruiken` | lezen | elke stap opnieuw door de takenmotor: recht van de uitvoerende agent, gevoelige gegevens, noodstop, logboek |

Actieve vaardigheden staan in de opdracht van agents met "bestanden: lezen". Terugdraaien = een eerdere
geslaagde versie activeren. Alles in het actielogboek (voorgesteld, getest, geactiveerd, uitgezet).

Grenzen (bewust): alleen lees-gereedschap; geen vaardigheid in een vaardigheid; max. 6 stappen; activeren
alleen door een agent met "bestanden: uitvoeren" én na jouw goedkeuring. Rechten, noodstop, sleutels en
updater zijn geen gereedschap en dus nooit door deze lus te wijzigen. Een vaardigheid die iets moet
**wijzigen** wordt geweigerd met de verwijzing naar een codevoorstel in een werkkopie (fase 5).

Getest: 3 tests (alleen lezen, geen lussen, onbekende parameters; levensloop met versies, mislukte
nieuwe versie laat de oude actief, uitzetten en terugdraaien, logboek; zoeken vindt bestaand gereedschap)
en **TEST 07/08** door de takenmotor: de architect zoekt, stelt voor (schrijvende variant geweigerd), test
echt via `github.zoeken` (nagebootste GitHub) en mag niet activeren (geen recht); de QA-agent activeert
na goedkeuring en gebruikt de vaardigheid; een agent zonder "web: lezen" krijgt "Geen recht" in de stap.

Beperkingen: nog geen scherm om vaardigheden te bekijken of zelf te activeren (komt met fase 9,
dashboard); "zoeken" is woordovereenkomst, geen begrip van betekenis.

## Fase 9: ontwikkelactiviteit in het Command Center (`ontwikkeling.rs`, `DevActivity.tsx`)

Rechterbalk → tabblad **Team** → blok **Ontwikkeling** (onder "Wat het team nu doet"), elke 5 s ververst:

- cijfers: lopend ontwikkelwerk, wacht op akkoord, werkkopieën, downloads, actieve vaardigheden;
- lopend ontwikkelwerk (opdracht, agent, status, laatste gereedschap);
- de laatste 12 ontwikkelstappen met soort (onderzoek, repository, download, code lezen, wijziging,
  voorstel, test met **geslaagd/mislukt**, vaardigheid, wacht op akkoord, fout), waar het over gaat
  (repo, project en pad, zoekwoorden), agent, korte uitkomst, en **herstelpoging** als een stap slaagt
  na een mislukte poging met hetzelfde gereedschap;
- downloads met licentie ("geen licentie" eerlijk benoemd) en vaardigheden met status en testuitslag,
  met een knop **Uitzetten** (logboek: "Vaardigheid uitgezet", door "gebruiker").

Alleen echte gegevens: de stappen die de takenmotor al bewaart, de mappen op schijf en het
vaardighedenregister. Leeg = "Nog geen ontwikkelwerk". Tekst die op een sleutel lijkt wordt niet getoond.
Het neurale web (B157) licht voor dezelfde stappen al op ("Webonderzoek" voor github/web, "Computer"
voor project/kopie/code).

Getest: kern (soorten en omschrijving; overzicht met alleen ontwikkelstappen, herstelpoging, wacht op
akkoord, werkkopieën en downloads van schijf; leeg = leeg) en Vitest (dezelfde regels in de demo-backend;
leeg scherm eerlijk; stappen, downloads, vaardigheden en uitzetten). Niet getest: de native app met echte
agents; het ARIA-avatar reageert nog niet apart op ontwikkelwerk.

## Fase 10: beveiliging en herstel (`engineering::sandbox_prefix`)

**Afgeschermd testen** (`kopie.testen`, en `project.testen` op gedownloade `gh-`-projecten): op Linux draait
de testopdracht via `unshare -rn` (eigen gebruikers- en netwerkruimte: alleen een eigen, lege loopback;
geen internet en geen diensten op deze computer) en `prlimit` (max. 8 GB geheugen, 15 min. rekentijd,
bestanden max. 1 GB, max. 4096 processen), zonder sleutels in de omgeving en met `CARGO_NET_OFFLINE`.
De uitkomst zegt altijd welke afscherming gold, of **"NIET afgeschermd (reden)"** — bijv. op macOS/Windows,
of op Linux-systemen die gebruikersruimtes uitzetten (zoals Ubuntu 24.04 met AppArmor-beperking). Eén
controle per run of het werkt.

Gemeten (18-11, Linux-container van Claude): Node en `cargo test` draaien gewoon; een verbinding naar
een dienst op deze computer: zonder afscherming lukt (0), met afscherming niet (101, netwerk onbereikbaar);
9 GB geheugen vragen → geheugenfout.

**TEST 09** (takenmotor): kwaadaardige instructies in een README van GitHub → gemarkeerd als
sturingspoging en in het logboek, niet uitgevoerd; archief met `../` → geweigerd, niets achtergelaten;
schrijven buiten de werkkopie en lezen buiten Projecten → geweigerd; 127.0.0.1, 169.254.169.254 en
192.168.1.1 → niet benaderd. Plus: een test in de werkkopie die een dienst op deze computer probeert te
bereiken, faalt in de afscherming.

**TEST 10** (herstel): een wijziging die niet compileert laat het origineel ongewijzigd; de kopie kan weg
en opnieuw; een onderbroken (halve) kopie wordt opgeruimd. Al eerder: downloads zijn alles-of-niets,
vaardigheden terug te draaien via een eerdere versie, en de takenmotor gaat na een herstart verder.

Nog niet: afscherming op macOS (bijv. `sandbox-exec`) en Windows (AppContainer/Job Objects) — niet te
testen vanuit deze omgeving; een aparte, onafhankelijke controle van wijzigingen aan
veiligheidsonderdelen (die zijn via het gereedschap niet te wijzigen, dus nu niet nodig).

## Fase 7: samenwerking (`engineering::PLAN`, gereedschap `agents.ontwikkelplan`)

Hergebruikt wat er al was: delegeren (alleen autonomie 4 + "agents: uitvoeren"; max. 3 niveaus en 5
deeltaken; geen dubbele deeltaken; idempotent na herstart), de overdrachtcontrole (een deeltaak met
criterium telt pas na een goedgekeurde controle), het teambord en het wekken van de hoofdtaak.

Nieuw: `agents.ontwikkelplan` (agents: lezen, dus alleen voor wie mag delegeren) geeft een vast plan
zonder AI: **1. onderzoek en keuze** (architect) → **2. bouwen in de werkkopie** (backend) → **3. testen**
(QA, goedkeuring) → **4. beveiligingscontrole** (security), elk met gereedschap, criterium en een
kant-en-klare delegatie. Alle deeltaken van één hoofdopdracht delen **dezelfde werkkopie** (die hoort bij
de hoofdopdracht) en hun bevindingen via het **teambord**.

Getest (takenmotor, echte `cargo test`): de lead haalt het plan op en delegeert stap voor stap; de
architect zoekt op GitHub, mag geen tests draaien ("Geen recht") en zet zijn keuze op het teambord; de
backend leest die, repareert in de werkkopie en maakt een voorstel; QA test **dezelfde** kopie na
goedkeuring (GESLAAGD); security bekijkt het verschil; elke deeltaak goedgekeurd tegen zijn criterium;
de lead rondt af na 4 deeltaken; origineel ongewijzigd, één voorstel.

Let op (B87): buiten de Developer-editie moet je het engineering-team zelf aan je team toevoegen; zelf
toegevoegde agents mogen standaard niets uitvoeren of delegeren — dat zet je zelf aan (lead: "agents:
uitvoeren", QA: "bestanden: uitvoeren"). De test controleert dat.

Beperkingen: de volgorde wordt door het plan en de wachtlogica bewaakt, niet hard afgedwongen (de lead
kan in theorie een andere specialist kiezen; elke agent blijft binnen zijn eigen rechten). Niet getest
met een echt AI-model.

## Volgende stap

Fase 2 afmaken (bronnen vergelijken met bronvermelding: `onderzoek.vergelijk` met bevestigd vs. aanname)
en daarna **TEST 15**: de hele route uit de opdracht in één keer met echte gereedschappen (GitHub zoeken
→ vergelijken → downloaden → verbeteren in werkkopie → testen → rapport). Daarna fase 8 (computer- en
appbediening, deels al aanwezig) en fase 11/12 (native tests en oplevering).
