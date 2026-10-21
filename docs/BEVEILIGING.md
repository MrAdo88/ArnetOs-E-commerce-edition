# Beveiliging van ARNET OS

Dit is de stand van de veiligheidscontrole uit Fase 7, gedaan op 21 oktober 2026.

## De vijf regels — hoe ze in de code zijn geborgd

| Regel | Hoe | Getest |
|---|---|---|
| **Geld alleen met goedkeuring**, tenzij er per agent een limiet is | Elke uitgave is een goedkeuringsverzoek (`approvals`). Boven de automatische limiet wacht het verzoek op de gebruiker; boven de harde limiet wordt het altijd geweigerd. Acties zonder bedrag (factuur of mail versturen) worden nooit automatisch goedgekeurd. | `approvals`, `facturatie` en `klantenservice` tests |
| **Harde limieten per agent en per platform** | Per dag, in centen, gecontroleerd op het moment van goedkeuren. Voor echt gebruik staan ze op €0, totdat de gebruiker zelf een bedrag instelt. | `approvals`, `agents` tests |
| **Volledig actielogboek** | Elke actie van een agent én van de gebruiker komt in `actielogboek.jsonl`, met tijd, wie, wat en waarom. Er wordt alleen aan toegevoegd. Bij terugzetten van een back-up blijft het huidige logboek staan. | `store`, `backup` tests |
| **Sleutels in de systeem-keyring** | API-sleutels en wachtwoorden staan alleen in de Secret Service (GNOME Keyring). Ze komen niet in bestanden, back-ups, logboek of scherm. Naar Meta en Shopify gaan ze in een header, nooit in een adres. | `secrets`, `marketing` tests |
| **Noodstop** | Vóór elke stap leest de runtime de noodstop opnieuw. Ook het meelezen van mail, OBS en chat stopt meteen. Terugzetten van een back-up kan alleen met de noodstop aan. | `runtime`, `stream`, `backup` tests; met de echte app gecontroleerd |

## Wat agents nooit kunnen

- **Shopify, Meta, mailbox, OBS**: alleen lezen.
  - De code bevat een vaste lijst toegestane verzoeken: Shopify GraphQL zonder mutaties, Meta alleen GET, IMAP alleen EXAMINE en BODY.PEEK, OBS alleen `Get…`.
- **Twitch-chat**: anoniem meelezen. `PRIVMSG` (een bericht sturen) staat niet in de lijst toegestane opdrachten.
- **Buitenaf**: geen enkele agent kan zelf iets plaatsen, bestellen of betalen.

## Command Center

- **Content-Security-Policy**: alleen eigen bestanden. Geen scripts, plug-ins of formulieren van buitenaf (`object-src 'none'`, `base-uri 'none'`, `form-action 'none'`).
- **Externe links**: de productpagina van een leverancier opent in de standaardbrowser, nooit in het Command Center. Alleen `http(s)`.
- **Programma's aanroepen**: FFmpeg, whisper.cpp en xdg-open worden altijd met losse argumenten gestart, nooit via een shell. Productnamen gaan via bestanden in het FFmpeg-filter.
- **Bestanden openen vanuit de app**: alleen binnen de ARNET-videomap. Symlinks en `..` worden eerst opgelost.

## Netwerk en versleuteling

- **TLS**: overal rustls 0.23.46 met de Mozilla-certificatenlijst (webpki-roots).
  - Sinds Fase 7 maakt ARNET ook de mailboxverbinding (IMAP) zelf met deze versie. Daarmee is de verouderde rustls 0.22 eruit.
  - Een onversleutelde verbinding mag alleen met een testserver op de eigen pc.
- **Back-up**: Argon2id (wachtwoord → sleutel) + XChaCha20-Poly1305. Een fout wachtwoord of een veranderd bestand wordt geweigerd.
- **Downloads** (taalmodel voor ondertitels): pas in gebruik na controle van grootte en SHA-256.

## Afhankelijkheden

Bij elke wijziging draait `cargo audit` (Rust) en `npm audit` (interface). Een nieuwe melding laat de
controle falen.

**Opgelost in Fase 7:** de rustls-meldingen RUSTSEC-2026-0346 en -0349, en de rustls-webpki-meldingen
RUSTSEC-2026-0049, -0098, -0099, -0104 en -0382. Die zaten allemaal in de oude TLS-versie van de
IMAP-bibliotheek.

**Bewust geaccepteerd** (staat in [`.cargo/audit.toml`](../.cargo/audit.toml), met de reden):

| Melding | Onderdeel | Waarom geen risico |
|---|---|---|
| RUSTSEC-2026-0187 | lopdf (via printpdf) | Gaat over het *lezen* van kwaadaardige PDF's. ARNET schrijft alleen PDF's. |
| RUSTSEC-2024-0429 | glib (via Tauri) | Fout in een functie die ARNET niet gebruikt. Verdwijnt met een nieuwere Tauri. |
| RUSTSEC-2026-0192, -0370, -0371, -0372, RUSTSEC-2024-0370 | ttf-parser, zvariant, zbus_names, proc-macro-error | Alleen "niet meer onderhouden"; geen bekend lek. |

`npm audit`: 0 meldingen.

## Nog te doen / aandachtspunten

- **Updates voor geïnstalleerde systemen** gaan via een eigen, ondertekend updatekanaal (B29).
  - APT controleert de handtekening en de controlesommen. Een fout ondertekend kanaal of een veranderd
    pakketoverzicht wordt geweigerd; dat is getest.
  - Uit dit kanaal accepteert ARNET OS alleen `arnet-command-center`. Een nagemaakt pakket met dezelfde
    naam als systeemsoftware (getest met "bash 99.0") wordt nooit geïnstalleerd.
  - Zolang de eigenaar de sleutels nog niet heeft ingesteld (docs/UPDATES-INSTELLEN.md), krijg je een
    nieuwe versie via een nieuwe ISO.
- **CallMeBot**: de tekst van een WhatsApp-melding gaat via de server van CallMeBot. Daarin kunnen
  bedragen, productnamen en namen van klanten staan (bijv. "Klantvraag van Jan"). Daarom staat
  WhatsApp uit tot je het zelf instelt; bureaubladmeldingen blijven op de pc.
- **AI van OpenAI of Claude**: teksten die naar de AI gaan (bijv. een klantvraag) verlaten de pc.
  Met Ollama blijft alles lokaal.
