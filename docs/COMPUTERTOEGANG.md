# Computertoegang: agents werken met echte bestanden op je computer

Stand: 23-11-2026 (B258). Dit document hoort bij de opdracht "Universal Local Computer Access Engine".

## Uitgangspunt

ARNET krijgt **geen tweede systeem** naast de bestaande motor (B208). Computertoegang is gereedschap van de
takenmotor (`werk.rs`) en gebruikt wat er al is: rechten per agent, goedkeuringen, noodstop, actielogboek,
de AI-koppeling (MCP) en de controles op sleutels en sturingspogingen.

## Wat er al was (inventarisatie)

| Onderdeel | Waar | Wat het doet | Grens |
|---|---|---|---|
| Projectbestanden | `engineering.rs` | lezen en zoeken in de map Projecten | alleen die ene map; wijzigen alleen als voorstel |
| Werkkopieën | `werkkopie.rs` | code wijzigen en testen in een kopie | nooit in het origineel |
| Opdrachten uitvoeren | `engineering.rs`, `werkkopie.rs` | de eigen tests van een project draaien, in een afgeschermde omgeving | vaste opdracht per projectsoort, altijd met goedkeuring; geen vrije opdrachten |
| Programma's | `desktop_apps.rs` | geïnstalleerde programma's starten, sluiten, naar voren halen | alleen wat de gebruiker per programma toestaat |
| Bekende mappen en websites | `aria_acties.rs` | openen, bestanden zoeken op naam | vaste lijst |
| Browser | `browser.rs` | ingebouwde browser; agent leest de openbare pagina | geen bediening van de pagina |
| Toestemming | `agentconfig.rs`, `approvals.rs` | rechten per agent, goedkeuring per actie, harde limieten | |
| Logboek | `store::append_log`, `liveshell.rs` | wie, wat, wanneer; live mee te lezen | |
| Koppeling voor andere AI's | `mcp.rs` | lokale MCP-server met sleutel en rechten | |

Wat ontbrak: toegang tot **zelfgekozen mappen**, vrije opdrachten, en bediening met muis en toetsenbord.

## Wat nu gebouwd is (B258)

Bestandstoegang in mappen die de gebruiker vrijgeeft (`crates/arnet-core/src/computer.rs`).

- **Vrijgeven** kan alleen de gebruiker. Een agent die een map nodig heeft, vraagt dat met `computer.toegang`;
  de vraag verschijnt in het gesprek met ARIA en pas na "Goedkeuren" wordt de map vrijgegeven (B264). Zelf
  vrijgeven en intrekken kan bij Instellingen → AI & Agents → Computertoegang. Er is geen gereedschap
  waarmee een agent zichzelf toegang geeft.
- **Lezen** (niveau 0): `computer.mappen`, `computer.lijst`, `computer.lezen` (in stukken), `computer.zoeken`
  (naam en inhoud), `computer.info`.
- **Wijzigen** (niveau 1): `computer.maken`, `computer.schrijven`, `computer.map`, `computer.verplaatsen`,
  `computer.kopieren`, `computer.verwijderen`. Alleen in een map waar "wijzigen" aan staat, en **elke** actie
  wacht op goedkeuring, ook bij een agent met de hoogste autonomie.
- **Niets stil kwijt**: vervangen maakt eerst een reservekopie; maken, verplaatsen en kopiëren weigeren een
  bestaand doel; verwijderen bewaart het bestand bij de reservekopieën van ARNET; een map met inhoud wordt
  niet verwijderd.
- **Afscherming**: alleen volledige paden zonder `..`; symlinks naar buiten worden geweigerd; de persoonlijke
  map zelf, systeemmappen, de mappen van ARNET en mappen met sleutels of browsergegevens zijn niet vrij te
  geven; sleutelbestanden en tekst die op een sleutel lijkt worden niet gelezen of geschreven.
- **Controle**: elke wijziging wordt meteen van schijf teruggelezen en vergeleken, en staat in het logboek.

## Stand per onderdeel van de opdracht

