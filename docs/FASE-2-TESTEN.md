# Fase 2 — het ARNET Command Center testen

Start ARNET OS in VirtualBox zoals beschreven in [`FASE-1-TESTEN.md`](FASE-1-TESTEN.md).
Het Command Center opent vanzelf na het inloggen. Sluit je het, dan start je het opnieuw
via het eerste icoon in de taakbalk of via het startmenu → **ARNET Command Center**.

> Wat is echt en wat is demo? De **systeemstatus**, **instellingen**, **API-sleutels**,
> **noodstop** en het **actielogboek** werken echt. Omzetcijfers, agents en goedkeuringen
> zijn voorbeelden (oranje label "Demo"/"Voorbeeld") — die worden echt vanaf Fase 3 en 4.

## Checklist

### Opstarten
- [ ] Na het inloggen opent het Command Center vanzelf, over het hele scherm
- [ ] Het KDE-welkomstvenster verschijnt **niet** meer
- [ ] Het ARNET Command Center-icoon staat vooraan in de taakbalk

### Dashboard
- [ ] "Systeemstatus" toont vier kaarten: AI-aanbieder, Database, Agent-runtime, Noodstop
- [ ] AI-aanbieder zegt dat Ollama niet bereikbaar is (klopt: Ollama komt in Fase 3)
- [ ] "Bedrijf vandaag" toont voorbeeldcijfers met het label **Voorbeeldcijfers**

### Noodstop
- [ ] Klik rechtsboven op **Noodstop** → er verschijnt een bevestigingsvenster
- [ ] Vul een reden in en klik **Noodstop activeren** → rode balk "Noodstop actief" met je reden
- [ ] Klik **Agents hervatten** → de rode balk verdwijnt
- [ ] **Actielogboek** toont beide acties met tijd en reden

### API-sleutel (veilig opslaan)
- [ ] **Instellingen** → kies **Claude (Anthropic)** of **OpenAI**
- [ ] Plak een sleutel (een nepsleutel zoals `sk-test-123` is prima) → **Opslaan**
- [ ] *Alleen in de live-modus of bij automatisch inloggen:* er verschijnt eenmalig een venster
      "Choose password for new keyring" voor de keyring **ARNET OS**. Kies een wachtwoord en klik
      **Doorgaan**. (Na installatie met een gewone login gebeurt dit automatisch met je
      inlogwachtwoord.) Klik je **Annuleren**, dan meldt het Command Center netjes dat het
      aanmaken is geannuleerd.
- [ ] Het label wordt **Opgeslagen** en het invoerveld is weer leeg — de sleutel wordt nooit teruggetoond
- [ ] **Actielogboek** toont "Sleutel opgeslagen in keyring" — zonder de sleutel zelf
- [ ] Klik op het prullenbakje → label wordt weer **Niet ingesteld**

### Supabase (zodra je het nieuwe project hebt)
- [ ] **Instellingen → Database**: vul je project-adres in (`https://….supabase.co`)
- [ ] Plak de **anon**-sleutel (Supabase → Project Settings → API) → **Opslaan**
- [ ] **Verbinding testen** → "Verbonden met Supabase"
- [ ] Een adres met `http://` in plaats van `https://` wordt geweigerd

### Na installatie op schijf (belangrijk)
- [ ] Log in met je wachtwoord; sla een API-sleutel op → er verschijnt **geen** extra
      wachtwoordvenster (de keyring is automatisch ontgrendeld)
- [ ] Herstart; de sleutel staat nog steeds op **Opgeslagen**

## Tip: het scherm vergrendelt na 5 minuten
In de live-modus is het wachtwoord **`live`**.
