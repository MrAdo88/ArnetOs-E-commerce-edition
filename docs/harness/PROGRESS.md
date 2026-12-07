# Harness 2.0 — voortgang

Bijgewerkt: 2026-11-25. **Eerst lezen bij een nieuwe sessie** (zie "Hervatten").

## Hoe het percentage werkt
Per onderdeel een lijst toetsbare criteria. Een criterium telt alleen als er een slagende
geautomatiseerde test is. "Geverifieerd in de echte app" is een aparte kolom en blijft 0 tot de
founder of een native test het bevestigt (zie `BLOCKERS.md`).

| Onderdeel | Gewicht | Criteria getest | Score | Status |
|---|---|---|---|---|
| Context & Intent | 10% | 5/5: ja/nee in context ✔, toestemming per actie ✔, verwijzingen ✔, contextbudget voor alle aanbieders ✔ (B233), één ingang: gedeelde wegwijzer `intentie::route` / `routeIntent` voor ARIA-chat, opdrachtbalk, Task Commander en `ariaActies.ts` ✔ (B240, B246, B309) | 10,0 | TESTED |
| Tool & Capability Engine | 15% | 7/7: register met rechten ✔, risico/kosten/controle per tool ✔ (B230), lezen/web/weer/nieuws/bestanden ✔, gemeten duur en mislukkingen per tool ✔ (B230, V65), één register voor werk/MCP/connectors ✔ (B234), gereedschap per agent op rechten gefilterd ✔ (per taak bewust niet, B234); tijdgrenzen nagelopen, git begrensd met bewakingstest ✔ (B238) | 15,0 | TESTED |
| Model Router | 10% | 6/6: nooit ongekoppeld model ✔, geen stille betaalde vervanger ✔, één model voor alle ✔, reden van keuze bewaard en zichtbaar ✔ (B230, V64), stand "alleen gratis AI op deze computer" ✔ (B230), gemeten latency en kosten per model meegewogen ✔ (B247, V66) | 10,0 | TESTED |
| Task Execution | 15% | 7/7: statussen bewaard ✔, ongeldige overgangen geweigerd ✔ (B230), externe write idempotent ✔ (B230), stoppen ✔, pauzeren/hervatten ✔, pogingenteller ✔, gemeten duur, tokens en kosten per werkstroom ✔ (B247, V66) | 15,0 | TESTED |
| Verification & Recovery | 15% | 7/7: geen klaar zonder controle ✔ (B230), controle per soort actie ✔, aangevraagd/gestart/geslaagd/gecontroleerd apart ✔, vervanger binnen budget ✔, foutsoorten herkend ✔, herstel na herstart ✔, oplopende wachttijd tussen pogingen ✔ (B230) | 15,0 | TESTED |
| Persistent Memory | 10% | 6/6: bronnen ✔, goedkeuren/wijzigen/wissen ✔, geheimen geweigerd ✔, werk hervat na herstart ✔, reden modelkeuze bewaard ✔ (B230), tegenstrijdig/verouderd gemarkeerd ✔ (B233) | 10,0 | TESTED |
| Multi-Agent | 10% | 6/6: delegeren met grenzen ✔, rechten ontvanger ✔, niet dubbel ✔, gecontroleerde overdracht ✔, belasting ✔, ARIA legt uit wie wat doet ✔ (B235, uit de echte gegevens) | 10,0 | TESTED |
| Security & Permissions | 5% | 6/6: noodstop ✔, goedkeuring/limieten ✔, keyring ✔, injectie ✔, SSRF ✔, profielen Aanbevolen/Aangepast(=Uitgebreid)/Ontwikkelaar ✔ (B234) | 5,0 | TESTED |
| UI, Monitoring & Latency | 5% | 5/5: live venster ✔, echte dashboardcijfers ✔, kosten zichtbaar ✔, P50/P95 per gereedschap ✔ (B230), spoor per opdracht met model ✔ (B233), latency van de spraakketen in de kern bewaard en zichtbaar (P50/P95) ✔ (B433) | 5,0 | TESTED |
| End-to-End Acceptance | 5% | 20/20 getest tegen nagebootste diensten (`ACCEPTANCE.md`) | 5,0 | TESTED |
| **Totaal** | 100% | | **100% geautomatiseerd getest (tegen nagebootste diensten)** | |

