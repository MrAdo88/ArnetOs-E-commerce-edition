# ARNET Multi-Agent Workflow — fase: bewijscontrole en escalatie bij overdracht

## Waarom

De bestaande takenmotor laat de CEO-agent doorgaan zodra een specialist als `COMPLETED` geregistreerd is. Een database- of herstelprobleem kan echter een voltooiingsstatus opleveren zonder resultaat of vereiste bewijsstappen. Een geannuleerde of herhaaldelijk mislukte deeltaak moet bovendien herkenbaar ter beoordeling blijven staan.

## Gedrag

- **Controle buiten het resultaatmodel:** bij een overdracht controleert de takenmotor zelf het terminale resultaat, de opgeslagen geslaagde gereedschaps-/delegatieuitkomsten indien criteria of vereiste resultaten bestaan, en een expliciet goedgekeurd controlelog indien acceptatiecriteria bestaan. Geen nieuw LLM-verzoek of betaalde verificatie.
- Een voltooid kind met lege resultaatstekst, onbewezen acceptatiecriteria of onvoltooide onderliggende afhankelijkheden blijft geblokkeerd. Het `next_action`-veld legt precies vast wat ontbreekt.
- Na herstel van de vereiste bewijsstappen wordt de ouder via de bestaande wachtlus automatisch hervat.
- `CANCELLED` of `FAILED` na gebruik van de enige automatische lokale herstelpoging veroorzaakt één duidelijke `escalatie`-logstap en een melding dat de gebruiker moet beoordelen. Er worden geen extra agents gestart; annuleren of veilig opnieuw plannen blijft expliciet.
- Alle auditstappen gebruiken de bestaande SQLite-`work_steps` en statusvelden. Ongewijzigde blokkades schrijven niet elke scheduler-ronde opnieuw meldingen.
- Dezelfde bewijscontrole geldt óók na handmatig `retry(parent)`, zodat handmatige herinplanning de overdrachtscontrole niet overslaat.
- Databasefouten bij de reeds ontvangen overdracht worden niet meer stilzwijgend als “al gezien” beschouwd.

## Regressietests

1. `COMPLETED` zonder resultaat, zonder gereedschapsuitkomst of zonder goedgekeurde criteria blijft geblokkeerd; na werkelijke bewijslogs hervat de hoofdtaak, zonder logspam.
2. Een geannuleerd kind escaleert één keer, zonder verborgen vervangende deeltaak.
3. Handmatige herstart van de ouder kan een onbewezen voltooid kind niet als succesvol beschouwen.

## Grenzen

Dit is een **deterministische second-pass validatie**, geen onafhankelijke menselijke review en geen tweede AI-model met inhoudelijke fact-checking. Bestaande veiligheidsmaatregelen, providerinstellingen en goedkeuringen worden niet omzeild. Native desktopacceptatie en een externe code/security review moeten apart worden voltooid vóór productiegebruik.

Gestapelde reviewvolgorde: #133 → #134 → #135 → deze PR. Niets automatisch mergen of deployen.
