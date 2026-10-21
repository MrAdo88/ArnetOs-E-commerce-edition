# Fase 3 — agents, goedkeuringen en limieten testen

Start ARNET OS (zie [`FASE-1-TESTEN.md`](FASE-1-TESTEN.md)). Het Command Center opent vanzelf.

> **Demo-modus:** de agents maken voorbeeldtaken en vragen om goedkeuring, maar voeren
> **niets echt uit** — er gaat geen geld weg, er worden geen facturen verstuurd en geen
> prijzen gewijzigd. In het logboek staat dan "er is niets echt veranderd". In de demo deelt
> de CEO-agent ongeveer elke 2 minuten een nieuwe taak uit.

## Checklist

### Agent-runtime
- [ ] **Dashboard → Agent-runtime** staat op **Actief** (groen) binnen een minuut na inloggen
- [ ] **Briefing van de CEO-agent** verschijnt op het dashboard (zonder AI: "vaste tekst")

### Taken en goedkeuringen
- [ ] **Taken** vult zich langzaam met voorbeeldtaken (label "Demo")
- [ ] Bij **Goedkeuringen** verschijnt een oranje teller in het menu
- [ ] Keur **Meta Ads-dagbudget verhogen (€30)** goed → komt bij "Eerder afgehandeld";
      even later staat er "Uitgevoerd (demo)"
- [ ] Wijs **12 facturen versturen** af → status "Afgewezen"; de taak staat op "Afgewezen"
- [ ] **Harde limiet:** Marketing mag max. €100 per dag. Keur ook **Google Ads (€80)** goed →
      dit wordt **geblokkeerd** (€30 + €80 > €100), met uitleg in rood

### Limieten instellen
- [ ] **Agents → Marketing → Limieten**: zet "Automatisch goedkeuren tot" op `50,00` → opslaan
- [ ] Een nieuwe Marketing-uitgave onder €50 wordt nu **automatisch goedgekeurd** (Goedkeuringen →
      "Automatisch goedgekeurd")
- [ ] Een automatische limiet hoger dan de harde limiet wordt geweigerd
- [ ] **Agents → Harde limieten per platform**: zet Meta Ads op `20,00` → een Meta-uitgave van €30
      wordt geblokkeerd, ongeacht de agent

### CEO-agent
- [ ] Na een tijdje (4 afgeronde taken) krijgt **Dropshipping** een oranje rand en een waarschuwing
      "onderpresteert", met een voorstel

### Noodstop
- [ ] **Noodstop** → Agent-runtime wordt **Gepauzeerd**; er komen geen nieuwe taken of acties bij
- [ ] Wat je tijdens de noodstop goedkeurt, wordt pas uitgevoerd na **Agents hervatten**
- [ ] Actielogboek: "Gepauzeerd door noodstop" en "Hervat na noodstop"

### AI voor de briefing (optioneel)
- [ ] **Instellingen → AI-aanbieder → Claude**, sla je API-sleutel op. De volgende dag schrijft de
      CEO-agent de briefing met Claude (bron: "geschreven met anthropic"). Kosten: per gebruik bij
      Anthropic — met de standaardinstelling één korte tekst per dag.

### Opnieuw beginnen
- [ ] **Instellingen → Demogegevens wissen → Ja, wissen** → Taken en Goedkeuringen zijn leeg

## Voor technici

```sh
systemctl --user status arnet-agentd      # draait de runtime?
journalctl --user -u arnet-agentd -f      # meldingen van de runtime
cat ~/.local/share/arnet-os/runtime.json  # hartslag
```
