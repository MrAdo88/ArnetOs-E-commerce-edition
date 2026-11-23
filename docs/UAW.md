# Universal Agent Workspace (UAW) — stand en plan

Opdracht van de founder (23-11): een volwaardige werkplek met sessies, redeneren, plannen, gereedschap en
live meekijken. Regel B208 blijft gelden: **geen tweede brein, geheugen, orchestrator of AI-beheer**; UAW
bouwt op wat er al is. Beslissing: B263.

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
| Sessies hernoemen, vastpinnen, archiveren, zoeken, kopiëren | — | ❌ → **gebouwd in B263** |
| Bericht kopiëren, bewerken en opnieuw sturen, opnieuw genereren | — | ❌ → **gebouwd in B263** |
| Werkplek met sessielijst, gesprek en activiteit naast elkaar | losse onderdelen (Chat in de rechterbalk, Werk-scherm) | ❌ → **pagina Sessies (B263)** |
| Bijlagen (bestanden, afbeeldingen) in het gesprek | — | ✅ tekst, PDF, Word, Excel, CSV (B263, stap 2); afbeeldingen ❌ (geen beeld-AI in de keten) |
| Een lopend antwoord stoppen | — | ✅ B263 stap 3: Stop-knop tijdens het schrijven; meeschrijvende lokale AI (Ollama) stopt meteen, bij andere diensten wordt het antwoord niet meer gebruikt |
| Model per sessie kiezen | per agent en "één model voor alle" | ✅ B263 stap 4 (alleen gekoppelde AI; nooit een stille vervanger) |
| Zoeken binnen één gesprek, heel lange gesprekken | — | ✅ B263 stap 5: zoeken binnen een sessie; lange sessies tonen eerst de laatste 60 berichten (oudere op verzoek) |

## Gebouwd in B263 (fase 1 en 2, eerste stap)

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

## Gebouwd in B263, stap 2: bijlagen

- **Database V67**: `conversation_attachments` (alleen de gelezen tekst, max. 12.000 tekens per bijlage; nooit het bestand).
- **Kern**: `attach` leest het bestand met de lezers van de Learning Studio (tekst, PDF, Word, Excel, CSV) en zet
  het klaar; met het volgende bericht wordt het aan die sessie gekoppeld. Elke beurt gaan de bijlagen van díe
  sessie mee naar de AI (nieuwste eerst, max. 16.000 tekens), gemarkeerd als informatie en door de
  injectiebewaking (`injectie::guard`); sturingszinnen worden vooraf gemeld. Hooguit 3 per bericht; een
  bijlage hoort bij één sessie; kopiëren neemt hem mee, terugzetten haalt hem weg. Afbeeldingen worden eerlijk
  geweigerd. Klaargezette maar nooit gestuurde bijlagen verdwijnen na een dag.
- **App**: paperclipknop en bestand slepen naar het invoervak; klaargezette bijlagen als labels (weg te halen),
  na versturen zichtbaar onder je bericht.

## Gebouwd in B263, stap 3: een antwoord stoppen

- **Kern** (`ai.rs`): elke beurt krijgt een nummer (`with_turn`); `request_stop` markeert hem. De AI-poort
  (`complete_with_schema`) doet daarna geen aanroep meer en gebruikt een laat binnengekomen antwoord niet;
  Ollama stopt meteen met lezen. Gestopt is **nooit** een reden om opnieuw te proberen of een andere (betaalde)
  AI te laten overnemen (`agentconfig::run_with`, `run_metered_format`). In het gesprek staat "Gestopt. Je kunt
  je vraag aanpassen en opnieuw sturen." (alleen om te tonen; gaat niet mee naar de AI); je vraag blijft staan.
- Eerlijk: een betaalde online dienst kan een antwoord dat al gemaakt werd, wel in rekening brengen.
- **App**: tijdens het schrijven wordt de verstuurknop een Stop-knop.

## Gebouwd in B263, stap 4: AI-model per sessie

- **Database V68**: `conversations.model_provider`, `model_name` (leeg = het model van de agent).
- **Kern**: `set_model` accepteert alleen een gekoppelde AI-dienst uit het modelregister (B208) en met "alleen
  gratis AI op deze computer" alleen Ollama; alles in het actielogboek, met gratis/betaald erbij.
  `agentconfig::generate_json_with_model` gebruikt dezelfde rechten, budgetcontrole, kennis en kostenmeting als
  de agent, maar **zonder** lokaal-eerst, reservemodel of overname: je krijgt het gekozen model of een eerlijke fout.
- **App**: keuzelijst "AI voor deze sessie" in de kop van Sessies; alleen gekoppelde diensten, met
  "(gratis, op deze computer)" of "(betaald)" erbij. Kopiëren neemt de keuze mee.

## Gebouwd in B263, stap 6: antwoorden zoals ChatGPT/Claude/Grok

- **Echte werkstappen** (`ai::with_stages`/`ai::stage`): gegevens uit ARNET, bijlagen gelezen, verbinden met
  welke AI en welk model, schrijven, ontvangen, controleren, team ingezet. Alleen wat de kern echt doet;
  geen animatie die doet alsof. Live met lopende tijd; daarna ingeklapt boven het antwoord ("Klaar in 6 s · 5 stappen").
- **Redenering** alleen als het model die zelf meestuurt (Ollama-veld `thinking` of `<think>…</think>`),
  inklapbaar en los van het antwoord. Wij verzinnen nooit een redenering.
- **Opmaak in Sessies**: antwoord als gewone tekst over de volle breedte (koppen, lijsten, codeblokken), je
  eigen vraag in een rustige ballon, een groot afgerond invoervak met paperclip en ronde verstuurknop.
- Niet gebouwd in stap 6: de werkstappen
  worden nog niet bewaard na herstart (alleen zolang het venster open is).

## Gebouwd in B271: afbeeldingen maken in het gesprek

- ARIA → Creative Director → `studio.afbeelding` (bestaand). Nieuw: `studio_jobs.work_id` (V69) en `images` in de
  gespreksweergave. Het gesprek toont wachtrij, voortgang, het beeld zelf of een eerlijke mislukking.
- Test: `beelden_van_het_team_verschijnen_in_het_eigen_gesprek` (kern), `ChatImages.test.tsx` (scherm).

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

1. ~~Bijlagen~~ (gedaan, B263 stap 2; afbeeldingen pas als er een beeld-AI in de keten zit).
2. ~~Een lopend antwoord stoppen~~ (gedaan, B263 stap 3).
3. ~~Model per sessie~~ (gedaan, B263 stap 4).
4. ~~Zoeken binnen een sessie en lange gesprekken~~ (gedaan, B263 stap 5; echte virtualisatie pas als 60-per-keer te traag blijkt).
5. Afbeeldingen als bijlage zodra er een beeld-AI in de keten zit.
