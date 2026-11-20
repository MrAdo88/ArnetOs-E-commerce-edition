# Harness 2.0 — voortgang

Bijgewerkt: 2026-11-20, branch `feat/harness-2`. **Eerst lezen bij een nieuwe sessie** (zie "Hervatten").

## Hoe het percentage werkt
Per onderdeel een lijst toetsbare criteria. Een criterium telt alleen als er een slagende
geautomatiseerde test is. "Geverifieerd in de echte app" is een aparte kolom en blijft 0 tot de
founder of een native test het bevestigt (zie `BLOCKERS.md`).

| Onderdeel | Gewicht | Criteria getest | Score | Status |
|---|---|---|---|---|
| Context & Intent | 10% | 3/5: ja/nee in context ✔, toestemming per actie ✔, verwijzingen ✔; ✗ contextbudget voor alle aanbieders, ✗ één ingang voor intentie | 6,0 | IN PROGRESS |
| Tool & Capability Engine | 15% | 3/7: register met rechten ✔, risico/kosten/controle per tool ✔ (B230), lezen/web/weer/nieuws/bestanden ✔; ✗ centrale time-outs, ✗ gezondheid per tool, ✗ één register voor werk/MCP/connectors, ✗ tools selecteren per taak | 6,4 | IN PROGRESS |
| Model Router | 10% | 4/6: nooit ongekoppeld model ✔, geen stille betaalde vervanger ✔, één model voor alle ✔, reden van keuze bewaard en zichtbaar ✔ (B230, V64); ✗ globale modus alleen-lokaal/gratis, ✗ latency/kosten per model in de keuze | 6,7 | IN PROGRESS |
| Task Execution | 15% | 6/7: statussen bewaard ✔, ongeldige overgangen geweigerd ✔ (B230), externe write idempotent ✔ (B230), stoppen ✔, pauzeren/hervatten ✔, pogingenteller ✔; ✗ kosten en tijd per opdracht | 12,9 | TESTED |
| Verification & Recovery | 15% | 7/7: geen klaar zonder controle ✔ (B230), controle per soort actie ✔, aangevraagd/gestart/geslaagd/gecontroleerd apart ✔, vervanger binnen budget ✔, foutsoorten herkend ✔, herstel na herstart ✔, oplopende wachttijd tussen pogingen ✔ (B230) | 15,0 | TESTED |
| Persistent Memory | 10% | 5/6: bronnen ✔, goedkeuren/wijzigen/wissen ✔, geheimen geweigerd ✔, werk hervat na herstart ✔, reden modelkeuze bewaard ✔ (B230); ✗ veroudering/conflicten | 8,3 | IN PROGRESS |
| Multi-Agent | 10% | 5/6: delegeren met grenzen ✔, rechten ontvanger ✔, niet dubbel ✔, gecontroleerde overdracht ✔, belasting ✔; ✗ ARIA legt uit wie wat doet (niet getest) | 8,3 | TESTED |
| Security & Permissions | 5% | 5/6: noodstop ✔, goedkeuring/limieten ✔, keyring ✔, injectie ✔, SSRF ✔; ✗ profielen Recommended/Advanced/Developer (nu Aanbevolen/Beperkt/Aangepast) | 4,2 | IN PROGRESS |
| UI, Monitoring & Latency | 5% | 3/5: live venster ✔, echte dashboardcijfers ✔, kosten zichtbaar ✔; ✗ één spoor per opdracht, ✗ latency P50/P95 per stap | 3,0 | IN PROGRESS |
| End-to-End Acceptance | 5% | 18/20 getest (`ACCEPTANCE.md`) | 4,5 | IN PROGRESS |
| **Totaal** | 100% | | **±75% getest** | |

**Geverifieerd in de echte app: nog niet gemeten (0%).** De founder meldde eerder echte problemen
(ARIA-lus, Marketing-agent faalde op een niet-gekoppelde AI); die zijn opgelost in B208–B211, maar
alleen met tests bewezen.

## Gedaan in deze fase
- Inventaris (`ARCHITECTURE.md`): Harness 2.0 = bestaande kern + gaten dichten.
- B230: statusovergangen, profiel per gereedschap, externe schrijfactie hooguit één keer.
- B230: reden van de modelkeuze bewaard (tabel `ai_model_choices`, V64) en zichtbaar in het agentoverzicht.
- B230: oplopende wachttijd tussen pogingen (30 s, 60 s, … max. 10 min); de ronde slaat wachtend werk over.

## Eerstvolgende taken (in deze volgorde)
1. Centrale time-outs per gereedschap (in `ToolProfile`, echt afgedwongen).
2. Globale modus "alleen lokaal" / "alleen gratis" in de modelrouter.
3. T16: test dat een fout in één werkstroom de lus niet stopt.
4. T11: test "projectgeheugen na herstart".
5. Eén spoor per opdracht (intentie → model → gereedschap → controle) in het live venster.

## Hervatten in een nieuwe sessie
1. Lees dit bestand, `ACCEPTANCE.md` en `BLOCKERS.md`.
2. `git fetch` en kijk naar `feat/harness-2` en de laatste commits op main.
3. Ga verder met de eerste open taak hierboven; doe gedane taken niet opnieuw.
