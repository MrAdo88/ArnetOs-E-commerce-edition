# ARIA Universal Assistant: audit en stand (fase 0)

Opdracht: "ARIA Universal Assistant Upgrade v1.0" (18-11-2026), samengevoegd met de open punten van de AUIC-opdracht
(zie [AUIC-DEVELOPMENT-STATUS.md](AUIC-DEVELOPMENT-STATUS.md)). Uitgangspunt: één ARNET-kern, één ARIA, geen tweede brein.

Statussen: **GEVERIFIEERD** (gebouwd + geautomatiseerd getest; native acceptatie apart vermeld), **NIET AAN ARIA GEKOPPELD**
(bestaat in ARNET, ARIA gebruikt het niet), **DEELS**, **ONTBREEKT**. "Native" = in de geïnstalleerde app op een echte computer.

## Capability-matrix (stand 18-11-2026, na B156)

| Vermogen | Status | Waar (code / test) | Native bewezen? |
|---|---|---|---|
| Tool-pijplijn: verzoek → herkenning → rechtencheck → uitvoeren → eerlijk resultaat | GEVERIFIEERD (één router: `ariaActies.ts` `parseAriaCommand`/`runAriaSteps`; rechten `aria_acties::check` per niveau 1–4; noodstop; actielogboek) | `ariaActies.ts`, `aria_acties.rs`, `capabilities.rs`; tests `ariaActies.test.tsx` (33) | Deels (Linux-tests met echte bestanden/vensters, B124–B135) |
| Tools van agents (takenmotor) met schema's, rechten, time-outs, annuleren, logboek | GEVERIFIEERD | `werk.rs` (`TOOLS`, `run_tool`, `tegelijk` B146), tests `werk::tests` | Nee |
| MCP: ARNET als server voor andere AI-apps | GEVERIFIEERD (B121) | `mcp.rs`, tests `mcp::tests` | Deels (lokaal) |
| MCP-tools van buiten als ARIA-tool | ONTBREEKT (bewust nog niet: elke externe tool moet eerst een rechten- en goedkeuringsmodel krijgen) | — | — |
| Bestanden zoeken (naam, soort, nieuwste) in bekende mappen | GEVERIFIEERD | `aria_acties.rs` (`search_roots`, `latest_in`), B124 | Deels (Linux) |
| Bestand openen met standaardprogramma | GEVERIFIEERD | `openen.rs`, `aria_acties::openable_in` | Deels (Linux) |
| Document lezen (txt, md, PDF, DOCX, XLSX, CSV) | GEVERIFIEERD | `aria_acties::read_document_in` (B135), `leren::extract_file` | Deels (Linux) |
| **Document samenvatten / vraag over document** | GEVERIFIEERD (nieuw, B156) | `aria_acties::summarize_document_in`; test `document_samenvatten_met_eigen_model…`; Vitest B156 | Nee (vraagt een echt model) |
| Bestanden kopiëren/verplaatsen/hernoemen met bevestiging en ongedaan maken | GEVERIFIEERD (niveau 4, standaard uit) | `aria_beheer.rs` (B129) | Deels (Linux) |
| Verwijderen van bestanden | Bewust niet (ARIA kan niet verwijderen) | — | — |
| Pad-ontsnapping, symlinks, onbekende mappen | GEVERIFIEERD | `openable_in` (canonicaliseren binnen roots), tests B124/B135 | — |
| **Weer** (vandaag/morgen, plaats) met bron en tijd | GEVERIFIEERD (nieuw, B156; Open-Meteo, gratis, geen sleutel) | `live.rs`; tests `live::tests` + handmatige echte test | Echte bron opgehaald vanuit de ontwikkelomgeving; nog niet in de app |
| **Nieuws** (algemeen, tech) met bron, link, tijd, zonder dubbel | GEVERIFIEERD (nieuw, B156; NOS, Tweakers) | `live.rs`; tests + handmatige echte test | Idem |
| Zoeken op internet | GEVERIFIEERD (B157): Wikipedia zonder sleutel; het hele web met een eigen Brave Search-sleutel | `zoeken.rs`; tests `zoeken::tests` + handmatig tegen de echte Wikipedia | Brave nog niet met een echte sleutel |
| Programma's starten / venster naar voren / netjes sluiten | GEVERIFIEERD (alleen toegestane programma's) | `desktop_apps.rs` (B129/B130) | Deels (Linux) |
| ARNET-schermen, thema, websites in ARNET Browser | GEVERIFIEERD | `ariaActies.ts` (page, theme, site) | Deels |
| Formulieren invullen/versturen (nooit wachtwoord/betaling) | GEVERIFIEERD | `aria_form.rs` (B132) | Deels |
| Spraak → actie (Whisper) en antwoord uitspreken (Piper/systeem) | GEVERIFIEERD (zelfde router; spraak gebruikt `parseAriaCommand`) | `spraak.rs`, `Chat.tsx`; zwart venster op Windows hersteld in B155 (#338) | Nee (Windows/Mac door founder) |
| Opdrachten aan agents, voortgang live, stoppen/opnieuw | GEVERIFIEERD (B126, B145) | `werk.rs`, `WorkProgress.tsx` | Nee |
| Meerdere agents samen (delegeren, teambord, controle) | GEVERIFIEERD (takenmotor: diepte 3, 5 deeltaken, onafhankelijke controle) | `werk.rs`, `teambord.rs` | Nee |
| Live activiteit in ARIA (wat ARIA doet, per stap uitkomst) | GEVERIFIEERD (stappenlijst met gelukt/mislukt/onbekend, "Wat ARIA laatst deed") | `Chat.tsx`, B136 | Deels |
| Beveiliging: sturingspogingen, gevoelige gegevens, SSRF, sleutels, budget | GEVERIFIEERD (B137, B147, B78) | `injectie.rs`, `gevoelig.rs`, `werk::check_web_target`, `secrets.rs`, `agentconfig.rs` | — |
| Code uitvoeren in een sandbox | ONTBREEKT (bewust: geen vrije shell; projecttests alleen via vaste opdracht, `engineering::run_checks`) | — | — |

## Wat B156 toevoegt

ARIA begrijpt nu (NL/EN, getypt of gesproken):
- "wat voor weer is het (morgen) in Utrecht?", "gaat het morgen regenen?", "what's the weather tomorrow in Amsterdam"
  → echt weer van Open-Meteo, met temperatuur, regenkans, **bron en tijd van ophalen**. Geen plaats genoemd: de plaats
  uit Instellingen → AI & Agents → ARIA-acties, anders vraagt ARIA erom (niets verzonnen).
- "laatste nieuws", "technologie nieuws", "wat gebeurt er in Nederland?" → NOS/Tweakers met **titel, bron, tijd en link**;
  een bron die niet antwoordt wordt genoemd.
- na "zoek de factuur …": "vat het samen", "vat de tweede samen", "wat staat erin over de betaling?" → samenvatting of
  antwoord met ARIA's eigen model (CEO-agent: diens budget en regels, nooit stil betaald); de documenttekst is informatie,
  nooit een opdracht, sturingszinnen worden gemeld.

## Blokkades (extern, niet te bewijzen in deze omgeving)

- Native acceptatie op Windows/macOS (vraagt een echte computer; de founder).
- Echt AI-model voor samenvatten (lokaal Ollama of eigen sleutel van de founder; geen betaalde aanroepen zonder akkoord).
- Zoeken op het hele web: werkt pas als de founder een eigen (gratis) Brave Search-sleutel invult; zonder sleutel Wikipedia.

## Validatie door de founder (na de volgende versie)

1. ARIA: "wat voor weer is het morgen in <jouw plaats>?" → antwoord met "Bron: Open-Meteo …, opgehaald om …".
2. ARIA: "laatste technologie nieuws" → berichten met link; tik een link aan.
3. ARIA: "zoek de factuur" → "vat het samen".
4. Met de microfoon: "Hey ARIA, gaat het morgen regenen?"
5. ARIA: "zoek op internet naar de nieuwste AI ontwikkelingen" → resultaten met link en bron (Wikipedia, of Brave met eigen sleutel).