**Geverifieerd in de echte app (Windows + lokale Ollama): gedeeltelijk geverifieerd (B252).**
- **Live geverifieerd op echte Windows-laptop (`i7-10510U`, 15,8 GB RAM, `MX250` 2 GB, Ollama `127.0.0.1:11434`):**
  - Native Windows binaries (`arnet-command-center.exe` met ingebouwde productie-UI via `--features tauri/custom-protocol`, en `arnet-agentd.exe`) gebouwd en gestart zonder crash (side-by-side met `WEBVIEW2_USER_DATA_FOLDER`).
  - `b252_live_windows_ollama_e2e_uat` (109,27 s): echte SQLite V67-database op schijf heropend + persistent geheugen (`Focusproduct Q4`) teruggelezen in live 4-staps Task Commander-plan via `qwen2.5:1.5b` + native JSON-schema; `ai_local_only` blokkeert OpenAI zonder netwerkaanroep (T17); 0-AI directe routing; gegronde live ARIA-chat; echte `ai_usage` P50-latency (62.102 ms, 2.914+313 tokens, € 0,00); echte Windows hardware-detectie; echte stille Windows-toastmelding (`OK`); live noodstop op alle 5 orchestrators (T20).
- **Live gemeten op een kopie van de echte gegevens (B426, 06-12-2026, `qwen2.5:7b` via Ollama):** upgrade echte database naar V86 ✔; kennismeting 26/26 herinneringen teruggevonden ✔; agentbenchmark Finance met echt `gegevens.vraag` en eindcontrole geslaagd ✔ (32 min op de processor); "alleen gratis AI" weigerde de echte betaalde instelling ✔. Opnieuw meten: `cargo test --lib echte_meting_fase_c -- --ignored --nocapture`.
- **Nog NIET live geverifieerd (geen echte externe testaccounts/sleutels):** echte Shopify-, WooCommerce-, bol.com-, Meta Ads-, Google/GA4/YouTube-, Gmail-/IMAP- en betaalde cloud-AI-accounts, echte microfoon/spraak-UAT, en macOS/Linux-releasebundels (GitHub Actions billing geblokkeerd).

## Gedaan in deze fase
- Inventaris (`ARCHITECTURE.md`): Harness 2.0 = bestaande kern + gaten dichten.
- B230: statusovergangen, profiel per gereedschap, externe schrijfactie hooguit één keer.
- B230: reden van de modelkeuze bewaard (tabel `ai_model_choices`, V64) en zichtbaar in het agentoverzicht.
- B230: oplopende wachttijd tussen pogingen (30 s, 60 s, … max. 10 min); de ronde slaat wachtend werk over.
- B230 (fase 2): fout of paniek in één werkstroom stopt de ronde niet (T16); stand "alleen gratis AI op deze
  computer" (afgedwongen in de laatste AI-poort en de voorcontrole); duur per gereedschap gemeten (V65) met
  P50/P95 in AI Connect; T11 getest (geheugen na herstart).
- B233 (fase 3): spoor per opdracht met het gebruikte AI-model (stap "model", ook in het live venster);
  contextbudget voor online AI (boven 100k tokens netjes ingekort); geheugen markeert tegenstrijdige
  (nieuwste gaat voor) en verouderde kennis.
- B234 (fase 4): één gereedschapsregister (`capabilities::tool_registry`, zichtbaar in AI Connect); ontbrekend
  gereedschap wijst via het register de weg (T07); rechtenprofiel Ontwikkelaar.
- B245 (één ingang, stap 2 + één brein): Task Commander (`commander::propose`) raadpleegt `intentie::route`
  (direct antwoord zonder AI) en gebruikt nu het ene brein (`agentconfig::generate_json`: modelregister,
  verbruik, geheugen, noodstop) i.p.v. losse `ai::generate`; `ariaActies.ts` raadpleegt `routeIntent` zodat
  lokale patronen kernvragen nooit kapen; ARIA-chat krijgt logboekfeiten en valt zonder AI terug op
  `opdracht::answer_question`; verkoopvragen omvatten nu Shopify, WooCommerce en bol.com.
- B247 (V66, Task Execution 7/7 + Model Router 6/6 + Fase 4 E2E): per werkstroom worden nu echte
  uitvoertijd (`duration_ms`), tokens (`input_tokens`, `output_tokens`) en eerlijke kosten
  (`cost_millicents`, `None` bij onbekende prijs) opgeslagen en getoond in `WorkPanel.tsx`; elke
  AI-aanroep bewaart `ai_usage.duration_ms`; `modelkeuze::kies_met_statistiek` en
  `modelregister::rank_by_metrics` wegen gemeten kosten en P50-latency mee zonder ooit stil naar betaald
  te wisselen; volledige E2E-test "Verkoop verhogen" (geheugen → Task Commander → Shopify-analyse +
  prijsgoedkeuring → Growth-plan → CEO-eindrapport) geslaagd tegen nagebootste diensten.
