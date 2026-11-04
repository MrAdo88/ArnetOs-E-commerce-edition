# Multi-Agent Autonomous Workflow — fase: begrensd lokaal foutherstel

## Context

Deze fase is gestapeld op de veilige overdracht van PR #133 en de specialist-router van PR #134. De bestaande SQLite-`work_items`, `work_steps`, `agentconfig`, noodstop, auditlog en gebruikersgoedkeuring blijven leidend. Geen afzonderlijke planner, tweede modelgateway of nieuwe permissions.

## Gedrag

Wanneer een gedelegeerde child definitief **FAILED** is na een **herkenbare lokale Ollama-verbinding-/5xx-fout**, blijft de parent geblokkeerd. Na minimaal vijf minuten mag de bestaande runtime **hooguit één** extra poging starten, uitsluitend wanneer:

- de parent nog actief en geblokkeerd is en exact deze child verwacht;
- de child vóór het falen **geen** tool, goedkeuring of nieuwe delegatie heeft uitgevoerd;
- de fout afkomstig is van een echte mislukte provider-aanroep in `work_steps` (geen vrije AI-tekst);
- de huidige agent AI mag uitvoeren, alleen lokale Ollama gebruikt en **geen** fallback-model heeft;
- de ingestelde Ollama-URL de expliciet ondersteunde loopback-URL is (`localhost`, `127.0.0.1`, `[::1]` op poort 11434);
- de noodstop niet actief is.

De herstelteller is een **duurzaam markerrecord** in `work_steps`. Marker, herinplanning en taaksynchronisatie worden atomair in één SQLite-savepoint weggeschreven; na crash of nieuw falen volgt geen tweede autonome herstart.

## Verlaagde bevoegdheden bij herstel

Na de marker is de herstelde workflow **alleen-lezen**, ongeacht oude of inmiddels gewijzigde toolrechten. De dispatcher én het tooluitvoeringspunt weigeren `schrijven`, `uitvoeren` en `extern`. Nieuwe agentdelegaties worden geweigerd. De provider wordt vóór iedere nieuwe AI-aanroep opnieuw gecontroleerd, zodat een latere wijziging naar een betaalde provider/fallback de workflow blokkeert. `COMPLETED` is pas mogelijk na ten minste één geslaagde read-only gereedschapsuitkomst plus de bestaande verificatie bij acceptatiecriteria.

Als automatische herstelinvoer niet in aanmerking komt (zoals een betaald model, uitgevoerde tool, goedkeuring, onduidelijke fout, te recente fout of gewijzigde rechten), blijft de child **FAILED** en de parent geblokkeerd; de gebruiker behoudt de bestaande handmatige retry.

## Beperkingen en acceptatie

- Dit is bewust **geen algemene autonomische retry** voor schrijftaken, gemengde agents, cloud-API's, 429-quotafouten, betalingen of time-out van een willekeurige derde partij.
- Geen modelkeuze, kosten-, veiligheids- of rechteninstelling wordt gewijzigd. Een latere lokale herstelpoging zal lokaal rekentijd gebruiken, zonder stille overstap naar betaalde cloudinference.
- Regressietests dekken eenmalig herstel, cooldown, betaald/niet-lokaal geweigerd, eerdere tools geweigerd, schrijfguard en bewijsvereiste.
- Vereist groene exact-head CI, securityreview, native end-to-end en onafhankelijke review vóór merge/release.

**Draft/geen merge/deploy.**
