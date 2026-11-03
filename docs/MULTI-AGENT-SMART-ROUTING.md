# ARNET Multi-Agent Workflow — fase: veilige specialist-routering

Status: **PR in concept**. Deze fase bouwt voort op de herstelblokkades van PR #133; geen zelfstandige wijziging in `main`.

## Bestaande architectuur hergebruikt

- `werk::delegate` bewaakt autonomie 4, `agents:uitvoeren`, maximale diepte, maximaal vijf directe kinderen, statusherstel en het actielogboek.
- `agentconfig` blijft de enige bron voor rechten en AI-configuratie. Een gekozen specialist gebruikt zijn **eigen reeds ingestelde model**; geen nieuwe cloudprovider, betaald fallback-model of nieuwe toegangsrechten.
- `work_items` en `work_steps` blijven de enige werkstroomdatabase; geen extra scheduler, API of verborgen achtergrondproces.

## Implementatie

1. Een hooggeautoriseerde agent mag `{"actie":"delegeren","agent":"auto",...}` gebruiken. Een vaste, controleerbare trefwoordlijst matcht het onderwerp van titel, omschrijving en acceptatiecriteria met een specialist.
2. De router kiest **alleen als precies één specialisatie matcht**. Geen match of meerdere vakgebieden = geweigerd; de agent kan om verduidelijking vragen of expliciet één specialist selecteren.
3. De ontvanger moet zichtbaar zijn in de actieve editie en zijn bestaande `ai:uitvoeren`-recht bezitten. Een onbereikbare/verborgen agent wordt nooit gestart.
4. Bij **acht of meer niet-afgeronde** taken van die specialist wordt automatisch delegeren geblokkeerd: geen onzichtbare opstapeling of overschakeling naar een andere agent.
5. Een identieke parent→agent-deeltaak (titel + omschrijving) krijgt nooit een tweede child-record, ook niet na een hervatte AI-planningslus. De bestaande child-id en status worden vermeld.
6. Alleen de routing is nieuw: alle bestaande eisen voor goedkeuring, budget, noodstop, bewijs en maximale werkstroomstappen blijven gelden. Expliciete agent-IDs behouden hun bestaande routeringsgedrag, inclusief de editiebeperking van PR #133.

## Controleerbare tests

- Eenduidige factuurspecialist wordt geselecteerd en dezelfde taak niet dubbel opgeslagen.
- Gemengde factuur- en voorraadvraag, onbekend werkdomein en specialist uit een andere editie: weigeren zonder side effects.
- Ingetrokken AI-recht of volle wachtrij: weigeren en geen deeltaak starten.
- Alle bestaande Rust-, React- en Tauri-tests en clippy via GitHub CI op exact de PR-head.

## Expliciete beperkingen

Dit is **deterministische, conservatieve routering**, geen bewezen algemeen redeneervermogen. Het systeem start geen nieuwe opdrachten uit zichzelf; een bestaande, geautoriseerde hoofdagent kan pas bij een delegatievraag auto-routering gebruiken. Geen kosten worden gemaakt in deze codewijziging; het daadwerkelijk uitvoeren van een later ingeplande deeltaak gebruikt de bestaande ingestelde AI-provider en diens bestaande budgetcontroles.

Het automatisch opnieuw proberen van mislukte subtaken, risicogebaseerde planningen, geavanceerde vaardighedencatalogi en menselijke escalatie volgen alleen na een afzonderlijke testbare fase.

**Niet mergen/deployen** voordat exacte-head CI, beveiligingsreview en passende native acceptatie zijn bevestigd.
