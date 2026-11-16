# ARNET Unified Intelligence Core: architectuurbeslissingen

Vergelijking van ARNET (deze repository, main op het moment van schrijven) met OpenJarvis
(commit `3b1aa1792af41c5dfb14b31ed15a3d4573b58067`, Apache-2.0). Per onderdeel een keuze:
**A** = ARNET houden, **B** = OpenJarvis overnemen, **C** = combineren, **D** = beide vervangen door een nieuw ontwerp.

Uitgangspunt: ARNET blijft de enige autoriteit (instellingen, agents, rechten, taken, geheugen, logboek).
OpenJarvis is een bron van techniek, geen tweede programma ernaast. Werkende ARNET-onderdelen worden
alleen vervangen als er aantoonbaar winst is.

## Wat OpenJarvis is (gemeten in de broncode)

- Python-framework (±1.440 Python-bestanden) met een optionele Rust-uitbreiding (17 crates, ±23.000
  regels Rust), een webfrontend en een eigen desktopapp.
- Draait standaard als eigen proces met eigen configuratie (TOML), eigen SQLite-bestanden, eigen
  agents, scheduler, sessies, traces en telemetrie.
- Sterk in: modelbackends voor servers (vLLM, SGLang, llama.cpp-server), evaluatie van energie/latency,
  leren uit traces (GRPO, bandit, SFT), beveiligingsscanners.

## Beslissingen per onderdeel

| Onderdeel | ARNET nu | OpenJarvis | Keuze | Waarom |
|---|---|---|---|---|
| Model uitvoeren | `ai.rs` (Ollama, OpenAI, Claude, compatibel), `ollama_beheer`, `arnet_llm_native` (llama.cpp), budgetten in `agentconfig` | Python-engines + Rust-adapters voor Ollama, vLLM, SGLang, llama.cpp-server, cloud, LiteLLM | **A** | ARNET werkt op gewone computers zonder Python. vLLM/SGLang zijn voor servers met een sterke videokaart. Later te heroverwegen: een adapter voor llama.cpp-server |
| Modelkeuze (routing) | Vast model per agent (`agentconfig`), hardwareplanner voor ARNET LLM | Heuristische router op basis van hoe moeilijk een vraag is (code, rekenen, redeneren, lengte) en geleerde routers | **C** | De moeilijkheidsinschatting is nuttig en klein. Overnemen als advies binnen ARNET's regels (privacy, budget, nooit stil betaald) |
| Gereedschap en agents | Takenmotor `werk.rs` (plannen, gereedschap, delegeren, controle, herstel), goedkeuringen `approvals.rs` | Eigen agent-lus en tool-registry | **A** | Een tweede orkestratie zou twee takenlijsten en twee rechtensystemen geven. Bruikbare ideeën worden in `werk.rs` toegevoegd |
| Taakopdeling | `werk.rs` (één stap per keer, delegatie, teambord), ARIA-plannen (B134) | Workflow-crate (DAG) | **A** | Bestaat en is getest; eventueel later parallelle stappen |
| Geheugen | `geheugen.rs` (per agent, met bron), `leren.rs` (kennisbank), teambord | Meerdere geheugenbackends (Python) | **A** | ARNET-geheugen heeft bronvermelding en rechten; OpenJarvis-backends vragen Python |
| Leren en verbeteren | `evaluatie.rs`, `verbetering.rs` (voorstel → test → akkoord → terugzetten) | GRPO, bandit, SFT, prompt-optimalisatie | **A** (nu) | ARNET's lus is al controleerbaar en terug te draaien. Modeltraining vraagt GPU en trainingsinfrastructuur |
| Beveiliging: prompt-injectie | Vaste zinnen per plek (ARIA), "data, geen opdracht" in prompts | Regex-scanner met ernst (`injection.rs`) | **C**, **gebouwd (B137)** | Centrale scanner `injectie.rs` op de OpenJarvis-patronen plus Nederlandse; actief op alle uitkomsten van gereedschap en op pagina's voor agents |
| Beveiliging: SSRF/netwerk | `werk::check_web_target` (eigen netwerk, IP-schrijfwijzen, DNS-rebinding, elke doorverwijzing) | `ssrf.rs` | **A** | ARNET's controle is strenger (ook DNS-rebinding en proxy); de testgevallen van OpenJarvis kunnen er later bij |
| Beveiliging: rechten en goedkeuring | `agentconfig::permits`, `approvals.rs`, noodstop, keyring | `capabilities.rs`, `guardrails.rs`, `taint.rs` | **A** (+ idee taint) | ARNET is de enige rechtenautoriteit. Het idee "besmette gegevens volgen" (taint) is waardevol voor later |
| Planning en achtergrond | `runtime.rs`, planner (B89), automatiseringen | Scheduler-crate, daemon | **A** | Eén planner; geen tweede achtergrondproces |
| Logboek en metingen | Actielogboek, werkstappen, kosten per agent | Traces, telemetrie (energie, FLOPs, latency) | **A** + later **C** | Eén geschiedenis; meting van latency en geheugen kan in ARNET's eigen meting (P1) |
| MCP en koppelingen | `mcp.rs` (OAuth, online), `capabilities.rs` (B133), app-koppelingen | MCP-crate, connectors (Python) | **A** | Eén koppellaag met rechten; geen tweede ecosysteem |
| Python | Niet in de desktopapp | Kern van OpenJarvis | **D** (geen Python-proces) | Geen extra runtime, installatie of geheugengebruik voor gebruikers; overnemen gebeurt als Rust in de kern |

## Gevolg

- Er komt **geen** OpenJarvis-proces, -database of -scheduler naast ARNET.
- Overgenomen code komt als kleine, geteste Rust-module in `crates/arnet-core`, met herkomst en licentie
  in `THIRD_PARTY_NOTICES.md`.
- Volgende overname: de moeilijkheidsinschatting voor modelkeuze (onderdeel "Modelkeuze").
