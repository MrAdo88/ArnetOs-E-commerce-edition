# Harness 2.0 — beslissingen

De beslissingen zelf staan in `docs/BESLISSINGEN.md` (doorlopende nummering). Hier alleen de lijst.

| # | Wat |
|---|---|
| B208 | Eén brein: Harness 2.0 bouwt op ARNET Brain/`werk.rs`, nooit een tweede orchestrator, geheugen of modelbeheer |
| B225 | ARIA begrijpt verwijzingen ("die andere", "de laatste", "de volgende") |
| B230 | Stap 1: vaste statusovergangen, profiel per gereedschap, externe schrijfactie hooguit één keer |
| B232 | Fase 2: fout in één werkstroom stopt niets (T16), alleen gratis AI op deze computer, duur per gereedschap (P50/P95), T11 getest |
| B233 | Fase 3: spoor per opdracht met model, contextbudget voor online AI, tegenstrijdig/verouderd geheugen gemarkeerd |
| B234 | Fase 4: één gereedschapsregister (agents, AI-koppeling, connectors), ontbrekend gereedschap wijst de weg, profiel Ontwikkelaar |
| B235 | ARIA zegt wie wat doet (rol, specialisme, lopend werk) uit de database, zonder AI |
| B238 | Tijdgrenzen nagelopen; git van agents begrensd (5 min) met bewakingstest |
| B240 | Eén ingang stap 1: gedeelde wegwijzer `intentie::route` voor ARIA-chat en opdrachtbalk |
| B246 | Eén ingang stap 2: ook de Task Commander via de wegwijzer; alle vier de ingangen lopen er nu langs |
| B245 | ARIA beantwoordt statusvragen uit ARNET zelf als er geen AI is (klantsimulatie ARIA-001) |
