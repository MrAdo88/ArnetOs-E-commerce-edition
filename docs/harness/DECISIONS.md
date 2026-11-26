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
| B245 | ARIA beantwoordt statusvragen uit ARNET zelf als er geen AI is (klantsimulatie ARIA-001) |
| B246 | Eén ingang stap 2: ook de Task Commander via de wegwijzer; alle vier de ingangen lopen er nu langs |
| B309 | Master Development Directive (V75/V76): Task Commander via één brein + Ollama JSON-schema + `num_predict: 1024`; duur/tokens/kosten per werkstroom (`WorkPanel.tsx`) & P50 per AI-model (`AiConnect.tsx`); exacte `€0,00`-boekhouding gratis Ollama; multi-channel proactieve voorraad + echte Woo/bol-omzet; `werkwijzen`→`verbetering` verbeterlus; ARIA-bediening voor routines/automatiseringen; stille Windows-toasts + desktop-only `rlib`; live Windows/Ollama E2E UAT geslaagd |
