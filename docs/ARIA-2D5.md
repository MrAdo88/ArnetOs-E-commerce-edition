# ARIA 2.5D: het levende portret (B228)

ARIA kan op drie manieren getoond worden (Instellingen → Algemeen → Weergave → "Weergave van ARIA"):

- **2D**: het vaste portret (zoals altijd).
- **2.5D**: de goedgekeurde ARIA-afbeelding die leeft: ademen, knipperen, kijken, hoofd draaien en knikken
  met diepte, uitdrukkingen, en een mond die het echte geluid volgt. De achtergrond staat stil.
- **3D**: een personage uit de Avatar Collection (bestond al).

Zonder keuze blijft alles zoals het was. 2.5D is nog **niet** de standaard: dat beslist de founder.

## Waar het uiterlijk vandaan komt

De bindende referentie is de door de founder aangeleverde afbeelding (`branding/aria-master/referentie-goedgekeurd.jpeg`,
482×749). Daaruit is lokaal met de gratis vergroter Real-ESRGAN de master gemaakt (1323×2048, door de founder
gekozen: de scherpere variant). Het gezicht is niet opnieuw getekend. Uit de master zijn de lagen gemaakt
(`branding/aria-master/lagen/`, door de founder goedgekeurd):

| Laag | Bestand in `public/aria2d5` | Herkomst |
|---|---|---|
| Achtergrond (vast) | `achtergrond.webp` | master; het stuk achter ARIA is bijgemaakt |
| ARIA met ooggaten | `personage.webp` | master, uitgesneden |
| Oogwit, iris, glans | `oogwit_*.webp`, `iris.webp`, `glans.webp` | bijgemaakt (bruine irissen op de plek van het origineel) |
| Binnenkant mond | `mond.webp`, `kaakmasker.png` | bijgemaakt |
| Stilstaand beeld | `stil.webp` | alles samen; wordt getoond als de grafische kaart niet kan tekenen |

Opnieuw maken: de scripts `maak_master.py` en `lagen/maak_lagen_1…4_*.py` (Python met Pillow en numpy; de
master vraagt daarnaast Real-ESRGAN).

## Hoe het werkt (kort)

- `lib/aria2d5/deform.ts`: de rig. De afbeelding ligt als een net van driehoeken op het scherm; per beeld
  krijgen alleen de hoekpunten een nieuwe plek. Het hoofd wordt als een bol behandeld: bij draaien schuift
  de neus het verst en het achterhaar de andere kant op (de 2.5D-diepte).
- `lib/aria2d5/pixiRenderer.ts` (sinds B231): tekent met **PixiJS** 8.23 (MIT), als vervormbaar net
  (`MeshSimple`). Volgorde: oogwit → iris → glans → mondbinnenkant → ARIA (met een gat bij de mond) → onderlip
  en kin. Bij het laden wordt de afbeelding één keer gesplitst bij de liplijn (`mouthSplit.ts`); in rust vallen
  de delen precies over elkaar. PixiJS wordt pas geladen als ARIA 2.5D getoond wordt, en werkt zonder `eval`
  (de app staat dat niet toe). De vorige eigen WebGL-routine is weg: er is één tekenroutine.
  Vergeleken met het goedgekeurde beeld (rust, 662×1011): gemiddeld verschil 1,7 op 255; 0,05% van de pixels
  wijkt merkbaar af (vooral randen).
- `lib/aria2d5/stage.ts`: twee doeken. Het onderste (achtergrond) wordt één keer getekend; het bovenste (ARIA)
  per beeld, op de echte tijd tussen twee beelden. De lus stopt als ARIA niet zichtbaar is, het venster
  verborgen is, "minder beweging" aan staat of Avataranimaties uit staat.
- `lib/aria2d5/animationController.ts`: gebruikt de **bestaande** animator (`avatarAnimator.ts`) voor gezicht,
  hoofd, ademhaling en mond, en voegt nazwaaiend haar en de uitdrukkingslaag toe. Geen tweede animator,
  geen tweede stemkoppeling.
- `performanceMonitor.ts` en `qualityManager.ts`: echte meting (beelden per seconde, 95%-grens, haperingen)
  en automatische kwaliteit: eerst scherpte en fijnheid van het net omlaag, dan pas 30 beelden per seconde;
  na een drukke periode gaat het vanzelf weer omhoog.

