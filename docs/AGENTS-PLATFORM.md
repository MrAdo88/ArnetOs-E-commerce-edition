# ARNET Agents-platform — plan en stand (B60)

Opdracht van de founder (29-10, "Master Development Prompt v3.0"): van ARNET een platform maken
waarin elke gespecialiseerde agent zelfstandig professioneel werk doet, terwijl de gebruiker de
volledige controle houdt over model, gedrag, rechten, autonomie, geheugen en verbetering.

**Keuzes van de founder (29-10):** bouwen in déze repository; alle fasen achter elkaar (met
tussentijdse meldingen; geld, sleutels en publiceren blijven altijd vragen); de 13
engineering-agents worden een **product voor klanten** (aan hún projecten), niet om ARNET zelf te
laten ontwikkelen.

## Vaste grenzen (gelden op elk autonomieniveau)
- Geld alleen met goedkeuring, behalve binnen de automatische limiet die de gebruiker zelf instelt;
  harde limieten per agent en per platform worden nooit overschreden (`approvals.rs`).
- Noodstop voor elke stap; alles in het actielogboek; sleutels alleen in de keyring.
- Een agent kan zijn eigen rechten, autonomie, budget of veiligheidsregels nooit wijzigen
  (`agentconfig::save` accepteert alleen `gebruiker`).
- Niets verzinnen: geen gegevens = dat zeggen; prompt- of geheugenwijzigingen heten nooit "training".

## Fasen
| Fase | Inhoud | Stand |
|---|---|---|
| 1 Fundament | Per agent: aanbieder/model/reserve, temperatuur, lengte, wachttijd, denkniveau, herhalingen (alleen wat de aanbieder ondersteunt); instructies (basis, rol, doelen, stijl, escalatie, verboden); autonomie 0–4; rechten per gereedschap × handeling; AI-budget (tokens/€ per dag/maand) en gebruik; versies, terugzetten, standaard, export/import; uitproberen zonder opslaan. Bestaande AI-taken gebruiken de instellingen van hun agent. | ✅ 29-10 |
| 2 Takenmotor | Duurzame takenwachtrij (QUEUED/RUNNING/BLOCKED/VERIFYING/FAILED/COMPLETED/APPROVAL_REQUIRED), gestructureerde berichten, gereedschapsregister met rechtencontrole, AI-gereedschapslus met begrensde herhalingen, annuleren, herstel na herstart, delegeren tussen agents | ✅ 29-10 (B61) |
| 3 Geheugen en evaluaties | Geheugen per agent (inzien, wijzigen, wissen, zoeken met bron), gedeelde kennis; testsets, scores (kwaliteit, kosten, tijd), vergelijken, regressies | ✅ 29-10 (B62) |
| 4 Verbeterlus en fine-tuning | Kandidaat-instructies uit fouten → testen tegen vaste testset → aanbevelen → activeren volgens beleid → terugdraaien bij achteruitgang; echte modeltraining alleen waar de aanbieder het kan, met akkoord (kost geld) | ✅ 29-10 (B63); fine-tuning: alleen trainingsset, uploaden wacht op akkoord |
| 5 Engineering-agents | 13 rollen (orchestrator, architect, frontend, backend, AI, database, security, QA, DevOps, cross-platform, integratie, performance, release) voor klantprojecten, met eigen instructies, gereedschap en evaluaties | ✅ 29-10 (B64): lezen, voorstellen, tests met goedkeuring |
