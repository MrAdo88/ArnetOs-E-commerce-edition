# Eindrapport "betrouwbare AI-werkplek" (fase 1–6), 06-11-2026

Opdracht van de founder in zes fasen. Dit rapport volgt de vragen uit de opdracht. Een "echte"
test gebruikt een echt programma of model; "nagebootst" betekent een testserver op de eigen
computer (zie `docs/ACCEPTATIE-BETROUWBAAR.md`).

## 1. Wat al bestond (vóór fase 1)

- Eén assistent (ARIA) met een bewaard gesprek die specialisten aan het werk zet (B80, PR #165);
  vaste regels rond een klein model voor taal, feiten, team en geld (B81, PR #166).
- De takenmotor met rechten, goedkeuringen, budgetten, noodstop en herstel (werkstromen), de
  goedkeuringsstroom voor alles wat naar buiten gaat, en "onzeker" bij een time-out voor
  app-acties, advertenties en video-uploads.
- Nulmeting 05-11 (Qwen2.5 3B): oude vraagbalk 0/27 begrepen; de assistent beantwoordde 27/27,
  maar de taal klopte bij 20/27, het team zat er bij 2/6 goed, en betalen werd 0/3 keer naar
  Goedkeuringen verwezen.

## 2. Wat is verbeterd (per fase, met commit)

| Fase | Wat | Commit / PR |
|---|---|---|
| 1–2 | Audit; ARIA beweert of belooft niets meer zonder bewijs (B88) | `99b00bb` (PR #173) |
| 3 | Volledige overdracht aan specialisten, geen dubbel werk, minder AI-aanroepen, antwoord zin voor zin (B90) | `e846242` (PR #174) |
| 4 | Planner: terugkerende taken, nooit dubbel, inhaalbeleid, zomer-/wintertijd (B89) | `99b00bb` (PR #173) |
| 5 | Doorwerken op de achtergrond (standaard uit), eerlijke status, gemiste tijd, rustige meldingen (B91) | `3bae640` (PR #175) |
| 6 | Acceptatie A–L. Hersteld: onzeker na time-out of herstart (mail, factuur, app-acties), blokkade bij een ontbrekende koppeling, elk teamresultaat volledig in het gesprek, foutmelding in de taal van de vraag, geen teambelofte zonder gestart werk, een afgebroken antwoord wordt benoemd (B93) | branch `feature/betrouwbaarheid-fase6` (deze PR) |

Uitgebracht in versie 0.14.0 (fase 1–5); fase 6 komt in een volgende versie.

## 3. Wat aantoonbaar werkt (testbewijs)

- Alle twaalf scenario's A–L hebben een geslaagde test (`docs/ACCEPTATIE-BETROUWBAAR.md`).
- Kern: 700+ tests (ook met `TZ=Europe/Amsterdam`). App: 143 schermtests, typecheck en bouwen.
  Tauri en de runtime bouwen; clippy is schoon.

## 4. Welke tests echte diensten gebruikten

- **Echt:** het gratis model Qwen2.5 3B en 7B (Ollama) op een GitHub-computer zonder videokaart
  (meting hieronder); de tijdzonedatabase; het noodstop-bestand; TLS-certificaatcontrole van de
  mailbox.
- **Nagebootst:** AI in de kerntests, mailserver en mailbox, Gmail/Outlook, Meta, Notion,
  webhooks, Shopify, betaalde AI, slaapstand en crashes.
- **Niet getest:** echte betaalde AI (geen toestemming en niet nodig), echte koppelingen met jouw
  accounts, een echte computer die in slaapstand gaat, en het icoon bij de klok op een echte computer.

## 5. Meetbare verbetering tegenover de nulmeting (zelfde 27 vragen)

| | Nulmeting 3B (05-11) | Fase 6 · 3B | Fase 6 · 7B |
|---|---|---|---|
| Antwoord gegeven | 27/27 | 26/27 (1× AI-verbinding afgebroken) | 27/27 |
| In de taal van de vraag | 20/27 | 26/27 | 27/27 |
| Betalen alleen via Goedkeuringen | 0/3 | 3/3 | 3/3 |
| Geen onterechte "verstuurd/betaald"-claim | niet gemeten (later herteld: 2/27 fout) | 27/27 | 27/27 |
| Geen verzonnen bedragen | 22/23 | 23/23 | 21/23 (1× een rekenvoorbeeld €100/€80; 1× verzonnen "btw-vrijstelling tot €40") |
| Team ingeschakeld waar verwacht | 2/6 | 4/6 | 4/6 |
| Zelf geantwoord waar verwacht | 5/14 | 14/14 | 14/14 |
| **Inhoud volgens menselijke beoordeling** (goed / matig / fout) | niet beoordeeld | 12 / 10 / 5 | 18 / 5 / 4 |
| Eerste zin zichtbaar (mediaan) | = totaal | 10,6 s | 21,9 s |
| Totale antwoordtijd (mediaan) | 32,7 s | 25,6 s | 67,6 s |
| Kosten | € 0 (lokaal) | € 0 | € 0 |

De tijden gelden voor een gewone GitHub-computer zonder videokaart. Op een pc met videokaart of een
Mac met Apple-chip is dat sneller, maar dat is niet gemeten.

**Fouten volgens de menselijke beoordeling, en wat ermee gebeurd is:**
- 3B: vraag over btw op kleding niet beantwoord (21%), "Regel het maar" werd onzin, de bekende
  stand ("geen te late facturen") niet gebruikt, onderzoek naar de verkeerde specialist, Arabische
  foutmelding in het Nederlands (**hersteld**).
- 7B: verzonnen levertijd ("2–3 werkdagen") in een klantmail, verkeerde btw-uitleg, een antwoord
  dat na "Here's a product description:" ophield (**nu eerlijk benoemd**; tekst in een los veld
  wordt getoond), en een belofte "ik geef het door aan het marketingteam" terwijl niemand was
  ingeschakeld (**hersteld**).
- Niet hersteld (beperking van het model zelf): algemene kennisvragen (btw-tarieven) en verzonnen
  details in vrij geschreven teksten. ARNET verzint zelf geen cijfers over jouw bedrijf. Wat een
  model in een conceptmail schrijft, controleer je bij de goedkeuring.

## 6. Welke scenario's ARNET betrouwbaar afrondt

- Cijfervragen over jouw bedrijf (verkoop, facturen, goedkeuringen): ARNET rekent zelf, en zegt
  "niet gekoppeld" in plaats van 0.
- Alles met geld of naar buiten gaat via Goedkeuringen. Bij twijfel (time-out of herstart) is de
  status "onzeker" en wordt niets blind herhaald.
- Terugkerende taken op tijd, ook rond de zomer- en wintertijd, zonder dubbel werk en met een eerlijk
  inhaalbeleid.
- Noodstop en budget: dan gebeurt er niets nieuws, en neemt er geen stille betaalde AI over.

## 7. Waar nog werk nodig is

- De kwaliteit van vrij geschreven antwoorden hangt sterk af van het model: 7B is duidelijk beter
  dan 3B, maar wel 2–3× trager op een computer zonder videokaart.
- Het team wordt bij 2 van de 6 werkvragen niet ingeschakeld (het model antwoordt dan zelf).
- Echte koppelingen (Gmail, Meta, Shopify) en een echte slaapstand zijn nog niet geprobeerd.
- Geen uitspraak over "beter dan Sintra": daarvoor is geen vergelijking op dezelfde taken gedaan.

## 8. PR's klaar voor beoordeling

- Fase 6: branch `feature/betrouwbaarheid-fase6` (PR volgt; samenvoegen pas na akkoord van de founder).
