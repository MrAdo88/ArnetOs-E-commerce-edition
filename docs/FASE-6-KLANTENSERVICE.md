# Fase 6 — de Klantenservice-agent testen

De Klantenservice-agent leest de e-mails in je inbox, herkent klantvragen en schrijft voor elke
vraag een **conceptantwoord**. Jij controleert het, past het eventueel aan en keurt het goed.

> **Veiligheid**
> - De agent **leest alleen**: in je mailbox wordt niets als gelezen gemarkeerd, verplaatst of
>   verwijderd.
> - Een antwoord gaat **pas weg na jouw goedkeuring** (Goedkeuringen), en nooit tijdens de noodstop.
> - Wat een klant schrijft is voor de agent alleen informatie: hij voert er nooit iets mee uit.
>   Concepten beloven nooit geld, korting of terugbetaling.

![Klantvraag met conceptantwoord](img/fase6-klantenservice.png)

## Instellen (Instellingen)

1. **Facturen: bedrijfsgegevens en e-mail** — vul je e-mailadres, de uitgaande server (SMTP),
   gebruikersnaam en wachtwoord in (zie [`FASE-6-FACTURATIE.md`](FASE-6-FACTURATIE.md)).
2. **Klantenservice (inkomende e-mail)**:
   - zet **Klantmails lezen** aan;
   - server inkomende e-mail: Gmail `imap.gmail.com`, Outlook `outlook.office365.com`, poort `993`.
3. Optioneel: **Conceptantwoorden met AI**. Gratis met Ollama; met OpenAI of Claude kost elk
   concept een klein bedrag bij die aanbieder. Uit = een vaste, nette tekst per soort vraag.

Gmail: IMAP staat standaard aan; gebruik hetzelfde app-wachtwoord als voor het versturen.

## Wat de agent doet

| Soort | Herkend aan | Concept |
|---|---|---|
| Bestelstatus | "waar is", "bestelling", "levering", een bestelnummer zoals #1001 | Met de gegevens van die bestelling uit je winkel, of de vraag om het bestelnummer |
| Retour | "retour", "ruilen", "terugsturen" | Je bekijkt het retourverzoek en stuurt instructies |
| Klacht | "kapot", "beschadigd", "klacht" | Excuses en de vraag om een foto |
| Vraag | al het andere | Je komt er zo snel mogelijk op terug |

Nieuwsbrieven, automatische berichten (noreply) en je eigen mail worden overgeslagen. De eerste
keer kijkt de agent 14 dagen terug, daarna elke 5 minuten naar nieuwe berichten.

## Checklist

- [ ] Stuur vanaf een ander adres een mail naar je eigen adres: "Waar is mijn bestelling #1001?"
- [ ] **Klantenservice → Nu ophalen** → de vraag staat erin als "Bestelstatus" met "Concept klaar"
- [ ] **Openen** → je ziet de mail en het conceptantwoord; pas het aan
- [ ] **Versturen** → status "Wacht op goedkeuring"; het antwoord kun je nu niet meer wijzigen
- [ ] **Goedkeuringen** → je ziet de tekst van het antwoord → **Goedkeuren** → het andere adres
      krijgt het antwoord als "Re: …" in hetzelfde gesprek
- [ ] In je mailbox is de klantmail **nog steeds ongelezen** (de agent heeft niets veranderd)
- [ ] **Afwijzen** bij Goedkeuringen → het concept komt terug om aan te passen
- [ ] **Negeren** → de vraag krijgt status "Genegeerd"
- [ ] **Meldingen**: "Klantvraag van … — conceptantwoord staat klaar" (uit te zetten bij
      Instellingen → Meldingen → Nieuwe klantvraag)
- [ ] **Agents → Klantenservice** toont **Actief · antwoordt alleen na goedkeuring**

## Nog niet in deze versie

- Chat (bijv. Shopify Inbox): daar is geen open koppeling voor
- Bijlagen van klanten (foto's) worden niet getoond — open die in je eigen mailprogramma
