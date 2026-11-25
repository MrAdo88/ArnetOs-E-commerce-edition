# Harness 2.0 — beslissingen

De beslissingen zelf staan in `docs/BESLISSINGEN.md` (doorlopende nummering). Hier alleen de lijst.

| # | Wat |
|---|---|
| B208 | Eén brein: Harness 2.0 bouwt op ARNET Brain/`werk.rs`, nooit een tweede orchestrator, geheugen of modelbeheer |
| B225 | ARIA begrijpt verwijzingen ("die andere", "de laatste", "de volgende") |
| B230 | Stap 1: vaste statusovergangen, profiel per gereedschap, externe schrijfactie hooguit één keer |
| B232 | Fase 2: fout in één werkstroom stopt niets (T16), alleen gratis AI op deze computer, duur per gereedschap (P50/P95), T11 getest |
| B233 | Fase 3: spoor per opdracht met model, contextbudget voor online AI, tegenstrijdig/verouderd geheugen gemarkeerd |
| B234 | Fase 4: één gereedschapsregister (agents, AI-koppeling, connectors), ontbrekend gereedschap wijst de weg, profiel Ontwikkelaar |
| B235 | ARIA zegt wie wat doet (rol, specialisme, lopend werk) uit de database, zonder AI |
| B238 | Tijdgrenzen nagelopen; git van agents begrensd (5 min) met bewakingstest |
| B240 | Eén ingang stap 1: gedeelde wegwijzer `intentie::route` voor ARIA-chat en opdrachtbalk |
| B245 | Eén ingang stap 2 + één brein: Task Commander via `intentie::route` & `agentconfig::generate_json` (geen losse `ai::generate`), `ariaActies.ts` via `routeIntent`, offline gegevensvragen & logboekfeiten in ARIA, verkoopvragen met Shopify + WooCommerce + bol.com |
| B247 | V66: duur, tokens en eerlijke kosten per werkstroom (`work_items`), reactietijd per AI-aanroep (`ai_usage.duration_ms`), kosten- en latency-gewogen modelkeuze (`modelkeuze::kies_met_statistiek`, `modelregister::rank_by_metrics`), en Fase 4 E2E-verkoopwerkstroom getest |
| B248 | `planner::sync` leest exacte kosten per werkstroomboom (`work_items WHERE root_id`), `ai_verbruik::per_model` + `AiConnect.tsx` tonen gemeten `p50_ms` per AI-model, en host-Ollama/Windows-keyring-lekkage in `leren.rs`/`zoeken.rs`-tests hermetisch opgelost |
| B249 | `proactive.rs` (`tasks::WACHT`) en `voorraadsync::run` (noodstop) gehard; `"automatiseringen"` (planner + bedrijfsacties + voorraadsync) in `opdracht`/`intentie`/`assistent`/`ariaIntent.ts`/`mock.ts`; stille Windows-toast + 10 s tijdgrens in `notify.rs` (1.160/1.160 `arnet-core`-tests op Windows geslaagd) |
| B250 | Multi-channel proactieve voorraadcontrole (Shopify + WooCommerce + bol.com in `proactive.rs`/`investigation.rs`/`runtime.rs`), `werkwijzen::faalredenen` verbonden met `verbetering::failures`, noodstop-guards in `apps::execute` en `verbetering::tick`, en hermetische `edition::current()` onder `#[cfg(test)]` |
| B251 | `SCHEMA_V67`: echte regelomzet/valuta in `channel_sales` voor WooCommerce/bol.com (`verkopen.rs`, `opdracht.rs`, nooit €0 verzonnen bij ontbrekende prijs) + bevestigingsgebonden ARIA-bediening voor bedrijfsroutines en geplande automatiseringen (`ariaActies.ts`) |
| B252 | Ollama native JSON-schema (`ai::ollama_with_format`, `agentconfig::generate_json_schema`, `commander::plan_schema` met `minItems`/`maxItems`/agent-`enum`) + standaard `num_predict: 1024`-begrenzing + exacte `€0,00`-boekhouding voor gratis lokale Ollama (`recorded_cost`) + desktop-only `rlib` voor Windows GNU-builds + live native Windows/Ollama E2E UAT (`b252_live_windows_ollama_e2e_uat`) geslaagd |
