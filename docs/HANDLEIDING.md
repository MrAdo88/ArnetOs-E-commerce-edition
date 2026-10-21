# ARNET OS — handleiding

ARNET OS is een besturingssysteem voor online ondernemers. Het is gebaseerd op Debian 13 met het
KDE-bureaublad. Het **Command Center** is je dashboard: daar werken AI-agents voor je
webshop, boekhouding, klantenservice, marketing, video en livestreams.

**Het belangrijkste vooraf**
- De agents geven **nooit zelf geld uit**. Elke actie met geld wacht op jouw goedkeuring.
- Met de **Noodstop** (rechtsboven) zet je alle agents in één klik stil.
- Alles wat een agent doet, staat in het **Actielogboek**: wat, wanneer en waarom.
- Je wachtwoorden en API-sleutels staan versleuteld in de systeem-keyring, nooit in een bestand.

---

## 1. Installeren

### Wat je nodig hebt
- Een pc of laptop (64-bit) met minimaal **8 GB geheugen** en **64 GB opslag**.
- Een USB-stick van minimaal **8 GB**. Alles op de stick wordt gewist.
- Het ISO-bestand van ARNET OS. Op GitHub vind je het onder **Releases**, in twee delen. Hoe je
  de delen samenvoegt, staat in [`FASE-1-TESTEN.md`](FASE-1-TESTEN.md) (stap 0 en 1).

