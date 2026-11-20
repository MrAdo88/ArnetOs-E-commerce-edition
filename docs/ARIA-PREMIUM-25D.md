# ARIA 2.5D onderhouden

De instelling **Instellingen → Weergave → 2.5D · aanbevolen** zet de levende ARIA in het bestaande profielvak. 2D gebruikt het vaste goedgekeurde portret. 3D gebruikt de eerder gekozen collectie-avatar of de aanbevolen avatar van deze editie. De keuze wordt lokaal per installatie opgeslagen. Een bestaande installatie zonder expliciete keuze volgt haar eerdere avatarinstellingen. De nieuwe renderer vraagt geen API-sleutels.

## Beeld en aansturing

De goedgekeurde master is een vierkante export van 2048 pixels. SHA-256 `4a6d744528f7e17f41db08644ac80d1e31bb7f8852280eb0fc2b5c0f0c203de0`. De registratie van de rig gebruikt 1254 eenheden per as. De bronmap in het meegeleverde rigpakket bevat de master, de gereconstrueerde oogleden en binnenmond, de wijzende hand en de transparante uitsneden.

| Onderdeel | Implementatie |
| --- | --- |
| Kamer | Een vaste afbeelding in de DOM onder het transparante WebGL-canvas. Verborgen randen zijn aangevuld voor de kleine bewegingsuitslag; de kamer wordt niet per avatarframe opnieuw door de shader getekend. |
| Gezicht en haar | Het fragmentprogramma vervormt de karakteratlas rond nek, hoofd, schouders, ogen, wenkbrauwen en mond. Haar volgt met tijdgebaseerde vertraging. |
| Ogen en lippen | Het programma vervormt de zichtbare oogopening en projecteert de gereconstrueerde oogleden en binnenmond in dezelfde coördinaten. De goedgekeurde master levert de neutrale expressie. |
| Gebaar | Een afzonderlijke onderarm en hand wijzen naar de zichtbare Taken-knop. De rotatie is begrensd rond de mouw. Andere opdrachten kunnen via de target-callback een ander element doorgeven. |
| Stem | VoicePanel levert de afspeelniveaus en de spectrale mondvorm van de bestaande playWav-route. De preview gebruikt dezelfde playWav-functie. De afspeelaudio bepaalt wanneer en hoe ver de mond opengaat. |
| Status | De stemtoestand heeft voorrang. In rust levert het eigen hoofdwerkitem van ARIA werken, wachten, recent voltooid of fout. |
| Levensduur | Per instantie één framehandle. IntersectionObserver en documentzichtbaarheid pauzeren de loop. Minder beweging of grafische uitval toont het vaste portret. Afbeeldingen worden per URL gedeeld en GPU-objecten per context vrijgegeven. |

De rechterbalk gebruikt een React-portal om de bestaande VoicePanel-status te koppelen aan het profielvak. De chat krijgt zijn gebruikelijke ruimte. De aparte voorgrond en vaste kamer zijn ontworpen voor een portret met kleine hoofddraaiingen. De arm is een gericht gebaar, geen volledig lichaamsmodel.

## Rendererkeuze

| Techniek | Kwaliteit, gezicht en onderhoud | Prestaties en distributie |
| --- | --- | --- |
| Eigen WebGL en bestaande animator | Directe controle over de goedgekeurde textures, oogleden, binnenmond en vervormingsvelden. ARNET onderhoudt de shader en de vaste rig. | Eén quad en twee GPU-textures (karakter en features); de kamer is een statische DOM-afbeelding. Geen extra render-SDK in het product. WebGL-beschikbaarheid in de desktopwebview bepaalt de grafische route. |
| PixiJS | Meshes en aangepaste shaders passen bij dezelfde atlas. De gezichtsrig en assetregistratie blijven eigen werk. | GPU-renderer met MIT-licentie. Een extra afhankelijkheid voor een scène die deze versie in één drawcall tekent. Geen vergelijkende FPS-meting uitgevoerd. |
| Live2D Cubism | Editor met gespecialiseerde vervormers voor gezichtsanimatie. Vereist een ander auteurs- en exportproces. | Commerciële publicatie valt onder de SDK Release License, met voorwaarden die afhangen van de toepassing. Geen Cubism-runtime of -assets opgenomen. Geen vergelijkende FPS-meting uitgevoerd. |

