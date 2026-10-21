# Fase 6 — de Facturatie-agent testen

De Facturatie-agent maakt facturen als **PDF**, verstuurt ze via **je eigen e-mailadres** en
vraagt of hij een **betalingsherinnering** mag sturen als een klant te laat is.

> **Veiligheid:** een factuur versturen is een actie met geld. Elke factuur en elke herinnering
> **wacht op jouw goedkeuring** (Goedkeuringen). Pas daarna verstuurt de agent hem — en nooit
> tijdens de noodstop.

![Factuur goedkeuren](img/fase6-factuur-goedkeuren.png)

![De verstuurde factuur als PDF](img/fase6-factuur-pdf.png)

## Eenmalig instellen (Instellingen → Facturen: bedrijfsgegevens en e-mail)

| Veld | Waarom |
|---|---|
| Bedrijfsnaam, adres, KvK-nummer, btw-nummer | Verplicht op een Nederlandse factuur |
| IBAN | Waar de klant naar betaalt (wordt gecontroleerd) |
| E-mailadres (afzender) | Facturen komen van dit adres; antwoorden van klanten komen hier binnen |
| Betaaltermijn | Standaard 14 dagen |
| E-mailserver, poort, gebruikersnaam, wachtwoord | Om te kunnen versturen. Het wachtwoord gaat de systeem-keyring in |

**Gmail:** server `smtp.gmail.com`, poort `587`, je Gmail-adres als gebruikersnaam en een
**app-wachtwoord** (Google-account → Beveiliging → Verificatie in twee stappen → App-wachtwoorden).
**Outlook/Hotmail:** `smtp-mail.outlook.com`, poort `587`.

Klik daarna op **Test-e-mail naar mezelf sturen**: je krijgt een testbericht op je eigen adres.

## Checklist

- [ ] **Facturen** toont eerst wat er nog ontbreekt; na invullen verdwijnt die melding
- [ ] Nieuwe factuur: klant + e-mail, regel "Webshop-advies" 2 × 75,00 (21%) en "Kookboek"
      1 × 20,00 (9%) → **Totaal € 203,30** → **Concept opslaan**
- [ ] **PDF** → het voorbeeld staat in `Documenten/ARNET/facturen` met "CONCEPT" als nummer
- [ ] **Versturen** → status "Wacht op goedkeuring"; er is **nog niets verstuurd**
- [ ] **Goedkeuringen → Goedkeuren** → binnen een paar seconden: status **Verstuurd**, nummer
      `2026-0001`, en de klant (test met je eigen tweede adres!) krijgt de e-mail met PDF
- [ ] **Boekhouding** toont de factuur als "Omzet facturen" (21% en 9% apart)
- [ ] Een tweede factuur krijgt `2026-0002`; een afgewezen of mislukte factuur krijgt **geen** nummer
- [ ] **Betaald** markeert de factuur als betaald
- [ ] Een te late factuur: de dag na de vervaldatum vraagt de agent om een herinnering te mogen
      sturen (Goedkeuringen); maximaal twee, met een week ertussen
- [ ] **Noodstop** aan → ook een goedgekeurde factuur wordt pas verstuurd na **Agents hervatten**
- [ ] **Actielogboek**: "Conceptfactuur gemaakt", "Goedkeuring gevraagd", "Factuur verstuurd"

## Nog niet in deze versie

- Btw verlegd voor zakelijke klanten in andere EU-landen
- Creditnota's (een verstuurde factuur kan niet worden verwijderd)
- Automatisch zien dat er betaald is (bankkoppeling) — markeer betalingen zelf als betaald
