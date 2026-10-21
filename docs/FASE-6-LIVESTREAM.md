# Fase 6 — de Stream-assistent testen (stap 1)

De Stream-assistent helpt je bij livestreams. Hij plant je streams, kijkt mee met OBS, maakt clips
van mooie momenten en leest de chat mee.

> **Veiligheid**
> - De assistent **doet niets namens jou**:
>   - hij start en stopt niets in OBS;
>   - hij schrijft niets in de chat;
>   - hij verwijdert of blokkeert niemand.
> - Naar OBS stuurt ARNET alleen leesverzoeken. Het OBS-wachtwoord staat in de systeem-keyring.
> - De Twitch-chat wordt **anoniem** meegelezen. Je hebt daarvoor geen account of sleutel nodig.
> - De **noodstop** stopt het meelezen van OBS en van de chat meteen.

![Livestream-pagina](img/fase6-livestream.png)

## Instellen

### OBS (zit in ARNET OS)

**Makkelijkst: met één klik**

1. Sluit OBS als het open staat.
2. Ga in ARNET naar **Livestream** en klik op **OBS automatisch koppelen**.
   ARNET zet de WebSocket-server van OBS aan met een sterk willekeurig wachtwoord (24 tekens) en zet
   dat wachtwoord meteen in de keyring. Je ziet het nergens en hoeft niets over te typen. Had OBS al
   een wachtwoord, dan neemt ARNET dat over. Je andere OBS-instellingen blijven zoals ze waren.
3. Open OBS. Bij **Livestream** staat nu "Niet live · neemt niet op".

![OBS koppelen](img/fase8-obs-koppelen.png)

**Of zelf instellen**

1. Open OBS → **Extra** → **WebSocket-serverinstellingen**.
2. Zet **WebSocket-server inschakelen** aan. Laat de poort op **4455** staan en zet
   **Authenticatie inschakelen** aan. Klik op **Verbindingsinfo tonen** en kopieer het wachtwoord.
3. Ga in ARNET naar **Instellingen** → **Livestream**:
   - zet **OBS meelezen** aan;
   - laat het adres op `ws://127.0.0.1:4455` staan (OBS op dezelfde pc);
   - plak het wachtwoord bij **OBS WebSocket-wachtwoord** → **Opslaan**.

Goed om te weten: OBS luistert op je hele netwerk (zo werkt OBS zelf). Daarom staat het wachtwoord
altijd aan; zonder wachtwoord kan niemand verbinden.

Voor clips: zorg dat OBS **ook opneemt** tijdens het streamen (knop **Opname starten**). Je kunt in
   OBS ook instellen dat de opname automatisch start met de stream.

### Twitch-chat

Vul bij **Twitch-kanaal** je kanaalnaam in (bijv. `arnetshop`) en klik op **Instellingen opslaan**.
Binnen een paar seconden staat bij **Livestream** "meelezen actief".

## Wat de assistent doet

| Onderdeel | Wat |
|---|---|
| **Planning** | Plan een stream met titel, platform, datum, tijd en duur. Elke stream krijgt een checklist (licht, microfoon, producten, link naar de winkel, telefoon op stil, opname aan). Je krijgt een herinnering een uur en tien minuten vooraf. **Titel en beschrijving voorstellen** maakt een concepttekst met je best verkochte product. |
| **OBS** | Toont of je live bent en opneemt, en hoeveel beelden er wegvallen. Hapert de stream (5% of meer beelden weg, of een overbelaste verbinding), dan krijg je een melding, hooguit één per uur. |
| **Markeer moment** | Druk tijdens de opname op de knop, eventueel met een omschrijving ("Unboxing"). ARNET onthoudt de plek in de opname. |
| **Clips maken** | Na de stream maakt ARNET van elk gemarkeerd moment een **staande clip**: 30 seconden ervoor tot 15 seconden erna. De opname zoekt ARNET zelf in de opnamemap van OBS. Lukt dat niet, dan kies je het bestand zelf met **Opname zelf kiezen…**. De clips komen in `Video's/ARNET`. |
| **Chat** | De assistent zet vragen uit de chat apart ("Hoeveel kost…?", "Verzenden jullie naar België?"), net als spam en ongepaste berichten. Zo mis je geen vraag. |

## Zelf testen

1. Plan bij **Livestream** een stream over ruim een uur. Vink een paar punten af. Ongeveer een uur
   vooraf krijg je een melding.
2. Start OBS met de WebSocket-server aan. Klik bij **Livestream** op **Nu controleren**. Je ziet
   "Niet live · neemt niet op".
3. Klik in OBS op **Opname starten**. Even later wordt **Markeer moment** blauw. Markeer twee momenten,
   met een minuut ertussen.
4. Stop de opname in OBS en klik bij **Livestream** op **2 clip(s) maken**. De clips verschijnen
   in `Video's/ARNET/…-clips`.
5. Chat: vul je Twitch-kanaal in (of dat van een grote streamer, om te kijken). Vragen en spam
   verschijnen in de twee vakken.
6. Zet de **Noodstop** aan. De chat stopt meteen ("Chat meelezen gestopt" in het **Actielogboek**).
   Na het hervatten gaat het meelezen weer verder.

## Wat nog niet kan

- **YouTube-chat**: dat kan met een gratis Google-sleutel en volgt later.
- **TikTok Live** en **Instagram Live** hebben geen open chatkoppeling. Planning, OBS en clips werken
  daar wel.
- **Chatmoderatie** (berichten verwijderen, iemand tijdelijk stilzetten) en **antwoorden in de chat**
  komen in stap 2, alleen met jouw regels en goedkeuring.