- B248 (Cycle 3 — integratie, telemetrie-UI & hermetische tests): `planner::sync` gebruikt nu exacte
  kosten over de hele werkstroomboom (`work_items WHERE root_id`, inclusief deeltaken en zonder
  kruisbesmetting van gelijktijdige taken); `ai_verbruik::per_model` en `AiConnect.tsx` tonen gemeten
  `Snelheid (P50)` per AI-model (`None` → `–` bij ontbrekende meting); `leren.rs`- en `zoeken.rs`-tests
  hermetisch geïsoleerd van lokale Ollama/Windows-keyring; Vitest-tests uitgebreid voor `WorkPanel.tsx`
  en `AiConnect.tsx`.
- B249 (Cycle 4 — Fase 5 autonome lussen & Windows-betrouwbaarheid): `proactive.rs` wacht-statusbug
  hersteld (`tasks::WACHT`); `voorraadsync::run` controleert noodstop vooraf; `"automatiseringen"`
  (geplande automatiseringen + bedrijfsroutines + voorraadsync) toegevoegd aan `opdracht::answer_question`,
  `intentie::route`, `assistent::facts`, `ariaIntent.ts` en `mock.ts`; `notify::send_desktop` biedt nu
  stille Windows-toasts met 10 s tijdgrens en `#[cfg(test)]`-testkanaal (alle 1.160 niet-genegeerde
  `arnet-core`-tests slagen op Windows met 0 fouten).
- B250 (Cycle 5 — multi-channel proactief, continue verbeterlus & Fase 7 security): `proactive.rs` en
  `investigation.rs` bewaken nu naast Shopify ook WooCommerce (`woo_items`) en bol.com (`bol_offers`);
  `werkwijzen::faalredenen` is verbonden met `verbetering::failures` (continue verbeterlus §3F zonder
  tweede systeem); defense-in-depth noodstopcontrole toegevoegd aan `apps::execute` en `verbetering::tick`;
  `edition::current()` geïsoleerd van host-`editie` onder `#[cfg(test)]`.
- B251 (Cycle 6 — `SCHEMA_V67` multi-channel omzet & ARIA-routinebediening): `channel_sales` slaat nu
  echte WooCommerce/bol.com-regelomzet en valuta op (`NULL` bij ontbrekende prijs, nooit € 0 verzonnen)
  en `opdracht::channel_sales_summary` rapporteert die eerlijk; ARIA-chat kan nu na expliciete bevestiging
  automatische bedrijfsroutines en geplande automatiseringen pauzeren/hervatten (`ariaActies.ts`, zonder
  gokken bij ambiguïteit en zonder kernvragen te kapen).
- B252 (Cycle 7 — Ollama JSON-schema, € 0,00-boekhouding, Windows-releasebouw & live Windows/Ollama UAT):
  `ai::ollama_with_format` stuurt nu JSON-schema rechtstreeks naar Ollama's `format`-veld en zet standaard
  `num_predict: 1024` bij JSON/schema zonder `max_output_tokens`; `commander::plan_schema` dwingt 1–8
  stappen, geldige stapnummers en bestaande agent-id's af; `agentconfig::recorded_cost` boekt gratis lokale
  Ollama consequent als `Some(0)` in `ai_usage`; `src-tauri` omgezet naar desktop-only `rlib` voor Windows
  GNU-builds; volledige regressie geslaagd (`1.170` `arnet-core`-tests + `559` Vitest-tests + `clippy`
  0 nieuwe waarschuwingen) plus live native Windows/Ollama E2E UAT (`b252_live_windows_ollama_e2e_uat`)
  geslaagd.

## Eerstvolgende taken (in deze volgorde)
1. Live-verificatie tegen echte externe ondernemersaccounts (Shopify, WooCommerce, bol.com, Meta Ads, Gmail/IMAP, optionele betaalde AI) zodra testcredentials beschikbaar zijn.
2. GitHub Actions billing/release-CI herstellen voor macOS/Linux-bundels en echte microfoon/spraak-UAT op desktop.

## Hervatten in een nieuwe sessie
1. Lees dit bestand, `ACCEPTANCE.md` en `BLOCKERS.md`.
2. `git fetch` en kijk naar `feat/harness-2` en de laatste commits op main.
3. Ga verder met de eerste open taak hierboven; doe gedane taken niet opnieuw.
