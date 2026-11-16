# ARIA Computer Control — voortgang (11 vaste criteria)

**Let op:** de oorspronkelijke lijst met 11 criteria van de voortgangsmonitor stond niet in de repository.
Hieronder de reconstructie uit de Master Prompt v3.0 (7 eerder als klaar gemelde punten + 4 open fasen).
De noemer blijft 11. Een criterium telt pas als "klaar" met implementatie én test- of acceptatiebewijs.

| # | Criterium | Stand | Bewijs |
|---|---|---|---|
| 1 | Opdrachten veilig begrijpen (NL/EN, vaste doelen, anders gewoon gesprek) | Klaar | `ariaActies.test.tsx` (B102) |
| 2 | Navigeren tussen ARNET-schermen, met controle | Klaar | idem |
| 3 | Officiële websites openen, inlogpagina herkennen | Klaar | idem + kern `aria_acties` |
| 4 | Systeemmappen openen (eerlijk "doorgegeven") | Klaar | idem |
| 5 | Weergave wisselen (donker/licht), met controle | Klaar | idem |
| 6 | Meta-campagnes lezen via de koppeling | Klaar (tegen nagebootste server) | idem; echt account: zie 11 |
| 7 | Rechten, noodstop en actielogboek | Klaar | idem + kern |
| 8 | Geïnstalleerde programma's starten en bestanden erin openen, met toestemming + controle (fase A) | **Geïmplementeerd, deels geverifieerd** | B123/B124: echte start, "draaide al" en bestand als argument op Linux in `desktop_apps` tests; nieuwste bestand zoeken en vragen bij twijfel in Vitest; Windows/macOS en de verpakte app nog niet |
| 9 | Spraak → opdracht → uitvoering → controle (fase B) | **Geïmplementeerd, niet geverifieerd** | B127: "Hey ARIA", eerst aankondigen, dan gecontroleerd resultaat voorlezen, onderbreekbaar; Vitest met nagebootste microfoon en wekwoord-/knipregels. Echte microfoon-acceptatie (gesproken opdracht die echt wordt uitgevoerd) ontbreekt |
| 10 | Meerstaps-uitvoering met annuleren, herstel en hervatten (fase C) | **Klaar** | B125: Stop, één nieuwe poging bij tijdelijke fout, Verder, vervolgzinnen, live voortgang; Vitest (`ariaActies.test.tsx`, fase C). Beperking: hervatten na herstart van de app niet |
| 11 | Echt Meta-account (OAuth, accountkeuze, lezen) (fase E) | Geblokkeerd | vraagt het echte account van de founder |

Extra (buiten de 11): fase F, opdrachten aan agents en dagoverzicht (B126), getest in Vitest en de kern.

**Score: 8/11** (criterium 8 telt pas na native acceptatie op Windows en macOS).
