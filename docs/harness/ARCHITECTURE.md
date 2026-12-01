# ARNET Harness 2.0 — architectuur

Harness 2.0 is **geen nieuw platform**, maar de naam voor de kern die er al is, aangevuld waar die
gaten heeft. Dat volgt uit de verplichte regel "één brein" (B208) en de AUIC-keuzes
(`docs/AUIC-ARCHITECTURE-DECISIONS.md`): geen tweede orchestrator, geheugen of modelbeheer.

| Harness-onderdeel (masterprompt) | Bestaat al in | Toegevoegd door Harness 2.0 |
|---|---|---|
| ARIA (gesprek) | `assistent.rs`, `intentie.rs`, `apps/command-center/src/lib/ariaActies.ts`, `ariaIntent.ts` | verwijzingen "die andere/de laatste/de volgende" (B225) |
| ARNET Brain / orchestrator | `werk.rs` (werkstromen, delegeren, teambord), `commander.rs` (plan) | ontwerp: één ingang en één regisseur, zie [`../BRAIN-CORE.md`](../BRAIN-CORE.md) |
| Context Engine | `contextvenster.rs` (alleen Ollama), `geheugen::context`, `assistent.rs` | open: één ingang voor intentie, contextbudget voor alle aanbieders |
| Memory Engine | `geheugen.rs`, `leren.rs`, `teambord.rs`, `growth_memory.rs` (SQLite) | open: veroudering en conflicten |
| Capability Registry | `werk::TOOLS` (65 gereedschappen), `capabilities.rs` (per app/koppeling), `mcp.rs`, `connector_tools` | **`werk::profile`/`tool_profiles` (B230)**: risico, kosten, extern schrijven, controlemethode |
| Model Router | `modelregister.rs` (alleen gekoppelde modellen, geen stille betaalde vervanger), `modelkeuze.rs`, `agentbeheer.rs` | open: reden van modelkeuze bewaren, globale "alleen lokaal/gratis" |
| Task Planner / Executor | `werk.rs` (`step`, `process`, `run_tool`), `planner.rs` (automatiseringen) | **vaste statusovergangen (B230)** |
| Permission Engine | `agentconfig::permits`, `approvals.rs` (limieten), noodstop (`store::emergency_active`), `secrets.rs` | — |
| Verification Engine | `werk::finish` (geen klaar zonder bewijs, eindcontrole), winkels lezen terug na schrijven | **klaar kan alleen na VERIFYING (B230)** |
| Recovery Engine | `werk::recover` (herstart), `bump_attempt`, lokaal herstel, `modelregister::takeover` | **externe schrijfactie hooguit één keer (B230)**; open: backoff |
| Agent Orchestrator | `werk.rs` (`delegeren`, `route_specialist`, grenzen diepte/aantal), `hulpagent.rs` | — |
| Observability | `store::append_log` (logboek), `liveshell.rs` (live venster), `dashboard.rs`, `ai_verbruik.rs` | open: één spoor per opdracht, latency per stap |
| Injectie en lekken | `injectie.rs`, `gevoelig.rs`, `werk::private_host` (SSRF) | — |

## Statusmodel van een werkstroom (B230)

```
QUEUED → RUNNING → VERIFYING → COMPLETED
           │  ├→ APPROVAL_REQUIRED → QUEUED
           │  ├→ BLOCKED → QUEUED / RUNNING
           │  └→ FAILED → QUEUED (opnieuw proberen)
           └ elke niet-eindstatus → CANCELLED
```
COMPLETED en CANCELLED zijn definitief. `set_state` leest de echte status uit de database en weigert
elke andere overgang (`werk::transition_allowed`).

## Schrijfacties naar buiten (B230)

Gereedschap met `external_write` (winkel.prijs/voorraad/publiceren, shopify.product_concept, apps.webhook,
connector.gebruiken, git.pushen, github.pr_maken) krijgt vóór uitvoeren een stap `schrijfpoging`.
Zelfde gereedschap en invoer in dezelfde werkstroom: al gelukt → niet nog eens; poging zonder uitkomst
(onderbroken) → geblokkeerd tot de gebruiker heeft nagekeken; mislukt → mag opnieuw.
