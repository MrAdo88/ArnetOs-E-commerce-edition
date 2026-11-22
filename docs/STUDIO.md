# ARNET Studio: de werkplek (B256)

ARNET ziet eruit als een professioneel desktopprogramma (in de stijl van Meshy Desktop, Linear en Blender):
een titelbalk van 36 px, drie vaste panelen en een rustig, koolzwart kleurenschema met één felle signaalkleur.
Alle bestaande functies, knoppen en labels zijn gebleven; alleen de vorm is veranderd.

## Opzet van de app (analyse)

- **Desktop:** Tauri 2 (Rust), geen Electron. De webweergave is WebView2 (Windows), WKWebView (macOS) en
  WebKitGTK (Linux).
- **Interface:** Vite + React 19 + TypeScript. Geen Next.js en geen Tailwind: alle opmaak staat in
  `src/styles.css` (kleurvariabelen) en nu ook `src/studio.css` (de studio-laag, daarbovenop).
- **Opslag:** gegevens in SQLite in de Rust-kern; weergavekeuzes in `weergave.json` (kern, per computer);
  kleine gemakken (recente pagina's) in localStorage.
- **Hoofdindeling:** `App.tsx` → `Topbar`, `Sidebar`, `main` (de pagina's), `RightRail` (ARIA) en `Dock`.

## Wat er veranderd is

| Onderdeel | Nu |
|---|---|
| Venster | Geen standaard titelbalk (Windows, Linux): eigen knoppen minimaliseren/maximaliseren/sluiten rechts in de titelbalk; slepen via de titelbalk. macOS: de eigen knoppen van macOS over de titelbalk heen. |
| Titelbalk (36 px) | Logo, Command Workspace, zoeken/opdracht, AI-status (Ollama), noodstop, meldingen, hulp, instellingen, startscherm, profiel. |
| Links (250 px) | Navigatie, vastgepinde apps en werkruimtes; scheiding met een haarlijn van 1 px. |
| Midden | Randloos werkvlak (`#090A0C`) met een fijn puntenraster; de bestaande balk onderin zweeft half doorzichtig (blur 12 px). |
| Rechts (280 px) | ARIA (stem, gesprek, agents) compact: knoppen als pictogrammen, ARIA rechts in de kop. |
| Kleuren | `#090A0C` werkvlak, `#111317` panelen, `#181B20` actief, `#F4F5F7` tekst, `#8A8F98` labels, neongroen `#C5F955` (de kleur van Meshy, met donkere tekst) alleen voor hoofdknoppen en actieve status. |
| Diepte | Randen van 1 px `rgba(255,255,255,0.08)` en een dun lichtrandje bovenaan, geen zware schaduwen. |
| Letters | Inter (met `cv02 cv03 cv04 cv11`) voor tekst, JetBrains Mono voor cijfers, tijden en logs; in de app meegeleverd (werkt zonder internet). Scherp gezet met `antialiased`/`grayscale`/`optimizeLegibility`. |
| Bediening | 11–12 px labels, knoppen en velden 28–30 px hoog, hoeken 4–6 px, pictogrammen 15–16 px met lijndikte 1,5. |
| Startscherm | Bij elke start (eens per keer): snelle acties, agents, recente werkruimtes en pagina's, echte activiteit (Live Shell van de kern), meldingen en "Nieuw in ARNET". "Niet meer tonen bij opstarten" wordt bewaard in de kern (`startup_hub`). Altijd te openen via de titelbalk. |
| Eerste keer | De bestaande openingswizard (zelfde stappen en opslag) in een zwevend studiovenster. |
| Kleinere vensters | Onder 1200 px: zijbalk alleen pictogrammen (52 px) en ARIA als lade; telefoonformaat: één kolom. |

Het lichte thema blijft zoals het was; de studio-kleuren gelden voor het donkere thema.

## Scherpte op Windows (125%/150%)

De webweergave tekent zelf op de echte schaal van het scherm (Tauri en WebView2 zijn DPI-bewust per scherm);
hardwareversnelling staat standaard aan. Er is daarvoor niets extra ingesteld. **Niet getest op Windows** —
alleen in de app op Linux en in de browser.

## Wat (nog) niet

- De openingswizard heeft nog zijn eigen 7 stappen (taal, account, bedrijf, doelen, team, AI, controleren),
  niet de gevraagde 3. Inkorten zou functies weghalen (taal en account); dat is een aparte keuze.
- Pagina's zijn via de gedeelde stijl compacter geworden, maar niet elke pagina is opnieuw ontworpen.
  Pagina's met een eigen stijl kunnen nog afwijken.
- Het rechter paneel is ARIA (stem en gesprek), geen eigenschappenpaneel per object.
