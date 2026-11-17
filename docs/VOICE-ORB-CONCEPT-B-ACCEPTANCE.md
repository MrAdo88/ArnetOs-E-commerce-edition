# ARNET OS — Concept B audio visualizer: lokale acceptatie

Status: **featurebranch / nog niet productie-gereed**. Deze controle start nooit GitHub Actions en mergt nooit naar `main`.

Branch: `feature/voice-orb-concept-b-20261116`

## A. Frontend code gate (lokaal, Windows/macOS/Linux)

Gebruik een schone checkout en de bestaande projectafhankelijkheden. Geen externe AI of betaalde service nodig.

```powershell
git fetch origin
git switch feature/voice-orb-concept-b-20261116
git pull --ff-only
cd apps/command-center
npm ci
node tools/verify-voice-orb.mjs --native
Get-Content .voice-orb-validation/last-run.json
```

- Het script doet **geen** `npm ci` of netwerk-downloads en start **geen** CI-runs; de bovenstaande expliciete `npm ci` is alleen nodig als er geen lokale packages zijn.
- De gerichte Vitest-tests controleren audio-/silence-clamping, Bézier-ring, stemtoestanden en DOM-toegankelijkheid.
- `npm run build` controleert TypeScript en de Vite-productiebundel.
- `--full` voert daarnaast alle bestaande Command Center-frontendtests uit.
- `--native` omvat automatisch `--full` en bouwt daarna **lokaal op Windows** de Tauri/Rust desktopapp met `npm run tauri -- build --no-bundle --config src-tauri/tauri.desktop.conf.json`. Geen installers of Actions-runs. Op niet-Windows-systemen wordt deze optie geweigerd.
- De Tauri-build voert de eigen `beforeBuildCommand` uit en bouwt daarmee de frontend zelf: er is **geen dubbele frontend-build** tijdens `--native`. <https://v2.tauri.app/reference/cli/>
- Elke run schrijft het lokale, genegeerde bestand `apps/command-center/.voice-orb-validation/last-run.json` met platform, branch, exacte commit-SHA, controles, echte exitcodes en status `passed` / `failed` / `blocked`. Het bevat geen audio of persoonlijke spraakopnamen en wordt niet geüpload.
- Upload of deel pas na inspectie het JSON-rapport en eventuele foutlog; een `passed` rapport betekent code/build-groen, **niet** dat microfoon en TTS op Windows zijn geaccepteerd.
- Schrijf de werkelijke exitcodes en de exacte HEAD SHA op; een geslaagde losse componentcheck vervangt deze volledige build niet.
- Als de lokale Rust-toolchain, WebView2, bundler-resources of afhankelijke bestanden ontbreken, registreer de **echte** foutmelding en herstel die; ga niet uit van een geslaagde native build op basis van een HTML-preview. Een `--native` build bewijst nog niet dat een echte microfoon/TTS-reactie correct werkt.

## B. Echte Windows desktop-acceptatie

Start in `apps/command-center` op de doel-Windows-computer:

```powershell
npm run tauri dev
```

Benodigd: ondersteunde Windows WebView2, Rust/Tauri buildtoolchain, een toegestane microfoon en bestaande lokale Whisper/Piper/steminstallatie als je ook STT/TTS wilt controleren. Gebruik geen demo-audio als bewijs voor een werkende Windows-microfoon.

| Scenario | Concrete pass-criteria |
| --- | --- |
| 1. Stil / toestemming | Met microfoon uit geen meterslag. Geen ongewenste toestemming, opname of netwerkverkeer door de visualizer. |
| 2. Push-to-talk | Houd **Praat** ingedrukt en spreek; de ring reageert op **werkelijk** invoergeluid, status Luistert. |
| 3. Loslaten / stop | Laat los / klik Stop; ring valt terug naar stil, geen verouderde audioamplitude. |
| 4. Speech-to-text | Een verstaanbare opname bereikt het bestaande gesprek, zonder verlies van het PTT-gedrag. |
| 5. Text-to-speech | Bij een voorgelezen antwoord reageert de ring op echte uitvoeraudio; status Spreekt, daarna Stil. |
| 6. Wake word | Activeer **Hey ARIA** bewust; tijdens praten van ARIA heeft Spreekt voorrang op luisteren; daarna weer luisterstand. |
| 7. Voice Studio | Microfoontest en voice-over-voorbeeld tonen dezelfde orb; geen regressie in audioselectie of fouten. |
| 8. Compacte rechterbalk | Controleer rond 1366×768 én bij kleinere vensters: geen horizontale overflow of onbereikbare bediening. |
| 9. Toegankelijkheid | De visualizer heeft een tekstlabel; beweging is niet vereist voor begrip; 'minder beweging' schakelt overgangen uit. |
| 10. Lifecycle | Wissel van agent, sluit tab/venster, ontkoppel microfoon en herstart; geen blijvende opname of vastlopende orb. |

## C. Bewijs en merge-gate

Noteer (1) branch-HEAD, (2) lokale frontend test- en buildresultaten, (3) Windows/WebView2/Rust-versies, (4) een echte Windows-screenshot in luister-, spreek- en rusttoestand, (5) eventuele problemen.

**Alleen mergen** nadat de volledige lokale gate en echte native microfoon/TTS-acceptatie groen zijn, de branch met actuele `main` is gesynchroniseerd en de wijziging geen regressie veroorzaakt bij ARIA, rechterbalk, Voice Studio of spraakprivacy.

Geen claim van 'Windows-tested', 'native build passed' of 'merged' zonder daadwerkelijk bewijs. Bestaande `KittMeter` blijft voor oudere tests en eventueel terugvallen beschikbaar; niet verwijderen tijdens deze fase.
