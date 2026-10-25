# ARNET OS-edities

ARNET OS bestaat uit één **basis** met daarbovenop een **editie** per doelgroep. Alles staat in deze
ene repository; per editie bouwt GitHub een eigen ISO.

## Wat hoort waar

| Basis (elke editie) | Per editie |
|---|---|
| Debian 13, KDE Plasma, installer (Calamares), ARNET-huisstijl | Naam (bijv. "E-commerce Edition") |
| Command Center: goedkeuringen, uitgavenlimieten, noodstop, actielogboek, sleutelbos, back-up, updates | Extra programma's |
| CEO-agent en Executive Assistant (meldingen) | Welke pagina's en agents het Command Center toont |
| Firefox, LibreOffice, bestandsbeheer, terminal | Later: eigen kleuren en achtergrond, onboarding |

## Waar het staat

```
iso/VERSIE                          versienummer van ARNET OS (voor alle edities)
iso/config/                         de basis (live-build)
iso/edities/<editie>/editie.conf    naam en ISO-label van de editie
iso/edities/<editie>/pakketten.list.chroot   extra programma's van de editie
iso/edities/<editie>/hooks/         bouwstappen die iets downloaden (bijv. VSCodium)
iso/edities/<editie>/inrichting.sh  taakbalk, mappen in /etc/skel, diensten
iso/edities/<editie>/scherm.png     schermafbeelding voor de keuzepagina van de Hybrid Edition
iso/edities/hybrid/                 alle edities op één ISO (zie hieronder)
```

`iso/build.sh` zet de gekozen editie klaar voordat de ISO gebouwd wordt:
- `/etc/arnet-os/editie` op de computer (naam, versie; het Command Center leest dit straks);
- de systeemnaam (`PRETTY_NAME="ARNET OS 1.0 E-commerce Edition"`);
- de teksten van de installer en het bootmenu;
- de ISO-naam, bijvoorbeeld `arnet-os-1.0-e-commerce-amd64.hybrid.iso`.

## Het Command Center per editie

Het Command Center leest `/etc/arnet-os/editie` en toont alleen de pagina's en agents van die editie.
Onderaan in de zijbalk staat welke editie het is. Goedkeuringen, Actielogboek, Instellingen en de
noodstop zitten in **elke** editie.

| Editie | Niet in het menu |
|---|---|
| E-commerce | — (alles) |
| Creators | Webshop, Klantenservice, Dropshipping (en de agents Shopify, Klantenservice, Dropshipping) |
| Developer | Webshop, Klantenservice, Dropshipping, Video, Livestream (en de bijbehorende agents) |
| Marketing | Webshop, Klantenservice, Dropshipping, Livestream (en de bijbehorende agents) |
| Business | Webshop, Dropshipping, Marketing, Video, Livestream (en de bijbehorende agents) |
| Design | Webshop, Klantenservice, Dropshipping, Livestream (en de bijbehorende agents) |
| Education | Webshop, Dropshipping, Livestream (en de agents Shopify, Dropshipping, Livestream) |
| Media | Webshop, Klantenservice, Dropshipping (en de agents Shopify, Klantenservice, Dropshipping) |