### USB-stick maken
- **Windows**: [Rufus](https://rufus.ie) (gratis). Kies de ISO en je USB-stick, en bevestig
  **DD-modus** als Rufus erom vraagt.
- **macOS of Windows**: [balenaEtcher](https://etcher.balena.io) (gratis).

### Opstarten en installeren
1. Zet de USB-stick in de pc en start op vanaf USB. Meestal druk je daarvoor tijdens het opstarten
   op **F12**, **F11**, **Esc** of **F8**. Op een Mac houd je **Option** ingedrukt.
2. Kies **ARNET OS starten**. Je komt in de *live-modus*: ARNET OS draait dan vanaf de stick en er
   verandert niets op de pc. Zo kun je eerst kijken of wifi, geluid en scherm werken.
3. Dubbelklik op het bureaublad op **ARNET OS installeren** en volg de stappen:
   - taal en tijdzone;
   - toetsenbord (in Nederland meestal **VS internationaal**);
   - schijf: **Schijf wissen** gebruikt de hele schijf. *Let op: alles op die schijf gaat weg.*
     Wil je naast Windows installeren? Kies dan **Naast elkaar installeren**;
   - je naam, gebruikersnaam en wachtwoord. **Onthoud dit wachtwoord**: het ontgrendelt ook je
     keyring met alle sleutels.
4. Na de installatie: **Herstarten** en de USB-stick eruit halen.

---

## 2. De eerste keer

Na het inloggen opent het **Command Center** vanzelf. De agent-runtime start op de achtergrond
mee.

Werk de instellingen in deze volgorde af (**Instellingen**):

| Stap | Waar | Waarvoor |
|---|---|---|
| 1 | **Algemeen → Demo-modus** | Staat aan zolang je rondkijkt. Zet hem uit als je echt begint. |
| 2 | **AI** | Kies je AI. *Gratis*: Ollama (zie hieronder). *Betaald*: OpenAI of Claude, met je eigen API-sleutel. Zonder AI werkt alles ook, maar dan met vaste teksten. |
| 3 | **Shopify** | Koppel je winkel (alleen lezen). Uitleg: [`FASE-4-TESTEN.md`](FASE-4-TESTEN.md). |
| 4 | **Meldingen** | Bureaubladmeldingen staan standaard aan. WhatsApp kan gratis via CallMeBot. Uitleg: [`FASE-5-TESTEN.md`](FASE-5-TESTEN.md). |
| 5 | **Facturen** | Je bedrijfsgegevens en e-mailserver. Daarmee kun je facturen en antwoorden aan klanten versturen. |
| 6 | **Klantenservice** | Je inbox laten meelezen. |
| 7 | **Marketing**, **Dropshipping**, **Livestream** | Alleen als je die gebruikt. |
| 8 | **Agents** (pagina) | Per agent een automatische limiet en een harde limiet. Standaard is alles **€0**: elke uitgave wacht dan op jou. |

### Gratis AI op je eigen pc: Ollama
Ollama draait AI-modellen op je eigen computer. Het is gratis en je gegevens gaan niet naar
internet. Open **Konsole** (de terminal) en typ:

```
curl -fsSL https://ollama.com/install.sh | sh
ollama pull qwen2.5:3b
```

Kies daarna bij **Instellingen → AI** voor **Ollama** en klik op **Verbinding testen**. Het model
`qwen2.5:3b` (ongeveer 2 GB) werkt op de meeste pc's. Heb je 16 GB geheugen of meer? Dan kan ook
`qwen2.5:7b` (beter Nederlands, wel trager).

---

## 3. De agents

| Agent | Wat hij doet | Wat hij **niet** doet | Uitleg |
|---|---|---|---|
| **CEO** | Verdeelt taken, bewaakt prestaties, maakt elke dag een briefing. | — | [`FASE-3-TESTEN.md`](FASE-3-TESTEN.md) |
| **Executive Assistant** | Stuurt meldingen via het bureaublad en WhatsApp, gebundeld en met stille uren. | — | [`FASE-5-TESTEN.md`](FASE-5-TESTEN.md) |
| **Shopify** | Leest producten, voorraad en bestellingen. | Verandert niets in je winkel. | [`FASE-4-TESTEN.md`](FASE-4-TESTEN.md) |
| **Finance** | Omzet, winst per product, prognose. | Betaalt niets. | [`FASE-6-FINANCE.md`](FASE-6-FINANCE.md) |
| **Boekhouding** | Kasboek, btw-overzicht per kwartaal, export voor je boekhouder. | Doet geen aangifte. | [`FASE-6-BOEKHOUDING.md`](FASE-6-BOEKHOUDING.md) |
| **Facturatie** | Facturen als PDF, herinneringen. | Verstuurt pas na jouw goedkeuring. | [`FASE-6-FACTURATIE.md`](FASE-6-FACTURATIE.md) |
| **Klantenservice** | Leest je inbox, schrijft conceptantwoorden. | Verstuurt pas na jouw goedkeuring en belooft nooit geld. | [`FASE-6-KLANTENSERVICE.md`](FASE-6-KLANTENSERVICE.md) |
| **Marketing** | Leest Meta-advertenties, geeft advies, doet een SEO-controle, maakt concepten. | Kan geen geld uitgeven en past niets aan. | [`FASE-6-MARKETING.md`](FASE-6-MARKETING.md) |
| **Dropshipping** | Openstaande bestellingen, inkooplijst, marge- en levertijdcontrole. | Bestelt niets. | [`FASE-6-DROPSHIPPING.md`](FASE-6-DROPSHIPPING.md) |
| **Video** | Productvideo's, stiltes wegknippen, shorts, ondertitels. | Plaatst niets. | [`FASE-6-VIDEO.md`](FASE-6-VIDEO.md) |
| **Stream-assistent** | Planning, meekijken met OBS, clips, chat meelezen. | Start of stopt niets in OBS en schrijft niets in de chat. | [`FASE-6-LIVESTREAM.md`](FASE-6-LIVESTREAM.md) |

---

## 4. Veiligheid

- **Goedkeuringen**: alles met geld komt eerst bij **Goedkeuringen** te staan. Je kunt per
  agent een kleine automatische limiet instellen. Daarboven vraagt de agent het altijd, en boven
  de **harde limiet** wordt een uitgave altijd geweigerd, ook als jij hem goedkeurt.
- **Noodstop**: rechtsboven. Alle agents stoppen direct, ook het meelezen van mail, OBS en chat.
  Klik nogmaals om te hervatten.
- **Actielogboek**: elke actie, met tijd, agent en reden. Het logboek wordt nooit gewist.
- **Sleutels**: API-sleutels en wachtwoorden staan in de systeem-keyring. Die wordt ontgrendeld met
  je inlogwachtwoord. Je ziet ze nooit meer terug in het scherm, alleen "opgeslagen".
- **Updates**: via **Discover** (de softwarewinkel) of de melding rechtsonder. Daar komen zowel
  Debian-updates als nieuwe ARNET-versies binnen. ARNET-updates zijn ondertekend; een update zonder de
  juiste handtekening wordt geweigerd. Installeer beveiligingsupdates altijd.

---

## 5. Back-up

**Instellingen → Back-up** maakt één versleuteld bestand met je database, instellingen en
actielogboek.
- Kies een wachtwoord van minstens 10 tekens en **schrijf het op**. Zonder dat wachtwoord kan
  niemand de back-up openen, ook jij niet.
- Bewaar de back-up op een USB-stick of externe schijf, niet alleen op dezelfde pc.
- API-sleutels gaan er bewust niet in. Na het terugzetten vul je die opnieuw in.

**Terugzetten** (bijvoorbeeld op een nieuwe pc):
1. Zet de **Noodstop** aan.
2. **Instellingen → Back-up**: vul het wachtwoord in → **Terugzetten…** → kies het bestand.
3. Vul je API-sleutels opnieuw in en zet de noodstop weer uit.

Je video's staan los in `Video's/ARNET`. Kopieer die map zelf als je ze wilt bewaren.

---

## 6. Problemen oplossen

| Probleem | Oplossing |
|---|---|
| "Agent-runtime draait niet" op het dashboard | Uitloggen en opnieuw inloggen. Helpt dat niet: open Konsole en typ `systemctl --user restart arnet-agentd`. |
| Om een **keyring-wachtwoord** gevraagd | Vul je inlogwachtwoord in. Dit gebeurt als je het inlogwachtwoord ooit hebt veranderd. |
| "Ollama is niet bereikbaar" | Ollama is niet geïnstalleerd of draait niet: zie hoofdstuk 2. Zonder AI werkt alles met vaste teksten. |
| Shopify: "toegang geweigerd" | Controleer bij Shopify de rechten van je app (alleen lezen: producten en bestellingen). |
| Geen meldingen | **Instellingen → Meldingen → Testbericht sturen**. Controleer de stille uren. |
| Ondertitels: "taalmodel ontbreekt" | **Video → Ondertitels → Downloaden** (eenmalig). |
| Livestream: "OBS is niet bereikbaar" | Start OBS en zet **Extra → WebSocket-serverinstellingen → server aan**. |
| Iets anders | Kijk eerst in het **Actielogboek**: daar staat meestal waarom iets mislukte. Meld het daarna op GitHub (**Issues**), met een schermafbeelding. |

---

## 7. Gratis software in ARNET OS

Firefox, LibreOffice (tekstverwerker, spreadsheet, presentaties), GIMP, Inkscape en Krita
(afbeeldingen), Kdenlive en Shotcut (video), OBS Studio (opnemen en streamen), FFmpeg en
whisper.cpp (video en ondertitels). Meer software installeer je via **Discover**.