## Echte toestanden

| Wat er echt gebeurt | Bron | ARIA |
|---|---|---|
| Microfoon aan | stem (`VoicePanel`) | luistert: hoofd schuin, oogcontact, knikje |
| Vraag wordt verwerkt | stem | denkt: kijkt weg en omhoog |
| Antwoord wordt voorgelezen | stem + gemeten geluid + mondvorm (`viseme.ts`) | spreekt: mond volgt het geluid |
| Werk dat ARIA uitzette loopt | `ariaWorkState` (werk met `created_by = aria`) | bezig: geconcentreerd, blik omlaag |
| Dat werk wacht op goedkeuring | idem | wacht: wenkbrauwen omhoog, lichte knik |
| Dat werk is net klaar (2 min) | idem | klaar: brede glimlach |
| Dat werk is mislukt of geblokkeerd (2 min), of geen microfoon | idem / stem | bezorgd |
| Noodstop | noodstop | stilstaand |

Het gesprek gaat voor het werk; er is altijd precies één toestand. Zonder geluid blijft de mond dicht.

## Gemeten (20-11-2026)

Gemeten in een browser zonder scherm in de bouwomgeving, **zonder grafische kaart** (alles door de processor
getekend). Niet gemeten in de echte Tauri-app, niet op Windows of macOS, niet met een echte grafische kaart.

- ARIA in de rechterbalk op het dashboard, twee minuten: **58–60 beelden per seconde**, 95% van de beelden
  binnen 16,8 ms, rekentijd per beeld 0,9–1,6 ms, geheugen constant (61 MB), één tekenlus.
- Het grote voorbeeld bij Instellingen (twee ARIA's tegelijk in beeld): 30–51 beelden per seconde; de
  automatische kwaliteit schakelt daar terug. Dit is de grens van tekenen zonder grafische kaart.
- De achtergrond: pixel-identiek vóór en na alle bewegingen; afbeeldingen één keer naar de grafische kaart.
- Lipsync: de mondholte is alleen zichtbaar tijdens het (proef)geluid en volgt de sterkte ervan.
- Buiten beeld en bij "minder beweging": de lus stopt (0 lussen). Tekenvlak kwijt en terug: herstelt.
- `docs/aria-2d5/`: schermafbeeldingen, de meetgegevens en een korte video (alleen ter illustratie; de
  video is geen bewijs van de beeldsnelheid).

## In de echte app (Linux, 20-11-2026)

De app zelf (Tauri, WebKitGTK) is gestart op een virtueel scherm zonder grafische kaart, met een schone
testmap. Het voorbeeld bij Instellingen draait daar (gemeten door de app zelf: 27–38 beelden per seconde,
alles door de processor getekend). In de uitklapbare ARIA-balk stond ARIA eerst stil: het levende portret
kwam in de verborgen vaste balk terecht (er bestaan twee balken tegelijk). Hersteld: ARIA zoekt haar plek
nu binnen haar eigen balk. Daarna beweegt en knippert ze ook daar (`docs/aria-2d5/echte-app-*.png`).
Niet gemeten: de beeldsnelheid in de balk van de echte app (daar staat geen teller), en alles op een
computer met grafische kaart, Windows of macOS.

## Wat nog niet kan (eerlijk)

- **Geen armen of handen.** De goedgekeurde afbeelding is een portret tot de schouders. Zwaaien, wijzen en
  een open handgebaar kunnen pas als er goedgekeurd beeld van armen en handen is. De code voor gebaren
  (`gestureFor`, `gestureTargets`) staat klaar maar tekent nu niets.
- **Geen kantoor of skyline.** De goedgekeurde afbeelding heeft een blauwe studio-achtergrond.
- De rand van het blauw aangelichte haar is met de hand getrokken. (De achtergrond tussen de losse krullen
  en de hals is losgemaakt; de tanden zijn één doorlopende rij.)
- De master is een vergroting van 482×749: fijne details zijn door de vergroter ingevuld.
- Lipsync is getest met een proefgeluid, niet met de echte stem van ARIA (Piper) in de app.
