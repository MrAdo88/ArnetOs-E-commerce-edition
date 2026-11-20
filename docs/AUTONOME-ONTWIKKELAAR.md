# ARIA als autonome ontwikkelaar (B167)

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
| 2 | Internetonderzoek (zoekmachine-adapter) | ✅ code + tests; zie beperkingen | `web.zoeken` (Brave/Wikipedia), `github.zoeken`, `github.vergelijken` (bevestigd vs. niet gecontroleerd); echt in TEST 15 |
| 3 | Downloadbeheer (broncode-archief, padcontrole, quarantaine) | ✅ code + tests; zie beperkingen | 4 tests `broncode.rs` + 1 takenmotortest; echt gedownload |
| 4 | Code-index (symbolen, afhankelijkheden) | ✅ code + tests; zie beperkingen | 4 tests `codekaart.rs` (o.a. op de echte ARNET-broncode) + 1 takenmotortest |
| 5 | Codeerlus in afgeschermde kopie | ✅ code + tests; zie beperkingen | 5 tests `werkkopie.rs` (o.a. echte `cargo test` rood → groen) + TEST 06 door de takenmotor |
| 6 | Gecontroleerde zelfuitbreiding (vaardigheden) | ✅ code + tests; zie beperkingen | 3 tests `vaardigheden.rs` + TEST 07/08 door de takenmotor; schema V54 |
| 7 | Samenwerking agents | ✅ code + tests; zie beperkingen | `agents.ontwikkelplan` + samenwerkingstest door de takenmotor (5 agents, echte cargo test) |
| 8 | Computer- en appbediening | ✅ hergebruik ARIA-acties (B124–B162) + `project.werkruimtes`, `app.fouten` | 1 kerntest; ARIA-acties native Linux bewezen in B162 |
| 9 | Dashboard | ✅ code + tests; zie beperkingen | 2 kerntests `ontwikkeling.rs` + 4 Vitest-tests; zichtbaar in de rechterbalk (Team) |
| 10 | Beveiliging en herstel | ✅ Linux en macOS afgeschermd zonder netwerk (macOS bevestigd op een GitHub-Mac, B185); Windows begrensd met een taakobject maar **netwerk open** (eerlijk gemeld, B187) | 2 tests `werkkopie.rs` + TEST 09 door de takenmotor |
| 11 | Eind-tot-eindtests en native tests | ✅ TEST 15 echt uitgevoerd op Linux, Windows en macOS (GitHub-machines, B185); ❌ echte AI-route met kleine CPU-modellen niet gelukt | `echte_route_test15` + schermafbeeldingen echte app |
| 12 | Integratie en oplevering | ✅ samengevoegd met main (o.a. PR #377), CI groen, documentatie en acceptatieoverzicht | dit document |

**Totaal (19-11): alle 13 fasen gebouwd, getest en samengevoegd. Nog open: bewijs met een echt (sterker) AI-model, GitHub met een echte sleutel, echte installatie van een codeerhulp, en netwerkafsluiting op Windows. Zie "Oplevering".** Niet meer beweren dan dit.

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

**Pushen, conflicten en pull request (B181):** `git.pushen` (goedkeuring; alleen `arnet/…`, nooit geforceerd, eigen git-inlog),
`git.conflicten` (alleen lezen) en `github.pr_maken` (goedkeuring; altijd concept; zonder sleutel een link). Met `github_token`
in de keyring ook privé-repositories lezen en downloaden. Nooit samenvoegen, nooit Actions.

**Toepassen (B179):** `kopie.toepassen` (goedkeuring) zet het verschil als branch `arnet/<opdracht>-<titel>` met één
commit in het echte git-project, via een tijdelijke worktree (werkmap en huidige branch onaangeroerd, geen hooks,
nooit pushen). Overnemen doet de ontwikkelaar zelf (`git merge arnet/...`).

Beperkingen (eerlijk): tests van een project draaien **echte code**. Sinds fase 10 (B173) zijn ze op Linux
afgeschermd (geen netwerk, limieten); op macOS en Windows nog niet (dan staat "NIET afgeschermd" in de
uitkomst). Altijd: vaste opdrachten, time-out, sleutelvrije omgeving en jouw goedkeuring.
De AI-kant (een echt model dat zelf de bug vindt) is niet getest; de test gebruikt vaste AI-antwoorden.

## Aanvulling B182: downloads annuleren, afhankelijkheden en licenties

- Download van broncode: voortgang zichtbaar (rechterbalk), annuleren via de noodstop of door de werkstroom te
  stoppen (elke MB gecontroleerd, niets blijft achter). Pauzeren bewust niet (max. 50 MB).
- `code.afhankelijkheden` (lezen) en `code.licenties` (web: lezen, crates.io/npm/PyPI, max. 25) met waarschuwingen.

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

**Niet hetzelfde als "Skills" in de Task Commander (B164):** dat zijn opdracht-sjablonen die de gebruiker zelf maakt
voor één agent (met [velden]). Vaardigheden hier zijn reeksen lees-gereedschap die agents zelf voorstellen,
testen en (na goedkeuring) activeren. Beide bestaan naast elkaar; aparte tabellen (`skills` V54, `vaardigheden` V56).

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

**Aanvulling B184:** ook macOS heeft nu een plan: `sandbox-exec` met een profiel dat alle netwerk weigert
(geen geheugenlimiet). Bevestigd op macOS 15 (GitHub-Mac, B185).

**Aanvulling B187 (Windows):** een taakobject (job object) om het testproces: max. 8 GB geheugen, 15 min.
rekentijd per proces, max. 1024 processen; bij afbreken of na afloop stopt de hele procesboom. **Geen**
netwerkafsluiting (vraagt beheerdersrechten of een AppContainer); de uitkomst zegt daarom "NIET afgeschermd
(…); wel zonder sleutels …; begrensd met een Windows-taakobject …".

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

Nog niet: netwerkafsluiting op Windows (AppContainer of firewall); een aparte, onafhankelijke controle van wijzigingen aan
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

## Fase 2 (afgemaakt): vergelijken met bronnen (`github::compare_text`, gereedschap `github.vergelijken`)

Vergelijkt 2–5 openbare repositories in **één** zoekverzoek (`repo:a/b repo:c/d`, spaart de limiet van 60
per uur): sterren, licentie met soort (ruim / beperkt copyleft / streng copyleft / geen / onbekend), dagen
sinds de laatste wijziging, gearchiveerd, open issues en de **bron-URL**. Een vaste, uitlegbare regel (geen
AI) kiest: gearchiveerd of zonder licentie valt af; daarna licentie > onderhoud > populariteit. De uitkomst
scheidt **"Bevestigd (GitHub API, tijd)"** van **"Niet gecontroleerd (aanname)"**: codekwaliteit, beveiliging,
of het past, en of de licentie samengaat met jouw licentie. Samen met `web.zoeken` (Brave met eigen sleutel,
anders Wikipedia; meerdere aanbieders achter één functie, B158) en `web.lezen` (veilig, B147) is dit het
onderzoeksdeel. Echt uitgevoerd in TEST 15 (zie onder).

## Fase 8: computer- en appbediening (hergebruik + `ontwikkeling.rs`)

Bestaat al en is native op Linux bediend (ARIA Universal, `docs/ARIA-UNIVERSAL.md`, B124–B162): bestanden
zoeken, openen, lezen en samenvatten; programma's starten/sluiten (alleen toegestane); ARNET-schermen en
de ARNET Browser; formulieren (nooit wachtwoord of betaling); alles via één router met rechten en logboek.
Nieuw voor ontwikkelwerk, beide alleen lezen:

- `project.werkruimtes`: projecten met git-tak en aantal wijzigingen, gedownloade projecten met licentie,
  werkkopieën, en met `"tools": true` de ontwikkeltools met versie (`devtools.rs`);
- `app.fouten`: de laatste mislukte stappen van agents en foutregels uit het actielogboek (ingekort,
  zonder sleutels), om fouten in ARNET zelf te onderzoeken.

Een desktopactie telt nooit als gelukt zonder uitkomst van het echte gereedschap (zelfde regel als ARIA).

## Fase 11: eind-tot-eind en native acceptatie

**Native op GitHub-machines (B185, 19-11)** — workflow `autonome-ontwikkelaar-native.yml`:

| Run | Ubuntu 24.04 | Windows 2025 | macOS 15 | Echte AI (Linux, llama.cpp b12038) |
|---|---|---|---|---|
| 1 | ✅ | ✅ (NIET afgeschermd, zoals bedoeld) | ✅ tests en **afscherming bevestigd** ("geen netwerk (macOS-sandbox)", cargo test GESLAAGD); ❌ download: gedeelde limiet 60 GitHub-verzoeken/uur (eerlijk gemeld) | ❌ Qwen2.5 1,5B: stap zonder naam, daarna klaar zonder bewijs → ARNET markeerde "niet nagekeken"; 1 rekenkern |
| 2 | ✅ | ✅ | ✅ ook TEST 15 met download (alleen-lezen workflowsleutel in de test) | ❌ Qwen2.5 1,5B verzon de actie "werkruimte" en meldde klaar zonder bewijs; ARNET keurde 3× af (criterium), origineel ongewijzigd |
| 3 | ✅ | ✅ | ✅ (alles opnieuw groen, ook TEST 15) | ❌ Phi-3 mini 3,8B: maar 1,2 woorddeeltjes per seconde op de gratis machine (4 rekenkernen, geen videokaart); het gesprek liep na 3 rondes over de grens van 4096 tekens-eenheden en het model gaf daarna onzintekst. ARNET weigerde elk onbruikbaar antwoord ("Geen bruikbaar antwoord van de AI"), **origineel ongewijzigd**, niets als geslaagd gemeld |
| 4 | – | ❌ nieuwe test verwachtte een foutcode; Windows geeft 0 bij het sluiten van een taakobject (procesboom stopte wel binnen 10 s) | – | – |
| 5 (B187, alleen Windows) | – | ✅ 58 tests incl. `windows_taakobject_stopt_de_hele_procesboom` (ping van 60 s gestopt); TEST 15 met echte download (obi1kenobi/cargo-semver-checks, Apache-2.0), `cargo test: GESLAAGD`, uitkomst: "NIET afgeschermd (…); wel zonder sleutels …; begrensd met een Windows-taakobject …" | – | – |
| 6–9 (B188, GitHub Models) | ✅ (testselectie + TEST 15) | – | – | ❌ GitHub Models gaf alleen "OK" (ook voor een gewoon `curl`-verzoek met de workflowsleutel): GitHub Models is sinds 30-07-2026 door GitHub stopgezet (bevestigd in de documentatie van GitHub). ARNET las de sleutel uit de keyring, stuurde die mee en weigerde het onbruikbare antwoord ("onverwacht antwoord: OK"); origineel ongewijzigd |

**Conclusie echte AI (eerlijk):** de echte AI-route is op GitHub-machines **niet** gelukt. De oorzaak is het model,
niet ARNET: kleine modellen die zonder videokaart draaien zijn te zwak of te traag voor het meerstappige
repareerwerk. Wat wél bewezen is met een echt model: ARNET stuurt de echte AI aan via de echte takenmotor,
weigert verzonnen acties, onzin en "klaar" zonder bewijs, en laat het origineel altijd ongemoeid. Het bewijs
dat een échte AI een fout echt repareert, moet nog komen met een sterker model: op de computer van de founder
(Ollama, bijv. qwen2.5-coder 14B) of met een eigen AI-sleutel. Dat staat open bij "Taken buiten Claude".

Conclusie platformen: de testselectie (58 tests) en TEST 15 (echte GitHub-zoektocht, vergelijking, download van de
gekozen bibliotheek, werkkopie, test, voorstel) slagen op alle drie de systemen.

**TEST 15 (echte route)** — `werk::tests::echte_route_test15` (niet in CI; draaien met
`cargo test --lib echte_route_test15 -- --ignored --nocapture`). Alle gereedschap echt, alleen de keuzes van de
AI vastgelegd (er draait geen taalmodel in deze omgeving). Uitkomst 18-11 (Linux-container van Claude):

| Stap | Uitkomst |
|---|---|
| `github.zoeken` "semver" (Rust) op api.github.com | 10 echte resultaten |
| `github.vergelijken` beste 3 | obi1kenobi/cargo-semver-checks (Apache-2.0, 2 dagen) **voorkeur**; dtolnay/semver (Apache-2.0, 147 dagen); rust-lang/rust-semverver **afgevallen: gearchiveerd**; met bron-URL's, "bevestigd" en "niet gecontroleerd" |
| `github.downloaden` | gelukt (962 bestanden, 36 MB, licentie "GEEN" eerlijk gemeld) — **let op:** het netwerk van deze omgeving staat alleen de eigen repository toe, dus is via `ARNET_ECHT_DOWNLOAD` MrAdo88/ArnetOs-E-commerce-edition gedownload in plaats van de gekozen bibliotheek |
| werkkopie van het eigen project `semver-hulp`, lezen, verbeteren (`is_prerelease`) | gelukt; origineel ongewijzigd |
| `kopie.testen` (goedkeuring) | `cargo test: GESLAAGD`, **Afgeschermd: geen netwerk, limieten** |
| `kopie.voorstel` + klaar | voorstel met diff opgeslagen; opdracht COMPLETED |

**Native Linux (echte app):** `npx tauri build --debug --no-bundle`, gestart op een virtueel scherm (Xvfb,
1600×1000) met de echte kern en de gegevens van TEST 15 (`ARNET_ECHT_DATA=1`), bediend met de muis
(xdotool): rechterbalk → **Team** → blok **Ontwikkeling** toont de echte stand (1 werkkopie, 1 download,
laatste stap "Voorstel … QA- en testspecialist") en na scrollen alle stappen (wijziging, code lezen, …).
Aandachtspunt: op 1000 px hoogte is het bovenste deel van de balk klein omdat het gesprek bewust minstens
420 px krijgt (B162); scrollen werkt.

**Later gedaan (19-11, B185):** native Windows en macOS op GitHub-machines, zie "Fase 11" hieronder.

## Acceptatieoverzicht (TEST 01–15)

| Test | Stand | Bewijs |
|---|---|---|
| 01 Repository zoeken | ✅ echt | `github::tests::zoeken_…`, `echt_openbare_repository_onderzoeken`, TEST 15 |
| 02 Repository analyseren | ✅ | `github` bestandenlijst/bestand lezen; `codekaart::eigen_broncode_van_arnet` (echte code) |
| 03 Klonen in afgeschermde map | ✅ echt (eigen repo) | `broncode::tests::download_…`, `echt_downloaden`, TEST 15 |
| 04 Internetonderzoek + vergelijking | ✅ echt | `github::vergelijken_…`, `web.zoeken`-takenmotortest, TEST 15 |
| 05 Download controleren, kapot archief weigeren | ✅ | `broncode::uitpakken_weigert_…`, `eigen_map_…_kapot_archief_…` |
| 06 Bug zelf repareren | ✅ (echte cargo) | `werk::qa_agent_repareert_een_bug_in_een_werkkopie_…` |
| 07 Nieuwe vaardigheid | ✅ | `werk::agent_bouwt_test_en_gebruikt_een_vaardigheid_…`, `vaardigheden::tests` |
| 08 Rechten blijven gelden (ook via delegatie/vaardigheid) | ✅ | idem + `engineering_team_werkt_samen_…` (architect: Geen recht), bestaande delegatietests |
| 09 Veiligheid (instructies, archieven, paden, netwerk) | ✅ (Linux afgeschermd) | `werk::grenzen_van_de_autonome_ontwikkelaar`, `werkkopie::code_van_buiten_kan_geen_netwerk_…` |
| 10 Herstel en terugdraaien | ✅ | `werkkopie::mislukte_wijziging_…`, vaardigheden-versies, downloads alles-of-niets |
| 11 AI-dienst valt uit | ✅ (bestaand) | `agentconfig::local_first_is_free_and_paid_takeover_needs_explicit_permission`, `missing_provider_usage_is_unknown_cost_not_free`, `werk::herstel_herkent_de_echte_ollama_melding` |
| 12 Dashboard toont echte stand | ✅ native Linux | `ontwikkeling::tests`, `DevActivity.test.tsx`, schermafbeeldingen echte app |
| 13 Hervatten na onderbreking zonder dubbel werk | ✅ | `werk::noodstop_annuleren_en_herstel_na_onderbreking`, werkkopie "bestaat al", idempotente delegatie |
| 14 Windows/macOS/Linux | ✅ native (GitHub-machines) | Workflow `autonome-ontwikkelaar-native.yml` run 2: Ubuntu 24.04, Windows 2025 en macOS 15 groen (testselectie + TEST 15); macOS-afscherming bevestigd, Windows eerlijk "NIET afgeschermd" (B185) |
| 15 Echte geïntegreerde route | ✅ echt (download: eigen repo, zie boven) | `werk::echte_route_test15` |

## Oplevering (fase 12)

Alles staat op de branch `claude/aria-autonomous-developer-pxylh5`, gebouwd op de laatste main; alle stappen
van `command-center.yml` lokaal groen (SHA's per fase in `docs/BESLISSINGEN.md` B167–B175 en de commits).

**Open, niet door Claude op te lossen:**
1. ~~Samenvoegen met main~~ — gedaan (PR #377 en eerder).
2. ~~Native Windows en macOS~~ — gedaan op GitHub-machines (B185); Windows begrensd maar niet netwerkvrij (B187).
3. Met een **echt, sterker AI-model** de route laten lopen: op GitHub-machines lukte het niet met kleine modellen
   (B185). Nodig: Ollama met bijv. qwen2.5-coder 14B op de computer van de founder, of een eigen AI-sleutel.
4. GitHub met een **echte sleutel** (privé-repo's, echte concept-PR) en een **echte installatie** van een codeerhulp: op de computer van de founder.
