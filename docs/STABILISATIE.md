# ARNET Desktop — stabilisatieplan (featurestop)

**Ingangsdatum:** 11 november 2026. **Status:** afgerond en **opgeheven** door de founder op 13 november 2026 (B106).

**Resultaat:** 16 reparatie-PR's op main (#254, #258, #257, #253/#255, #260, #261, #222, #264, #265, #266, #267, #268, #269, #270, #271, #272); 24 achterhaalde/vervangen PR's gesloten (branches bewaard). Getest met alle stappen van `command-center.yml` lokaal, omdat GitHub Actions sinds 11-11 niet draait (betalingsachterstand). Nog open: één bevestigingsrun op main en een native Windows/macOS-test zodra Actions weer werkt.

## Doel

Een voorspelbare, veilige en bruikbare Windows/macOS/Linux-desktopapp maken met de
**huidige** functies. Niet op basis van meer PR's of groene rapporten, maar op basis
van bewezen werkend gedrag in de geïnstalleerde app en controleerbare merges naar `main`.

## Werkafspraken

1. **Feature freeze:** geen uitbreiding van functies of volgende productfases. Bestaande
   feature-PR's blijven intact en bevroren. Geen merge van een PR als daardoor nieuwe
   productfunctionaliteit op `main` terechtkomt.
2. **Één schrijvende ARNET-automatisering**; andere monitoring blijft alleen-lezen.
   Claude/Copilot mogen nooit ongemerkt in dezelfde actieve branch werken. Check
   actuele branch-SHA voordat je iets wijzigt.
3. **Beperk werk-in-uitvoering:** eerst een bestaande onafhankelijke bugfix afronden;
   vermijd nieuwe gestapelde PR's. Voor noodzakelijke stacked-fixes eerst basis correct
   integreren en uitsluitend de bedoelde diff mergen.
4. **Kleine risicogerichte refactors** zijn toegestaan als het gedrag behouden blijft.
   Begin bij duidelijk gekoppelde modules, gedupliceerde regels en te grote bestanden.
   Geen Big Bang-herbouw, nieuw framework of onnodige formatteerwijzigingen.
5. **Testlagen:** lokaal/gericht bij een kleine fix; unit+integratie+security voor relevante
   code; native Windows/macOS/Linux, OAuth/GPU/audio/systeemprestaties op relevante
   integratie-/release-gates. Verplichte beveiligings-, privacy-, dataverlies- en
   platformchecks blijven bestaan. Geen dure runs dupliceren zonder gewijzigde SHA.
6. **Mergen alleen aantoonbaar veilig:** actuele heads, nette code-diff, geen verborgen
   featurewerk, alle verplichte CI en acceptatie passend bij wijziging, reviews en
   branchregels voldaan, geen bekende ernstige regressie en een rollbackplan.
   PR's die nog Draft zijn of waarvoor bewijs ontbreekt worden **niet** gemerged.
7. **Eerlijk rapporteren:** bug gereproduceerd -> fix -> exacte commit -> testbewijs ->
   merge of concrete blokkade. Een document, controle, mocktest of concept geldt niet
   als bewezen werkende native productfunctionaliteit.

## Uitvoervolgorde

### A — Hoogste prioriteit: kritieke betrouwbaarheid

- Evalueer bestaande SQLite/RustSec-securityblokkade op `main` (o.a. #254), met correcte
  dependency-oplossing, securitytest en onafhankelijke review.
- Controleer databases/migraties/backup/herstel, race conditions en verlies van gebruikersdata.
- Controleer credentials, SSRF/DNS/proxy, updates en expliciete limieten voor betaalde providers.
- Pak de al aanwezige modeldownload-fouten aan (o.a. #253/#255) **pas** na veilige verwerking
  van de onderliggende PR-stack.

**Klaar wanneer:** kritieke bekende fouten ofwel op `main` gerepareerd en bewezen zijn,
of transparant als blocker zijn vastgelegd met precieze oorzaak en eigenaar.

### B — PR-achterstand beperken

- Classificeer elke open PR in: bestaande bugfix/security, gedragsneutrale structuur,
  bevroren feature, verouderd/dubbel, extern geblokkeerd.
- Verifieer voor elke potentieel mergeklare reparatie onafhankelijke tests en exacte SHA.
- Los enkele onafhankelijke reparaties eerst volledig op en merge veilig; behandel
  afhankelijke stacks onderaan beginnend. Verwijder geen feature-werk zonder toestemming.

**Klaar wanneer:** er geen onduidelijke mergeblokkades zijn bij de eerstvolgende
reparaties en het aantal open *reparatie*-PR's aantoonbaar daalt.

### C — Architectuur verstevigen

- Breng de huidige verantwoordelijkheden in kaart voor `arnet-core`,
  Tauri-commandlaag, agent-runtime, React-interface en test/demo-backend.
- Begin met klein en testbaar uitsplitsen van aantoonbare hotspots
  (o.a. `src-tauri/src/lib.rs`, `src/lib/mock.ts`, grote pagina's) wanneer het risico
  en onderhoudsvoordeel concreet zijn.
- Maak afhankelijkheidsgrenzen explicieter en verwijder dubbele bedrijfsregels zonder
  gebruikersgedrag te wijzigen.

**Klaar wanneer:** kritieke wijzigingen lokaal in afgebakende modules kunnen worden
getest zonder regressies en de bestaande kernfuncties hetzelfde werken.

### D — Bestaande workflows bewijzen

- Verifieer met echte geïnstalleerde app: openen/login, ARIA-opdracht -> agent -> toegestane
  handeling -> controleerbaar resultaat, annuleren/herproberen, herstel na crash,
  logboek en gebruikersfeedback.
- Test expliciet waar van toepassing Windows, macOS en Linux; geen mocktest als
  vervanging voor echte OAuth, echt model of systeembesturing.
- Blijf eerlijk over niet-beschikbare hardware, accounts of vereiste gebruikerstoestemming.

**Klaar wanneer:** afgesproken bestaande kernworkflows aantoonbaar op de relevante
platforms werken, of per platform een benoemde blocker hebben.

### E — Stabiele kandidaat

- Alleen een releasekandidaat voorstellen wanneer beveiliging, databehoud, verplichte
  tests en bestaande kernworkflows aantoonbaar voldoende zijn.
- Geen release, publicatie of nieuwe betaalde infrastructuur zonder expliciete toestemming.

## Vast voortgangsbewijs

Meet per rapport: (1) bugs werkelijk gerepareerd en geïntegreerd op `main`,
(2) openstaande reparatie-PR's en afhankelijkheidsdiepte,
(3) kritieke blockers, (4) succes/falen relevante tests op exacte SHA,
(5) native workflows echt PASS/FAIL/NIET GETEST, en
(6) eventuele regressies door de laatste merge.

De bestaande '10 ARNET prompts'-monitor bewaart zijn eerdere vaste meetpunten en noemers.
Tijdens featurestop mogen die balken **niet** worden opgehoogd op basis van nieuwe
features of oppervlakkige commitactiviteit.

## Nulmeting (11 november 2026)

Tijdens GitHub-inspectie waren er **57 open PR's, alle Draft**; **41** waren niet direct
op `main` gebaseerd. Dit is een momentopname, geen bewijs dat alle PR's slecht zijn of
dat alle afhankelijke branches verkeerd zijn. Hermeet op actuele GitHub-data, niet uit
deze tekst. Prioriteit is afmaken en integreren, niet meer PR's tellen.

**Eigenaar van besluit:** founder. Alleen een **nieuw expliciet akkoord** heft de featurestop op.