Bronnen: [PixiJS Mesh](https://pixijs.com/8.x/guides/components/scene-objects/mesh), [PixiJS licentie](https://github.com/pixijs/pixijs/blob/dev/LICENSE), [Cubism SDK Release License](https://www.live2d.com/en/sdk/license/) en [WebGL](https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API).

## Lokaal controleren

Voer vanuit apps/command-center de bestaande npm-opdrachten uit:

```sh
npm ci
npm run build
npm test
npm run dev
```

Open de Vite-URL en het pad `/tests/aria25d-preview.html`. Met **Beluister ARIA** speelt een lokaal testfragment. Gebruik het bestandsveld om andere opgenomen spraak door dezelfde route te voeren. De statusknoppen zijn expliciete testinputs. In het dashboard komen de signalen uit VoicePanel en de werklijst.

Bij handmatige controle: wissel via Instellingen tussen de drie modi. Open de smalle rechterlade, klap haar dicht, schakel minder beweging in en onderbreek de spraak. Controleer of de mond sluit, de chat bedienbaar blijft en er geen tweede portret verschijnt. Meet de frametijd in het actieve dashboard en herhaal op de doelwebviews van Windows, macOS en Linux.

Begin wijzigingen aan de art-assets vanuit de geregistreerde bronnen. Verander de positie van een feature in de atlas en de corresponderende coördinaten in portraitShader.ts samen. Een andere identiteit of andere camerahoek vereist nieuwe visuele goedkeuring.

De browsercontrole staat in `tests/aria25d-browser.py` en gebruikt Python Playwright, NumPy en Pillow. Geef indien nodig het browserpad mee via ARNET_CHROMIUM en de map voor resultaten via ARNET_AVATAR_EVIDENCE. De controle start zelf Vite op poort 1420.

### Meting van 20 november 2026

Linux, headless Chromium 153, ANGLE/SwiftShader software-rendering. Meetpunten zijn de intervallen tussen drawcalls van deze avatar, inclusief wachttijd op het volgende browserframe. Dit meet de aangeboden frames. Er was geen fysieke monitor voor meting van de uiteindelijke presentatie.

| Context | Intervallen | FPS | Gemiddelde | P95 |
| --- | ---: | ---: | ---: | ---: |
| Rigpreview | 389 | 60,0 | 16,67 ms | 17,20 ms |
| Volledig dashboard uit de productiebuild, drie reeksen van zes seconden | 641 | 35,7 | 27,98 ms | 63,20 ms |
| Volledig dashboard met Vite en parallel lokaal testwerk | 145 | 22,3 | 44,83 ms | 114,12 ms |

De productiebouw en 484 frontendtests slaagden. In 30.805 vergeleken achtergrondpixels tussen rust en denken werd geen verandering gemeten. De browsercontrole verifieerde afspelen van een echte WAV, de smalle dashboardlade, 2D/2.5D/3D, reduced motion, pauzeren buiten beeld, terugval na contextverlies en opruimen van GPU-textures en één vertexbuffer bij het uitschakelen van de renderer. De drie modusknoppen zijn ook via de interface van de productiebuild gebruikt en de keuze bleef na herladen behouden.

Open voor platformacceptatie: Windows/WebView2, macOS/WKWebView en Linux/Tauri met hardwareversnelling, een langdurige geheugentest en een volledig live microfoon→provider→TTS-gesprek. Het geluidsfragment voor de preview is lokaal gesynthetiseerde testspraak.

## Renderoptimalisatie na de eerste meting

De vaste kamer wordt voortaan één keer als DOM-afbeelding getoond; WebGL rendert uitsluitend de transparante, bewegende karakterlagen. De oorspronkelijke poster blijft als fallback bij uitgeschakelde beweging en contextverlies. De previewcontrole verifieert dat de kamer onder het alpha-canvas staat. Dit vermindert de GPU-texturecount van drie naar twee en voorkomt het opnieuw samplen en mengen van de kamer in iedere fragmentpass.

**Deze wijziging is nog niet opnieuw met de volledige browseracceptatie en native GPU's gemeten.** De bovenstaande FPS-cijfers horen bij de eerdere implementatie en mogen niet als prestatieresultaten van deze optimalisatie worden gepresenteerd. Herhaal productiebuild, browsercontrole, achtergrondvergelijking en dashboardbenchmarks voordat de PR uit Draft mag.
