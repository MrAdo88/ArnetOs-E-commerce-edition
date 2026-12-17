# ARIA als cockpit voor alle instellingen (B556): audit en plan

Opdracht van de founder ("ARIA Universal Control & Configuration System", 17-12-2026): ARIA wordt de plek in de chat
waar je elke instelling van ARNET OS ziet en verandert, in gewoon Nederlands. Elke wijziging is echt, staat in de
geschiedenis, is terug te zetten en gaat pas door na jouw klik.

Dit document is eerst geschreven (audit, alleen lezen), daarna is er gebouwd volgens het plan onderaan.

## 1. Audit: wat er al is

### 1.1 Hoe ARIA iets doet (de bestaande weg)

1. ARIA (het model) antwoordt met JSON met een `handeling`. Het register `brain_core::ARIA_HANDELINGEN` bepaalt
   welke handelingen bestaan. Elke handeling heeft een risico en zegt of er een bevestiging nodig is.
2. `assistent::read_action` maakt van die handeling een vaste **opdrachtzin** (bijvoorbeeld `stel agent Shopify in
   recht apps schrijven aan`). Vrije tekst gaat er niet doorheen: een veld met `;` of een onbekende waarde geeft geen
   opdrachtzin. Een handeling buiten het register wordt genegeerd.
3. De app (`ariaActies.ts`, `parseAriaCommand`) maakt van die zin een **stap**. `runAriaSteps` voert de stap uit. Een
   stap die iets verandert geeft een kaart met `confirm` terug: de knop **Bevestigen**.
4. Pas de klik (of een door de gebruiker zelf getypt "ja", `Chat.tsx` `answerPending`, nooit `fromAi`) roept
   `confirmAction` aan, en die roept het Tauri-commando met de bevestiging aan.

Dit is dezelfde weg als B483 (volledige toegang met goedkeuring in de chat), B497 (één goedkeuring per taak), B515/B516
(één vraag per taak) en B517 (rechten via de chat).

### 1.2 Agents, specialisten en agentgroepen

- Tabel `agents`: het team. Specialisten en hulpagenten zijn ook agents (`hulpagent::is_helper`). ARIA zelf is
  **geen** agent: haar rechten zijn instellingen (zie 1.3).
- `agentconfig.rs`, tabellen `agent_configs` (huidige versie) en `agent_config_versions` (alle versies):
  - `tools`: rechten per gereedschap (`TOOLS`: ai, web, winkel, administratie, geld, berichten, publiceren,
    bestanden, agents, apps) × handeling (`OPS`: lezen, schrijven, uitvoeren, verwijderen, publiceren, betalen, extern).
  - `autonomy` 0–4, `model` (aanbieder, model, reserve, lokaal eerst, betaalde terugval), `budget` (tokens en centen
    per dag/maand/verzoek), `kennis_van` (van welke agents hij het geheugen in ARNET Brain mag lezen), `prompts`.
  - `save` accepteert alleen `by = "gebruiker"`. Elke opslag is een nieuwe versie met een notitie en een regel in het
    actielogboek. `restore` zet een oude versie terug als nieuwe versie.
- `agentbeheer.rs`: voorkeuzes Aanbevolen/Beperkt/Ontwikkelaar, model zetten.
- `aria_instellingen.rs` (B517): recht, voorkeuze of model van één agent vanuit de chat, met `plan` (nu → straks) en
  `toepassen` (na Bevestigen). Betalen nooit via de chat. Noodstop houdt alles tegen.
- Internet, bestanden en MCP per agent zijn rechten in `tools` (`web`, `bestanden`, `apps`).

### 1.3 Systeeminstellingen

- `store::Settings` (± 120 velden). Opslag in de database (`settings_state`, één rij met JSON); `instellingen.json`
  is alleen de oude bron voor de eerste keer. `patch_settings` wijzigt losse velden en valideert (`Settings::validate`).
  `save_settings_locked` schrijft het verschil (`Settings::diff`) als regels in het actielogboek, maar bewaart
  **geen oude waarde om terug te zetten**.
