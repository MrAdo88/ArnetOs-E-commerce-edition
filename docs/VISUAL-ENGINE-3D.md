# ARNET Visual Engine 3D (B229)

Een 3D-engine binnen ARNET OS, op basis van **Three.js** (0.187.0) en **React Three Fiber** (9.8.2), beide
MIT-licentie, met vaste versies. **Zonder `@react-three/drei`** (keuze van de founder): drei haalt veel extra
pakketten binnen en een deel daarvan haalt gegevens van internet (GPU-herkenning, belichtingsbestanden).
Wat we nodig hebben (draaien en zoomen, 3D-bestanden laden) zit al in Three.js zelf.

Alles werkt lokaal, zonder betaalde of externe dienst. Three.js wordt pas geladen als iemand een 3D-weergave
opent; de opstart van de app wordt er niet trager van (eigen bestand in de bouw, ±240 kB ingepakt).

## Wat er is

| Onderdeel | Bestand | Wat |
|---|---|---|
| Grafische kaart | `lib/visual3d/capability.ts` | Eén keer per start: is er WebGL2, welke kaart, tekent de processor? Zonder WebGL2: geen 3D, met uitleg. |
| Kwaliteit | `lib/visual3d/quality.ts` | Eco / Balanced / Ultra, of automatisch (zonder grafische kaart Eco, anders Balanced; Ultra alleen als je die kiest). Instelling `visual_kwaliteit` in de kern. |
| Tekenvlak | `components/visual3d/Visual3DCanvas.tsx` | Het gedeelde 3D-vlak. Tekent alleen bij verandering of echte beweging, stopt buiten beeld en bij een verborgen venster, Eco hoogstens 30 beelden per seconde, automatisch omlaag en weer omhoog op de gemeten snelheid, echte meting, terugval als de grafische kaart het tekenvlak loslaat. |
| 3D-bestanden | `lib/visual3d/assets.ts` | GLB/glTF laden. Eén bestand één keer in het geheugen, ook voor meerdere agents; ieder een eigen skelet; vrijgeven bij de laatste gebruiker. |
| Animatie | `lib/visual3d/animatedModel.ts` | Skeletanimatie (Three.js AnimationMixer, vloeiend overlopen) plus gezicht en hoofd uit de **bestaande** animator (dezelfde echte toestanden als ARIA 2.5D). Gezichtsvormen volgens gangbare namen (ARKit, Ready Player Me, VRM). Wat een model niet heeft, wordt gemeld, niet nagebootst. |
| Proefmodel | `lib/visual3d/testModel.ts` | Een klein zelfgemaakt figuurtje om de hele route te bewijzen. **Geen avatar van ARIA.** |
| 3D Neural Web | `components/visual3d/NeuralWeb3D.tsx`, `lib/visual3d/neural3d.ts` | Het web met echte diepte: draaien, van boven en onder, zoomen, onderdelen aanklikken. |

## Waar het in de app zit

- **Dashboard → ARNET Brain → Vergroten → 3D.** Het dashboard zelf blijft 2D (geen ingrijpende wijziging
  zonder goedkeuring). Knoppen Volg taak, + en −, Reset en het detailpaneel werken ook in 3D. Voor toetsenbord
  en schermlezer staan de onderdelen ook als knoppen in de pagina.
- **Instellingen → Algemeen → Weergave:** "3D-kwaliteit" en "3D testen op deze computer" (het proefmodel met
  de naam van de grafische kaart en de gemeten beeldsnelheid).

## Echt, niet verzonnen

- Kleuren per onderdeel: dezelfde toestanden als het 2D-web (`deriveNodes`).
- Een lichtsignaal per echte gebeurtenis van de kern (`NeuralEngine`), langs de draden van bron naar doel
  (via de kern als er geen draad is). Klaar licht groen op bij het doel, fout rood. Dezelfde kleur als in 2D
  (`eventRgb`, nu gedeeld).
- Een onderdeel "ademt" en de kern draait alleen bij echt werk. In rust tekent het web niets meer
  (gemeten: de tekenlus staat stil).
- Met "minder beweging" geen bewegend licht, alleen kort oplichten waar het gebeurt.

## Gemeten en getest (20-11-2026)

- Tests: 15 nieuwe (engine, GLB-route, animatie, delen en vrijgeven, web-vorm, lichtsignalen, instellingen);
  alle 524 interface-tests geslaagd; typecontrole en bouw geslaagd.
- Browser in de bouwomgeving (geen grafische kaart, de processor tekent via SwiftShader): het web draait,
  draaien met de muis werkt, lichtsignaal bij het starten van een echte werkstroom (demo-backend) gezien,
  onderdeel aanklikken opent het detail. Automatisch koos Eco; gemeten 12–16 beelden per seconde tijdens
  beweging (de processor tekent; dit zegt niets over een computer met grafische kaart). In rust: 0.
- 3D-proef in de browser: 30 beelden per seconde (Eco-grens), GLB geladen met animatie, 2 gezichtsvormen,
  hoofd en hals.
- **Echte app (Tauri, WebKitGTK) op Linux**, virtueel scherm zonder grafische kaart: WebGL2 aanwezig, het
  3D-web draait en reageert op slepen (`docs/visual-engine-3d/echte-app-*.png`). De beeldsnelheid is daar
  niet gemeten.
- **Niet getest:** Windows, macOS, een computer met echte grafische kaart.

## Wat nog niet kan

- **ARIA in echt 3D:** er is geen 3D-model van ARIA. Keuze van de founder (optie a): later door een
  3D-ontwerper. Tot dan blijft ARIA 2.5D. De route staat klaar: een GLB met skelet en gezichtsvormen kan
  geladen en geanimeerd worden (zie het proefmodel); dan nog een plek om het bestand te kiezen en de koppeling
  met de ARIA-instelling "3D".
- **De 26 avatars uit de collectie** zijn geen 3D-bestanden; die blijven op hun eigen tekenroutine.
- **AvatarController** (één centrale plek voor alle avatars en agents): nog niet gebouwd; wacht op echte
  3D-modellen.
- 2.5D in Three.js (Mode A) en Hybrid (Mode C): niet gebouwd. ARIA 2.5D heeft al een eigen, goedgekeurde engine
  (`lib/aria2d5`); die overzetten zou een tweede systeem voor hetzelfde maken.
