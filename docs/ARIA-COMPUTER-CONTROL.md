# ARIA Computer Control — voortgang (11 vaste criteria, prompt v4.0)

De lijst met 11 criteria komt nu uit de Master Prompt v4.0 (16-11-2026). Een criterium telt pas met
implementatie én passend bewijs. Statussen staan los van elkaar:
**GEÏMPLEMENTEERD / LOKAAL GETEST / CI GEVERIFIEERD / NATIVE E2E GEVERIFIEERD / IN PRODUCTIE**.

| # | Criterium | Stand | Bewijs |
|---|---|---|---|
| 1 | Veilige opdrachtenparser | Telt | `ariaActies.test.tsx` (B102 e.v.), CI |
| 2 | ARNET-schermen openen | Telt | idem |
| 3 | Officiële websites openen | Telt | idem + kern `aria_acties` |
| 4 | Standaardmappen openen | Telt | idem (eerlijk "doorgegeven") |
| 5 | Weergave wisselen | Telt | idem |
| 6 | Meta-campagnes lezen via koppeling | Telt (tegen nagebootste server) | idem; echt account = criterium 10 |
| 7 | Rechten, noodstop en logboek | Telt | idem + kern; "stop alles" per stem/tekst (B129) |
| 8 | Echte acceptatie op een geïnstalleerd systeem | **Telt nog niet** | Linux: echte processen en bestanden in kerntests (lokaal + CI). Verpakte app op Windows, macOS en Linux nog niet door de founder getest |
| 9 | Echte spraakacceptatie | **Telt nog niet** | B127 geïmplementeerd + Vitest met nagebootste microfoon; test met echte microfoon ontbreekt |
| 10 | Echt Meta-account | **Geblokkeerd** | B128 (accountkeuze, sleutelcontrole, wachten bij te veel verzoeken) staat in main; vraagt het account van de founder |
| 11 | Bredere app-/bestandsbediening met toestemming | **Geïmplementeerd + CI geverifieerd, telt na jouw test** | B123/B124 programma's starten en bestanden openen; B129 projectmap, kopiëren/verplaatsen/hernoemen met bevestiging en ongedaan maken, programma's netjes sluiten (main); B130 vensters naar voren halen en draaiende programma's tonen; kern met echte bestanden, echt proces en echte vensters (Xvfb) op Linux, Vitest |

Extra (buiten de 11): meerstaps-uitvoering (B125) en opdrachten aan agents (B126).

**Score: 7/11 (64%).** Volgende punten die kunnen tellen: 11 (na CI + test in de app), 8 en 9 (test door de founder
op de geïnstalleerde app met echte microfoon), 10 (echt Meta-account).

## Fasen uit v4 en stand

| Fase | Onderwerp | Stand |
|---|---|---|
| A | Echte computerbediening | Programma's starten/sluiten, bestanden zoeken/openen, projectmappen, kopiëren/verplaatsen/hernoemen, vensters naar voren halen, draaiende programma's tonen en documenten voorlezen (B135): gebouwd. Binnen vensters van andere programma's klikken: nog niet |
| B | Browserbediening | Websites openen + inlogpagina herkennen, pagina lezen (titel, koppen, tekst; waarschuwing bij sturingspogingen, B131), formulieren invullen met controle en versturen alleen na Bevestigen (B132): gebouwd. Downloads en meerstaps web: nog niet |
| C | Stem naar actie | "Hey ARIA", push-to-talk, lokale Whisper/Piper, onderbreken, Stop: gebouwd; echte microfoontest ontbreekt |
| D | MCP en app-koppelingen | MCP-server (ChatGPT/Claude) live; overzicht "wat kan ARIA per app" met eerlijke stand (B133). Nog niet: Blender-specifieke koppeling, GitHub-acties vanuit ARIA |
| E | Meerstaps-uitvoering | B125: Stop, één nieuwe poging, Verder; agents via B126; eerst een plan bij grotere doelen, uitvoeren pas na klik (B134) |
| F | Echt Meta-account | Klaar om te testen op `feature/meta-account`; geblokkeerd op het account |
| G | Beveiliging | Geen shell, vaste doelen, toestemming per programma, bevestiging bij verplaatsen/hernoemen/sluiten, noodstop, logboek met taaknummer |
| H | Scherm | Voortgang, Stop, Verder, Bevestigen, Ongedaan maken, taaknummer, Plan uitvoeren; overzicht per app (B133) en "Wat ARIA laatst deed" (B136) |
| I | Echte acceptatie | Alleen Linux in tests; Windows/macOS: testlijst voor de founder |

## Testlijst voor de founder (geïnstalleerde app)

1. Instellingen → AI & Agents → ARIA-acties: zet **Niveau 4** aan.
2. Typ of zeg: "zoek de nieuwste pdf", daarna "zet deze bestanden in een nieuwe projectmap Test".
   Verwacht: "… gekopieerd naar "Test" (gecontroleerd op schijf)". Kijk in Documenten/ARNET/Projecten/Test.
3. "verplaats ze naar projectmap Test2" → **Bevestigen** → daarna **Ongedaan maken**. De bestanden staan weer op hun oude plek.
4. Sta Blender (of een ander programma) toe, "open Blender", daarna "sluit Blender" → **Bevestigen**. Verwacht "gesloten (gecontroleerd)",
   of "draait nog" als Blender vraagt om op te slaan.
5. "stop alles": de noodstop gaat aan. Zet hem zelf weer uit.
