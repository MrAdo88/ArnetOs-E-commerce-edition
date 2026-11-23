# Universal Agent Workspace (UAW) — stand en plan

Opdracht van de founder (23-11): een volwaardige werkplek met sessies, redeneren, plannen, gereedschap en
live meekijken. Regel B208 blijft gelden: **geen tweede brein, geheugen, orchestrator of AI-beheer**; UAW
bouwt op wat er al is. Beslissing: B257.

## Fase 0 — wat er al is (audit)

| Onderdeel uit de opdracht | Bestaat al in | Stand |
|---|---|---|
| Gesprekken bewaard, per agent | `assistent.rs` (tabellen `conversations`, `conversation_messages`, `conversation_work`) | ✅ blijft na herstart |
| Antwoorden die meelopen (streaming) | `assistent::ask_agent_streaming`, `Chat.tsx` (B90, B177) | ✅ |
| Begrijpen → plannen → uitvoeren → controleren | `intentie::route` (één ingang), `werk.rs` (statussen, controle vóór klaar, B230), Task Commander (plan met stappen) | ✅ getest (Harness 2.0) |
| Live activiteit met status en tijd | `werk.rs`-stappen, `WorkProgress.tsx`, Live Shell, neuraal web | ✅ |
| Meerdere agents, delegeren met grenzen | `werk.rs` (overdracht), `agentconfig.rs`, ARIA als aanspreekpunt | ✅ |
| Modellen per agent, geen stille betaalde vervanger | `modelregister.rs`, `modelkeuze.rs`, `ai.rs` (B208, B230) | ✅ |
| Geheugen met goedkeuring | `geheugen`/kennis (B230, B233) | ✅ |
| Gereedschap via één register, rechten, noodstop, logboek | `capabilities::tool_registry`, `approvals.rs`, `runtime::guard`, actielogboek | ✅ |
| Sessies hernoemen, vastpinnen, archiveren, zoeken, kopiëren | — | ❌ → **gebouwd in B257** |
| Bericht kopiëren, bewerken en opnieuw sturen, opnieuw genereren | — | ❌ → **gebouwd in B257** |
| Werkplek met sessielijst, gesprek en activiteit naast elkaar | losse onderdelen (Chat in de rechterbalk, Werk-scherm) | ❌ → **pagina Sessies (B257)** |
| Bijlagen (bestanden, afbeeldingen) in het gesprek | — | ❌ open |
| Een lopend antwoord stoppen | alleen werk (Stoppen) en de noodstop | ❌ open (de AI-aanroep is niet af te breken) |
| Model per sessie kiezen | per agent en "één model voor alle" | ❌ open |
| Zoeken binnen één gesprek, heel lange gesprekken | zoeken over alle sessies ✅; virtualisatie niet | ⚠️ deels |

## Gebouwd in B257 (fase 1 en 2, eerste stap)

- **Database V66**: `conversations.pinned` en `archived` (niets nieuws ernaast; bestaande gesprekken = sessies).
- **Kern** (`assistent.rs`): `search` (titel én berichttekst, gewone of archief, vastgepind eerst),
  `rename`, `set_pinned`, `set_archived`, `duplicate` (berichten, níet het werk van specialisten),
  `rewind` (terug naar een eigen bericht voor bewerken/opnieuw genereren; werk blijft in Werkstromen).
  Een nieuw bericht in een gearchiveerde sessie haalt die terug. Alles in het actielogboek.
- **App**: pagina **Agents → Sessies**: links de sessies (nieuw per agent, zoeken, Actief/Archief,
  vastpinnen, hernoemen, kopiëren, archiveren, wissen met bevestiging), midden het gesprek (dezelfde Chat
  en regels), rechts de activiteit van deze sessie (werk van specialisten live, met Stoppen/Opnieuw, en
  wat op jouw akkoord wacht). Bij elk bericht: kopiëren, bewerken en opnieuw sturen, opnieuw genereren,
  tijd.

## Acceptatiecriteria (alleen meetellen met een slagende test)

| # | Criterium | Stand |
|---|---|---|
| 1 | Losse sessies maken en beheren | ✅ test `sessies_beheren_zonder_menging_en_blijvend`, `Sessions.test.tsx` |
| 2 | Gesprekken blijven na een herstart | ✅ dezelfde kerntest (database opnieuw geopend) |
| 3 | Wisselen zonder menging | ✅ kern- en schermtest |
| 4 | Opdrachten in gewone taal | ✅ bestaand (Harness 2.0, `intentie::route`) |
| 5 | Plan met stappen | ✅ bestaand (Task Commander, werk.rs) |
| 6 | Gekoppelde modellen gebruiken | ✅ bestaand; echt bewijs: AI-proef op eigen pc (founder) |
| 7 | Toegestaan gereedschap gebruiken | ✅ bestaand (register + rechten) |
| 8 | Goedkeuren of weigeren | ✅ bestaand (approvals.rs); in Sessies zichtbaar |
| 9 | Live activiteit | ✅ bestaand; nu ook per sessie |
| 10 | Pauzeren en hervatten | ✅ bestaand (werk.rs) |
| 11 | Uitvoering vastgelegd | ✅ bestaand (actielogboek, werkstappen, tool_timings) |
| 12 | Resultaat apart gecontroleerd | ✅ bestaand (B230) |
| 13 | Mislukking veilig afgehandeld | ✅ bestaand (B230, T16) |
| 14 | Meerdere agents in eigen sessies | ✅ sessie per agent; test per agent in `search` |
| 15 | Werkt met echte AI en echt gereedschap | ⏳ alleen tegen nagebootste diensten; founder test op eigen pc |

## Volgende stappen (in deze volgorde)

1. Bijlagen in het gesprek (bestand of afbeelding kiezen; tekst/PDF via de bestaande documentlezer, nooit als opdracht).
2. Een lopend antwoord stoppen (afbreekbare AI-aanroep in `ai.rs`, met eerlijke melding).
3. Model per sessie (bovenop `modelkeuze.rs`, met dezelfde regels voor betaalde AI).
4. Zoeken binnen een sessie en vlot scrollen bij heel lange gesprekken.
