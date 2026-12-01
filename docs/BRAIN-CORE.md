# Brain Core — de bank achter ARIA

Status: **fase 1 gebouwd** (akkoord founder 30-11-2026), branch `feature/brain-core-fase1`; fase 2–5 wachten op akkoord.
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

### Fase 2 — Eén regisseur
- Task Commander, CEO-agent en ARIA maken werk alleen nog via `brain_core::verzoek(Opdracht)`.
- Brain Core kijkt vooraf naar lopend werk: dezelfde opdracht twee keer wordt samengevoegd of eerlijk
  gemeld ("dit loopt al bij Marketing").
- Proof: test met twee gelijke opdrachten uit chat en Commander → één werkstroom.

### Fase 3 — Kennis en geheugen samen
- ARIA en de agents krijgen relevante kennis en goedgekeurd geheugen automatisch mee, zonder `/brain`.
- Kennis wordt een alleen-lezen gereedschap `brain.kennis` (laag risico) in het register.
- Snelheid: handtekeningen één keer per checkpoint controleren in plaats van bij elke vraag;
  zoekindex (SQLite FTS5) in plaats van alle notities langslopen.

### Fase 4 — Gereedschap via de bank
- Brain Core kiest gereedschap uit `tool_registry()`: alleen-lezen direct, iets veranderen alleen als
  voorstel bij Goedkeuringen. Begrensd aantal stappen per verzoek; noodstop tussen elke stap.
- Externe MCP-tools die jij aanzet (`connector.rs`) doen automatisch mee.

### Fase 5 — Bewaking en verslag per verzoek
- Per verzoek: kosten, tijd, gebruikt model en uitkomst in één overzicht (bouwt op `werkverslag.rs`
  en het spoor per opdracht, B233). Vult ook de open punten "kosten en tijd per opdracht" en
  "latency/kosten per model" uit `docs/harness/PROGRESS.md`.

## Wat de founder zelf kan testen (na fase 1)

Hetzelfde als nu: ARIA een vraag stellen, een opdracht geven, een planning maken, "wat wacht op mij?"
vragen. Alles moet werken zoals voorheen. Fase 1 is geslaagd als er **niets** anders voelt.

## Niet aangetoond / open

- Of het samenvoegen van dubbel werk (fase 2) in de praktijk goed raadt wat "hetzelfde" is.
- Snelheidswinst van fase 3 is nog niet gemeten.
- Alles blijft eerst met tests bewezen; de echte app op Windows/macOS/Linux apart.
