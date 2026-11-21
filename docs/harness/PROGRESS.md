# Harness 2.0 — voortgang

Bijgewerkt: 2026-11-20, branch `feat/harness-2`. **Eerst lezen bij een nieuwe sessie** (zie "Hervatten").

## Hoe het percentage werkt
Per onderdeel een lijst toetsbare criteria. Een criterium telt alleen als er een slagende
geautomatiseerde test is. "Geverifieerd in de echte app" is een aparte kolom en blijft 0 tot de
founder of een native test het bevestigt (zie `BLOCKERS.md`).

| Onderdeel | Gewicht | Criteria getest | Score | Status |
|---|---|---|---|---|
| Context & Intent | 10% | 4/5: ja/nee in context ✔, toestemming per actie ✔, verwijzingen ✔, contextbudget voor alle aanbieders ✔ (B233); ✗ één ingang voor intentie (nu vier parsers) | 8,0 | IN PROGRESS |
| Tool & Capability Engine | 15% | 6/7: register met rechten ✔, risico/kosten/controle per tool ✔ (B230), lezen/web/weer/nieuws/bestanden ✔, gemeten duur en mislukkingen per tool ✔ (B230, V65), één register voor werk/MCP/connectors ✔ (B234), gereedschap per agent op rechten gefilterd ✔ (per taak bewust niet, B234); ✗ centrale, afgedwongen time-outs | 12,9 | IN PROGRESS |
| Model Router | 10% | 5/6: nooit ongekoppeld model ✔, geen stille betaalde vervanger ✔, één model voor alle ✔, reden van keuze bewaard en zichtbaar ✔ (B230, V64), stand "alleen gratis AI op deze computer" ✔ (B230); ✗ latency/kosten per model in de keuze | 8,3 | IN PROGRESS |
| Task Execution | 15% | 6/7: statussen bewaard ✔, ongeldige overgangen geweigerd ✔ (B230), externe write idempotent ✔ (B230), stoppen ✔, pauzeren/hervatten ✔, pogingenteller ✔; ✗ kosten en tijd per opdracht | 12,9 | TESTED |
| Verification & Recovery | 15% | 7/7: geen klaar zonder controle ✔ (B230), controle per soort actie ✔, aangevraagd/gestart/geslaagd/gecontroleerd apart ✔, vervanger binnen budget ✔, foutsoorten herkend ✔, herstel na herstart ✔, oplopende wachttijd tussen pogingen ✔ (B230) | 15,0 | TESTED |
| Persistent Memory | 10% | 6/6: bronnen ✔, goedkeuren/wijzigen/wissen ✔, geheimen geweigerd ✔, werk hervat na herstart ✔, reden modelkeuze bewaard ✔ (B230), tegenstrijdig/verouderd gemarkeerd ✔ (B233) | 10,0 | TESTED |
| Multi-Agent | 10% | 5/6: delegeren met grenzen ✔, rechten ontvanger ✔, niet dubbel ✔, gecontroleerde overdracht ✔, belasting ✔; ✗ ARIA legt uit wie wat doet (niet getest) | 8,3 | TESTED |
| Security & Permissions | 5% | 6/6: noodstop ✔, goedkeuring/limieten ✔, keyring ✔, injectie ✔, SSRF ✔, profielen Aanbevolen/Aangepast(=Uitgebreid)/Ontwikkelaar ✔ (B234) | 5,0 | TESTED |
| UI, Monitoring & Latency | 5% | 5/5: live venster ✔, echte dashboardcijfers ✔, kosten zichtbaar ✔, P50/P95 per gereedschap ✔ (B230), spoor per opdracht met model ✔ (B233). Nog niet: latency van de spraakketen in de kern bewaren | 5,0 | TESTED |
| End-to-End Acceptance | 5% | 20/20 getest tegen nagebootste diensten (`ACCEPTANCE.md`) | 5,0 | TESTED |
| **Totaal** | 100% | | **±90% getest** | |

**Geverifieerd in de echte app: nog niet gemeten (0%).** De founder meldde eerder echte problemen
(ARIA-lus, Marketing-agent faalde op een niet-gekoppelde AI); die zijn opgelost in B208–B211, maar
alleen met tests bewezen.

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

## Eerstvolgende taken (in deze volgorde)
1. Eén ingang voor intentie (nu `assistent`, `opdracht`, `commander::propose` en `ariaActies.ts`).
2. Centrale, afgedwongen time-outs per gereedschap (nu hebben netwerk- en testgereedschap eigen grenzen in hun module).
3. Multi-agent: test dat ARIA uitlegt welke agent waarvoor verantwoordelijk is.
4. Verificatie in de echte app (founder, na een release).

## Hervatten in een nieuwe sessie
1. Lees dit bestand, `ACCEPTANCE.md` en `BLOCKERS.md`.
2. `git fetch` en kijk naar `feat/harness-2` en de laatste commits op main.
3. Ga verder met de eerste open taak hierboven; doe gedane taken niet opnieuw.
