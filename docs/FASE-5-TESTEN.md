# Fase 5 — meldingen van de Executive Assistant testen

De Executive Assistant laat je weten wanneer er iets gebeurt dat jouw aandacht nodig heeft.
Hij stuurt **alleen berichten**: zelf kan hij niets goedkeuren, uitgeven of wijzigen. Bij de
**noodstop** stuurt hij ook niets meer.

| Melding | Wanneer |
|---|---|
| Goedkeuring nodig | Een agent vraagt toestemming (bij demo-taken staat er `[demo]` achter) |
| Budget | Een agent of platform heeft vandaag 80% of meer van de harde limiet gebruikt, of een uitgave is geblokkeerd |
| Omzet | Gisteren minder dan 70% van het gemiddelde van de 5 dagen ervoor (pas vanaf €10 per dag gemiddeld) |
| Voorraad | Producten met 5 of minder op voorraad (één keer per dag) |
| Briefing | De dagelijkse briefing van de CEO-agent |

Meldingen worden **gebundeld**: hooguit één bericht per 10 minuten en maximaal 20 per dag.
Tijdens de **stille uren** (standaard 22:00–08:00) wacht de assistent tot de ochtend. Is een
goedkeuring al beslist voordat het bericht weg ging, dan wordt hij niet meer gemeld.

![Instellingen → Meldingen](img/fase5-instellingen.png)

## Stap 1 — bureaubladmeldingen (werkt meteen)

Deze staan standaard aan. In de demo-modus zie je binnen een paar minuten rechtsonder een
melding van ARNET OS (bijvoorbeeld de briefing of "Goedkeuring nodig").

- [ ] **Instellingen → Meldingen → Testbericht sturen** → er verschijnt een pop-up
      "Testbericht: meldingen van de Executive Assistant werken." en onder de knop staat
      "bureaublad: gelukt"

## Stap 2 — WhatsApp via CallMeBot (gratis, eenmalig ± 5 minuten)

CallMeBot is een gratis dienst voor persoonlijk gebruik: hij stuurt berichten **alleen naar je
eigen nummer**. De tekst van de melding gaat via hun server. Er komen geen kosten bij.

1. Open <https://www.callmebot.com/blog/free-api-whatsapp-messages/> op je telefoon en sla het
   WhatsApp-nummer van de bot op in je contacten. Staat er "the bot is currently full", probeer
   het dan over een paar dagen opnieuw.
2. Stuur de bot via WhatsApp precies: `I allow callmebot to send me messages`
3. Binnen een paar minuten krijg je een **API-sleutel** (een getal) terug.
4. **Command Center → Instellingen → Meldingen (Executive Assistant)**:
   - **Je WhatsApp-nummer:** met landcode, bijvoorbeeld `+31612345678`
   - **CallMeBot API-sleutel:** plakken → **Opslaan** (gaat de systeem-keyring in)
5. **Testbericht sturen** → je krijgt een WhatsApp van CallMeBot met "Testbericht".

Deel de API-sleutel niet in een chat; vul hem alleen in het Command Center in.

## Checklist

- [ ] **Agents → Executive Assistant** toont **Actief · WhatsApp + bureaublad**
- [ ] Demo-modus aan: binnen ±10 minuten een WhatsApp met "Goedkeuring nodig — Marketing: …"
- [ ] Keur die goed in het Command Center → er komt **geen** nieuwe melding voor dezelfde goedkeuring
- [ ] **Meldingen** (menu) toont wat er verstuurd is, met status en kanaal
- [ ] Zet de stille uren op het huidige uur → er komt niets tot het stille uur voorbij is
- [ ] **Noodstop** → er komen geen meldingen meer tot je hervat
- [ ] Zet bij "Waarover wil je een melding?" iets uit → daarover komt niets meer
- [ ] Verkeerde sleutel → **Testbericht sturen** zegt "CallMeBot weigert de sleutel voor +316•••••678"
- [ ] **Actielogboek** toont "Melding verstuurd" (zonder je volledige nummer of sleutel)

![Gebundelde melding in ARNET OS](img/fase5-kde-melding.png)

![Pagina Meldingen](img/fase5-meldingen.png)

## Voor technici

```sh
sqlite3 ~/.local/share/arnet-os/arnet.db 'SELECT id, kind, status, channels, text FROM notifications ORDER BY id DESC LIMIT 10'
notify-send "test" "werkt de meldingsdienst?"
```