Het dashboard volgt de editie: E-commerce toont **Bedrijf vandaag** (omzet, bestellingen,
advertenties), Creators toont **Jouw content** (volgende livestream met checklist, je video's),
Developer toont **Jouw werkplek** (projecten, ontwikkeltools, lokale databases), Marketing toont
**Jouw campagnes** (advertentiecijfers van Meta en je campagnelinks), Business toont **Jouw week**
(uren van deze week, nog te factureren, openstaande facturen), Design toont **Jouw studio** (recente
ontwerpen, Klaar voor web, ontwerpprogramma's) en daaronder **Jouw week**, Education toont **Jouw lessen**
(recent lesmateriaal, hand-out (PDF), QR-code, lesprogramma's) en daaronder **Jouw week**, Media toont
**Jouw producties** (recente opnames, Podcast klaar, audio- en videoprogramma's) en daaronder **Jouw week**.

De pagina **Uren** (urenregistratie) staat in de E-commerce, Developer, Marketing, Business, Design, Education en Media Edition.
Ook het voorbeeldscenario van de demo-modus hoort bij de editie.

De profielen staan in `crates/arnet-core/src/edition.rs`. Ontbreekt het bestand, dan is het de
E-commerce Edition; een onbekende editie toont alles.

## Een ISO bouwen

- **Op GitHub:** tabblad **Actions** → **ISO bouwen** → **Run workflow** → kies de editie.
  Een release-tag (bijv. `v1.0.1`) bouwt de E-commerce Edition.
- **Op een eigen Debian-pc:** `sudo ARNET_EDITIE=e-commerce ./iso/build.sh`

## Edities

| Editie | Map | Status |
|---|---|---|
| E-commerce Edition | `iso/edities/e-commerce` | ✅ versie 1.0 |
| Creators Edition | `iso/edities/creators` | ✅ eerste versie; volledige installatie getest |
| Developer Edition | `iso/edities/developer` | ✅ eerste versie; volledige installatie getest |
| Marketing Edition | `iso/edities/marketing` | ✅ eerste versie; volledige installatie getest |
| Business Edition | `iso/edities/business` | ✅ eerste versie; volledige installatie getest |
| Design Edition | `iso/edities/design` | ✅ installatietest geslaagd (`build-20261023-34`) |
| Education Edition | `iso/edities/education` | ✅ installatietest geslaagd (`build-20261023-35`) |
| Media Edition | `iso/edities/media` | ✅ installatietest geslaagd (`build-20261024-36`) |
| Hybrid Edition (alle edities, kiezen bij installeren) | `iso/edities/hybrid` | ✅ installatietest geslaagd (`build-20261024-45`, gekozen: Design; ISO 4,2 GB) |

## Hybrid Edition: alle edities op één ISO

Eén ISO met de programma's van alle edities. In de live-sessie zie je alles (alle programma's, alle
pagina's van het Command Center). In de installer staat na het welkomstscherm de pagina **Editie
kiezen**: de acht edities met uitleg en een schermafbeelding van het dashboard; **E-commerce** is
vooraf gekozen.

Tijdens het installeren (`/usr/lib/arnet-os/kies-editie <editie>`, na het uitpakken en vóór het
aanmaken van je gebruiker):
1. de computer krijgt de naam van de gekozen editie (`/etc/arnet-os/editie`, `PRETTY_NAME`), dus het
   Command Center toont precies de pagina's en het dashboard van die editie;
2. de inrichting van die editie draait (`inrichting.sh`: taakbalk, mappen zoals Ontwerpen of Lessen,
   diensten zoals printen);
3. programma's die alleen bij **andere** edities horen worden weggehaald (`apt autoremove`, zonder
   internet). Programma's uit de basis, uit de gekozen editie en alles waar die van afhangen blijven.

Daarna is de computer gelijk aan een installatie van de losse editie, ook het thema (zie hieronder).
De ISO is groter dan een losse editie en het installeren duurt een paar minuten langer. Alleen de
live-sessie, het opstartmenu van de ISO en de installer hebben de ARNET-huisstijl.

## Aanbevolen apps per editie

Grote programma's die niet in elke ISO hoeven, staan in het Command Center onder **Aanbevolen voor
jouw editie** (onderaan het dashboard). Het zijn gratis, open-source apps van Flathub. De knop
**Installeren** opent de app in Ontdekken; daar installeer je hem met je wachtwoord. ARNET installeert
niets zelf. De lijst staat in `crates/arnet-core/src/aanbevolen.rs`; de keuzes staan in
`docs/SOFTWARE-INVENTARIS.md`.

| Editie | Aanbevolen apps |
|---|---|
| E-commerce | LosslessCut, Upscayl, ONLYOFFICE, Joplin |
| Creators | LosslessCut, Olive, Chatterino, Upscayl |
| Developer | Zed, Bruno, Podman Desktop, Joplin |
| Marketing | LosslessCut, Upscayl, ONLYOFFICE, Joplin |
| Business | ONLYOFFICE, Joplin, Logseq |
| Design | Upscayl, Pinta, Switcheroo, Curtail |
| Education | Zotero, Anki, Joplin, Logseq, Zettlr, Rnote |
| Media | Natron, Olive, LosslessCut, Synfig Studio |
| Hybrid | de lijst van de gekozen editie |

![Aanbevolen apps in de Education Edition](img/aanbevolen-education.png)

## Thema's per editie

![Achtergronden van de edities](img/themas-achtergronden.png)

Elke editie heeft een eigen thema: achtergrond met een eigen motief, inlogscherm, vergrendelscherm,
opstartmenu, opstartlogo, het ARNET-logo in de kleuren van de editie, de KDE-kleuren (knoppen,
selecties) en de kleuren van het Command Center.

| Editie | Thema | Kleuren | Motief |
|---|---|---|---|
| E-commerce | Neon Groen, in de sfeer van Kick | zwart, neongroen `#53FC18` | snelheidsstrepen met gloed |
| Creators | Neon Paars, in de sfeer van Twitch | donker, paars `#9146FF`, neonroze | neon-perspectiefraster |
| Business | Zakelijk Licht, in de sfeer van Shopify (licht bureaublad; Command Center donkergrijs) | wit, groen `#008060` | zachte golven |
| Developer | Terminal | nachtblauw, blauw, groen | regels code |
| Marketing | Koraal | donker, koraal-oranje, roze | overlappende cirkels |
| Design | Kleurrijk | donker, turquoise, paars | geometrische vormen |
| Education | Schoolbord | schoolbordgroen, krijtgeel | ruitjes en krijtlijnen |
| Media | Studio | diep paars, rood ("on air") | geluidsgolf |
| Hybrid | ARNET | navy, turquoise, paars | stippen |

Het zijn eigen thema's **in de sfeer van** Kick, Twitch en Shopify: geen logo's, namen of andere
merkkenmerken van die bedrijven, want dat zijn beschermde merken. Bij het lichte thema (Business)
blijven inlogscherm, vergrendelscherm en opstartmenu donker, omdat KDE en GRUB daar witte tekst tonen.

De kleuren staan in `iso/edities/<editie>/editie.conf` (`EDITIE_ACCENT`, `THEMA_*`). Ze worden gebruikt
door `branding/generate.py` (afbeeldingen), `/usr/libexec/arnet-os/thema-toepassen` (KDE: kleurenschema
"ARNET" op basis van Breeze Licht of Donker met de accentkleur; bij een felle accentkleur donkere tekst in
selecties) en `apps/command-center/src/styles.css` (`html[data-thema]`).

![Command Center: E-commerce, Creators en Business](img/thema-e-commerce-command-center.png)

## Design Edition

![Jouw studio](img/fase8-design-studio.png)

Voor grafisch ontwerpers, illustratoren, fotografen, UI-/webontwerpers en kleine studio's.

- **Programma's** (allemaal uit Debian 13 main): GIMP (foto's en beelden), Inkscape (vector: logo's,
  iconen, UI), Krita en MyPaint (tekenen en schilderen), Scribus (opmaak voor drukwerk), Blender (3D,
  productvisualisatie), darktable (RAW-foto's), FontForge en Font Manager (lettertypen maken en
  beheren), Gpick (kleurkiezer), Flameshot (schermafbeeldingen met aantekeningen), kleurprofielen
  (colord), ImageMagick, WebP-, PNG- en JPG-optimalisatie, Converseen (veel afbeeldingen tegelijk
  omzetten), PDF Arranger, en lettertypen die veel in huisstijlen gebruikt worden (Inter, Open Sans,
  Roboto, Lato, Montserrat, League Spartan, Noto).
- **Dashboard "Jouw studio":** je recente ontwerpen uit `~/Ontwerpen` (ook uit een map per klant), met
  **Openen** (in het juiste programma) en de geïnstalleerde ontwerpprogramma's met versie.
- **Klaar voor web (nieuw):** één klik maakt van een PNG, JPG, WebP, TIFF of GIF een lichte **WebP**
  en **JPG** (maximaal 1080, 2000 of 3000 pixels, zonder verborgen gegevens zoals locatie) in
  `~/Ontwerpen/Klaar-voor-web`. Het origineel blijft ongewijzigd en er wordt nooit iets
  overschreven. ARNET zegt per bestand hoeveel kleiner het is (of dat het niet kleiner werd).
- **Administratie:** offertes, uren, facturen (ook met verlegde btw voor klanten in de EU), inkoop,
  bank, grootboek en btw-aangifte, plus Marketing (campagnelinks, concepten) en Video.
- **Agents:** CEO, Executive Assistant, Marketing, Video, Finance, Boekhouding, Facturatie.
- **Huisstijl:** turquoise accent (`#2EC4B6`). GIMP, Inkscape en Krita staan in de taakbalk.

![Klaar voor web](img/fase8-design-klaar-voor-web.png)

Niet in de ISO: Adobe (Photoshop, Illustrator, InDesign), Affinity, Figma en Canva (niet voor Linux of
alleen als webdienst; Figma, Canva en Penpot werken in Firefox), Pinta (niet in Debian 13).

## Media Edition

![Jouw producties](img/fase8-media-producties.png)

Voor podcasters, radiomakers, journalisten en video- en audioproducenten.

- **Programma's** (allemaal uit Debian 13 main): Audacity (opnemen en monteren, eenvoudig), Ardour
  (professionele audiostudio met sporen en mengpaneel), effecten voor stemmen (LSP, x42 en Calf:
  ruisonderdrukking, compressor, equalizer), EasyEffects (je microfoon live opschonen), OBS Studio
  (opnemen en uitzenden), Kdenlive (video monteren), HandBrake (video omzetten en kleiner maken),
  MKVToolNix en MediaInfo, Subtitle Editor (ondertitels), Kid3 (titel, hoes en hoofdstukken in je
  MP3's), SoundConverter, SoX en FFmpeg.
- **Dashboard "Jouw producties":** je recente opnames, video's, sessies (Ardour, Audacity, Kdenlive),
  ondertitels en scripts uit `~/Producties` (ook uit een map per serie of klant), met **Openen** en de
  geïnstalleerde audio- en videoprogramma's met versie.
- **Podcast klaar (nieuw):** één klik maakt van een opname (WAV, FLAC, MP3, M4A, OGG, Opus, AAC, of het
  geluid van een MP4, MKV, MOV of WebM) een **MP3 op −16 LUFS** in `~/Producties/Klaar`. Dat is de
  luidheid die Spotify en Apple Podcasts aanraden: elke aflevering klinkt even hard, ook als de ene
  opname veel zachter was dan de andere. ARNET meet eerst, stelt dan precies bij en meet de MP3 daarna
  opnieuw; je ziet de luidheid vóór en ná. Het origineel blijft ongewijzigd en er wordt nooit iets
  overschreven.
- **Administratie en publiek:** Video (clips, ondertitels), Livestream (live-opnames), Marketing
  (afleveringen aankondigen), offertes en uren voor klantproducties, facturen, inkoop, bank,
  grootboek en btw-aangifte.
- **Agents:** CEO, Executive Assistant, Video, Livestream, Marketing, Finance, Boekhouding,
  Facturatie.
- **Huisstijl:** paars accent (`#B57BFF`). Audacity, Ardour en Kdenlive staan in de taakbalk.

Niet in de ISO: Tenacity en LosslessCut (niet in Debian 13), Adobe Audition, Premiere en Descript (niet
voor Linux).

## Education Edition

![Jouw lessen](img/fase8-education-lessen.png)

Voor trainers, coaches, docenten, cursusmakers en opleiders.

- **Programma's** (allemaal uit Debian 13 main): LibreOffice Impress (presentaties; zat al in de basis),
  OBS Studio (lesvideo's en webinars opnemen: scherm, camera en dia's), Kdenlive (monteren), Audacity
  (geluid opschonen), Xournal++ (digitaal whiteboard en aantekeningen in PDF's, ook met een
  tekentablet), calibre (werkboeken als e-book), PDF Arranger (PDF's samenvoegen en ordenen),
  LibreOffice Draw en Math (schema's en formules), KmPlot en KAlgebra (wiskunde uitleggen), Flameshot
  (schermafbeeldingen met pijlen en tekst voor stap-voor-stap-uitleg).
- **Dashboard "Jouw lessen":** je recente lesmateriaal uit `~/Lessen` (ook uit een map per cursus):
  presentaties, documenten, PDF's, video's, audio en aantekeningen, met **Openen** en de geïnstalleerde
  lesprogramma's met versie.
- **Hand-out (PDF) (nieuw):** één klik maakt van een presentatie (ODP, PPTX, PPT) of document (ODT,
  DOCX, DOC) een PDF in `~/Lessen/Hand-outs`, om te mailen of te printen. Het origineel blijft
  ongewijzigd en er wordt nooit iets overschreven (een tweede keer wordt het `naam-2.pdf`).
- **QR-code (nieuw):** plak een link (bijv. je evaluatieformulier of de cursuspagina) en ARNET maakt een
  QR-code als SVG in `~/Lessen/Hand-outs`. Die zet je in een dia of werkboek; SVG blijft scherp op elk
  formaat. Alleen links die met `https://` of `http://` beginnen.
- **Vrijgesteld van btw:** facturen, offertes en urenfacturen kunnen regels hebben die **vrijgesteld
  van btw** zijn, bijv. onderwijs met een CRKBO-registratie (zie [ADMINISTRATIE](ADMINISTRATIE.md)).
- **Administratie en klantcontact:** offertes (incompany-trainingen), uren (coaching), facturen,
  inkoop, bank, grootboek, btw-aangifte, Klantenservice (vragen van deelnemers per e-mail), Marketing
  (cursussen aankondigen) en Video.
- **Agents:** CEO, Executive Assistant, Marketing, Video, Finance, Boekhouding, Facturatie,
  Klantenservice.
- **Huisstijl:** goudgeel accent (`#FFC23D`). Impress, OBS Studio en Xournal++ staan in de taakbalk.

Niet in de ISO: Anki (niet in Debian 13), GeoGebra (verouderde Java-versie in Debian; de webversie werkt
in Firefox), Moodle en andere leeromgevingen (dat zijn webdiensten, geen programma's voor op je pc).

## Business Edition

![Uren](img/fase8-business-uren.png)

- **Urenregistratie, nieuw in het Command Center (Uren):** uren per klant en project bijhouden met een
  timer (blijft lopen als je de app sluit) of met de hand ("2:30", "2,5", "90m"). Met een uurtarief
  zijn de uren declarabel. **Factuur maken** zet alle open uren van een klant in één conceptfactuur:
  één regel per project en tarief, bijv. "Strategie: 2:32 uur à €95,00". Versturen gaat zoals altijd
  via Facturen en wacht op jouw goedkeuring. Verwijder je het concept, dan staan de uren weer open.
- **Dashboard "Jouw week":** uren van deze week (of de lopende timer), het bedrag dat nog te factureren
  is, en openstaande facturen (met hoeveel er te laat zijn).
- **Programma's:** LibreOffice Writer, Calc, Impress (basis) plus Draw en Math; lettertypen die even
  breed zijn als die van Microsoft Office (Carlito voor Calibri, Caladea voor Cambria, Liberation voor
  Arial/Times), zodat Word- en Excel-bestanden er goed uitzien; Thunderbird (mail en agenda); printen
  en scannen (CUPS, ook netwerkprinters en -scanners zonder stuurprogramma, HP-printers, Simple Scan);
  OCRmyPDF met Nederlands (gescande documenten doorzoekbaar), PDF Arranger, Xournal++ (PDF invullen en
  ondertekenen); KeePassXC (wachtwoorden).
- **Agents:** CEO, Executive Assistant, Finance, Boekhouding, Facturatie, Klantenservice (e-mail).
- **Huisstijl:** lichtblauw accent (`#3DA5FF`). Thunderbird en Writer staan in de taakbalk.

![Conceptfactuur van uren](img/fase8-business-factuur.png)

Niet in de ISO: OnlyOffice, Microsoft 365, Moneybird, Exact (niet in Debian of webdiensten; ze werken
in Firefox), en een apart CRM (komt misschien later als eigen onderdeel).

## Marketing Edition

![Marketing-dashboard](img/fase8-marketing-dashboard.png)

- **Campagnelinks (UTM), nieuw in het Command Center (Marketing):** plak de link van je pagina, vul in
  waar hij komt te staan (bijv. Instagram, nieuwsbrief) en de campagne. ARNET maakt de link met
  UTM-codes, zodat je in Google Analytics ziet welke campagne bezoekers en verkopen oplevert. Waarden
  worden gelijk geschreven ("Zomer Actie" → `zomer-actie`), bestaande parameters en `#ankers` blijven
  staan, oude utm-codes worden vervangen. De links worden lokaal bewaard (laatste 200); er wordt
  niets verstuurd. Werkt in elke editie met de Marketing-pagina.
- **Advertenties:** dezelfde Marketing-agent als in de E-commerce Edition: leest Meta-advertentiecijfers
  (alleen lezen), geeft advies, kan geen geld uitgeven. De SEO-controle en concepten gaan over
  webshopproducten en verschijnen alleen als er een Shopify-winkel gekoppeld is.
- **Programma's:** GIMP, Inkscape, Krita, Scribus (flyers en brochures), Kdenlive, FFmpeg, Audacity,
  OBS Studio (schermopnames en webinars), VLC, Flameshot (schermafbeeldingen met pijlen en tekst),
  Thunderbird, PDF Arranger, en voor het web: LinkChecker (kapotte links), ImageMagick/WebP/OptiPNG/
  jpegoptim (snellere afbeeldingen), qrencode (QR-codes), Gpick (kleuren). Lettertypen Open Sans,
  Roboto, Lato, Montserrat en League Spartan.
- **Agents:** CEO, Executive Assistant, Marketing, Video, Finance, Boekhouding, Facturatie (klanten
  factureren, advertentiekosten doorbelasten).
- **Huisstijl:** oranje accent (`#FF8A3D`).

![Campagnelinks](img/fase8-marketing-utm.png)

Na een volledige installatie (automatische test op een virtuele pc):

![Controles Marketing](img/fase8-marketing-controles.png)

Niet in de ISO: Canva, CapCut, Buffer, Hootsuite, Looker Studio, Google Ads- en Meta-beheer (webdiensten
of geen Linux-versie; ze werken gewoon in Firefox). Inplannen van posts en advertenties beheren doet
ARNET niet: de agent leest alleen en vraagt altijd goedkeuring voor geld.

## Developer Edition

![Developer-dashboard](img/fase8-developer-dashboard.png)

- **Editor:** VSCodium (de open-source versie van VS Code, zonder Microsoft-telemetrie; extensies uit
  Open VSX). Komt uit de officiële VSCodium-pakketbron en blijft zo via de gewone updates bijgewerkt;
  uit die bron wordt alleen VSCodium zelf geaccepteerd. Verder Neovim en Kate (basis).
- **Versiebeheer:** Git, Git LFS, git-gui, gitk, lazygit, GitHub CLI (`gh`), Meld, pre-commit.
- **Talen:** Python (venv, pip, pipx), Node.js + npm, Go, Rust (cargo), C/C++ (build-essential).
- **Containers:** Podman zonder root (het commando `docker` werkt ook), podman-compose, Buildah, Distrobox.
- **Databases:** PostgreSQL, MariaDB (MySQL), Redis, SQLite + DB Browser. Ze staan **standaard uit**
  (scheelt geheugen); starten met bijv. `sudo systemctl start postgresql`.
- **Terminal en API's:** tmux, zsh, starship, fzf, ripgrep, fd, bat, direnv, btop, httpie, jq, ShellCheck.
- **Map `~/Projecten`** in elke nieuwe persoonlijke map. Het dashboard toont de projecten daarin met
  branch en aantal gewijzigde bestanden, en opent ze met één klik in VSCodium.
- **Agents:** CEO, Executive Assistant, Marketing, Finance, Boekhouding, Facturatie (uren factureren).
- **Huisstijl:** blauw accent (`#5B8CFF`). VSCodium staat als tweede favoriet in het startmenu en in
  de taakbalk.

Na een volledige installatie (automatische test op een virtuele pc): controles en startmenu.

![Controles Developer](img/fase8-developer-controles.png)
![Startmenu Developer](img/fase8-developer-startmenu.png)

Niet in de ISO: VS Code van Microsoft en Cursor (geen open-source licentie), Zed, GitKraken, GitHub
Desktop, Postman, Insomnia, Bruno en Hoppscotch (niet in Debian), MongoDB (geen vrije licentie;
draait wel in een Podman-container), de cloud-CLI's van AWS, Azure, Google, Vercel, Netlify en
Railway (niet in Debian; installeren met hun eigen installatie of via `pipx`/`npm`), Java (groot;
`sudo apt install default-jdk`).

## Creators Edition

![Creators-dashboard](img/fase8-creators-dashboard.png)

- **Programma's:** OBS Studio (met plug-ins), Kdenlive, Shotcut, HandBrake, VLC, Audacity,
  EasyEffects (ruisonderdrukking en equalizer voor je microfoon), GIMP, Inkscape, Krita.
- **Agents:** CEO, Executive Assistant, Video (clips, ondertitels, shorts), Stream-assistent,
  Marketing, Finance, Boekhouding, Facturatie (bijv. sponsordeals).
- **Huisstijl:** hetzelfde ARNET-logo met een roze accent (`#FF5C8A`) in plaats van turquoise.

![Bootmenu Creators](img/fase8-creators-bootmenu.png)

Na een volledige installatie (automatische test op een virtuele pc): inlogscherm en controles.

![Inloggen na installatie](img/fase8-installatie-inloggen.png)
![Controles na installatie](img/fase8-installatie-controles.png)

Niet in de ISO (mag niet of bestaat niet voor Linux): CapCut, Streamlabs, vMix, Canva, DaVinci
Resolve, Reaper. Alternatieven staan hierboven; Canva werkt gewoon in Firefox.

Zie [`BESLISSINGEN.md`](BESLISSINGEN.md) B30 en B31 voor de keuzes achter deze opzet.