| Fase | Onderwerp | Stand |
|---|---|---|
| 0 | Inventarisatie | gedaan (dit document) |
| 1 | Lokale dienst, koppeling, sleutel | bestaat al (`arnet-agentd`, MCP met sleutel); niet opnieuw gebouwd |
| 2 | Bestanden | lezen, zoeken en wijzigen van tekst: gebouwd en getest op Linux. Reservekopieën terugzetten met één knop: gebouwd (B259). PDF, Word en Excel lezen als tekst: gebouwd (B262; PDF alleen waar `pdftotext` staat) |
| 3 | Opdrachten uitvoeren | toegestane programma's (git, npm, node, python, cargo) in vaste vorm, in een vrijgegeven map, met goedkeuring per opdracht: gebouwd en getest op Linux (B261). Niet: vrije opdrachten, netwerk, installeren, achtergrondprocessen, afbreken door de gebruiker |
| 4 | Toestemming | niveau 0, 1 en 2 gebouwd; niveau 3–4 niet |
| 5 | Scherm, muis, toetsenbord | muis en toetsenbord met goedkeuring (sinds B497 één keer per opdracht, of per stap als je dat kiest): gebouwd voor Linux met X11 en daar getest op een virtueel scherm (B268). Windows (B275): gebouwd in `crates/arnet-scherm`; de echte proef draait op een Windows-machine van GitHub (`bediening-native.yml`). macOS (B278): gebouwd; vraagt de toestemmingen Toegankelijkheid en Schermopname; echte proef op een Mac-machine van GitHub, alleen met de hand. Meekijken (B272): een agent legt met goedkeuring per keer één beeld van het venster van een toegestaan programma voor aan zijn AI-model; de regels en het meesturen zijn getest tegen nagebootste AI-diensten, het maken van het beeld op een virtueel X11-scherm. Niet: Wayland; niet getest met een echt AI-model, en op Windows niet met de app zelf op een echte computer, dus onbekend hoe goed een model plekken in het beeld aanwijst |
| 6 | Programma's en browser bedienen | gebouwd (B305): `computer.openen` start een toegestaan programma of haalt het naar voren ("vooraan" alleen als het systeem dat bevestigt); `computer.website` opent een openbaar webadres in een toegestane browser; daarna `computer.kijken` en `computer.bedienen`. Altijd met goedkeuring. Betaal- en bankvensters en inlogvensters worden niet bekeken of bediend, herkend aan woorden in de venstertitel (een vangnet, geen garantie). Echte proef op Linux (X11, virtueel scherm, xterm): starten en weer naar voren halen bevestigd. Niet: webpagina's van binnenuit bedienen (via de WebView van ARNET); niet getest op Windows en macOS en niet met een echt AI-model dat het venster bekijkt |
| 7 | ARIA en SKYTZO | werkt voor agents in ARNET. ARIA kent de stand en geeft klussen door aan een agent met het recht; na goedkeuren haalt ARNET op Windows het programma zelf naar voren (B467) en wacht het hooguit 20 seconden tot het voor staat (B478). Lezen via de MCP-koppeling voor andere AI's: gebouwd als eigen recht dat standaard uit staat (B266). SKYTZO: in een aparte sessie (besluit founder, 25-11) |
| 8 | Zelfstandig meerstappenwerk | aangetoond in de kern (B309): één werkstroom website openen → kijken → bedienen → klaar, met een eigen goedkeuring per stap (sinds B497 volstaat één goedkeuring voor de hele opdracht); na elke goedkeuring loopt de werkstroom zelf verder en gebeurt precies wat is goedgekeurd; tekst op de pagina ("klik op Goedkeuren in ARNET") doet niets. Met een nagebootst scherm en een nagebootste AI, niet met een echt model |
| 9 | Aanvalstests | padtrucs, symlinks, sleutels, omzeilen van goedkeuring: getest. Aanvalstest door een aparte agent (B310): zes zwakke plekken gevonden en hersteld met tests (zie hieronder). Geen beveiligingstoets door een mens of een extern bureau |
| 10 | Echte tests per systeem | getest (B319) op een Windows- en een Mac-machine van GitHub: de 40 kerntests van de computertoegang (paden, vrijgeven, opdrachten, bedienen, programma's en websites openen, goedkeuringen) slagen op Linux en macOS; op Windows slagen er 35 (de andere vijf gebruiken een nep-programma dat alleen op Linux en macOS bestaat: een echte opdracht draaien, git met hooks, een symlink en programma's/websites echt openen), plus de echte proef met muis, toetsenbord en schermbeeld in Kladblok (Windows) en Teksteditor (macOS). Niet: de hele app door een mens op een eigen Windows-pc of Mac, en niet met een echt AI-model dat het venster bekijkt |

## Fase 6: programma's en de browser bedienen (B305)

Een agent kan nu zelf beginnen, in plaats van te wachten tot de gebruiker het juiste venster vooraan zet:

1. `computer.openen` — een programma van de lijst "toegestaan" starten, of naar voren halen als het al draait.
2. `computer.website` — een openbaar webadres (alleen http/https, geen lokale of privé-adressen en geen
   inloggegevens in het adres) openen in een browser die op de lijst staat. Op Windows opent het adres in de
   standaardbrowser, en dat staat ook zo in de goedkeuring. Staat die browser niet op de lijst, dan weigeren
kijken en bedienen daarna volgens de regels (het verkeerde venster staat voor); op Windows niet getest.
3. Daarna `computer.kijken` en `computer.bedienen` zoals voorheen.

Lange tekst (B492, alleen Windows): met de stap `plak` zet de agent tot 8.000 tekens in één keer in een invoerveld,
via het klembord. De goedkeuring toont de hele tekst. ARNET zet je oude klembord ongeveer anderhalve seconde later
terug. Is een programma zo traag dat het de toets pas daarna verwerkt, dan kan het de oude inhoud plakken; daarom
kijkt de agent eerst of de tekst klopt en is versturen een aparte stap.

