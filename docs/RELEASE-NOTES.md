# ARNET OS 1.0 — E-commerce Edition

De eerste volledige versie van ARNET OS. Het is een besturingssysteem voor online ondernemers op basis
van Debian 13 en KDE Plasma, met het **ARNET Command Center** en AI-agents die voor je werken.
De agents geven nooit zelf geld uit.

**Begin hier:** [docs/HANDLEIDING.md](https://github.com/MrAdo88/ArnetOs-E-commerce-edition/blob/main/docs/HANDLEIDING.md)

## Wat zit erin

**Command Center**
- Dashboard en takenlijst.
- Goedkeuringen, met limieten per agent en per platform.
- Actielogboek.
- Noodstop.
- Meldingen via het bureaublad en WhatsApp (CallMeBot).
- Versleutelde back-up.
- **OBS met één klik koppelen**: ARNET zet de WebSocket van OBS aan, met een sterk wachtwoord dat
  direct in de keyring komt.

**Agents**

| Agent | Wat hij doet |
|---|---|
| CEO | Bewaakt taken en maakt een dagelijkse briefing. |
| Executive Assistant | Stuurt meldingen, gebundeld en met stille uren. |
| Shopify | Leest producten, voorraad en bestellingen. |
| Finance | Omzet, winst per product en een prognose. |
| Boekhouding | Kasboek, btw per kwartaal (NL/EU) en export. |
| Facturatie | PDF-facturen en herinneringen. Verstuurt pas na jouw goedkeuring. |
| Klantenservice | Conceptantwoorden. Verstuurt pas na jouw goedkeuring. |
| Marketing | Meta-advertenties lezen, advies, SEO-controle en concepten. |
| Dropshipping | Openstaande bestellingen, inkooplijst, marge- en levertijdcontrole. |
| Video | Productvideo's, stiltes wegknippen, shorts en Nederlandse ondertitels (whisper.cpp, op je eigen pc). |
| Stream-assistent | Planning, meekijken met OBS, clips van gemarkeerde momenten en Twitch-chat meelezen. |

**Software:** Firefox, LibreOffice, GIMP, Inkscape, Krita, Kdenlive, Shotcut, OBS Studio, VLC en
FFmpeg. Meer installeer je via Discover.

**Installatie**
- De installer is Nederlandstalig en begint in Nederland: tijdzone Amsterdam, Nederlandse notatie en
  een US-toetsenbord (zoals op vrijwel alle Nederlandse laptops).
- De installatie duurt meestal minder dan 5 minuten op een snelle pc.
- In de live-sessie gaat het scherm niet op slot. Op de geïnstalleerde pc wel, dat is veiliger.
- In het startmenu staan als favorieten: Command Center, Firefox, Dolphin, Ontdekken en
  Systeeminstellingen. Firefox is de standaardbrowser.

**Automatische updates**
- Nieuwe versies van het Command Center komen via **Discover**. Ze zijn ondertekend met de
  ARNET-sleutel (vingerafdruk `2A31 174F 9FF6 DD75 F17C EA3B 95AD 69FC 41C3 0C8B`).
- Uit het updatekanaal accepteert ARNET OS alleen het ARNET-pakket, nooit andere software.

**Edities**
- Dit is de **E-commerce Edition**. Er is ook een **Creators Edition** voor streamers en makers. Die
  heeft geen webwinkelpagina's, maar wel een dashboard met je streams en video's, en extra
  programma's: Audacity, EasyEffects en HandBrake.
- Zie [docs/EDITIES.md](https://github.com/MrAdo88/ArnetOs-E-commerce-edition/blob/main/docs/EDITIES.md).

**Getest**
- De volledige installatie is automatisch getest op een virtuele pc: installeren, opstarten vanaf de
  schijf, inloggen, en controleren dat het Command Center, de agent-runtime, de keyring en de
  schermvergrendeling werken.
- Op echte hardware is de installatie nog niet door ons getest. Laat het weten als iets niet werkt.

## Veiligheid
- Elke actie met geld wacht op jouw goedkeuring, tenzij je per agent een limiet instelt.
  Boven de harde limiet wordt een uitgave altijd geweigerd.
- Sleutels staan in de systeem-keyring. Alles staat in het actielogboek.
- De noodstop stopt alle agents direct.
- Zie [docs/BEVEILIGING.md](https://github.com/MrAdo88/ArnetOs-E-commerce-edition/blob/main/docs/BEVEILIGING.md).

## Bekende beperkingen
- **Ollama** (gratis AI op je eigen pc) zit er niet standaard in. Installeren kan met twee
  commando's (zie de handleiding). Zonder AI werkt alles met vaste teksten.
- **Stap 2 van de agents** volgt later, telkens alleen met jouw goedkeuring en harde limieten:
  - Marketing past budgetten aan;
  - Dropshipping bestelt bij een leverancier;
  - Video plaatst op sociale media;
  - de Stream-assistent modereert de chat.
- **Updates via Discover** gelden voor het ARNET-pakket. Debian-updates (beveiliging) komen zoals
  altijd via Discover van Debian zelf.