- Geheime sleutels staan niet in `Settings` maar in de sleutelkluis (`secrets.rs`). Toch staan er gegevens in die je
  niet in een chat wilt (IBAN, adres, SMTP-gebruiker, client-ID's).
- ARIA's eigen rechten zijn instellingen: `aria_navigeren`, `aria_lezen`, `aria_opdrachten`, `aria_beheren`,
  `aria_apps_allowed`, `computer_control`, `computer_folders`, `computer_programs`, en de volledige toegang
  (`volledige_toegang.rs`, B483).
- Veiligheidspoorten: noodstop (`noodstop.json`, `store::set_emergency_stop`), `geheugen_bescherming`,
  `gpu_beveiliging`, goedkeuringen (`approvals.rs`), verboden vensters (B555/B554, `computer.rs`).
- `weergave.json` (`weergave.rs`): thema, dichtheid, tekstgrootte, stem, taal, naam van de assistent. Geen
  versiegeschiedenis.

### 1.4 Modellen en aanbieders

- Systeembreed: `ai_provider`, `ai_model`, `ai_local_only`, `ai_rol_klein/midden/groot`, `ollama_url`,
  `autonomous_reasoning_local`, `fastpath_*`. Per agent: `model` in `agentconfig`.
- Sleutels per aanbieder in de sleutelkluis; die laten we nooit zien.

### 1.5 Koppelingen en MCP

- `apps_off` (B99): onderdelen van koppelingen die uit staan, bijvoorbeeld `google.mail`.
- ARNET als MCP-server: `mcp_enabled` en `mcp_scopes` (`mcp::SCOPES`); `mcp_clients.rs` schrijft alleen de
  configuratie voor andere AI-apps.
- Shopify-rechten: `winkelrechten.rs` en `shopify_recht_regelen` (B517 stap 3).

### 1.6 Workflows en automatiseringen

- `planner.rs`, tabel `automations`: status actief, gepauzeerd, geblokkeerd of verwijderd (`planner::set_status`, met
  regel in het actielogboek). n8n (`n8n.rs`) is een externe dienst met eigen bevestiging.

### 1.7 Brain en geheugen

- `agent_memories` (`geheugen.rs`), `kennis_van` per agent, en de instellingen `geheugen_bescherming`,
  `leerbank_delen`, `training_toestemming`, `aria_nakijken`, `aria_nakijken_daglimiet`.

### 1.8 Tauri-commando's (`apps/command-center/src-tauri/src/lib.rs`)

- `agent_settings`, `agent_settings_save/restore/reset/export/import/test`: het scherm Agents.
- `aria_agent_wijzigen(agent, change, confirmed)` (B517).
- `get_settings`/`save_settings`/`patch_settings`, `weergave_*`, `automation_set_status`, `set_emergency_stop`.

### 1.9 Wat ontbreekt

1. Eén plek die **alle** instellingen leest en schrijft: nu heeft elk domein een eigen route, en ARIA kan alleen
   agentrechten, voorkeuze en model.
2. Een **geschiedenis met oude en nieuwe waarde** voor systeem, weergave en automatiseringen. Het actielogboek is
   tekst; terugzetten kan alleen bij agents.
3. Een tabel in de chat met de echte instellingen en knoppen.
4. Vragen over de geschiedenis ("wat is gisteren gewijzigd?") en terugzetten vanuit de chat.
5. Een harde regel in de kern dat een wijziging **alleen** doorgaat na een voorstel plus een klik van de gebruiker
   (B517 vertrouwt op `confirmed: true` uit de app; de kern zelf onthoudt geen voorstel).
6. Een duidelijke regel tegen het verhogen van ARIA's eigen rechten en tegen het verzwakken van veiligheidspoorten
   vanuit de chat.

## 2. Ontwerp

### 2.1 Eén laag in de kern: `instellingen_cockpit.rs`

Elke instelling heeft één **sleutel**:

| Domein | Sleutel | Waarde |
|---|---|---|
| Agent | `agent.<id>.recht.<gereedschap>.<handeling>` | aan/uit |
| Agent | `agent.<id>.autonomie` | 0–4 |
| Agent | `agent.<id>.model` | `aanbieder model` of `standaard` |
| Agent | `agent.<id>.budget.<tokens_per_dag\|tokens_per_maand\|centen_per_dag\|centen_per_maand>` | getal of leeg |
| Agent / Brain | `agent.<id>.kennis_van` | lijst agent-id's |
| Systeem / modellen / Brain / MCP | `systeem.<veld>` | alleen velden uit een vaste lijst |
| Koppelingen | `koppeling.<onderdeel>` | aan/uit (uit = in `apps_off`) |
| Weergave | `weergave.<veld>` | alleen velden uit een vaste lijst |
| Workflows | `automatisering.<id>.status` | actief/gepauzeerd |

Functies:

- `overzicht(onderwerp)`: een tabel met de **echte** waarden uit database en runtime (agent, systeem, modellen,
  koppelingen, workflows, brain, weergave). Per rij: label, waarde, soort (aan/uit, keuze, getal, tekst), keuzes en
  of je hem vanuit de chat mag wijzigen.
- `voorstellen(sleutel, waarde)`: controleert, rekent nu → straks uit, zegt het gevolg en of er een goedkeuring
  nodig is, en legt het voorstel vast in `instelling_wijzigingen` met status `voorgesteld`. **Verandert niets.**
- `bevestigen(id)`: alleen vanuit de knop van de gebruiker. Controleert dat het voorstel nog open is (hooguit 15
  minuten oud), dat de noodstop uit is en dat de huidige waarde nog de oude is. Schrijft via de gewone route
  (`agentconfig::save`, `store::patch_settings`, `weergave::save`, `planner::set_status`), leest de waarde opnieuw
  en zet status `toegepast` alleen als die echt veranderd is; anders `mislukt`. Daarna een regel in het
  actielogboek.
- `afwijzen(id)`: status `afgewezen`.
- `geschiedenis(periode, onderwerp)`: wie, wanneer, wat, oud, nieuw, uitkomst.
- `terugzetten(id)`: een **nieuw voorstel** dat de oude waarde terugzet (`terug_van`), weer met Bevestigen.

### 2.2 Database V92: `instelling_wijzigingen`

`id, voorgesteld_at, besloten_at, door, sleutel, label, oud (JSON), nieuw (JSON), gevolg, status, resultaat,
terug_van`. Statussen: `voorgesteld`, `toegepast`, `mislukt`, `afgewezen`, `verlopen`.

### 2.3 Harde grenzen (in de kern, niet alleen in de app)

- **Nooit zonder klik.** `voorstellen` schrijft niets. Alleen `bevestigen(id)` schrijft, en dat Tauri-commando
  roept alleen de knop (of een door jou getypt "ja") aan. De opdrachtzin van ARIA kan alleen `voorstellen` starten.
- **ARIA verhoogt nooit haar eigen rechten.** Aanzetten van `aria_navigeren`, `aria_lezen`, `aria_opdrachten`,
  `aria_beheren`, `computer_control`, de lijsten met programma's en mappen, of MCP-scopes ruimer maken: geweigerd
  met de uitleg waar je het zelf doet. Uitzetten mag (na Bevestigen).
- **Veiligheid nooit zwakker vanuit de chat.** Noodstop, `geheugen_bescherming`, `gpu_beveiliging`,
  `ai_local_only` uitzetten, goedkeuringslimieten en betalen (`geld`, `betalen`) staan niet open voor de chat. Dat
  blijft een keuze in het ARNET-venster zelf (Instellingen / Agents). Strenger maken mag wel.
- **Geen geheimen.** Sleutels staan in de sleutelkluis en komen nergens in de laag. Persoonlijke velden (IBAN,
  adres, SMTP, client-ID's) staan niet in de lijst en worden niet getoond.
- **Geen tekst van buiten.** Een handeling komt alleen uit ARIA's eigen antwoord (register + opdrachtzin) en doet
  alleen een voorstel.
- **Noodstop** houdt elke `bevestigen` tegen.

### 2.4 In de chat

Nieuwe handelingen in het register en opdrachtzinnen:

| Handeling | Opdrachtzin | Wat de chat doet |
|---|---|---|
| `instellingen_tonen` (onderwerp) | `toon instellingen <onderwerp>` | tabel met echte waarden; per rij een schakelaar of knop "Wijzig" |
| `instelling_wijzigen` (sleutel, waarde) | `wijzig instelling <sleutel> naar <waarde>` | kaart nu → straks + gevolg + Bevestigen |
| `instellingen_geschiedenis` (periode) | `toon instellingen geschiedenis <periode>` | lijst met wie/wanneer/wat/oud/nieuw/uitkomst |
| `instelling_terugzetten` (wijziging) | `zet instelling terug <nummer>` | kaart met het terugzetvoorstel + Bevestigen |

Een schakelaar in de tabel doet hetzelfde als `wijzig instelling`: eerst de kaart, dan Bevestigen.

## 3. Plan in fasen

| Fase | Wat | Klaar als |
|---|---|---|
| A | Audit en plan (dit document) | in `docs/` |
| B | Kern: `instellingen_cockpit.rs` + DB V92, alle domeinen, grenzen, geschiedenis, terugzetten | kerntests groen voor de 6 acceptatiepunten |
| C | Register + opdrachtzinnen (`brain_core`, `assistent`), Tauri-commando's | registertest en opdrachtzin-tests groen |
| D | App: stappen, tabel met schakelaars, bevestigkaart, geschiedenis, terugzetten; `mock.ts` | Vitest groen, `tsc` schoon |
| E | PR, B-nummer en `LATEST` vlak voor de merge nakijken, merge, build en installatie | geïnstalleerd, ARNET start op `http://tauri.localhost/` |

### Acceptatie (en welke test het bewijst)

1. ARIA laat de echte rechten van een agent zien: `overzicht_agent_toont_echte_rechten` (kern), Vitest
   "toon instellingen agent".
2. Leesrecht erbij na één goedkeuring, opgeslagen en gecontroleerd: `leesrecht_na_bevestigen_en_gecontroleerd`.
3. Vorige configuratie terug: `terugzetten_maakt_nieuw_voorstel_en_zet_oude_waarde_terug`.
4. Systeem, modellen, koppelingen en workflows vanuit de chat: `systeem_model_koppeling_workflow`.
5. Niet goedgekeurd = geen effect: `voorstel_zonder_bevestigen_verandert_niets`, `afgewezen_en_verlopen`.
6. Alles in de geschiedenis: `geschiedenis_toont_alles_met_oud_en_nieuw`.

Daarnaast: `aria_verhoogt_nooit_eigen_rechten`, `veiligheid_niet_zwakker_via_chat`, `geen_geheimen_in_overzicht`,
`noodstop_houdt_bevestigen_tegen`, `intussen_gewijzigd_wordt_geweigerd`.
