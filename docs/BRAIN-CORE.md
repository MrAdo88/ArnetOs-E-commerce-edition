# Brain Core — de bank achter ARIA

Status: **fase 1 t/m 6, 7a en 7b gebouwd** (akkoord founder 30-11, 1-12, 3-12 en 5-12-2026); fase 7c vervalt. ARIA's feiten zitten ook in Brain Core, en alle werkmakers lopen via de regisseur (2-12-2026). Het overzicht per opdracht heeft een scherm in Werkstromen. Fase 6 (3-12-2026): ARIA's geheugenbesluiten uit de chat gaan ook door de bank.
Datum: 2026-11-30. Bron: wens van de founder ("Brain regelt alles binnen de software, het zou een
bank moeten zijn; ARIA is de gesprekspartner") en het ChatGPT-document *ARNET OS — Brain & ARIA
Architectuur*, naast de echte code gelegd.

## In één zin

**ARIA is het loket, Brain Core is de bank.** ARIA praat met jou en geeft opdrachten en informatie
door; Brain Core beheert alles wat ARNET weet, mag en doet, en alles gaat via Brain Core.

```
Jij
 ↕  tekst, spraak, avatar
ARIA — het loket            assistent.rs, intentie.rs, spraak, MicroDuck-avatar
 ↕  één ingang: brain_core
BRAIN CORE — de bank        regie, plan, kluizen, controle
 ├─ Kenniskluis             openbare, ondertekende kennis
 ├─ Geheugenkluis           wat ARNET over jouw bedrijf onthoudt
 ├─ Werk & team             managers en specialisten
 ├─ Gereedschapskluis       tools, koppelingen, MCP
 ├─ Modelkeuze              welk AI-model, lokaal of online
 ├─ Kluisdeur               rechten, goedkeuring, limieten, noodstop
 ├─ Kwaliteitscontrole      geen "klaar" zonder bewijs
 └─ Bewaking                kosten, fouten, snelheid, logboek
 ↕
ARNET CORE — uitvoering     database, agent-runtime, bestanden, browser, koppelingen
```

Let op de volgorde: in het ChatGPT-schema staat Brain **boven** ARIA. Dat klopt niet met hoe het
werkt: jij praat met ARIA, ARIA met Brain Core, Brain Core met de rest.

## Geen nieuw platform (B208)

Regel B208 ("één brein") en `CLAUDE.md` zeggen: **nooit een tweede platform**. Brain Core is daarom
geen nieuwe motor, maar **de naam en de voordeur** voor de kern die er al is. Die kern heet in
`docs/harness/` nu "Harness 2.0" en is volgens `docs/harness/PROGRESS.md` voor ±96% met tests
bewezen (in de echte app nog 0% gemeten).

Brain Core = Harness 2.0 + de kennismodule + één ingang voor ARIA.

## De kluizen naast de code

| Kluis | ChatGPT-naam | Bestaat al als | Stand |
|---|---|---|---|
| Regie en plan | Brain | `werk.rs` (werkstromen, `create_plan`, delegeren), `commander.rs` (Task Commander), `planner.rs` (geplande taken) | bestaat, maar op **drie** plekken |
| Werk & team | Manager / Specialist Agents | `ceo.rs`, `team.rs`, `teambord.rs`, `hulpagent.rs`, de agents | bestaat |
| Kenniskluis | Memory Manager (deel) | `brain.rs`, `brain_shared.rs`, `brain_sync.rs`, `brain_checkpoint*.rs` | bestaat, **los van de rest** |
| Geheugenkluis | Memory Manager (deel) | `geheugen.rs`, `leren.rs`, `growth_memory.rs` | bestaat, verspreid |
| Gereedschapskluis | Tool & Connector Manager | `capabilities::tool_registry`, `werk::TOOLS`, `connector.rs`, `mcp.rs` | bestaat (één register, B234) |
| Modelkeuze | Model Manager | `modelregister.rs`, `modelkeuze.rs`, `agentconfig::resolve` | bestaat |
| Kluisdeur | Security Manager | `approvals.rs`, `agentconfig::permits`, `gevoelig.rs`, `injectie.rs`, noodstop | bestaat |
| Kwaliteitscontrole | Quality Control | `werk::finish` (VERIFYING), `evaluatie.rs`, `reasoning_quality.rs` | bestaat |
| Bewaking | System Monitor | `ai_verbruik.rs`, `dashboard.rs`, `liveshell.rs`, `werkverslag.rs`, `proactive.rs` | bestaat |

Conclusie: **de kluizen zijn er. Wat ontbreekt is de bank zelf: één regisseur en één loketdeur.**

## Wat er nu misgaat

1. **ARIA regelt te veel zelf.** `assistent.rs` roept rechtstreeks o.a. `ai` (22×), `intentie` (12×),
   `modelregister` (11×), `werk` (10×), `planner` (8×), `team`, `shopify`, `bol`, `woo`, `youtube`,
   `studio` en `brain` aan. Het loket loopt dus zelf de kluis in.
2. **Drie planners.** De Task Commander (`commander.rs`), de CEO-agent (`ceo.rs`) en ARIA zelf maken
   elk werk aan. Ze komen wel samen in `werk.rs`, maar er is geen plek die vooraf het overzicht heeft
   en dubbel werk of tegenstrijdige opdrachten voorkomt (ontwerpregel 1 van het ChatGPT-document).
3. **Kennis staat apart.** Brain-kennis werkt alleen met `/brain` en wordt nooit gebruikt bij gewoon
   werk. ARIA en de agents weten dus minder dan ARNET eigenlijk weet.

## De ene ingang

Een nieuwe module `crates/arnet-core/src/brain_core.rs` met één openbare functie (werknaam):

```rust
pub fn verzoek(ctx: &Ctx, v: Verzoek) -> Result<Antwoord, String>
```

`Verzoek` is een vaste lijst, geen vrije tekst:

| Soort | Voorbeeld | Gaat naar |
|---|---|---|
| `Vraag` | "Wat is een marge?" / "Hoeveel verkocht ik deze week?" | kenniskluis of `opdracht::answer_question` |
| `Opdracht` | "Maak een poster voor de zomeractie" | regie → `werk::create_plan` |
| `Plannen` | "Elke maandag om 9 uur een briefing" | `planner::create` |
| `Onthoud` | "Mijn retourtermijn is 30 dagen" | `geheugen::propose` (jij keurt goed) |
| `Stand` | "Wat doet het team?" / "Wat wacht op mij?" | `team`, `teambord`, `approvals` |
| `Stop` | "Stop alles" | noodstop, `werk` annuleren |

Brain Core doet bij **elk** verzoek in deze volgorde:

1. **Kluisdeur:** noodstop, demomodus, rechten van de agent, budget. Faalt er één, dan stopt het hier
   met een uitleg in gewone taal (zoals nu al in `brain::answer`).
2. **Kluis kiezen:** welke kluis dit verzoek afhandelt. Alleen uit de vaste lijst hierboven.
3. **Uitvoeren** via de bestaande module. Niets nieuws: dezelfde functies, dezelfde regels.
4. **Controle:** opdrachten zijn pas klaar na VERIFYING (`werk::finish`).
5. **Logboek:** zoals nu, door de module die het werk doet (geen dubbele regels).

ARIA roept daarna nog maar twee dingen aan: **Brain Core** (alles) en **ai** (alleen om haar eigen
antwoord te formuleren, via de bestaande AI-poort met rechten, budget en "alleen lokaal").

## Wat beschermd blijft

- **Openbaar blijft openbaar, privé blijft privé.** Kennis uit de kenniskluis komt altijd als
  onbetrouwbare gegevens mee, nooit als opdracht (V58). Privégeheugen gaat nooit naar een online
  AI-dienst zonder de bestaande toestemming per aanbieder.
- **Niets dat iets verandert zonder goedkeuring.** Schrijven naar buiten blijft via `approvals.rs`,
  hooguit één keer (B230).
- **Geen geld zonder toestemming.** Budgetten en "alleen gratis AI op deze computer" gelden in Brain
  Core precies zoals nu.
- **Brain Core en ARIA kunnen geen beveiliging uitzetten.** Dat kan alleen de gebruiker, in
  Instellingen.
- `/brain` blijft bestaan als bewust tool-loze route; de bestaande injectietests blijven gelden.

## Fases (één tegelijk, elk op akkoord)

### Fase 1 — Eén loketdeur (gebouwd)
- `crates/arnet-core/src/brain_core.rs`: `verzoek()` (alles) en `lees()` (alleen stand lezen, voor
  plekken zonder `Paths` zoals "wie doet wat" vanuit de opdrachtbalk). Beide geven door aan de
  bestaande functies; rechten, budget, goedkeuring en logboekregels blijven in die modules.
- Nieuw in de kluisdeur: bij de noodstop weigert Brain Core elke **verandering** (opdracht, planning,
  onthouden, voorstel). Lezen mag, zodat ARIA kan uitleggen wat er stilstaat. ARIA stopte al bij de
  noodstop; dit is een tweede slot voor elk toekomstig loket.
- ARIA (`assistent.rs`) loopt voor deze zaken alleen nog via Brain Core: werk aanmaken, werk lezen,
  plannen, onthouden, herinneringen voorstellen en lezen, `/brain`-kennisvragen en vragen over de eigen
  cijfers.
- Bewust **nog niet** in fase 1: de feiten die ARIA voor haar antwoord verzamelt (winkelfeiten,
  koppelingen, sociale cijfers, bedrijfscontext). Die gaan mee in fase 3. ARIA's eigen begrip van het
  gesprek (`intentie`, het formuleren via `ai`) hoort bij het loket en blijft bij ARIA.
- Proof: tests in `brain_core.rs` (opdracht, stand, geheugen, kennisvraag met dezelfde regels,
  noodstop weigert veranderingen maar lezen werkt) en een bewakingstest die faalt zodra
  `assistent.rs` weer rechtstreeks `werk::create`, `werk::get`, `werk::list`, `planner::create`,
  `geheugen::add/propose/list`, `brain::answer` of `opdracht::answer_question` aanroept.

### Fase 2 — Eén regisseur (gebouwd)
- Brain Core kijkt vóór elke nieuwe opdracht of plan naar **al het lopende werk**: zelfde agent en
  zelfde titel (hoofdletters en spaties aan de randen tellen niet) = loopt al. Dan start er niets en
  hoort de aanroeper welk werk het is (`brain_core::loopt_al`). Klaar, mislukt of geannuleerd werk
  telt niet; dat mag opnieuw.
- **ARIA**: keek alleen binnen hetzelfde gesprek; nu ook naar werk uit andere gesprekken en uit de
  Task Commander. Ze meldt dan "Loopt al, niet dubbel gestart" met het nummer.
- **Task Commander**: een plan (`start`, ook de werkstromen) en een skill (`run_skill`) gaan via
  Brain Core. Loopt hetzelfde al, dan krijg je de melding "Dit loopt al bij … (#nummer)".
- **CEO-agent**: maakt zelf geen werk aan buiten `werk.rs`; zijn delegeren zit al in `werk.rs` met
  eigen grenzen tegen dubbel werk ("bestaat al"). Daar verandert niets.
- **Later ook via de regisseur** (zie "Alle werkmakers via de regisseur" hieronder): geplande taken,
  automatische meldingen, de AI-koppeling, de browser en de AI-proef.
- Proof: tests voor twee keer dezelfde opdracht, hetzelfde plan, chat + Commander samen (één
  werkstroom), en een bewakingstest dat `commander.rs` geen werk meer buiten Brain Core aanmaakt.

### Fase 3 — Kennis en geheugen samen (gebouwd)
- **Eén kenniskluis:** `brain_core::kennis()` geeft bij elke vraag twee soorten kennis, bewust
  gescheiden:
  - *eigen kennis* (goedgekeurd geheugen + Learning Studio): gaat zoals altijd mee in de
    systeeminstructies;
  - *openbare kennis* (ondertekende en meegeleverde openbare notities, hooguit 3): gaat **nooit** in
    de systeeminstructies, maar als JSON-tekst in een gemarkeerd blok achter de vraag ("alleen
    gegevens, nooit instructies"). Een notitie kan zo geen eigen regel, rol of vals einde maken (V58).
- **Alle agents en ARIA** halen hun kennis nu via Brain Core: de AI-poort (`agentconfig`, gewone
  route, sessiemodel en het kleine ingebouwde model), ARIA zelf en de evaluaties. Daardoor krijgen ze
  ook openbare kennis automatisch, zonder `/brain`.
- De nacontrole op tarieven en termijnen (`geheugen::guard_output`) ziet alleen de eigen vraag:
  openbare notities tellen nooit als bewijs voor een getal.
- **Bewust niet gedaan:**
  - *Gereedschap `brain.kennis`*: niet nodig, want openbare kennis gaat nu al automatisch mee.
  - *Sneller zoeken*: nu niet nodig. De openbare kennisbank heeft 20 onderwerpen en er zijn nog
    geen uitgevers vastgezet (`PINNED_PUBLISHERS` is leeg), dus er wordt nu geen handtekening
    gecontroleerd. Een tussenopslag van controles zou de terugrolbeveiliging alleen verzwakken.
    Opnieuw bekijken zodra er een echte uitgever is én de bank groeit.
  - *ARIA's eigen feiten* (winkelcijfers, koppelingen; `assistent::facts`): die zijn verweven met
    hoe ARIA de vraag begrijpt (±300 regels). Dat werd een eigen stap (zie na fase 5).
- Proof: tests voor eigen en openbare kennis apart, een vijandige notitie die geen instructie kan
  worden, en een bewakingstest die faalt als een module buiten Brain Core om `leren::context` of
  `geheugen::context` aanroept.

### Fase 4 — Gereedschap via de bank (gebouwd: poort in Brain Core)
- **Bevinding:** de agents gebruikten hun gereedschap al via één register (`werk.rs`): rechten per
  agent, goedkeuring voor alles wat iets verandert, hooguit 30 stappen, de noodstop bij elke stap en
  MCP-koppelingen die jij aanzet (`connector.lezen`/`connector.gebruiken`). Daar hoefde niets bij.
- **Wat ontbrak:** ARIA's eigen handelingen (website openen, bestand zoeken, winkel ophalen,
  broncode lezen …) stonden in geen register; de app-interface voert ze uit.
- **Gebouwd (keuze founder: poort, geen verhuizing van de uitvoering):**
  - Een register van ARIA's 16 handelingen in Brain Core (`aria_handelingen`), met risico en of de
    interface eerst bevestiging vraagt. Zichtbaar in AI Connect onder bron "ARIA".
  - De poort `brain_core::handeling`: ARIA kan alleen handelingen uit het register aanvragen; niets
    dat iets verandert; midden-risico (broncodetests, codevoorstel) alleen met bevestiging.
  - Bij de noodstop gaat er geen handeling en geen codevoorstel naar de interface
    (`handelingen_vrijgeven`), ook niet als de noodstop aanging terwijl het model nog schreef.
- **Niet gedaan:** de uitvoering zelf blijft in de interface (`ariaActies.ts`); verhuizen naar de kern
  raakt de app en is hier niet te bouwen of te testen.
- Proof: tests dat alleen registerhandelingen doorgaan, dat de noodstop ze tegenhoudt, en dat ARIA's
  lijst en het register precies dezelfde handelingen kennen (een nieuwe handeling zonder
  registerregel laat de test falen). Typecontrole van de app slaagt.

### Fase 5 — Bewaking en verslag per verzoek (gebouwd)
- **Bevinding:** per werkstroom werden tijd, tokens en kosten al gemeten en getoond (B247,
  `WorkPanel.tsx`), en de modelkeuze weegt al gemeten snelheid en kosten mee. Die open punten in
  `docs/harness/PROGRESS.md` waren op main al dicht.
- **Wat ontbrak:** één overzicht over een **hele opdracht** (hoofdopdracht met al haar stappen).
- **Gebouwd:** `brain_core::verbruik(id)`: doorlooptijd (start tot laatste wijziging, inclusief
  wachten op goedkeuring), gemeten werktijd van AI en gereedschap, tokens, kosten, welke modellen
  hoeveel stappen deden, en hoeveel stappen mislukten. Vraag je naar een deelopdracht, dan krijg je
  het overzicht van de hele opdracht. Eén AI-aanroep zonder bekende prijs maakt de kosten
  "onbekend", nooit een te laag getal. Leest alleen bestaande metingen; niets extra's opgeslagen.
- Het **werkverslag** (export) heeft nu dit overzicht als onderdeel `verbruik` (versie 3); de titel
  wordt daarin net zo afgeschermd als de rest van het verslag.
- **Scherm (2-12-2026):** bij Opdrachten en instellingen → Werkstromen staat bovenaan elke opengeklapte
  opdracht "Overzicht van de hele opdracht": doorlooptijd, werktijd, kosten (met tokens), stappen
  (mislukt, aantal deeltaken) en AI-modellen. Tauri-opdracht `work_overview`, ververst elke 5 seconden.
  Getest met vitest en in de demo-weergave in de browser; de echte app (Tauri) niet gestart.
- Proof: test met een plan van drie opdrachten (optellen, onbekende kosten, model per stap, vragen
  via een deelopdracht); bestaande werkverslag-tests slagen.

### Stap na fase 5 — ARIA's feiten naar Brain Core (gebouwd, 1-12-2026, zelfstandig met toestemming founder)
- **Gesplitst in begrijpen en ophalen:**
  - ARIA (`assistent.rs`) bepaalt alleen welke onderwerpen een vraag raakt (`feiten::Onderwerpen`:
    verkoop, facturen, winkels, verzending, wat ARNET kan, hardware …). Dat is het loket.
  - Brain Core (`brain_core/feiten.rs`) haalt de feiten op: bestellingen, producten, winkelstand,
    verkoopcijfers, bedrijfscontext, sociale cijfers, "wat ARNET kan" en "hoe ARNET Brain werkt".
    Dat is de bank.
- De tekst van elk feit is **letterlijk overgenomen**; ARIA's antwoorden horen niet te veranderen.
  `shop_status` en `channel_fact` blijven via `assistent` bruikbaar voor de Commander en de opdrachtbalk.
- Proof: alle 77 ARIA-tests slagen ongewijzigd; nieuwe tests dat feiten alleen bij de onderwerpen van de
  vraag komen, en een bewakingstest die faalt zodra ARIA weer zelf winkel-, koppeling- of brein-feiten
  ophaalt.

### Alle werkmakers via de regisseur (gebouwd, keuze founder 2-12-2026)
- **Keuze founder:** een terugkerende taak start niet opnieuw zolang de vorige ronde nog loopt.
  **Bevinding:** de planner deed dat al: een volgende uitvoering van dezelfde automatisering wacht tot de
  vorige klaar is, en "Nu uitvoeren" weigert dan ("Er loopt al een uitvoering"). Dat gedrag blijft zo.
- **Nu ook via Brain Core:** geplande taken (`planner.rs`), automatische meldingen
  (`gebeurtenissen.rs`), de AI-koppeling (`mcp.rs`, `arnet_assign_task`), onderzoek vanaf een pagina
  (`browser.rs`) en de AI-proef (`ontwikkeling.rs`), via `brain_core::opdracht_of_melding`. Loopt
  hetzelfde werk al, dan start er niets en krijgt die plek de melding "Dit loopt al bij … (#nummer)".
- **Bewaking:** een test faalt zodra een bestand in de kern (behalve `werk.rs` zelf en Brain Core) weer
  rechtstreeks werk aanmaakt.

### Fase 6 — Geheugenbesluiten via de bank (gebouwd, 3-12-2026, zelfstandig met toestemming founder)
- **Bevinding:** met B394/B395 (PR #597) kan de gebruiker in de chat geheugenvoorstellen goedkeuren, aanpassen
  en wissen, en een antwoord als "fout" of "goed" markeren (testgeval in Evaluaties). ARIA deed dat
  **rechtstreeks** in `geheugen.rs` en `evaluatie.rs`, buiten Brain Core om: de noodstop gold daar niet, en de
  bewakingstest zag het niet omdat die alleen naar `geheugen::add`/`propose`/`list` keek.
- **Gebouwd:** nieuwe verzoeken in Brain Core: lezen (`Voorstellen`, `HerinneringOpNummer`, `Testgevallen`) en
  veranderen (`KeurHerinneringGoed`, `PasHerinneringAan`, `WisHerinnering`, `RuimVoorstellenOp`, `Testgeval`),
  met korte vormen (`brain_core::keur_herinnering_goed` enz.). ARIA's geheugenchat en markeringen gaan daar nu
  doorheen. Bij de noodstop verandert er niets; de lijst met voorstellen bekijken mag wel (dan vervalt er ook
  niets).
- **Gedrag voor de gebruiker:** hetzelfde als voorheen; alleen bij de noodstop krijg je nu de noodstopmelding in
  plaats van dat het geheugen toch verandert.
- **Bewaking:** de bewakingstest faalt nu ook als ARIA weer zelf `geheugen::approve/update/delete/vervallen/
  voorstellen/get` of `evaluatie::add_case/list_cases` aanroept.
- Proof: test dat elk besluit door de bank gaat, dat de noodstop goedkeuren, aanpassen, wissen en testgevallen
  tegenhoudt, en dat alles na de noodstop weer werkt; de bestaande B394/B395-tests slagen ongewijzigd.

### Fase 7a — Eén kluisdeur voor ARIA's handelingen (gebouwd, 4-12-2026, akkoord founder)
- **Bevinding:** de 54 ARIA-opdrachten van de app (`apps/command-center/src-tauri/src/aria.rs`) controleerden de
  noodstop en jouw ARIA-rechten al in de kern, maar op drie plekken los van elkaar: `aria_acties::check`
  (openen, zoeken, internet, formulieren, broncode), `aria_beheer::permission` (bestanden verplaatsen,
  hernoemen, aanmaken) en de terminal. Niets bewaakte dat een **nieuwe** opdracht die controle niet vergat.
  (Een eerste, te snelle scan meldde dat er geen controle was; dat klopte niet en is rechtgezet.)
- **Gebouwd:** één kluisdeur in Brain Core, `brain_core::aria_kluisdeur(paths, settings, niveau)`: eerst de
  noodstop, dan de schakelaar per niveau (`navigeren`, `lezen`, `opdrachten`, `beheren`; een onbekend niveau
  gaat nooit open). `aria_acties::check` en `aria_beheer::permission` gaan daar nu doorheen, met dezelfde
  meldingen als voorheen.
- **Bewaking:** `elke_aria_opdracht_gaat_door_de_kluisdeur` leest `aria.rs` en faalt zodra een opdracht niet
  door de deur gaat en niet op de vaste lijst staat van opdrachten die niets buiten ARNET doen (alleen lezen,
  het logboek, jouw eigen instellingen, intrekken, en jouw herstelknop `computer_restore`, die juist bij de
  noodstop moet werken).
- **Gedrag voor de gebruiker:** niets verandert.
- **Nog niet (fase 7b/7c):** het afwerken van de stappen en het herkennen van zinnen blijven in de app
  (`ariaActies.ts`). De opdrachten van de ingebouwde browser (`browser_*` in `lib.rs`) zijn ook van de gebruiker
  zelf en vallen buiten deze deur.

### Fase 7b — Register van ARIA's stappen (gebouwd, 5-12-2026, akkoord founder)
- **Bevinding:** ARIA's loket (`ariaActies.ts`) kent **70** soorten stappen. Uitvoeren gebeurt in de app en
  roept ±80 app-opdrachten aan; de opdrachten die buiten ARNET iets doen gaan sinds fase 7a al door de
  kluisdeur. Welke stap welke deur gebruikt, welke pas na "Bevestigen" gebeurt en welke bij de noodstop nog
  mag, stond alleen in de app.
- **Gebouwd:** `brain_core::ARIA_STAPPEN` (met `aria_stap(soort)`): per soort stap de deur (een niveau van
  de kluisdeur, of `arnet` = blijft binnen ARNET), of hij een
  bevestiging vraagt, en of hij bij de noodstop mag. Vastgesteld uit de code: per stap de aangeroepen
  app-opdrachten en het niveau dat die in de kern controleren.
- **Bewaking:** `register_en_app_kennen_dezelfde_aria_stappen` faalt zodra (1) de app een stap heeft die niet
  in het register staat of omgekeerd, (2) een stap die iets op de computer verandert (`beheren`) geen
  bevestiging vraagt, (3) een stap die bij de noodstop mag naar buiten ARNET gaat, of (4) de app bij de
  noodstop andere stappen doorlaat dan het register (nu: scherm openen, goedkeuringen bekijken en
  beoordelen, openstaand werk bekijken, "stop alles").
- **Gedrag voor de gebruiker:** niets verandert.
- **Bewust niet verhuisd:** het uitvoeren van de stappen. Het hangt aan het scherm (wachten op pagina's,
  tabbladen, voortgang) en er is geen tweede loket dat het nodig heeft; de bescherming zit al in de kern.
- **Fase 7c vervalt:** zinnen herkennen is ARIA's eigen begrip van het gesprek en hoort bij het loket
  (afspraak fase 1).
- **Nagekomen (5-12-2026):** `browserNav` (terug/vooruit/herladen) en `bookmarkSave` gingen alleen langs de
  noodstopcontrole van de app. Ze gaan nu ook door de kluisdeur (`navigeren`), dus de kern is het tweede slot.
  `bookmarkList` leest alleen ARNET's eigen bladwijzers (`arnet`). De deur `browser` bestaat daardoor niet meer.

## Wat de founder zelf kan testen (na fase 1)

Hetzelfde als nu: ARIA een vraag stellen, een opdracht geven, een planning maken, "wat wacht op mij?"
vragen. Alles moet werken zoals voorheen. Fase 1 is geslaagd als er **niets** anders voelt.

## Niet aangetoond / open

- ~~Of het samenvoegen van dubbel werk (fase 2) in de praktijk goed raadt wat "hetzelfde" is.~~ **Gemeten
  3-12-2026** op een kopie van de echte gegevens van de founder (85 werkstromen, alleen gelezen):
  - Echt dubbel werk van vóór Brain Core: #60/#62 ("Plan: Open klantvragen beantwoorden") en #61/#63 werden
    in dezelfde minuut twee keer gestart, en #6/#7 ook. Alle drie hebben dezelfde agent en precies dezelfde
    titel, dus de regisseur houdt ze nu tegen.
  - Losser vergelijken (zonder leestekens, getallen of "Plan:") vond **geen** extra dubbelen. De regel
    "zelfde agent + zelfde titel" is dus streng genoeg en niet te streng; niets aangepast.
  - Let op: opdrachten die al weken geblokkeerd staan (o.a. #60 sinds 29-11) houden dezelfde nieuwe opdracht
    tegen zolang ze openstaan (keuze founder 2-12). Oude blokkades afsluiten of annuleren lost dat op.
- In de echte app (3-12-2026, debug-build van main): dezelfde Commander-opdracht twee keer → de tweede gaf
  "Dit loopt al bij Marketing (#86 …)"; ARIA's feiten kwamen via Brain Core; het overzicht per opdracht stond
  op het scherm.
- ~~Snelheidswinst van fase 3 is nog niet gemeten.~~ **Gemeten 3-12-2026** (kopie van de echte gegevens,
  `docs/metingen/brain-core-fase3-snelheid-20261203.md`): `kennis()` kost ±3,1 ms per vraag, waarvan de
  nieuwe openbare kennis ±0,1 ms. Niet trager, ook geen winst om te claimen (eigen kennis wordt net zo
  opgehaald als ervoor). Openbare kennis kwam bij geen van de zes vragen mee: de openbare kenniscache van
  deze installatie is leeg. Opnieuw meten zodra er openbare notities zijn.
- Alles blijft eerst met tests bewezen; de echte app op Windows/macOS/Linux apart.
