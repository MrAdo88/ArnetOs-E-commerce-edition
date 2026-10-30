# Creative Studio (B65)

Afbeeldingen en video's maken met open AI-modellen **op je eigen computer**: geen abonnement, geen
betaalde credits en geen verplichte clouddienst. Stroom, hardware en de eerste downloads zijn voor
jezelf; daarna werkt het zonder internet.

Te vinden in ARNET Desktop onder **Creative Studio**, in de edities E-commerce, Creators, Marketing,
Design en Media. Tabbladen: AI-afbeeldingen · AI-video's · Projecten · Montage · Bibliotheek · Modellen.

## Hoe het werkt

| Onderdeel | Wat | Code |
|---|---|---|
| AI-motor | [stable-diffusion.cpp](https://github.com/leejet/stable-diffusion.cpp) (MIT), **vaste geteste versie** `master-1028-37bc88b` (B67): één programma (`sd-cli`), geen Python/CUDA zelf installeren. Versie per computer: CUDA (NVIDIA op Windows), Vulkan (AMD/Intel, en NVIDIA op Linux), Metal (Mac), of alleen processor | `studio_engine.rs` |
| Hardware | Videokaart(en) en videogeheugen, werkgeheugen, vrije schijfruimte → klasse Processor/Laag/Midden/Hoog. Onbekend blijft "onbekend" | `studio_engine.rs` |
| Modellen | Vaste catalogus met bron, grootte, sha256 en licentie (zie hieronder) | `studio_models.rs` |
| Wachtrij | Eén rij voor maken/montage, één voor downloads. Voortgang, annuleren (proces stoppen), herstel na herstart | `studio.rs` |
| Montage | Samenvoegen, inkorten, MP4, 2× groter, vloeiender, eigen muziek — met FFmpeg | `studio_video.rs` |
| Creative Director | Agent: storyboard, betere prompt, titels/teksten; in werkstromen kan hij beelden en video's laten maken — **altijd na jouw goedkeuring** | `creative.rs`, `werk.rs` |
| Scherm | Pagina Creative Studio | `apps/command-center/src/pages/Creative.tsx` |

Veiligheid:

- Er wordt **niets** gedownload zonder jouw klik.
- Elk bestand (motor en model) wordt na het downloaden gecontroleerd met sha256. Klopt het niet, dan wordt het weggegooid.
- De motor draait per opdracht als los programma, zonder open netwerkpoort.
- Voorbeelden, openen en monteren werken alleen met bestanden die de Studio zelf maakte.
- Opdrachten van agents wachten bij de noodstop.

## Modellen (gecontroleerd op 30-10-2026)

| Model | Soort | Licentie (zakelijk?) | Download | Videogeheugen |
|---|---|---|---|---|
| Z-Image Turbo (aanbevolen) | afbeelding, beeld-naar-beeld | Apache-2.0 (ja) | 6,7 GB | vanaf ±4 GB |
| FLUX.1 schnell | afbeelding, beeld-naar-beeld | Apache-2.0 (ja) | 10,0 GB (deelt 0,3 GB met Z-Image) | ±8 GB |
| Stable Diffusion XL | afbeelding, negatief, beeld-naar-beeld, inpainting | Open RAIL++-M (ja, met gebruiksregels) | 7,3 GB | ±6–8 GB |
| Stable Diffusion 1.5 | afbeelding (ook zonder videokaart, traag) | Open RAIL-M (ja, met gebruiksregels) | 4,3 GB | ±2 GB |
| Wan 2.2 (5B) | tekst-naar-video én beeld-naar-video, 24 b/s | Apache-2.0 (ja) | 8,5 GB | ±8 GB |
| Wan 2.1 (1.3B) | tekst-naar-video, 16 b/s | Apache-2.0 (ja) | 6,7 GB (deelt 3,7 GB met Wan 2.2) | ±6 GB |
| Real-ESRGAN ×4 | afbeelding 4× groter | BSD-3-Clause (ja) | 67 MB | ook zonder videokaart |

Bewust **niet** opgenomen:

- **FLUX.1 dev en SDXL Turbo**: niet zakelijk te gebruiken.
- **Wan 14B-modellen**: te zwaar voor de meeste pc's. Later kunnen ze erbij als optie voor zware kaarten.

## Eerlijk: wat wel en niet kan

| Uit de opdracht | Stand |
|---|---|
| Tekst-naar-beeld, beeld-naar-beeld, varianten (1–4), seed/stappen/CFG/formaat, negatief | ✅ gebouwd |
| Inpainting (gebied vervangen met een masker) | ✅ met SDXL en SD 1.5 (masker kies je als bestand; tekenen in de app nog niet) |
| Opschalen (AI) | ✅ Real-ESRGAN ×4 |
| Stijlen (foto, film, illustratie, anime, product, advertentie) | ✅ als aanvulling op de beschrijving |
| Referentiebeeld | ✅ als beeld-naar-beeld (geen apart "stijlreferentie"-model) |
| Beeld → video | ✅ "Naar video" (Wan 2.2) |
| Tekst-naar-video, beeld-naar-video | ✅ Wan 2.2 / Wan 2.1 |
| Camerabewegingen, hoeveelheid beweging | ⚠️ alleen via de beschrijving; de modellen hebben geen echte camerabesturing — staat zo in de app |
| Begin- én eindbeeld | ❌ vraagt Wan 2.1 FLF2V 14B (te zwaar); niet aangeboden |
| Personage gelijk houden over scènes | ❌ niet betrouwbaar met deze modellen; niet als functie aangeboden. Wel: zelfde seed en beschrijving, of beeld-naar-video vanaf hetzelfde beeld |
| Video verlengen | ⚠️ handmatig: laatste beeld als startbeeld van de volgende scène (nog geen knop) |
| Storyboard, scènes, samenvoegen | ✅ Projecten + Creative Director |
| Video groter / vloeiender | ✅ met FFmpeg (géén AI) |
| Inkorten, samenvoegen, volgorde, MP4 | ✅ Montage |
| Muziek | ✅ eigen bestand eronder; stem (voice-over) en geluidseffecten met AI: nog niet |
| Achtergrond weghalen/vervangen | ❌ nog niet (kandidaat: rembg, MIT) |
| ComfyUI als tweede motor | ❌ later (keuze founder: eerst stable-diffusion.cpp) |
| AMD-kaarten | ⚠️ via Vulkan; ROCm-versie niet aangeboden |
| Mac | ⚠️ alleen Apple Silicon met **macOS 26.6 of nieuwer** (eis van de vaste motorversie; gratis bij te werken via Software-update). De app controleert dat vóór de download en zegt wat je moet doen. Intel-Macs: Creative Studio (nog) niet. Op een echte Mac nog niet geprobeerd (de Macs van GitHub hebben geen echte grafische chip). Keuze founder (B67): geen eigen Mac-motor; vaste versie |

## Zelf testen (op een pc met videokaart)

1. Installeer ARNET Desktop (versie met Creative Studio) en open **Creative Studio → Modellen**.
2. Kijk of je videokaart en videogeheugen kloppen (anders: **Opnieuw meten**).
3. Druk op **Motor installeren**. De voortgang verschijnt bovenaan in de wachtrij; daarna moet er "Motor: geïnstalleerd" staan.
4. Druk bij **Z-Image Turbo** op **Downloaden** (6,7 GB).
5. Ga naar **AI-afbeeldingen**. Typ bijvoorbeeld *a red bicycle in Amsterdam at golden hour*, kies Midden en druk op **Afbeelding maken**.
6. Noteer per stap hoe lang het duurde (staat bij het resultaat): dat is de benchmark.
7. Probeer daarna:
   - **4× groter** (eerst Real-ESRGAN downloaden);
   - **Naar video** met Wan 2.2;
   - een **project met storyboard**;
   - **Scènes samenvoegen**.
8. Mislukt iets, maak dan een schermafbeelding van de foutmelding. Bij weinig videogeheugen zegt de app dat zelf.

## Benchmarks

Met videokaart nog niet gemeten (op GitHub is geen videokaart). Wat de founder meet, komt in deze
tabel. Ter vergelijking een echte meting zonder videokaart:

| Computer | Videokaart | Model | Kwaliteit | Tijd | Opmerking |
|---|---|---|---|---|---|
| GitHub Windows Server 2022 (4 kernen) | geen (processor) | SD 1.5 | 256×256, 4 stappen | 9 min 23 s | workflow "Echt testen" run 2, 30-10 |
| idem | geen (processor) | Real-ESRGAN ×4 | 256 → 1024 | 4 min 49 s | idem |
| GitHub Ubuntu 24.04 (4 kernen) | geen (processor) | SD 1.5 + Real-ESRGAN, inclusief downloads | 256×256 → 1024 | 8 min 51 s samen | run 3 |