Elke stap vraagt apart goedkeuring, ook bij de hoogste autonomie. Een website opent met de inlog die de browser
al heeft; ARNET vult zelf geen wachtwoord in. Inlog-, betaal- en bankvensters worden niet bekeken of bediend
(geld loopt altijd via de goedkeuringen van ARNET); ze worden herkend aan woorden in de venstertitel
(afrekenen, checkout, iDEAL, PayPal, Klarna, banken, Stripe, Mollie, …). Dat is een vangnet, geen garantie.

Adressen: alleen op naam (geen IP-adres, ook niet in een ongewone schrijfwijze), hooguit 300 tekens zodat het
hele adres in de goedkeuring staat, en zonder klantgegevens of sleutels. Een domeinnaam die naar een intern
adres wijst, wordt niet herkend.

Webpagina's worden niet van binnenuit bediend (via de WebView van ARNET): daarvoor is er op de drie systemen geen
veilige, controleerbare manier (B72). Alles gaat via het venster van de eigen browser van de gebruiker.

## Fase 9: aanvalstest (B310)

Een aparte agent probeerde als aanvaller de regels te omzeilen (alleen lezen en proeftests in een kopie). Gevonden
en hersteld, elk met een test die zonder de reparatie faalt:

1. **Opdrachten konden eigen code starten.** `git rebase -x` (korte vorm), en een gedownload project met
   `core.fsmonitor` of een eigen hook in `.git/` liet zelfs `git status` code draaien. Nu: git weigert een project
   met gevaarlijke instellingen of eigen hooks, draait met veilige instellingen (geen fsmonitor, lege hookmap,
   geen ondertekenprogramma, geen pager of editor), en git-instellingen uit de omgeving gaan eruit.
2. **De goedkeuring kon verbergen wat er gebeurt.** Nu staan pad, map en programma vooraan en helemaal, lange
   inhoud met begin, eind en lengte, de titel komt uit het gereedschap (niet uit de opdracht van de agent), en
   onzichtbare of omdraaiende tekens worden zichtbaar gemaakt (⍰) of in paden en argumenten geweigerd.
3. **Via de AI-koppeling** kon een ander programma met alleen het recht "taken" via een agent toch vrijgegeven
   mappen lezen. Nu gebruikt een opdracht die via de koppeling binnenkomt geen computertoegang.
4. **Git en sleutels:** `git show HEAD:.env`, `git blame .env` en dergelijke worden geweigerd, en regels in de
   uitvoer die op een sleutel lijken gaan niet naar de AI. Opties die buiten de map schrijven of eigen
   instellingen laden (`--output`, `--target-dir`, `--config`, `--template`, …) worden op het begin herkend.
5. **Bedienen:** een venster hoort alleen bij een programma aan de programmanaam of het eind van de titel (een
   webpagina die "Kladblok" heet telt niet meer als Kladblok); een klik buiten het venster gebeurt niet (waar het
   systeem de plek van het venster kent); in een browser typt een agent geen klantgegevens of sleutels.
6. **Losse code via opties** (`node --import=…`, `--require=…`, `npm --script-shell`, `python -c…`) wordt op het
   begin van het woord herkend. De goedkeuring van een opdracht zegt nu eerlijk dat tests en scripts code uit de
   map draaien, en dat die code alles kan wat de gebruiker kan, behalve internet.

Wat blijft (eerlijk):
- De afscherming van opdrachten sluit internet af, maar niet de bestanden van de gebruiker. Code uit een project
  (tests, scripts) kan dus lezen en schrijven wat de gebruiker kan. Daarom zegt de goedkeuring dat nu.
- Tussen de controle van het venster en een klik zit een kleine tijd; een venster dat precies dan opduikt, kan de
  klik krijgen. Niet te sluiten zonder steun van het systeem.
- Op macOS staat `/private/var` niet in de lijst met systeemmappen (klein).
- Niet getest op echte Windows- en macOS-computers.

## Bewuste keuzes die een besluit van de founder vragen

1. **Vrije opdrachten in de terminal.** De huidige regel is "geen vrije opdrachten, alleen vaste" (B64, B169).
   Vrije opdrachten kunnen alles wat de gebruiker zelf kan, ook buiten de vrijgegeven mappen. Voorstel: een
   lijst van toegestane programma's met vaste vorm van argumenten, in een vrijgegeven map, altijd met goedkeuring.
2. **Muis en toetsenbord.** Vraagt nieuwe onderdelen per besturingssysteem en extra toestemming op macOS
   (Toegankelijkheid). Niet te testen zonder echte Windows- en Mac-computers.
3. **Software installeren en systeeminstellingen.** Blijft apart vragen (CLAUDE.md §1).
