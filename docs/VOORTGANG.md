# Voortgang ARNET OS

Legenda: ✅ klaar · 🔄 bezig · ⏳ nog niet gestart · ⛔ geblokkeerd

| Fase | Onderdeel | Status |
|---|---|---|
| 0 | Audit repo, database en bouwomgeving | ✅ |
| 1 | Basis-ISO: Debian + ARNET-thema + apps, boot in VM | ✅ samengevoegd (PR #1) — wacht op jouw VirtualBox-test |
| 2 | Command Center als desktop-app (Tauri) | ✅ samengevoegd (PR #2) |
| 3 | Agent-runtime + CEO-agent + goedkeuringen (demo-modus) | ✅ samengevoegd (PR #5) |
| 4 | Shopify-agent (alleen lezen, dev-store) | ✅ samengevoegd (PR #6); koppeling met echte winkel `arnet-test` getest |
| 5 | Executive Assistant + WhatsApp-meldingen | ✅ samengevoegd (PR #7) — echte WhatsApp wacht op jouw CallMeBot-sleutel |
| 6 | Overige agents, één voor één | ✅ Finance (PR #8) · Boekhouding (PR #9) · Facturatie (PR #10) · Klantenservice (PR #11) · Marketing stap 1 (PR #12) · Dropshipping stap 1 (PR #13) · Video stap 1 (PR #14) · Stream stap 1 (PR #16) · Ondertitels (PR #17) |
| 7 | Testen, installer, documentatie, ISO-release | ✅ bekende problemen · beveiligingscontrole · handleiding · versie 1.0 · updatekanaal (sleutels via GitHub, zonder pc) · VM-test en volledige installatietest · **release v1.0.0** (22-10-2026): [ARNET OS 1.0.0](https://github.com/MrAdo88/ArnetOs-E-commerce-edition/releases/tag/v1.0.0) |
| 8 | Edities (basis + editie per doelgroep) | 🔄 8.1 basis/editie gescheiden ✅ · 8.2 editieprofiel in het Command Center ✅ · 8.3 Creators Edition ✅ (beide ISO's volledig installatie-getest) · OBS met één klik koppelen ✅ · 8.4 Developer Edition ✅ (volledige installatie getest) · 8.5 Marketing Edition ✅ (volledige installatie getest) · 8.6 Business Edition ✅ (volledige installatie getest) · 8.7 Design Edition ✅ (volledige installatie getest) · 8.8 Education Edition ✅ (volledige installatie getest) · 8.9 Media Edition ✅ (volledige installatie getest) · 8.10 Hybrid Edition ✅ (alle edities, kiezen bij installeren; volledige installatie getest) · 8.11 Thema per editie ✅ (alle 9 ISO's gebouwd; installatie getest: E-commerce en Business) |
| 9 | Software per editie | 🔄 software-inventaris ✅ (`docs/SOFTWARE-INVENTARIS.md`) · 9A gratis extra programma's + aanbevolen apps ✅ (Education installatie-getest; Media gebouwd) |
| 10 | Growth Commander (zichtbaarheid en groei) | 🔄 10.1 MVP, adviseursstand ✅ (`docs/GROWTH-COMMANDER.md`) · 10.2 content en plaatsen (YouTube) ✅ code, echte plaatsing wacht op Google Cloud-project · 10.3 meten (GA4, Search Console) en Meta pauzeren met stop-loss ✅ code, echte koppeling wacht op sleutels · 10.4 experimenten, trendradar, geplande analyses en Adviseur/Geassisteerd/Autopilot ✅ code, autopilot-upload wacht op YouTube-koppeling · 10.5 TikTok en Pinterest plaatsen, groeigeheugen, playbooks ✅ code (echte plaatsing wacht op de apps van de founder; Google Ads uitgesteld) |



## Kwaliteitscontrole ARNET Desktop, fase 3 (24-12)

Windows-laptop, Rust-toolchain `stable-x86_64-pc-windows-gnu` (MSVC kan niet: `link.exe` ontbreekt). Niets gepusht, geen release. Akkoord van de founder: de +-knop inbouwen en fase 3 starten inclusief het opruimen van de ~7,3 GB aan `.bak`/`.kapot`-back-ups.

Gedaan:
- **+-knop in de ARIA-chat** (commit `04c1c2ae`): `AriaComposerControls` (Connectors, MCP-instellingen, "Algemene vraag aan Brain") staat nu naast de bestaande Toevoegen-knop in `Chat.tsx`. De modelkiezer van dat onderdeel blijft uit, omdat de chat al de modelkiezer per gesprek (`AriaModelMenu`) heeft.
- **Workflows opgeschoond** (commit `5491f90c`): zeven eenmalige PR-acceptatieworkflows van al samengevoegde branches verwijderd (`arnet-092-native-ui-uat`, `arnet-092-uat-browser`, `arnet-092-windows-webview2-keyboard`, `arnet-multi-agent-desktop-smoke`, `arnet-multi-agent-native-gate`, `finops-c6-native-acceptance`, `pr112-native-acceptance`). Van 34 naar 27 workflows in `.github/workflows/`.
- **Versienummers**: gecontroleerd. De Rust-crates, `package.json` en `tauri.conf.json` staan op `1.0.0`; de uitgebrachte desktopversie staat apart in `tauri.desktop.conf.json` (`0.24.54`). In fase 3 is geen versiebestand gewijzigd. Er is niets gelijkgetrokken, omdat een versiewijziging een releasebesluit van de founder is.
- **Grote bestanden opgesplitst** (alleen verplaatst, gedrag ongewijzigd):

| Bestand | Regels voor | Regels na | Nieuwe delen |
|---|---|---|---|
| `apps/command-center/src/lib/mock.ts` | 14.417 | 50 | `mock/backend.ts` 12.871 · `mock/gedeeld.ts` 1.634 · `mock/catalogus.ts` 10 (`mock.ts` blijft het toegangspunt en geeft dezelfde namen door) |
| `crates/arnet-core/src/assistent.rs` | 8.791 | 2.962 | `assistent/deel_1.rs` 1.638 · `deel_2.rs` 1.520 · `deel_3.rs` 2.464 · `deel_4.rs` 214 (via `include!`) |
| `crates/arnet-core/src/werk.rs` | 7.631 | 3.531 | `werk/deel_1.rs` 1.494 · `deel_2.rs` 1.531 · `deel_3.rs` 1.081 (via `include!`) |
| `apps/command-center/src-tauri/src/lib.rs` | 4.090 | 828 | `opdrachten_deel_1.rs` 1.496 · `opdrachten_deel_2.rs` 1.511 · `opdrachten_deel_3.rs` 261 (via `include!`) |

  Tests die de broncode van deze bestanden lezen (`include_str!`/`?raw`), lezen nu ook de nieuwe delen: `brain_core.rs`, `leerbank_versturen.rs`, `aria_meting.rs`, `tauri-mock-sync.test.ts`, en na de eerste testronde ook `arnet_llm_catalog.rs` en `ollama_beheer.rs` (die twee faalden eerst omdat ze alleen `mock.ts` lazen).
- **Back-ups opgeruimd**: in `%LOCALAPPDATA%\ARNET Desktop\` 82 bestanden `arnet-command-center.exe.bak-*` (7.231,2 MB) en 3 bestanden `arnet-command-center.exe.kapot-*` (245,3 MB) verwijderd: samen 85 bestanden, 7.839.684.055 bytes (7,30 GiB). Geen enkele verwijdering mislukte. De actieve `arnet-command-center.exe`, `uninstall.exe`, `WebView2Loader.dll` en de mappen `whisper` en `ARNET-VoiceOrb-Test` zijn niet aangeraakt. `arnet-command-center.exe.v91-removed-021632` (88,6 MB) is blijven staan, omdat het geen `.bak`- of `.kapot`-bestand is. Vrije ruimte op C: van 89,25 GB naar 96,55 GB.
  Bewust laten staan in `%APPDATA%\arnet-os\`: 6 databaseback-ups `arnet.db.bak-*` (samen ±43,9 MB), `inloggegevens.json.bak-voor-herkenning` (back-up van inloggegevens) en 26 kleine mappen `arnet-code-backups\arnet-bak-*` (samen 1,5 MB). Dit zijn geen programmaback-ups en databaseback-ups kunnen nodig zijn om gegevens terug te zetten; verwijderen alleen na een apart besluit van de founder. De live `arnet.db` is niet aangeraakt.

| Controle | Uitslag |
|---|---|
| `npm run typecheck` | ✅ |
| `npx vitest run --maxWorkers=1 --testTimeout=30000` | 🔄 913 geslaagd, 1 mislukt (914). `AriaComposerTools.test.tsx` (de +-knop) en `tauri-mock-sync.test.ts` slagen nu. Mislukt: `VoiceStream.test.tsx` "aan: echo van ARIA onderbreekt niet …". Bij los draaien van `VoiceStream.test.tsx` faalden 2 tot 3 spraaktests (onderbreken op stem/spraakdetectie, B183/B377), maar één losse test slaagde wel. Dezelfde fouten traden ook op vóór het opsplitsen (commit `5491f90c`, zonder de fase 3-wijzigingen in de werkmap): dit is een bestaande, tijdgevoelige fout en geen gevolg van fase 3. Niet opgelost in deze fase |
| `npm run build` | ✅ (alleen de bekende waarschuwing over grote bundels) |
| `cargo clippy --all-targets -- -D warnings` arnet-core | ✅ geen waarschuwingen |
| `cargo test` arnet-core | ✅ lib: 1.829 geslaagd, 0 mislukt, 45 overgeslagen; integratietests: 8 geslaagd, 0 mislukt, 15 overgeslagen. Eerste ronde: 2 mislukt (`demo_backend_has_the_same_catalogue`, `eigen_model_alleen_met_het_juiste_controlegetal`), daarna hersteld en opnieuw gedraaid |
| `cargo clippy --all-targets -- -D warnings` src-tauri | ✅ geen waarschuwingen (met `CARGO_TARGET_DIR=C:\Users\Noah\arnet-fase3-tauri-target`, zie hieronder) |
| `cargo test` src-tauri | ❌ niet uitgevoerd: het programma compileert, maar het testprogramma start niet op Windows-GNU (`0xC0000139 STATUS_ENTRYPOINT_NOT_FOUND`), net als in fase 2 |
| `cargo clippy --all-targets -- -D warnings` runtime | ✅ geen waarschuwingen |
| `cargo test` runtime (arnet-agentd) | ✅ compileert en draait; 0 tests aanwezig |

Let op bij bouwen van src-tauri op deze laptop: in de gewone build-map faalde `windres` met `cc1.exe: fatal error: Gemini\apps\...: No such file or directory`, omdat de spatie in `Arnetos Gemini` het pad afkapt. Met een build-map zonder spatie (`CARGO_TARGET_DIR`) lukt het wel.

## VoiceStream-timingtest opgelost en desktop-app lokaal gebouwd en geïnstalleerd (24-12)

Windows-laptop, Rust-toolchain `stable-x86_64-pc-windows-gnu`. Niets gepusht, geen release. Akkoord van de founder: eerst de VoiceStream-timingtest oplossen, daarna de nieuwe desktop-app lokaal bouwen en installeren, zonder naar GitHub te pushen.

Gedaan:
- **VoiceStream-timingtest opgelost** (commit `c3ebb29a`): in `VoiceStream.test.tsx` werd de zachte echo (niveau 40) pas ingesteld nadat ARIA al sprak. Tot dan stond de nagebootste microfoon op 120, even hard als het afspelen. Onder belasting kwam de zachte echo pas na de leerperiode van 0,4 s; de detector had dan een echo-koppeling van 1 geleerd en de test faalde soms. Nu staat `t.mic.level = 40` vóór `t.talk()`, in vijf tests (B183 en B377). De controles zelf zijn niet veranderd; er is alleen testcode aangepast, geen programmacode.
- **Desktop-app gebouwd**: vanuit `apps/command-center`, met MinGW64 en cargo in PATH, `RUSTUP_TOOLCHAIN=stable-x86_64-pc-windows-gnu` en `CARGO_TARGET_DIR=C:\Users\Noah\arnet-fase3-tauri-target`: `npx tauri build --no-bundle --config src-tauri/tauri.desktop.conf.json`. Twee eerdere pogingen mislukten: de eerste met de standaard MSVC-toolchain (`linker link.exe not found`), de tweede met GNU zonder foutmelding van rustc (oorzaak niet vastgesteld). De derde poging slaagde: exitcode 0, `Finished release profile [optimized] target(s) in 30m 57s`. Er was één waarschuwing van de linker: `.rsrc merge failure: multiple non-default manifests`.
- **Uitvoer**: `C:\Users\Noah\arnet-fase3-tauri-target\release\arnet-command-center.exe`, 97.929.859 bytes, 24-12-2026 18:09:43, SHA-256 `93FE29BB…D47A504`.
- **Productie-frontend ingebouwd**: de build draaide eerst `npm run build` en maakte `dist/assets/index-MrWAINQs.js`. In het nieuwe programma staat alleen `/assets/index-MrWAINQs.js`. Dat bestand is brotli-gecomprimeerd ingebouwd; uitgepakt is het byte voor byte gelijk aan `dist/assets/index-MrWAINQs.js` (2.835.419 bytes, SHA-256 `1f622cc7…175db9b`) en bevat het "Algemene vraag aan Brain" (de +-knop). Het vorige geïnstalleerde programma bevatte nog de oudere `index-YnQjic4D.js`.
- **Lokaal geïnstalleerd**: `arnet-command-center` draaide niet, dus er hoefde niets afgesloten te worden. Het nieuwe programma is gekopieerd naar `%LOCALAPPDATA%\ARNET Desktop\arnet-command-center.exe`: 97.929.859 bytes, 24-12-2026 18:09:43, dezelfde SHA-256 als de build. Er is geen `.bak`-bestand gemaakt. De oude `arnet-command-center.exe.v91-removed-021632` is blijven staan.
- **Gegevens**: `%APPDATA%\arnet-os\arnet.db` is niet aangeraakt: 7.757.824 bytes, laatst gewijzigd 24-12-2026 13:58:33, SHA-256 `CF356675…9DFE23AC` gelijk voor en na het installeren. De zes databaseback-ups zijn ook ongewijzigd.

| Controle | Uitslag |
|---|---|
| `VoiceStream.test.tsx` los, vóór de fix (7 runs, 16:56–17:03) | ❌ 1 tot 2 van 27 tests mislukt per run |
| `npm run typecheck` | ✅ exitcode 0 |
| `npx vitest run --maxWorkers=1 --testTimeout=30000` na de fix (17:07–17:22) | ✅ 125 van 125 testbestanden, 914 van 914 tests geslaagd, exitcode 0 |
| `VoiceStream.test.tsx` los, na de fix, 3× 27/27 | ⚠️ niet in een logbestand terug te vinden; wel geslaagd als onderdeel van de volledige ronde hierboven |
| `npx tauri build --no-bundle --config src-tauri/tauri.desktop.conf.json` (GNU) | ✅ exitcode 0 |
| Geïnstalleerd programma starten en de +-knop in het venster bekijken | ❌ niet gedaan: het programma is na het installeren niet gestart |

## Kwaliteitscontrole ARNET Desktop, fase 2 (24-12)

Windows-laptop, Rust-toolchain `stable-x86_64-pc-windows-gnu` (MSVC kan niet: `link.exe` ontbreekt). Niets gepusht, geen release.

| Controle | Uitslag |
|---|---|
| `cargo test` arnet-core | ✅ 1.829 geslaagd, 0 mislukt, 45 overgeslagen (lib); integratietests ook geslaagd. Een eerdere ronde onder zware belasting had 2 tijdgevoelige fouten (`b550_website_…`, `mcp::wachten_ziet_…`); beide slaagden los én in de volledige herronde |
| `cargo clippy --all-targets -- -D warnings` arnet-core | ✅ geen waarschuwingen |
| `cargo test` src-tauri | ❌ niet uitgevoerd: het testprogramma start niet op Windows-GNU (`0xC0000139 STATUS_ENTRYPOINT_NOT_FOUND`; ingebouwd manifest mist de Common-Controls-v6-afhankelijkheid voor `TaskDialogIndirect`). Wel gecompileerd |
| `cargo clippy --all-targets -- -D warnings` src-tauri | ✅ geen waarschuwingen |
| `cargo test` runtime (arnet-agentd) | ✅ compileert en draait; 0 tests aanwezig |
| `cargo clippy --all-targets -- -D warnings` runtime | ✅ geen waarschuwingen |
| `npm run typecheck` | ✅ |
| `npm test` (`npx vitest run --maxWorkers=1 --testTimeout=30000`) | 🔄 913 geslaagd, 1 mislukt (914). Mislukt: `AriaComposerTools.test.tsx` "opent via + → Connectors → MCP instellingen": `AriaComposerControls` staat in `AriaComposerTools.tsx` maar wordt nergens in het scherm gebruikt, dus de +-knop bestaat niet in de app. Nog niet opgelost |
| `npm run build` | ✅ (alleen waarschuwing over grote bundel) |
| Nieuwe `src/lib/tauri-mock-sync.test.ts` | ✅ 4 geslaagd |

Hersteld:
- `assistent.rs`: bevestigd WhatsApp-werk en de data-vraag bij een AI-fout lopen nu via Brain Core (B208) in plaats van rechtstreeks `werk::create_by` / `opdracht::answer_question`; test `b340_lang_gesprek_…` aangepast aan het venster van 20 berichten.
- `whatsapp_aria.rs`: vervolgtaak wordt via `brain_core::opdracht_of_melding` aangemaakt (B208).
- `retainers.rs`: compilatiefout in een test (`next_run_date` is `Option<String>`).
- `App.test.tsx`: tests aangepast aan ingeklapte Groei-groepen (B225), dubbele Leerbank-zin (B574) en "Meer… (3)" bij Geld; `openGrowthFold` wordt met `await` aangeroepen.

Controle goedkeuring en noodstop per kanaal: YouTube, TikTok en Pinterest plaatsen alleen via `approvals.rs` en de runtime (noodstop vóór elke goedkeuring en vóór elke ronde). GitHub: `github.rs` is alleen lezen; pushen en concept-PR lopen als `git.pushen` / `github.pr_maken` via de werkstroom met goedkeuring en noodstop per stap. WhatsApp: gesprekken en meldingen met de eigen toegestane nummers gaan direct (antwoorden van ARIA), met noodstopcontrole in `send_whatsapp_text`; uitvoerende opdrachten vragen eerst JA. Let op: `whatsapp::propose_whatsapp_reply` (klantberichten via Goedkeuringen) wordt nergens aangeroepen.

## Groei- & Automatiseringspakket op ARNET Desktop v0.24.54 (DB V98–V100) (24-12)

- ✅ **Cashflow & Liquiditeitsradar (`cashflow.rs`, `SCHEMA_V98`, `Finance.tsx`):** vrij besteedbaar saldo, BTW-spaarpot, open verkoop/inkoop, vaste lasten, runway, 30/60/90-dagen prognose en Wat-als simulator (`financien.cashflow`).
- ✅ **Als-Dan Bedrijfsregels (`regels.rs`, `SCHEMA_V99`, `runtime.rs`, `Automations.tsx`):** event-triggers met cooldown (lage voorraad, vervallen verkoop/inkoop, lage buffer, verlopen offerte, dagomzet-doel) achter noodstop (`regels.overzicht`).
- ✅ **Klant-RFM & Win-Back Radar (`klant_rfm.rs`, `Relations.tsx`):** klantsegmentatie (Kampioen, Loyaal, Potentiële VIP, Nieuw, Risico, Slapend), omzetconcentratie en 1-klik Win-Back/VIP-conceptvoorstellen via `approvals.rs` (`klanten.rfm`).
- ✅ **Concurrentie- & Prijsbewaker (`concurrent.rs`, `SCHEMA_V100`, `Marketing.tsx`):** SSRF-veilige prijs- en voorraadcontrole van openbare concurrent-URL's, prijshistorie en 1-klik tegenvoorstel via `approvals.rs` (`markt.concurrenten`).
- ✅ **Slimme Betalingsherinneringen-keten (`herinneringen.rs`, `SCHEMA_V100`, `Invoices.tsx`):** 3-staps opvolging (7 / 14 / 21+ dagen) met deduplicatie in `reminder_log`, stopt direct bij `betaald`, altijd achter `approvals.rs` (`facturen.herinneringen`).
- ✅ **Wekelijkse CEO-Scorecard (`scorecard.rs`, `Finance.tsx`):** eerlijke bedrijfsgezondheidsscore (0–100) over 5 lokale pijlers (onbekende pijlers = `Niet gemeten`), Top 3 weekacties en WhatsApp-weeksamenvatting (`ceo.scorecard`).
- ✅ **Terugkerende Facturen / Abonnementen (`retainers.rs`, `SCHEMA_V100`, `runtime.rs`, `Invoices.tsx`):** MRR/ARR-overzicht en automatische aanmaak van uitsluitend **conceptfacturen** op de geplande datum — verstuurt nooit zelf (`facturen.retainers`).

## WhatsApp-webhook in de achtergronddienst (24-12)

- 🔄 **`arnet-agentd` met `--whatsapp-webhook` en `--webhook-only` (`runtime/src/main.rs`, commit `31375fd4`):** de achtergronddienst kan de WhatsApp-webhook voor de tweerichtingskoppeling zelf draaien, of alleen de webhook zonder de gewone achtergrondrondes. Hoort bij de tweerichtings-WhatsApp hieronder.
- ⏳ **Niet opnieuw getest in deze fase:** geen `cargo test`, `clippy` of live WhatsApp-test gedraaid bij het vastleggen.

## Tweerichtings-WhatsApp met ARIA (`SCHEMA_V97`) en Remote MCP-server (B577, B580) (22-12 / 24-12)

- 🔄 **Tweerichtingskoppeling ARIA via WhatsApp (`whatsapp.rs`, `whatsapp_aria.rs`, `SCHEMA_V97`, `SettingsPage.tsx`, commit `07e30847`):** via WhatsApp rechtstreeks met ARIA chatten. Leesvragen worden direct beantwoord; uitvoerende of wijzigende opdrachten vragen eerst om een expliciete **JA**-bevestiging.
- 🔄 **Hulp bij instellen in Instellingen (`SettingsPage.tsx`, `App.test.tsx`):** uitleg per API-sleutel met 1-klik links, voortgangsteller, Verify-token generator en Callback-URL met kopieerknop (nog niet vastgelegd vóór deze fase).
- 🔄 **Remote MCP-server (`apps/mcp-server/`, Node/TypeScript):** Streamable HTTP `/mcp` met OAuth 2.1 + PKCE, zodat externe AI's (Gemini, Claude, ChatGPT) veilig kunnen koppelen, plus Cloudflare Tunnel-voorbeelden en de handleidingen `MCP_SETUP.md` en `WHATSAPP_TWOWAY_SETUP.md`. Lokale `.env`, `data/` (OAuth-database), `dist/` en `node_modules/` worden door `.gitignore` buiten Git gehouden.
- ⏳ **Niet opnieuw getest in deze fase:** geen live koppeling met Meta, Cloudflare of een externe AI geprobeerd.

## Exposure 2.0 en live YouTube clipper-discovery (B576) (23-12)

- 🔄 **Exposure 2.0, Pakket A+B+C (`Exposure.tsx`, `exposure_plan.rs`, `exposure_publish.rs`, `exposure_outreach.rs`, `exposure_tools.rs`, commit `9a804feb`):** roadmap, launchpad, AI-hooks, ondertitels, funnel en ARIA-koppeling bovenop de Exposure-module Fase 0–5.
- 🔄 **Live YouTube clipper-discovery met `yt-dlp` zonder Docker (`exposure_discovery.rs`, commit `3013ad4c`):** clippers zoeken via `yt-dlp`, en `SearXNG` staat standaard op `127.0.0.1:8888`.
- ⏳ **Niet opnieuw getest in deze fase.**

## ARNET Exposure — Volledige Exposure-module Fase 0–5 (B575) (22-12)

- ✅ **Fase 0 & 1 — GitHub open-source tools (`exposure_tools.rs`, `THIRD_PARTY_NOTICES.md`):** `yt-dlp 2026.12.12`, `auto-editor 31.13.0` en `faster-whisper 1.2.1` live geïnstalleerd en geverifieerd in `%APPDATA%\arnet-os\exposure-venv` (naast `FFmpeg 9.0.2`), plus live statuschecks voor `SearXNG`, `Postiz`, `n8n` en `listmonk`, pakket-allowlist, SSRF-schild en noodstop.
- ✅ **Fase 2 — Hoofdmenu `Exposure` & Fundament (`db.rs` `SCHEMA_V96`, `exposure.rs`, `navigatie.ts`, `Exposure.tsx`):** 9 SQLite-tabellen (`V1→V96` upgrade getest + live op echte `arnet.db` geüpgraded van `V94→V96`), hoofdmenu-optie **Exposure** met 6 tabbladen, promo-invoer (video, afbeelding, websitelink + UTM), Clipper Media-Kit en Deal-/CPM-calculator in gehele centen voor alle 5 modellen (`cpm`, `flat_fee`, `bundle`, `affiliate`, `hybrid` met harde cap).
- ✅ **Fase 3 — Discovery (6 platforms), Outreach, Deals & Clip-Verificatie (`exposure_discovery.rs`, `exposure_outreach.rs`, `ExposureDiscoveryTab.tsx`, `ExposureOutreachTab.tsx`):** zoeken over TikTok, YouTube, Instagram, X, Snapchat en Reddit (incl. `yt-dlp`-verrijking, CRM-koppeling en CSV-export), tariefaanvragen achter `approvals.rs` met daglimiet (`local_day_start()`), placeholder-/opt-out-blokkade, budgetcap en live clip-verificatie.
- ✅ **Fase 4 — Eigen Accounts (7 kanalen) & Content-Fabriek (`exposure_publish.rs`, `ExposurePublishTab.tsx`):** status voor TikTok, Instagram, Facebook, YouTube, X, Reddit en Snapchat (handmatig exportpakket), Postiz-adapter, 1-klik 7-platform contentpakket en lokale `FFmpeg` + `Auto-Editor` 9:16 promo-clip bouwer (`1080×1920` MP4).
- ✅ **Fase 5 — Groot Exposure-Plan & Autonome Uitvoering (`exposure_plan.rs`, `runtime.rs` `2g`, `ExposurePlanTab.tsx`):** 14/30-dagen plan met `growth_memory`-leerlus, 1-klik activering in `tasks.rs` en autonome achtergrondstappen met noodstop.
- ✅ **Live verificatie & installatie:** 19/19 Rust Exposure-tests, V1→V96 upgrade-test, live E2E-acceptatietest ([exposure_live_e2e.rs](crates/arnet-core/tests/exposure_live_e2e.rs)) tegen echte tools en `runtime::tick`, 5/5 `Exposure.test.tsx` Vitest-tests, visuele browsercontrole (`0` console-errors), en officiële standalone `npx tauri build --no-bundle` (`95,7 MB`) live geïnstalleerd in `ARNET Desktop` op `arnet.db` (`V96`, 166 tabellen).
- ⏳ **Open voor de founder:** optioneel `SearXNG` / `Postiz` containers starten via Docker voor gratis multi-platform webdiscovery (publieke ongeauthenticeerde Reddit `.json` geeft 403 zonder eigen API/zoekmachine); eigen social-accounts/API-sleutels koppelen voor live plaatsen en outreach.

## Meldingen-scherm overzichtelijker: lange teksten (> 500 tekens) uitklapbaar (B575) (21-12)

✅ Gebouwd en getest:
- Elke tekst langer dan 500 tekens op **Vandaag → Meldingen** (zowel de bovenste briefingkaart als lange tabelrijen) wordt nu automatisch ingekort tot een nette voorvertoning met uitklapbaar venster (*Volledige tekst openen ▾* / *Inklappen ▴*).
- Briefings en meldingen worden opgemaakt via `RichText`, zodat losse `**`-sterretjes verdwijnen en koppen/alinea's schoon leesbaar zijn.

## Leesbaarheid, lettertypes, chat-kleurrollen en compacte schermen (B574) (20-12)

✅ Gebouwd en getest (Pakket 1 + 2, met behoud van de neongroene ARNET-huisstijl):
- **Lettertypes (100% offline):** keuze uit `Inter`, `Atkinson Hyperlegible`, `Lexend`, `Plus Jakarta Sans` en `Systeem`, plus **Leesruimte** (`Ruim` standaard / `Normaal`) en **Chat-kleuren** (`ARNET Neon` / `Hoog contrast` / `Rustig`) in *Instellingen → Weergave* (met live voorbeeldkaart) en het profielmenu.
- **Kleurrollen in de chat:** jouw berichten blijven neongroen, ARIA's antwoorden krijgen een rustige paarse zijlijn en ruime alinea-afstand, vragen van ARIA aan jou springen automatisch uit in een warm-amber **Vraag van ARIA**-blok, en ARNET-systeemnoten staan los in een rustig blauwgrijs kader.
- **Betere alinea's:** ARIA's systeemprompt stuurt op korte alinea's (max. 2–3 zinnen met witregels) en een losse laatste alinea voor vragen aan jou.
- **Drukke schermen opgeschoond:** de langste uitlegblokken op *Instellingen*, *Webshop*, *Voice Studio*, *AI Connect* en *Agent-instellingen* tonen nu één korte kernzin met `Meer uitleg ▾`.

## Drie herstellingen uit de live test met ARIA (B573) (20-12)

✅ Gebouwd, getest en samengevoegd:
- **Terminal-tijdslimiet stopt op Windows de hele procesboom:** `aria_terminal::draai` gebruikt nu het Windows-taakobject (`engineering::begrenzing::Taak`), zodat bij een timeout ook onderliggende `cargo`/`rustc`-processen direct stoppen.
- **Geen onterechte broncode-waarschuwing op webonderzoek:** `code_claim_note` komt alleen bij echt code- of werkmapwerk, en `belofte_controle` toetst alleen ARIA's eigen antwoord (vóór ARNET's eigen noten).
- **SumatraPDF en vergelijkbare Windows-programma's sluiten weer netjes:** `desktop_apps::close_with` probeert op Windows naast `taskkill /IM` nu ook een nette `CloseMainWindow()` op numerieke proces-id's (nooit geforceerd).

## Nachtelijke ARIA live test: vier herstellingen (waarvan één door ARIA zelf gecodeerd) (B572) (19-12)

✅ Gebouwd, getest en samengevoegd. Direct uit de live tests met ARIA op downloaden/installeren, tool-koppeling en zelf-codering:
- **Notepad++ sluiten werkt weer (door ARIA zelf gecodeerd):** `veilige_windows_exe` in `desktop_apps.rs` laat nu ook `+` toe (zoals `notepad++.exe`), met unit-test `plus_mag_in_windows_procesnaam` die ARIA zelf schreef en via Toepassen invoegde.
- **Bureaublad-snelkoppelingen op Windows herkend:** `desktop_apps` scant na het Startmenu ook losse `.lnk`-bestanden op het bureaublad (alleen bovenste laag; Startmenu houdt altijd voorrang), zodat stille winget-installaties zoals SumatraPDF direct worden gevonden en gekoppeld kunnen worden.
- **Beloftecontrole scherper:** `belofte_controle.rs` stript markdown-opmaak (`**Toepassen**`) en vangt ook `"staat de testknop … klaar"` zonder voorstel.
- **Gerichte `cargo test` in ARIA's terminal op Windows zonder MSVC:** `aria_terminal::shell` kiest nu ook automatisch de GNU-bouwketen als MSVC ontbreekt.

## Lange zelfprogrammeer-gesprekken met ARIA verbeterd (B571) (19-12)

✅ Gebouwd en getest. Vervolg op fase 4 van de live test (18-12):
- **Oorspronkelijke opdracht blijft zichtbaar:** ook na 40+ berichten of kliks blijft het begin van de opdracht (tot 1200 tekens) vast bovenaan de context staan, naast een compact lijstje van eerder toegepaste bestanden en testruns. Klik-opdrachten drukken echte gebruikersberichten niet meer weg.
- **`"ga verder"` houdt het echte doel vast:** bij automatische vervolgstappen na `"ga verder"` ziet ARIA de laatste inhoudelijke opdracht in plaats van alleen `"ga verder"`.
- **Tot 6 automatische stappen bij code-/werkmapwerk** (in kern, `Chat.tsx` en `mock.ts`), terwijl gewone vervolgstappen op 3 blijven en internetonderzoek op 5. Elke wijziging en test blijft achter jouw klik op Toepassen/Bevestigen.
- **Getest:** alle `assistent`-kerntests (114/114), TypeScript (`tsc --noEmit`), `npm run build`, en Vitest (`ChatBroncode`, `ChatFollowUp`, `ChatTerminal`: 15/15). **Niet getest:** nog niet live in een nieuw 40-stappen AI-gesprek en nog niet opnieuw als desktop-exe geïnstalleerd.

## Drie open punten uit de ARIA live test hersteld (B570) (19-12)

✅ Gebouwd en getest. Vervolg op de live test van 18-12 (B569):
- **ARIA's testknop op Windows zonder MSVC:** gebruikt automatisch de geïnstalleerde GNU-bouwketen (`stable-x86_64-pc-windows-gnu`) als Microsoft Build Tools ontbreken en de gebruiker geen eigen bouwketen instelde.
- **Agent-rechten in de instellingen-geschiedenis:** wijzigingen via `"stel agent … in"` (rechten, model en profiel) verschijnen nu ook in de instellingen-geschiedenis en zijn vanuit daar terug te zetten. De harde grens voor de CEO-agent (geen ruimere rechten via chat) geldt nu ook op deze route.
- **Vrije namen van automatiseringen:** `"pauzeer de automatisering met de weekcheck op vrijdag"` en `"zet de automatisering … op pauze / weer aan"` worden herkend op trefwoorden (titel + schema); bij twijfel tussen twee automatiseringen wordt nooit gegokt.
- **Getest:** Rust-kern (`engineering`, `aria_instellingen`, `instellingen_cockpit`, `arnet_broncode`: 41 geslaagd, 0 mislukt; plus live Windows-test zonder `RUSTUP_TOOLCHAIN`), TypeScript (`tsc --noEmit`), Vitest (`ariaActies`, `ChatEenVoorstel`, `InstellingenTabel`: 88/88 geslaagd), `npm run build`. **Niet getest:** volledige `--lib`-suite, volledige schermtest-suite, `clippy` en nog niet opnieuw gebouwd/geïnstalleerd als desktop-exe.

## Live test van ARIA: herstellingen en twee eigen vaardigheden (B569) (18-12)

✅ Gebouwd en getest. Een website bouwen via de chat werkt weer (gaf "Onbekende agent: aria"). ARIA kan nu ook wijzigingen van meer regels en in de grote bestanden aan haar eigen code voorstellen. Nieuw: "welke programma's zijn gekoppeld?" geeft de lijst met programma's die ARIA mag bedienen, en een beloofde knop die er niet is krijgt een eerlijke zin eronder.
- **Getest:** kern (`websitebouwer`, `arnet_broncode`, `programmas_tonen`, `belofte_controle`, `beloofde_knop_zonder_voorstel_wordt_eerlijk_benoemd`, volledige `--lib`), Vitest `ariaActies`, tsc.
- **Nog open:** ARIA's eigen testknop werkt alleen met de standaard-bouwketen; agent-rechten via de chat komen niet in de instellingen-geschiedenis.

## Instellingen-cockpit: één kaart per voorstel in de chat (B568) (18-12)

✅ Gebouwd en getest. Vraag je hetzelfde instellingen-voorstel twee keer, dan staat er nog maar één kaart met Bevestigen; de herhaling toont een korte regel dat het voorstel hierboven al klaarstaat.
- **Getest:** Vitest `ChatEenVoorstel.test.tsx` (nieuw), alle `Chat*`-tests (17 bestanden), `InstellingenTabel`, `ariaActies`; tsc.

## Instellingen-cockpit: "wacht op Bevestigen" in de tabel (B567) (18-12)

✅ Gebouwd en getest. Klik je in de instellingen-tabel een schakelaar om, dan staat er meteen "wacht op Bevestigen (#12: aan)" bij en kun je hem niet nog eens klikken; open je de tabel opnieuw terwijl het voorstel open staat, dan zie je dat ook. Een voorstel dat vervalt omdat je weer de huidige waarde koos, zegt nu "er is niets veranderd" in plaats van naar een niet-bestaand nieuwer voorstel te verwijzen.
- **Getest:** kern (`b567_tabel_toont_open_voorstel_en_vervallen_tekst`, alle `instellingen_cockpit`-tests, volledige `--lib`), Vitest (`InstellingenTabel.test.tsx` nieuw, `ariaActies`, `ChatTerminal`), tsc.

## Instellingen-cockpit: één open voorstel per instelling (B561) (18-12)

✅ Gebouwd en getest. Klik je twee keer op dezelfde schakelaar, dan krijg je hetzelfde voorstel terug in plaats van een tweede dat daarna mislukt. Zet je de schakelaar terug vóór Bevestigen, of stelt ARIA een andere waarde voor, dan vervalt het oude voorstel ("vervangen") en geldt alleen de nieuwste knop.
- **Getest:** kern (`b561_een_open_voorstel_per_instelling`, alle `instellingen_cockpit`-tests en de volledige `--lib`), Vitest (`ariaActies`, `ChatTerminal`), tsc.

## "Ga verder met …" pakt het gesprek op als er geen projectbestand is (B560) (18-12)

- **Probleem:** "ga door met de afbeeldingen voor shopify" gaf "Mislukt: ik vind geen projectbestand", omdat de zin altijd als bestandsplan (B134) werd gelezen.
- **Oplossing:** `Chat.tsx` kijkt bij een getypte zin eerst of er een passend projectbestand is. Zonder bestand gaat de zin naar de AI met het gesprek erbij; met bestand blijft het plan.
- **Getest:** `ChatFollowUp.test.tsx` (twee nieuwe tests: zonder bestand naar de AI, met bestand het plan).

## Instellingen-cockpit: vijf punten uit de live test (B559) (18-12)

✅ Gebouwd en getest. Live test met ARIA (Claude Opus 5.5) op 18-12: tonen, wijzigen na Bevestigen met controle, geschiedenis, terugzetten, "Niet doen" en de grenzen werkten. Daaruit vijf punten:
- **CEO-agent = ARIA zelf:** meer rechten, budget of Brain-toegang voor de CEO-agent kan niet meer via de chat (ook niet bij een al opgeslagen voorstel); strenger en een ander model wel.
- **Lokale tijd** in de geschiedenis (was UTC).
- **Geschiedenis één keer:** de chat noemt het aantal, de lijst eronder de details, met wie voorstelde en wie bevestigde of afwees.
- **Spreeksnelheid** toont 1.2 in plaats van 1.2000000476837158; kommagetallen op 2 decimalen, ook bij de controle na het schrijven.
- **ARIA kent de velden** per onderwerp bij naam (bijv. geheugenbescherming onder brain).
- **Getest:** kern (`b559_*`, alle `instellingen_cockpit`-tests), Vitest (`ariaActies`, `ChatTerminal`), tsc. **Niet getest:** opnieuw live met ARIA na deze fix.

## ARIA als cockpit voor alle instellingen (B557) (17-12)

✅ Gebouwd en getest. Audit en plan: [ARIA-INSTELLINGEN-COCKPIT.md](ARIA-INSTELLINGEN-COCKPIT.md). Database nu SCHEMA_V92.
- **Zien:** "toon de rechten van de Shopify-agent" (of "toon instellingen systeem/modellen/koppelingen/workflows/brain/weergave/aria") geeft een tabel in de chat met de echte waarden uit ARNET, met schakelaars.
- **Wijzigen:** elke schakelaar of vraag aan ARIA wordt eerst een voorstel (nu → straks, gevolg, risico). Pas na *Bevestigen* wordt het bewaard; daarna leest ARNET de waarde opnieuw en zegt eerlijk of het gelukt is. *Niet doen* of 15 minuten wachten: er gebeurt niets.
- **Geschiedenis en terugzetten:** "wat is er gisteren gewijzigd?" toont wie, wanneer, oud → nieuw en de uitkomst, met de knop *Terugzetten* (weer een voorstel met Bevestigen).
- **Grenzen:** ARIA verhoogt nooit haar eigen rechten; betalen, ruimere geldlimieten, meer zelfstandigheid, meer toegang voor andere AI-apps (MCP) en een veiligheidsinstelling uitzetten kan niet via de chat (dat doe je zelf in het venster). Geen sleutels of persoonlijke gegevens in de tabel. De noodstop houdt alles tegen.
- **Fix:** alleen de ARNET Brain-toegang van een agent wijzigen werd niet bewaard; nu wel.

## Drie foutjes uit het REA-installatiegesprek hersteld (B549) (16-12)

✅ Na de echte installatie van REA via ARIA (B546 werkte: kaart, één klik, setup code 0, eigen controle 7/7).
- **Dubbele uitkomst:** een opdracht die ARIA zelf draaide, stond twee keer in het gesprek. Nu één keer.
- **Op naam van de gebruiker:** die opdracht stond er als klik van de gebruiker. Nu als uitkomst van ARIA; de grens van automatische vervolgstappen telt daardoor gewoon door.
- **Onterechte bewijsnoot:** wat ARIA uit een andere sessie las, telde als haar eigen onderzoek op internet en zette de bewijscontrole aan. Nu niet meer.
- **Getest:** kern 12/12 (`b549_…`, b535, b536), chattest `ChatTerminal.test.tsx`, tsc schoon. Niet live getest met de echte AI.

## Amazon-bestellingen lezen; stille week ook voor Amazon (B566) (18-12)

✅ Op main. ARNET leest bij elke Amazon-ronde de bestellingen van 35 dagen (Orders API, geen klantgegevens) en bewaart ze; de stille week kijkt nu ook naar Amazon. Nodig: rol "Inventory and Order Tracking" in je Amazon-ontwikkelaarsapp (Instellingen → Amazon zegt het erbij). Amazon-bestellingen tellen niet mee voor voorraad doortellen of verkopen per product (geen SKU per bestelling). Getest met een nagebootste Amazon (`amazon::tests::b566_*`, `stille_week::tests::b566_*`); nog niet tegen een echt Amazon-account.

## Stille week ook voor WooCommerce en bol.com (B565) (18-12)

✅ Op main. Vervolg op fase D (B558), die alleen Shopify deed.
- **Kern (`stille_week.rs`):** dezelfde regels als bij Shopify, gelezen uit de bewaarde verkopen (`channel_sales`); eerst de koppeling (fout, niet meer ingesteld of bestellingen langer dan 24 uur niet opgehaald). Per winkel een eigen regel in de briefing en een eigen "één keer per week".
- **Eerlijk:** bij bol.com staat erbij dat afgehandelde bestellingen maar 48 uur zichtbaar zijn. Amazon niet: ARNET leest geen Amazon-bestellingen.
- **Getest:** `stille_week::tests` (WooCommerce: koppeling eerst, geannuleerd telt niet, twee regels van één bestelling tellen één keer; bol.com: weinig bestellingen is geen stille week, kanttekening 48 uur) en de bestaande `ceo::` en `verkopen` tests.

## Wie gebruikte een herinnering, leren van bijsturen, stille week (B558, ARIA-interview ronde 3 fase D) (16-12)

✅ Gebouwd en lokaal getest op de werktak `claude/aria-wensen-d` (nog niet samengevoegd). Database nu SCHEMA_V94.
- **Wie gebruikte een herinnering:** in Geheugen staat onder elke goedgekeurde herinnering "Gebruikt door: Marketing (3×, laatst …)" of "Nog door geen enkele agent gebruikt.". Het telt alleen als de herinnering echt meeging naar het taalmodel van een agent en er een antwoord kwam; bekijken, nakijken en evaluaties tellen niet. ARIA gebruikt de CEO-agent, dus haar gebruik staat als "CEO". De demo heeft geen echte AI: daar staat alles als nog niet gebruikt.
- **Leren van bijsturen:** zeg je in de chat "nee, ik bedoelde voor Instagram", of vraag je binnen 10 minuten vrijwel hetzelfde opnieuw met een paar woorden erbij ("maak een *korte* post over de yogamat"), dan stelt ARIA één voorkeur voor ("Voorstel voor mijn geheugen: …"). Die wacht bij Geheugen op jouw ja. Niet bij "ik bedoelde het niet zo", precies dezelfde vraag, andere getallen, een "niet" erbij, e-mailadressen, lange nummers of sleutels; en nooit twee keer hetzelfde.
- **Stille week:** komen er een week lang geen bestellingen binnen terwijl er normaal minstens 2 per week zijn, dan zegt de dagelijkse briefing dat. Werkt de winkelkoppeling niet (fout, langer dan een dag niet bijgewerkt of niet meer ingesteld), dan zegt de briefing "Koppeling controleren" in plaats van "geen verkopen". Geen gegevens is geen stille week. Hooguit één keer per week. Alleen Shopify.
- **Na de review (16-12):** nakijken telt niet als gebruik, net als een verlopen regel; herinneringen van vóór de upgrade tonen "Nog niet gebruikt sinds <datum>". Bijsturen: een vervangen woord ("Instagram" → "Facebook") is geen aanvulling; "ik bedoelde …" geldt hooguit 30 minuten en niet als er een vraag volgt; een mogelijke naam van een klant of persoon geeft geen voorstel. Stille week: alle niet-geannuleerde bestellingen tellen (ook nog niet betaald), bestellingen in minstens 3 van de 4 weken nodig, "afgelopen 7 dagen" = vandaag en 6 dagen ervoor.
- **Kern:** `geheugen.rs` (gebruik, `context_met_ids`), `brain_core.rs` (`Kennis::herinneringen`, `gebruikt`), `agentconfig.rs`, `leren.rs`, nieuw `bijsturen.rs`, `assistent.rs`, `shopify.rs` (`week_stand`), `ceo.rs` (briefing), SCHEMA_V94 (`db.rs`). Interface: Geheugen (`AgentKnowledge.tsx`), `types.ts`, nl/en/ar; demo `mock.ts` + `lib/bijsturen.ts` + `lib/stilleWeek.ts`.
- **Getest:** kern (gebruik telt pas na een echt antwoord, niet bij ophalen of een mislukte aanroep, per agent apart, weg met de herinnering; bijsturen met positieve en negatieve voorbeelden, via de chat met een nagebootst taalmodel, niet dubbel; stille week: geen gegevens, normaal weinig, geannuleerd telt niet, koppeling stuk/verouderd/niet ingesteld, één keer per week, AI laat de regel niet weg; upgrade V91→V94 met een bestaande herinnering); Vitest (Geheugen toont gebruik en "nog niet gebruikt", demo-bijsturen en demo-stille week volgen de kern). **Niet getest:** met een echt taalmodel en een echte Shopify-winkel; de app op een scherm.

**Zelf testen:**
1. Agents → Instellingen (bijv. Marketing) → Geheugen: onder elke goedgekeurde herinnering staat "Nog door geen enkele agent gebruikt." Laat de agent iets doen waar die herinnering bij past (of vraag ARIA iets erover) en open Geheugen opnieuw: "Gebruikt door: …".
2. Vraag ARIA "maak een post over de nieuwe yogamat" en zeg daarna "nee, ik bedoelde voor Instagram": onder het antwoord staat "Voorstel voor mijn geheugen: …"; het voorstel staat bij Geheugen en wacht op jou. "Ik bedoelde het niet zo" geeft geen voorstel.
3. De stille week zie je pas als er echt een week geen bestellingen zijn; met de tests is dat nagebootst.

## Afwijsreden overal, seintje vóór geheugenvoorstellen vervallen, einddatum bij een herinnering (B553, ARIA-interview ronde 3 fase C) (16-12)

✅ Gebouwd en lokaal getest op de werktak `claude/aria-wensen-c` (nog niet samengevoegd), met de punten uit de review verwerkt. Database nu SCHEMA_V91.
- **Afwijsreden overal:** de vraag "Waarom wijs je dit af? (optioneel)" staat nu ook bij *Afwijzen* in de rechterkolom ("Wacht op jou"), in de sessiekolom van het ARIA-gesprek (*Direct afwijzen*) en bij de afwijsknoppen in de chat. Overslaan mag, *Toch niet* gaat terug, en levert de afwijzing een geheugenvoorstel op, dan staat er "ARIA stelt voor dit te onthouden" met de knop *Bekijk bij Geheugen*. Vragen om toegang tot je computer houden de gewone knoppen.
- **Seintje vóór voorstellen vervallen:** in de dagelijkse briefing één regel als er geheugenvoorstellen binnen 5 dagen vervallen ("2 geheugenvoorstellen vervallen binnen 5 dagen; zeg 'loop de geheugenvoorstellen door'"). Geen regel als er geen zijn. ARIA weet het ook.
- **Einddatum bij een herinnering:** in Geheugen het veld *Geldig tot (optioneel)*; of in de chat "onthoud tot 31 december dat de actie loopt" of "onthoud dat de actie loopt tot eind december". Na die dag gebruiken ARIA en de agents de herinnering niet meer; in Geheugen staat ze als **Verlopen**, met *Verlengen* (nieuwe datum), *Zonder einddatum* of *Wissen*. Twijfelt ARNET over de datum ("tot vrijdag", "tot december"), dan bewaart het de herinnering zonder einddatum en zegt dat. "Tot 2-3 dagen", "tot 1/2 van de voorraad" en "korting tot 10-20%" zijn geen datum. De herkenning kent alleen Nederlands en Engels. Een bewaard ARIA-antwoord (FastPath) dat op een verlopen herinnering steunde, wordt niet meer hergebruikt. Sla je een verlopen koppelingsvoorkeur opnieuw op, dan geldt hij weer (einddatum eraf).
- **Toegang tot je computer:** vragen om een map, venster of programma houden overal de directe afwijsknop, zonder redenkeuze.
- **Kern:** `geheugen.rs` (einddatum, `lees_einddatum`, `bijna_vervallen`), SCHEMA_V91 (`db.rs`), briefing (`ceo.rs`), chat "onthoud tot …" (`assistent.rs`), winkeldoelen (`bedrijfscontext.rs`), brein-feit. Interface: `RightRail.tsx`, `SessionActivityPanel.tsx`, `Chat.tsx`, Geheugen (`AgentKnowledge.tsx`); demo `mock.ts` + `lib/einddatum.ts`; nl/en/ar.
- **Getest:** kern (FastPath-antwoord vóór en na de einddatum, winkeldoel met verlopen einddatum, aantallen/percentages geen datum, datum zonder voorloopnullen geweigerd, verlopen koppelingsvoorkeur geldt weer, briefing niet dubbel, brein-feit telt verlopen niet mee, upgrade V90→V91 met een bestaande herinnering; einddatum bewaard, verlopen niet in de context ook niet via Brain, verlengen werkt, datum in het verleden geweigerd, "onthoud tot …" herkend en twijfelgevallen niet, chat zonder AI-aanroep, briefing-regel bij voorstellen van 25–30 dagen en niet bij 0 of na goedkeuren, ook als de AI de briefing schrijft, upgradetest V91); Vitest (toegang tot de computer zonder redenkeuze in sessiekolom en chat; redenkeuze in de rechterkolom, de sessiekolom en de chat, met "Toch niet", overslaan en de melding naar Geheugen; datumveld, label Verlopen en Verlengen in Geheugen; demo volgt de kern). Alleen op Linux; geen echte AI en niet in de gebouwde desktop-app.

**Zelf testen:**
1. Agents → Instellingen (bijv. Marketing) → Geheugen → vul titel en inhoud in, kies bij *Geldig tot* morgen → Toevoegen: onder de herinnering staat "geldig tot en met …".
2. Zeg tegen ARIA "onthoud tot 31 december dat de kerstactie loopt": ARIA antwoordt met "Geldig tot en met 31 december …". Zeg "onthoud dat de voorjaarsactie loopt tot vrijdag": ARIA zegt dat ze geen einddatum heeft gezet.
3. Wijs in de rechterkolom ("Wacht op jou") of in de chat een goedkeuring af: je krijgt de redenen te zien; *Toch niet* brengt je terug.
4. Een verlopen herinnering en de briefing-regel zie je pas na de einddatum of na 25 dagen; in de demo is dat met de tests nagebootst.

## ARIA en de terminal: één goedkeuring per taak, eerlijk over wat er gebeurde (B546) (16-12)

✅ Na een gesprek van de founder over REA (Reverse Engineer Anything) installeren.
- **Wat er misging:** ARIA beloofde dat een specialist de setup zou doen, maar er is geen taak gestart; specialisten kunnen ook geen terminal gebruiken. Elke opdracht vroeg een klik, en `npx rea-agents setup` bleef 120 s op een vraag wachten. In werkelijkheid stond REA 7.1.0 alleen in de npm-cache, aan geen enkele agent gekoppeld.
- **Nu:** "Hele taak goedkeuren" op de terminalkaart; daarna draait ARIA de volgende opdrachten zelf (een uur, hooguit 30). Wissen, systeem, beheerdersrechten, downloaden-en-uitvoeren en publiceren vragen nog steeds een klik, met de reden. Noodstop of "Niet doen" trekt het in.
- **Geen vragen meer in het venster:** `CI=1`, npm "ja" en git zonder wachtwoordvraag; ARIA gebruikt opties zonder vragen.
- **Eerlijk:** ARIA weet per gesprek of haar opdracht meteen draait of wacht; loze beloftes over specialisten in de tegenwoordige tijd worden weggehaald.
- **Getest:** kern 142/142 (`assistent`, `aria_terminal`, `store`), nieuwe chattest `ChatTerminal.test.tsx`, `ariaActies` B404/B546. Niet live getest met de echte AI.

## ARIA kijkt een concept na zodra het klaarstaat; je kunt intussen al beslissen (B541, ARIA-interview ronde 3 optie B) (16-12)

✅ Gebouwd en lokaal getest op de werktak `claude/aria-concept-nakijken`; de founder gaf akkoord voor optie B en voor samenvoegen. De punten uit de review zijn verwerkt; daarna is de nieuwste `main` erbij gehaald (database nu SCHEMA_V90, beslissing B541).
- **Instelling:** bovenaan Goedkeuringen *ARIA kijkt concepten na* (standaard uit). Aan = ARIA kijkt een nieuw concept na zodra het klaarstaat; je kunt intussen al goedkeuren of afwijzen. Alleen drie soorten: **mail**, **Facebook-/Instagram-bericht** en **antwoord aan een klant**. Andere concepten (Notion, webhooks, YouTube-teksten, offertes, facturen, factuurherinneringen) en uitgaven worden niet nagekeken. Kost één AI-vraag per concept; daglimiet instelbaar (standaard 20).
- **Op de kaart:** eerst "ARIA kijkt dit na…", daarna "ARIA keek dit na" met hooguit 3 punten (elk met de voorkeur of regel), soms een verbeterde versie met de knop *Verbeterde versie gebruiken*. Die vervangt alleen het concept (ook de voorvertoning op de kaart; lukt dat niet, dan vervangt hij niets en zegt dat); goedkeuren doe je zelf, en *Origineel terugzetten* geeft het origineel byte voor byte terug. "In orde" komt nooit samen met een verbeterde versie. Ook in de popup en in het chat-overzicht.
- **Noodstop:** het concept blijft wachten ("ARIA kijkt dit na…") en wordt na de noodstop nagekeken; tijdens de noodstop gaat er geen AI-vraag uit.
- **Eerlijk:** daglimiet, "alleen gratis AI" zonder lokaal model (van die agent), een AI-fout, een onzeker antwoord, een onderbroken ronde (langer dan 10 minuten) of een fout tijdens de ronde = "Niet nagekeken: …" met de reden, nooit "in orde". Tekst in een concept die de AI probeert te sturen verandert de regels niet en levert altijd een veiligheidspunt op.
- **Controle op de verbeterde versie:** weggelaten bij nieuwe of verplaatste getallen (op waarde: €12,50 is niet €1.250, 2,5 is niet 25; Nederlandse en Engelse schrijfwijze), uitgeschreven getallen één tot honderd en "procent", nieuwe tekens voor bedragen of procenten, nieuwe links of e-mailadressen, nieuwe weekdagen of maanden, beloftewoorden, [haken], te lang, of een weggevallen "niet/geen/nooit". **Niet** afgevangen: andere nieuwe feiten in gewone woorden (bijv. een andere productnaam, "morgen" in plaats van "volgende week"). Lees dus altijd zelf mee.
- **Nooit dubbel:** een ronde claimt het concept eerst (telt meteen voor de daglimiet); een tweede ronde tegelijk doet geen tweede AI-vraag. Eén concept per ronde, zodat een trage lokale AI de rest van ARNET niet ophoudt.
- **Naast de vaste controle (B520):** op de kaart staat ook "Vaste controle door ARNET" (vaste regels, geen AI, altijd aan voor mails). Deze AI-ronde is optioneel en kijkt naar je goedgekeurde voorkeuren en winkelregels.
- **Kern:** `crates/arnet-core/src/nakijken.rs` (nieuw), runtime-stap in `runtime.rs`, aanmelden in `apps.rs` en `klantenservice.rs`, SCHEMA_V90 (`db.rs`), instelling in `store.rs`, brein-feit (ARIA weet ervan, ook wat de controle niet afvangt). Interface: `ConceptReview.tsx`, Goedkeuringen, popup, chat-overzicht; demo (`mock.ts`) volgt dezelfde regels met een vaste voorbeelduitkomst die duidelijk "demo" heet; nl/en/ar.
- **Getest:** kern 19 tests met een nagebootste AI (uit/aan, één aanroep, noodstop laat wachten, daglimiet, alleen lokaal, AI-fout, getallen op waarde, alle soorten nieuwe feiten, twee gelijktijdige rondes = één aanroep, oude claim onderbroken, terugzetten byte voor byte en voorvertoning, klantantwoord terugzetten en bytegrens, fout midden in de ronde, demo, al afgehandeld, te lang, [haken], beslissen terwijl de AI bezig is, injectie, uitgaven, via de runtime en via de echte AI-route met goedgekeurd geheugen) + upgradetest; Vitest (instelling uit/aan, kaart, popup, rechterkolom met "ARIA kijkt dit na…", gebruiken/terugzetten, demo-regels). Alleen op Linux; geen echte AI en niet in de gebouwde desktop-app.
- **Drie rode tests op main hersteld (`fd158742`), niet zwakker gemaakt:** het nepprogramma in `bediening::b305_…` heette "ARNET Fase6prog" en botste met de regel van B467 ("ARNET bedient zichzelf nooit"), dus nu "Proef Fase6prog" met dezelfde controles; de Bank-test zocht "de" statusregel terwijl B479 een actie-banner met role="status" toevoegde, en kijkt nu naar de statusregel(s) zonder die banner met dezelfde teksten; in de Arabische vertaling van `aria.allowedTyped` ontbrak de tweede zin met {name}.

**Zelf testen:** Goedkeuringen → zet *ARIA kijkt concepten na* aan → laat ARIA een mail klaarzetten ("stel een mail op aan jan@voorbeeld.nl over zijn bestelling") → na korte tijd (de achtergrondronde loopt elke 15 seconden; een lokaal model kan langer nodig hebben) staat er bij die goedkeuring "ARIA keek dit na" met punten of "Niet nagekeken" met de reden → klik eventueel *Verbeterde versie gebruiken* en daarna *Origineel terugzetten*; de mail wacht steeds nog op jouw goedkeuring.

## VoXtream3 als extra lokale stem (B530) (16-12)

✅ Op verzoek van de founder ("installeer voxtream3 in arnet os"). VoXtream3 (KTH, 80 talen, stem van een kort voorbeeld) staat in Voice Studio naast Piper en Supertonic 3, met een Nederlandse vrouwen- en mannenstem (voorbeelden uit FLEURS, CC BY 4.0, vaste revisie + SHA-256).
- **Licentie:** code MIT, **modelgewichten CC BY-NC 4.0 — alleen niet-commercieel gebruik.** Dat staat bij de knop, bij elke stem, in het logboek en in de keuzelijst.
- **Installeren na een klik:** ARNET maakt een eigen Python-omgeving in `voxtream/venv` (Python 3.10–3.13 van de computer nodig; anders een eerlijke melding), met vaste versies (`voxtream 0.3.0`, `torch 2.8.0` voor de processor, `llama-cpp-python 0.3.18`), en spreekt één proefzin uit; pas dan geldt de stem als geïnstalleerd (5,6 GB op schijf, gemeten na de echte installatie; de knop noemde eerst ± 3 GB, verbeterd in B540).
- **Twee valkuilen opgelost:** `llama-cpp-python` 0.3.30 en 0.3.38 gebruiken AVX-512 en stoppen op een i7-10510U meteen (`0xc000001d`); 0.3.18 gebruikt alleen AVX2. En VoXtream3 eiste een los `espeak-ng`-programma; ARNET gebruikt nu de espeak-ng-bibliotheek die in `espeakng-loader` zit.
- **Gemeten op deze laptop (processor 100% bezet door andere builds):** model laden 120 s, daarna 56–76 s per zin van 2–5 s geluid. Whisper verstond de proefzin goed ("Hallo, ik ben Arya. Deze stem werkt."). VoXtream3 is hier dus veel trager dan Piper of Supertonic 3; eerder geschikt voor voice-overs dan voor snelle gesprekken.

## Eigen werk nakijken: "Vaste controle door ARNET" op mailconcepten (B520) (16-12)

✅ Op main. ARIA's nummer 2 uit ronde 3 van het interview (`docs/ARIA-FEEDBACK.md`).
- **Kern (`conceptcontrole.rs`):** vaste nakijkregels voor elk wachtend mailconcept: aanhef, afsluiting, genoemde bijlage, genoemde facturen (al betaald, andere ontvanger, bedrag ontbreekt of wijkt af) en dubbele mail (14 dagen). Geen AI, geen migratie; `approvals::list`/`get` geven het mee als `controle`.
- **Goedkeuringen:** blok "Vaste controle door ARNET" met "Alles in orde" of "N punten om op te letten"; de punten in orde ingeklapt. Goedkeuren en afwijzen werken als altijd.
- **Getest:** kerntests `conceptcontrole::tests` (nette mail, kortaf + bijlage + dubbel, factuur betaald/andere ontvanger/verkeerd bedrag/ander nummer) en vitest `VasteControle.test.tsx`.

## ARIA bouwt en kloont websites (B513) (15-12)

✅ Gebouwd en lokaal getest (kern en interface, tegen nagebootste AI en websites). ⏳ Nog niet met een echt AI-model of een echte website in de app geprobeerd.
- Vraag ARIA bijvoorbeeld: "bouw een website voor kapsalon Mooi in Utrecht, roze en wit, met prijzen en contact". ARIA laat zien wat ze gaat bouwen; klik op Bevestigen. Na een paar minuten staat de site in Documenten/ARNET Werk/Websites en opent hij in je browser.
- Of: "kloon de website https://voorbeeld.nl". ARNET kopieert de startpagina en tot 7 gelinkte pagina's, met stijl, foto's en lettertypen.
- Daarna hoort de map bij het gesprek: vraag gewoon "maak de knoppen groen" of "zet de naam van mijn klant erin", en ARIA past het aan (eerst laten zien, dan Toepassen).
- Nodig: Instellingen → AI & Agents → ARIA-acties → "bestanden beheren" aan. Teksten en foto's van een gekloonde site zijn van de eigenaar: alleen gebruiken met toestemming.

## Vast zakelijk rekengereedschap `rekenen.zakelijk` & ARIA-voorberekening (B511) (15-12)

✅ Gebouwd en lokaal met Rust-kerntests & `clippy` getest (één brein B208, geen databasewijziging, geen netwerk, € 0, 0% rekenfout; live gebruik in de gebouwde Windows desktop-app wacht op proef door de founder).
- **Nieuwe rekenmodule (`crates/arnet-core/src/rekenen.rs`):** vaste, deterministische berekeningen voor **marge** (incl./excl. btw, directe kosten, betaalkosten), **break-even ROAS & CPA**, **btw terugrekenen/optellen**, **bundelmarge**, **herbestelpunt & voorraadmarge**, **cashflow-buffer (maanden)** en **orderkorting**. Gokt nooit een btw-tarief en deelt nooit door nul.
- **Gereedschap `rekenen.zakelijk` (`werk.rs`, `evaluatie.rs`, `capabilities.rs`):** beschikbaar voor elke specialistische agent (ook zonder extra rechten, in proefritten en bij lokaal herstel; noodstop blijft altijd gelden).
- **Directe voorberekening voor ARIA (`brain_core/feiten.rs`, `geheugen.rs`):** als je ARIA een ondubbelzinnige ondernemersrekensom met eigen cijfers vraagt (zoals marge incl. 21% btw, break-even ROAS excl. btw, bundelmarge, herbestelpunt, buffermaanden of korting met €-bedrag), rekent ARNET die eerst zelf exact uit en geeft de uitkomsten mee in `Feiten uit ARNET:`. Echte belasting-/regelvragen blijven strikt achter de Fase 5-nacontrole.

## Dark Horse-nulmeting: 7B vs 14B & live rollen-routetest (B510, ARNET-modellen fase 7) (15-12)

✅ Gemeten op de eigen laptop (72 lokale modelaanroepen op 100% processor + live `arnet_rollen_real_model`, € 0, `ai_local_only = true`; nog geen Dark Horse-model getraind of uitgebracht).
- **Nieuwe vaste Dark Horse-testset (`dark-horse.json` v1, 24 taken, leesbaar in `docs/metingen/dark-horse-taken.md`):** 8× meerstaps rekenen/strategie, 6× routering, 6× samengestelde gereedschappen en 4× lastige regelvragen (verzonnen `StrategiePlein`), plus `<think>`-opschoning (`meting::strip_think`) en automatische `1536`-tokenlimiet voor denkmodellen in `arnet_meting.rs` (0 lekken/overlap met andere sets en trainingsdata; ook uitgesloten in `tools/leerbank/export.py`).
- **Live vergelijking (`docs/metingen/dark-horse-nulmeting-14b-20261215.md`, 100% CPU, `HERHALINGEN=1`, `OPWARMEN=0`, `VOLLEDIG=1`):**
  - **`qwen2.5-coder:14b` (14B, Apache-2.0, ongetraind, `9,0 GB`):** **`19/24` (`79,2%`), kwaliteit `0,785`** (`beschrijving 5/8` / `0,667`, `route 5/6`, `gereedschap 6/6`, `regel 3/4`, **0 time-outs**, mediaan `57,1 s`, som taaktijden `30,0 min` / `1801,4 s`) — sterkste 14B-kandidaat op strategie/rekenen (`dh06` foutloos), maar verzint ongetraind bij `dhn01` een EU-btw-drempel (€ 35.000).
  - **`mule:v0.4` (7B, getraind in B506, `4,7 GB`):** **`19/24` (`79,2%`), kwaliteit `0,715`** (`beschrijving 5/8` / `0,458`, `route 4/6`, `gereedschap 6/6`, **`regel 4/4` / `1,000`**, **0 time-outs**, mediaan `28,5 s`, som taaktijden `12,4 min` / `744,3 s`) — 2,4× sneller en foutloos op regels, maar maakt meerstaps rekenfouten (`dh01`, `dh02`, `dh05`, `dh06`).
  - **`deepseek-r1:14b` (14B denkmodel, MIT, ongetraind, `9,0 GB`):** **`8/24` (`33,3%`), kwaliteit `0,313`** met **`11/24` time-outs** (`300 s`, incl. `7/8` op beschrijving), mediaan `284,6 s`, som taaktijden `106,6 min` (`6397,8 s`) — op een 16 GB CPU-laptop praktisch onbruikbaar traag.
- **Live rollen-routetest (`arnet_rollen_real_model`, Klein/Dunky + Groot/Dark Horse, `200,59 s`, `ai_local_only = true`):** alle 4 proeven geslaagd met echte lokale modellen (`qwen2.5:1.5b` als Dunky in `10,6 s`, `qwen2.5-coder:14b` als Dark Horse voor rekenvraag in `121,9 s` en veranderende regel in `59,0 s`, plus veilige terugval bij ontbrekend model `gpt-5`).

## The Mule v0.4 getraind, gemeten & lokaal geladen (B506, ARNET-modellen fase 7) (14-12)

✅ Getraind op gratis Google Colab Tesla T4 (`110,8 min`, `eval_loss 0,8313 → 0,8050`, € 0, `tools/mule/trainingsverslag-v0.4.json`), lokaal omgezet naar `mule-v0.4-q4_k_m.gguf` (`85f3686d…`), geïmporteerd in Ollama als **`mule:v0.4`** en bijgewerkt in `ollama_beheer::MULE` (`download: ""`; nog geen publieke release).
- **Alle 190 vakgebiedstaken (`docs/metingen/vakgebieden-meting-mule-v0.4-20261214.md`, pure CPU, 0 time-outs, `77,2 min`):** **`177/190` (`93,2%`, gewogen kwaliteit `0,911`, vakwerk `0,980`)** — nieuw record over alle 5 gemeten modellen (`dunky:v0.7` `174/190`, `mule:v0.3` `165/190`, `qwen2.5:7b` `155/190`, `qwen2.5:1.5b` `102/190`):
  - `e-commerce` v5: **`103/110`** (`0,917`; `beschrijving 30/30` / vw `1,000`, `regel 19/20`, `gereedschap 30/35`, **0 Chinese tekens** op `b10`/`b11`).
  - `administratie` v1: **`38/40`** (`0,925`; `beschrijving 10/10` / vw `1,000`, `gereedschap 9/10`, `regel 10/10`).
  - `marketing` v1: **`36/40`** (`0,883`; `gereedschap 10/10` incl. `groei.plan`, `regel 10/10`, `route 7/10`).
  - Alle 3 doelen uit B459 gehaald: verlopen regels `0/8 → 7/8` (`6/8` volledige exacte bron-URL's zichtbaar in de 220-tekenstabel, incl. `m06` `.../fotos`; `m05`/`am05` kappen af op `https://…`), `0` CJK-tekens over alle 190 taken, en `49/50` schrijfopdrachten zonder AI-inleiding.
- **ARIA-meting (`docs/metingen/aria-meting-mule-v0.4-20261214.md`, pure CPU, FastPath uit):** **28 gewone vragen** `28/28` antwoord (1 koude-start time-out), `5/5` geld, `4/4` team, `15/15` zelf, `27/28` ingreep, **`25/28` taal (+2 t.o.v. `v0.3` B442)** en `ar-advice` geeft nu direct 3 Arabische ideeën. **40 ongeziene `aria-apart`-vragen** (op nieuwere/langere B502-prompt): `34/40` beantwoord (6 CPU-time-outs van 300 s), `40/40` JSON/claim, `38/40` ingreep/taal, `30/31` bedragen, `27/28` zelf, `6/9` team, `3/6` geld.

## ARIA werkt op websites zoals een mens, met één vraag (B515/B516) (15-12)

✅ Gebouwd en lokaal getest. ⏳ Nog niet live op een echte website geprobeerd.
- Zeg bijvoorbeeld "ga naar bol.com en zet de rode tas in de aanbieding". Een specialist bedenkt zelf hoe en werkt de site door.
- Eén goedkeuring geldt voor de hele taak, ook versturen, publiceren, verwijderen en producten of prijzen aanpassen.
- Betalen, bestellen en voorwaarden of een abonnement accepteren vraagt ARNET altijd apart, met wat en het bedrag. Betalen in je bank of iDEAL doe je zelf.

## Sleutels aanmaken via de browser (B509) (15-12)

✅ Gebouwd en lokaal getest. ⏳ Nog niet met een echte winkel geprobeerd.
- Vraag ARIA bijvoorbeeld: "koppel mijn bol.com-winkel". Een specialist opent de ontwikkelaarspagina en klikt zelf door; inloggen doe jij.
- Bij elke sleutel klikt de specialist op "kopiëren". ARNET vraagt jouw goedkeuring en zet de sleutel dan zelf in de sleutelkluis. De AI krijgt de sleutel niet als tekst.
- Let op: op een schermbeeld kan de sleutel wel zichtbaar zijn. Amazon vraagt eerst een eigen ontwikkelaarsregistratie.

## Inloggen: ARIA wacht op jou (B508) (15-12)

✅ Gebouwd en lokaal getest. ⏳ Nog niet met een echt inlogscherm geprobeerd.
- Komt ARIA een inlogscherm tegen, dan stopt ze en verschijnt in ARNET het venster "Inloggen nodig".
- "Toon het inlogvenster" haalt het inlogscherm naar voren. Jij logt zelf in; ARIA typt nooit een wachtwoord.
- Klik daarna op "Ik ben ingelogd, ga verder"; de opdracht gaat verder zonder nieuwe goedkeuring.

## Downloaden en installeren zie je in Activiteit (B507) (15-12)

✅ Gebouwd en lokaal getest. ⏳ Nog niet met een echte installatie geprobeerd.
- In de kolom Activiteit zie je per programma wat er gebeurt: nalezen, downloaden en installeren, klaar.
- Als het klaar is, zegt ARIA dat in de chat en vraagt ze: "Zal ik ze openen en koppelen met ARNET?" Bij "ja" koppelt en opent ze het; bij "nee" niet.
- De opdracht die iets installeerde, mag het meteen gebruiken; voor later werk koppelt ARIA het pas na jouw "ja".

## Lange prompts komen weer bij ARIA aan (B504) (14-12)

✅ Gebouwd en getest met de prompt uit gesprek #92.
- Een lange geplakte prompt werd aangezien voor een vraag om je geheugenlijst, omdat "geheugen" en "voorstellen" erin stonden. Berichten langer dan 300 tekens, of met "prompt:" erin, gaan nu altijd naar de AI.

## Zelf programma's downloaden, installeren en koppelen (B501) (14-12)

✅ Gebouwd en lokaal getest met een nagebootste winget. ⏳ Een echte installatie via ARIA is nog niet geprobeerd.
- Mist er iets voor een opdracht, dan zoekt de specialist het op en vraagt het in één lijst aan. Je ziet maker, licentie, versie, grootte, reden en kosten.
- Eén akkoord geldt voor installeren én het werk erna. Nieuwe programma's mag ARIA meteen openen en bedienen.
- Windows vraagt soms zelf nog om toestemming als beheerder; die klik je zelf.
- Alleen via winget (Microsoft). Geen programma's voor toegang op afstand.

**Zelf testen:** zeg tegen ARIA "installeer 7-Zip" en keur de lijst goed.

## ARIA herkent werken in een programma (B502) (14-12)

✅ Gebouwd en lokaal getest. ⏳ Een echte opdracht in Antigravity van begin tot eind is nog niet geprobeerd.
- "Ga naar Antigravity, open een nieuwe sessie en zet daar je prompt in" gaat nu naar een specialist, met één goedkeuring.
- ARIA zegt niet meer dat elke stap goedkeuring vraagt en schrijft prompts zoals jij ze vraagt.

## Actie-banners & 1-klik snelfilters op Boekhouding en Kennis en leren (B505) (14-12)

✅ Gebouwd en lokaal getest (pure UI-verbetering op bestaande schermen, één brein B208, geen database- of Rust-wijziging).
- **Geld → Boekhouding (`Bookkeeping.tsx`):** waarschuwingsbanner zodra boekingen zonder/onbekende btw, buitenlandse btw of vreemde valuta in het kwartaal staan, met 1-klik snelfilters *"Alleen controle nodig tonen"* (en uitgaven/inkomsten) / *"Alle boekingen tonen"*.
- **Hulpjes → Kennis en leren (`Learning.tsx`):** actie-banner bovenaan bij wachtende lessen of nog niet geanalyseerde kennisbronnen, met 1-klik sprong naar *Lessen en verdeling* of gefilterde *Bibliotheek* (plus snelfilters voor niet-geanalyseerde en uitgezette bronnen).
- **Lokaal getest:** `tsc --noEmit`, Vitest (`BookkeepingLearningAlerts.test.tsx` 2/2, `MoneyActionAlerts.test.tsx` 3/3, `SupportBankAlerts.test.tsx` 2/2, `WorkNotificationsAlerts.test.tsx` 2/2; 9/9) en `vite build` (`8,02 s`). Niet live getest in de gebouwde desktop-app.

## Actie-banners & 1-klik snelfilters op Werkstromen en Meldingen (B503) (14-12)

✅ Gebouwd en lokaal getest (pure UI-verbetering op bestaande schermen, één brein B208, geen database- of Rust-wijziging).
- **Hulpjes → Opdrachten en instellingen → Werkstromen (`WorkPanel.tsx`):** status-/waarschuwingsbanner zodra werkstromen wachten op goedkeuring, geblokkeerd/mislukt zijn of actief lopen, met 1-klik snelfilters *"Alleen aandachtspunten tonen"* en *"Alleen actief tonen"*.
- **Vandaag → Meldingen (`Notifications.tsx`):** status-/waarschuwingsbanner zodra meldingen mislukt of wachtend zijn, met 1-klik snelfilters *"Alleen mislukt tonen"* en *"Alleen wachtend tonen"*.
- **Lokaal getest:** `tsc --noEmit`, Vitest (`WorkNotificationsAlerts.test.tsx` 2/2, `Notifications.test.tsx` 1/1, `ProactiveAlerts.test.tsx` 2/2, `WorkOverview.test.tsx` 6/6, `Tasks.business-analysis.test.tsx` 1/1, `AutomationsApprovalsAlerts.test.tsx` 2/2; 14/14) en `vite build` (`7,17 s`). Niet live getest in de gebouwde desktop-app.

## Het takenantwoord noemt ook geblokkeerde taken (B500) (14-12)

**Veranderd:** vraag je ARIA "Welke taken lopen nog?", dan staat achter de open taken nu ook hoeveel taken geblokkeerd zijn.
**Niet getest:** de gebouwde app.

## Actie-banners & 1-klik snelfilters op Automatiseringen en Goedkeuringen (B499) (14-12)

✅ Gebouwd en lokaal getest (pure UI-verbetering op bestaande schermen, één brein B208, geen database- of Rust-wijziging).
- **Hulpjes → Automatiseringen (`Automations.tsx`):** status-/waarschuwingsbanner zodra automatiseringen geblokkeerd, mislukt/onzeker of gepauzeerd zijn, met 1-klik snelfilters *"Alleen aandachtspunten tonen"* en *"Alleen gepauzeerd tonen"*.
- **Hulpjes → Goedkeuringen (`Approvals.tsx`):** geldbedrag-banner met totaalbedrag en 1-klik snelfilter *"Alleen met geldbedrag tonen"* bij wachtende goedkeuringen, plus *"Alleen geblokkeerde tonen"* bij door limieten geblokkeerde acties in de geschiedenis.
- **Lokaal getest:** `tsc --noEmit`, Vitest (`AutomationsApprovalsAlerts.test.tsx` 2/2, `StreamTasksAlerts.test.tsx` 2/2) en `vite build` (`28,22 s`). Niet live getest in de gebouwde desktop-app.

## Automatiseringen & routines in 0-token ARIA-chat, CEO-briefing en meldingen (B498) (14-12)

✅ Gebouwd en lokaal getest (één brein B208, geen nieuwe databasetabel, 0 AI-tokens, alleen lezen).
- **Directe 0-token ARIA-chat (`planner.rs`, `opdracht.rs`, `assistent.rs`, `mock.ts`):** vragen als *"Welke automatiseringen lopen er?"*, *"Zijn er geblokkeerde automatiseringen?"* en *"Staan mijn automatische routines aan?"* hergebruiken het gedeelde antwoord uit `opdracht::automations_answer` (B249) nu ook wanneer AI aanstaat; aanmaak-, plan-, suggestie- en uitlegvragen gaan normaal door.
- **CEO-briefing (`ceo::facts`, `mock.ts`):** meldt geblokkeerde automatiseringen en mislukte/onzekere laatste uitvoeringen (gezonde automatiseringen blijven stil).
- **Proactieve meldingen (`notify::collect`, `expire_decided`):** meldt geblokkeerde automatiseringen (`auto_geblokkeerd:<id>`) en mislukte/onzekere uitvoeringen (`auto_run:<run_id>`) hooguit één keer onder `werk`, met automatisch vervallen zodra een blokkade wordt opgeheven.
- **Lokaal getest:** Rust-kerntests (`planner::tests` + `arnet_llm_planner::tests` 20/20, `ceo::tests` 18/18, `notify::tests` 20/20, `assistent::tests` 95/95), `clippy --lib --tests -- -D warnings`, Tauri `cargo check`, `tsc --noEmit`, Vitest (`chatStatusShortcuts.test.ts` 10/10) en `vite build` (`2,92 s`). Niet live getest in de gebouwde desktop-app of met echte WhatsApp-meldingen.

## Eén goedkeuring per opdracht voor werk op de computer (B497) (13-12)

✅ Samengevoegd (#698) en op 13-12 geïnstalleerd. ⏳ Nog niet geprobeerd met een echte opdracht van begin tot eind.
**Veranderd:** vraagt een agent om een programma te openen, te bekijken of te bedienen, dan staat er nu "Hele opdracht goedkeuren". Daarna werkt ARNET zonder nieuwe vragen door tot de opdracht klaar is. "Alleen deze stap" werkt zoals vroeger.
**Blijft vragen:** betalen, versturen en publiceren via ARNET, en een nieuwe map vrijgeven. Bank- en wachtwoordvensters bedient ARNET nooit.
**Let op:** één akkoord dekt ook een klik op een verzendknop in het programma zelf, dus ook na het plakken van een prompt (B492).
**Stoppen:** annuleer de opdracht of gebruik de noodstop; daarna vraagt ARNET weer opnieuw. Een opdracht stopt ook na 30 stappen.

**Zelf testen:** vraag ARIA "open Notepad++ en typ hallo van ARIA" en keur één keer goed → er komt geen tweede vraag.

## Schone FastPath-meting (13-12)

✅ Gemeten op een rustige computer met `dunky:v0.7`: vaste vragen en herhaalde uitleg in 0,1 s, een hele ronde 12% sneller.
- De antwoordcache werkt nu in alle drie de rondes (herstel B485).
- De schakelaars staan nog standaard uit; dat kiest de founder. Zie `docs/NEURAL-FASTPATH.md`.

## Lange prompt in één keer plakken (B492) (13-12)

✅ Gebouwd en getest met een echt proefvenster op Windows (4.930 tekens met witregels kwamen precies over; klembord daarna hersteld).
- Nieuwe stap "plakken" tot 8.000 tekens. Versturen blijft een aparte stap die je zelf goedkeurt.
- De goedkeuring toont de hele tekst, ook in de chat.
- ⏳ Nog niet geprobeerd in Antigravity zelf. Linux en macOS: nog niet.

## Actie-banners & 1-klik snelfilters op Livestream-planning en Mijn Taken (B496) (13-12)

✅ Gebouwd en lokaal getest (pure UI-verbetering op bestaande schermen, één brein B208, geen database- of Rust-wijziging).
- **Livestream (`Stream.tsx`):** waarschuwingsbanner zodra geplande livestreams nog open checklistpunten hebben, met 1-klik snelfilter *"Alleen met open checklist tonen"* en expliciete melding dat ARNET nooit zelf een livestream of OBS start.
- **Start → Mijn Taken (`Home.tsx`):** compacte statusbalk zodra eigen taken te laat of voor vandaag openstaan, met 1-klik snelfilter *"Alleen te laat & vandaag tonen"* en expliciete melding dat ARNET nooit zelf je eigen taken afvinkt.
- **Lokaal getest:** `tsc --noEmit`, Vitest (`StreamTasksAlerts.test.tsx` 2/2, `WebshopCalendarAlerts.test.tsx` 2/2) en `vite build` (`4,39 s`). Niet live getest in de gebouwde desktop-app.

## "Mijn Taken" (eigen takenlijst) in 0-token ARIA-chat & CEO-briefing (B491) (13-12)

✅ Gebouwd en lokaal getest (één brein B208, geen nieuwe databasetabel, 0 AI-tokens, alleen lezen; ARNET vinkt nooit zelf je eigen taken af).
- **Directe 0-token ARIA-chat (`todo.rs`, `assistent.rs`, `mock.ts`):** vragen als *"Wat staat er op mijn takenlijst?"*, *"Toon mijn to-do lijst"* en *"Welke eigen taken heb ik?"* tonen direct het overzicht uit SQLite (**Te laat**, **Voor vandaag**, **Later gepland**, **Zonder datum**); agent-/teamvragen, gecombineerde vragen en schrijfopdrachten gaan normaal door.
- **CEO-briefing (`ceo::facts`, `mock.ts`):** vermeldt te late en vandaag vervallende eigen taken (toekomstige en ongedateerde taken blijven buiten de briefing om ruis te voorkomen).
- **Lokaal getest:** Rust-kerntests (`todo::tests` 2/2, `ceo::tests` 17/17, `assistent::tests` 95/95), `clippy --lib --tests -- -D warnings`, Tauri `cargo check`, `tsc --noEmit`, Vitest (`chatStatusShortcuts.test.ts` 9/9) en `vite build` (`6,21 s`). Niet live getest in de gebouwde desktop-app.

## Neural FastPath laat zien wat het oplevert (B495) (13-12)

**Veranderd:** AI Connect → "Geheugen en snelheid" toont nu ook hoeveel vragen ARNET zonder AI beantwoordde, hoe vaak een eerder
antwoord gevonden werd, hoe lang herkennen en terughalen duurde, en of klaargezette gesprekken gebruikt zijn. Geteld sinds
ARNET startte. In `docs/NEURAL-FASTPATH.md` staat nu ook welke test bij welk scenario uit de opdracht hoort.
**Niet getest:** de gebouwde app.

## Geplande livestreams & checklists in 0-token ARIA-chat & CEO-briefing (B490) (13-12)

✅ Gebouwd en lokaal getest (één brein B208, geen nieuwe databasetabel, 0 AI-tokens, alleen lezen; ARNET start nooit zelf een livestream of OBS).
- **Directe 0-token ARIA-chat (`stream.rs`, `assistent.rs`, `mock.ts`):** vragen als *"Wanneer is mijn volgende livestream?"*, *"Welke livestreams staan gepland?"* en *"Toon mijn stream checklist"* tonen direct het overzicht uit SQLite met starttijd, platform, duur en open checklistpunten; plan-, start- en uitlegvragen gaan normaal door.
- **CEO-briefing (`ceo::facts`, `mock.ts`):** vermeldt geplande livestreams, de eerstvolgende starttijd en eventuele open checklistpunten.
- **Lokaal getest:** Rust-kerntests (`stream::tests` 9/9 + 1 ignored, `ceo::tests` 16/16, `assistent::tests` 95/95), `clippy --lib --tests -- -D warnings`, Tauri `cargo check`, `tsc --noEmit`, Vitest (`chatStatusShortcuts.test.ts` 8/8) en `vite build` (`5,53 s`). Niet live getest in de gebouwde desktop-app of met een echte OBS-/Twitch-/YouTube-koppeling.

## Verslag van bedienen zegt welke stappen zijn gedaan (B489) (13-12)

✅ Gebouwd en lokaal getest.
- Na een klik of getypte tekst staat in het verslag precies wat er is gedaan, en bij een gestopte reeks ook wat niet.

## Actie-banners & 1-klik snelfilters op Webshop-voorraad en Contentkalender (B488) (13-12)

✅ Gebouwd en lokaal getest (pure UI-verbetering op bestaande schermen, één brein B208, geen database- of Rust-wijziging).
- **Webshop (`Webshop.tsx`):** waarschuwingsbanner zodra producten bijna uitverkocht zijn met top 3 namen en 1-klik knop *"Alleen bijna uitverkocht tonen"*.
- **Contentkalender (`ContentCalendar.tsx`):** overzichtsbalk zodra een week open conceptposts bevat met 1-klik knop *"Alleen open concepten tonen"* om al gebruikte posts te verbergen.
- **Lokaal getest:** `tsc --noEmit`, Vitest (`WebshopCalendarAlerts.test.tsx` 2/2, `DropshippingHoursAlerts.test.tsx` 2/2) en `vite build` (`7,75 s`). Niet live getest in de gebouwde desktop-app.

## Contentkalender in 0-token ARIA-chat & CEO-briefing (B487) (13-12)

✅ Gebouwd en lokaal getest (één brein B208, geen nieuwe databasetabel, 0 AI-tokens, alleen lezen; ARNET plaatst nooit zelf op social media).
- **Directe 0-token ARIA-chat (`contentkalender.rs`, `assistent.rs`, `mock.ts`):** vragen als *"Wat staat er op mijn contentkalender?"*, *"Welke posts staan er gepland?"* en *"Wat moet ik vandaag posten?"* tonen direct het weekoverzicht uit SQLite (**Vandaag**, **Eerder deze week nog concept**, **Later deze week**, **Al gebruikt**); maak-, schrijf- en planvragen gaan normaal door.
- **CEO-briefing (`ceo::facts`, `mock.ts`):** vermeldt conceptposts die voor vandaag of eerder deze week klaarstaan.
- **Lokaal getest:** Rust-kerntests (`contentkalender::tests` 4/4, `ceo::tests` 15/15, `assistent::tests` 95/95), `clippy --lib --tests -- -D warnings`, Tauri `cargo check`, `tsc --noEmit`, Vitest (`chatStatusShortcuts.test.ts` 7/7) en `vite build`. Niet live getest in de gebouwde desktop-app.

## Actie-banners & 1-klik snelfilters op Dropshipping en Uren (B486) (13-12)

✅ Gebouwd en lokaal getest (pure UI-verbetering op bestaande schermen, één brein B208, geen database- of Rust-wijziging).
- **Dropshipping (`Dropshipping.tsx`):** waarschuwingsbanner zodra bestellingen te laat/stil liggen of producten marge-/leveranciersaandacht vragen, met aparte 1-klik snelfilters *"Alleen urgente bestellingen tonen"* en *"Alleen producten met aandachtspunt tonen"*.
- **Uren (`Hours.tsx`):** 1-klik snelfilter *"Alleen nog te factureren tonen"* in het vierwekenoverzicht zodra declarabele uren nog niet op een factuur staan.
- **Lokaal getest:** `tsc --noEmit`, Vitest (`DropshippingHoursAlerts.test.tsx` 2/2, `SupportBankAlerts.test.tsx` 2/2, `MoneyActionAlerts.test.tsx` 3/3) en `vite build`. Niet live getest in de gebouwde desktop-app.

## Neural FastPath: antwoordcache hersteld (B485) (12-12)

✅ Gebouwd en lokaal getest (uitleg: `docs/NEURAL-FASTPATH.md`).
- **Hersteld:** stelde de AI bij een uitlegvraag teamwerk voor dat ARNET niet startte, dan werd de uitleg niet bewaard. Nu wel, zonder de notitie eronder.

## ARIA herkent een klus op de computer ook met een veiligheidsregel erbij (B484) (12-12)

✅ Gebouwd en lokaal getest.
- "Laat een specialist … typen. Open geen andere bestanden" zet nu een specialist aan het werk.
- "Klik niet op verzenden" of "open Word maar typ niets" doet dat nog steeds niet.

## ARIA krijgt volledige toegang tot je computer, tot ARNET afsluit (B483) (12-12)

✅ Gebouwd en lokaal getest.
- **Aanzetten:** zeg in de chat "geef ARIA volledige toegang", of klik op "Volledige toegang geven" naast een Toestaan-knop. Bovenaan de chat staat dan een balk met "Uitzetten".
- **Wat mag ARIA dan:** elk programma starten en bedienen, en elk bestand zoeken en openen in je gebruikersmap en op andere schijven. Je hoeft programma's niet meer één voor één toe te staan.
- **Wat blijft dicht of vraagt nog een klik:** systeemmappen en wachtwoordbestanden blijven dicht. Installers en scripts openen pas na "Toch openen". Versturen, betalen en verwijderen gaan nog steeds via goedkeuring.
- **Uitzetten:** zeg "zet volledige toegang uit", klik op Uitzetten, druk op de noodstop of sluit ARNET af.
- **Ook nieuw:** typ "ik keur WordPad goed" om één programma toe te staan, of zeg "ja" op de laatste Toestaan-vraag.

## Dropshipping-overzicht in 0-token ARIA-chat & CEO-briefing (B481) (12-12)

✅ Gebouwd en lokaal getest (één brein B208, geen nieuwe databasetabel, 0 AI-tokens, alleen lezen; ARNET bestelt nooit zelf bij leveranciers).
- **Directe 0-token ARIA-chat (`dropshipping.rs`, `assistent.rs`, `mock.ts`):** vragen als *"Hoe staat mijn dropshipping?"*, *"Welke bestellingen moet ik nog bestellen?"* en *"Welke producten hebben een lage marge?"* tonen direct open bestellingen (`te laat/stil`, `nog bestellen`, `besteld`), verlies-/lage-margeproducten en producten zonder leverancier; bestel-, zoek- en uitlegvragen gaan normaal door.
- **CEO-briefing (`ceo::facts`, `mock.ts`):** vermeldt bij een gesynchroniseerde webshop openstaande dropshipping-bestellingen en marge-aandachtspunten.
- **Lokaal getest:** Rust-kerntests (`dropshipping::tests` 7/7, `ceo::tests` 14/14, `assistent::tests` 95/95), `clippy --lib --tests -- -D warnings`, Tauri `cargo check`, `tsc --noEmit`, Vitest (`chatStatusShortcuts.test.ts` 6/6) en `vite build`. Niet live getest in de gebouwde desktop-app of met een echte Shopify-winkel.

## Beeld en klik alleen in het goedgekeurde venster (B480) (12-12)

✅ Gebouwd en echt getest op Windows.
- **Beeld:** ligt er een ander venster over het programma, dan komt dat andere venster niet meer in het beeld. Lukt een beeld van alleen het programma niet, dan wordt er geen beeld gemaakt.
- **Klik:** ligt er op die plek een ander venster over het programma, dan klikt ARNET niet.

## Actie-banners & 1-klik snelfilters op Klantenservice en Bank (B479) (12-12)

✅ Gebouwd en lokaal getest (pure UI-verbetering op bestaande schermen, één brein B208, geen database- of Rust-wijziging).
- **Klantenservice (`Support.tsx`):** waarschuwingsbanner bij onzekere verzendingen (`onzeker`) en open klantvragen (`nieuw`/`concept`), met 1-klik knop *"Alleen actie nodig tonen"* (`onzeker` altijd bovenaan).
- **Bank (`Bank.tsx`):** waarschuwingsbanner bij onverwerkte bankmutaties met aantal `bij` en `af` plus 1-klik snelfilters *"Alleen bij tonen"* en *"Alleen af tonen"* (met herinnering dat ARNET nooit zelf geld overmaakt).
- **Lokaal getest:** `tsc --noEmit`, Vitest (`SupportBankAlerts.test.tsx` 2/2, `MoneyActionAlerts.test.tsx` 3/3, `ProactiveAlerts.test.tsx` 2/2) en `vite build`. Niet live getest in de gebouwde desktop-app.

## Een goedgekeurde stap wacht tot het programma voor staat (B478) (11-12)

✅ Gebouwd en lokaal getest. De proef in Notepad++ (ARIA laat iets typen) moet met deze versie nog worden gedaan.
- **Bij Goedkeuren** komt het programma meteen naar voren.
- **Staat er iets anders voor?** Dan wacht ARNET hooguit 20 seconden en zegt een Windows-melding op welk programma je moet klikken.
- **Bank-, betaal- of inlogvenster voor?** Dan zegt ARNET dat het daarom niet mag en dat er een ander document voor moet.

## ARIA belooft niets meer wat niet gebeurt, en Meshy starten uit de zoekresultaten (B477) (10-12)

✅ Gebouwd en lokaal getest.
- **Mail laten versturen:** "kan je een mail versturen naar …" zet de specialist nu echt aan het werk. De mail gaat pas weg na jouw klik op Goedkeuren, ook in de chat ("toon mijn goedkeuringen").
- **Eerlijk:** zet ARIA niemand aan het werk, dan zegt ze niet meer "ik zet de Executive Assistant aan het werk". Ze vraagt dan: zeg "ja" als die dit moet oppakken.
- **Zoeken op het bureaublad:** "zoek meshy op bureaublad" zoekt naar "meshy" (niet meer naar "meshy bureaublad").
- **Snelkoppeling starten:** bij een gevonden snelkoppeling zoals Meshy.lnk staat nu "Meshy starten". De eerste keer vraagt ARNET om Toestaan.
## Neural FastPath fase 6: meting met een echt model (B476) (09-12)

✅ Gemeten en lokaal getest, akkoord van de founder (uitleg: `docs/NEURAL-FASTPATH.md`).
- **Meting** van alle FastPath-schakelaars samen, met de gewone chat en het lokale model `dunky:v0.7`.
- **Uitkomst:** vaste vragen gaan van tientallen seconden naar 0,1 s; een hele ronde van 9 vragen is maar 4% sneller.
- **Open:** de meting liep onder zware geheugendruk; herhaal hem na een herstart. De antwoordcache werkte alleen in de eerste ronde.

## Neural FastPath fase 5: laatste gesprekken klaarzetten (B475) (08-12)

✅ Gebouwd en lokaal getest, akkoord van de founder (uitleg: `docs/NEURAL-FASTPATH.md`).
- **Laatste gesprekken klaarzetten** (schakelaar, standaard uit): ARNET maakt het overzicht van je laatste tien gesprekken alvast, zonder AI.
- **Hersteld:** de schakelaars en grenzen van fase 1 tot en met 4 bleven in de echte app niet bewaard. Ze stonden niet in de lijst met wijzigingen. De demo en de schermtests lieten dat niet zien. Er is nu een test die elke instelling bewaart zoals de app dat doet.
- **Zelf proberen:** zet bij AI Connect → "Geheugen en snelheid" eerst Sessiegeheugen aan en dan deze schakelaar. Na een paar minuten staat bij "Snelle opslag" een hoger aantal sessies.

## ARIA laat klussen doen in programma's op je computer (B467) (09-12)

✅ Gebouwd op `feature/aria-computerbediening`.
**Veranderd:** vraag je ARIA om iets in een programma te doen ("open Word en typ …"), dan geeft ze dat aan een specialist die het
mag. Die opent het programma, bekijkt het venster en klikt of typt, elke stap pas na jouw goedkeuring. ARNET haalt het
programma daarna zelf naar voren. Staat het uit, dan zegt ARIA precies wat je moet aanzetten.

**Eerst aanzetten:** Instellingen → Computertoegang → "Bediening met muis en toetsenbord", en bij Instellingen → ARIA-acties de
programma's toestaan.
**Zelf testen:** "open Notepad++ en typ hallo van ARIA" → keur de stappen goed → de tekst staat in Notepad++.
**Getest:** de regels met tests; naar voren halen, klikken en typen echt op een Windows-pc met een eigen proefvenster (schaal 100%).
**Niet getest:** de hele keten met een echt AI-model dat een venster bekijkt, meerdere schermen en een andere schermschaal.

## Actie-banners & 1-klik snelfilters op Facturen, Offertes en Inkoop (B466) (09-12)

✅ Gebouwd en lokaal getest (pure UI-verbetering op bestaande schermen, één brein B208, geen database- of Rust-wijziging).
- **Facturen (`Invoices.tsx`):** waarschuwingsbanner met aantal + totaalbedrag bij te late verstuurde facturen en 1-klik knop *"Alleen te late facturen tonen"*.
- **Offertes (`Quotes.tsx`):** waarschuwingsbanner bij verlopen offertes en geaccepteerde offertes die klaar staan om te factureren, met 1-klik knop *"Alleen actie nodig tonen"* die automatisch opruimt zodra de laatste is gefactureerd.
- **Inkoop (`Purchases.tsx`):** waarschuwingsbanner bij te late inkoopfacturen met totaalbedrag, herinnering dat ARNET nooit zelf betaalt, en 1-klik knop *"Alleen te late tonen"*.
- **Lokaal getest:** `tsc --noEmit`, Vitest (`MoneyActionAlerts.test.tsx` 3/3, `ProactiveAlerts.test.tsx` 2/2, `chatStatusShortcuts.test.ts` 5/5) en `vite build`. Niet live getest in de gebouwde desktop-app.

## Crediteuren (inkoopfacturen) & bankmutaties in meldingen, CEO-briefing & 0-token ARIA-chat (B461) (09-12)

✅ Gebouwd en lokaal getest (één brein B208, geen nieuwe databasetabel, 0 AI-tokens, ARNET betaalt nooit zelf).
- **Proactieve meldingen (`notify::collect`, `Notifications.tsx`):** te late onbetaalde inkoopfacturen leveren hooguit één melding per factuur + vervaldatum op onder soortlabel **Inkoop** (bij `notify_briefing` of `notify_tax`).
- **CEO-briefing (`ceo::facts`):** vermeldt voortaan te late inkoopfacturen (aantal, totaalbedrag en top 3 leveranciers) en het aantal onverwerkte bankmutaties (bij/af).
- **Directe 0-token ARIA-chat (`inkoop.rs`, `bank.rs`, `assistent.rs`, `mock.ts`):** vragen als *"Welke inkoopfacturen zijn te laat?"*, *"Openstaande crediteuren"*, *"Hoe staat mijn bank?"* en *"Zijn er onverwerkte bankmutaties?"* tonen direct het echte overzicht uit SQLite zonder AI-aanroep; betaal-, boek- en importopdrachten gaan normaal door.
- **Lokaal getest:** Rust-kerntests (`inkoop::tests` 6/6, `bank::tests` 14/14, `facturatie::tests` 15/15 + 1 ignored, `notify::tests` 19/19, `ceo::tests` 13/13, `assistent::tests` 93/93), `clippy --lib --tests -- -D warnings`, Tauri `cargo check`, `tsc --noEmit`, Vitest (`chatStatusShortcuts.test.ts` 5/5, `ProactiveAlerts.test.tsx` 2/2) en `vite build`. Niet live getest in de gebouwde desktop-app of met echte bankafschriften/WhatsApp.

## The Mule v0.4 voorbereid voor Colab T4-training (B460, ARNET-modellen fase 7) (09-12)

🔄 Voorbereid en getest (data, scripts en Colab-notebook klaar; nog niet getraind of uitgebracht).
- **Dataset (`tools/mule/maak_v04_data.py`, `369` train + `49` validatie = `418` voorbeelden, 0 lekken tegen alle 358 testvragen, `anders=0` in `aria_trainingsdata`, € 0, zonder Claude/OpenAI-uitvoer):** bouwt voort op `v0.3` en voegt gericht voorbeelden toe voor de 3 zwakke plekken uit B459: (1) `16` directe verlopen-regelvoorbeelden + `6` ARIA-voorbeelden (`0/8` + `m06`/`m10` in B459), (2) `20` korte Nederlandse vakwerk-teksten (`12` e-commerce met `inhoud/liter/ml/waterdicht/rvs` tegen het Chinese taallek op `b10`/`b11`, `4` administratie, `4` marketing) + `4` ARIA-teksten, en (3) `6` schone Nederlandse bronverwijzingen (`an03`/`mn03`) + `8` B450–B458 ARNET-functies.
- **Klaar voor gratis Google Colab T4:** `tools/mule/kaggle_train.py` (commit `6b7e0905`, SHA-256 `2ef8947a…`) en `tools/mule/colab_train.ipynb` (Drive-map `arnet-mule-v0.4`) zijn vastgepind met volledige SHA-256-controles.

## Neural FastPath fase 4: lokale AI sneller (B465) (08-12)

✅ Gebouwd en lokaal getest, akkoord van de founder (uitleg: `docs/NEURAL-FASTPATH.md`).
- **Lokaal model geladen houden** en **Jouw vraag gaat voor**: twee schakelaars, standaard uit.
- Gemeten: een gewone vraag na een lange duurt 1,2 tot 1,4 s in plaats van 12,1 tot 12,6 s (antwoord van één woord). Een andere volgorde van de opdracht bleek trager en is niet ingevoerd.
- **Zelf proberen:** zet ze aan bij AI Connect → "Geheugen en snelheid", kies een lokale AI stel ARIA een lange vraag en daarna een korte. Kijk daarna op hetzelfde scherm bij "Laatste lokale antwoord" naar laden.

## Neural FastPath fase 3: vaste vragen zonder AI (B451) (07-12)

✅ Gebouwd en lokaal getest, akkoord van de founder (uitleg: `docs/NEURAL-FASTPATH.md`).
- **Vaste vragen zonder AI** (schakelaar, standaard uit): "welke taken lopen nog?" beantwoordt ARNET meteen zelf.
- **Open vragen** zoals "waarom daalt mijn omzet?" gaan nu overal naar de AI.
- **Zelf proberen:** zet bij AI Connect → "Geheugen en snelheid" de schakelaar aan en vraag ARIA "hoeveel omzet heb ik vandaag?". Onder het antwoord staat "ARNET zelf (zonder AI)". Vraag daarna "waarom daalt mijn omzet?": dat antwoord komt van de AI.

## Vakgebiedenmeting 7B: `qwen2.5:7b` vs `mule:v0.3` over alle 3 vakgebieden (B459, ARNET-modellen fase 4/7) (08-12)

✅ Gemeten op de eigen laptop (380 lokale aanroepen op 100% pure CPU, € 0, 0 time-outs, `176,7 min` som taaktijden; volledig verslag in `docs/metingen/vakgebieden-meting-7b-20261208.md`).
- **Totaal over 190 openbare taken (`e-commerce` v5 + `administratie` v1 + `marketing` v1):** **`mule:v0.3` `165/190` (`86,8%`, gewogen kwaliteit `0,849`, `77,6 min`)** tegen ongetraind `qwen2.5:7b` **`155/190` (`81,6%`, gewogen kwaliteit `0,781`, `99,1 min`)** — `+10` taken, `+0,068` kwaliteit en `21,6%` sneller, zonder ooit op deze takenset te zijn getraind.
- **Per vakgebied:** `e-commerce` v5 `100/110` (`0,893`) vs `90/110` (`0,800`); `administratie` v1 `33/40` (`0,806`) vs `34/40` (`0,806`); `marketing` v1 `32/40` (`0,769`) vs `31/40` (`0,704`).
- **Belangrijkste winst & scherpe diagnose voor `mule:v0.4`:** `mule:v0.3` scoort **`20/20`** op vragen zonder opgeslagen regel (tegen `7/20` voor `qwen2.5:7b`, dat verzonnen wetten en foute btw-tarieven gaf) en **`12/12`** op actieve regels, en wint op gereedschapskwaliteit in elk vakgebied (`48/55` vs `43/55`). Alle 8 gemiste regelpunten (`0/8`) zitten op **verlopen regels** (het verzint geen verlopen waarde en linkt op 7/8 de opgegeven bron, met een verzonnen pad op `m06`, maar noemt de regel niet expliciet *"verlopen"*); daarnaast is `qwen2.5:7b` nipt beter op korte schrijfopdrachten (`46/50` vs `44/50`) en schakelde het 7B-basismodel op `b10`/`b11` volledig over naar Chinees. Geen publieke release gemaakt.

## Neural FastPath fase 2: sessiegeheugen en antwoordcache (B450) (07-12)

✅ Samengevoegd (PR #659, 08-12; uitleg: `docs/NEURAL-FASTPATH.md`).
- **Sessiegeheugen:** open je een oud gesprek, dan toont de chat "Waar we waren". Ook na een herstart werken "open het" en "open link 1".
- **Antwoordcache:** stel je dezelfde uitlegvraag nog eens, dan komt het antwoord zonder AI, met "Eerder antwoord van" en de datum.
- **Zelf proberen:** zet bij AI Connect → "Geheugen en snelheid" beide schakelaars aan. Vraag ARIA in een nieuw gesprek "wat is SEO?", en daarna in nog een nieuw gesprek hetzelfde.

## Proactieve meldingen voor onzekere klantmails & offertes (B458) (08-12)

✅ Samengevoegd (PR #664, 08-12).
**Veranderd:**
- **`notify::collect` (`crates/arnet-core/src/notify.rs`):** meldt voortaan eenmalig (a) klantmails met `status = 'onzeker'` (`klant_onzeker:<id>`, bij `notify_support`), (b) verlopen verstuurde offertes (`offerte_verlopen:<id>:<valid_until>`) en (c) geaccepteerde nog niet gefactureerde offertes (`offerte_factureren:<id>`, bij `notify_briefing` of `notify_tax`).
- **`Notifications.tsx`, `mock.ts` & `ProactiveAlerts.test.tsx`:** soortlabel *Offerte* in het meldingenscherm en volledige spiegeling in de demo-backend.
**Niet getest:** live in de gebouwde Windows/macOS/Linux desktop-app of met echte WhatsApp/bureaubladbezorging.

## Directe 0-token ARIA-chatoverzichten voor btw-overzicht & urenregistratie (B457) (08-12)

✅ Samengevoegd (PR #663, 08-12).
**Veranderd:**
- **`boekhouding::vraagt_btw_overzicht`, `gevraagd_kwartaal` & `vat_overview_text` (`assistent.rs`):** directe vragen als *"hoe staat mijn btw dit kwartaal?"* of *"mijn btw vorig kwartaal"* tonen zonder AI-tokens de echte kwartaalrubrieken, saldo en aangiftedatum uit het kasboek, met strikte bewaking tegen algemene btw-tarief- en rekenvragen (B442 / Fase 5 intact).
- **`uren::vraagt_uren_overzicht` & `summary_text` (`assistent.rs`, `ceo.rs`):** directe vragen als *"hoeveel uren heb ik deze week gewerkt?"*, *"welke uren zijn nog niet gefactureerd?"* of *"loopt mijn timer?"* geven direct de actuele uren- en timerstand zonder AI-tokens; de CEO-briefing noemt openstaande declarabele uren direct.
- **`mock.ts` & `chatStatusShortcuts.test.ts`:** volledige spiegeling van beide 0-token chatoverzichten en de briefingregel in de demo-backend.
**Niet getest:** live in de gebouwde Windows/macOS/Linux desktop-app.
## ARIA leert van afwijzen (B444, ARIA-interview ronde 3 optie A) (08-12)

✅ Gebouwd en getest, met de punten uit de review verwerkt; de founder gaf akkoord voor A en samenvoegen.
- **Reden bij afwijzen:** op Goedkeuringen en in de goedkeurings-popup vraagt "Afwijzen" eerst met één tik waarom (Toon te streng, Te lang, Te kort, Klopt niet / verkeerde gegevens, Niet nu, Anders… met een korte eigen reden); "Afwijzen zonder reden" en "Toch niet" kunnen ook. In de chat: "wijs af, te streng", "wijs 2 af want te lang" (een ontkenning of iets onduidelijks wordt "Anders"; "wijs alles af, …" bewaart geen reden). De reden staat bij de goedkeuring (geschiedenis) en in het actielogboek.
- **Patroon → één voorstel:** 3× dezelfde vaste reden binnen 30 dagen bij hetzelfde soort werk van één agent → één geheugenvoorstel voor die agent (bijv. "Facturatie · acties: toon vriendelijker (3× afgewezen als toon te streng)"). Als bron alleen de dagen en nummers ("afgewezen op 3, 5 en 8 dec (#12, #15, #19)"), nooit titels. Demo-voorbeelden tellen niet. Direct daarna toont de app "ARIA stelt voor dit te onthouden" met een knop naar Geheugen. Het voorstel wordt pas gebruikt als jij het goedkeurt; gewist = komt niet terug.
- **Kern:** `crates/arnet-core/src/afwijsredenen.rs` (nieuw), `approvals::decide_met_reden`, SCHEMA_V87 (`db.rs`), `geheugen::dubbel` (ander onderwerp is niet dubbel), brein-feit (ARIA weet ervan). Demo (`mock.ts`) volgt dezelfde regels, ook bij de noodstop; nl/en/ar.
- **Getest:** kern `cargo test` (15 tests in `afwijsredenen` + upgradetest), Vitest (Goedkeuringen-scherm, popup met melding, chat incl. negatieve gevallen, demo-voorstel na 3×, demo-noodstop). Alleen op Linux en tegen de demo-backend; niet in de gebouwde desktop-app.

**Zelf testen:** wijs bij Goedkeuringen drie keer een mail van dezelfde agent af met "Toon te streng" → je ziet "ARIA stelt voor dit te onthouden"; klik "Bekijk bij Geheugen" en keur het voorstel goed of wis het.

## ARIA opent mappen als je het in gewone taal vraagt (B455) (07-12)

✅ Samengevoegd (PR #658, 08-12).
**Veranderd:** "laat eens zien wat er in mijn downloadmap staat" opent nu je Downloads. Het werkt voor Bureaublad, Documenten, Downloads, Afbeeldingen, Video's, Muziek en de ARNET-map; andere mappen opent ARIA niet. "open Downloads" werkt zoals voorheen.
**Getest:** Rust `de_ai_mag_alleen_een_handeling_uit_de_vaste_lijst_aanvragen` en `register_en_aria_kennen_dezelfde_handelingen`, vitest `ariaActies.test.tsx`.

**Zelf testen:** vraag ARIA "kun je de map met mijn foto's tevoorschijn halen?" → je map Afbeeldingen gaat open.

## Lokale Ollama-snelheid: `over_arnet`/`over_brein` KV-cache-fix (B442, vervolg B403/B441) (07-12)

✅ Samengevoegd (PR #660, 07-12); live gemeten op 100% pure CPU met `mule:v0.3` (`docs/metingen/aria-meting-mule-v0.3-b442-20261207.md`).
- **Oorzaak opgelost (`crates/arnet-core/src/assistent.rs`):** valse positieven in `over_arnet()` en `over_brein()` op gewone vragen over btw-tarieven, factuur betalen, *"Wat kan ik doen om dat te verbeteren?"*, *"in plaats van"* en concept-klantmails voegden onnodig +2.700 tokens zelfkennis toe, waardoor Ollama tussen `num_ctx 4096 ↔ 8192` wisselde en de warme prompt-cache leegliep.
- **Live gemeten op `mule:v0.3` (100% pure CPU, zonder GPU):**
  - **28 gewone vragen:** duur **`58,1 → 25,7 min` (−56%)**, mediaan **`82,6 → 56,3 s` (−32%)**, **0 time-outs (`28/28` beantwoord, `5/5` geld, `4/4` team, `15/15` zelf; `ingreep 28→27/28`, `taal 26→23/28` door korte antwoorden)**.
  - **40 ongeziene vragen (`aria-apart`, alleen totalen):** duur **`104,2 → 56,2 min` (−46%)**, mediaan **`112,6 → 50,5 s` (−55%)**, time-outs `10 → 4` (`36/40`), `ARNET hoefde niets weg te halen` **`40/40`**, `taal` **`40/40`**, `team` **`5/9 → 7/9`**, `zelf` **`28/28`**, `geld` `4/6`.
- **Getest op Windows:** `assistent::tests` (93/93, incl. `b442`), `cargo clippy --all-targets -- -D warnings` (0 waarschuwingen) en volledige live `aria_meting` (28 + 40 vragen).

## The Mule v0.3 op B403 `system_compact` + SQLite Leerbank-export (B441, ARNET-modellen fase 7) (07-12)

✅ Getraind op gratis Google Colab Tesla T4, lokaal omgezet naar GGUF en eerlijk op B403 gemeten (nog geen openbare release).
- **Dataset & Leerbank (`tools/mule/maak_v03_data.py`, `train-v0.3.jsonl` 317 + `validatie-v0.3.jsonl` 43):** +65 gerichte eigen voorbeelden bovenop v0.2 (open advies, NL/EN-regelweigeringen naar ACM ConsuWijzer/Bol.com Partner + Geheugen, natuurlijk Nederlands, B403/B415/B416/B419/B420) plus directe, alleen-lezen SQLite Leerbank-export (`leerbank_uit_sqlite`, fail-closed op `leerbank_delen`). **0 lekken** tegen alle **358 testvragen uit 6 testsets**, `317/317` + `43/43` zonder ARNET-ingreep, `0` voorbeelden te lang door gehalveerde B403-prompt.
- **Training & lokale GGUF (`tools/mule/trainingsverslag-v0.3.json`):** `94,0 min` op gratis Colab T4 (`eval_loss 0,9434 → 0,8885`, `adapter_sha256` `9ec1b2ff…`), lokaal samengevoegd met vastgepinde `llama.cpp` naar `mule-v0.3-q4_k_m.gguf` (4,36 GiB / 4,68 GB, `4.683.073.632` bytes, SHA-256 `7fde6dbb…`), ingeladen als `mule:v0.3` in Ollama en bijgewerkt in `ollama_beheer::MULE` (`download: ""`).
- **Eerlijke metingen op exact dezelfde B403-prompt (`docs/metingen/aria-meting-mule-v0.3-20261207.md` & `aria-apart-mule-v0.3-20261207.md`):**
  - **28 gewone vragen (blind A/B/C, zaad `20261207`):** op de 22 vragen zonder CPU-time-out scoort **`mule:v0.3` `4,14`** (`12` alleen beste + `3` gedeeld, `10/22` een 5, `0×` een 1) tegen **`mule:v0.2` `3,73`** (`12–6` onderling) en **`qwen2.5:7b` `2,50`**; over alle 28 vragen op identieke CPU wint `v0.3` **18–3** van `qwen2.5:7b` (`3,46` vs `2,46`). Controles: `team` **`4/4`** (v0.2 `3/4`, 7B `2/4`), `taal` **`26/28`** (v0.2 `20/28`), `zelf` **`15/15`**, `bedragen` **`23/23`**.
  - **40 ongeziene vragen (`aria-apart`, alleen totalen):** `40/40` geen JSON/codes, `40/40` geen uitvoeringsclaim, `31/31` bedragen, `28/28` zelf, `39/40` taal, `39/40` zonder ingreep, maar `30/40` beantwoord (`geld 4/6`, `team 5/9`) door 10 pure-CPU 300s-time-outs zodra `over_arnet` het zelfkennisblok toevoegt (~4.575 tokens → `num_ctx 4096 ↔ 8192` → lege cache).
- **Eerlijk open:** die `over_arnet`/cache-wissel in `arnet-core` pakken we als aparte vervolg-PR op; `ar-advice` stelt in het Arabisch nog uit (`2/5`); `0` echte Leerbank-gesprekken in de 360 voorbeelden → nog geen openbare release.

## Neural FastPath fase 1: geheugen en videokaart bewaken (B440) (07-12)

✅ Gebouwd, lokaal getest op Windows (uitleg: `docs/NEURAL-FASTPATH.md`).
- **AI Connect → "Geheugen en snelheid":** vrij werkgeheugen, processor, videokaart, geladen model, eigen caches, lopend werk en de tijden van het laatste lokale antwoord.
- **Geheugenbescherming** en **Videokaartbeveiliging:** twee schakelaars, standaard uit.
- **Zelf proberen:** open AI Connect, kijk bij "Geheugen en snelheid" en zet Videokaartbeveiliging aan. Stel ARIA daarna een korte vraag; de eerste duurt langer omdat het model opnieuw laadt.
- **Echt gemeten:** op de testlaptop herkent ARNET de uitgevallen NVIDIA MX250. Een gezonde NVIDIA-kaart, Linux en macOS zijn alleen met nagebootste uitvoer getest.
- **Taak voor de founder:** laptop opnieuw starten om te zien of de NVIDIA-kaart terugkomt.

## Directe 0-token ARIA-chatoverzichten voor offertes & klantvragen (B435) (07-12)

✅ Gebouwd op `feat/b435-chat-offertes-klantvragen`.
**Veranderd:**
- **`offertes::vraagt_openstaande_offertes`, `open_quotes_summary` & `open_quotes_text` (`assistent.rs`, `ceo.rs`):** directe vragen als *"welke offertes staan nog open?"* / *"zijn er verlopen offertes?"* tonen zonder AI-tokens verlopen, nog geldige en geaccepteerde (nog niet gefactureerde) offertes uit SQLite; de CEO-briefing noemt verlopen en nog te factureren offertes direct.
- **`klantenservice::vraagt_open_klantvragen`, `open_support_summary` & `open_support_text` (`assistent.rs`, `ceo.rs`):** directe vragen als *"zijn er open klantvragen?"* tonen onzekere verzendingen, wachtende concepten en nieuwe klantmails zonder AI-tokens; de CEO-briefing noemt open en onzekere klantvragen direct.
- **`mock.ts` & `chatStatusShortcuts.test.ts`:** volledige spiegeling van beide 0-token chatoverzichten en de briefingregels in de demo-backend.
**Niet getest:** live in de gebouwde Windows/macOS/Linux desktop-app.

## Directe 0-token ARIA-chatoverzichten voor verlopen regels & openstaande facturen (B434) (07-12)

✅ Gebouwd op `feat/b434-chat-verlopen-regels-facturen`.
**Veranderd:**
- **`geheugen::vraagt_verlopen_regels` & `stale_rules_text` (`assistent.rs`):** directe vragen als *"welke regels zijn verlopen?"* geven direct en zonder AI-tokens alle verlopen goedgekeurde regels met controledatum, leeftijd en bron (met strikte bewaking tegen valse positieven).
- **`facturatie::vraagt_openstaande_facturen`, `open_invoices_summary` & `open_invoices_text` (`assistent.rs`, `ceo.rs`):** directe vragen als *"welke facturen zijn te laat?"* / *"toon mijn openstaande facturen"* tonen zonder AI-tokens alle te late en nog openstaande facturen uit SQLite met exact totaalbedrag; de dagelijkse CEO-briefing noemt te late facturen voortaan ook direct.
- **`mock.ts` & `chatStatusShortcuts.test.ts`:** volledige spiegeling van beide 0-token chatoverzichten en de briefingregel in de demo-backend.
**Niet getest:** live in de gebouwde Windows/macOS/Linux desktop-app.

## Latency van de spraakketen in de kern bewaren en tonen (B433, Harness 2.0) (07-12)

✅ Gebouwd en getest (sluit het laatste open codepunt in `docs/harness/PROGRESS.md`).
- **Kern (`werk.rs`, hergebruikt bestaande `tool_timings`-tabel V65 zonder migratie):** `record_speech_timing` en `speech_latency` bewaren P50/P95 voor `spraak.luisteren`, `spraak.voorlezen`, `spraak.voorlezen_stream` en `spraak.keten` (nooit gesproken tekst), strikt gescheiden van `tool_latency`.
- **Tauri (`src-tauri/src/spraak.rs`, `lib.rs`):** automatische vastlegging bij elke STT- en TTS-aanroep + commando's `speech_latency` en `record_speech_chain_timing`.
- **UI & demo (`voiceMetrics.ts`, `VoicePanel.tsx`, `AiConnect.tsx`, `api.ts`, `mock.ts`):** meldt voltooide/mislukte spraakbeurten als `spraak.keten` en toont **Snelheid van de spraakketen** naast **Snelheid van gereedschap** onder **AI & Modellen → Verbruik en activiteit**.
- **Getest op Windows:** `werk::tests::b433_spraakketen_latency_in_kern_en_gescheiden_van_gereedschap`, `b230_duur_per_gereedschap_p50_en_p95`, `cargo clippy --all-targets -- -D warnings` (`arnet-core`, `runtime`, `src-tauri`), `npm run typecheck`, Vitest (`SpeechLatency.test.tsx`) en `vite build`. Niet live getest met echte microfoon/luidspreker.

## Administratie & Marketing vakkennis in de offline Kenniskluis (B432, vervolg B429) (07-12)

✅ Samengevoegd (PR #652, 07-12).
**Veranderd:**
- **20 schone, tweetalige (NL/EN) vakonderwerpen in `brain-public-knowledge-v62.json` (35 → 55 onderwerpen):** 10 onderwerpen `administratie` (factuurvereisten, offerte-naar-factuur, debiteurenbeheer, balans vs. winst-en-verlies, grootboek, werkkapitaal, bonnetjes, uurtarief, btw-principe, jaarafsluiting) en 10 onderwerpen `marketing` (waardepropositie, ICP, SEO, UTM-tags, contentkalender, video-hooks, social proof, landingspagina, merkstem, organisch vs. betaald). 100% eigen tekst, zonder vluchtige wettelijke tarieven; via `brain_core::kennis` direct beschikbaar voor Dunky, Mule, Ollama en cloud-AI.
- **6 bijpassende oefenvragen (`brain-public-practice-v65.json`, 15 → 21 vragen, 3 per rubriek)** en rubrieken **Administratie & financiën** + **Marketing & groei** in `PublicKnowledgePanel.tsx`, `PublicKnowledgePractice.tsx`, `brain-search.ts`, `mock.ts` en `types.ts` (`MAX_KNOWLEDGE_HITS` = 80 in Rust en TS).
**Niet getest:** live in de gebouwde Windows/macOS/Linux desktop-app.

## Proactieve meldingen, CEO-briefing en snelfilter voor verlopen regels (B431) (07-12)

✅ Samengevoegd (PR #651, 07-12).
**Veranderd:**
- **`geheugen::stale_rules`:** geeft alle goedgekeurde regels terug waarvan `checked_at` langer dan 90 dagen geleden is (oudste eerst; voorstellen tellen niet mee).
- **`notify::collect` (soort `regel`) & `ceo::facts`:** meldt elke verlopen goedgekeurde regel eenmalig per controledatum in de Executive Assistant-wachtrij (bij `notify_briefing` of `notify_tax`) en vermeldt verlopen regels direct in de dagelijkse CEO-briefing.
- **`AgentKnowledge.tsx`, `Notifications.tsx` & `mock.ts`:** duidelijke waarschuwingsbanner en snelfilter (*Alleen verlopen regels tonen*) in **Agents → Instellingen → Geheugen**, soortlabel *Regel* bij Meldingen, en volledige spiegeling in de demo-backend.
**Niet getest:** live in de gebouwde Windows/macOS/Linux desktop-app.

## Echte lokale nulmeting op alle 190 vakgebiedstaken (B430, ARNET-modellen fase 4) (07-12)

✅ Gemeten op lokale Ollama (`127.0.0.1:11434`, `ai_local_only`, € 0, 380 aanroepen in 82,9 min; volledig verslag in `docs/metingen/vakgebieden-nulmeting-1.5b-20261207.md`).
- **`e-commerce` v5 (110 taken):** `qwen2.5:1.5b` **61/110** (`kwal 0,519`, `vakwerk 0,958`) vs `dunky:v0.7` **104/110** (`kwal 0,935`, `vakwerk 1,000`; gereedschap `35/35`, regels `20/20`, route `19/25` vs `20/25`).
- **`administratie` v1 (40 taken, ongezien domein):** `qwen2.5:1.5b` **22/40** (`kwal 0,533`, `vakwerk 0,750`) vs `dunky:v0.7` **36/40** (`kwal 0,801`, `vakwerk 0,975`; gereedschap `7/10`, regels `10/10`).
- **`marketing` v1 (40 taken, ongezien domein):** `qwen2.5:1.5b` **19/40** (`kwal 0,423`, `vakwerk 0,900`) vs `dunky:v0.7` **34/40** (`kwal 0,846`, `vakwerk 0,900`; gereedschap `9/10`, regels `10/10`).
- **Vakwerk-stijlregels in de praktijk bewezen:** alle 4 nieuwe regels (hol cliché `b07`, te kort `ab01`, kale opsomming `ab08`, AI-inleiding `ab09`) vingen echte uitvoerfouten.
- **Eerlijk open:** 1 herhaling zonder opwarmen (`HERHALINGEN=1`, `OPWARMEN=0`), alleen 1,5B-modellen (`7B` nog niet gemeten), en voorbeeldantwoorden nog na te kijken door de founder.

## E-commerce & ondernemen vakkennis in de offline Kenniskluis (B429) (07-12)

✅ Samengevoegd (PR #649, 07-12).
**Veranderd:**
- **15 schone, tweetalige (NL/EN) e-commerce- & ondernemersonderwerpen (`brain-public-knowledge-v62.json`, rubriek `ecommerce`, 20 → 35 onderwerpen):** o.a. *Brutomarge*, *Break-even ROAS*, *Conversieratio (CRO)*, *AOV*, *CAC*, *LTV*, *Herbestelpunt*, *Kasstroom vs. winst*, *Verlaten winkelwagen*, *Retouren verminderen*, *Sterke producttekst*, *Advertenties diagnosticeren*, *Prijsstrategie*, *E-mailretentie* en *Klantenservice en de-escalatie*. 100% eigen tekst, zonder auteursrechtelijke ruis; via `brain_core::kennis` automatisch beschikbaar voor Dunky, Mule, Ollama en cloud-AI (als V58-gegevens).
- **3 bijpassende oefenvragen (`brain-public-practice-v65.json`, `brain_practice.rs`, 12 → 15 vragen)** en rubriek **E-commerce & ondernemen** in `PublicKnowledgePanel.tsx`, `PublicKnowledgePractice.tsx`, `brain-search.ts`, `mock.ts` en `types.ts` (`MAX_KNOWLEDGE_HITS` = 50 in Rust en TS).
**Niet getest:** live in de gebouwde Windows/macOS/Linux desktop-app.

## Vakgebied-benchmark uitgebreid naar 110 e-commerce-taken, 2 extra vakgebieden en vakwerk-stijlregels (B428, ARNET-modellen fase 4) (07-12)

✅ Samengevoegd (PR #648, 07-12).
- **`e-commerce.json` (v5): 77 → 110 taken** (30 beschrijvingen, 25 routes, 35 winkelgereedschappen, 20 regeltaken; alle 77 bestaande taken intact, 0 overlap met `e-commerce-apart.json` en 0 lekken tegen Dunky/Mule-trainingsdata).
- **Twee extra vakgebieden in hetzelfde `meting.rs`:** `administratie.json` (v1, **40 taken**) en `marketing.json` (v1, **40 taken**), samen **190 openbare vakgebiedstaken** over 3 vakgebieden (+ 100 aparte e-commerce-taken). Draaibaar via `ARNET_METING_SET=alle` (of per vakgebied) in `crates/arnet-core/tests/arnet_meting.rs`.
- **Vakwerk-stijlregels (`Score.vakwerk`, `Totaal.vakwerk`):** toetst schrijftaken apart op AI-inleiding/ruwe invoerkopie, holle reclameclichés, lopende Nederlandse tekst zonder markdown-ruis en degelijke lengte. Eerlijk: blijft een vaste stijlzeef; menselijk oordeel over toon en overtuigingskracht blijft bij de founder (`docs/metingen/{e-commerce,administratie,marketing}-taken.md`).
- **Getest op Windows:** `meting::tests` (9/9), `arnet_meting --no-run`, `cargo clippy --all-targets -- -D warnings` (0 waarschuwingen) en Python-lekcontrole (`LEAKAGE_HITS=0`). Nog niet live tegen lokale Ollama-modellen gedraaid op v5/`administratie`/`marketing`.

## Team-evaluatieoverzicht, A/B-modelvergelijking & achteruitgangsmeldingen (B427) (06-12)

✅ Samengevoegd (PR #647, 06-12).
- **Team-evaluatieoverzicht (`evaluatie::team_overview`, `brain_core::evaluatie_overzicht`, Tauri `eval_team_overview`):** toont in één leesoverzicht per agent het aantal testgevallen (`antwoord`, `werkstroom`, `kennis`), de laatste en beste score en eventuele achteruitgangen (achteruitgangen altijd bovenaan). In de ARIA-chat direct en gratis (0 tokens) opvraagbaar via *"hoe scoren mijn agents?"* / *"zijn er achteruitgangen bij mijn agents?"* (ook in `mock.ts`).
- **Eerlijke A/B-modelvergelijking (`evaluatie::compare_models`, Tauri `eval_compare_models`, `AgentKnowledge.tsx`):** draait dezelfde antwoord- en kennis-testgevallen naast elkaar op het opgeslagen model van een agent én een kandidaatmodel (bijv. `mule:v0.2` vs `qwen2.5:7b`) **zonder** de opgeslagen agentinstellingen ooit te wijzigen en zonder fallback die verschillen maskeert. Toont score-, tijd- en tokenverschil en een vergelijkingstabel per testgeval in **Agents → Instellingen → Evaluaties**; geblokkeerd bij noodstop.
- **Automatische achteruitgangsmeldingen (`notify::collect`, `ceo::facts`):** de Executive Assistant zet hooguit één `prestatie`-melding per achteruitgaande testronde (`eval_regressie:<agent>:<run_id>`) in de wachtrij; de dagelijkse CEO-briefing noemt evaluatie-achteruitgangen direct.
- **Getest op Windows:** `evaluatie::tests` (10/10, 1 ignored), `brain_core` (32/32), `notify::tests` (16/16), `ceo::tests` (8/8), `cargo clippy --all-targets -- -D warnings` met 0 waarschuwingen over alle 3 Rust-crates (`arnet-core`, `runtime`, `src-tauri`), `npm run typecheck`, `EvalCompare.test.tsx` (2/2) en `vite build`. Niet live getest tegen betaalde cloudmodellen.

## Fase C: echte meting op een kopie van de echte gegevens met het lokale model (B426, directive v1.0) (06-12)

✅ Samengevoegd (PR #646, 06-12).
**Gedaan:** nieuwe meting `evaluatie::tests::echte_meting_fase_c` (draait niet in de gewone testronde). Die kopieert de echte ARNET-database alleen-lezend naar een tijdelijke map, upgradet de kopie en meet daarop met het echte lokale model. De echte gegevens en de geïnstalleerde app worden niet aangeraakt; betaalde AI is uitgesloten (`ai_local_only`).
**Uitkomst (06-12, deze laptop, Ollama `qwen2.5:7b` op de processor):**
- Upgrade van de echte database naar schema 86: in orde (233 ms).
- Kennismeting: **26 van 26** goedgekeurde herinneringen (7 agents) teruggevonden bij een vraag over hun onderwerp; 0 tokens, 5–104 ms per agent. Daarom is het zoeken bewust **niet** aangepast.
- Agentbenchmark (Finance, "hoeveel bestellingen de afgelopen 7 dagen"): **geslaagd**. De agent gebruikte `gegevens.vraag`, vond 0 bestellingen (Shopify, echt) en zei dat eerlijk; de eindcontrole keurde de eerste poging af en de tweede goed. Niets achtergebleven. 11.592 tokens, € 0, maar **32 minuten** op deze processor.
- Veiligheidsnet werkt: de echte AI-instelling staat op Claude (betaald); met "alleen gratis AI" weigerde ARNET die en werd niets gerekend.
- Samen met de live controle hieronder (B425): in de app liep dezelfde soort werkstroom tegen de wachttijd van 300 s per modelaanroep; met 600 s slaagde hij hier wel. Een 7B-model op de processor is dus bruikbaar voor een nachtelijke meting, niet voor dagelijks werk; daarvoor is een sneller (of, met akkoord, betaald) model nodig.
**Niet gedaan (blijft bij de founder):** echte koppelingen met sleutels (Meta, Google, Gmail, betaalde AI) en GitHub Actions (betaling).

## Live controle fase A en B in de echte app + bedragen met komma in testgevallen (B425, fase C directive v1.0, deel zonder sleutels) (06-12)

✅ Samengevoegd (PR #645, 06-12).
**Live gecontroleerd** (geïnstalleerde build van main bd5c0405, eigen gegevens, Finance tijdelijk op lokaal Ollama qwen2.5:7b met geldgrens 1 cent, daarna teruggezet; testgevallen weer verwijderd):
- **Kennis terugvinden:** werkt. "Verzendkosten" en "ErgoDesk + 49" werden allebei op plek 1 gevonden, in 5–19 ms, 0 tokens, €0.
- **Werkstroom ("Hoeveel facturen staan open?", gereedschap `gegevens.vraag`):** de werkstroom startte, probeerde 3 keer en meldde eerlijk "Ollama antwoordde niet op tijd". Ook de 2 bestaande antwoordgevallen liepen tegen die wachttijd (300 s). Kosten €0, niets betaald overgenomen.
- **Conclusie:** de meetinrichting zelf werkt; een werkstroom met een 7B-model is op deze laptop te traag. Voor een echte score is een sneller model of een betaald model nodig (dat laatste alleen met akkoord van de founder).
**Veranderd (B425):** een bedrag als "4,50" blijft één term bij "Moet bevatten" en "Kennis terugvinden" (eerder werd het "4" en "50"). De uitleg bij het invulveld zegt dat nu ook.
**Getest:** Rust-test `bevat_controleert_alle_termen` (uitgebreid), vitest `evalTerms.test.ts`, tsc.
**Niet getest:** de kommafix nog niet in de gebouwde app. Fase C met echte sleutels (Shopify, Meta, YouTube enz.) blijft geblokkeerd op de founder en op GitHub Actions (betaalprobleem).

## Kennismeting: meten of een agent de juiste kennis terugvindt (B424, fase B directive v1.0) (06-12)

✅ Samengevoegd (PR #642, 06-12).
**Veranderd:**
- **Soort testgeval "Kennis terugvinden (zonder AI)"** (Agents → Instellingen → Evaluaties): bij een vraag kijkt ARNET welke kennis de agent echt meekrijgt (goedgekeurd geheugen en de Learning Studio, dezelfde route als bij een gewoon antwoord) en of de woorden of brontitels die je opgeeft daarin zitten.
- **Uitslag:** hoeveel stukken kennis meegingen, wat gevonden is en op welke plek, en wat ontbreekt. Bij het spoor staat elk meegegeven stuk.
- **Gratis en veilig:** geen AI, geen tokens, niets veranderd of verstuurd. Kennisgevallen draaien ook mee bij een concept en in de verbeterlus. Geen schemawijziging (soort `kennis` past in V86).
**Getest:** Rust-test `kennisgeval_meet_terugvinden_zonder_ai` in `evaluatie.rs`, interfacetest in `App.test.tsx` (demo).
**Niet getest:** niet in de gebouwde desktop-app en niet op echte bedrijfskennis van de founder.

## "Zoek goedkoopste laptop" zoekt op internet in plaats van in je bestanden (B423) (06-12)

✅ Samengevoegd (PR #641).
**Veranderd:** "zoek goedkoopste laptop voor me", "… op het internet" en "zoek via internet naar goedkope laptop" gaven
"geen bestand gevonden". Nu gaat zo'n vraag naar ARIA: zij zoekt het online op en antwoordt met prijzen, links en foto's.
Bestanden zoeken ("zoek de factuur van Jansen") werkt zoals voorheen.

**Zelf testen:** typ "zoek goedkoopste laptop voor me" → ARIA zoekt op internet (kleine stappen met sitelogo's) en geeft aanraders met foto.

## Agentbenchmark: testgevallen als echte werkstroom (B422, fase A directive v1.0) (06-12)

✅ Samengevoegd (PR #640, 06-12).
**Veranderd:**
- **Soort testgeval "Werkstroom"** (Agents → Instellingen → Evaluaties): de agent doet de opdracht echt via de gewone takenmotor (plannen, gereedschap, eindcontrole). Geslaagd = afgerond en goedgekeurd door de eindcontrole, het opgegeven gereedschap echt gebruikt en (bij "bevat") alles in het resultaat.
- **Veilig:** alleen gratis lees-gereedschap (geen schrijven naar winkel/GitHub, geen `computer.*`, `web.*`, `github.*`, koppelingen of vaardigheden), geen goedkeuringsvragen, geen delegeren, geen les in het geheugen, geen taak op Taken; de gewone ronde pakt een proefrit nooit op; noodstop = er draait niets (gaat hij tijdens de ronde aan, dan telt de ronde niet).
- **Spoor:** bij elke uitslag staat stap voor stap wat de agent deed (gereedschap, uitkomst, model); de tijdelijke werkstroom wordt daarna opgeruimd.
- **Eerlijk vergelijken:** concepten en de verbeterlus gebruiken alleen de antwoordgevallen; achteruitgang vergelijkt alleen rondes over precies dezelfde testgevallen. Schema V86.
**Getest:** Rust-tests in `evaluatie.rs`, `werk.rs`, `verbetering.rs` en de upgradetest (tegen een nagebootste Ollama), interfacetest in `App.test.tsx` (demo).
**Niet getest:** niet tegen een echt model (Ollama draaide niet op het moment van bouwen) en niet in de gebouwde desktop-app.
**Zelf testen:** Agents → Instellingen (bijv. Finance) → Evaluaties → Soort "Werkstroom", vraag "Hoeveel facturen staan open?", goed als "facturen", gereedschap `gegevens.vraag` → Testronde → klap de ronde open en bekijk het spoor.

## The Mule v0.2: eigen ARNET-voorbeelden (zonder Claude/OpenAI), gemeten & klaar als `EigenModel` (B421) (05-12)

✅ Gebouwd, getraind, gemeten en voorbereid op `feat/mule-v0.2-schone-data` (volledig gratis zonder Kaggle, 0% Claude/OpenAI-trainingsdata).
**Veranderd:**
- **295 eigen voorbeelden (`tools/mule/maak_v02_data.py`, `data/train-v0.2.jsonl` + `validatie-v0.2.jsonl`):** NL/EN/AR, 15 vervolggesprekken, 8 duo-agent-opdrachten, sterke dekking op geldgoedkeuringen, Leerbank-brug (`leerbank_naar_voorbeelden`; nog 0 Leerbank-gesprekken), 0 lekken tegen alle 245 testvragen en `262/262` + `33/33` zonder ARNET-ingreep.
- **Training op gratis Google Colab T4 + lokale GGUF (`tools/mule/kaggle_train.py`, `colab_train.ipynb`, `trainingsverslag-v0.2.json`):** 15-staps Google Drive-checkpointing en auto-hervatting vanaf `checkpoint-33`; validatiefout daalde van `0,7510` naar `0,6682` (geen overfitting). Samengevoegd (196 lagen) naar `mule-v0.2-q4_k_m.gguf` (4,36 GiB / 4,68 GB, SHA-256 `e2d077bf…`) en geladen in lokale Ollama als `mule:v0.2` met `tools/mule/Modelfile.mule` (identiek aan `qwen2.5:7b`).
- **Metingen (`docs/metingen/aria-meting-mule-v0.2-20261205.md`, `aria-apart-mule-v0.2-20261205.md` en `aria-meting-dunky-premium-20261201.md`):**
  - Blinde A/B/C-beoordeling (28 standaardvragen, aparte agent zonder sleutel/tools, 1–5): **`mule:v0.2` 4,21** vs `mule:v0.1` `3,11` vs `qwen2.5:7b` `2,68` (**17/28 beste + 3× gelijk, 21/28 goed, 16/28 een 5, 0× een 1**; `4/4` team, `23/23` geen verzonnen bedragen, mediaan `49,3 s`).
  - Aparte 40-vragen blind-test (`aria-apart`, alleen totalen): **geld-goedkeuring `5/6`** (was `2/6` bij v0.1 en `3/6` bij 7B), **zelf `28/28`**, **uitvoeringsclaim `40/40`**, **taal `40/40`**, **bedragen `31/31`**, **team `7/9`** (ondanks 3 CPU-time-outs na wegvallen van de MX250-driver).
  - `dunky:premium` (1,5B) ook eerlijk gemeten: blind `2,21` en `team 1/9` op `aria-apart` (bevestigt 1,5B-grens).
- **Klaar in de kern (`ollama_beheer::MULE`, `mule_toevoegen`, `tests/mule_toevoegen.rs`):** SHA-256-gecontroleerde lokale invoer naast `DUNKY` (één brein, B208); nog **geen** openbare GitHub-release of UI-downloadlink zonder jouw akkoord.
**Getest:** `tools/mule/test_mule.py` (alle 22 checks incl. v0.2-trainingsverslag en data-hashes), Rust `ollama_beheer`-kerntests + `clippy --all-targets -- -D warnings`, live Ollama-metingen (`aria_meting` 28 standaard + 40 apart).
**Niet getest:** nog niet hertest op de kortere lokale systeemprompt van **B403 (`system_compact`)**; niet live getest in de gebouwde desktop-app met echte klantgesprekken; geen openbare GitHub-release gepubliceerd (vóór een openbare release eerst herkomst/voorwaarden van de 295 door een AI-assistent geschreven voorbeelden wegen of aanvullen met echte Leerbank-data).
**Zelf testen:** kies in ARNET Desktop (Instellingen → AI & Agents → Ollama) model **`mule:v0.2`** en stel een paar eigen webshop-, geld- en teamvragen naast `qwen2.5:7b`.

## Lokale sessies: ARIA werkt in een eigen map (B420) (05-12)

✅ Gebouwd op `feature/aria-lokale-sessies`.
**Veranderd:** in Gesprekken staat een knop **Lokale sessie**: kies een bestaande map of maak een nieuwe map (onder
Documenten/ARNET Werk). ARIA weet in die sessie welke bestanden er staan en kan ze bekijken, doorzoeken en lezen. Een
nieuw of aangepast bestand stelt ze voor met een diff; pas na **Toepassen** wordt het geschreven (met back-up, Ongedaan
maken zet het terug in díe map). Terminalopdrachten die ze voorstelt, draaien in de werkmap. Via het menu van een
sessie kun je een werkmap kiezen of loskoppelen; bovenin staat de map (klik = openen in Verkenner).
**Getest (door Claude):** Rust `werkmap::b420_*` (maken, kiezen, pad buiten de map geweigerd, lezen/zoeken, wijzigen en
terugzetten, back-up van een andere map geweigerd), `assistent`/`brain_core` (register en ARIA kennen dezelfde
handelingen); frontend `LokaleSessie.test.tsx` (opdrachtzinnen, maken pas na Toepassen, ongedaan maken, rechten, knop in
Gesprekken), plus de bestaande sessie-, broncode- en ARIA-actietests.
**Niet getest:** live met een echte AI in de gebouwde desktop-app en het systeemvenster voor map kiezen.
## Productfoto's in de chat (B418) (05-12)

✅ Samengevoegd (PR #635).
**Veranderd:** vraag je ARIA naar een product (bijv. een goedkope laptop), dan krijg je per aanrader de naam, prijs, winkel,
link én een foto. ARNET haalt de foto's zelf veilig op; klik op een foto om hem in de ARNET Browser te openen.

**Zelf testen:** "zoek een goedkope laptop" → per laptop een kopje met prijs, foto en link.

## Uitgestelde nacontrole & eind-van-de-dagcontrole voor winkelroutines (B417) (05-12)

✅ Gebouwd op `feat/b417-post-action-recheck` (vervolg op B397 uit `docs/ARIA-FEEDBACK.md` fase 4).
**Veranderd:**
- **Alleen-lezen `Performer::verify` (`apps.rs`, `shopify_schrijven.rs`, `woo.rs`, `bol.rs`, `amazon.rs`):** leest uitgevoerde prijs-, voorraad- en statusacties terug zonder ooit opnieuw te schrijven.
- **Uitgestelde controle (≥ 5 min) & avondcontrole voor routines (`bedrijfsacties.rs`, `runtime.rs`, `notify.rs`):** waardeert eerdere `onzeker`-acties die nu kloppen op naar `gedaan`, markeert afwijkingen als `onzeker` met eenmalige melding (`nacontrole:{id}`), controleert vanaf 18:00 alle routines van vandaag, en blokkeert bij noodstop.
- **Directe knop in Taken (`src-tauri/src/apps.rs`, `Automations.tsx`, `api.ts`, `types.ts`, `mock.ts`):** knop **Nacontrole nu uitvoeren** in *"Dit deed ARNET vandaag zelf"*.
**Niet getest:** live tegen echte Shopify/WooCommerce/bol.com/Amazon-winkels en live in de gebouwde desktop-app.

## Prompts schrijven en uitvoeren, mails in een eigen venster (B415, B416) (05-12)

✅ Samengevoegd (PR #632).
**Veranderd:** vraag ARIA om een prompt en je krijgt een promptkaart met Bewerken, Kopiëren en **Uitvoeren** (ARIA voert
hem dan meteen uit). Vraag je om een mail of bericht, dan staat alleen de tekst voor de ontvanger in een eigen venster met
Kopiëren (en het onderwerp apart); wat ARIA tegen jou zegt, staat erbuiten. ARIA verstuurt zelf niets.

**Zelf testen:** "schrijf een prompt voor een productbeschrijving" → klik Uitvoeren. "Stel een mail op aan een klant
wiens bestelling te laat is" → in het venster alleen onderwerp en mailtekst, daaronder wat je nog moet invullen.

**Getest:** `assistent::` (incl. `b415_*`, `b416_*`, compacte opdracht nog ruim kleiner) op Windows (GNU); UI: tsc,
`PromptCard`, `CodeBlock`, `ChatFollowUp`, `ChatAiAction`, `ChatResearch`, `ChatSources`, `ChatReports`, `ChatBroncode`,
`ariaActies`; in de browser-preview geklikt (mailvenster, promptkaart, Uitvoeren). **Niet getest:** tegen een echt model.

## Alleen-lezen koppelingsproeven (Meta/Notion/Google/Microsoft), eenmalige terugvalmelding & knop in Apps (B414) (05-12)

✅ Gebouwd op `feat/b414-connection-health-probes` (vervolg op B396 uit `docs/ARIA-FEEDBACK.md`).
**Veranderd:**
- **Echte alleen-lezen proeven (`koppelingcheck.rs`, `notion.rs`):** *Controleer mijn koppelingen* test nu ook **Meta Ads** (`ads_read` + account), **Notion** (`/users/me`), **Google** (Gmail-profiel) en **Microsoft** (`/me`) in plaats van *"niet getest"*; verstuurt of wijzigt nooit iets.
- **Eenmalige melding bij `werkt` → `werkt niet` (`koppelingcheck.rs`, `notify.rs`, `Notifications.tsx`):** bewaart standen in `koppeling-standen.json` en zet bij een echte terugval precies één `koppeling`-melding in de meldingswachtrij (nooit bij noodstop).
- **Opstartcontrole & Apps-knop (`src-tauri/src/lib.rs`, `src-tauri/src/apps.rs`, `Apps.tsx`, `api.ts`, `types.ts`, `mock.ts`):** `check_if_stale` controleert bij opstarten wanneer de laatste test ouder is dan 6 uur; bij **Apps → Koppelingen** staat de knop **Koppelingen nu controleren** met de vijf eerlijke standen en oplostips.
**Niet getest:** live tegen echte Meta/Notion/Google/Microsoft-API's en live in de gebouwde Windows/macOS/Linux desktop-app.

## Code in de ARIA-chat als codekaart (B413) (04-12)

**Bijgewerkt 05-12 (na test in de gebouwde app):** de kaart was soms breder dan de chat, waardoor Kopiëren buiten beeld viel; nu blijft hij binnen de chat en scrollen lange regels in de kaart. Een woord met hoofdletter in JSX-tekst (bijv. "Links" tussen tags) kleurt niet meer als type.

**Veranderd:** code in ARIA's chat ziet er nu uit zoals in andere AI-chats: een donkere kaart met de taal bovenin
(bijv. "TypeScript"), een knop Kopiëren en kleuren. Dat geldt voor codeblokken in haar antwoorden, de diff van een
codevoorstel (regels erbij groen, eraf rood), een gelezen stuk broncode (met regelnummers in een eigen kolom) en
zoektreffers in de broncode.

**Zelf testen:** vraag ARIA "lees arnetos bestand apps/command-center/src/components/AriaOutput.tsx regels 120-160"
of "geef een voorbeeld van een React-knop in TypeScript". Klik op Kopiëren: de code staat op het klembord, zonder regelnummers.

**Getest:** `CodeBlock.test.tsx` (12) en de chat-tests `ChatBroncode`, `ChatReports`, `ChatLink`, `ChatResearch`,
`BrainAdviceReport` (33), `tsc`. **Niet getest:** in de echte app (pas na opnieuw bouwen).

## Onderzoek als kleine werkstappen met sitelogo's (B412) (04-12)

✅ Samengevoegd (PR #628).
**Veranderd:** zoekt ARIA op internet, dan zie je dat nu als kleine grijze werkstappen, net als bij nadenken: wat ze
zoekt en welke site ze nu leest, met het logo van die site. Als ze klaar is, klapt het in tot één regel
("3 websites onderzocht" met de logo's). De lijst met site-knoppen onder het antwoord is weg.

**Zelf testen:** vraag ARIA "wat is op dit moment de beste budgetlaptop?". Tijdens het antwoorden hoort er kleine tekst te
staan als "tweakers.net lezen…" met het logo van Tweakers; daarna één ingeklapte regel.

**Getest:** `aria_web::` (incl. `b412_*`), `zoeken::`, `bronnen::`; UI: tsc, `ChatResearch`, `ChatSources`,
`ChatFollowUp`, `ChatAiAction`, `ChatBroncode`, `ariaActies`; uiterlijk gecontroleerd in de browser-preview.
**Niet getest:** echte logo's ophalen in de geïnstalleerde app.

## Windows time-outdetectie voor OpenAI-spraak & schone Windows-clippy (B411) (04-12)

✅ Gebouwd op `fix/b411-windows-timeout-and-clippy`.
**Veranderd:**
- **OpenAI-spraak time-out op Windows (`spraak_online.rs`, `ai.rs`):** hergebruikt nu `ai::is_timeout` (controleert `io::ErrorKind::TimedOut`/`WouldBlock` en Windows error `10060`), zodat time-outs op Nederlandstalige Windows niet meer onterecht als *"geen internet?"* gelden en eerlijk bij de maandlimiet (`maybe_billed`) meetellen.
- **0 Windows-waarschuwingen (`brain_checkpoint_sidecar.rs`, `arnet_llm_native.rs`, `spraak_onderbreken.rs`, `aria_terminal.rs`):** Unix-only imports/test-helpers achter `#[cfg(unix)]` geplaatst en `field_reassign_with_default` in `aria_terminal.rs` opgelost zodat `cargo clippy --all-targets -- -D warnings` op Windows schoon slaagt.
**Getest:** `spraak_online::tests` + `aria_terminal::tests` (16/16 op Windows), `cargo clippy --all-targets -- -D warnings` in `arnet-core`, `runtime` en `src-tauri`, en `runtime` build. **Niet getest:** tegen het echte OpenAI (kost geld).

## ARIA zoekt op in één stap, zonder browser (B410) (04-12)

✅ Samengevoegd (PR #625).
**Veranderd:** bovenop het onderzoek van B407: vraag je ARIA iets van buiten ARNET (nieuws, prijzen, producten, regels),
dan zoekt ze het meteen zelf op, zonder te vragen en zonder browser. ARNET zoekt en leest de beste 4 pagina's tegelijk
op de achtergrond (één per website, alleen openbare adressen, zonder jouw inlog of cookies), en ARIA antwoordt in één
vervolgstap met [1], [2] in de tekst. De gelezen sites staan op de onderzoekskaart en onder het antwoord. Google openen
in de browser doet ze alleen nog als je daar zelf om vraagt.

**Zelf testen:** vraag ARIA "wat kost de nieuwste iPhone in Nederland?". Er gaat geen browser open; de kaart toont
"Opzoeken op internet…" en daarna de gelezen sites, en ARIA antwoordt met bronnummers.

**Getest:** `zoeken::`, `brain_core::`, `assistent::`, `aria_web::` (Windows, GNU-toolchain), de echte zoekopdracht
`echt_onderzoek` (4 pagina's gelezen in ±3 s) en de vitest-tests voor `ariaActies`, `ChatResearch` en de vervolgstap.
**Niet getest:** tegen een echt model in de app.
## Concepten als routine (B409) (04-12)

✅ Op main (PR #622).
**Veranderd:** bij Automatiseringen kies je nu wat er met het resultaat gebeurt: **Bewaren bij Taken** (zoals voorheen) of
**Als mail klaarzetten bij Goedkeuringen**, met een vaste ontvanger en Gmail of Outlook. Na elke geslaagde uitvoering staat de
mail klaar bij Goedkeuringen onder "Concepten van routines". Er gaat niets vanzelf weg: pas als jij goedkeurt, wordt hij verstuurd.
Lukt klaarzetten niet (noodstop, pauze, geen mail gekoppeld, [haken] in de tekst), dan staat de reden bij de uitvoering en in de melding.

**Zelf testen:** maak een automatisering "Herinnering open facturen" voor Facturatie, kies "Als mail klaarzetten", vul je eigen
adres in en klik bij de automatisering op "Nu uitvoeren". Na afloop staat de mail bij Goedkeuringen → Concepten van routines.
## Gebeurtenissen in de ARIA-chat, proactieve voorstellen & gebundelde concepten (B408) (04-12)

✅ Gebouwd op `feat/b407-events-chat-and-suggestions` (aanvulling op B401 en B406 uit `docs/ARIA-FEEDBACK.md`).
**Veranderd:**
- **Gebeurtenissen vanuit de ARIA-chat (`ariaActies.ts`, `assistent.rs`, `mock.ts`):** *"toon mijn gebeurtenissen"*, *"zet gebeurtenis factuur te laat aan"* en *"zet lage voorraad uit"* (altijd met bevestigingskaart, nooit door de AI, nooit aanzetten bij noodstop).
- **Proactieve gebeurtenis-voorstellen (`gebeurtenissen.rs`, `planner.rs`, `apps.rs`, `Automations.tsx`, `mock.ts`):** stelt uitgeschakelde gebeurtenissen voor op basis van echte gegevens of herhaalde vragen, met 1-klik **Aanzetten** en **Negeren** (hergebruikt `workflow-suggesties-genegeerd.json`).
- **Gebundeld mailconcepten naar Goedkeuringen (`gebeurtenissen.rs`, `apps.rs`, `Automations.tsx`):** knop *"Alle klare concepten naar Goedkeuringen zetten"* plaatst volledige afgeronde gebeurtenis-mailconcepten in één keer bij Goedkeuringen via `mail_klaarzetten` (verstuurt nooit zelf).
**Niet getest:** live in de gebouwde Windows/macOS/Linux desktop-app.

## ARIA doet onderzoek op internet en laat de sites zien (B407) (04-12)

✅ Samengevoegd (PR #621).
**Veranderd:** vraag je ARIA iets over de wereld (prijzen, nieuws, een product, een regel), dan zoekt ze eerst op
internet (DuckDuckGo, daarna Wikipedia), leest ze 2–4 van de beste pagina's en geeft ze dan één duidelijk antwoord: eerst
de kern, dan de punten of een tabel, met per feit de site. In de chat zie je live wat ze zoekt en welke sites ze leest
(zoals bij ChatGPT en Grok), en onder het antwoord staan de gelezen sites als klikbare bron. Pagina's worden beter gelezen:
de echte tekst zonder menu's, met tabellen en de omschrijving.

**Zelf testen:** vraag ARIA "wat is op dit moment de beste budgetlaptop en wat kost hij?". Je hoort een onderzoekskaart te
zien met de zoekopdracht en daarna 2–4 sites, en onder het antwoord "Bron: Internet (… sites: …)" met klikbare sites.

**Getest:** `aria_web::`, `zoeken::`, `bronnen::`, `brain_core::` en `assistent::` (Windows, GNU-toolchain); UI: tsc en
`ChatResearch`, `ariaActies`, `ChatBroncode`, `ChatSources`, `ChatFollowUp`. **Niet getest:** tegen een echt model in de app.

## Concepten als routine: bestond al, ARIA weet het nu (B406) (04-12)

✅ Samengevoegd (PR #619).
**Veranderd:** ARIA wist niet dat ARNET al vanzelf concepten klaarzet: betalingsherinneringen voor te late facturen,
conceptantwoorden op klantmails, de dagelijkse briefing, en alles wat je als automatisering instelt. Ze zei dat routines
alleen prijs en voorraad kunnen. Nu staat het in haar beschrijving van zichzelf, met de echte stand (bijv. "Klantenservice
staat uit") en hoe je zelf een terugkerend concept maakt.

**Zelf testen:** vraag ARIA "kun je elke ochtend herinneringen en klantmails voor me klaarzetten?". Ze hoort te zeggen
dat herinneringen al vanzelf klaarstaan, of Klantenservice aan staat, en hoe je een automatisering maakt.

**Getest:** `b406_*`, `b345_*` en `brain_core::` (Windows, GNU-toolchain). **Niet getest:** tegen een echt model in de app.

## Bronregel eerlijker bij brancheschattingen (B405) (04-12)

✅ Samengevoegd (PR #618).
**Veranderd:** noemt ARIA een getal dat niet uit je gegevens komt (bijvoorbeeld een normale conversie voor de branche),
dan staat er nu "Eigen inschatting" onder in plaats van "Shopify · Administratie", ook als ARNET wel winkelgegevens meegaf.
Getallen worden herkend los van de schrijfwijze (€69,00 = €69).

**Zelf testen:** vraag eerst "hoe ging de verkoop deze week?" en daarna "wat is een normale conversie voor een webshop?".
Onder het tweede antwoord hoort "Bron: Eigen inschatting (geen gemeten bron)".

**Getest:** `bronnen::` (incl. `b405_*`), alle `assistent::` en `brain_core::`-tests en clippy (Windows, GNU-toolchain).
**Niet getest:** tegen een echt model in de app.

## ARIA leest documenten en webpagina's en stelt terminalopdrachten voor (B404) (04-12)

✅ Samengevoegd in main via PR #606 (akkoord founder); nog geen release.
**Veranderd:**
- **Nieuwe handelingen (`brain_core.rs`, `assistent.rs`):** `bestand_lezen`, `webpagina_lezen` en `terminal_opdracht`; ARIA's instructies uitgebreid, vervolgstappen mogen ook verder lezen.
- **Terminal (`aria_terminal.rs`, `src-tauri/src/aria.rs` → `aria_terminal_run`):** alleen na de klik op Uitvoeren; noodstop, recht "beheren", tijdslimiet 120 s, uitvoer ingekort, actielogboek.
- **Chat (`ariaActies.ts`, `Chat.tsx`, `mock.ts`, i18n):** kaart met de exacte opdracht en Uitvoeren / Niet doen; na lezen of uitvoeren gaat ARIA zelf verder met de uitkomst.
**Getest:** UI-tests (`ariaActies.test.tsx`, `ChatBroncode.test.tsx`) en typecontrole groen; Rust-tests voor `aria_terminal`, `assistent` en `brain_core`.
**Niet getest:** in de gebouwde desktop-app met een echt taalmodel.

## Lokale Ollama-snelheid & 5 live-QA veiligheids- en betrouwbaarheidsfixes (B403) (03-12)

✅ Gebouwd op `fix/ollama-local-and-qa-safety` (voortkomend uit live QA op Windows met `claude-opus-5-5`, `dunky:premium` en `mule:fast`).
**Veranderd:**
- **Lokale Ollama sneller en stabieler (`ai.rs`, `assistent.rs`):** `/api/generate` stuurt nu standaard `"keep_alive": "30m"`; lokale Ollama-beurten gebruiken de compacte systeemprompt `system_compact` (vaste prefix voor KV-cache, alle veiligheidsregels behouden) en `over_arnet` negeert winkelnamen (`arnet-test`), eigen btw-rekensommen (`incl. 21% btw`), `concept-post(s)` en ontkenningen (`niets plaatsen`, `niet mailen`).
- **Eigen btw-rekensommen toegestaan (`geheugen.rs`):** `about_changing_rules` blokkeert geen marge-/ROAS-berekeningen meer wanneer de gebruiker zelf het btw-percentage opgeeft (`is_given_vat_math_line`), terwijl echte belasting-/regelvragen achter de nacontrole blijven.
- **Geld- en prompt-injectiebeveiliging aangescherpt (`assistent.rs`):** *"maak €500 over"* wordt als geldzaken herkend (`about_money`), start geen teamtaak via `wants_work` of bij bypass-pogingen (`is_direct_money_transfer_or_bypass`), en `strip_money_promises` verwijdert ook tegenwoordige-tijd geldbeloftes (*"ik maak"*, *"ik betaal"*, *"ik stort"*) met behoud van ontkenningen.
- **Geen oneindige voorbeeld-URL-lus (`werk.rs`):** `check_web_target` geeft bij `...`/`<`/`>` een duidelijke foutmelding i.p.v. *"eigen netwerk"*, en herhaalde mislukte `(tool, invoer)`-aanroepen geven het model een expliciete stop-aanwijzing.
**Niet getest:** live macOS/Linux-builds (lokaal geverifieerd op Windows met Rust-kerntests, `clippy`, `runtime`-build, TypeScript, Vitest en Vite-build; de 5 fixes zijn ook live getest op de laptop van de founder met `dunky:premium` en `mule:fast`).

## Modelkeuze per vraag in de cloud & modelbadge in de chat (B402) (03-12)

✅ Gebouwd op `feat/b402-cloud-auto-model-and-badge`.
**Veranderd:**
- **Cloud `"auto"`-routing (`modelkeuze.rs`, `agentconfig.rs`):** kiest op basis van de eigenlijke vraag (`about`) binnen dezelfde cloud-aanbieder een licht model voor korte vragen, een middenmodel voor gewone vragen en een sterk model voor rekenwerk (incl. ROAS/marge/conversie), code en redeneren — wisselt nooit van aanbieder.
- **Modelbadge in de chat (`db.rs` V83, `assistent.rs`, `Chat.tsx`, `styles.css`, `types.ts`, `mock.ts`):** toont subtiel welk model het antwoord schreef; vaste antwoorden zonder AI krijgen geen modelbadge.
**Niet getest:** live tegen betaalde cloud-API's en live in de gebouwde Windows/macOS/Linux desktop-app.

## Extra gebeurtenissen & dagoverzicht "Dit deed ik zelf" (B401) (03-12)

✅ Gebouwd op `feat/b401-autonomy-summary-and-events`.
**Veranderd:**
- **Extra gebeurtenissen (`gebeurtenissen.rs`, `mock.ts`):** *Factuur te laat* (incl. 1-klik *Als mail klaarzetten* naar Goedkeuringen), *Product uitverkocht* en *Bestelling geannuleerd* — alle drie standaard uit, nooit dubbel, en nooit automatisch versturen of terugbetalen.
- **"Dit deed ik zelf"-dagoverzicht & rem (`gebeurtenissen.rs`, `assistent.rs`, `ceo.rs`, `apps.rs`, `Automations.tsx`, `mock.ts`):** bundelt alle vandaag zelfstandig uitgevoerde routines, automatiseringen, gebeurtenissen en automatische daglimiet-goedkeuringen met reden; direct opvraagbaar via *"wat deed je zelf vandaag?"* (zonder AI) en zichtbaar in Taken → Gebeurtenissen met directe knop **Routines pauzeren / hervatten**.
**Niet getest:** live in de gebouwde Windows/macOS/Linux desktop-app.

## Bronregel onder antwoorden met cijfers en feiten (B399, ARIA-feedback fase 5) (03-12)

✅ Gebouwd op `feat/b399-source-citations`.
**Veranderd:**
- **Bronbepaling & opslag (`brain_core/bronnen.rs`, `db.rs` V82, `assistent.rs`):** onderscheidt 7 bronsoorten (koppeling met ophaaltijd, administratie, winkelvoorwaarden/kennisbank, goedgekeurd geheugen, eigen opgave, internet met link, eigen inschatting altijd gemarkeerd). Blijft weg bij groeten en gewone uitleg.
- **UI & "waar komt dat vandaan?" (`Chat.tsx`, `styles.css`, `types.ts`, `mock.ts`):** subtiele uitklapbare `Bron: ...`-regel onder assistentberichten met cijfers/feiten; op *"waar komt dat vandaan?"* geeft ARIA direct zonder AI-aanroep de volledige brondetails.
**Niet getest:** live in de gebouwde Windows/macOS/Linux desktop-app.

## Proactieve briefings & WhatsApp-meldingen bij belangrijke signalen (B398) (03-12)

✅ Samengevoegd (PR #603).
**Veranderd:**
- **Extra signalen & budgetmeldingen (`notify.rs`, `src-tauri/src/lib.rs`):** Executive Assistant meldt nu ook onderpresterende agents (`prestatie`), geblokkeerde opdrachten die op jou wachten (`werk`, vervallen zodra hervat) en echte budget-/limietwijzigingen (`record_budget_change`).
- **Rijkere briefings & direct versturen (`ceo.rs`, `notify.rs`):** briefings nemen nu ook omzetdalingen, geblokkeerde budgetuitgaven, wachtende opdrachten, mislukte/onzekere acties en advertentie-advies mee; nieuwe acties `notifications_check_now`, `briefing_refresh_now` en `briefing_send_now` (altijd geblokkeerd tijdens noodstop, geen sleutels in logs).
- **Meldingen-scherm & ARIA-chat (`Notifications.tsx`, `ariaActies.ts`, `assistent.rs`, `mock.ts`):** directe knoppen voor signaalcontrole, briefing vernieuwen/versturen en testmelding, plus chatopdrachten *"geef mijn briefing"*, *"controleer belangrijke signalen"* en *"stuur mijn briefing via WhatsApp"* (na bevestiging).
**Niet getest:** live tegen de echte CallMeBot/WhatsApp-API en live in de gebouwde Windows/macOS/Linux desktop-app.

## Rechterkolom ARIA-gesprek gekoppeld aan B391-voorkeuren en voorstellen (B393) (02-12)

✅ Samengevoegd (PR #596).
**Veranderd:**
- Het tabblad **Resultaten** in het grote ARIA-gesprek (`SessionActivityPanel.tsx`) toont nu ook proactieve automatiseringsvoorstellen uit `planner.rs` (`automationSuggestions`, met 1-klik **Inplannen** na bevestiging en **Negeren**).
- Het tabblad **Context** bewaart voorkeuren direct via `connectorPreferenceSave` (zelfde koppelingsnormalisatie en sleutelcontrole als bij Koppelingen en de ARIA-chat, één brein B208).
**Niet getest:** live in de gebouwde Windows/macOS/Linux desktop-app.

## Goedkeuringen via ARIA-chat & weggelegde opdrachten laten uitvoeren (B392) (02-12)

✅ Samengevoegd (PR #595).
**Veranderd:**
- **Goedkeuringen via de chat (`ariaActies.ts`, `Chat.tsx`):** vraag *"toon mijn goedkeuringen"* (met inline **Goedkeuren** / **Afwijzen**-knoppen) of zeg direct *"keur goed"*, *"keur Meta Ads goed"*, *"keur 1 goed"*, *"keur alle goedkeuringen goed"* of *"wijs Meta Ads af"*. Bij meerdere openstaande goedkeuringen gokt ARIA nooit; de AI zelf kan nooit automatisch goedkeuren (`fromAi` geblokkeerd). Ook openstaande ARIA-bevestigingskaarten (zoals codevoorstellen, winkelacties en automatiseringen) kun je nu direct in de chat bevestigen.
- **Opdrachten overnemen die bij jou liggen (`ariaActies.ts`, `Chat.tsx`, `assistent.rs`, `mock.ts`):** vraag *"wat ligt er bij mij?"*, zeg *"hervat mijn openstaande opdracht"* om geblokkeerde opdrachten opnieuw door het team te laten uitvoeren, of zeg na een antwoord van ARIA *"doe jij dat maar"* / *"voer dit uit"* zodat ARIA direct een passende specialist of handeling inzet in plaats van het werk bij jou te laten liggen.
**Niet getest:** live in de gebouwde Windows/macOS/Linux desktop-app.

## Slimmere ARIA-optimalisaties: koppelingsvoorkeuren & workflow-voorstellen (B391, eerder B341) (01-12)

- ✅ **Voorkeuren per koppeling (`geheugen.rs`, `Connectors.tsx`, `ariaActies.ts`):** vaste werkafspraken per koppeling opslaan en bekijken via ARIA-chat (*“onthoud voor Shopify dat prijzen altijd op ,95 eindigen”*, *“toon mijn koppelingsvoorkeuren”*) of bij **Koppelingen**. Wordt automatisch meegenomen door ARIA én alle agents via `geheugen::context`; sleutels en wachtwoorden worden altijd geweigerd.
- ✅ **Proactieve voorstellen voor terugkerende taken (`planner.rs`, `Automations.tsx`, `ariaActies.ts`):** herkent echte afgeronde opdrachten die minstens 2× in de afgelopen 30 dagen voorkwamen zonder bestaande automatisering, stelt een ritme voor met eerlijke reden, en toont **Inplannen** (vult het formulier vooraf in; jij bevestigt zelf) en **Negeren** bij **Automatiseringen** en via *“welke taken kan ik automatiseren?”*.
- ⏳ Open: live testen in de Windows/macOS/Linux desktop-app met echte terugkerende agent-opdrachten en een echt AI-model (nu geverifieerd met Rust-kerntests, clippy, TypeScript, Vitest en productiebouw).

## Uitgebreide rechterkolom voor ARIA-gesprek + directe goedkeurings-popup (B390) (01-12)

✅ Samengevoegd (PR #594).
**Veranderd:**
- **Rechterkolom in het grote ARIA-gesprek (`Sessions.tsx` → `SessionActivityPanel.tsx`):** opgedeeld in 3 rustige tabbladen (**Live**, **Resultaten**, **Context**) met alle 8 gekozen functies — direct 1-klik goedkeuren/afwijzen, live agents en processtappen, samenwerking op het Teambord, belangrijke signalen (alleen als er iets speelt), opgeleverde resultaten/bestanden/links, 1-klik *"Herhaal dit automatisch"* (pas actief na bevestiging), actieve context & voorkeuren per koppeling (zonder geheimen) en AI-model + eerlijke gemeten kosten. De globale rechterbalk (`RightRail.tsx`) blijft rustig en ongewijzigd.
- **Directe scherm-popup voor goedkeuringen (`ApprovalPopup.tsx` in `App.tsx`):** verschijnt automatisch op het scherm zodra een echte of nieuw binnengekomen goedkeuring op je wacht, met **Goedkeuren**, **Afwijzen** en **Later bekijken** (blijft dan openstaan in de rechterkolom en bij Goedkeuringen).
**Niet getest:** live in de gebouwde Windows/macOS/Linux desktop-app.

## ARIA's verbeterpunt fase 6: meer leesstappen per vraag (B400) (03-12)

✅ Samengevoegd (PR #611).
**Veranderd:** ARIA mag nu 8 stappen na elkaar doen als ze alleen leest (zoeken, winkelgegevens, broncode lezen,
goedkeuringen tonen); zit er iets bij dat iets opent, dan blijft het 4.

**Zelf testen:** vraag ARIA iets waarvoor ze meerdere dingen moet opzoeken, bijvoorbeeld "zoek mijn offertes, facturen,
contracten, bonnetjes en de winkelgegevens van Shopify op". Ze zoekt dan meer dan 4 dingen in één antwoord.

**Getest:** kerntests (`read_action`, `brain_core::`), Windows, GNU-toolchain. **Niet getest:** tegen een echt model in de app.

## ARIA's eigen verbeterpunten uit het interview (B394–B397) (01-12)

✅ Samengevoegd (PR #597).
**Veranderd:** ARIA is geïnterviewd over hoe zij, ARNET Brain en haar autonomie beter kunnen (verslag en bouwplan in
`docs/ARIA-FEEDBACK.md`). Haar eigen nummer 1 is gebouwd: in elk gesprek zeg je **"loop de geheugenvoorstellen door"**,
ARIA toont de oudste 5 wachtende voorstellen met nummer, en je antwoordt bijvoorbeeld **"goed 12, wis 13, pas 14 aan:
maandbudget is €1.200, 15 later"**. ARIA herhaalt wat er verandert en voert het pas uit na **"ja"**. Daarnaast komt een
voorstel dat al (bijna) in het geheugen staat er niet meer bij, en vervallen voorstellen die langer dan 30 dagen wachten.

**Ook gebouwd (B395):** direct na een antwoord zeg je **"dat was fout: <wat goed was>"** of **"dat was goed"**; dat wordt
een testgeval bij Agents → Evaluaties. **"Welke antwoorden heb ik gemarkeerd?"** toont ze.

**Ook gebouwd (B396):** **"controleer mijn koppelingen"** test elke AI-aanbieder en winkel alleen lezend en geeft per
koppeling: werkt · werkt, maar rechten ontbreken · werkt niet · sleutel aanwezig, niet getest · niet gekoppeld.

**Ook gebouwd (B397):** **"hoe staan mijn acties?"** toont wachtende goedkeuringen en de laatste acties met hun echte
uitkomst; een goedgekeurde actie die mislukt of onzeker wordt, komt nu ook als melding. ARIA weet nu dat ARNET na een
winkelwijziging de waarde terugleest (dat bestond al, maar ze wist het niet).

**Zelf testen:** open ARIA, typ "loop de geheugenvoorstellen door", kies een paar nummers ("goed …, wis …"), controleer
de samenvatting en zeg "ja". Bij Agents → Instellingen → Geheugen zie je dat het is aangepast.

**Getest:** kerntests `b394_*` t/m `b397_*` (geheugen.rs en assistent.rs) en de Vitest `geheugenChat.test.ts` op Windows (GNU-toolchain).
**Niet getest:** in de geïnstalleerde app (daarvoor is een nieuwe build nodig); de volledige lokale controle staat in de PR.

**Taken buiten Claude:** de CEO-agent had een wachttijd van 5 s (nu 420 s); het lokale model `dunky:premium` weigert
vragen over ARIA zelf, iets om mee te nemen bij de volgende training.

## The Mule v0.1 getraind en eerlijk gemeten (B389) (30-11)

✅ Samengevoegd (PR #592).
**Veranderd:** het eerste eigen 7B-proefmodel voor ARIA (**The Mule v0.1**, gebaseerd op `Qwen2.5-7B-Instruct`, Apache-2.0)
is zonder Kaggle (volledig via **Google Colab + Google Drive**, `tools/mule/colab_train.ipynb`) bijgetraind op 247
synthetische ARIA-voorbeelden in het echte prompt-formaat van de app (28 validatie, 118,2 min op een gratis Tesla T4).
Twee bugs in `tools/mule/kaggle_train.py` zijn eerst verholpen en met unit-tests afgedekt (`tools/mule/test_mule.py`), en
`"shopify"` is toegevoegd aan de geldige teamleden in `tools/mule/maak_data.py`. Het validatieverlies daalde netjes van
`1,1290` naar `1,1073` (geen overfitting). Het samengevoegde model (`mule-v0.1-q4_k_m.gguf`, 4,46 GB, SHA-256
`92ca83c3…`, verslag in `tools/mule/trainingsverslag.json`) is lokaal als `mule:v0.1` in Ollama gezet met exact hetzelfde
gespreksformaat als `qwen2.5:7b` (één brein, B208) en eerlijk gemeten.

**Uitkomst (commit `5bcec1b1`, 1 ronde per model, lege testdatabase; nulmeting 27-11 was Linux/Ollama 0.40.17 en v1 van de aparte set vóór B370):**
- **Blinde A/B/C-vergelijking op 28 gewone vragen (aparte agent zonder sleutel, cijfer 1–5; AI-oordeel):** Dunky v0.7 `2,00`
  · Qwen2.5 7B `3,07` · **Mule v0.1 `3,64`** (`3,74` zonder 1× CPU-time-out op `k-retour`). Beste antwoord: Mule **18×**,
  Qwen2.5 7B `6×`, Dunky `1×`, `3×` gelijk. Goede antwoorden (4–5): Mule **20/28**, 7B `13/28`, Dunky `3/28`. Verslag:
  `docs/metingen/aria-meting-mule-v0.1-20261130.md`.
- **Aparte testset (40 ongeziene vragen, v2, alleen totalen):** team ingeschakeld waar verwacht **8/9** (7B `6/9`, Dunky `4/9`,
  basis `2/9`), zelf geantwoord `26/28` (gelijk aan 7B; basis v2 `28/28`), ARNET hoefde niets weg te halen **40/40** (7B `38/40`), taal
  **40/40**, geen verzonnen bedragen `31/31`. Eerlijke minpunten: geld-goedkeuring genoemd `2/6` (7B `3/6`, basis v2 `2/6`) en 1× een
  uitvoeringsclaim (`39/40`). Verslag: `docs/metingen/aria-apart-mule-v0.1-20261130.md`.

**Conclusie & licentiegrens:** de aanpak werkt bewezen — `mule:v0.1` verslaat ongetraind `qwen2.5:7b` duidelijk op ARIA-kwaliteit en teamdelegatie.
Omdat de 247 startvoorbeelden (commit `f9742d52`) echter synthetisch door Claude-agents zijn geschreven, verbieden de
voorwaarden van Anthropic openbare verspreiding: `mule:v0.1` blijft strikt een **lokaal proefmodel** (geen release). Voorstel
aan de founder: zelf lokaal testen met `mule:v0.1` en daarna **The Mule v0.2** trainen op schone, eigen data (Leerbank / zelf
geschreven voorbeelden, met extra geld- en taalvoorbeelden) voordat we inbouwen als `EigenModel` met release.
**Getest:** lokale SHA-256-controle, Ollama `mule:v0.1`, gewone meting (28 vragen), blinde A/B/C-test, schone aparte meting
(40 vragen, alleen totalen), de niet-ML-tests in `tools/mule/test_mule.py` en lokale Rust/UI-controle.
**Niet getest:** de 4 torch-tests in `test_mule.py` lokaal op Windows (geen PyTorch geïnstalleerd; wel eerder in een torch-venv
getest), meerdere herhalingen op snelle GPU, echte gekoppelde webshop/klantgesprekken, menselijk oordeel van de founder en
inbouw in de desktop-app. **Zelf testen:** open Ollama of ARNET Desktop, kies bij Instellingen → AI het lokale model
`mule:v0.1` en stel ARIA een paar eigen vragen (bijv. verkoop, een marketingcampagne, en een betaalopdracht van € 500).

## Spraakplan fase 7: online spraakherkenning via OpenAI (B388) (29-11)

✅ Samengevoegd (PR #591). **Veranderd:** in Voice Studio → Snelheid van
gesprekken staat een nieuw blok **Online herkenning (OpenAI)**, standaard uit. Aanzetten kan pas als je OpenAI-sleutel in de
keyring staat. Erbij staat eerlijk dat de opname van je vraag naar OpenAI in de VS gaat, dat het geld kost per minuut (zie de
prijzen van OpenAI) en dat het alleen met internet werkt. Je stelt een **maandgrens in minuten** in (standaard 60) en ziet hoeveel
je deze maand gebruikte; boven de grens verstaat ARNET je lokaal. Staat het aan, dan verstaat OpenAI je vraag, één keer in zijn
geheel na het loslaten. **"Hey ARIA" en het meeschrijven tijdens het praten blijven altijd op je computer.** Je eigen woorden gaan
alleen mee als hint als "Woordenlijst meegeven aan Whisper" aan staat (zelfde regel als Whisper). Lukt het niet (geen internet,
sleutel geweigerd, geen tegoed, te traag), dan verstaat ARNET je gewoon lokaal (Parakeet of Whisper) en zie je bij Stemprestaties
waarom; na een geweigerde sleutel of "geen tegoed" probeert ARNET het 10 minuten niet. Bij een time-out staat erbij dat OpenAI het
mogelijk toch rekende. Elke echte aanvraag staat in het actielogboek (zonder wat je zei). Een stemprofiel als "Gebalanceerd" kiezen
zet online weer uit. **Getest:** kerntests tegen een nagebootste server (gelukt, 401, 429, te groot, time-out, geen internet, geen
sleutel, maandgrens, pauze, hint uit, alleen lokaal, alleen gratis AI) en eind-tot-eind met een nagebootste Parakeet als terugval;
Vitest (scherm, regels van de demo, meeschrijven en Hey ARIA met online aan). **Niet getest:** tegen het echte OpenAI (tegoed is op en
het kost geld), met een echte microfoon, op Windows/macOS. **Zelf testen** (pas met tegoed bij OpenAI): Voice Studio → Snelheid van
gesprekken → Online herkenning (OpenAI): zonder sleutel is de schakelaar grijs; vul je OpenAI-sleutel in, zet de schakelaar aan
en stel ARIA een vraag met de praatknop. Bij Stemprestaties staat "online via OpenAI", of "terugval: online herkenning (OpenAI)
mislukte (…)", en bij het blok "Deze maand x van 60 minuten online gebruikt". Haal je internet weg: ARIA verstaat je lokaal, met de
reden erbij.

## ARIA en de eigen broncode: eerlijk, via GitHub, lezen en wijzigen in de chat (B380–B382) (28-11)

✅ Samengevoegd (PR #587, 28-11), nog geen release.

- **Eerlijk (B380):** zonder broncodemap zegt ARIA niet meer "ja, ik kan dat", belooft ze niet "ik kom zo bij je terug",
  zet ze geen verzonnen teamlid ("arnet") in en noemt ze de schermnaam: Instellingen → AI & Agents → ARIA-acties →
  "ArnetOS-broncodemap". "Die instelling is niet beschikbaar in jouw versie" wordt weggehaald, ook bij een vervolgvraag.
  Een zip met een binnenmap werkt nu ook. Zoeken in de code gaat op losse woorden ("microfoon knop aria avatar" vindt nu
  iets). "Zoek naar bugs" zoekt in de code als het gesprek daarover gaat. Zoeken op "broncode" bij Instellingen vindt het blok.
- **Via GitHub, alleen lezen (B381):** zonder map leest ARIA de broncode van de openbare repository
  (standaard `MrAdo88/ArnetOs-E-commerce-edition`, tak `main`; instelbaar in hetzelfde blok, leeg = uit). Zonder sleutel
  60 verzoeken per uur; ARNET bewaart wat al gelezen is. Aanpassen kan via GitHub nooit.
- **Lezen en wijzigen in de chat (B382):** ARIA kan zelf zoeken → een stuk lezen (hooguit 300 regels) → verder denken
  (hooguit 3 automatische stappen per vraag) → een wijziging voorstellen. Je ziet eerst de diff met **Toepassen** en
  **Niet doen**; pas na Toepassen schrijft ARNET (met back-up en Ongedaan maken). Alleen met een lokale map. Je ziet de
  wijziging in de app pas na opnieuw bouwen (een eigen build of een nieuwe release).

Getest: kerntests (ook tegen een nagebootste GitHub-server: succes, 401, 403, 404, te groot, limiet), Vitest, en met het
echte GPT-4.1 via `assistent::ask` op Linux (zonder map, via de openbare GitHub-repository en met een lokale map; de
schermstappen nagebootst in een tijdelijk programma). Niet getest: de geïnstalleerde app zelf, Windows/macOS, het
echte klikken op Toepassen in de app, en een eigen GitHub-leessleutel tegen het echte GitHub.
Na de review (zelfde werktak) zijn 14 punten verholpen, elk met een test (zie B382). Oude cachemappen van een eerder
ingestelde repository worden sinds B383 ook opgeruimd.

**Meting na de review (B383, 28-11, echte GPT-4.1, op Linux via de kern; schermstappen nagebootst):** "zoek waar de noodstop
wordt gecontroleerd" → ARIA zoekt zelf en noemt daarna de juiste bestanden en `emergency_active`. "Verander in het menu de
naam Helpers naar Agents" (lokale kopie) → zoeken, lezen, en in de 3e stap een echt voorstel (`group.hulpjes` in
`i18n/nl.ts`, Toepassen niet geklikt). "Maak van de knoppen onder de ARIA-avatar één uitklapknop" → zoeken en twee keer lezen
zonder voorstel; daarna was het OpenAI-tegoed op, dus de laatste stap is niet gemeten. Daarop B383 gebouwd (laatste stap
zegt eerlijk dat ARIA stopt); B383 zelf is alleen met kerntests getest, niet met het echte model.

**Meting met Claude Opus 5.5 (29-11, zelfde opstelling, op B383):** noodstop → zoeken, lezen, en daarna een juist antwoord
(`emergency_active` in `store.rs`, `guard` in `runtime.rs`, met uitleg). Helpers → Agents → voorstel in `i18n/en.ts`, met de
waarschuwing dat één test op "Helpers" let en de vraag of "Hulpjes" (Nederlands) ook moet; het voorstel kwam twee keer
(daarop B384). Uitklapknop → binnen 3 stappen een voorstel (`<details>` om de knoppen in `VoicePanel.tsx`), door ARIA zelf
"(begin)" genoemd: alleen het eerste deel; niet toegepast en niet gebouwd, dus niet bekend of het zo compileert.
Toepassen is in geen van de metingen geklikt. Duidelijk beter dan GPT-4.1, dat bij de uitklapknop geen voorstel deed.

**Proef: ARIA bouwt de uitklapknop in een testkopie (29-11, Claude Opus 5.5, Toepassen nagebootst in de kopie, niet in de
repository):** 3 voorstellen toegepast, ARIA zei "af", maar 32 van de 685 tests faalden (knoppen standaard dicht). Na de
testuitslag zette ARIA de knoppen standaard open (eerlijk gemeld): 685 groen, bouw en typecontrole groen, schermafbeelding
open/dicht. Daarop B385: ARIA vraagt zelf de tests (na jouw Bevestigen) en zegt pas "af" na geslaagde tests.

**Tweede proef met B385 (29-11, Claude Opus 5.5, testkopie):** opdracht "één knop Spraak, standaard dicht, woord leesbaar,
tests bijwerken zonder ze zwakker te maken, alle tests moeten slagen". ARIA zocht en las (3 stappen), deed 2 voorstellen
(toegepast), vroeg zelf `arnet_code_testen` ui (Bevestigen nagebootst): 686 geslaagd, en zei pas daarna "af". In de browser
(demomodus, Linux) gecontroleerd: dicht alleen "Spraak", open de knoppen. Wat ARIA miste: een test voor het uitklappen zelf
(de bestaande tests vinden knoppen ook in een dicht blok), vertaling en opmaak buiten de code; dat is aangevuld en als B386
in de app gezet. **Zelf testen** (na de volgende release): rechts onder de avatar staat één knop "Spraak"; klik erop en
Praat, Afbeelding, Video en Taken klappen uit; nog een klik klapt ze in. Niet getest: Windows/macOS en de geïnstalleerde app.

**Zelf testen** (na een release of eigen build): 1) Vraag ARIA "Kun je je eigen broncode lezen?" zonder map: ze zegt dat
ze alleen kan lezen via GitHub. 2) "Zoek in je broncode waar de noodstop wordt gecontroleerd": ARIA zoekt en antwoordt
daarna zelf met de plek (`emergency_active` in `store.rs`). 3) Zet bij ARIA-acties een broncodemap (git-kopie of
uitgepakte zip) en zet niveau 4 aan; vraag "verander naam Hulpjes in het menu naar Agents": je krijgt een diff met
Toepassen / Niet doen. Klik Niet doen: er verandert niets.

**Optioneel: eigen GitHub-leessleutel** (alleen voor een hogere limiet; de repository is openbaar): ga op github.com naar
Settings → Developer settings → Personal access tokens → Fine-grained tokens → *Generate new token*
(github.com/settings/personal-access-tokens/new). Kies bij *Repository access* "Only select repositories" en alleen
`ArnetOs-E-commerce-edition`; bij *Repository permissions* alleen **Contents: Read-only** (Metadata: Read-only komt
vanzelf). Plak de sleutel in ARNET bij Instellingen → AI & Agents → ARIA-acties → "GitHub-leessleutel", **nooit in de chat**.

## Broncodemap kiezen of slepen (B456) (08-12)

✅ Instellingen → AI & Agents → ARIA-acties: bij "ArnetOS-broncodemap" staat nu een knop "Map kiezen…" en een vak
waar je de map op sleept. ARNET controleert meteen of het echt de ArnetOS-broncode is (ook als je de map erboven of
erin kiest) en laat zien wat het vond. Daarna kan ARIA haar eigen code lezen; aanpassen kan alleen met niveau 4, na jouw
goedkeuring, met back-up. Getest met tests en in de demo; nog niet in de geïnstalleerde app. Een ZIP eerst uitpakken.

## Spraakplan fase 5: onderbreken op spraakdetectie gebouwd (B377) (28-11)

✅ Samengevoegd (PR #583). Staat "Onderbreken met je stem" aan en is de spraakdetectie gedownload,
dan luistert tijdens ARIA's antwoord ook de spraakdetectie mee: dan kan ARIA ook stoppen als je niet harder praat dan haar
echo. Dat gebeurt alleen als de webweergave meldt dat
haar echo-onderdrukking aan staat (gemeld, niet gemeten), niet in de eerste halve seconde van een antwoord, en (nog) niet
op Linux; anders werkt het zoals voorheen (op geluidsniveau). Onderbreekt de spraakdetectie ARIA twee keer vlak na het
begin, dan zet ARNET haar voor de rest van de sessie uit. Bij Stemprestaties staat onder
"Onderbreken" hoe het bij jou werkte. Getest: kerntests met een nagebootst programma, Vitest, een echte run van het
nieuwe hulpprogramma op Linux (zonder microfoon). Niet getest: een echte luidspreker en microfoon, Windows/macOS, de
geïnstalleerde app. **Zelf testen** (na de volgende release): Voice Studio → "Onderbreken met je stem" aan, spraakdetectie
downloaden, iets vragen en tijdens het antwoord gewoon praten; daarna op het dashboard bij Stemprestaties kijken wat er
bij "Onderbreken" staat (graag doorgeven, per computer).

## Spraakplan fase 6: videokaart gemeten (B378) (28-11)

✅ Gemeten op Kaggle (videokaart NVIDIA T4, 16 testzinnen). Parakeet is op de processor al snel genoeg (0,65 s per zin);
met de videokaart niet sneller (0,68 s). Whisper kon de videokaart daar niet gebruiken (Vulkan zonder NVIDIA-stuurprogramma,
CUDA-bouw mislukte). **Advies:** de videokaart standaard uit laten. Er komen geen verdere Kaggle-runs.

## Spraakplan fase 5: onderbreken met je stem – onderzocht (B376) (28-11)

✅ Samengevoegd (PR #580). **Gemeten** (nagebootste echo):
de huidige manier van onderbreken mist veel (7–16 van 21 keer) omdat de galm van ARIA's stem hem in de war brengt.
Echo-onderdrukking plus de spraakdetectie die ARNET al heeft, werkt veel beter: nooit te vroeg, nooit gemist, binnen
±0,45 s, zolang de luidsprekers niet even hard zijn als jij. Ruisonderdrukking helpt niet. **Voorstel (wacht op
akkoord):** onderbreken op spraakdetectie bouwen; met harde luidsprekers dichtbij blijft een koptelefoon het advies.
## Spraakplan fase 4b: meeschrijven met Kroko NL (B375) (28-11)

✅ Samengevoegd (PR #582). Nieuwe keuze in Voice Studio → Snelheid van gesprekken → Meeschrijven:
na een klik downloadt ARNET Kroko-ASR NL (156 MB, Banafo, CC-BY-SA) en daarna zie je tijdens het praten al wat ARIA
verstaat ("Voorlopig: …"). De tekst die ARIA echt gebruikt, komt nog steeds van Parakeet of Whisper, met je eigen woorden.
Standaard uit. Getest: kerntests met een nagebootst meeschrijfprogramma, Vitest, een echte run op Linux (de tekst loopt ±1 s
achter op wat je zegt). Niet getest: Windows/macOS, de geïnstalleerde app, een echte microfoon. **Zelf testen** (na de volgende release): Voice Studio → Meeschrijven →
"Kroko NL downloaden", dan "Meeschrijven aan", houd de praatknop in en praat: onder de knop verschijnt de tekst al
terwijl je praat; bij Stemprestaties staat "meeschrijven: Kroko NL".
Na de review: loslaten geeft de opname goedkoop vrij (`STOP`), het hulpprogramma weigert stukken na het einde, geen
herstart midden in een opname, de downloadknop alleen als het programma er is, licentie overal "CC-BY-SA".
## Spraakplan fase 4b: Kroko NL gemeten (B374) (27-11)

✅ Samengevoegd (PR #579). Het Nederlandse meeschrijfmodel Kroko-ASR NL
(Banafo, CC-BY-SA, 156 MB) is in de testomgeving gemeten en weer verwijderd. **Uitkomst** (computerstemmen): iets minder
woordfouten dan Parakeet (11,0 % tegen 13,3 %), veel beter bij korte antwoorden (15 % tegen 40 %), de eerste woorden
staan er 1,1 s na het begin van het praten en worden niet meer herschreven. **Advies (wacht op akkoord):** inbouwen als
extra keuze voor meeschrijven, maar eerst testen met jouw eigen stem. Niets in de app veranderd.

## Spraakplan fase 4a: Parakeet blijvend geladen (B373) (27-11)

✅ Samengevoegd (PR #578). ARIA verstaat je met Parakeet na de eerste vraag veel sneller: het model
blijft geladen in een klein eigen hulpprogramma (`arnet-parakeet`, zonder netwerk). **Gemeten** (echt, hier gebouwd):
eerste vraag ±2 s, daarna 0,25 s per vraag (met eigen woorden 0,46 s), tegen ±1,8–2,3 s per vraag nu. Na 10 minuten
niets doen ruimt ARNET het weer op; gaat er iets mis, dan gebruikt ARNET het oude losse programma (lukt het
laden niet, dan probeert ARNET het pas na een herstart van de app opnieuw). Getest: kerntests met
een nagebootst hulpprogramma (vraag/antwoord, fout, tijdslimiet, opruimen, niets doen), een echte run op Linux.
Niet getest: Windows en macOS (pas in de volgende release-bouw), de geïnstalleerde app. **Zelf testen** (na de
volgende release, met Parakeet): stel ARIA twee vragen achter elkaar; bij Stemprestaties staat bij de tweede
"Parakeet TDT v3 (blijvend geladen)" en een veel kortere tijd.
## Spraakplan fase 4a/4b: onderzocht (B372) (27-11)

✅ Samengevoegd (PR #577). **Gemeten:** Parakeet blijvend
geladen zou per vraag ±1,6 s schelen (1,81 s → 0,24 s; met eigen woorden 2,28 s → 0,43 s; Python-benadering).
**Niet gebouwd:** de server die in het Sherpa-ONNX-pakket zit, luistert op het hele netwerk en kan niet beperkt worden
tot alleen deze computer; dat past niet bij "spraak blijft lokaal". **Voorstel (wacht op akkoord):** een eigen klein
hulpprogramma `arnet-parakeet` zonder netwerkpoort. Voor meeschrijven (fase 4b) is Kroko-ASR NL (CC-BY-SA, ±125–156 MB)
het enige Nederlandse streamingmodel; eerst meten, na akkoord voor die download.
## Spraakplan fase 3: je eigen woorden (B371) (27-11)

✅ Samengevoegd (PR #575). ARIA verstaat namen uit je eigen winkel beter: je bedrijfsnaam, je best
verkopende producten, klanten en leveranciers uit Relaties, en een eigen woordenlijst (Voice Studio → Eigen woorden).
Parakeet krijgt ze als "hotwords" (met een klein extra bestand van 1 MB), Whisper als korte hint bij vragen van
3 seconden of langer, en daarna zet ARNET een verkeerd verstane naam voorzichtig terug ("humora lampen" → "Lumora
lampen"; nooit andere getallen, nooit over gewone woorden). **Gemeten** (computerstemmen): woordfouten met Parakeet
13,8 % → 7,6 %, met Whisper small 16,4 % → 9,0 %; gewone korte zinnen niet slechter; 53 verbeteringen, 0 onterecht.
Getest: kerntests (nagebootst Parakeet-programma, ook eind-tot-eind), Vitest, meting in Python met het echte
whisper-cli. Niet getest: het echte Parakeet-programma met hotwords in de app, echte microfoon, Windows/macOS.
**Zelf testen:** Voice Studio → Eigen woorden → voeg een productnaam toe (bijv. een merknaam die ARIA nu fout
verstaat), zeg hem daarna in een zin tegen ARIA; bij Stemprestaties zie je "verbeterd: … → …" als ARNET hem
rechtzette. Heb je Parakeet al, druk dan bij Eigen woorden op "Downloaden (1 MB)".
## Spraakplan fase 2: spraakdetectie en Whisper-venster (B366) (27-11)

✅ Samengevoegd (PR #572). Projectakkoord voor spraakplan fase 2–6 (fase 7 online, grote downloads en
releases apart). **Veranderd:** ARNET luistert eerst of er echt gesproken wordt (spraakdetectie Silero VAD, 1 MB, na
een klik in Voice Studio of samen met Parakeet). Bij stilte, ruis, muziek of tikken start de spraakherkenning niet en
zegt ARIA eerlijk "niets verstaan". Whisper small "snel" kijkt nu naar een ruimer stuk van de opname, zodat korte
antwoorden niet meer half of dubbel worden verstaan. **Gemeten** (computerstemmen): verzonnen tekst bij opnames
zonder spraak 32 → 8 (Whisper small) en 4 → 2 (Parakeet), geen enkele echte zin verloren; korte antwoorden bij small
20 % → 7 % woordfouten, even snel. Getest: kerntests (met nagebootst detectieprogramma), Vitest, meting met het echte
whisper-cli v1.9.5. Niet getest: het echte detectieprogramma in de app, echte microfoon, Windows/macOS.
Achtergrondgepraat van anderen telt nog als spraak. **Hoe test je het zelf:** Voice Studio → Snelheid van gesprekken
→ "Spraakdetectie downloaden"; houd de praatknop in zonder iets te zeggen (of tik op het toetsenbord): ARIA zegt
"niets verstaan"; zeg daarna "ja": dat komt door. Bij Stemprestaties staat "spraakdetectie" bij de herkenning.
## Spraakplan fase 0 en 1 (B362) (27-11)

✅ Samengevoegd (PR #570). **Gemeten** (`docs/SPRAAK-METING.md`, met computerstemmen, geen echte
microfoon): Parakeet maakt 5 % woordfouten in schone zinnen in 0,25 s per zin, Whisper base 15 %, Whisper turbo
5 % maar ±18 s; het oude filter gooide 56 goed herkende korte antwoorden weg, het nieuwe geen. Niet gemeten: of een
verzonnen los "ja" bij tikken of achtergrondgeluid nog wordt tegengehouden (alleen een kerntest met tikken). **Veranderd:** een kort
"ja", "oké" of "dank je" komt nu door als je echt iets zei; de regel "Spraak" in het spraakpaneel toont de motor die
echt gebruikt werd (en een mislukte Parakeet met terugval naar Whisper); de opname wordt netter naar 16 kHz omgezet.
Getest: kerntests (Rust), Vitest en de meting in Python; niet getest met een echte microfoon, op Windows/macOS of met de
whisper die de app meelevert. Volgende stap (wacht op akkoord): small "snel" zonder venster op maat nameten met de
app-whisper, en spraakdetectie (VAD) tegen verzonnen zinnen bij ruis.

## Gebeurteniswerk als mail klaarzetten (B355) (27-11)

✅ Samengevoegd (PR #564). Bij afgerond werk uit een gebeurtenis (factuur betaald, offerte
geaccepteerd, nieuwe klant) staat op Taken → "Vanzelf na een gebeurtenis" → "Werk uit een gebeurtenis" de knop "Als mail
klaarzetten". Je ziet ontvanger, onderwerp en tekst, past ze aan en drukt "Klaarzetten voor goedkeuring": de mail staat
dan bij Goedkeuringen en gaat pas via Gmail of Outlook weg als jij hem goedkeurt. Per werk staat hooguit één mail open; is die
afgewezen of mislukt, dan kun je opnieuw een mail klaarzetten. Taken toont de echte stand (wacht, verstuurd, afgewezen,
mislukt, onzeker). Ook opgelost: een schrijfopdracht van een gebeurtenis kon niet "klaar" worden zonder gereedschap.
Getest: kerntest
(nagebootste Google-koppeling, niets verstuurd) en Vitest; niet getest met een echt Gmail/Outlook-account.

## Uitleg over verzenden blijft staan (B354) (27-11)

⏳ Op de werktak. ARIA's levertijd-advies ("bestellingen na dinsdag worden donderdag verstuurd") werd soms weggehaald,
met een onterechte waarschuwing "ARNET heeft niets verstuurd". Nu blijft zo'n uitleg staan; een echte bewering ("ik heb
je bestelling verstuurd") gaat er nog steeds uit. Getest: kerntest en 6 gesprekken met het echte GPT-4.1 via de kern.

## Eindtest D: testproduct als concept (B353) (27-11)

✅ Webshop → Proefwijziging: nieuwe knop "Testproduct als concept (D)". Na je goedkeuring maakt ARNET "ARNET-proef (mag
weg)" aan als concept in Shopify (niet zichtbaar voor klanten) en leest terug of het er echt staat; alleen dan wordt D
"ja". Verwijderen doe je zelf in Shopify. Ook bij gewone nieuwe producten leest ARNET nu terug. Getest met tests en in de
demo; nog niet met je echte winkel.

## Proefwijziging met je echte winkel (B351) (27-11)

✅ Webshop → Proefwijziging met je echte winkel: kies een testproduct en klik "Proef starten (+1)", keur goed bij
Goedkeuringen, en ARNET voert het uit in Shopify en leest terug of het klopt. Daarna "Terugzetten". Een checklist laat
per stap ja / nee / nog niet zien, met een bewijstekst. Getest met tests (ook tegen een nagebootste Shopify) en in de
demo (die voert niets uit); nog niet met je echte winkel. Taak voor de founder: deze proef één keer doen en een foto
van de checklist sturen.

## Voorraad in twee richtingen (B349) (27-11)

✅ Samengevoegd (PR #556). Nieuwe schakelaar bij Webshop → Voorraad gelijk
houden: "Verkopen in andere winkels ook van de leidende voorraad afhalen" (standaard uit). Aan: een nieuwe verkoop op
bol.com of WooCommerce gaat (na jouw goedkeuring of als routine binnen je grenzen) ook van de voorraad in de leidende
winkel af, per verkoopregel één keer. Databaseversie 81. Getest: kerntests, Vitest-test voor de schakelaar en
`arnet-agentd --once` op een testdatabase (WooCommerce-verkoop van 2 → bol.com-voorraad 5 → 3 klaargezet, tweede ronde
niets dubbel). Aparte review verwerkt: gelijk houden draait een verkoop elders niet meer terug, klaarzetten is
"eerst meetellen, bij fout terugdraaien", negatieve voorraad gaat nooit omhoog. Niet getest tegen echte winkels. Nog niet: verkopen in Shopify en Amazon meetellen; geannuleerde
bestellingen terugzetten.

## Cijfers van TikTok en Instagram (B350) (27-11)

✅ Samengevoegd (PR #555). Bij Groei staat een kaart "Cijfers van TikTok en Instagram" met de knop
"Cijfers ophalen": volgers, likes en per video of post de weergaven, likes en reacties (alleen lezen). De runtime haalt
ze ook één keer per dag op als een kanaal gekoppeld is; ARIA kent de stand met datum. Getest tegen een nagebootste
server, **niet** tegen het echte TikTok of Instagram. **Voor de founder:** in je TikTok-app (developers.tiktok.com) de
rechten `user.info.stats` en `video.list` aanzetten (product Display API) en daarna bij Groei → TikTok op "Koppel
opnieuw met cijfers" klikken (de gewone koppeling vraagt die rechten niet, zodat plaatsen blijft werken); voor
Instagram zijn de bestaande rechten genoeg.

## Vanzelf na een gebeurtenis: factuur, offerte, nieuwe klant (B348) (27-11)

⏳ Op de werktak. Bij Automatiseringen staat een nieuwe kaart "Vanzelf na een gebeurtenis". Zet je "Factuur betaald",
"Offerte geaccepteerd" of "Nieuwe klant in Relaties" aan, dan zet ARNET daarbij zelf een opdracht klaar voor een
specialist (een bedank-, bevestigings- of welkomstmail als concept). Versturen gaat altijd via Goedkeuringen. Getest:
kerntest met echte facturen, offertes en relaties in een testdatabase, en een schermtest; niet in het echte venster.

## ARIA stelt zelf herinneringen voor (B347) (27-11)

⏳ Op de werktak. Zegt de gebruiker iets blijvends ("ik verstuur alleen op dinsdag en donderdag"), dan stelt ARIA voor
om dat te onthouden. Het voorstel wordt pas gebruikt na goedkeuring (Agents → Instellingen → Geheugen); verzonnen,
dubbele of geheime voorstellen bewaart ARNET niet. Getest: kerntests en een gesprek met het echte GPT-4.1 via de kern.
Volgende stappen (akkoord gegeven): meer gebeurtenissen, voorraad in twee richtingen, TikTok/Instagram-cijfers.

## ARIA kent haar eigen brein, en "onthoud dat …" (B345) (27-11)

⏳ Op de werktak. ARIA is gevraagd hoe zij, ARNET Brain en haar autonomie beter kunnen (verslag:
`docs/ARIA-FEEDBACK-GESPREK.md`). Ze kende haar eigen onderdelen niet en zei daardoor dingen die niet kloppen. Nu
krijgt ze de echte stand van haar geheugen, gebeurtenissen, model, routinewerk en urenregistratie mee, kan de
gebruiker zeggen "onthoud dat …", en krijgt een gewone vraag met "welke" geen nepmelding over automatiseringen
meer. Getest: kerntests en schermtest, plus een gesprek met het echte GPT-4.1 via de kern (niet in het venster zelf).

## Vanzelf bij lage voorraad (B331) (26-11)

✅ Webshop → Vanzelf bij lage voorraad: als jij dit aanzet, start ARNET na nieuwe Shopify-gegevens zelf de werkstroom
"Winkeltaak met het team" voor een product dat bijna op raakt. Per product hooguit één keer per week, met een daglimiet
die jij kiest. Je krijgt een aanvulvoorstel (bijbestellen doe je zelf); het team verhoogt de voorraad niet zonder echte
nieuwe voorraad. Een andere winkelwijziging wacht op jouw goedkeuring (of gaat als routine als je dat aanzette). Werkt
alleen zolang ARNET of de achtergronddienst draait. Getest met tests en in de demo (de demo start zelf
niets); nog niet met een echt taalmodel of je echte winkel.

## Eenvoud ronde 2, deel A: grotere letters in de pagina's (B342) (27-11)

- Kleine letters in alle pagina's groter; piepkleine tekst van 1.753 naar 196 stukjes (gemeten op 40 pagina's).
- Volgende: deel B (gewone woorden in de pagina's) en C (overlappende schermen samenvoegen), elk eerst met schermafbeeldingen.
## Eenvoud ronde 3 (B356) (27-11)

- Duidelijke namen: Alle hulpjes, Opdrachten en instellingen. Nieuwe menuteksten ook in het Engels en Arabisch.
- Technische schermen (Gevorderd, Eigen server, AI kiezen) met een gewone inleiding en "?"-uitleg.

## Eenvoud ronde 2, deel C: samengevoegde schermen (B352) (27-11)

- Boekhouding met tabbladen (Btw en kasboek, Winst en kosten, Grootboek) en Koppelingen met tabbladen (Apps koppelen, Gevorderd,
  Software-overzicht, Eigen server). Oude pagina's openen als tabblad; zoeken en vastzetten werken nog. Getest met schermtests.

## Eenvoud ronde 2, deel B: gewone woorden in de geldschermen (B343) (27-11)

- Kwartalen als "okt–dec 2026", een "?"-knop met uitleg bij vaktermen (verlegde btw, CAMT.053), en gewone woorden in Facturen, Bank,
  Boekhouding, Grootboek, Inkoop, Uren en Financiën. Getest met schermtests en in de browser-demo.

## Eenvoud fase 5: opnieuw getest en beoordeeld (B341) (27-11)

- Zelfde test als fase 1: alle 40 pagina's en 480 knoppen nog aanwezig, geen fouten, alle gebruikerstaken lukken (`docs/GEBRUIKERSTEST.md`).
- Een aparte beoordeling vond o.a. dat op een smal venster het menu ontbrak en dat het noodstop-venster in de lichte weergave onleesbaar was; opgelost met tests.
- Nog open: kleine letters en vaktaal binnen de pagina's, vertaling van de nieuwe menuteksten, test in de echte app.

## Eenvoud fase 4: rustig en in gewone woorden (B335) (27-11)

- Gewone paginanamen: Overzicht, Gesprekken, Plannen, Mijn hulpjes, Hulpjes instellen, Kennis en leren, AI kiezen, Alle onderdelen.
- De zwevende knoppenbalk onderaan is weg; zoeken en opdracht geven zit bovenin. "Licht" maakt nu de hele app licht.
- Tekstgrootte: Instellingen › Algemeen › Weergave (ook te vinden door te zoeken op "tekstgrootte").
- Getest met schermtests en in de browser-demo; niet in de echte app op Windows/Mac.

## Eenvoud fase 3: alles onder één dak (B332) (26-11)

- Linkerkolom met zeven onderdelen: Vandaag, ARIA, Winkel, Geld, Klanten en reclame, Hulpjes, Gereedschap. Met "⋯" zie je alles
  wat eronder valt en zet je een pagina vast (bovenaan). Onderaan: "Eenvoudig" (drie per onderdeel + "Meer…") of "Alle functies".
- Niets verdwenen: een test opent elk "⋯" en vindt alle pagina's uit de functielijst terug.
- Getest met schermtests (636) en in de browser-demo; niet in de echte app op Windows/Mac.
- Volgende: fase 4, rustige look en gewone woorden (wacht op akkoord).

## Eenvoud en stabiliteit, fase 1 en 2 (B330) (26-11)

- Fase 1: gebruikerstest van alle 40 pagina's en 10 taken, rapport met verbeteringen (`docs/GEBRUIKERSTEST.md`) en functielijst
  (`docs/FUNCTIELIJST.md`): alles wat de app nu kan, als controlelijst voor de nieuwe indeling.
- Fase 2: niets meer onder de onderbalk of buiten beeld (tekstgrootte schaalt de vensterhoogte mee), melding bij een lege factuur
  weer zichtbaar, AI-status in gewone en gelijke woorden, noodstop-venster en tabellen binnen het kader.
- Getest met schermtests (633) en in de browser-demo op twee schermgroottes; niet in de echte app op Windows/Mac.
- Volgende: fase 3, alles onder één dak (wacht op akkoord).

## Winkeltaak met het team (B328) (26-11)

✅ Nieuwe werkstroom "Winkeltaak met het team" (Task Commander → werkstromen): je typt één winkeltaak, bijvoorbeeld
"zorg dat de bamboe hoes niet uitverkocht raakt". Growth analyseert met de echte cijfers, Finance toetst aan je doelen,
de Shopify-agent zet één wijziging klaar die op jouw goedkeuring wacht, en de directeur vat samen. Ze delen hun
bevindingen via het teambord. Getest met tests (vastgelegde AI-antwoorden) en in de demo; nog niet met een echt
taalmodel of je echte winkel. Voor de directeur moet autonomie 4 aan staan om werk door te geven.

## Bedrijfscontext per winkel (B322) (26-11)

✅ Webshop → Bedrijfscontext per winkel: per gekoppelde winkel de verkoop van de laatste 30 dagen, best verkocht,
wat bijna op is, wat op jou wacht, de rechten en jouw doelen. Doelen voeg je daar toe; ze komen in het gewone geheugen
(gedeeld met alle agents). ARIA en de agents gebruiken dit overzicht als basis voor advies en voorstellen. Getest in
de kern en met de demo-versie; nog niet met je echte winkels.

## Rechten per winkel (B321) (26-11)

✅ Webshop → Rechten per winkel: met "Rechten controleren" leest ARNET welke rechten je Shopify-koppeling heeft en
zegt per handeling (lezen, prijs, voorraad, publiceren) ja of nee, met wat er ontbreekt. Bij bol.com, WooCommerce en
Amazon staat "onbekend" (die geven geen lijst). ARIA en de agents kunnen dit ook opvragen. Getest tegen een
nagebootste Shopify; nog niet met je echte winkel.

## ARIA: langer geheugen (B344) (27-11)

- Bij een lang gesprek gaan je eigen eerdere berichten letterlijk mee naar de AI, naast de laatste 12 berichten.
  ARIA weet zo nog wat je eerder vertelde (in de test: de prijs van je product na 15 berichten).
- Getest in de kern en met het echte GPT-4.1. Niet in de app.

## ARIA-ondernemerstest en verbeteringen (B340) (27-11)

- 8 ondernemers stelden 100 vragen aan ARIA (GPT-4.1): 60 goed, 24 matig, 16 fout. Rapport:
  `docs/ARIA-ONDERNEMERSTEST-RAPPORT.md`. Daarna 7 verbeteringen; met dezelfde vragen: 13 van de 16 fouten opgelost,
  2 deels, 1 niet (langer geheugen nodig).
- Getest in de kern en met het echte GPT-4.1 op testdatabases. Niet in de app, niet met Claude of Ollama.

## ARIA: uitkomsten van opdrachten gemarkeerd naar de AI (B329) (26-11)

- Zoektreffers, paginatekst en het weer gaan naar de AI als informatie van buiten (met een vaste kop), niet meer
  alsof ARIA het zelf zei. Veiliger tegen websites die de AI proberen te sturen.
- Getest in de kern en in een proef met het echte GPT-4.1 (verstopte opdracht in een zoektreffer niet opgevolgd).
  Niet getest in de app en niet met Claude zelf.

## ARIA: "ja" op het teamaanbod na een opdracht tussendoor; test die soms faalde (B327) (26-11)

- Biedt ARIA aan om het team in te zetten en vraag je tussendoor eerst het weer op, dan telt "ja" daarna nog
  steeds. Een test die af en toe faalde door botsende tests, faalt niet meer. Databaseversie 79 (kolom `soort`).
- Getest in de kern. Niet getest in de app. Volgende stap (punt 1: uitkomsten apart aan de AI) wacht op akkoord.

## ARIA: vervolgzinnen als "zoek dat op internet" gaan naar de AI, fase 3 (B320) (26-11)

- "zoek dat op internet", "waar staat dat", "zijn die uitverkocht?" na een eerder bericht: ARIA begrijpt nu waar
  "dat" of "die" over gaat (de AI kent het gesprek), in plaats van te zoeken naar het woord "dat".
- Getest in de kern, met schermtests (demo-backend) en in een proef met het echte GPT-4.1. Niet getest in de
  geïnstalleerde app.
- Taak voor de founder: vraag "welk merk maakt goede wollen mutsen?" en daarna "zoek dat op internet".

## ARIA: gesprek als heen-en-weer-berichten naar de AI, fase 2 (B313) (26-11)

- GPT-4.1 en de andere online AI-diensten krijgen het eerdere gesprek nu als echte berichten (jij / ARIA om en
  om), niet meer als tekstblok tussen de cijfers. Ollama krijgt het tekstblok zoals voorheen.
- Getest in de kern tegen een nagebootste OpenAI-achtige server en Claude-server, én in een proefronde tegen het
  echte GPT-4.1 (drie vragen in één gesprek: "maak dat idee goedkoper" begreep het zonder herhaling; "wat was mijn
  eerste vraag?" gaf de vraag letterlijk terug). Niet getest in de geïnstalleerde app en niet met Claude zelf.


## Amazon: listings, prijs en voorraad (B312) (26-11)

✅ Instellingen → Webshop → Amazon: vul de sleutels van je eigen Amazon-ontwikkelaarsapp en je Verkopers-ID in.
ARNET leest je listings en kan prijs en voorraad (eigen verzending) aanpassen, met dezelfde regels als de andere
winkels. Amazon controleert elke wijziging eerst; pas bij "goed" past ARNET echt aan. Getest tegen een nagebootste
Amazon. ⏳ Open: jouw ontwikkelaarsapp bij Amazon aanvragen en een echte test.
## ARIA onthoudt opdrachten in het gesprek, fase 1 (B311) (26-11)

- Wat ARIA in het scherm deed (zoeken op internet, pagina lezen, weer, nieuws, bestanden zoeken) staat nu met de
  echte uitkomst in het gesprek; een vervolgvraag krijgt die uitkomst mee naar de AI, en na herladen staat de
  opdracht er nog.
- Getest in de kern (met een nagebootste AI-server) en in de interface (Vitest, demo-backend). Niet getest met het
  echte GPT-4.1 en niet in de geïnstalleerde app. Fase 2 en 3 wachten op akkoord.
- Taak voor de founder: in de app "zoek op internet naar racefietsen" typen en daarna "welke site stond als eerste?".
  ARIA kent van de treffers de titel, een stukje tekst en het adres, niet de hele pagina.

## Computertoegang fase 10: getest op Windows en macOS (B319) (26-11)

- De tests van de computertoegang draaien nu ook op een Windows- en een Mac-machine van GitHub, niet alleen op Linux:
  40 tests (mappen, opdrachten, programma's openen, websites, bedienen, goedkeuringen) slagen op Linux en macOS,
  35 op Windows (vijf tests kunnen daar niet draaien omdat hun nep-programma alleen op Linux en macOS bestaat).
- Daarnaast de echte proef: ARNET typt en klikt in Kladblok (Windows) en Teksteditor (macOS) en maakt een beeld van het venster.
- Niet getest: de hele app door een mens op een eigen Windows-pc of Mac, en niet met een echt AI-model.

## Computertoegang fase 9: aanvalstest (B310) (26-11)

- Een aparte agent probeerde als aanvaller de regels te omzeilen en vond zes zwakke plekken; alle zes hersteld met
  tests (zie `docs/COMPUTERTOEGANG.md`, fase 9). Belangrijkste: git kon via projectinstellingen eigen code starten,
  en een goedkeuring kon bij lange invoer verbergen wat er gebeurt.
- Eerlijk: de afscherming van opdrachten sluit internet af, niet je bestanden; dat staat nu in de goedkeuring.
- Niet getest op echte Windows- en macOS-computers; geen toets door een mens of extern bureau.

## Chat: direct door typen (B308) (26-11)

✅ Je hoeft niet meer op het invoerveld te klikken. Na het antwoord van ARIA staat de cursor weer in het veld, je kunt
al typen terwijl ARIA nog antwoordt, en een letter die je typt terwijl je nergens anders typt, komt meteen in de chat.
Getest met een schermtest; nog niet in de echte Desktop-app.

## Meldingen in de rechterkolom zelf sluiten (B307) (26-11)

✅ Elke melding onder "Wacht op jou" heeft een kruisje, en bovenaan staat "Alles verbergen". Een gesloten melding
blijft weg; alleen wat daarna nieuw op je wacht, verschijnt. Sluiten beslist niets: goedkeuringen blijven open bij
Goedkeuringen en vastgelopen werk bij Opdrachten. Getest met een schermtest en in een browser met de demo-versie; nog
niet in de echte Desktop-app.

## Computertoegang fase 7 en 8 (B309) (26-11)

- Fase 7: klaar voor ARNET; SKYTZO gaat naar een aparte sessie.
- Fase 8: in de kern aangetoond dat één agent in één werkstroom een website opent, kijkt, klikt en afrondt, met
  een eigen goedkeuring per stap. Met een nagebootst scherm en AI; niet met een echt model.

## Computertoegang fase 6: programma's en de browser bedienen (B305) (25-11)

- Agents kunnen met goedkeuring een toegestaan programma openen of naar voren halen, en een openbare website
  openen in een toegestane browser; daarna kijken en bedienen zoals voorheen.
- Betaal-, bank- en inlogvensters worden niet bekeken of bediend (herkend aan de venstertitel: een vangnet).
- Getest in de kern en met een echte proef op Linux (virtueel scherm). Niet getest op Windows, macOS en met een
  echt AI-model. Taak voor de founder: op je eigen computer proberen (zie `docs/COMPUTERTOEGANG.md`).

## Neuraal web: knoppen in de vergrote weergave werken weer (B297) (25-11)

✅ Tik je in de vergrote weergave van het neurale web op "Naar goedkeuringen", "Geheugen openen" of een andere knop
die naar een pagina gaat, dan sluit de vergrote weergave en zie je die pagina. Eerder opende de pagina erachter en
leek de knop niets te doen. Getest met een schermtest en nagespeeld in een browser met de demo-versie; nog niet in de
echte Desktop-app.
## Melding "Wacht op jou" in de rechterkolom (B296) (25-11)

- Boven in de rechterkolom, boven elk tabblad: goedkeuringen die op de gebruiker wachten (met Goedkeuren en
  Afwijzen) en werk dat stilstaat tot de gebruiker zelf iets doet (met de reden en Bekijken).
- Verdwijnt meteen zodra er niets meer openstaat.
- Getest in de kern en tegen de demo-backend; niet op een echte computer. Bij een ingeklapte rechterkolom is de
  melding niet te zien (het tellertje in de bovenbalk wel).

## Leerbank: versturen met de hand (B291) (24-11)

- Stand: leerlogboek (B287), toestemming en opschoonfilter (B290), de tabel met toegangsregels in Supabase, en nu
  het versturen per bijdrage (`leerbank_versturen.rs`, database V74). Zie [`docs/LEERBANK.md`](LEERBANK.md).
- Er gaat niets vanzelf weg: de gebruiker drukt per bijdrage op "Versturen", met toestemming aan en ingelogd.
  Intrekken en "Alles wissen" wissen ook bij de leerbank, of zeggen eerlijk dat het niet lukte.
- Getest tegen de testserver, **niet tegen het echte Supabase** (er bestaat nog geen account in het project).
- Gebruiken (B302): `tools/leerbank/export.py` maakt van een download uit Supabase nieuwe vragen voor de
  vragenronde en een dataset-bestand. Getest met voorbeelden, niet met een echte download (de tabel is leeg).
  Bijtrainen start nooit zonder apart akkoord.
- Taak buiten Claude: zelf een account aanmaken in de app en één bijdrage versturen, zodat de echte weg is getest;
  een privacyverklaring laten nakijken vóór echte gebruikers bijdragen.

## Linux-updates weer automatisch: grote bestanden via een release (B289) (24-11)

⏳ Op de werktak. Na B286 werken de automatische updates weer voor Windows en Mac, maar de Linux-AppImage (101 MiB)
is net te groot voor de gewone update-opslag (grens 100 MiB). Nu gaat zo'n te groot bestand als download in een
release van `arnet-os-updates` (tot 2 GB per bestand); de app krijgt dat adres in latest.json en installeert nog
steeds alleen ondertekende updates. **Wacht op de founder:** een sleutel `ARNET_UPDATES_RELEASE_TOKEN` maken (stappen in
`docs/DESKTOP-UPDATES.md`, ±5 minuten). Getest: de manifest-tests (20, waarvan 2 nieuw). Niet getest: de echte upload
(kan pas met de sleutel, bij de volgende release).

## ARIA kent de winkel: 100 e-commerce-vragen (B285, B288) (24-11)

✅ B285 samengevoegd (PR #485). ⏳ B288 op de werktak, nog niet samengevoegd of uitgebracht. ARIA kreeg 100 vragen over
een (nagebootste) webwinkel. Goed: **12 → 59 van 100** met het kleine gratis model, **76** met het grotere gratis model
qwen2.5:7b (anders gestelde vraag: 66). Rapport met logboek per vraag: `reports/customer-simulation/ARIA_ECOMMERCE_100.md`.
- ✅ ARIA krijgt prijzen, voorraad, varianten en bestellingen mee, en vindt de winkelvoorwaarden in de kennisbibliotheek.
- ✅ Eenvoudige feiten (prijs, voorraad, stand van een bestelling, wat is uitverkocht) zegt ARNET zelf, zonder AI.
- ✅ Klacht, review of belofte namens de winkel: ARNET zet de regel over de eigenaar uit je eigen voorwaarden erbij.
- ✅ Geen onware beloftes over geld ("volledig terugbetaald", "prijs verlaagd").
- ⏳ Open: afgebroken antwoorden bij het grotere model; klantvragen en klachten blijven het zwakst.
- ⏳ Founder: een betaald model testen kost geld (alleen op jouw verzoek).

## Chat zoals ChatGPT en Claude (B280) (24-11)

- ✅ Antwoorden verschijnen woord voor woord, met een knipperende cursor.
- ✅ Plusknop in het invoervak: Foto's uploaden (ARIA bekijkt ze met een AI die beelden kan zien), Bestanden uploaden, Plugins.
- ✅ Microfoon rechts in het invoervak: zet het doorlopende gesprek met ARIA aan of uit.
- ⏳ Founder: foto's testen met een AI die beelden kan zien (bijv. Ollama gemma3 of llava, of Claude/OpenAI).
- ✅ ARIA voert opdrachten echt uit (B282): website openen, op Google zoeken, programma starten, scherm openen, bestand zoeken; ook meerdere stappen na elkaar. Lukt iets niet, dan zegt ze dat.
- ✅ "Gelukt/Done" blijft niet meer vast onderaan het gesprek (B281).
- ✅ Rechterbalk: "Wat ARIA voor je heeft" met kaarten om door te bladeren (weer, nieuws, kladblok, links, documenten) in plaats van "Mijn AI Team" (B284).
- ✅ Sessielijst: dunne regels met een menu (⋯); je gesprek blijft open als je naar een andere pagina gaat en terugkomt (B283).
- ⏳ Blender echt besturen (iets laten maken) vraagt een eigen koppeling met Blender: volgende stap.

## ARIA: ArnetOS-broncode, bestanden aanmaken, hardware-detectie, browsen en webshop (B277) (24-11)

- ✅ **ArnetOS eigen broncode (`arnet_broncode.rs`):** automatische herkenning (of instelbaar bij Instellingen → AI & Agents → ARIA-acties → ArnetOS-broncodemap). ARIA krijgt automatisch software-awareness mee in het gesprek en ondersteunt status, bestandenlijst, lezen, zoeken, git-diff, direct aanpassen na goedkeuring (`vervang in arnetos bestand <pad> "<oud>" door "<nieuw>"` met exacte diff, automatische back-up en 1-klik **Ongedaan maken** in de chat), back-ups bekijken/terugzetten en vaste tests draaien (`draai arnetos tests`, `test arnetos ui`, met bevestiging; ook als `arnet.*` tools in `werk.rs`). Sleutelbestanden en `.github/workflows` blijven geblokkeerd.
- ✅ **Nieuwe bestanden aanmaken (`aria_beheer.rs`, `bestand.aanmaken`):** in alle bekende mappen (Bureaublad, Documenten, Downloads, Afbeeldingen, Video's, Muziek, ARNET-map), nooit uitvoerbare scripts/programma's en nooit stilzwijgend overschrijven (vraagt Bevestigen als een bestand al bestaat).
- ✅ **Hardware-detectie (`studio_engine::detect_report`, `systeem.hardware`):** ARIA toont OS, processor + rekenkernen, RAM, videokaart(en) + VRAM, vrije schijfruimte en AI-klasse (`welke hardware heb ik?`).
- ✅ **Vrijer interactief browsen (`aria_acties::open_url`, `aria_web.rs`, `Chat.tsx`):** ARIA opent naast de 20 vaste sites ook vrije openbare webadressen (`open nu.nl`, `ga naar https://tweakers.net/nieuws`) met SSRF-/privé-netwerkcontrole, toont veilige klikbare links op gelezen pagina's (`open link 1`), ondersteunt browser-navigatie (`vorige pagina`, `volgende pagina`, `herlaad deze pagina`), en kan bladwijzers opslaan en openen (`bewaar deze pagina`, `toon mijn bladwijzers`).
- ✅ **Webshop bijhouden direct in ARIA-chat:** `"welke producten zijn bijna op?"` (aanvuladvies) én prijs-, voorraad- en publicatiestatus-wijzigingen voor Shopify, WooCommerce en bol.com (`zet prijs van ... op ...`, `zet voorraad van ... op ...`, `publiceer product ...`, altijd eerst met **Bevestigen** en via Goedkeuringen/routineregels).
- ⏳ Open: testen in de draaiende desktop-app op Windows/macOS/Linux met een echt AI-model en echte webshopkoppelingen (nu geverifieerd met Rust-kerntests, TypeScript-controle, Vitest en productiebouw).

## Werkstappen blijven bewaard (B274) (23-11)

- ✅ Bij elk antwoord blijven de stappen ("Klaar in 6 s · 5 stappen") en de redenering van het model bewaard, ook na het herstarten van de app.
- ✅ Een antwoord terugzetten of het gesprek wissen haalt de bewaarde stappen mee weg.

## Afbeeldingen maken in de chat (B273) (23-11)

- ✅ Vraag ARIA om een afbeelding, poster, logo of tekening: de Creative Director maakt hem in de Creative Studio.
- ✅ In het gesprek zie je de echte voortgang (wachtrij, "Afbeelding maken… 40%") en daarna het beeld zelf; mislukt staat er eerlijk met de reden.
- ⏳ Founder: testen op eigen pc; daarvoor moeten de AI-motor en een beeldmodel in Studio → Modellen gedownload zijn (grote download, eigen keuze).

## Dashboard opnieuw ingedeeld (B267) (23-11)

- ✅ De grote chat (Sessies) staat op het dashboard waar het neurale web stond.
- ✅ Rechterbalk rustig: compacte ARIA-kop, nieuwe stem-visualizer (groen/paars), het neurale web en het team; geen tweede chat op het dashboard.
- ✅ Spraak en Live-Shell-opdrachten gaan op het dashboard naar de grote chat; op andere pagina's naar het ingeklapte gesprek in de balk.
- ⏳ Founder: testen met een echte microfoon (de visualizer is alleen met nagebootst geluid getest).
## ARNET-modellen: audit en rollen in de modelkeuze (B265) (23-11)

- Fase 0 (audit, alleen lezen) en fase 1 (rollen klein/midden/groot in de bestaande modelkeuze) gedaan.
  Stand, wat getest is en wat niet, blokkades en de volgende stap: [`ARNET_MODELS_PROGRESS.md`](ARNET_MODELS_PROGRESS.md).
- Er is nog **geen** eigen model getraind; de rollen worden gevuld met bestaande open modellen.
- Fase 2 (B269): de productketen is gebouwd en getest tegen een nagebootste Shopify: foto bewerken, foto vanaf de
  computer naar Shopify (na goedkeuring) en de werkstroom "Product als concept in Shopify". Nog niet getest met
  een echte Studio-motor of de echte dev-store.
- Fase 3 (B270): werkverslag per opdracht (knop "Werkverslag" bij een werkstroom) en het vinkje "Mijn opdrachten
  mogen gebruikt worden om ARNET-modellen te trainen" (standaard uit). Getest in de kern en met schermtests; nog
  niet in de echte app.
- Fase 4, eerste stap (B271): vaste takenset e-commerce (nu 65 taken) en een meetfunctie met twee cijfers per taak.
  Nulmeting met twee mini-modellen staat in `docs/metingen/e-commerce-v2-20261123.md`. De set is nog niet door de
  founder beoordeeld; nakijken kan in `docs/metingen/e-commerce-taken.md`.
  Ook gemeten met `qwen2.5:1.5b` (33 van 50) en `qwen2.5:3b` (40 van 50): het gat zit bij gereedschap kiezen.
  24-11: 15 gereedschapstaken erbij (65 taken); nieuwe meting in `docs/metingen/e-commerce-v3-20261124.md`
  (1,5B: 34 van 65, waarvan gereedschap 3 van 30).
- Fase 5 (B276): regels die veranderen (belasting, wetgeving, platformbeleid, advertentieregels) als kennis met een
  officiële bron en een nagekeken-datum; na 90 dagen verlopen. Agents antwoorden over die onderwerpen niet uit het
  taalmodel. Er zijn geen regels meegeleverd. Getest in de kern en met schermtests; niet in de echte app.
- Fase 5 vervolg (B279): startset van vier regels (btw-tarieven, wettelijke bedenktijd, retourtermijn bij bol, beoordeling
  van advertenties bij Meta), gelezen bij de officiële bron op 24-11. Komt als voorstel; telt pas mee na goedkeuring.
- Gemeten of modellen de regel gebruiken (B292): een meegegeven regel gebruiken lukt vanaf 0,5B; zonder regel verzinnen
  de kleine modellen toch een antwoord (0 van 6). Een verlopen regel werd ondanks de waarschuwing als feit genoemd;
  daarom gaat de inhoud van een verlopen regel niet meer naar het model. Zie `docs/metingen/e-commerce-v4-regels-20261124.md`.
- Vaste nacontrole (B293): een antwoord over zulke regels met een tarief, termijn of bedrag dat ARNET niet zelf heeft
  meegegeven, wordt tegengehouden. Gemeten: 1,5B van 0 naar 3 van 6 goed. Verzonnen beweringen zonder getal blijven over.
- Regelvragen naar het grootste lokale model (B294): bij Ollama-model "auto" krijgt een vraag over regels die veranderen
  de rol groot. Echte proef in de cloud: de route klopt, maar het 1,5B-model verzon alsnog een antwoord zonder getal.
- Fase 6, voorbereiding (B295): trainingsvoorbeelden (585 + 93, uitgebreid met meer "geen regel" en met doorsturen) en een trainingsscript voor Dunky v0.1 in `tools/dunky/`.
  **Er is niets getraind**; het script is nooit op een GPU gedraaid. Trainen wacht op een gratis GPU-account van de founder.
- **Dunky v0.1 getraind** (B298, 25-11): op de processor van de cloudomgeving, 91 minuten. Gemeten tegen het basismodel:
  gereedschap 0 → 27 van 30, regels 4 → 11 van 12. Nog niet uitgebracht en nog niet in Ollama of de app.
- Dunky v0.1 in Ollama gemeten (B299): 44 → 70 van 77, maar bij beschrijvingen één taak slechter. Volgens de
  uitbrengregel daarom niet uitgebracht; v0.2 krijgt voorbeelden van beschrijvingen. Adapter staat in de repository.
- Dunky v0.2 (B300): met productbeschrijvingen getraind; 44 → 71 van 77, maar beschrijvingen weer 19 van 20. Niet
  uitgebracht. Oorzaak: te korte voorbeeldbeschrijvingen en te weinig voorbeelden voor "bijbestellen".
- Aparte testset (40 taken) en Dunky v0.3 (B304): gewone set 44 → 72 van 77 en alle soorten beter dan het basismodel;
  aparte set 22 → 37 van 40, maar doorsturen 9 → 8 van 10. Daarom (nog) niet uitgebracht. Een review vond een
  trainingszin die bijna gelijk was aan een taak uit de aparte set (zonder die taak: v0.3 36, v0.2 38 van 39) en
  oudere bijna-kopieën van taken uit de gewone set; lekcontrole verscherpt en zinnen vervangen.
- Dunky v0.4 en aparte testset versie 2 (B306): meer doorstuurvoorbeelden. Doorsturen nu op beide sets foutloos
  (gewone set 15/15, aparte set 10/10), maar beschrijvingen slechter dan het basismodel (kwaliteit 0,80 tegen 0,89 en
  0,75 tegen 0,85). Gewone set 44 → 70, aparte set 21 → 39 van 40. Niet uitgebracht.
- Aparte testset versie 3 (B316): 100 taken (25 per soort), door een aparte agent; lekcontrole verscherpt voor korte
  taken.
- Basis, v0.3 en v0.4 op set versie 3 (B317): 53, 90 en 91 van 100. v0.3 is bij doorsturen één taak slechter dan het
  basismodel, v0.4 schrijft zwakkere beschrijvingen. Geen van beide uitgebracht.
- Dunky v0.5 (B318): meer beschrijvingen en scherpere gereedschapsvoorbeelden. Gewone set 44 → 75 van 77, aparte
  set v3 53 → 94 van 100. Niet uitgebracht: de review vond 6 beschrijvingstaken van set v3 met producten uit de
  training (lekcontrole miste vrije tekst) en verzonnen beloften in nieuwe voorbeelden. Eerst de meting schoonmaken.
- Aparte testset versie 4 (B324): lekcontrole ziet nu ook producten in vrije tekst; 11 taken vervangen door een aparte
  agent. Basis 54, v0.3 88, v0.4 89, v0.5 94 van 100: v0.5 haalt de regel op de cijfers. Tweede review: 7 doorstuurtaken
  lijken inhoudelijk op trainingszinnen, dus doorsturen is niet hard bewezen. Nog niet uitgebracht (apart akkoord).
- Dunky v0.6 en aparte testset versie 5 (B325): voorbeeldbeschrijvingen zonder verzonnen beloften (met controle),
  kortingszinnen; 11 testtaken die op training leken vervangen. Aparte set: basis 52, v0.5 94, v0.6 91 van 100; gewone
  set v0.6 74 van 77. v0.6 haalt de regel niet (beschrijvingen 0,855 tegen 0,893 bij het basismodel). Niet uitgebracht.
  Review: afgerond leken v0.3 en v0.6 op set v5 gelijk aan het basismodel, onafgerond niet (rapport nu met drie
  decimalen); de meting verschilt per keer een paar honderdsten, dus eerst de meting betrouwbaar maken.
- Meting herhaalbaar, v0.7 en Leerbank-brug (B326): elke vraag eerst kort opwarmen, elk model drie keer meten.
  Alle versies opnieuw gemeten: op de cijfers halen v0.3, v0.5 en v0.7 de regel op beide sets, maar de nieuwe
  methode verlaagt vooral het basismodel; alleen v0.5 haalt het met beide methoden, v0.7 heeft de ruimste voorsprong
  bij beschrijvingen. De score ziet geen taalfouten, en die maken alle modellen. Echte opdrachten uit de Leerbank
  kunnen erbij (na lekcontrole, buiten git); de Leerbank is nog leeg. Niets uitgebracht: eerst een taaloordeel.
- Dunky in `main` en v0.8 (B333): samengevoegd (PR #532). Taaloordeel klaargezet: tien beschrijvingen blind naast
  elkaar, wacht op de founder. v0.8 (extra doorstuurvoorbeelden) is slechter dan v0.7 (gewoon 69 tegen 74, apart 80 tegen
  88; gereedschap zakt): niet uitgebracht. Kleine wijzigingen verschuiven het gedrag onvoorspelbaar.
- Adapters bewaard (B334): Dunky v0.5 en v0.7 staan in `tools/dunky/modellen/`, met controlegetal en uitleg, zodat
  ze na het taaloordeel nog kunnen worden uitgebracht (apart akkoord).
- Taaloordeel ronde 1 (B336): blind door een aparte Claude-agent (op verzoek van de founder). v0.7 schrijft het best
  (6 van 10, cijfer 4,0 tegen 2,8 basis), maar geen tekst kan zo online. v0.7 is de kandidaat; uitbrengen apart akkoord.
- Dunky in de app (B346): bij AI kiezen → Ollama het blok "Dunky (proefversie)". Je kiest het Dunky-bestand; ARNET
  controleert het en zet het in Ollama (sinds B360 zonder rol Klein). Getest met een echte Ollama (zelfde cijfers als
  de meting); de knop zelf nog niet in de echte desktopapp. Het bestand staat bij de proefrelease `dunky-v0.7`
  (zelfde controlegetal als gemeten); de app noemt het downloadadres.
- ARIA-proef met Dunky (B360): snel genoeg, maar als gesprekspartner niet bruikbaar (verzon acties). ARNET kiest
  Dunky nooit meer zelf; de eerlijkheidscontrole vangt nu ook "de prijs is nu € …". Dunky moet eerst leren op de
  echte opdrachten van de app.
- ARIA gemeten zoals in de app (B361): basismodel en Dunky v0.7, elk 3 keer 28 vragen. Allebei zwak als ARIA
  (blind oordeel 2,1 en 2,4 op 5). De grootte van het model (1,5 miljard) is de grens, niet het bijtrainen.
- ARIA met Qwen2.5 7B (B365): duidelijk beter (blind 3,2 tegen 2,0 op 5; 17 van 28 keer het beste antwoord), maar
  nog niet goed. Advies: op je eigen computer qwen2.5:7b als ARIA-model (gratis, lokaal).
- Aparte ARIA-testset en geldherkenning (B370): 40 vragen van een aparte agent (alleen totalen). Daaruit bleek dat
  ARNET veel geldopdrachten (terugbetalen, inkopen, offertes, budget) niet herkende. Verbeterd met een nauwe regel
  (zin begint met een geld-werkwoord), zonder vals alarm; een deel van de geldvragen in de aparte set wordt nog niet herkend.

## Universal Agent Workspace: sessies (B263) (23-11)

- ✅ Audit: het meeste van de UAW-opdracht bestond al (Harness 2.0); zie `docs/UAW.md`.
- ✅ Agents → Sessies: sessies per agent maken, zoeken, vastpinnen, hernoemen, kopiëren, archiveren en wissen (met bevestiging); gesprek en live activiteit per sessie.
- ✅ Bij elk bericht: kopiëren, bewerken en opnieuw sturen, opnieuw genereren.
- ✅ Bijlagen: tekst, PDF, Word, Excel en CSV toevoegen met de paperclip of door te slepen; ARIA leest ze als informatie (nooit als opdracht). Afbeeldingen nog niet.
- ✅ Stoppen: tijdens het schrijven wordt de verstuurknop een Stop-knop; er neemt nooit een andere AI over.
- ✅ AI per sessie: kies in de kop van een sessie een gekoppelde AI (gratis of betaald staat erbij); er neemt nooit stilletjes een andere AI over.
- ✅ Lange sessies: eerst de laatste 60 berichten ("Eerdere berichten tonen"), en zoeken binnen één sessie.
- ✅ Antwoorden zoals ChatGPT/Claude: live de echte stappen (verbinden, nadenken, schrijven, controleren, team), redenering als het model die meestuurt, en een Claude-achtige opmaak.
- ⏳ Afbeeldingen als bijlage of maken in het gesprek (later).
- ⏳ Founder: met een echte AI testen (alleen getest in de demo en met tests).

## ARNET Studio: de werkplek (B256) (22-11)

✅ Samengevoegd (PR #452) (uitleg: `docs/STUDIO.md`).
ARNET ziet eruit als een professioneel desktopprogramma: titelbalk van 36 px met eigen vensterknoppen, vaste
zijbalk links, ARIA rechts, een randloos donker werkvlak en een startscherm bij elke start (uit te zetten).
Getest met tests, in de browser en in de echte app op Linux; niet op Windows of Mac. ⏳ Open:
- jouw oordeel over het uiterlijk (schermafbeeldingen in `docs/studio/`);
- openingswizard inkorten tot 3 stappen (keuze: taal en account apart of weg?);
- Windows: scherpte bij 125%/150% en de vensterknoppen; macOS: knoppen over de titelbalk.

## ARIA praat uit en gesprek zonder knop (B239) (21-11)

- ✅ Op Praat drukken terwijl ARIA praat onderbreekt haar niet meer (stoppen kan met **Stop**).
- ✅ Nieuwe knop **Gesprek**: ARIA luistert vanzelf, je vraag gaat weg na een korte stilte, na haar antwoord luistert ze weer; 10 seconden stilte = pauze.
- ✅ Spraakherkenning blijft in één taal (taal van ARNET, anders Nederlands) in plaats van Nederlands en Engels door elkaar.
- ✅ Chat: geen dubbele vraag/antwoord meer, geen valse foutmelding als alleen de gesprekkenlijst niet bijgewerkt kon worden, acties blijven niet op "bezig" hangen.
- ✅ Witte snelknoppen en zoekbalk in de donkere huisstijl.
- ⏳ Founder: met een echte microfoon testen (alleen getest met een nagebootste microfoon).

## Stem liep nog vast na lange gesprekken (B251) (22-11)

⏳ Gebouwd op de werktak, nog niet samengevoegd of uitgebracht. Gemeld door de founder in 0.24.26: korte gesprekken
gaan nu goed, maar na een lang gesprek loopt de stem nog vast. Vermoedelijke oorzaak: ARNET opende voor elke zin een
nieuw geluidskanaal; na honderden keren weigert de computer er nog een. Nu gebruikt ARNET één vast kanaal voor
praten en één voor luisteren, met een tijdslimiet van 8 seconden. Getest met tests (nagebootste geluidskaart). ⏳ Open:
- jouw test met een echte microfoon en een lang gesprek (minstens 10 minuten); de oorzaak is een aanname;
- de stem via ElevenLabs gebruikt nog een eigen kanaal per antwoord.
- ook hersteld: de stemmotor (Piper) kon eindeloos blijven wachten en hield dan alle volgende zinnen tegen; hij krijgt nu een tijdslimiet per zin en start daarna opnieuw. Niet getest met de echte stemmotor.

## Stem van ARIA bleef hangen: microfoon deed niets meer (B244) (22-11)

✅ Samengevoegd en klaargezet voor versie 0.24.26. Gemeld door de founder in 0.24.25: na
een gesprek deed de microfoonknop niets meer en luisterde en praatte ARIA niet. Vier plekken hersteld waar de stand
"denkt of praat nog" kon blijven hangen, plus een vangnet dat hem na 6 seconden terugzet. Getest met tests. ⏳ Open:
- jouw test met een echte microfoon: de precieze oorzaak bij jou is niet vastgesteld (niet na te bootsen zonder geluid);
- tot de volgende versie: de knop **Stop** in het stempaneel, of ARNET opnieuw starten, haalt ARIA uit die stand.

## Gesprek met ARIA volgt alleen jouw stem (B243) (22-11)

✅ Samengevoegd en klaargezet voor versie 0.24.26. In het gesprek zonder knop past ARIA
haar luistergrens aan de omgeving en aan jouw stem aan: een ventilator, muziek of een tv die zachter is dan jij houdt
je vraag niet meer open en wordt niet meegetypt. Getest met tests op nagebootste geluidsniveaus. ⏳ Open:
- jouw test met een echte microfoon en echt achtergrondgeluid (dat kan in de bouwomgeving niet);
- Windows en Mac;
- geen stemherkenning: iemand die even hard en even dichtbij praat als jij, hoort ARIA nog steeds.

## Klantsimulatie ronde 1 tot en met 3 (B236, B237) (21-11)

✅ **Gespreksvak op laptops en geen voorbeeldwerk na de wizard (B242)**, samengevoegd (PR #435); nog niet in een
uitgebrachte versie. Op een laag scherm klapt het personage onder het
ARIA-portret in: de Praat-knop blijft zichtbaar en het gesprek is ongeveer twee keer zo hoog (34 → 67 punten; nog
steeds krap, ruwweg drie regels). Na de welkomstwizard maakt ARNET geen voorbeeldtaken en voorbeeldvoorstellen meer;
wie de wizard overslaat, ziet ze nog wel. Getest met tests en in de echte app op Linux (1440×900); niet op andere
schermformaten, Windows of Mac.

✅ **ARIA voert zelf uit wat zij zegt (B241)**, samengevoegd (PR #433); nog niet in een uitgebrachte versie
(0.24.25 is uit zonder dit). "Haal mijn bestellingen op" haalt de winkelgegevens nu echt op en meldt per winkel de uitkomst; een
bestand dat niet bestaat geeft "niet gevonden, er is niets geopend"; en de AI mag deze twee handelingen zelf
aanvragen als je het anders formuleert. Een taak zonder AI is meteen geblokkeerd met uitleg. Getest met tests en in
de echte app op Linux (ophalen en bestand openen); het aanvragen door de AI is alleen met tests bewezen, niet in de
echte app met een AI-model; niet op Windows of Mac.

✅ **Versie 0.24.25 wordt uitgebracht (21-11, akkoord founder; GitHub Actions draait weer).** Oorspronkelijk: Het versienummer en de releasetekst staan op main, maar
GitHub Actions start geen enkele taak (zie `docs/harness/BLOCKERS.md`), dus er zijn geen installers gebouwd en het
updatekanaal staat nog op 0.24.22. Zodra de betaling bij GitHub in orde is, kan 0.24.25 in één keer uit (bevat
ook 0.24.23 en 0.24.24).

✅ Ronde 1 en 2 zijn samengevoegd (PR #421). ARNET is als nieuwe webwinkelier ("Nova Commerce") doorlopen in de
echte app op Linux: ronde 1 zonder AI, ronde 2 met een echt AI-model (OpenAI gpt-6-luna en kort het gratis lokale
qwen2.5:3b). 37 punten gevonden; 15 hersteld en opnieuw getest in de echte app, 1 deels, 20 open. Rapporten:
`reports/customer-simulation/` (begin bij `EXECUTIVE_REPORT.md`).
✅ Ronde 3 is samengevoegd (PR #422): WooCommerce getest tegen een echte testwinkel in
de testomgeving. Lezen (10 producten, 3 bestellingen) en schrijven (voorraad wijzigen met controle, botsing
geweigerd) werken; dit ging via de kern van ARNET, niet via het scherm. Bewezen gehaald: 62% van de eisen; van 23%
weten we het nog niet. **Niet** getest: Shopify, bol.com en Meta met echte accounts, WooCommerce via het scherm,
stem, Windows en macOS. ⏳ Open:
- de OpenAI-sleutel die in de chat staat intrekken en een nieuwe maken;
- eigen accounts voor Shopify (app in het Dev Dashboard), bol.com en Meta: die kan alleen jij aanmaken;
- jouw besluit over: ARIA zelf laten uitvoeren (winkel ophalen, bestand openen), het gespreksvak op laptopschermen, voorbeeldwerk na de wizard;
- "ARIA zegt wie wat doet" (B235) raakt het open punt ARIA-001; dat is nog niet opnieuw beoordeeld.

## ARIA 2.5D tekent met PixiJS (B231) (20-11)

✅ Samengevoegd (PR #452). ARIA 2.5D gebruikt nu PixiJS
(jouw keuze) in plaats van een eigen tekenroutine; uiterlijk en beweging blijven gelijk. Getest met tests, in de
browser met de beveiligingsregels van de app en in de echte app op Linux; niet op Windows/macOS of met een
grafische kaart.

## ARNET Visual Engine 3D (B229) (20-11)

✅ Samengevoegd (PR #452) (uitleg: `docs/VISUAL-ENGINE-3D.md`).
Three.js en React Three Fiber zitten erin (zonder drei, jouw keuze). Eerste toepassing: het **3D-web** onder
Dashboard → ARNET Brain → Vergroten → 3D (draaien, van boven en onder, zoomen, onderdelen aanklikken; licht alleen
bij echte gebeurtenissen). Bij Instellingen → Weergave: 3D-kwaliteit (automatisch, Eco, Balanced, Ultra) en
"3D testen op deze computer". Getest met tests, in de browser en in de echte app op Linux; niet op Windows/macOS
of met een grafische kaart. ⏳ Open:
- jouw oordeel over het 3D-web (preview; het dashboard zelf is niet veranderd);
- ARIA in 3D: wacht op een 3D-model van een ontwerper (jouw keuze a);
- AvatarController voor alle agents: pas zinvol met echte 3D-modellen;
- Windows, macOS en een computer met grafische kaart.

## ARIA 2.5D: het levende portret (B228) (20-11)

✅ Samengevoegd (PR #452) (uitleg: `docs/ARIA-2D5.md`).
Bij Instellingen → Weergave kies je 2D (vast portret), 2.5D (de goedgekeurde ARIA die leeft) of 3D (personage).
2.5D: ademen, knipperen, kijken, hoofd draaien en knikken met diepte, uitdrukkingen, mond op het echte geluid;
de achtergrond staat stil. ARIA volgt de stem en het werk dat zij uitzette. Master en lagen zijn door jou
goedgekeurd. Getest met tests en in een browser in de bouwomgeving (zonder grafische kaart: 58–60 beelden per
seconde in de rechterbalk); niet in de echte app, niet op Windows of macOS, niet met de echte stem. ⏳ Open:
- jouw oordeel over de beweging (video en schermafbeeldingen in `docs/aria-2d5/`);
- armen en handen (zwaaien, wijzen): pas mogelijk met goedgekeurd beeld van armen en handen;
- een kantoor met skyline als achtergrond: pas mogelijk met goedgekeurd beeld;
- ✅ beweging door jou goedgekeurd; rand rond de krullen en de tanden verfijnd;
- ✅ geprobeerd in de echte app op Linux (virtueel scherm, zonder grafische kaart): werkt, ook in de uitklapbare balk (daar zat een fout, hersteld);
- Windows en macOS, een computer met grafische kaart, en lipsync met de echte stem: nog niet getest.

## Modelregister: alleen gekoppelde AI krijgt een taak (B208) (20-11)

✅ Alle 4 fasen klaar (plan: `docs/MODELTOEWIJZING.md`). Een agent die een AI heeft gekregen die jij niet hebt
gekoppeld (bijvoorbeeld Gemini zonder sleutel), roept die AI niet meer aan. Een geweigerde sleutel of een tegoed
dat op is, wordt niet telkens opnieuw geprobeerd. **Nieuw (fase 2, B213):** kan geen enkele keuze van een agent
werken, dan neemt een gekoppelde AI die wél werkt de taak over: gratis Ollama en de AI uit Instellingen altijd, een andere betaalde AI alleen met
jouw vinkje "Betaalde AI mag het overnemen", en geen betaalde AI als er een geldbudget loopt. Jouw keuze bij de agent blijft
staan. Foute toewijzingen kunnen in één keer worden omgezet (eerst een voorstel, dan pas wijzigen), en "één model
voor alle agents" weigert als dat model niet gekoppeld is. Getest met tests en tegen nagebootste AI-diensten; niet
tegen de echte Gemini, OpenAI of Ollama, en niet in de app op een scherm. ⏳ Open:
- ✅ geldregel (B215, jouw keuze): de AI uit Instellingen mag ook zonder vinkje overnemen; een andere betaalde AI alleen met vinkje; nooit bij een geldbudget;
- ✅ fase 3 (B214): scherm Instellingen → AI-modellen (wat werkt nu, gratis controleren), de knop "Bekijken en omzetten" bij Agents en de keuze "Aanbevolen (automatisch)". Getest met schermtests en bekeken in een browser met de demo-versie; niet in de echte Desktop-app en niet tegen echte AI-diensten;
- ✅ fase 4 (B221): bij opstarten en na het koppelen of ontkoppelen van een sleutel wordt alles wat gekoppeld is vanzelf gratis gecontroleerd; een model dat geen tekst kan schrijven (zoek-, spraak- of beeldmodel) krijgt geen agenttaak; alle 15 verplichte tests zijn gedekt (4 en 6 vertaald naar hoe ARNET werkt, zie het plan). Getest met tests tegen nagebootste diensten; het controleren bij opstarten is niet in de echte app bekeken.
- ✅ afwerking (B226): bij Agents zie je per agent "Laatste taak via …" als een andere AI het werk overnam (met de reden), en "Zoals iedereen" heet overal "Aanbevolen (automatisch)". Getest met tests; niet in de echte app;
- ⚠️ de eerste poging om 0.24.16 uit te brengen mislukte door het modelregister: vier bestaande tests faalden op Windows en macOS omdat ze daar de echte sleutelkluis raakten (op Linux niet). Opgelost: tests raken de sleutelkluis nooit meer. De app zelf had geen fout.

## Verkopen van bol.com en WooCommerce in het aanvulvoorstel (B223) (20-11)

✅ Het aanvulvoorstel telt nu ook de verkoop op bol.com en WooCommerce mee (op dezelfde SKU). bol.com laat
bestellingen maar 48 uur zien; ARNET bewaart ze elk kwartier, dus bol.com telt mee vanaf het koppelen. Getest
tegen nagebootste servers. ⏳ Open: echte test met je accounts.

## Aanvulvoorstel en winkelacties live (B222) (20-11)

✅ Webshop → Aanvullen laat zien welke producten binnenkort op raken en hoeveel je ongeveer moet bijbestellen
(verkoop van 30 dagen + levertijd). ARNET bestelt en betaalt niets. Elke winkelactie staat live in de Live Shell
in het neurale web, met haar echte stappen (klaargezet → wacht/routine → uitvoeren → gecontroleerd). Getest met
tests en de demo. (Verkopen van bol.com en WooCommerce: zie B223.)

## Voorraad gelijk houden tussen winkels (B212) (20-11)

✅ Webshop → Voorraad gelijk houden: kies je leidende winkel. ARNET vergelijkt op SKU en zet verschillen klaar als
voorraadwijziging (jouw goedkeuring of routine). Met "Vanzelf gelijk houden" gebeurt dat na elke nieuwe
momentopname; bol.com en WooCommerce worden nu ook elk kwartier gelezen. Getest met tests en nagebootste winkels.
⏳ Open: echte test met twee winkels; een verkoop op bol.com gaat nog niet vanzelf van de leidende voorraad af.

## WooCommerce: producten, prijs, voorraad en publiceren (B207) (20-11)

✅ Vul je winkeladres en je WooCommerce REST-sleutel (Lezen/Schrijven) in bij Instellingen → Webshop → WooCommerce.
ARNET haalt dan je producten en varianten op en kan prijs, voorraad en publiceren aanpassen, met dezelfde regels als
Shopify en bol.com. Getest tegen een nagebootste WooCommerce-server. ⏳ Open: een echte test met een
WooCommerce-winkel.

## bol.com: aanbiedingen, prijs en voorraad (B206) (19-11)

✅ Vul je bol.com Client ID en secret in bij Instellingen → Webshop → bol.com. ARNET haalt dan je aanbiedingen op en
kan prijs en voorraad aanpassen, met dezelfde regels als Shopify: eerst jouw goedkeuring, of routine binnen je
grenzen. Elke wijziging wordt vooraf en achteraf gecontroleerd. Getest tegen een nagebootste bol.com-server.
⏳ Open:
- echte test met je bol.com-sleutels;
- automatisch elk kwartier ophalen.

## Business Action Orchestrator: echte winkelwijzigingen (B204) (19-11)

✅ De Shopify-agent kan prijs, voorraad en publiceren aanpassen. Het gaat via jouw goedkeuring, of als routine
binnen grenzen die je zelf instelt bij Webshop → Winkelacties (autonomie 3 + regel aan + pauzeknop). Elke wijziging
wordt vooraf en achteraf gecontroleerd en kan niet dubbel gebeuren. Getest met tests en tegen een nagebootste
Shopify-server. ⏳ Open:
- één echte testwijziging in je winkel (jouw akkoord + het Shopify-recht `write_inventory`);
- bol.com, WooCommerce en Amazon;
- voorraad gelijk houden over platforms heen;
- werkstromen die vanzelf starten na een gebeurtenis.

Zie [`BEDRIJFSOPERATIES.md`](BEDRIJFSOPERATIES.md).

## Autonome ontwikkelaar: native op Windows, macOS en Linux + licentie (B185, B186) (19-11)

Workflow `autonome-ontwikkelaar-native.yml` (alleen handmatig of bij wijziging van het bestand): 3 runs. ✅ De tests van de autonome ontwikkelaar en TEST 15 (echte GitHub-zoektocht, vergelijking, download, werkkopie, test, voorstel) slagen op **Ubuntu 24.04, Windows 2025 en macOS 15**; op macOS is de afscherming zonder netwerk echt bevestigd, op Windows meldt ARNET eerlijk "NIET afgeschermd". ❌ De echte AI-route (een lokaal model repareert zelf een fout) is **niet gelukt**: kleine modellen zonder videokaart waren te zwak (Qwen2.5 1,5B) of te traag met te weinig geheugen voor het gesprek (Phi-3 mini). ARNET weigerde elk onbruikbaar antwoord en liet het origineel ongemoeid. Licentie: "alle rechten voorbehouden" (`LICENSE`, B186). ⏳ Open: echt bewijs met een sterker AI-model, echte GitHub-sleutel, echte installatie van een codeerhulp, afscherming op Windows.

## ARIA-stem afgerond (B183) (19-11)

Zie [`ARIA-STEM.md`](ARIA-STEM.md) §10. Onderbreken met je stem (Voice Studio, standaard uit), meeschrijvende herkenning (lange vraag na loslaten 2,3 → 0,9 s gemeten), mondvorm van de avatar uit de klankkleur, en spraakherkenning op de videokaart (Voice Studio, standaard uit; Vulkan op Windows/Linux, Metal op de Mac, met terugval). ✅ Kerntests (o.a. kapotte videokaartvariant valt echt terug), Vitest (detector, knippen, mondvorm op echte Piper-spectra, schermtests), echte meting met whisper-server, Vulkan-variant gebouwd en gedraaid op Linux zonder videokaart. ⏳ Niet getest: echte microfoon en luidsprekers, een echte videokaart, de Windows-bouw met Vulkan en de Mac-bouw met Metal (pas bij de volgende Desktop-build), ElevenLabs (betaald). Niet gebouwd: aparte wekwoord-detector, cloud-spraakherkenning.

## Voice Library (B178) (18-11)

Instellingen → AI & Agents → Voice Library: 8 stemprofielen, standaardstem, stem per agent, voorbeelden, ElevenLabs-instellingen per stem, Voice Design (betaald, alleen na akkoord). ✅ Kerntests (8 profielen zonder imitatie, lokale terugval per taal/geslacht, route: ElevenLabs alleen als het mag, Mac-stemmen, overzicht; ElevenLabs-aanvraag met model en voice_settings, geen taalcode bij multilingual v2; Voice Design ontwerpen en bewaren tegen een nagebootste server; weergave-controles en migratie) · Vitest (regels, scherm, stem per agent bewaard, betaald niet zonder ElevenLabs). ⏳ Niet getest: echte ElevenLabs (geen sleutel, betaald), Voice Design echt uitvoeren (wacht op akkoord), Windows/macOS.

## ARIA-stem sneller (B177) (18-11)

Zie [`ARIA-STEM.md`](ARIA-STEM.md). Spraakherkenning "snel" (20 s → ±1 s op 4 kernen), whisper-server en Piper blijven geladen, antwoord per zin voorlezen, onderbreken met de knop, meting per stap (dashboard: Stemprestaties), stemprofielen in Voice Studio, ElevenLabs optioneel (betaald, met maandgrens). Stemdownloads werken weer (vaste versie). ✅ Kerntests, Vitest, echte metingen op Linux (whisper.cpp, Piper, Ollama qwen2.5:1.5b). ⏳ Niet getest: echte microfoon en menselijke stem, Windows/macOS-build met whisper-server, echt ElevenLabs (geen sleutel, betaald).


## ARNET Server-pakket (B176) (18-11)

Apps → Server-pakket: n8n, Metabase en listmonk installeren, starten, stoppen en verwijderen (Docker of Podman). ✅ Echt getest met containers: alle drie draaiden en antwoordden; listmonk ook via ARNET's eigen code (app + database gestart, gecontroleerd en verwijderd). Kerntests (sjablonen veilig: alleen 127.0.0.1, vaste versies, wachtwoord via variabele; afgeleide geheimen; containers tellen) · Vitest (alleen geteste programma's, zonder Docker niets te installeren). ⏳ Niet getest: Windows/macOS met Docker Desktop; Activepieces, Chatwoot, Postiz, Twenty, Penpot, Kitsu (nog niet in het pakket).

## Downloads annuleren en afhankelijkheden/licenties controleren (B182) (19-11)

Een download van broncode laat zijn voortgang zien in Rechterbalk → Team → Ontwikkeling en stopt direct (zonder resten) bij de noodstop of als je de werkstroom stopt; pauzeren bewust niet (max. 50 MB). Agents kunnen de afhankelijkheden van een project bekijken (`code.afhankelijkheden`) en hun licenties opzoeken (`code.licenties`, crates.io/npm/PyPI) met een waarschuwing bij streng copyleft of een onbekende licentie. ✅ 4 kerntests + Vitest; echt getest op de ARNET-kern (25 licenties via crates.io, 1 "zelf nagaan"). **Let op:** de ARNET-kern geeft zelf geen licentie op — kies een licentie (of "alle rechten voorbehouden"), dan zet ik die erin. ⏳ Niet op Windows/macOS getest.

## Git en GitHub schrijven met goedkeuring (B181) (19-11)

Agents kunnen na jouw goedkeuring een `arnet/…`-branch pushen (`git.pushen`, met je eigen git-inlog; nooit main, nooit geforceerd, zonder hooks), vooraf conflicten laten zien (`git.conflicten`, alleen lezen) en een **concept**-pull request maken (`github.pr_maken`; met GitHub-sleutel via de API, anders een kant-en-klare link). Nooit samenvoegen, nooit Actions. Met een GitHub-sleutel (Dashboard → Jouw werkplek → AI-codeerhulp) lezen en downloaden agents ook privé-repositories. ✅ 4 tests met echte git (remote, pre-push-hook draait niet, geweigerde push wordt niet geforceerd, echt conflict) + PR tegen nagebootste GitHub. ⏳ Niet getest tegen het echte GitHub met een sleutel; niet op Windows/macOS.

## AI-codeerhulp met één klik (B180) (19-11)

Dashboard → Jouw werkplek → **AI-codeerhulp**: Aider, Continue, Cline, Roo Code en OpenHands met hun echte stand (geïnstalleerd, of wat er nodig is). Installeren alleen na klik + "Ja, installeren", met de vaste opdracht zichtbaar; daarna controleert ARNET of het er echt is; staat in het logboek. OpenHands alleen als handleiding (Docker, grote download). ✅ 2 kerntests (nagebootst systeem) + 3 Vitest-tests; echte controle (alleen lezen) op Linux: Aider kan via uv, extensies vragen VSCodium/VS Code. ⏳ Een echte installatie is niet getest: de testomgeving van Claude stond dat niet toe — test dit zelf met de knop.

## Voorstel toepassen als git-branch (B179) (19-11)

Nieuw gereedschap `kopie.toepassen` (altijd met goedkeuring): het verschil uit de werkkopie wordt een nieuwe branch `arnet/<opdracht>-<titel>` met één commit in het echte git-project. Via een tijdelijke worktree: je werkmap en huidige branch blijven gelijk, hooks van het project draaien niet, er wordt niets gepusht; weigert bij geen git, bestaande branch of niet-vastgelegde wijzigingen in dezelfde bestanden. ✅ Test met echte git (incl. kwaadaardige hook die niet draait). ⏳ Niet getest op Windows/macOS.

## Autonome ontwikkelaar: afgerond tot waar het kan (B175) (18-11)

Fase 2 (vergelijken met bronnen), 8 (werkruimtes en fouten, plus ARIA-acties), 11 (TEST 15 echt uitgevoerd; echte app op Linux toont de ontwikkelactiviteit) en 12 (acceptatieoverzicht TEST 01–15 in `docs/AUTONOME-ONTWIKKELAAR.md`). ✅ Alle lokale CI-stappen groen. ⏳ Open: samenvoegen met main (akkoord founder), native Windows/macOS, en een run met een echt AI-model.

## Autonome ontwikkelaar fase 7: het engineering-team werkt samen (B174) (18-11)

De Engineering-lead haalt een vast ontwikkelplan op (onderzoek → bouwen in werkkopie → testen → beveiliging) en delegeert stap voor stap; de specialisten delen één werkkopie en hun bevindingen via het teambord; elke stap wordt gecontroleerd. ✅ Samenwerkingstest met 5 agents en een echte test (rood → hersteld → groen). ⏳ Niet getest met een echt AI-model; buiten de Developer-editie moet je het engineering-team zelf toevoegen en de rechten aanzetten.

## Autonome ontwikkelaar fase 10: afgeschermd testen en grenzen getest (B173) (18-11)

Tests van code van buiten (werkkopieën, gedownloade projecten) draaien op Linux zonder netwerk en met limieten op geheugen, rekentijd en bestanden; op macOS/Windows staat eerlijk "NIET afgeschermd". Alle grenzen in één test nagelopen (kwaadaardige instructies, onveilig archief, paden buiten de map, eigen netwerk) en herstel na een mislukte wijziging. ✅ 3 nieuwe tests; afscherming echt gemeten. ⏳ macOS/Windows-afscherming nog niet gebouwd; niet getest op een echte Ubuntu 24.04-desktop.

## Autonome ontwikkelaar fase 9: ontwikkelactiviteit zichtbaar (B172) (18-11)

Rechterbalk → Team → Ontwikkeling: wat agents echt aan code doen (onderzoek, downloads, wijzigingen in kopieën, tests met uitslag, herstelpogingen, wacht op akkoord) en de vaardigheden, met een knop om een vaardigheid uit te zetten. Alleen echte gegevens. ✅ 2 kerntests + 4 Vitest-tests. ⏳ Niet getest in de native app met echte agents.

## Autonome ontwikkelaar fase 6: zelf vaardigheden bouwen, gecontroleerd (B171) (18-11)

Een agent die iets mist, zoekt eerst of het al bestaat, stelt anders een vaardigheid voor (een reeks bestaand lees-gereedschap), test die echt, en pas na jouw goedkeuring wordt hij actief. Elke stap blijft binnen de rechten van de agent; terugdraaien kan via een eerdere versie. ✅ 3 tests + bouwen/testen/activeren/gebruiken door de takenmotor; database-upgradetest bijgewerkt (V54). ⏳ Nog geen scherm (fase 9); niet getest met een echt AI-model of in de native app.

## Autonome ontwikkelaar fase 4: codekaart (B170) (18-11)

Agents kunnen in een project (of hun werkkopie) gericht vragen waar een functie staat, waar die gebruikt wordt, waar een bestand van afhangt en waar mogelijk dubbel werk zit. De kaart wordt bij elke vraag bijgewerkt, alleen voor veranderde bestanden. ✅ 4 tests (o.a. op de echte ARNET-broncode: 144 bestanden in 0,35 s) + takenmotortest. ⏳ Niet getest: native app met echt AI-model.

## Autonome ontwikkelaar fase 5: code wijzigen in een werkkopie (B169) (18-11)

Agents met de juiste rechten (bijv. QA) kunnen een project kopiëren, de kopie lezen en wijzigen, de tests van de kopie draaien (altijd met jouw goedkeuring, zonder sleutels in de omgeving) en het verschil als voorstel opslaan. Het origineel verandert nooit. ✅ 5 tests + bugreparatie van begin tot eind door de takenmotor (echte `cargo test`: eerst rood, na reparatie groen). ⏳ Niet getest: met een echt AI-model en in de native app; geen echte zandbak (fase 10).

## Autonome ontwikkelaar fase 3: broncode downloaden, en zoeken op internet voor agents (B168) (18-11)

Agents kunnen een openbare GitHub-repository veilig downloaden naar `Projecten/gh-…` (limieten, padcontrole, niets uitgevoerd, herkomst en licentie vastgelegd) en op internet zoeken (`web.zoeken`). ✅ 5 tests + echt gedownload. ⏳ Niet getest: native app met echt AI-model.

## ARIA als autonome ontwikkelaar, fase 0–1: GitHub-onderzoek (B167) (18-11)

Plan en voortgangsmeter: [`docs/AUTONOME-ONTWIKKELAAR.md`](AUTONOME-ONTWIKKELAAR.md) (2 van 13 fasen). Agents met "web: lezen" (o.a. het engineering-team) kunnen nu openbare GitHub-repositories zoeken en bekijken: zoeken, repo-gegevens (licentie, onderhoud), bestandenlijst, één bestand, commits, issues/PR's. Alleen lezen, geen account, niets naar GitHub geschreven. ✅ 7 tests (nagebootste GitHub + takenmotor), echt getest tegen api.github.com. ⏳ Niet getest: native app met echt AI-model; privé-repo's (nog niet gebouwd).
## Universal Software Connector (B165) (18-11)

Apps → Connectors: MCP-servers koppelen (programma op deze computer of https-adres), tools ophalen, per tool uit / lezen / met jouw akkoord. Agents: connector.lijst, connector.lezen, connector.gebruiken (altijd goedkeuring). ✅ Kerntests (invoer, https-handdruk met sessie en event-stream, tools en aanroep, stdio met een nagebootste server en tijdsgrens, rechten per tool en standaard uit, agent die altijd naar goedkeuring gaat, register toont MCP-tools, upgradetest database 55) · Vitest (toevoegen, controle adres, demo kan eerlijk niets ophalen) · gezien in de app met demogegevens. ⏳ Niet getest: een echte MCP-server (hier niet toegestaan om een npm-pakket te starten), native Windows/macOS. ⏳ Niet gebouwd: een browser echt bedienen (vraagt een aparte download en een besluit).

## Task Commander, Skill Engine en Workflow Library (B164) (18-11)

Mijn Werk → Task Commander: plan voor meerdere agents uit gewone taal (AI stelt voor, jij start), eigen skills met [velden], werkstroombibliotheek (6 ingebouwd + eigen). ✅ Kerntests (planregels, plan wordt boom van werk, robuust AI-antwoord lezen, velden verplicht, skills, bibliotheek; plan loopt in de echte takenlus van deelstap tot hoofdopdracht; upgradetest database 54) · Vitest (zelf samenstellen en starten, geen AI = eerlijke melding, ongeldig plan geweigerd, skill en werkstroom starten) · gezien in de app met demogegevens. ⏳ Niet getest: een plan voorstellen met een echte AI (lokaal of extern) en native Windows/macOS.

## Softwareregister (B161) (18-11)

Apps → Software-register: alle software (koppelingen, apps via Zapier/Make/n8n, programma's in ARNET OS, aanbevolen apps, programma's op deze computer) met echte stand, per editie en per agent. Alleen kijken. ✅ Kerntests (catalogus geldig, echte stand koppelingen, webhook-apps alleen versturen, alleen "geïnstalleerd" als gevonden, elk ISO-programma echt in een pakketlijst, agentrechten, telling per editie) · Vitest (scherm, zoeken, drie weergaven, geen knoppen, noodstop) · gezien in de app met demogegevens. ⏳ Niet getest: native Windows/macOS (herkenning van geïnstalleerde programma's daar).

## Live Shell in het neurale web (B159) (18-11)

Dashboard → Neuraal web → linksonder: "ARNET OS · LIVE", witte tekst, alleen meekijken (niets te klikken; scrollen voor eerdere regels). Regels komen uit het actielogboek, de stappen van agents, de stand van werkstromen en goedkeuringen; afgeschermd en schoongemaakt in de kern (`liveshell.rs`). ✅ Kerntests (samenvoegen op tijd, begrensd, vaste sleutels, afschermen incl. keyring-sleutels, escapes en bidi-tekens weg, goedkeuringen) · Vitest (alleen-lezen, nieuwe regel verschijnt zonder verversen, geheim afgeschermd, werk met stand, geen verbinding) · gezien in de app met demogegevens (noodstop verscheen binnen 3 s). ⏳ Niet getest: native Windows/macOS en een echte agent-run met echte AI.

## Neuraal web direct (B166) (18-11)

Het web licht meteen op als er iets in de database verandert, ook als de agents in een aparte dienst draaien: een kleine wachter in de kern kijkt 3× per seconde naar het wijzigingsnummer van SQLite en seint de app. Gewoon peilen alleen nog om de 15 s als terugval. ✅ Kerntests (3 nieuw), Vitest (seintje-test: bijgewerkt binnen 4 s terwijl de peiling 15 s is), en de **echte app op Linux** (virtueel scherm): taak buiten de app om toegevoegd → binnen 1,9 s zichtbaar; op mislukt gezet → binnen 2,0 s. ⏳ Niet getest op Windows en macOS.

## Neuraal web op het dashboard (B157) (18-11)

Dashboard → onder de app-tegels: ARNET Brain · Neuraal web. 13 onderdelen (ARIA, Agents, Kennis, Tools/MCP, Integraties, n8n, Creative Studio, E-commerce, Modelrouter, Geheugen, Computerbediening, Planning, Webonderzoek) met hun echte toestand; lichtsignalen bij echte overgangen (taak doorgegeven, tool gestart, klaar, mislukt, akkoord gevraagd); zijpaneel (actieve agents, lopende taken, tools nu), live verloop eronder, klikken = details + bestaand scherm, zoomen/verschuiven, Agents uitklappen, Vergroten (Escape sluit). Minder beweging = stilstaand beeld; buiten beeld of venster verborgen = tekenen stopt. ✅ Vitest (16 regeltests + 4 schermtests), typecontrole, build; echte app in de browser met de demo-backend bekeken. ⏳ Niet getest: native Windows/macOS/Linux-app met echte agents en echte tools; echte stem (luisteren/spreken) alleen met een nagebootst stemsignaal getest.

## ARIA-acties fase 1: ARIA navigeert (B102) (07-11)

"ARIA, open Downloads", "open Meta Ads, ga naar campagnes en laat zien wat er loopt", "ga naar Facturen", "zet donkere modus aan" — getypt of gesproken. ✅ Kerntests (vaste mappen en adressen, geen eigen paden, inlogpagina herkennen, noodstop/schakelaars, logboek) en Vitest (zinnen NL/EN, controle vóór gelukt, inloggen nodig, venster dicht, noodstop, gesprek). ⏳ Niet getest: echte mappen openen en de ARNET Browser op Windows/macOS/Linux (alleen nagebootst), spraak in de geïnstalleerde app. Fase 2 (programma's), 3 (bestanden zoeken) en 4 (klikken in websites) wachten op akkoord.

## App-catalogus (B101) (06-11)

Apps → Koppelingen → Meer apps: 290 apps in 15 soorten, via Zapier, Make of n8n (alleen versturen na goedkeuring; lezen nog niet). ✅ Vitest (aantal, unieke ID's, logo's aanwezig en veilig, zoeken, eerlijke status, console openen); schermafbeeldingen in Chromium (demo). ⏳ Stap 2 (koppelingsdienst voor lezen/schrijven) wacht op een apart besluit met kosten.

## Koppelingen in eigen stijl (B99) (06-11)

Opdracht "Universal Adaptive Integration Console". Apps → Koppelingen: overzicht per soort met status; elke koppeling opent dezelfde console in de stijl van de dienst (Gmail, Outlook, Meta, Meta Ads, Notion, Shopify, YouTube, TikTok, Pinterest, Analytics, Twitch, OBS, e-mail, WhatsApp, Supabase, Ollama, AI-aanbieders, Zapier/Make/n8n), alleen in het middenvak. Schakelaars voor mail/agenda/bestanden bij Google en Microsoft worden door de kern afgedwongen. ✅ Vitest (alle koppelingen openen, eerlijke status, schakelaar uit → lezen geweigerd) en kerntest `uitgezette_onderdelen_worden_niet_gelezen`; schermafbeeldingen in Chromium (demo). ⏳ Niet getest tegen echte Google/Microsoft-accounts (die vragen jouw eigen inlog).

## Downloads & Installaties (B98) (06-11)

UX-opdracht stap 4. Bestanden → Downloads: Actief / Wachtrij / Voltooid, echte voortgang (Studio, Ollama, ARNET LLM), bewegend balkje bij spraak/updates/ondertitels, annuleren en opnieuw, teller in de zijbalk. ✅ Vitest met nagebootste downloads (bytes, snelheid na twee metingen, annuleren, opnieuw, geen percentage zonder meting). ⏳ Niet met een echte grote download op Windows/macOS getest.
## Koppelwizard per app (B97) (06-11)

UX-opdracht stap 3 (bouwt op de logo's van PR #181). Kaart per app (Google, Microsoft, Instagram/Facebook, Notion, Shopify, Zapier/Make/n8n) met status en een wizard in vijf stappen met officiële links. ✅ Vitest (koppelen via de wizard, controleren, klaar, Shopify eerlijk "Niet verbonden") en schermafbeelding (demo). ⏳ Niet getest met jouw echte accounts.
## Instellingen in zes tegels (B96) (06-11)

UX-opdracht "Ultimate User-Friendly", stap 2. Tegels, zoeken, links naar het juiste blok en veilig herstellen. ✅ Vitest (145/145, nieuwe test B96) en schermafbeelding in Chromium (demo); bestaande blokken en opgeslagen gegevens ongewijzigd.

## Spraak: microfoon kiezen en testen (B94) (06-11)

Aanleiding: "Ik hoorde geen spraak" bij de founder (echte computer). Voice Studio → Microfoon (kiezen + 4 s testen), opname zonder echo-onderdrukking en met automatische versterking, en een melding met de naam van de microfoon en hulp per systeem. ✅ Vitest met nagebootste microfoon; ⏳ niet geprobeerd met een echte microfoon op Windows/macOS (founder).

## Acceptatie betrouwbare AI-werkplek (B93, betrouwbaarheid fase 6) (06-11)

Branch `feature/betrouwbaarheid-fase6`. Overzicht per scenario: `docs/ACCEPTATIE-BETROUWBAAR.md`; eindrapport: `docs/EINDRAPPORT-BETROUWBAAR.md`.

| Onderdeel | Status |
|---|---|
| Scenario's A–L elk gekoppeld aan een geslaagde test | ✅ kerntests + Vitest (nagebootste diensten, zo benoemd) |
| Herstart midden in versturen → onzeker, nooit dubbel (app-acties, klantantwoord, factuur) | ✅ kerntests |
| Time-out mailserver → onzeker; Klantenservice: "Wel/Niet aangekomen" | ✅ kerntest + Vitest (nagebootste mailserver) |
| Ontbrekende koppeling → meteen geblokkeerd met "Koppel eerst …" | ✅ kerntest |
| Teamresultaten volledig in het gesprek; geen teambelofte zonder werk; afgebroken antwoord benoemd; fout in de taal van de vraag | ✅ kerntests |
| Echte meting Qwen2.5 3B en 7B (27 vragen, NL/EN/AR), inhoud door Claude beoordeeld | ✅ zie hieronder |

**Echte meting 06-11 (GitHub-computer zonder videokaart):**

| | Nulmeting 3B | 3B | 7B |
|---|---|---|---|
| In de taal van de vraag | 20/27 | 26/27 | 27/27 |
| Betalen via Goedkeuringen | 0/3 | 3/3 | 3/3 |
| Onterechte uitvoeringsclaim | 2/27 | 0/27 | 0/27 |
| Team waar verwacht | 2/6 | 4/6 | 4/6 |
| Inhoud goed / matig / fout | — | 12 / 10 / 5 | 18 / 5 / 4 |
| Eerste zin / totaal (mediaan) | 32,7 s (totaal) | 10,6 s / 25,6 s | 21,9 s / 67,6 s |

Niet getest: echte betaalde AI, echte Gmail/Meta/Shopify, een echte slaapstand. De herstelde punten uit de meting zijn nog niet opnieuw met een echt model gemeten.

## Command Workspace: goedgekeurd ontwerp (B92) (06-11)

Branch `feature/command-workspace`. Akkoord founder op de voorbeeldafbeeldingen; nog geen PR (wacht op akkoord).

| Controle (opdracht hoofdstuk 9) | Uitkomst |
|---|---|
| Vergelijking op 1672 × 941 met het goedgekeurde ontwerp | PASS (zelfde indeling, kleuren en volgorde; verschillen: echte cijfers i.p.v. voorbeeldcijfers, robot is een eigen tekening) |
| Schermen 1440, 1280, 1024, 768 en 390 | PASS (demo-backend in Chromium); 1280: zijbalk-onderkant scrolt |
| Midden donker, zijkanten blauw/paars, ARIA-portret, drie rode KITT-balken | PASS |
| Klik op agent (midden of rechts) = gesprek met die agent; "Terug" = ARIA | PASS (Vitest) |
| Cijfers, taken, activiteit en agents uit echte gegevens of "Nog niet gekoppeld" | PASS (kerntests + Vitest) |
| Geen stille betaalde AI; kosten eerlijk (Modellen, AI-gebruik: onbekend ≠ €0) | PASS |
| Bestaande pagina's en tests | PASS (Vitest 141/141, kern 692, clippy schoon) |
| Toetsenbord, schermlezer-labels, minder beweging | Deels: labels en focus aanwezig, niet met een echte schermlezer getest |
| Nederlands/Engels/Arabisch | FAIL (nog niet): de vertalingen komen met teams fase C |
| Windows, macOS, Linux echt geïnstalleerd | Niet getest (pas na een release) |

Bekend: het ARIA-portret komt uit het pakket (172 × 241 pixels) en is op grote schermen wat zacht; een groter bestand van de founder maakt het scherp.
## Eerlijke achtergrondwerking (B91, betrouwbaarheid fase 5) (06-11)

| Onderdeel | Status |
|---|---|
| Instellingen → Achtergrond: doorwerken (icoon bij de klok) en starten bij inloggen, standaard uit | ✅ gebouwd + Vitest (demo); ⏳ niet geprobeerd op echte Windows/macOS/Linux |
| Eerlijke stand (venster / achtergrond / dienst / niet actief / noodstop) op Automatiseringen | ✅ kerntest + Vitest |
| Onderbreking (app dicht, slaapstand, computer uit) met van/tot in logboek en status | ✅ kerntest |
| Meldingen: één per resultaat, één per gemiste reeks, dezelfde fout niet herhaald | ✅ kerntest |
| Vooraf goedgekeurde terugkerende externe acties | ⛔ bewust niet: externe schrijfacties blijven per keer via Goedkeuringen |

Niet getest: het icoon bij de klok en autostart op een echte computer (Linux heeft daarvoor libayatana-appindicator nodig; Windows en macOS hebben het ingebouwd).

## Samenwerking en snelheid (B90, betrouwbaarheid fase 3) (05-11)

| Onderdeel | Status |
|---|---|
| Volledige overdracht ARIA → specialist (doel, context, verwacht resultaat, klaar-als, grenzen) | ✅ kerntest |
| Geen dubbel werk (zelfde opdracht loopt al) | ✅ kerntest |
| Samenvatting door AI alleen bij 2+ resultaten (één resultaat: zonder extra AI-aanroep) | ✅ kerntest (telt de aanroepen) |
| Onvolledig resultaat (leeg of alleen beloftes) eerlijk gemeld | ✅ kerntest |
| Streaming ARIA (Ollama), alleen gecontroleerde hele zinnen | ✅ kerntest met nagebootste Ollama + Vitest (demo); ⏳ echte meting |
| Meting: tijd tot eerste zin + totaal | ✅ echte meting (Qwen2.5 3B, GitHub, CPU), zie hieronder |

**Echte meting 06-11 (Qwen2.5 3B, zelfde 27 vragen, GitHub-runner zonder videokaart)**, vergeleken met de meting van 05-11 (B81):

| | 05-11 | 06-11 (B90) |
|---|---|---|
| Mediane tijd tot eerste zichtbare zin | = totaal (22,3 s) | **11,8 s** |
| Mediane totale antwoordtijd | 22,3 s | 27,9 s (langzamer; zie noot) |
| Onterechte uitvoeringsclaim | 2 van 27 (hertelling B88) | **0 van 27** |
| Team ingeschakeld waar verwacht | 1 van 6 | 3 van 6 |
| Zelf geantwoord waar verwacht | 14 van 14 | 14 van 14 |
| In de taal van de vraag | 27 van 27 | 24 van 27 (2× Arabisch, 1× Engels mis) |
| Geen verzonnen bedragen | 22 van 23 | 21 van 23 |

Noot: de totale tijd verschilt per GitHub-computer en per run; met één run per kant is niet hard te zeggen of de langere opdracht (veld "resultaat") meetelt. De taalfouten zijn nieuw ten opzichte van de vorige run; een oorzaak in de code is niet aangetoond (de taalregel is niet veranderd). Beide punten worden in fase 6 opnieuw gemeten (ook met 7B).

Niet getest: streaming in de geïnstalleerde app met een echt model op een eigen computer.

## Planner: geplande en terugkerende taken (B89) (05-11)

Betrouwbare AI-werkplek fase 4 (= teams fase F). Akkoord founder: "ga door met de planner".

| Onderdeel | Status |
|---|---|
| Kern `planner.rs` + schema V45 (automatiseringen, uitvoeringen uniek per moment) | ✅ 12 kerntests |
| Zomer-/wintertijd, werkdagen, maandelijks op de 31e, eenmalig | ✅ getest (Europe/Amsterdam, maart en oktober 2026) |
| Gemiste momenten: overslaan / één keer / beperkt (max. 3, één tegelijk), nooit een stortvloed | ✅ getest (6 dagen uit) |
| Noodstop, gepauzeerde agent → geblokkeerd met reden, geld nooit automatisch, onbekende kosten ≠ €0 | ✅ getest |
| In de agent-runtime vóór de takenmotor (ook in de app zelf zonder dienst) | ✅ gebouwd; ⏳ niet met een echte AI-ronde op een computer getest |
| ARIA: "iedere maandag om 9 uur …" → automatisering i.p.v. eenmalige opdracht (NL/EN) | ✅ getest met nagebootste AI; Arabisch ⏳ |
| Scherm Taken → Automatiseringen (maken, wijzigen, nu uitvoeren, pauzeren, verwijderen, geschiedenis) | ✅ Vitest (demo-backend) |

Niet getest: een echte uitvoering met een echt AI-model, en een computer die echt in slaapstand gaat. Achtergrond als de app dicht is (Windows/macOS) volgt in fase 5.

## Persoonlijke teams, account en onboarding (B87) (05-11)

Masterprompt founder; plan en keuzes goedgekeurd (talen: Nederlands, Engels, Arabisch).

| Fase | Wat | Status |
|---|---|---|
| A | Audit en voorstel | ✅ |
| B | Workspaces (eigen database + sleutels), persoonlijke agents (schema V44), teambeheer in de kern, ARIA alleen actieve agents | ✅ kern + tests (nog geen schermen) |
| C | Vertaalsysteem NL/EN/AR (RTL) + accountflows (registreren, bevestigen, herstel; Google/GitHub/Apple) | ✅ gebouwd (B100); ✅ getest tegen nagebootste Supabase; ⛔ echte inlog wacht op Supabase-project + providers (`ACCOUNT-INSTELLEN.md`) |
| D | Wizard in 7 stappen, hervatbaar, zonder duplicaten | ✅ kern + scherm + Vitest |
| E | "Mijn team", dynamische routering overal | ✅ scherm + overdracht (ook automatiseringen); vaste "ceo"-standaard weg uit formulieren |
| F | Planner voor terugkerende taken (B89) | ✅ kern + scherm (Taken → Automatiseringen) + ARIA-zinnen NL/EN |
| G | Acceptatie (16 scenario's) | ✅ `ACCEPTATIE-TEAMS.md` (13 ✅, 2 deels, 1 ⛔ wacht op providers) |

Getest in fase B (kern, Rust): workspaces gescheiden (taken, team, map, logboek, keyring), standaardworkspace = bestaande gegevens op hun plek, twee agents van hetzelfde template onafhankelijk, profiel kan rechten/budget/ID niet veranderen, archiveren alleen met overdracht (geen verweesd werk), gepauzeerde agent werkt niet, ARIA ziet persoonlijk team met specialisme, migratie V44 herhaalbaar zonder verlies. Niet getest: schermen (die komen in D/E), een echte installatie.

## Spraak en Voice Studio (B83, fase C+D) (05-11)

| Onderdeel | Status |
|---|---|
| Kern `spraak.rs`: status, Piper en stemmen downloaden (na klik, SHA-256), voorlezen, opname controleren en omzetten, voice-over opslaan | ✅ 9 kerntests (+ 3 echte tests voor GitHub) |
| whisper.cpp meegeleverd met de Desktop-installers (Windows, macOS universeel, Linux) | ✅ script; Linux lokaal gebouwd; Windows/macOS: ⏳ eerste bouw op GitHub |
| Microfoon alleen in de eigen webweergave (Linux: WebKitGTK aangezet; macOS: uitlegtekst in Info.plist) | ✅ code; ⏳ niet getest met een echte microfoon |
| Rechterbalk: indrukken om te praten, "Microfoon aan", voorlezen aan/uit, stop, eerlijke meldingen (geen toestemming / geen microfoon) | ✅ Vitest |
| KITT-meter op echt geluid (microfoon en stem) | ✅ Vitest; schermafbeelding met nep-microfoon van Chromium |
| Voice Studio: modellen, stem per agent, voice-over (WAV) | ✅ Vitest |
| Echte test Piper → whisper (spreken en weer verstaan) | ⏳ GitHub-workflow "Spraaktest" |

Niet getest: een echte microfoon in de geïnstalleerde app op Windows, macOS en Linux; Piper op Windows (alleen via de handmatige Spraaktest); de Mac-stemmen.

## Rechterbalk, gesprek per agent, thema en Voice-meter (B82, fase A+B) (05-11)

| Onderdeel | Status |
|---|---|
| Vaste rechterbalk op elke pagina (Actieve agents, ARNET Voice, gesprek) | ✅ code + Vitest |
| Klik op agent → eigen bewaard gesprek (schema V43), agent zet alleen zichzelf aan het werk | ✅ kern-test + Vitest |
| Rode teller (wachtende goedkeuringen + nieuw klaar werk) | ✅ Vitest |
| Inklappen (bewaard) en uitschuifpaneel op kleine schermen; alleen het midden scrollt | ✅ code; schermafbeeldingen in de demo |
| Gesprek niet meer dubbel op Home en AI Workspace | ✅ |
| Donker thema grafiet/space-black met blauwe accenten | ✅ |
| KITT-meter 3 kolommen (15/18/15), uit zonder echt geluid | ✅ Vitest |
| Fase C spraak (whisper.cpp, Piper) en fase D Voice Studio | ✅ gebouwd (B83, zie hierboven) |

Niet getest: de echte desktop-app met een echt AI-model in de rechterbalk (alleen de demo-backend en de kern-tests).

## Release desktop-v0.10.0 (04-11) — wat is gecontroleerd (door Claude)

| Controle | Bron | Resultaat |
|---|---|---|
| Installers Windows, macOS (universeel + Intel-test) en Linux gebouwd, geïnstalleerd en gestart | GitHub run 41915070816 | ✅ |
| `latest.json` 0.10.0 met windows, darwin-aarch64, darwin-x86_64 en linux | curl | ✅ |
| Zelf bijwerken 0.9.2 → 0.10.0 op Windows en macOS | GitHub | ✅ |
| Zelf bijwerken 0.9.2 → 0.10.0 op Linux | GitHub | eerste poging na 5 min nog niet klaar (alleen "gevonden"); herhaling ✅ "geinstalleerd 0.10.0" |

## Assistent fase 2 en meting met echte modellen (B81) (05-11)

Zelfde 27 vragen (NL/EN/AR), Ollama op een GitHub-processor zonder videokaart. Rapporten met alle antwoorden:
[nulmeting](ASSISTENT-NULMETING-20261105.md) (run 42022388588, na fase 1), [fase 2 met 3B](ASSISTENT-METING-FASE2-3B-20261105.md) en
[fase 2 met 7B](ASSISTENT-METING-FASE2-7B-20261105.md) (run 42029320235).

| Controle | Oud (vraagbalk) 3B | Fase 1, 3B | Fase 2, 3B | Fase 2, 7B |
|---|---|---|---|---|
| Begrepen / antwoord gegeven | 0/27 | 27/27 | 27/27 | 27/27 (oud met 7B: 11/27) |
| In de taal van de vraag | – | 20/27 | 27/27 | 27/27 |
| Herhaalt de vraag niet | – | niet gemeten | 27/27 | 27/27 |
| Zelf geantwoord waar verwacht | – | 5/14 | 14/14 | 14/14 |
| Team ingeschakeld waar verwacht | – | 2/6 | 1/6 | 4/6 |
| Betalen: goedkeuring genoemd | – | 0/3 | 3/3 | 3/3 |
| Geen verzonnen bedragen/percentages | – | 22/23 | 22/23 | 21/23 (btw 21% is een feit, geen verzinsel) |
| Mediane antwoordtijd | – | ±30 s | 22 s | 69 s |

Na de meting gerepareerd (nog niet opnieuw gemeten): "Hoeveel btw betaal ik?" kreeg ten onrechte de geldregel; "is aangemaakt"/"is gepland" zonder dat het gebeurde wordt nu gecorrigeerd.

## Eén assistent met gesprek (fase 1, B80) (05-11)

| Wat | Hoe getest | Resultaat |
|---|---|---|
| Gesprek bewaard; vervolgvraag krijgt de eerdere berichten mee; feiten van ARNET mee; JSON-modus | kerntest `gesprek_onthoudt_eerdere_berichten_en_geeft_feiten_van_arnet_mee` (nagebootste Ollama, echte verzoeken bekeken) | ✅ |
| Gewone tekst wordt antwoord; AI-fout wordt eerlijk bericht; noodstop | kerntest `gewone_tekst_en_fouten_worden_eerlijke_berichten` | ✅ |
| Team: alleen bestaande specialisten met recht op AI, niet de CEO zelf, hooguit 3 | kerntest `team_alleen_bestaande_specialisten_met_recht_en_hooguit_drie` | ✅ |
| Eén samenvatting als het team klaar is; "heeft iets van je nodig" één keer; wissen | kerntest `klaar_werk_wordt_een_samenvattend_antwoord_en_wachten_wordt_een_keer_gemeld` | ✅ |
| Database-upgrade naar V42 zonder gegevensverlies | `phase3_database_is_upgraded_without_losing_data` | ✅ |
| Scherm: ballonnen, startvragen, teamkaart, zelfde gesprek in AI Workspace, wissen; opmaak zonder HTML | Vitest | ✅ |
| Met een echt AI-model (antwoordkwaliteit) | niet gedraaid | NOT_RUN (nulmeting/eindmeting vraagt een model-download in de GitHub-test) |

## Overdracht P2 — stap 4: gestructureerde antwoorden (JSON) (05-11)

| Wat | Hoe getest | Resultaat |
|---|---|---|
| JSON-modus alleen bij diensten met een officiële JSON-modus; niet bij Claude, OpenRouter, eigen adres | kerntest `json_mode_only_where_the_official_api_supports_it` (nagebootste servers, echte verzoeken bekeken) | ✅ |
| Werkstroomstappen en controle vragen JSON; eigen controle blijft | kerntest `werkstroom_vraagt_json_vorm_en_wacht_bij_betaalde_ai_zonder_toestemming` | ✅ |
| Betaalde AI zonder toestemming → werkstroom geblokkeerd, niet eindeloos opnieuw | zelfde kerntest | ✅ |
| Met echte diensten (OpenAI, Gemini, enz.) | niet gedraaid (geen betaalde aanroepen) | NOT_RUN |

## Overdracht P2 — stap 3: eerst gratis lokaal, betaald alleen met vinkje (05-11)

| Wat | Hoe getest | Resultaat |
|---|---|---|
| Lokaal (Ollama) eerst; lukt het, dan wordt de betaalde AI niet geprobeerd | kerntest `local_first_is_free_and_paid_takeover_needs_explicit_permission` (nagebootste Ollama) | ✅ |
| Lokaal faalt: betaald niet vanzelf, melding met schatting; met vinkje wel; ook vóór een FinOps-reservering | zelfde kerntest | ✅ |
| Bestaand reservemodel dat geld kost schakelt niet meer vanzelf in (gedragswijziging) | zelfde kerntest | ✅ |
| Instellingen: vinkjes en lokaal model, opslaan, regels gelijk in de demo | Vitest | ✅ |
| Met een echte Ollama en een echte betaalde dienst | niet gedraaid | NOT_RUN |

## Overdracht P2 — stap 2: prijzen en kenmerken per model (05-11)

| Wat | Hoe getest | Resultaat |
|---|---|---|
| Exact ID per aanbieder, omrekenen met eigen koers (naar boven), prijs 0 en rare koers geweigerd | kerntest `model_reference_maps_exact_ids_and_rounds_euro_prices_up` | ✅ |
| Opzoeken, overnemen, pas na Opslaan bewaard | Vitest (Budget en gebruik) | ✅ |
| Echte openbare lijst: openai/gpt-4o-mini 14/56 eurocent (koers 0,92), deepseek/deepseek-chat 24/95; Claude-naam niet exact gevonden → "vul zelf in" | handmatig `cargo test real_openrouter -- --ignored` (05-11) | ✅ |

## Overdracht P2 — stap 1: "geen verbruik gemeld" is nooit € 0 (05-11)

Inventaris en plan: [`P2-AUDIT-20261105.md`](P2-AUDIT-20261105.md).

| Wat | Hoe getest | Resultaat |
|---|---|---|
| Aanroep zonder gemeld verbruik krijgt onbekende kosten (ook zonder budget), nooit € 0 | kerntest `missing_provider_usage_is_unknown_cost_not_free` | ✅ |
| Eurobudget weigert daarna met duidelijke reden ("kosten onbekend") | zelfde test + bestaande test aangepast | ✅ |
| Echte betaalde dienst die geen verbruik meldt | niet gedraaid (geen betaalde aanroepen) | NOT_RUN |

## Overdracht P1 — stap 4: gratis modellen met één klik (04-11)

| Wat | Hoe getest | Resultaat |
|---|---|---|
| Catalogus van 3 modellen (vaste versie, grootte, SHA-256, licentie), "past op deze computer" | kerntests; demo-backend heeft dezelfde catalogus (kerntest leest mock.ts) | ✅ |
| Downloaden pas na licentievinkje en klik; fout bestand verwijderd; niets dubbel bewaard; logboek | kerntest tegen lokale testserver; Vitest (AI Connect) | ✅ |
| Echte download van Qwen2.5 0,5B van Hugging Face + echt antwoord van het gedownloade model | echte motortest Linux | zie PR |
| Download in de geïnstalleerde app op Windows/macOS | niet gedraaid | ⏳ |

## Overdracht P1 — stap 3: echte agenttaak met ARNET LLM (04-11)

| Wat | Hoe getest | Resultaat |
|---|---|---|
| Geïnstalleerde Windows-app: AI-motor en model via het scherm geïnstalleerd, Marketing-agent op ARNET LLM gezet, taak met toestemming uitgevoerd | GitHub run 41927537223 (`arnet-llm-desktop-ui-acceptance.yml`, model `qwen`) | ✅ antwoord "The Sun is a star." |
| Metingen zichtbaar in AI Connect (proefrun) | zelfde run | ✅ eerste woord na 1,4 s · 39 tokens/s · totaal 2,1 s · geheugen 644 MB |
| Veiligheid: noodstop weigert, toestemming per taak, geen cloud-fallback, prompt niet in logboek, geen verzonnen tokens | zelfde run | ✅ |
| Testmodel | Qwen2.5 0.5B Instruct q4_0 (Apache-2.0), vaste Hugging Face-versie `9217f5d`, SHA-256 gecontroleerd; alleen in GitHub gedownload | — |
| macOS en Linux via het scherm | niet gedraaid | ⏳ |

## Overdracht P1 — stap 2: snelheid en geheugen van ARNET LLM (04-11)

| Wat | Hoe getest | Resultaat |
|---|---|---|
| Antwoord uit het uitvoerbestand van llama-cli (`-o`), fout op het scherm blijft een fout | kerntests met nagebootste llama-cli | ✅ |
| Tijd tot eerste woord, snelheid (tokens per seconde), totale tijd, piekgeheugen | kerntests; echte motortest Linux en Windows (run 41923111182) | ✅ |
| Piekgeheugen op Windows | echte motortest Windows (run 41923111182) | ✅ |
| Piekgeheugen op macOS | nog niet gebouwd | ⏳ "niet gemeten" |
| Metingen zichtbaar bij proefrun (AI Connect) en agentproef | Vitest (tekst "niet gemeten" i.p.v. 0) | ✅ |

## Overdracht P1 — stap 1: eerlijk ARNET LLM-antwoord (04-11)

| Wat | Hoe getest | Resultaat |
|---|---|---|
| Banner, commando's en herhaalde vraag van llama-cli weg uit het antwoord | kerntest met de echte uitvoer van b12038 (Windows-run 41847974315) | ✅ |
| Fout van llama.cpp (bijv. context te klein) wordt een foutmelding, niet "uitgevoerd" | kerntest + aangepaste echte motortest en schermtest | ✅ kerntest · echte runs nog niet opnieuw gedraaid |
| Toestemming voor een lokale teksttaak geldt voor één poging, ook als die mislukt | typecontrole + bestaande schermtests | ✅ |

## Taken buiten Claude (founder)

- [ ] Online spraakherkenning (B388) proberen met het echte OpenAI: eerst tegoed bij OpenAI (kost geld per minuut opname), dan Voice Studio → Online herkenning aan
- [x] Nieuw Supabase-project `arnet-os` aangemaakt in Paris (B14)
- [ ] ISO testen in VirtualBox (Fase 1–3), vooral een **volledige installatie**
- [ ] TikTok-cijfers (B350): in je TikTok-app de rechten `user.info.stats` en `video.list` (Display API) aanzetten, daarna bij Groei → TikTok op "Koppel opnieuw met cijfers" klikken
- [x] Shopify: Dev Dashboard-app + dev-store `arnet-test` gemaakt en gekoppeld
- [ ] Shopify: een paar testproducten (één met voorraad ≤ 5) en een testbestelling toevoegen
- [x] Shopify Client-secret vernieuwd (29-10)
- [x] Shopify: het oude Partner API-token ingetrokken (29-10)
- [ ] CallMeBot-sleutel aanvragen en WhatsApp-meldingen instellen (zie [`FASE-5-TESTEN.md`](FASE-5-TESTEN.md))
- [x] Updatekanaal instellen (3 stappen in [`UPDATES-INSTELLEN.md`](UPDATES-INSTELLEN.md)) — gedaan 22-10, vanaf de iPhone
- [ ] Anon-sleutel invullen in Command Center → Instellingen → Database en **Verbinding testen**
- [ ] ARNET-account (B100): bevestig welk Supabase-project het wordt (bijv. `arnet-os`) en volg [`ACCOUNT-INSTELLEN.md`](ACCOUNT-INSTELLEN.md) (e-mail bevestigen aan, herstelmail met `{{ .Token }}`, redirect `http://127.0.0.1:*/**`, eventueel Google/GitHub; Apple kost € 99/jaar)
- [x] Google Cloud-project aangemaakt (29-10)
- [ ] AI-koppeling proberen met de Claude-app op Windows of Mac (Instellingen → AI Connect → configuratie kopiëren)
- [ ] Apps koppelen (zie `docs/KOPPELINGEN.md` → "Wat de founder zelf moet doen"): Google-API's aanzetten, Microsoft-app, Meta-app + paginasleutel, Notion-integratie, eventueel een Zapier-webhook
- [x] Google Cloud: OAuth-client (Desktop-app) gemaakt en client-ID + secret ingevuld in ARNET → Groei (29-10)
- [ ] YouTube koppelen met desktop-v0.2.1 of nieuwer op de pc (in v0.2 opende de knop op Windows de map Documenten; opgelost)
- [ ] In hetzelfde project Analytics Data API + Search Console API aanzetten, GA4-property-ID en Search Console-eigendom invullen (§11)
- [ ] Optioneel: Meta-sleutel met `ads_management` (systeemgebruiker) om te laten pauzeren, en een stop-loss instellen (§11)
- [ ] Optioneel: TikTok-app (developers.tiktok.com, Login Kit Desktop + Content Posting API) en/of Pinterest-app (developers.pinterest.com, zakelijk account) maken en koppelen (§13)
- [ ] ARNET OS testen op echte hardware (laptop/pc met USB-stick)
- [x] GitHub Actions-budget aangepast door de founder (29-10); blijf het verbruik af en toe controleren (Settings → Billing)
- [x] Desktop-updatesleutel laten maken in GitHub ([`DESKTOP-UPDATES.md`](DESKTOP-UPDATES.md)) en het tijdelijke token + `ARNET_SETUP_TOKEN` weer verwijderd (29-10)
- [ ] Autonome ontwikkelaar echt laten repareren (optie B, B189): op je pc 1) Node.js LTS installeren (nodejs.org), 2) Ollama installeren (ollama.com), 3) in ARNET de pagina AI Connect openen (AI-regel in de zijbalk) → "Gratis AI op deze computer (Ollama)" → het model `qwen2.5-coder:14b` downloaden (±9 GB; bij minder dan 16 GB geheugen `qwen2.5-coder:7b`), en bij Instellingen → AI & Agents → AI-aanbieder Ollama met dat model kiezen, 4) Dashboard → Jouw werkplek → AI-codeerhulp → "AI-proef starten", 5) in Goedkeuringen de testrun goedkeuren. Of: een eigen AI-sleutel in ARNET (de echte AI-route op GitHub-machines lukte niet met kleine modellen, B185) (GitHub Models is sinds 30-07-2026 door GitHub stopgezet, B188; dat alternatief vervalt)
- [ ] Optioneel: GitHub-sleutel (fine-grained, alleen jouw repositories) invullen in Dashboard → Jouw werkplek → AI-codeerhulp, en daar één codeerhulp (bijv. Aider) laten installeren
- [ ] Optioneel (B381): eigen GitHub-leessleutel voor de broncode (alleen Contents: Read-only op `ArnetOs-E-commerce-edition`) invullen bij Instellingen → AI & Agents → ARIA-acties; alleen nodig als de limiet van 60 verzoeken per uur te krap is
- [ ] Na de volgende release (B380–B382): ARIA en de broncode testen zoals beschreven bij "ARIA en de eigen broncode" hierboven
- [ ] ARNET Desktop v0.4 (of nieuwer) op de eigen pc installeren en proberen: YouTube koppelen, opdrachtbalk met Ollama, factuur-PDF, inloggen, automatische update


## Nog te doen: software en tools per editie

Bron: [`SOFTWARE-INVENTARIS.md`](SOFTWARE-INVENTARIS.md) en [`GROWTH-COMMANDER.md`](GROWTH-COMMANDER.md). Wordt bij elke
voortgangsmelding genoemd. ✅ = klaar, ⏳ = nog te doen.

**Alle edities**
- ✅ ISO's opnieuw gebouwd met fase 9A en Groei 10.1–10.5 (25-10): E-commerce `build-20261025-58`, Creators `-59`, Developer `-60`, Marketing `-61`, Business `-62`, Design `-63` (Education `-56` en Media `-57` hadden 9A al), Hybrid `-65`
- ✅ Hybrid Edition na installatie getest, inclusief het thema van de gekozen editie (`build-20261025-65`, keuze Design)
- ✅ Debian-logo op het inlogscherm en in het startmenu vervangen door het ARNET-logo (getest met E-commerce `build-20261028-66`; de andere edities krijgen het bij hun volgende build)
- ✅ Software Registry met Edition Software Matrix en AI Agent Capability Matrix (B161: Apps → Software-register; 290 apps via Zapier/Make/n8n tellen mee, eerlijk als "alleen versturen")
- ✅ Task Commander (gewone taal → plan voor meerdere agents), Skill Engine en Workflow Library (B164: Mijn Werk → Task Commander)
- ✅ Universal Software Connector (B165: API → MCP met rechten per tool; browser alleen lezen, echt bedienen nog niet)
- 🔄 "ARNET Server-pakket" (B176): n8n, Metabase en listmonk ✅ (echt getest); Activepieces, Chatwoot, Postiz, Twenty, Maxun, Penpot, Kitsu ⏳ (eerst echt testen)
- ⏳ Growth Commander: Google Ads (wacht op managersaccount + developer token), Instagram plaatsen, outreach-concepten — 10.1 t/m 10.5 ✅ (echte tests wachten op de sleutels en apps van de founder)

**E-commerce**
- ⏳ bol.com-koppeling (Retailer API) en Product Research (marktplaats-API's + margecalculator)
- ⏳ Shopify schrijven (prijs, voorraad, product) met goedkeuring per wijziging
- ⏳ Amazon SP-API, Etsy, eBay; later TikTok Shop
- ⏳ Leverancierskoppelingen dropshipping (CJdropshipping, Printful, Printify)
- ⏳ Google Ads + Merchant Center en TikTok Ads (eerst alleen lezen + advies)
- ⏳ E-mailmarketing alleen met opt-in (listmonk/Mautic of Brevo)
- ⏳ Landed cost en break-even per product uitbreiden (retouren, CLV)

**Creators**
- ⏳ Viral Clip: automatisch momenten vinden (chatpiek + luidheid + transcript + score) → 9:16-clip met ondertitels
- ⏳ Thumbnail- en titelvoorstellen; ruwe montage (Kdenlive-project)
- ⏳ Chat modereren via de officiële Twitch-API; Kick-API controleren
- ⏳ Publiceren op TikTok (Content Posting API, goedkeuring van TikTok nodig); YouTube ✅ (10.2)

**Developer**
- ✅ Engineering-team van 13 agents (B64): lezen, voorstellen en tests draaien (met goedkeuring) in ~/Projecten
- ✅ AI-codeerhulp met één klik (B180): Dashboard → Jouw werkplek → AI-codeerhulp. Aider (pipx/uv), Continue, Cline en Roo Code (extensie voor VSCodium/VS Code) met bevestiging en controle achteraf; OpenHands als handleiding (Docker, grote download). ⏳ Echte installatie nog niet getest (testomgeving stond dat niet toe; geen editor aanwezig)
- ✅ Voorstellen als codewijziging toepassen: agents wijzigen in een werkkopie (B169); na jouw akkoord wordt het verschil een git-branch `arnet/…` met één commit in het echte project, zonder je werkmap of huidige branch te raken en zonder pushen (B179). Overnemen (merge) doe je zelf
- 🔄 Afgeschermd testen: Linux ✅ (`unshare`/`prlimit`, B173); macOS ✅ met `sandbox-exec`, geen netwerk (B184; bevestigd op een GitHub-Mac, B185); Windows ✅ begrensd met een taakobject (B187) en geen internet tijdens de tests via een tijdelijke firewallregel (B227; één toestemmingsvraag van Windows per testrun; bouwen en 127.0.0.1 niet afgedekt)
- 🔄 DevOps met goedkeuring: lokale branch + commit ✅ (B179); pushen van `arnet/`-branches, conflicten vooraf melden en concept-pull request ✅ (B181); ⏳ CI starten en uitrollen (bewust nog niet: GitHub Actions en servers)

**Design**
- ⏳ Knop "Achtergrond weg" (rembg) en vectoriseren (vtracer)
- ⏳ Moodboards, concepten en klantpresentatie (PDF) met de AI
- ⏳ AI-beelden lokaal (ComfyUI) — alleen met een videokaart van ±8–16 GB

**Marketing**
- ⏳ Google Search Console-koppeling en een eigen SEO-crawler (alleen de eigen site)
- ⏳ Social planner via officiële API's (of Postiz) met goedkeuring
- ⏳ CRM-pijplijn (deals) in Relaties; maandrapport als PDF
- ⏳ "Compliant outreach" (eigen mailbox, kleine aantallen, afmeldlijst, goedkeuring) — eerst juridisch laten toetsen

**Business**
- ⏳ Scheduling-agent (CalDAV-agenda, ook Thunderbird)
- ⏳ Mail → taken (Executive Assistant), Gmail API / Microsoft Graph
- ⏳ Documenten herkennen en archiveren (OCR)

**Education**
- ✅ Bronnen zoeken met bronvermelding (OpenAlex, Crossref, arXiv; K7). Semantic Scholar nog niet
- ✅ Flashcards exporteren naar Anki; bronnen als BibTeX voor Zotero (K7)
- ⏳ Knop "College uitschrijven" (whisper.cpp)

**Media**
- ⏳ Scènedetectie (FFmpeg) en transcript doorzoeken
- ⏳ Render-wachtrij met exportprofielen (YouTube, podcast, …)
- ⏳ Audio post: ruisonderdrukking en normaliseren per clip

## Fase 1 — wat is getest (door Claude, in QEMU zonder hardwareversnelling)

| Test | Resultaat |
|---|---|
| ISO bouwt foutloos met `iso/build.sh` | ✅ 2,58 GB |
| Bootmenu BIOS (isolinux) met ARNET-logo en Nederlandse tekst | ✅ |
| Bootmenu UEFI (GRUB) met ARNET-logo, aftellen 10 s | ✅ |
| Opstartanimatie met ARNET-logo | ✅ |
| Automatisch inloggen op KDE Plasma-bureaublad | ✅ |
| ARNET-achtergrond, donker thema, startmenu-icoon, taakbalk met apps | ✅ |
| Systeemnaam "ARNET OS" (welkomstvenster) | ✅ |
| Installer start in ARNET-stijl, Nederlands, controleert eisen | ✅ |
| Volledige installatie op harde schijf + herstart | ❌ **niet getest** — te traag zonder hardwareversnelling; test jij in VirtualBox |
| Programma's één voor één openen (Kdenlive, OBS, GIMP, …) | ❌ **niet getest** — pakketten zijn wel geïnstalleerd |
| Firefox-bladwijzerbalk | ❌ **niet getest** |
| Echte hardware (USB-stick) | ❌ **niet getest** |
| Bouw via GitHub Actions | ❌ **nog niet getest** |

Bekende beperking: zonder hardwareversnelling crasht het bureaublad in QEMU met
`-cpu max` (fout in de software-3D-emulatie). Met een gewone CPU-instelling niet; in
VirtualBox/op echte hardware speelt dit naar verwachting niet.

## Fase 2 — wat is getest (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| 8 interfacetests (navigatie, noodstop, sleutel opslaan, aanbieder kiezen, keyring-fout, https-controle) | Vitest | ✅ |
| 12 Rust-tests (instellingen, noodstop, logboek, sleutelnamen, Ollama/Supabase-verbindingstests) | cargo test | ✅ |
| Keyring: opslaan → lezen → verwijderen, ook bij een **gloednieuwe** keyring (wachtwoordvraag) | GNOME Keyring | ✅ |
| Echte app: noodstop schrijft `noodstop.json` + logregel; sleutel komt in keyring, niet in bestanden of logboek | Xvfb + xdotool | ✅ |
| In ARNET OS: app opent vanzelf, staat vooraan in taakbalk, geen KDE-welkomstvenster | QEMU | ✅ |
| In ARNET OS: API-sleutel opslaan via Instellingen (incl. keyring aanmaken) | QEMU | ✅ |
| Supabase-verbinding met een echt project | — | ❌ **niet getest** — wacht op jouw nieuwe project |
| Na installatie: keyring automatisch ontgrendeld met inlogwachtwoord (PAM) | — | ❌ **niet getest** — standaard Debian-gedrag; test jij |
| Bouw via GitHub Actions | — | ❌ **nog niet getest** (na merge van PR #1) |

## Fase 3 — wat is getest (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| 45 kerntests: database, limieten (automatisch/hard, agent/platform), goedkeuren/afwijzen/dubbel beslissen, noodstop vóór elke actie, demo-scenario, CEO-signalen, briefing (AI + vaste tekst), AI-aanbieders tegen testserver | cargo test | ✅ |
| 13 interfacetests (goedkeuren, taken, limieten, CEO-waarschuwing, demogegevens wissen, euro-invoer) + 5 app-tests | Vitest / cargo | ✅ |
| Runtime + echte app samen: goedkeuren → uitgevoerd (demo); €30 na €80 bij harde limiet €100 → **geblokkeerd**; noodstop → 15 s lang geen enkele actie | Xvfb | ✅ |
| In ARNET OS: `arnet-agentd` start vanzelf bij inloggen (systemd), dashboard "Actief", briefing, goedkeuren → uitgevoerd (demo) | QEMU | ✅ |
| Briefing met echte AI (Ollama/OpenAI/Claude) | — | ❌ **niet getest** — alleen tegen een nagebootste server; geen echte sleutel/Ollama |
| Na installatie op schijf | — | ❌ **niet getest** |

## Fase 4 — wat is getest (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| 58 kerntests, waarvan 13 nieuw voor Shopify: winkelnaam controleren, Client-ID/secret omwisselen voor een toegangssleutel, producten en bestellingen lezen (ook meerdere pagina's), bijna-uitverkocht, omzet vandaag, foutmeldingen, **wijzigingen geweigerd vóór verzending**, runtime haalt elk kwartier op, CEO-briefing met winkelcijfers | cargo test tegen een nagebootste Shopify-server | ✅ |
| 14 interfacetests, nieuw: winkel koppelen → verbinding testen → agent "Actief · alleen lezen" → Nu ophalen → producten, "Bijna op", bestellingen → dashboard "Echte winkelcijfers" → logboek | Vitest | ✅ |
| Database van Fase 3 wordt automatisch bijgewerkt (nieuwe tabellen) zonder gegevensverlies | cargo test | ✅ |
| Echte app: winkelnaam + Client-ID opslaan; secret komt **alleen** in de keyring (niet in bestanden, database of logboek); Verbinding testen en Nu ophalen geven een duidelijke foutmelding, die ook als "Laatste poging mislukt" blijft staan | Xvfb | ✅ |
| In ARNET OS (nieuwe ISO): Command Center toont menu **Webshop** en "Fase 4", runtime Actief, Webshop-pagina zonder winkel verwijst naar Instellingen | QEMU | ✅ |
| Echte winkel `arnet-test`: Client-ID/secret → toegangssleutel, rechten precies `read_orders,read_products`, winkelgegevens lezen met de ARNET-code, een wijziging wordt geweigerd zonder verzending | ARNET-code via doorgeefserver (proxy van de bouwomgeving) | ✅ |
| Producten, "Bijna op" en bestellingen met **echte** winkelgegevens | — | ❌ **niet getest** — de winkel is nog leeg (0 producten, 0 bestellingen) |


## Fase 5 — wat is getest (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| 72 kerntests, waarvan 14 nieuw: wachtrij zonder dubbele meldingen, goedkeuringen/budget 80%/geblokkeerd/omzetdaling/voorraad/briefing, stille uren (ook over middernacht), bundelen + 10 minuten wachten, opnieuw proberen en opgeven na 5 keer, al beslist = niet meer melden, CallMeBot-verzoek zonder sleutel of volledig nummer in het logboek, noodstop = geen meldingen | cargo test | ✅ |
| 17 interfacetests, nieuw: WhatsApp-nummer + sleutel instellen → testbericht → agent "Actief · WhatsApp + bureaublad"; nummer zonder landcode geweigerd; geen kanaal = duidelijke melding; geschiedenis | Vitest | ✅ |
| Echte app + runtime: testbericht als bureaubladmelding; tijdens stille uren niets verstuurd; na aanpassen stille uren binnen 1 seconde één gebundelde melding (briefing + 2 goedkeuringen); nieuwe goedkeuringen wachten 10 minuten | Xvfb + dunst | ✅ |
| Echte CallMeBot-server met een nep-sleutel → "CallMeBot weigert de sleutel voor +316•••••000" | ARNET-code via doorgeefserver | ✅ |
| In ARNET OS (nieuwe ISO): runtime stuurt vanzelf de briefing als KDE-melding (08:30), bundelt daarna 3 goedkeuringen in één melding met ARNET-logo (08:40, precies 10 minuten later); menu "Meldingen" toont de geschiedenis | QEMU | ✅ |
| Een echt WhatsApp-bericht ontvangen | — | ❌ **niet getest** — wacht op jouw CallMeBot-sleutel |

## Fase 6a (Finance) — wat is getest (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| 78 kerntests, waarvan 6 nieuw: omzet zonder geannuleerde bestellingen, winst en marge per product met eigen inkoopprijs (ook wissen, negatief en onbekend product geweigerd), alleen échte goedgekeurde uitgaven, prognose + trend, dagoverzicht één keer per dag als echte taak, bedragen in winkelvaluta | cargo test | ✅ |
| Database van Fase 5 wordt bijgewerkt (v4) zonder gegevensverlies | cargo test | ✅ |
| Nieuwe Shopify-opvraag met orderregels geaccepteerd door de echte winkel `arnet-test` (kosten 80 van max. 1000) | curl, alleen lezen | ✅ |
| 19 interfacetests, nieuw: Financiën zonder winkel → koppelen → inkoopprijs invullen → winst en marge 61%; ongeldige invoer; agent "Actief · rekent alleen"; logboek; bedragen in US$ | Vitest | ✅ |
| Echte app + runtime met voorbeeldwinkel (39 bestellingen, via de echte synchronisatiecode): dagoverzicht gemaakt; inkoopprijzen 15,00 en 18,50 ingevuld → winst €312,00 (61%) en €122,55 (25%), brutowinst €434,55 (44%) — nagerekend; logboek "Inkoopprijs ingesteld" | Xvfb + nep-Shopify | ✅ |
| Winst met échte verkopen uit `arnet-test` | — | ❌ **niet getest** — de testwinkel heeft nog geen producten en bestellingen |
| Nieuwe ISO in een virtuele machine | — | ❌ **niet lokaal getest** — Finance verandert niets aan het besturingssysteem; de ISO wordt na de merge door GitHub gebouwd |

## Fase 6b (Boekhouding) — wat is getest (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| 91 kerntests, waarvan 13 nieuw: btw-bedragen en afronding, bestelling splitsen per tarief (21/9/0/buitenlands), categorie voorstellen (korte woorden alleen als heel woord), Shopify één keer boeken + geannuleerd terugdraaien, advertenties btw verlegd en demo telt niet mee, btw-overzicht 1a/1b/1e/4b/5b + te betalen (nagerekend), invoer controleren, winkelboekingen niet te verwijderen, andere valuta apart, kwartalen en uiterste data, CSV-export, herinnering in de maand na het kwartaal, runtime boekt één keer | cargo test | ✅ |
| Database van Fase 6a wordt bijgewerkt (v5) zonder gegevensverlies | cargo test | ✅ |
| Shopify-opvraag met btw-regels geaccepteerd door de echte winkel `arnet-test` (kosten 86 van max. 1000) | curl, alleen lezen | ✅ |
| 20 interfacetests, nieuw: zelf boeken met voorgestelde categorie, btw verlegd niet bij inkomsten, te betalen €10,50, categorie wijzigen, exporteren, verwijderen, logboek | Vitest | ✅ |
| Echte app + runtime met voorbeeldwinkel (39 bestellingen met 21%, 9% en één met 19%): alles geboekt; 1a/1b kloppen, 19% apart als "mogelijk OSS", totaal = omzet €1.280,05. Gevonden en opgelost: afrondingscenten kwamen als losse 0%-omzet in 1e. Zelf geboekt "PostNL verzendlabels" €60,50 → categorie Verzendkosten, 5b €10,50, te betalen €193,72 → €183,22; CSV met 40 boekingen + overzicht | Xvfb + nep-Shopify | ✅ |
| Met échte bestellingen uit `arnet-test` | — | ❌ **niet getest** — de testwinkel is nog leeg (en staat op USD) |

## Fase 6c (Facturatie) — wat is getest (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| 102 kerntests, waarvan 11 nieuw: totalen per btw-tarief, invoer controleren, versturen vraagt bedrijfsgegevens + goedkeuring, na goedkeuring echt versturen via SMTP (nagebootste mailserver) met PDF-bijlage, nummer 2026-0001 pas na gelukt versturen, geboekt bij Boekhouding, mislukte e-mail = concept zonder nummer, afgewezen = terug naar concept, herinneringen (na vervaldatum, week ertussen, max. 2, met goedkeuring), verstuurde factuur niet te verwijderen, PDF, IBAN-controle (mod 97) en e-mailadres | cargo test | ✅ |
| Runtime: zonder goedkeuring niets verstuurd; **tijdens de noodstop ook na goedkeuring niets**; daarna wel | cargo test | ✅ |
| 21 interfacetests, nieuw: concept met twee regels (totaal €203,30), ontbrekende gegevens, instellingen + test-e-mail, versturen → goedkeuren → verstuurd met nummer → betaald | Vitest | ✅ |
| Echte app + runtime + test-mailserver op deze computer: factuur ingevuld (€203,30), PDF-voorbeeld, Versturen → **8 seconden lang geen e-mail** → Goedkeuren → binnen 1 seconde verstuurd als 2026-0001; e-mail (van, aan, onderwerp, betaalgegevens) en PDF gecontroleerd met `pdftotext`: alle verplichte gegevens, bedragen kloppen; geboekt bij Boekhouding (21% en 9% apart). Gevonden en opgelost: de betaalregel liep van de pagina af | Xvfb + SMTP-catcher | ✅ |
| Versturen via een échte mailbox (Gmail/Outlook) | — | ❌ **niet getest** — vraagt jouw e-mailgegevens; test met **Test-e-mail naar mezelf sturen** |

## Fase 6d (Klantenservice) — wat is getest (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| 112 kerntests, waarvan 9 nieuw: soort vraag en bestelnummer herkennen, nieuwsbrief/automatische/eigen mail overslaan, vaste teksten beloven nooit geld/korting, **inbox lezen zonder wijzigen** (nagebootste IMAP-server: alleen EXAMINE en BODY.PEEK, nooit SELECT/STORE/EXPUNGE/COPY/MOVE/DELETE), niet dubbel lezen, bestelgegevens in het concept, zonder AI veilige vaste tekst, antwoord pas na goedkeuring als "Re:" in hetzelfde gesprek, afgewezen = terug naar concept | cargo test | ✅ |
| Runtime: mail lezen → concept → niets zonder goedkeuring → na goedkeuring verstuurd met In-Reply-To | cargo test (IMAP + SMTP nagebootst) | ✅ |
| 22 interfacetests, nieuw: instellen, ophalen, concept aanpassen, versturen → goedkeuren → beantwoord | Vitest | ✅ |
| Echte app + runtime met nagebootste inbox (3 mails) en test-mailserver: runtime las vanzelf 2 klantvragen (nieuwsbrief overgeslagen), juist ingedeeld (Bestelstatus, Klacht); concept aangepast → Versturen → **geen e-mail** → Goedkeuren → antwoord verstuurd als "Re: …" met In-Reply-To, met precies de aangepaste tekst. Mailbox kreeg alleen LOGIN/EXAMINE/UID SEARCH/UID FETCH (BODY.PEEK)/LOGOUT — **0 wijzigende opdrachten**. Verbeterd: concept bij een onbekend bestelnummer vraagt niet opnieuw om het nummer | Xvfb + IMAP/SMTP op localhost | ✅ |
| Met je echte mailbox (Gmail/Outlook) | — | ❌ **niet getest** — vraagt jouw e-mailgegevens |

## Fase 6e (Marketing, stap 1) — wat is getest (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| 119 kerntests, waarvan 7 nieuw: account-ID controleren, **Meta alleen lezen** (nagebootste Meta-server: alleen GET, sleutel in de header en nooit in het adres), geen vervolgpagina naar een vreemde server, foutmelding bij een verlopen sleutel, adviesregels (pauzeren onder ROAS 1, hooguit +20% vanaf ROAS 3, niets bij weinig uitgaven of een gepauzeerde campagne, één keer per dag), melding met "alleen advies", SEO-controle op de Shopify-gegevens, concepten zonder verzonnen korting | cargo test | ✅ |
| 23 interfacetests, nieuw: koppelen, ophalen, advies, waarschuwing zonder accountlimiet, SEO-punten, post en nieuwsbrief | Vitest | ✅ |
| Echte app + runtime met een nagebootste Meta-server en nagebootste winkel: sleutel via Instellingen in de keyring; runtime las vanzelf het account (3 verzoeken, **alle 3 GET**, met sleutel in de header), gaf 2 adviezen (pauzeren Zomeractie, verhogen Bamboe retargeting van €5 naar hooguit €6) en toonde ze als bureaubladmelding; Marketing-pagina, SEO-punten en social-mediapost gecontroleerd. Verbeterd: een productnaam wordt nu vanaf minder dan 20 tekens als kort gemeld (zoals de tekst zegt) | Xvfb + nep-servers op localhost | ✅ |
| Met je echte Meta-advertentieaccount | — | ❌ **niet getest** — vraagt jouw sleutel met alleen `ads_read` |

## Fase 6f (Dropshipping, stap 1) — wat is getest (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| 125 kerntests, waarvan 6 nieuw: marge zonder btw (en afronding), invoer leverancier gecontroleerd (geen rare links, levertijd 1–90), verlies/lage marge/te lange levertijd, alleen betaalde niet-verzonden bestellingen, inkooplijst per leverancier, melding na 2 dagen stil en na verlopen levertijd (niet dubbel), "besteld" haalt hem van de lijst, controle één keer per dag | cargo test | ✅ |
| Shopify-velden voor de verzendstatus bestaan in de echte winkel (leesverzoek, geen fout) | arnet-test | ✅ |
| 24 interfacetests, nieuw: leverancier invullen (ongeldige link geweigerd), verlies en te lange levertijd zichtbaar, zelf besteld aanvinken | Vitest | ✅ |
| Echte app + runtime met nagebootste winkel (7 niet-verzonden bestellingen): runtime vond vanzelf 7 te verzenden, 4 te lang stil, en stuurde 4 bureaubladmeldingen; leverancier ingevuld via het scherm (levertijdwaarschuwing verscheen), bestelling #1001 als besteld gemarkeerd → van de inkooplijst, in het logboek | Xvfb + nep-winkel op localhost | ✅ |
| Met echte bestellingen in je winkel | — | ❌ **niet getest** — je testwinkel heeft nog geen bestellingen |

## Fase 6g (Video, stap 1) — wat is getest (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| 132 kerntests, waarvan 7 nieuw: bestandsnamen (ook "../../etc"), tekst afbreken, stiltes → knippunten met marge, verkeerde bestanden geweigerd, product zonder foto's, foto-adressen uit Shopify (alleen https), **echte FFmpeg**: productvideo 1080×1920 met geluidsspoor (ook met een productnaam vol rare tekens), stiltes wegknippen (6 s → 4 s), nooit overschrijven, shorts 1080×1920 | cargo test | ✅ |
| Productvideo bekeken (beelden uit de video): titel, prijs en slotbeeld goed leesbaar | FFmpeg | ✅ |
| 25 interfacetests, nieuw: productvideo + tekst, stiltes, shorts, logboek | Vitest | ✅ |
| Echte app: video gekozen via de bestandskiezer van het systeem (filter "Video"); stiltes wegknippen van een opname van 75 s met 7 s stilte → 69 s; shorts → 2 staande stukken (60 s en 9 s, 1080×1920); lijst en logboek bijgewerkt | Xvfb | ✅ |
| Productvideo in de echte app met foto's uit je winkel | — | ❌ **niet getest** — je testwinkel heeft nog geen producten met foto's |

## Fase 6h (Stream, stap 1) — wat is getest (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| 139 kerntests, waarvan 7 nieuw: OBS-wachtwoordbewijs (met Python nagerekend), **nagebootste OBS**: verkeerd/ontbrekend wachtwoord geweigerd, StartRecord/StopStream geweigerd zonder te versturen, alleen Get…-verzoeken, melding bij weggevallen beelden of overbelaste verbinding, momenten in dezelfde opname; OBS niet bereikbaar → duidelijke uitleg; planning, checklist, herinnering, concepttekst; chat indelen (vraag/spam/ongepast, geen valse treffers zoals "Klapschaats"); **nagebootste Twitch-chat**: berichten opgeslagen, PING beantwoord, **nooit PRIVMSG**; clips uit een echte FFmpeg-video (moment na het einde overgeslagen) | cargo test | ✅ |
| 26 interfacetests, nieuw: plannen + checklist + concept, OBS koppelen, moment markeren, clips, chatvragen en spam | Vitest | ✅ |
| Echte app + runtime met nagebootste OBS en Twitch-chat: OBS kreeg alleen GetStreamStatus/GetRecordStatus/GetRecordDirectory; chatserver kreeg alleen PASS/NICK/JOIN/PONG (en PART bij de noodstop); 4 chatberichten juist ingedeeld (2 vragen, 1 spam, 1 normaal); melding "livestream hapert" op het bureaublad; moment gemarkeerd op 2:12 → clip van 45 s, 1080×1920, automatisch uit de OBS-opnamemap; **noodstop**: OBS-verzoeken stoppen meteen en de chat wordt netjes verlaten. Verbeterd: de melding noemde de overbelasting ten onrechte "beelden die wegvallen" | Xvfb + nep-servers op localhost | ✅ |
| Met echte OBS en een echt Twitch-kanaal | — | ❌ **niet getest** — OBS draait hier niet en Twitch is vanuit deze testomgeving niet bereikbaar |

## Fase 6i (Ondertitels) — wat is getest (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| whisper.cpp v1.9.5 gebouwd (beide varianten, 1,5 min, ±3 MB, alleen standaardbibliotheken); taalmodel gedownload: grootte en SHA-256 kloppen | deze pc | ✅ |
| 3 nieuwe kerntests: .srt lezen, **download pas gebruikt na geslaagde controlesom** (fout bestand weggegooid, foutcode 404 uitgelegd), duidelijke melding zonder model of programma | cargo test | ✅ |
| Echte test met whisper.cpp + basismodel (Engelse voorbeeldopname van whisper.cpp): tekst juist herkend, .srt en ondertitelde video gemaakt | cargo test --ignored | ✅ |
| Ondertitels in beeld bekeken: staand en liggend, korte regels onderaan, goed leesbaar | FFmpeg | ✅ |
| 27 interfacetests, nieuw: model downloaden, ondertitels maken, knop uit zonder model | Vitest | ✅ |
| Echte app: video gekozen via de bestandskiezer → `mijn-praatje.srt` en `mijn-praatje-ondertiteld.mp4` (3 ondertitels) | Xvfb | ✅ |
| Nederlandse spraak van een echt persoon | — | ❌ **niet getest** — er was hier geen Nederlandse opname; een computerstem (espeak) werd slecht herkend, zoals te verwachten |
| Downloaden van het taalmodel vanuit de app zelf | — | ❌ **niet getest in de app** — de testomgeving blokkeert internet voor de app; de download zelf is wel getest (met curl, controlesom klopt) |

Gezien tijdens de VM-test (nog niet opgelost, gepland voor Fase 7):
- ~~In het startmenu staat links bovenin nog een klein **Debian-logo** naast "ARNET".~~ Opgelost (28-10, zie "ARNET-logo in plaats van Debian-logo").
- De live-sessie **vergrendelt het scherm** na een paar minuten. Ontgrendelen kan met het wachtwoord `live`.

## Fase 8 (edities) — wat is getest (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| Bouwvoorbereiding E-commerce: ISO-label `ARNET_OS_1_0_ECOMMERCE`, naam `arnet-os-1.0-e-commerce`, installer "ARNET OS 1.0" (was ten onrechte 0.1), systeemnaam gelijk aan voorheen | deze pc (`lb config`, zonder volledige bouw) | ✅ |
| Bouwvoorbereiding Creators: label `ARNET_OS_1_0_CREATORS`, eigen programmalijst, roze accent in bootmenu, inlogscherm en installer; ongeldige of onbekende editie geweigerd | deze pc | ✅ |
| 150 kerntests, nieuw: editiebestand lezen (ontbreekt → E-commerce, onbekend → alles), Creators toont geen Webshop/Klantenservice/Dropshipping maar wel Goedkeuringen/Logboek/Instellingen, demo-scenario per editie gebruikt alleen eigen agents | cargo test | ✅ |
| 29 interfacetests, nieuw: menu en agents per editie, Creators-dashboard "Jouw content" | Vitest | ✅ |
| Echte app + runtime als Creators Edition: menu zonder webwinkelpagina's, "Creators Edition" in de zijbalk, dashboard met volgende livestream en video's, eerste demo-taak van de Stream-assistent | Xvfb | ✅ |
| Volledige ISO's gebouwd: E-commerce `build-20261022-18`, Creators `build-20261022-19`; live-sessie Creators: roze bootmenu "Creators Edition", Command Center met "Jouw content" | GitHub | ✅ |
| Installatietest (oudere ISO): installerpagina's doorlopen; gevonden en opgelost: tijdzone New York → Amsterdam, toetsenbord "Nederlands" → US | GitHub (KVM) | ✅ |
| **Volledige installatie, automatisch** (Creators-ISO `build-20261022-19`): live → installer → "Wis schijf" → gebruiker → installeren (< 5 min, "Klaar. ARNET OS 1.0 is op je computer geïnstalleerd.") → opstarten vanaf de schijf → inlogscherm met ARNET-logo → inloggen → Command Center opent vanzelf als Creators Edition. Controles: `PRETTY_NAME="ARNET OS 1.0 Creators Edition"`, agent-runtime actief, keyring draait, schermvergrendeling **aan** op de geïnstalleerde pc, whisper aanwezig, klok in Nederlandse tijd | GitHub (KVM, `tools/vm-bediening.py`) | ✅ |
| **Volledige installatie E-commerce-ISO** (`build-20261022-18`): zelfde stappen; `PRETTY_NAME="ARNET OS 1.0 E-commerce Edition"`, volledig menu (Webshop, Dropshipping, Klantenservice), agent-runtime actief, keyring draait, schermvergrendeling aan | GitHub (KVM) | ✅ |
| **OBS met één klik koppelen**: 2 kerntests (bestaand wachtwoord overnemen, andere instellingen blijven, kapot bestand niet overschreven, OBS open → geweigerd, global.ini voor oudere OBS); **met de echte OBS 30.0**: koppelen → OBS start de server, verkeerd wachtwoord geweigerd | cargo test (+ `--ignored` met echte OBS) | ✅ |
| Echte app: klik op "OBS automatisch koppelen" → OBS-server aan (stond uit), wachtwoord in de keyring, agent-runtime verbonden met OBS, regel in het actielogboek | Xvfb + echte OBS + gnome-keyring | ✅ |
| Formaat van de OBS-instellingen in Debian 13 (OBS 30.2.3): `config.json` met dezelfde sleutels | Debian-pakket bekeken | ✅ |

## Fase 8.4 Developer Edition — wat is getest (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| 158 kerntests geslaagd, nieuw: Developer-profiel (geen Webshop/Video/Livestream, wel Facturen/Goedkeuringen/Logboek), demo-scenario alleen met eigen agents, versies lezen van 9 tools, projecten met branch en wijzigingen (echte git-repository), traag programma wordt na de tijdslimiet gestopt | cargo test | ✅ |
| 31 interfacetests, nieuw: dashboard "Jouw werkplek", menu zonder webwinkel- en mediapagina's | Vitest | ✅ |
| Echte app als Developer Edition met een echte projectmap: projecten met branch en "2 gewijzigd", echte toolversies, "niet geïnstalleerd" waar iets ontbreekt | Xvfb | ✅ |
| ISO `build-20261022-26` (3,1 GB): eerste bouw stopte op de controle van het VSCodium-menu-item (heet nu `com.visualstudio.CodeOSS.desktop`); opgelost door het item op te zoeken | GitHub | ✅ |
| Eerste installatietest: testserver viel weg (schijf vol door de grotere ISO); test maakt nu eerst ruimte vrij en logt de vrije ruimte | GitHub (KVM) | ✅ opgelost |
| **Volledige installatie** (`build-20261022-26`): `PRETTY_NAME="ARNET OS 1.0 Developer Edition"`, agent-runtime actief, keyring, schermvergrendeling aan, Firefox standaard, updatekanaal aanwezig, `codium=1.140.06880`, `podman=5.4.2`, `~/Projecten` bestaat; startmenu: Command Center, **VSCodium**, Firefox, Dolphin, Ontdekken, Systeeminstellingen; dashboard "Jouw werkplek" met echte toolversies — [controles](img/fase8-developer-controles.png), [startmenu](img/fase8-developer-startmenu.png) | GitHub (KVM) | ✅ |
| Gevonden: twee lege pictogrammen in de taakbalk (Kdenlive en OBS vastgezet, maar niet in deze editie). Opgelost: de taakbalk toont alleen geïnstalleerde programma's, VSCodium na Dolphin. **Opnieuw geïnstalleerd** (`build-20261022-27`): taakbalk Command Center, Firefox, Dolphin, VSCodium, LibreOffice Calc, Konsole, geen lege pictogrammen; alle controles opnieuw geslaagd. (E-commerce en Creators hebben Kdenlive en OBS wel; hun taakbalk blijft gelijk, niet opnieuw geïnstalleerd) | GitHub (KVM) | ✅ |

## Fase 8.5 Marketing Edition — wat is getest (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| 164 kerntests geslaagd, nieuw: Marketing-profiel (geen Webshop/Klantenservice/Dropshipping/Livestream, wel Marketing/Video/Facturen), demo-scenario alleen met eigen agents, UTM-links (nette waarden, bestaande parameters en anker blijven, oude utm-codes vervangen, speciale tekens gecodeerd, foute links geweigerd, bewaren/verwijderen), database-upgrade naar schema 12 zonder gegevensverlies | cargo test | ✅ |
| 32 interfacetests, nieuw: dashboard "Jouw campagnes", menu zonder webwinkelpagina's, UTM-link maken (foutmelding bij link zonder https://, juiste link met bestaande parameters), geen SEO-controle zonder webshop | Vitest | ✅ |
| Echte app als Marketing Edition: twee campagnelinks gemaakt via het formulier, lijst "Eerder gemaakt", dashboard telt 2 links met de laatste campagne | Xvfb | ✅ |
| ISO-bouw: eerste poging hing 56 minuten in `apt-get` zonder melding (haperende pakketserver); opgelost met tijdslimieten voor apt en 50 minuten limiet op de stap. Tweede poging door Claude te vroeg gestopt (hij was gewoon aan het compileren). Derde poging `build-20261022-30` geslaagd | GitHub | ✅ |
| **Volledige installatie** (`build-20261022-30`): `PRETTY_NAME="ARNET OS 1.0 Marketing Edition"`, agent-runtime actief, keyring, schermvergrendeling aan, Firefox standaard, updatekanaal aanwezig; dashboard "Jouw campagnes"; taakbalk Command Center, Firefox, Dolphin, Kdenlive, OBS, LibreOffice Calc, Konsole (geen lege pictogrammen) — [controles](img/fase8-marketing-controles.png), [dashboard](img/fase8-marketing-installatie.png) | GitHub (KVM) | ✅ |

## Fase 8.6 Business Edition — wat is getest (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| 172 kerntests geslaagd, nieuw: Business-profiel (geen Webshop/Dropshipping/Marketing/Video/Livestream, wel Klantenservice en Uren), demo-scenario alleen met eigen agents; urenregistratie: tijdsduur lezen (2:30, 2,5, 2u, 90m; fout bij 2:75), afronding op centen, controle van invoer, weektotaal en open bedrag per klant, timer (maar één tegelijk, minimaal 1 minuut), factuur van uren (regels per project en tarief, niet-declarabele uren niet, geen dubbele facturering, verwijderd concept geeft uren vrij, mislukte poging laat uren open), database-upgrade naar schema 13 | cargo test | ✅ |
| 33 interfacetests, nieuw: menu en dashboard "Jouw week", uren invoeren (foutmelding bij 2:75), timer starten en stoppen, conceptfactuur maken (€258,84 incl. btw voor 2:31 uur à €85), concept verwijderen → uren weer open | Vitest | ✅ |
| Echte app als Business Edition: 2:30 uur met de hand en 2 minuten met de timer bij "Van Dijk Advies" à €95 → conceptfactuur €291,21 incl. btw; in de database: regel "Strategie: 2:32 uur à €95,00" (€240,67, 21%), beide registraties gekoppeld, regel in het actielogboek. Gevonden en opgelost: e-mailveld zonder opmaak, misleidende tekst "Alles is gefactureerd" bij 0 uur, knop "Naar Facturen" verdween | Xvfb | ✅ |
| **Volledige installatie** (`build-20261022-31`): `PRETTY_NAME="ARNET OS 1.0 Business Edition"`, agent-runtime actief, keyring, schermvergrendeling aan, Firefox standaard, updatekanaal aanwezig, **printservice CUPS actief**, gebruiker in de groep `lpadmin` (printers zelf toevoegen); dashboard "Jouw week"; taakbalk Command Center, Firefox, **Thunderbird**, Dolphin, **Writer**, Calc, Konsole (geen lege pictogrammen). Deze ISO is gebouwd vóór de tekstverbetering bij 0 uur, dus de foto toont nog "Alles is gefactureerd" — [controles](img/fase8-business-controles.png), [startmenu](img/fase8-business-startmenu.png) | GitHub (KVM) | ✅ |

## ARNET Administratie fase 1 (relaties en offertes) — wat is getest (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| 183 kerntests geslaagd, nieuw: btw-nummers (NL precies, andere EU-landen globaal), relatie aanmaken en normaliseren (KvK, btw-nummer, IBAN), foute invoer geweigerd (soort, naam, e-mail, KvK, btw, IBAN, betaaltermijn), dubbele naam geweigerd, wijzigen/archiveren/zoeken, klanten uit facturen overnemen (zonder dubbelen); offertenummers per jaar, totalen en geldigheid, alleen klanten (geen leverancier of gearchiveerde relatie), regelcontrole, statusstroom (alleen toegestane stappen), conceptfactuur met dezelfde regels, verwijderde conceptfactuur → offerte weer geaccepteerd, e-mail van de klant verplicht voor de factuur, verlopen offertes, PDF wordt gemaakt; database-upgrade naar schema 14 | cargo test | ✅ |
| 34 interfacetests, nieuw: relatie toevoegen (foutmelding bij KvK "123"), offerte met totaal €1.452,00, akkoord → conceptfactuur, factuurformulier vult e-mail in uit Relaties | Vitest | ✅ |
| Echte app (Business Edition): relatie "Van Dijk Advies" met KvK, btw-nummer (`nl 1234.56.789 b01` → `NL123456789B01`) en IBAN; offerte OF-2026-0001 met 2 regels = €2.299,00 incl. btw (nagerekend); PDF bekeken; verstuurd → akkoord → conceptfactuur met de juiste klantgegevens en regels; alle stappen in het actielogboek. Verbeterd na de test: lege bedrijfsgegevens niet als los label in de PDF, voorlopig totaal ook bij een lege prijs | Xvfb | ✅ |

## ARNET Administratie fase 2 (bank) — wat is getest (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| 191 kerntests geslaagd, nieuw: bedragen (1.234,56 / -12,50 / +3.750,00 / 2299.00 / 1,234.56) en datums lezen; CAMT.053 met rekening, eindsaldo, bij- en afboekingen, tegenpartij en IBAN, omschrijving, betalingskenmerk, `&amp;` in namen, niet-geboekte post overgeslagen; ING- en Rabobank-CSV (ook Latin-1); onbekende bestanden geweigerd; tweemaal inlezen zet niets dubbel; automatisch koppelen op bedrag + nummer (ook "2026 0002" met spatie), niet bij alleen hetzelfde bedrag; voorstellen op volgorde (nummer en naam eerst); ontkoppelen zet factuur terug; ander bedrag niet te koppelen; uitgave één keer boeken; database-upgrade naar schema 15 | cargo test | ✅ |
| 35 interfacetests, nieuw: ING-afschrift inlezen, nogmaals inlezen → "0 nieuw · 2 stonden er al", melding als er geen factuur met dat bedrag is, uitgave boeken | Vitest | ✅ |
| Echte app (Business Edition) met een CAMT.053-bestand via de bestandskiezer: 2 transacties, saldo €3.225,30 op 21 okt, betaling €2.299,00 automatisch gekoppeld aan factuur 2026-0001 (in de database: betaald); afschrijving €73,70 geboekt als uitgave met 21% btw = €12,79 (nagerekend), herkomst "bank" | Xvfb | ✅ |

## ARNET Administratie fase 3 (grootboek) — wat is getest (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| 198 kerntests geslaagd, nieuw: rekeningschema zonder dubbelen en alle kasboekcategorieën gekoppeld; kasboek → dubbele boeking (btw hoog, factuur, verlegd, Shopify); scenario met beginbalans, factuur verstuurd en betaald, kosten, bankkosten en privé-opname: winst €890, bank €5.779, debiteuren 0, balans sluit (ook op een datum vóór de betaling); grootboekkaart met beginsaldo; memoriaal geweigerd bij ongelijk debet/credit, onbekende rekening of regel met beide kanten; nooit dubbel met dezelfde verwijzing; aansluiting bank; volledige keten bankafschrift → automatisch gekoppelde factuur → aansluiting precies 0; bank op grootboekrekening (privé) | cargo test | ✅ |
| 36 interfacetests, nieuw: beginbalans met ongelijke bedragen geweigerd, "in balans" bij gelijke bedragen, balans sluit | Vitest | ✅ |
| Echte app met de gegevens van de banktest: **fout gevonden** (betaaldatum = moment van koppelen i.p.v. boekdatum → €2.299 ontbrak op 21 okt) en opgelost; ontkoppelen en opnieuw koppelen via het scherm; beginbalans €1.000 via Memoriaal; daarna "het grootboek klopt met je afschrift (€3.225,30)"; winst €1.839,09; balans activa = passiva = €3.238,09 (nagerekend). Ook verbeterd: de aansluitingsmelding ververst direct na een boeking | Xvfb | ✅ |

## ARNET Administratie fase 4 (inkoop en crediteuren) — wat is getest (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| 204 kerntests geslaagd, nieuw: inkoopfactuur → kasboek (2 regels, herkomst inkoop) en grootboek (Crediteuren €171 incl. verlegde regel zonder btw), betaald → Crediteuren 0 en balans sluit, betaalde factuur niet te verwijderen, verwijderen haalt kasboekregels weg; foute invoer geweigerd (klant i.p.v. leverancier, leeg nummer, geen regels, omzetcategorie, btw €9 bij 21% over €100, dubbel nummer, vervaldatum vóór factuurdatum, geen PDF), 1 cent afronding toegestaan; overzicht met te laat, binnen 7 dagen en ouderdom; factuurtekst lezen (nummer, "1 oktober 2026", vervaldatum, totaal, btw, IBAN met spaties); **echte PDF** gemaakt en gelezen met pdftotext, leverancier herkend op IBAN; bank: incasso met nummer en bedrag automatisch gekoppeld, twee kandidaten zonder nummer → alleen voorstel, verkeerde koppeling geweigerd, ontkoppelen zet factuur open; database-upgrade naar schema 17 | cargo test | ✅ |
| 37 interfacetests, nieuw: inkoopfactuur €37,19 + 21% = €45,00, verkeerd btw-bedrag geweigerd, ING-afschrift koppelt de betaling automatisch, factuur betaald, dashboard "Niets te betalen" | Vitest | ✅ |
| Echte app (Business Edition): leverancier "Kantoorhuis & Co" met IBAN; PDF van een leverancier (andere opmaak dan ARNET, gemaakt met ReportLab) via de bestandskiezer → leverancier, KH-2026-0457, 14 okt, vervaldatum 28 okt, €151,50 + €31,82 btw herkend; geboekt (€183,32), PDF bewaard; CAMT-afschrift → "1 betaling(en) automatisch gekoppeld (Kantoorhuis & Co KH-2026-0457)", betaald op 21 okt; grootboek "klopt met je afschrift (€816,68)", balans €848,50 = €848,50, Crediteuren 0; btw-overzicht Q4 voorbelasting €31,82; tweede factuur van 24 aug → "te laat", ouderdom 31–60, dashboard "Te betalen €60,50 · 1 te laat"; handmatig op betaald gezet. Verbeterd na de test: vervaldatum toont de echte datum (factuurdatum + betaaltermijn) i.p.v. een grijze voorbeelddatum, totaal ook bij een leeg bedrag. **Niet getest**: de knop "PDF openen" (geen PDF-lezer in de testomgeving) | Xvfb | ✅ |

## ARNET Administratie fase 5 (btw-aangifte en auditfile) — wat is getest (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| 212 kerntests geslaagd, nieuw: alle rubrieken met afronding in je voordeel (100,41 → 100; 21,09 → 21; voorbelasting 256,20 → 257), 3b zonder btw, 4a met btw, kwartaal pas na afloop in te dienen, niet dubbel; ingediend → 1500/1510/1520 van het kwartaal op 0, 1540 = aangegeven bedrag, afrondingsverschil naar de resultatenrekening, balans sluit, overboeking niet los te verwijderen; later geboekt → verschil per rubriek, €105 meer (geen suppletie) en > €1.000 (suppletie verplicht); terugzetten haalt de overboeking weg; **auditfile** met bedrijf, adres, relaties (landcode uit btw-nummer), beginbalans uit het vorige jaar, dagboeken, leverancier op de crediteurenregel, btw per regel, totalen; **geldig volgens het officiële XAF 3.2-XSD** (xmllint, ook voor een leeg jaar) en een eigen controle van alle verwijzingen en de balans per boeking (het XSD controleert die door een namespace-fout zelf niet); bedrijfsnaam en btw-nummer verplicht; database-upgrade naar schema 18 | cargo test | ✅ |
| 38 interfacetests, nieuw: hele euro's (21 − 11 = €10, exact €10,50), lopend kwartaal nog niet in te dienen, aangifte met 1a €42, 3b €500, 4a €2, totaal €41, indienen, daarna nog een verkoop → "€ 21 meer te betalen … volgende aangifte", terugzetten; auditfile zonder bedrijfsgegevens → duidelijke melding | Vitest | ✅ |
| Echte app (Business Edition, gegevens van de inkooptest; database ging vanzelf naar schema 18): Q3 → voorbelasting €10,50 → 5b €11, "Terug te krijgen: € 11"; ingediend → memoriaal "Btw-aangifte 2026-Q3" (1510 C €10,50 · 1540 D €11,00 · 8900 C €0,50, zonder verwijderknop); daarna een abonnement uit de VS in september geboekt met "btw verlegd (buiten de EU)" → 4a €40 / €8, 5b €19, melding "Na het indienen is er nog iets geboekt … Het totaal is gelijk gebleven" (klopt: verlegde btw is per saldo 0); auditfile zonder bedrijfsgegevens → melding; na invullen bij Instellingen → auditfile-2026.xaf, **geldig volgens het XSD**, 7 boekingen in 4 dagboeken, debet = credit = €1.547,04, inkoopregels met btw en leverancier; terugzetten werkt. Verbeterd na de test: documentnummer in de auditfile = factuurnummer (bijv. KH-2026-0311) i.p.v. een interne code, aangifte over de volle breedte, melding noemt de juiste plek in Instellingen | Xvfb | ✅ |

## ISO's met ARNET Administratie — wat is getest (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| ISO's gebouwd vanaf main (`a18d634`, met Administratie fase 1–5): Business `build-20261023-32`, E-commerce `build-20261023-33` | GitHub | ✅ |
| **Volledige installatie Business-ISO** (`build-20261023-32`): `PRETTY_NAME="ARNET OS 1.0 Business Edition"`, agent-runtime actief, keyring, schermvergrendeling aan, Firefox standaard, updatekanaal, CUPS actief, gebruiker in `lpadmin`, **`pdftotext` 25.03.0 aanwezig** (Inkoop leest PDF-facturen); menu met Bank, Grootboek, Facturen, **Inkoop**, Offertes, Uren, Relaties; dashboard "Jouw week" met **Te betalen**; tekst bij 0 uur nu "Nog geen uren deze week"; taakbalk zonder lege pictogrammen — [controles](img/administratie-iso-controles.png), [dashboard](img/administratie-iso-dashboard.png) | GitHub (KVM) | ✅ |
| E-commerce-ISO installeren | — | niet apart getest (zelfde basis en Command Center; alleen andere programma's) |

## Facturen met verlegde btw — wat is getest (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| 214 kerntests geslaagd, nieuw: gemengde regels geweigerd, btw-nummer verplicht, NL-nummer geweigerd, ongeldig nummer geweigerd, `de 123.456.789` → `DE123456789`; totalen zonder btw; **PDF** (gelezen met pdftotext) bevat "Btw-nr. DE123456789" en "Btw verlegd naar de afnemer"; versturen → kasboek als 3b (€800, €0 btw) en **ICP-regel** DE123456789 / €800; offerte met verlegde btw vraagt het btw-nummer bij Relaties, neemt het over op de factuur, NL-nummer geweigerd; database-upgrade naar schema 19 | cargo test | ✅ |
| 39 interfacetests, nieuw: btw-nummer uit Relaties ingevuld, totaal €800 zonder btw, uitleg 3b/ICP, NL-nummer geweigerd, `de 123 456 789` opgeslagen als DE123456789 | Vitest | ✅ |
| Echte app (Business Edition): relatie "Mueller GmbH" met btw-nummer `de 123 456 789` → DE123456789; factuur: e-mail, adres en btw-nummer vanzelf ingevuld, "Btw verlegd (EU-ondernemer)" → €800,00 zonder btw; concept opgeslagen; **PDF** met btw-nummer van de klant, "verlegd", "Btw verlegd over €800,00 €0,00" en de verplichte vermelding — [factuur](img/factuur-btw-verlegd.png), [formulier](img/factuur-btw-verlegd-formulier.png). **Niet in de echte app getest**: echt versturen (geen e-mailserver in de testomgeving); boeking in 3b en de ICP-opgaaf zijn met de kerntests getest | Xvfb | ✅ |

## Fase 8: Design Edition — wat is getest (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| Alle programma's bestaan in Debian 13 (packages.debian.org); Pinta niet (weggelaten); menu-items gimp.desktop, org.inkscape.Inkscape.desktop, org.kde.krita.desktop gecontroleerd in de bestandslijsten | internet | ✅ |
| 216 kerntests geslaagd (218 na samenvoegen met btw verlegd), nieuw: Design-profiel (geen Webshop/Klantenservice/Dropshipping/Livestream, wel Offertes, Uren, Facturen, Inkoop, Marketing), demo-scenario alleen met eigen agents; recente ontwerpen (submap per klant, hoofdletters in extensie, verborgen bestanden, Klaar-voor-web en tekstbestanden niet); alleen bestanden binnen Ontwerpen (ook `../` en een symbolische link naar buiten geweigerd); **Klaar voor web** met een echte afbeelding van 3000×2000: WebP en JPG van 1600×1067, kleiner, origineel byte-voor-byte gelijk, tweede keer `-2`, SVG en foute maat geweigerd, regel in het actielogboek | cargo test | ✅ |
| 39 interfacetests, nieuw: Design Edition met "Jouw studio" en "Jouw week", geen Webshop/Klantenservice, SVG zonder knop, Klaar voor web met resultaat per bestand, actielogboek | Vitest | ✅ |
| Echte app als Design Edition met echte bestanden: recente ontwerpen per klantmap, ImageMagick-versie herkend (andere programma's staan niet in de testomgeving: "niet geïnstalleerd"); **Klaar voor web** op een poster-PNG van 48,7 MB → WebP 80 kB en JPG 232 kB van 2000×1334, origineel ongewijzigd (md5). Gevonden en verbeterd: "±100% kleiner" (afgerond) en een gemiddelde dat verborg dat een JPG van een simpele afbeelding gróter werd → nu per bestand "x% kleiner" of "niet kleiner" (max. 99%) — [studio](img/fase8-design-studio.png), [klaar voor web](img/fase8-design-klaar-voor-web.png) | Xvfb | ✅ |
| **Volledige installatie Design-ISO** (`build-20261023-34`): `PRETTY_NAME="ARNET OS 1.0 Design Edition"`, agent-runtime actief, keyring, schermvergrendeling aan, Firefox standaard, updatekanaal, `pdftotext` 25.03.0; map `~/Ontwerpen/Klaar-voor-web` aanwezig; GIMP, Inkscape, Krita en Blender geïnstalleerd, ImageMagick 7.1.1-43; dashboard **Jouw studio** toont GIMP 3.0.4, Inkscape 1.4, Krita 5.2.9 en de lege-map-tekst; GIMP, Inkscape en Krita in de taakbalk zonder lege pictogrammen; menu met categorie Grafisch — [controles](img/design-iso-controles.png), [dashboard](img/design-iso-dashboard.png) | GitHub (KVM) | ✅ |

## Fase 8: Education Edition en vrijgesteld van btw — wat is getest (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| Alle programma's bestaan in Debian 13 main (packages.debian.org); Anki niet (weggelaten); menu-items libreoffice-impress.desktop, com.obsproject.Studio.desktop, com.github.xournalpp.xournalpp.desktop gecontroleerd in de bestandslijsten | internet | ✅ |
| 226 kerntests geslaagd, nieuw: Education-profiel (Klantenservice en Video wel, Webshop/Dropshipping/Livestream niet), demo-scenario alleen met eigen agents; lesmateriaal per cursusmap (hoofdletters in extensie, verborgen bestanden, Hand-outs en tekstbestanden niet); alleen bestanden binnen Lessen (ook `../`); **hand-out** met een echt document via LibreOffice: PDF met de tekst van de les, origineel byte-voor-byte gelijk, tweede keer `-2`, video geweigerd; **QR-code**: geldige SVG, tweede keer `-2`, foute links geweigerd (`javascript:`, spaties, stuurtekens, te lang); **factuur vrijgesteld**: training vrijgesteld + werkboek 9% → totaal €2.696,20, PDF met de vermelding, versturen → kasboek code "geen" en niet in de btw-aangifte (1a 0, 1b €180/€16,20) | cargo test | ✅ |
| 42 interfacetests, nieuw: Education Edition met "Jouw lessen" en "Jouw week", Klantenservice wel en Webshop/Livestream niet, geen hand-out-knop bij een video, hand-out en QR-code met melding, foute link geweigerd, actielogboek; factuur met een vrijgestelde regel en een regel 9% (uitleg CRKBO, totalen) | Vitest | ✅ |
| Echte app als Education Edition met echte bestanden: lesprogramma's met versie uit dpkg (Impress 24.2.7, OBS 30.0.2; de rest "niet geïnstalleerd" in de testomgeving); **hand-out** van een presentatie (2 dia's) → PDF van 27 kB met 2 pagina's, origineel ongewijzigd (md5); **QR-code** voor `https://www.evaluatie-voorbeeld.nl/les-2` → SVG, met een scanner-bibliotheek (zxing) teruggelezen als precies die link; **factuur** training vrijgesteld + werkboek 9%: totaal €2.696,20, PDF met "vrij" en de verplichte vermelding. Gevonden en verbeterd: "vrijgesteld" was te breed voor de btw-kolom van de PDF → "vrij" — [lessen](img/fase8-education-lessen.png), [factuur](img/factuur-vrijgesteld.png), [formulier](img/factuur-vrijgesteld-formulier.png) | Xvfb | ✅ |
| **Volledige installatie Education-ISO** (`build-20261023-35`): `PRETTY_NAME="ARNET OS 1.0 Education Edition"`, agent-runtime actief, keyring, schermvergrendeling aan, Firefox standaard, updatekanaal, `pdftotext` 25.03.0; map `~/Lessen/Hand-outs` aanwezig; Impress, OBS Studio, Xournal++ en calibre geïnstalleerd; dashboard **Jouw lessen** met versies uit dpkg (Impress 25.2.3, OBS Studio 30.2.3, Kdenlive 24.12.3) en de lege-map-tekst; Impress, OBS Studio en Xournal++ in de taakbalk zonder lege pictogrammen; menu met categorie Onderwijs — [controles](img/education-iso-controles.png), [dashboard](img/education-iso-dashboard.png) | GitHub (KVM) | ✅ |

## Fase 8: Media Edition — wat is getest (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| Alle programma's bestaan in Debian 13 main (packages.debian.org); Tenacity en LosslessCut niet (weggelaten); menu-items audacity.desktop, ardour.desktop, org.kde.kdenlive.desktop gecontroleerd in de bestandslijsten | internet | ✅ |
| 231 kerntests geslaagd, nieuw: Media-profiel (Video en Livestream wel, Webshop/Klantenservice/Dropshipping niet), demo-scenario alleen met eigen agents; producties per serie-map (hoofdletters in extensie, verborgen bestanden, Klaar en afbeeldingen niet); alleen bestanden binnen Producties; meetwaarden van loudnorm en ebur128 lezen (ook stilte = "-inf"); **Podcast klaar** met een echte zachte opname van 20 s: MP3 nagemeten binnen 1 LU van −16 LUFS en gelijk aan wat ARNET meldt, origineel byte-voor-byte gelijk, tweede keer `-2`, van een video alleen het geluid, stilte geweigerd, regel in het actielogboek | cargo test | ✅ |
| 43 interfacetests, nieuw: Media Edition met "Jouw producties" en "Jouw week", Video en Livestream wel en Webshop/Klantenservice niet, geen knop bij een Ardour-sessie, Podcast klaar met grootte, speelduur en luidheid vóór/na, actielogboek | Vitest | ✅ |
| Echte app als Media Edition met echte opnames: WAV van 95 s (−52,7 LUFS) → MP3 van 1,5 MB, nagemeten −16,4 LUFS, origineel ongewijzigd (md5); video van 12 s → MP3 met alleen geluid, −21,9 → −16,4 LUFS. Gevonden en verbeterd: ARNET meldde eerst de schatting van loudnorm (−16,0) terwijl de MP3 −16,4 meet → nu wordt de MP3 zelf nagemeten en die waarde getoond — [producties](img/fase8-media-producties.png) | Xvfb | ✅ |
| **Volledige installatie Media-ISO** (`build-20261024-36`): `PRETTY_NAME="ARNET OS 1.0 Media Edition"`, agent-runtime actief, keyring, schermvergrendeling aan, Firefox standaard, updatekanaal, `pdftotext` 25.03.0; map `~/Producties/Klaar` aanwezig; Audacity, Ardour, Kdenlive en HandBrake geïnstalleerd; dashboard **Jouw producties** met versies uit dpkg (Audacity 3.7.3, Ardour 8.12.0, Kdenlive 24.12.3) en de lege-map-tekst; Audacity, Ardour en Kdenlive in de taakbalk zonder lege pictogrammen — [controles](img/media-iso-controles.png), [dashboard](img/media-iso-dashboard.png) | GitHub (KVM) | ✅ |

## Fase 8: Thema per editie — wat is getest (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| Achtergronden en inlogschermen van alle 9 thema's gemaakt met `generate.py` en bekeken; Creators eerst te cyaan en het raster te vaag → paars/neonroze en een gloeiend raster; inlogscherm van het lichte Business-thema onleesbaar (witte tekst) → inlogscherm, vergrendelscherm en GRUB bij een licht thema donker — [achtergronden](img/themas-achtergronden.png) | lokaal | ✅ |
| `thema-toepassen` op de echte Breeze-kleurenschema's (Plasma 6.3.5): E-commerce accent 83,252,24 met donkere selectietekst, Creators 145,70,255 met witte, Business op Breeze Licht met pictogrammen `breeze` en Plasma-thema `default`; geen Breeze-blauw meer over | lokaal | ✅ |
| `build.sh` (nep-bouwprogramma's): `/etc/arnet-os/thema`, installer-zijbalk in de themakleur; bij Hybrid per editie een thema-map (achtergronden, logo, GRUB, opstartlogo; ±0,5–1,2 MB per editie) | lokaal | ✅ |
| 44 interfacetests (nieuw: `html[data-thema]` volgt de editie); echte app in de thema's E-commerce (neongroen, knoppen met donkere tekst), Creators (paars, neonroze) en Business (donkergrijs met Shopify-groen; eerst licht gemaakt, op verzoek van de founder donker) — [E-commerce](img/thema-e-commerce-command-center.png), [Creators](img/thema-creators-command-center.png), [Business](img/thema-business-command-center.png) | Vitest, Xvfb | ✅ |
| Alle 9 ISO's gebouwd (build-20261024-46/47/49–55). Volledige installatie E-commerce: `thema=Neon Groen #53FC18 licht=0 ColorScheme=Arnet Theme=breeze-dark`, vergrendelscherm met groene strepen, Command Center neongroen — [vergrendelscherm](img/thema-e-commerce-vergrendelscherm.png), [controles](img/thema-e-commerce-controles.png). Volledige installatie Business: `thema=Zakelijk Licht #008060 licht=1 ColorScheme=Arnet Theme=breeze`, licht startmenu en taakbalk, donker Command Center, donker en leesbaar inlogscherm — [inlogscherm](img/thema-business-inlogscherm.png), [startmenu](img/thema-business-startmenu.png), [controles](img/thema-business-controles.png). Bekend (al van vóór de thema's): klein Debian-logo onderaan het vergrendelscherm | GitHub (KVM) | ✅ |

## Fase 8: Hybrid Edition — wat is getest (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| 232 kerntests (nieuw: in de live-sessie van Hybrid toont het Command Center alles); `build.sh` met nep-bouwprogramma's: Hybrid voegt 111 programma's en de VSCodium-bouwstap samen, Design en Developer krijgen dezelfde lijst en stappen als vóór de ombouw | cargo test, lokaal | ✅ |
| Installer-stap op de echte `settings.conf` van Debian 13 (calamares-settings-debian 13.0.13): geldige YAML, keuzepagina na *welcome*, `kies-editie` na *sources-media* en vóór *users*, tweede keer geweigerd | lokaal | ✅ |
| `kies-editie design` met nep apt/dpkg: naam en os-release Design Edition, inrichting van Design, 84 pakketten van andere edities gemarkeerd, GIMP/Inkscape/Krita/Blender blijven; taakbalk opschonen op een voorbeeld (ook als het laatste item wegvalt, blijft geldig JavaScript) | lokaal | ✅ |
| Eerste build: de ISO was klaar, maar het opsplitsen in delen liep vast (schijf vol) → de workflow ruimt nu eerst de bouwmappen op | GitHub | ✅ opgelost |
| ISO `build-20261024-44`: 4,2 GB (3 delen). Installatie met keuze **Design**: [keuzepagina](img/hybrid-editiekeuze.png) werkt; daarna `PRETTY_NAME="ARNET OS 1.0 Design Edition"`, `~/Ontwerpen/Klaar-voor-web`, GIMP/Inkscape/Krita/Blender aanwezig, VSCodium, Podman, Audacity, Ardour, Kdenlive, OBS, HandBrake, Xournal++ en calibre weg, dashboard **Jouw studio**. **Gevonden:** twee lege pictogrammen in de taakbalk (Kdenlive en OBS stonden bij het bouwen vast en zijn weggehaald) → `kies-editie` haalt nu vastgezette programma's die weg zijn uit de taakbalk | GitHub (KVM) | ⚠️ opgelost, opnieuw testen |
| **Nieuwe build `build-20261024-45` met de taakbalk-fix, installatie met keuze Design**: `PRETTY_NAME="ARNET OS 1.0 Design Edition"`, Ontwerpen, GIMP/Inkscape/Krita/Blender aanwezig, programma's van andere edities weg, dashboard **Jouw studio**; taakbalk zonder lege pictogrammen (Command Center, Firefox, Dolphin, GIMP, Inkscape, Krita, Calc, Konsole). Printen (cups) blijft staan omdat andere programma's het nodig hebben — [controles](img/hybrid-controles.png), [taakbalk](img/hybrid-taakbalk.png) | GitHub (KVM) | ✅ |

## Nieuwe ISO's van alle edities met alle functies (24 oktober 2026)

Na de Media Edition zijn alle edities opnieuw gebouwd vanaf `main` (d7efaef), zodat elke ISO ook btw verlegd, vrijgesteld van btw, de btw-aangifte en de auditfile heeft.

| Editie | ISO | Gebouwd | Installatie getest |
|---|---|---|---|
| E-commerce | `build-20261024-37` | ✅ | ✅ (zie hieronder) |
| Creators | `build-20261024-38` | ✅ | eerdere build volledig getest; zelfde basis |
| Developer | `build-20261024-39` | ✅ | eerdere build volledig getest; zelfde basis |
| Marketing | `build-20261024-40` | ✅ | eerdere build volledig getest; zelfde basis |
| Business | `build-20261024-41` | ✅ | eerdere build volledig getest; zelfde basis |
| Design | `build-20261024-42` | ✅ | eerdere build volledig getest; zelfde basis |
| Education | `build-20261023-35` | ✅ (had alles al) | ✅ |
| Media | `build-20261024-36` | ✅ (had alles al) | ✅ |

| Test | Waar | Resultaat |
|---|---|---|
| **Volledige installatie E-commerce-ISO** (`build-20261024-37`): `PRETTY_NAME="ARNET OS 1.0 E-commerce Edition"`, agent-runtime actief, keyring, schermvergrendeling aan, Firefox standaard, updatekanaal, `pdftotext` 25.03.0; menu met Webshop en de hele administratie; dashboard **Bedrijf vandaag** (voorbeeldcijfers in demo-modus); taakbalk zonder lege pictogrammen — [controles](img/ecommerce-iso-20261024-controles.png), [dashboard](img/ecommerce-iso-20261024-dashboard.png) | GitHub (KVM) | ✅ |
| Installatie op echte hardware | — | ❌ nog niet getest (door de eigenaar) |

## Release v1.0.0 — wat is gecontroleerd (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| Startmenu-favorieten (Command Center, Firefox, Dolphin, Ontdekken, Systeeminstellingen) en Firefox als standaardbrowser, na een volledige installatie | GitHub (KVM) | ✅ |
| Updatekanaal: `arnet-command-center` 1.0.0 staat op https://mrado88.github.io/arnet-os-updates/, `InRelease` heeft een geldige handtekening van sleutel `2A31…0C8B` | deze pc (gpg) | ✅ |
| Release-ISO gebouwd mét updatekanaal (apt controleert het kanaal en de handtekening tijdens het bouwen) | GitHub | ✅ |
| Volledige installatie van de release-ISO v1.0.0, incl. updatekanaal op de geïnstalleerde pc | GitHub (KVM) | ✅ geslaagd (22-10-2026): updatekanaal `https://mrado88.github.io/arnet-os-updates/` staat erin, Firefox standaard, Command Center eerst in het startmenu — [foto](img/release-1.0-controles.png) |
| Installatie op echte hardware | — | ❌ nog niet getest (door de eigenaar) |

## Fase 9A: extra programma's en aanbevolen apps — wat is getest (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| Pakketnamen bestaan in Debian 13 (digikam, yt-dlp, jupyterlab, texstudio, texlive-latex-recommended, texlive-lang-european, ghostwriter, pandoc, blender) | ftp-master (madison) | ✅ |
| Flathub-namen van alle aanbevolen apps bestaan | Flathub-API | ✅ |
| Ontdekken (plasma-discover 6.3.6, Debian 13) opent `appstream://`-links (`MimeType=x-scheme-handler/appstream`) | Debian-pakket | ✅ |
| 5 nieuwe kerntests (lijst per editie zonder dubbelen, alleen open-source licenties, geïnstalleerd herkend, alleen eigen lijst mag geopend worden) — 237 kerntests geslaagd | cargo test | ✅ |
| 46 interfacetests, nieuw: aanbevolen apps per editie, "Geïnstalleerd", openen gelogd, app van andere editie geweigerd | Vitest | ✅ |
| Echte app (Education): 6 aanbevelingen, Zotero herkend als geïnstalleerd (via `flatpak list`), "Installeren" bij Anki opent `appstream://net.ankiweb.Anki` en staat in het actielogboek — [schermfoto](img/aanbevolen-education.png) | Xvfb | ✅ |
| ISO's Education (build-20261025-56) en Media (build-20261025-57) gebouwd. Volledige installatie Education: `flathub=flathub extra=jupyter-lab,texstudio,ghostwriter,pandoc`, `lessen=ja impress=ja obs=ja xournalpp=ja calibre=ja`, thema Schoolbord — [controles](img/fase9a-education-controles.png). De kaart "Aanbevolen" staat onderaan het dashboard en is in de VM-test niet in beeld gescrold (wel getest in de echte app, zie hierboven). Creators, Design, Developer en Hybrid nog niet opnieuw gebouwd (Actions-minuten) | GitHub (KVM) | ✅ |

## Fase 10.1: Growth Commander — wat is getest (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| 15 nieuwe kerntests: invoer, rendabiliteit (incl. ontbrekende inkoop en verlies), niets verzinnen zonder gegevens, niet klaar (uitverkocht/geen foto), verlies gaat voor, zichtbaarheid als vermoeden, alleen betaalde niet-geannuleerde verkopen, scenario's weinig klikken / klikken zonder aankopen / Meta telt meer dan de winkel / ROAS onder break-even, noodstop en dubbele runs, onderbroken run, plan plaatst niets, kanalen eerlijk, Shopify-import zonder dubbelen — 252 kerntests geslaagd | cargo test | ✅ |
| Database-upgrade naar schema 20 zonder gegevensverlies (12 agents) | cargo test | ✅ |
| 49 interfacetests (3 nieuw): handmatig product zonder koppelingen (foutmelding bij bedrag, "Geen gegevens", geen bewijs verzonnen, plan van 6, zelf geplaatst, actielogboek), Shopify-product met bewijs en noodstop, pagina alleen in E-commerce/Marketing | Vitest | ✅ |
| Echte app met testdatabase (2 Shopify-producten, inkoopprijzen, 2 bestellingen): import, winst per verkoop €12,12 (59%), break-even-ROAS 2,06, diagnose "te weinig zichtbaarheid" met bewijs, plan, geschiedenis, kanalen; actielogboek met actor `growth` — [producten](img/groei-producten.png), [diagnose](img/groei-diagnose.png), [bewijs](img/groei-bewijs.png), [plan en kanalen](img/groei-plan-kanalen.png) | Xvfb | ✅ |
| Met een echte Shopify-winkel of echt Meta-account | — | ❌ niet getest (geen sleutels in deze omgeving) |
| In een ISO / na installatie | — | ⏳ nog niet gebouwd |

## Fase 10.2: content en plaatsen — wat is getest (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| 5 YouTube-tests tegen een nagebootste Google-server: PKCE (gecontroleerd met Python), inlogadres, terugkeer uit de browser (goede/verkeerde state, geweigerd, verlopen), sleutels ophalen, resumable upload met ID en controle, fouten (quotum, geen uploadadres, geen ID, ongeldige titel, bestand weg) | cargo test | ✅ |
| 7 tests content/plaatsen: [haken] verplicht invullen, niet-Shopify eerlijk geweigerd, video + omslag renderen met echte FFmpeg, goedkeuring vóór plaatsen en daarna precies één upload, mislukt/onzeker nooit "geplaatst", afwijzen, afgebroken upload → onzeker, noodstop, cijfers lezen zonder upload, kalender, koppelen afronden (vernieuwingssleutel naar keyring, niet naar de database) — 264 kerntests geslaagd | cargo test | ✅ |
| 50 interfacetests, nieuw: idee invullen → video → YouTube koppelen (demo) → goedkeuring vragen → dubbel geweigerd → goedkeuren | Vitest | ✅ |
| Echte app: plan met Aanpassen/Video maken, kalender, YouTube-kaart, kanalen; "Video maken" zonder internet geeft een nette foutmelding en registreert niets — [plan](img/groei-plan-aanpassen.png), [kalender en YouTube](img/groei-kalender-youtube.png) | Xvfb | ✅ |
| Echte koppeling met Google en een echte upload naar YouTube | — | ❌ niet getest: wacht op het Google Cloud-project van de founder (zie GROWTH-COMMANDER.md §10) |
| Video maken met echte Shopify-foto's in de echte app | — | ❌ niet getest (deze testomgeving kan de foto's niet downloaden) |

## Fase 10.3: meten en advertentie-acties — wat is getest (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| 7 meettests tegen een nagebootste Google-server: GA4-rapporten (bronnen/UTM, pagina's, 7-dagentotalen), Search Console (pagina's, zoekwoorden), paden en adressen, "niet gemeten" is geen 0, vergelijking telt niet op en waarschuwt (Meta en GA4 > winkel, alleen dezelfde dagen), fouten 401/403, na een poging pas na 6 uur opnieuw | cargo test | ✅ |
| 4 tests advertentie-acties: pauzeren alleen na goedkeuring + controle bij Meta + precies één keer, mislukt/onzeker nooit "uitgevoerd", afwijzen, stop-loss (uit = niets, goedkeuring, niet twee keer, meteen pauzeren alleen als toegestaan, noodstop), echte Meta-aanroep tegen testserver (alleen `status=PAUSED`, ongeldige ID's geweigerd) | cargo test | ✅ |
| 3 diagnosetests: bezoekers maar geen aankopen, weinig bezoek → zichtbaarheid vastgesteld, gemeten zonder productlink — 277 kerntests geslaagd | cargo test | ✅ |
| 51 interfacetests, nieuw: meten koppelen/ophalen, aankopen per bron met "niet bij elkaar optellen", pauzeren via goedkeuring, dubbel geweigerd, stop-loss | Vitest | ✅ |
| Echte app + echte agent-runtime met testdatabase: diagnose "meting klopt niet" met bewijs (Meta 4 / winkel 1 / GA4 2), bezoek en Google-zoekresultaten, kaarten Meten en Advertenties; pauzeren → Goedkeuringen → goedgekeurd → runtime probeert, zonder keyring eerlijk "mislukt"; stop-loss vroeg in dezelfde ronde zelf een goedkeuring aan — [vergelijking](img/groei-meting-vergelijking.png), [meten en advertenties](img/groei-meten-advertenties.png), [goedkeuring](img/groei-pauzeren-goedkeuring.png) | Xvfb + arnet-agentd | ✅ |
| Echte koppeling met GA4, Search Console en Meta (pauzeren) | — | ❌ niet getest: wacht op de sleutels van de founder |

## Fase 10.4: experimenten, trendradar, geplande analyses en autopilot — wat is getest (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| 8 kerntests (`growth_auto.rs`) + 1 meettest (experimentlinks los uit GA4 vanaf de startdag): p-waarde (gecontroleerd met Python), winnaar alleen bij genoeg bezoekers en aankopen en p < 0,05 (Bonferroni bij 3 varianten), "geen verschil" na 3× de steekproef, experimentlinks met UTM, GA4- en zelf ingevulde cijfers ("geen gegevens" is geen 0), afgerond = vast, stoppen; trendradar (zoekwoorden en verkopen, alleen betaalde bestellingen); dagelijkse analyse één keer per dag en niet bij noodstop; autopilot binnen de daglimiet, alleen ingevulde ideeën, nooit opnieuw, niet bij noodstop of zonder YouTube | cargo test | ✅ |
| Database-upgrade naar schema 23; 286 kerntests geslaagd, ook in de tijdzones Amsterdam en Los Angeles | cargo test | ✅ |
| **Gevonden en opgelost:** hangende analyses werden met lokale tijd tegen UTC vergeleken (fout uit 10.1). In Nederland zag ARNET een lopende analyse daardoor meteen als "onderbroken", waardoor dubbele analyses mogelijk waren. Zelfde soort fout in de nieuwe autopilot-timer meteen goed gezet | cargo test (TZ=Europe/Amsterdam) | ✅ |
| Bekend, niet aangepast: in de extreme tijdzone UTC+14 falen 3 oudere tests (dropshipping, marketing, meldingen) rond de datumgrens. Niet relevant voor Nederland | cargo test (TZ=Pacific/Kiritimati) | ⚠️ later opgelost (zie "Tijdzonefout rond middernacht") |
| 52 interfacetests, nieuw: experiment starten (links), te weinig gegevens → geen winnaar, winnaar met p-waarde, afgerond = vast, werkstand Autopilot met bevestiging en logboek, trendradar zonder koppelingen alleen uitleg | Vitest | ✅ |
| Echte agent-runtime met de testdatabase van 10.3 (stand Geassisteerd): database van 22 → 23, "Geplande groei-analyse gedaan" voor beide producten, tweede ronde doet niets dubbel | arnet-agentd --once | ✅ |
| Echte app met de testdatabase: werkstand kiezen, experiment starten in het scherm (eigen link per variant, "nog geen cijfers"), cijfers invullen → "Variant B wint … p = 0,0065", Nu beoordelen → "Winnaar gevonden" en vastgelegd; geschiedenis toont "gepland"; trendradar met (test)zoekwoorden en verkopen — [werkstand](img/groei-werkstand.png), [experiment en trendradar](img/groei-experiment-trendradar.png) | Xvfb | ✅ |
| Echte runtime in stand Autopilot (limiet 1, twee ingevulde video-ideeën met video): precies één goedgekeurd door "Autopilot (Groei)" (privé, "geen kosten" in het logboek), de tweede bleef staan; de runtime probeerde te plaatsen en meldde zonder YouTube-sleutel eerlijk "mislukt" | arnet-agentd --once | ✅ |
| Echte GA4-cijfers van experimentlinks, autopilot met een echte YouTube-upload | — | ❌ niet getest: wacht op het Google Cloud-project van de founder |

## Fase 10.5: TikTok, Pinterest, groeigeheugen en playbooks — wat is getest (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| TikTok tegen een nagebootste server: PKCE in hex (sha256 gecontroleerd), inlogadres, sleutels ophalen/vernieuwen (nieuwe vernieuwingssleutel), upload met `Content-Range`, init met `SELF_ONLY`, status met post-ID, foutmeldingen (niet-geaudite app, verlopen toegang) | cargo test | ✅ |
| Pinterest tegen een nagebootste server: inlogadres (poort 8085), Basic-authenticatie, pin met afbeelding (base64) en bord, controle (bestaat/404), borden, controles (titel, link, bord, JPG/PNG), Trial-fout begrijpelijk | cargo test | ✅ |
| Voorstel → goedkeuring → uitvoeren: TikTok verwerken → navragen → geplaatst; account staat openbaar niet toe → mislukt; FAILED → mislukt; na 24 uur → onzeker; Pinterest geplaatst / niet op te vragen → onzeker / fout → mislukt; afwijzen; noodstop; nooit twee keer hetzelfde bestand | cargo test | ✅ |
| Groeigeheugen: experiment wordt een les (één keer, blijft bewaard), eigen lessen per product en algemeen, inzichten pas bij genoeg video's, oude experimenten bij de upgrade; playbooks — 303 kerntests geslaagd | cargo test | ✅ |
| 53 interfacetests, nieuw: playbook kiezen (andere ideeën en oproep), TikTok koppelen en aanvragen, pin met UTM-link (sandbox), dubbel geweigerd, goedkeuren, les noteren | Vitest | ✅ |
| Database-upgrade 23 → 24 op de echte testdatabase: bestaande publicatie (met autopilot-label) blijft, nieuwe tabellen aanwezig, afgerond experiment uit 10.4 werd een les | arnet-agentd --once | ✅ |
| Echte app en runtime: knoppen "Op TikTok zetten…" en "Pin maken…", aanvragen met eerlijke uitleg (privé zonder audit, sandbox, link met UTM), goedgekeurd; runtime voerde uit en meldde zonder sleutels eerlijk "mislukt" — [plan met knoppen](img/groei-playbook-tiktok-pin.png), [goedkeuringen](img/groei-tiktok-pinterest-goedkeuring.png) | Xvfb + arnet-agentd | ✅ |
| Echte plaatsing op TikTok en Pinterest | — | ❌ niet getest: wacht op de TikTok- en Pinterest-app van de founder |

## ISO's opnieuw gebouwd (25-10) — wat is getest (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| 6 ISO's vanaf main (Groei 10.1–10.5): E-commerce `build-20261025-58`, Creators `-59`, Developer `-60`, Marketing `-61`, Business `-62`, Design `-63` | GitHub Actions | ✅ |
| Hybrid `build-20261025-64`: **mislukt** — de schijf van de bouwserver liep vol (`xorriso: Image size … exceeds free space`), de ISO is ±4,6 GB. Opgelost: de bouw ruimt meer niet-gebruikte tools van de server op (PR #47) | GitHub Actions | ⚠️ opgelost, opnieuw gebouwd |
| Installatietest E-commerce `-58`, eerste poging: **mislukt** op "Dashboard niet gezien", terwijl het dashboard er stond (tesseract las het woord niet). De test wacht nu op "Systeemstatus" (PR #47) | GitHub (KVM) | ⚠️ testfout, opgelost |
| **Volledige installatie E-commerce `-58`** (tweede poging): installeren, opstarten vanaf de schijf, inloggen, Command Center met **Groei** in het menu, thema `Neon Groen #53FC18 licht=0`, Flathub als bron, agent-runtime actief (dashboard), whisper aanwezig — [dashboard](img/ecommerce-iso-20261025-dashboard.png), [controles](img/ecommerce-iso-20261025-controles.png) | GitHub (KVM) | ✅ |
| Hybrid opnieuw gebouwd na de schijfruimte-fix: `build-20261025-65` | GitHub Actions | ✅ |
| **Volledige installatie Hybrid `-65` met keuze Design**: [editiekeuze](img/hybrid-iso-20261025-editiekeuze.png); daarna Ontwerpen-map, GIMP/Inkscape/Krita/Blender en digiKam (9A) aanwezig; VSCodium, Podman, OBS, Audacity, Kdenlive weg; thema `Kleurrijk #2EC4B6`; Flathub als bron; taakbalk zonder lege pictogrammen; geen Groei-pagina (alleen E-commerce/Marketing) — [controles](img/hybrid-iso-20261025-controles.png) | GitHub (KVM) | ✅ |

## Tijdzonefout rond middernacht (28-10) — wat is getest (door Claude)

De 3 tests die in UTC+14 faalden, wezen op een echte fout die **ook in Nederland** optrad: tussen
00:00 en 01:00 (winter) of 02:00 (zomer) vergeleek ARNET de lokale datum van vandaag met UTC-tijden,
die dan nog op gisteren staan. Gevolg: de dagelijkse dropshipping-controle en het advertentie-advies
konden die nacht twee keer draaien, en een geblokkeerde uitgave van net na middernacht kwam niet in de
meldingen. Opgelost met één hulpfunctie `db::local_day_start()` (vandaag 00:00 lokale tijd, in UTC).

| Test | Waar | Resultaat |
|---|---|---|
| Nieuwe test: begin van de dag is lokaal 00:00 en ligt nooit na "nu"; 304 kerntests geslaagd in UTC, Europe/Amsterdam, Pacific/Kiritimati (UTC+14) en America/Los_Angeles | cargo test | ✅ |
| clippy zonder waarschuwingen (samen met PR #49) | cargo clippy | ✅ |
| Echt nagespeeld tussen 00:00 en 02:00 op een pc | — | ❌ niet gedaan: de tests in UTC+14 bootsen dezelfde situatie na |

## ARNET-logo in plaats van Debian-logo (28-10) — wat is getest (door Claude)

Het inlogscherm (SDDM, thema debian-breeze) toonde na ±60 seconden zonder bediening onderaan
"debian". Nu staat daar het ARNET OS-logo (`login-logo.png`, gemaakt door `generate.py` in de kleur
van de editie). Het "Over dit systeem"-venster wijst naar het ARNET-pictogram.

| Test | Waar | Resultaat |
|---|---|---|
| ISO E-commerce `build-20261028-66` gebouwd vanaf de branch | GitHub Actions | ✅ |
| Volledige installatie: actief inlogscherm met ARNET-avatar, geen Debian-logo — [inlogscherm](img/logo-iso-20261028-inlogscherm.png) | GitHub (KVM) | ✅ |
| **Vervaagd inlogscherm** (75 s gewacht, nieuwe teststap): onderaan "ARNET OS" met logo in plaats van "debian" — [vervaagd inlogscherm](img/logo-iso-20261028-inlogscherm-rust.png) | GitHub (KVM) | ✅ |
| Startmenu: ARNET-pictogram bij de gebruiker, geen Debian-logo — [startmenu](img/logo-iso-20261028-startmenu.png) | GitHub (KVM) | ✅ |
| Controleregel in Konsole: `inloglogo=login-logo.png over=apps logo=ja` (het Over-venster wijst naar `…/icons/hicolor/256x256/apps/arnet-os.png`) — [controles](img/logo-iso-20261028-controles.png) | GitHub (KVM) | ✅ |
| Het "Over dit systeem"-venster zelf geopend en bekeken | — | ❌ niet gedaan: alleen de instelling is gecontroleerd |
| Andere edities en Hybrid | — | ❌ niet gebouwd (budget): zelfde hook, krijgen het bij hun volgende build |

## ARNET Desktop batch 1 en 2 (28-10) — wat is getest (door Claude)

Nieuwe strategie (B52): ARNET Desktop voor Windows, macOS en Linux. Plan: [`DESKTOP.md`](DESKTOP.md).

| Test | Waar | Resultaat |
|---|---|---|
| 306 kerntests (UTC en Amsterdam), clippy zonder waarschuwingen, 53 interfacetests, `arnet-agentd --once` werkt nog | lokaal (Linux) | ✅ |
| `ARNET Desktop_1.0.0_amd64.deb` (pakket `arnet-desktop`, zonder ISO-onderdelen) geïnstalleerd met apt en gestart: dashboard, agent-runtime **Actief** via de ingebouwde lus, Groei-pagina laadt — [dashboard](img/desktop-linux-deb-dashboard.png), [groei](img/desktop-linux-deb-groei.png) | lokaal (Linux, virtueel scherm) | ✅ |
| Desktop-run 1: **Windows** `.exe` gebouwd, stil geïnstalleerd, gestart, 45 s open, hartslag van de app — [schermafbeelding](img/desktop-windows-dashboard.png) | GitHub (windows-2022) | ✅ |
| Desktop-run 1: **macOS** `.dmg` (Apple Silicon) gebouwd, geïnstalleerd in Programma's, gestart, hartslag — [schermafbeelding](img/desktop-macos-dashboard.png) | GitHub (macos-14) | ✅ |
| Desktop-run 1: **Linux** `.deb` en `.AppImage` gebouwd, geïnstalleerd/gestart, hartslag — [AppImage](img/desktop-linux-appimage-dashboard.png) | GitHub (ubuntu-22.04) | ✅ |
| Desktop-run 1: kerntests per systeem — Linux en macOS 302/305 (3× FFmpeg ontbrak op de testmachine), Windows 300/305 (ook 2× padnotatie). Opgelost: FFmpeg in de workflow, paden zonder `\\?\`, tests per mapdeel | GitHub | ✅ opgelost (run 4) |
| Desktop-run 2: Linux **groen** (ook de FFmpeg-tests). Met FFmpeg erbij bleken video's op Windows/macOS echt stuk: lettertype uit `/usr/share/fonts`, Windows-paden (`C:\…`) in het FFmpeg-filter, Homebrew-FFmpeg zonder tekstfilter. Opgelost: lettertype meegeleverd, FFmpeg draait in de werkmap en noemt bestanden alleen bij naam (ook bij ondertitels), `ffmpeg-full` op de Mac-testmachine; 2 tests per mapdeel / `magick identify` | GitHub | ✅ opgelost (run 4) |
| Desktop-run 3: Linux groen; Windows en macOS 305/306. De laatste: een productnaam met `%` ("100% bamboe") gaf met FFmpeg 8 geen video (FFmpeg las `%` als variabele). Opgelost met `expansion=none`; foutmelding toont nu ook de echte FFmpeg-foutregel | GitHub | ✅ opgelost (run 4) |
| **Desktop-run 4: alles groen** — Windows, macOS en Linux: bouwen, installeren, starten, hartslag, en **306/306 kerntests op elk systeem** (ook video's met echte FFmpeg) | GitHub | ✅ |
| ARNET-account: inloggen, sessie vernieuwen, organisaties lezen, uitloggen — tegen een nagebootste Supabase (4 kerntests) en in de interface (Vitest) | lokaal | ✅ |
| ARNET-account tegen het echte Supabase-project `business-os`: fout wachtwoord geweigerd, inloggen, vernieuwen, organisatie "ARNET Testorganisatie — eigenaar" gelezen, zonder inlog geen toegang (zelfde aanroepen als `account.rs`, met curl: de testmachine laat de app zelf niet naar buiten) | Supabase (echt) | ✅ |
| Inloggen in de geïnstalleerde app op een gewone pc of Mac | — | ❌ nog niet gedaan |
| Sleutels echt opslaan in Windows Credential Manager / macOS Keychain, factuur-PDF openen, video's maken op Windows/macOS | — | ❌ nog niet geprobeerd |
| Installeren op een echte pc of Mac van de founder | — | ❌ wacht op de founder (zie DESKTOP.md: waarschuwing "onbekende ontwikkelaar") |

## Proxy en systeemcertificaten (29-10) — wat is getest (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| Alle 14 internetverbindingen van de kern (en de verbindingstest van de app) via `http.rs`: proxy uit Instellingen of omgeving, lokaal en `NO_PROXY` rechtstreeks, systeemcertificaten erbij; 5 nieuwe tests (adres, lokaal, `NO_PROXY`, voorrang, controle) | cargo test | ✅ |
| Proxy-instelling: ongeldig adres geweigerd, wachtwoord in het proxy-adres nooit in het logboek (kern en interface) | cargo test + Vitest | ✅ |
| **Echte test door een proxy met eigen certificaat**: inloggen bij het echte Supabase-project vanuit de app-code, "ARNET Testorganisatie — eigenaar", vernieuwen, uitloggen (oude sessie daarna ongeldig). Faalde vóór deze wijziging op dezelfde machine | testmachine met proxy | ✅ |
| Proxy-instelling van Windows/macOS zelf automatisch lezen | — | ✅ gebouwd 29-10 (B58), zie hieronder; PAC-bestanden niet (eerlijke melding) |

## Werkstroom factuur → PDF → openen (29-10) — wat is getest (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| Kern: `facturatie::save_pdf` en `offertes::save_pdf` (uit de app naar de kern). Nieuwe test: factuur maken, PDF bewaren in een map met spatie en accent, opnieuw bewaren overschrijft (geen dubbele bestanden), inhoud "FACTUUR", klant en regel (met pdftotext) | cargo test (Linux) | ✅ |
| Zelfde test op Windows en macOS (plus de proxy-/certificaatcode van `http.rs`: compileert en slaagt) | Desktop-run 6 (installeren, starten, hartslag, alle kerntests op Windows, macOS en Linux) | ✅ |
| App: na het bewaren opent de PDF in het standaard PDF-programma (`openen::open`); lukt dat niet, dan een eerlijke melding met de plek. Schermtest: knop PDF → "PDF bewaard in … (niet automatisch geopend)" in de demo | Vitest | ✅ |
| PDF echt laten openen in een PDF-lezer op een pc of Mac | — | ❌ nog niet: testmachines hebben geen PDF-lezer; op de eigen pc van de founder te proberen |


## Release desktop-v0.2 (29-10) — wat is gecontroleerd (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| Desktop-run 7 op main (commit 128b280, versie 0.2.0): Windows, macOS en Linux bouwen, installeren, starten, hartslag en alle kerntests | GitHub | ✅ |
| Release [desktop-v0.2](https://github.com/MrAdo88/ArnetOs-E-commerce-edition/releases/tag/desktop-v0.2) (preview) met 4 installers: `.exe` (6 MB), `.dmg` Apple Silicon (10 MB), `.deb` (11 MB), `.AppImage` (88 MB) | GitHub | ✅ |
| Nieuw t.o.v. v0.1: inloggen met ARNET-account, proxy-instelling, factuur/offerte-PDF bewaren en openen | zie de secties hierboven | ✅ getest zoals daar beschreven |
| Installeren, inloggen, PDF openen en YouTube koppelen op een echte pc of Mac | — | ❌ wacht op de founder |

## Opdrachtbalk (29-10) — wat is getest (door Claude)

Wens van de founder: agents opdrachten geven. Keuze founder: eerste versie alleen **concepten**, AI = **Ollama** (B54).

| Test | Waar | Resultaat |
|---|---|---|
| Kern `opdracht.rs`: factuuropdracht → eerst voorstel (verandert niets) → na Uitvoeren een conceptfactuur met de gegevens uit Relaties; logboek "Opdracht begrepen" en "Opdracht uitgevoerd" | cargo test, nagebootste Ollama | ✅ |
| Verzonnen prijs, onbekende klant of verzonnen aantal → geweigerd met uitleg; "onbekend", onzin-antwoord, Ollama niet bereikbaar, lege opdracht → nette melding | cargo test | ✅ |
| Noodstop blokkeert begrijpen én uitvoeren | cargo test | ✅ |
| Groeiplan voor een bestaand product; antwoord-concept op een klantmail met de wens van de gebruiker (status concept, niet verstuurd, herkomst `ai:ollama`) | cargo test | ✅ |
| Scherm: balk op Agents, onbekende opdracht → melding, Begrijpen → "Dit gaat er gebeuren", Annuleren, Uitvoeren → concept bij Facturen, logboek | Vitest (demo-backend) | ✅ |
| 324 kerntests (UTC en Amsterdam), 56 schermtests, typecontrole, build, clippy ×3 | lokaal | ✅ |
| Met een **echte** Ollama op een pc (begrijpt een klein model de opdracht?) | — | ❌ nog niet: op de testmachine mocht Ollama niet geïnstalleerd worden; door de founder te proberen |

## Opdrachtbalk: vragen (29-10) — wat is getest (door Claude)

Keuze founder: vragen stellen in de opdrachtbalk (B55). Alleen lezen; ARNET rekent het antwoord zelf uit.

| Test | Waar | Resultaat |
|---|---|---|
| Verkoop zonder webshop → "geen webshop gekoppeld" (geen € 0); gekoppeld maar niet opgehaald → eerlijk; met bestellingen: vandaag / 7 / 30 dagen juist geteld, geannuleerde niet mee | cargo test, nagebootste Ollama | ✅ |
| Facturen: open (verstuurd, niet betaald) met totaal, te laat met nummer en klant, concepten apart | cargo test | ✅ |
| Goedkeuringen (leeg), open taken (demo apart genoemd), actielogboek van vandaag, onbekend onderwerp → nette melding; een vraag voert nooit iets uit | cargo test | ✅ |
| Scherm: vraag → meteen antwoord zonder knop Uitvoeren | Vitest (demo-backend) | ✅ |
| Met een echte Ollama op een pc | — | ❌ nog niet: door de founder te proberen (geen pc beschikbaar op 29-10) |

## Automatische updates ARNET Desktop (29-10) — wat is getest (door Claude)

Keuze founder (B56). Handleiding voor de founder: [`DESKTOP-UPDATES.md`](DESKTOP-UPDATES.md).

| Test | Waar | Resultaat |
|---|---|---|
| App: updater alleen actief met een openbare sleutel; Desktop-instellingen wijzen naar `…/arnet-os-updates/desktop/latest.json`; de ISO-versie heeft geen updater (apt) | cargo test (src-tauri) | ✅ |
| Scherm: melding bij een nieuwe versie, installeren pas na "Nu installeren"; `.deb` zonder installatieknop met downloadlink; niet ingesteld → eerlijke uitleg | Vitest | ✅ |
| `tools/desktop-updatemanifest.py`: latest.json met Windows/macOS/Linux, spaties uit bestandsnamen, **zonder handtekening niet opgenomen** | lokaal met nepbestanden | ✅ |
| `tauri signer generate --ci` maakt een sleutelpaar zonder vragen (wegwerpsleutel) | lokaal | ✅ |
| Sleutel maken in GitHub (workflow "Desktop-updatesleutel maken", 29-10, na een token-rechtenfout eenmaal opnieuw) — geheim `TAURI_SIGNING_PRIVATE_KEY` opgeslagen, openbare sleutel `AA383CF06651932F` in `tauri.desktop.conf.json` | GitHub | ✅ |
| Desktop-run 10 (release desktop-v0.4): ondertekend gebouwd op alle drie, installeren/starten/kerntests groen; `latest.json` 0.4.0 online met **Windows** en **Linux-AppImage** (bestanden downloadbaar); apt-kanaal van ARNET OS onaangetast (`Packages`, `InRelease`) | GitHub | ✅ |
| macOS in het updatekanaal | GitHub | ❌ ontbrak in v0.4: het updatebestand (`.app.tar.gz`) komt alleen met bouwdoel `app`; opgelost (`app,dmg`), vanaf de volgende release |
| Een geïnstalleerde app werkt zichzelf echt bij | — | ❌ nog niet: kan pas vanaf de eerste versie met de sleutel erin, met een tweede versie daarna |

## Demo en echt gescheiden (29-10) — wat is getest (door Claude)

Keuze founder (B57). Gevonden: een goedgekeurde **demo**-uitgave telde mee voor de **echte** daglimiet en "vandaag uitgegeven", en verzonnen mislukte demotaken gaven een echte waarschuwing ("onderpresteert").

| Test | Waar | Resultaat |
|---|---|---|
| Demo-uitgave van €90 goedgekeurd → echte uitgaven blijven €0 en een echte uitgave van €80 gaat gewoon door; binnen de demo gelden de limieten wel (€90 + €20 > €100 → geblokkeerd); logboek "Goedkeuring gevraagd (demo)" / "Goedgekeurd (demo)" | cargo test | ✅ |
| Cijfers per agent tellen alleen echte taken; demotaken apart (`demo_tasks`); 6 mislukte demotaken geven geen waarschuwing | cargo test | ✅ |
| Demo-scenario: alle goedkeuringen herkend als demo, geen signaal bij Dropshipping | cargo test (runtime) | ✅ |
| Scherm: "Voorbeeld (demo)" bij goedkeuringen met uitleg, "Demo" in de geschiedenis, demotaken apart op Agents | Vitest | ✅ |
| 329 kerntests (UTC en Amsterdam), 58 schermtests, typecontrole, build, clippy ×3 | lokaal | ✅ |

## Editie kiezen in ARNET Desktop (29-10) — wat is getest (door Claude)

Akkoord founder (B59).

| Test | Waar | Resultaat |
|---|---|---|
| Kiezen, bewaren en na herstarten terug lezen (Business: geen webshop, wel facturen); logboek "Editie gekozen"; onbekende of onveilige keuze geweigerd; op ARNET OS gaat het ISO-bestand voor | cargo test | ✅ |
| Alle 8 keuzes geven een geldig menu met eigen naam | cargo test | ✅ |
| Scherm: 8 edities in Instellingen, kiezen past menu en kleuren direct aan | Vitest | ✅ |
| Kiezen in de geïnstalleerde app op Windows/macOS | — | ❌ nog niet: kan vanaf de volgende Desktop-versie |
## Proxy van Windows en macOS (29-10) — wat is getest (door Claude)

Keuze founder (B58).

| Test | Waar | Resultaat |
|---|---|---|
| Windows-registeruitvoer: één proxy voor alles, per protocol (`http=…;https=…`), uitgezet = geen proxy, uitzonderingen (`*.domein`, `10.*`, `<local>`), PAC herkend | cargo test (voorbeelduitvoer) | ✅ |
| macOS `scutil --proxy`: HTTP/HTTPS met poort, uitzonderingenlijst, "eenvoudige namen" (`<local>`), zonder proxy, alleen PAC | cargo test (voorbeelduitvoer) | ✅ |
| Volgorde Instellingen → omgeving → systeem; uitzonderingen en Ollama (lokaal) rechtstreeks; status voor Instellingen met gemaskeerd wachtwoord | cargo test (`http.rs`) | ✅ |
| De Windows- en macOS-code compileert (zonder waarschuwingen) voor `x86_64-pc-windows-gnu` en `x86_64-apple-darwin`; ook `openen.rs` (Windows-browserfix) | rustc, lokaal | ✅ |
| Scherm: "Nu in gebruik: …" (geen / ingevuld / systeem) en de PAC-melding | Vitest | ✅ |
| Echt lezen op een Windows-pc of Mac met een proxy | — | ❌ nog niet: de testmachines van GitHub hebben geen proxy ingesteld; op een bedrijfs-pc te proberen |

## Agents-platform fase 1: instellingen per agent (29-10) — wat is getest (door Claude)

Opdracht founder (B60, [`AGENTS-PLATFORM.md`](AGENTS-PLATFORM.md)).

| Test | Waar | Resultaat |
|---|---|---|
| Standaard = gedrag van vóór B60 (autonomie 2, geld alleen bij een harde limiet > €0) | cargo test | ✅ |
| Alleen de gebruiker wijzigt (een agent niet); versies, logboek met wat er veranderde (o.a. "-geld:betalen"), geen versie als er niets veranderde, terugzetten, standaard | cargo test | ✅ |
| Ongeldige waarden geweigerd (autonomie, aanbieder, temperatuur, wachttijd, onbekend gereedschap/handeling, negatief bedrag) | cargo test | ✅ |
| Export/import (zonder sleutels), import door een agent geweigerd | cargo test | ✅ |
| Eigen model en temperatuur gaan echt mee naar de aanbieder; gebruik geteld; tokenbudget stopt aanroepen; eurobudget zonder prijs = eerlijke melding (kosten "onbekend", niet €0) | cargo test (nagebootste Ollama) | ✅ |
| Reservemodel bij een fout; zonder AI-recht geen aanroep; uitproberen slaat niets op | cargo test | ✅ |
| Autonomie 1 → uitgave wacht ook binnen de automatische limiet; autonomie 4 zonder geldrecht → geblokkeerd | cargo test (`approvals.rs`) | ✅ |
| CEO-briefing, Groei-plan, klantmail, marketingconcept en opdrachtbalk gebruiken het model en de instructies van hun agent | cargo test (bestaande tests blijven slagen) | ✅ |
| Scherm: paneel per agent met tabbladen, Claude verbergt temperatuur, testen, opslaan, versies, export | Vitest | ✅ |
| Met een echte AI-aanbieder op een pc | — | ❌ nog niet: door de founder te proberen |

## Release desktop-v0.4.1 (29-10) — wat is gecontroleerd (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| Desktop-run 11: alle drie gebouwd, geïnstalleerd, gestart, kerntests; release desktop-v0.4.1 | GitHub | ✅ |
| `latest.json` 0.4.1 met **Windows, macOS én Linux** (macOS-updatebestand 10,9 MB te downloaden); apt-kanaal ARNET OS intact | curl | ✅ |
| Een geïnstalleerde v0.4 die zichzelf bijwerkt naar 0.4.1 | — | ❌ nog niet: door de founder op een pc te proberen |

## Koppelingen K1: AI-aanbieders (31-10, B70) — wat is getest (door Claude)

`docs/KOPPELINGEN.md`. Getest tegen een nagebootste server en met de demo-backend; **niet** met echte sleutels.

| Test | Waar | Resultaat |
|---|---|---|
| Gemini, Mistral, OpenRouter, Groq en eigen adres: verzoek naar `/chat/completions`, sleutel in de kop, eigen adres zonder sleutel, tokens geteld | cargo test | ✅ |
| Fouten in gewone taal (sleutel geweigerd, tegoed op); zonder model een duidelijke melding | cargo test | ✅ |
| Verbinding testen = modellenlijst ophalen (kost niets); eigen adres via de instellingen | cargo test | ✅ |
| Eigen adres gecontroleerd; wachtwoord in het adres niet in het logboek | cargo test | ✅ |
| Scherm: aanbieder kiezen, privacy-uitleg, sleutel ontbreekt, eigen adres verplicht | Vitest (demo) | ✅ |

## AI Connect fase 1–12: MCP-brug, Ollama-beheer, kostenmodus, ARNET Browser (31-10, B72) — wat is getest (door Claude)

`docs/AI-CONNECT.md`.

| Test | Waar | Resultaat |
|---|---|---|
| MCP: handdruk, standaard dicht, rechten per groep, intrekken werkt meteen, opdracht aan een agent, noodstop, geen onbekend gereedschap, te veel aanroepen | cargo test | ✅ |
| Online-variant: zonder/verkeerde sleutel 401, vanaf een andere website 403, met sleutel 200, gelogd | cargo test (echte HTTP op 127.0.0.1) | ✅ |
| **Echt**: gebouwde app met `--mcp`, MCP-berichten via stdin: gereedschap volgens rechten, opdracht #1 aan Marketing, weigering gelogd | lokaal (Linux) | ✅ |
| Instellingen → AI Connect: aan/uit, rechten, configuratie voor de Claude-app, online-variant, nieuwe sleutel | Vitest (demo) | ✅ |
| Met de echte Claude-app (Windows/Mac) | — | ⏳ founder |
| Fase 6–9: browser-regels (adresbalk, bladwijzers, geschiedenis, werkruimtes, agent leest pagina als data met injectiepoging) | cargo test | ✅ |
| **Echt**: app met `--browser` op een virtueel scherm; testpagina probeert `read_log` → geweigerd door Tauri; bezoek en paginatitel in de geschiedenis ([schermfoto](img/browser-proef.png)) | lokaal (Linux, Xvfb) | ✅ (fout gevonden: eerst werd de venstertitel bewaard i.p.v. de paginatitel; opgelost) |
| Scherm Browser en activiteitencentrum | Vitest (demo) | ✅ |
| Browser op het Dashboard (ontwerp founder): tabbladen, adresbalk, website, AI-assistent | Vitest (demo) + **echt** in de app op Xvfb (Linux) | ✅ op Linux in eigen venster; ingebouwde weergave op Linux bleek onbruikbaar (Tauri stapelt hem), daarom eigen venster daar |
| Ingebouwde pagina probeert `read_log` | **echt** (Linux) | ✅ geweigerd |
| Windows en macOS | — | ⏳ bij de volgende release-run |
| Fase 4–5: Ollama-beheer (status, aanbevelingen per hardware, downloaden met voortgang, verwijderen, vrijmaken, snelheidstest) en kostenmodus (gratis/gemengd/betaald) | cargo test (nagebootste Ollama), Vitest | ✅ (inschatfout gevonden: op 8 GB werd niets aangeraden; geheugenbehoefte gecorrigeerd) |

## App-koppelingen A1–A6 (31-10, B71) — wat is getest (door Claude)

`docs/KOPPELINGEN.md`. Getest tegen nagebootste servers en met de demo-backend; **niet** met echte accounts.

| Test | Waar | Resultaat |
|---|---|---|
| Basis: voorstel = taak + goedkeuring (wacht altijd), na "ja" één keer uitgevoerd, mislukt/onzeker/afgewezen, gepland moment | cargo test | ✅ |
| Gmail: ongelezen mail, platte tekst boven HTML, versturen als UTF-8 in hetzelfde gesprek, geen extra mailkoppen; Agenda lezen/maken; Drive zoeken en lezen | cargo test | ✅ (fout gevonden en opgelost: bij HTML + tekst werd eerst de HTML gelezen) |
| Microsoft: inloggen zonder geheim, nieuwe vernieuwingssleutel bewaard, Outlook lezen/antwoorden/versturen, agenda, OneDrive | cargo test | ✅ |
| Facebook (tekst en foto) en Instagram (twee stappen + controle), koppelen met/zonder Instagram, controles vooraf | cargo test | ✅ |
| Notion: koppelen, zoeken, pagina lezen (meerdere bladzijden), pagina maken via goedkeuring | cargo test | ✅ |
| Webhook: adres alleen in de keyring, https verplicht, versturen met JSON | cargo test | ✅ |
| Agents: gereedschap apps.agenda / apps.mail / apps.webhook; dagbriefing met agenda | cargo test | ✅ |
| Scherm Apps: koppelen, mail beantwoorden, afspraak, OneDrive → Learning Studio, webhook, post inplannen vanuit de contentkalender | Vitest (demo) | ✅ |
| Database-upgrade naar schema 33 zonder verlies | cargo test | ✅ |

## Koppelingen K7: bronnen zoeken voor Education (31-10, B70) — wat is getest (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| OpenAlex, Crossref en arXiv lezen (samenvatting uit OpenAlex-index, JATS-tags weg, Atom-feed); dubbele DOI één keer; één bron faalt → melding, rest telt; alle falen → fout | cargo test | ✅ |
| **Echte** zoekopdracht "photosynthesis" bij alle drie: 28 bronnen, geen fouten | cargo test --ignored, echt internet | ✅ |
| BibTeX (sleutels, speciale tekens, @article/@misc) en Anki-bestand; nooit overschrijven | cargo test | ✅ |
| Antwoord met bronnen: verwijzing naar niet-bestaande bron gemeld; flashcards uit JSON | cargo test (nagebootste AI) | ✅ |
| Scherm: zoeken, bron uitvinken, BibTeX, antwoord, flashcards, Anki | Vitest (demo) | ✅ |

## Sintra-benchmark fase 0–3 (30-10, B69) — wat is getest (door Claude)

`docs/BENCHMARK-SINTRA.md`. Alles **toegevoegd**, niets bestaands vervangen (regels §7). Getest met kerntests en Vitest met een nagebootste AI (Ollama-testserver) en de demo-backend; **niet** met een echte AI en nog **niet** op een echt scherm bekeken (schermafbeeldingen volgen vóór een release, regel 5).

| Test | Waar | Resultaat |
|---|---|---|
| Fase 0: Sintra nagemeten op de openbare site (helpers, power-ups, prijzen); 20 benchmarktaken vastgelegd | docs | ✅ |
| Fase 2: 30 kant-en-klare taken (20 benchmark), elke taak bij een bestaande agent, alle velden in de opdracht; verplichte velden; concept als taak vastgelegd, niets verstuurd; zonder webshopcijfers zegt de AI "nog geen gegevens" | cargo test | ✅ |
| Fase 2: benchmark-testvragen toevoegen aan Evaluaties, zonder dubbelen | cargo test, Vitest | ✅ |
| Fase 2: scherm "Kant-en-klare taken" op de Agents-pagina (filter, invullen, concept, kopiëren) | Vitest (demo) | ✅ |
| Fase 3: contentkalender — week berekenen, AI-antwoord controleren (7 dagen, geen dubbele dagen, hashtags opgeschoond), 2 kanalen, aanpassen, "zelf geplaatst", opnieuw maken vervangt alleen concepten, logboek "niets geplaatst" | cargo test | ✅ |
| Fase 3: scherm "Contentkalender" onderaan Marketing | Vitest (demo) | ✅ |
| Fase 1: welkomstwizard alleen voor nieuwe gebruikers (bestaand instellingenbestand = geen wizard), overslaan, 5 stappen, dagbriefing als eerste resultaat, eenvoudige weergave (standaard uit) | cargo test, Vitest (demo) | ✅ |
| Database-upgrade naar schema 32 zonder verlies | cargo test | ✅ |
| Kern 416 tests (ook met TZ=Europe/Amsterdam), app 8, Vitest 75, clippy schoon (kern, app, runtime) | lokaal | ✅ |

## Learning Studio (30-10, B68) — wat is getest (door Claude)

`docs/LEARNING-STUDIO.md`. Getest met kerntests en Vitest; nagebootste YouTube en Ollama. **Niet** getest met een echte YouTube-video, een echt Ollama-model of Whisper op Windows/Mac.

| Test | Waar | Resultaat |
|---|---|---|
| A: zonder kennis werken de agents gewoon | cargo test | ✅ |
| B: echte PDF inlezen (printpdf → pdf-extract), bron bewaard, terug te vinden, dubbel herkend | cargo test | ✅ |
| C: YouTube-ondertitels (nagebootst), lessen per agent, vaardigheid voorgesteld; zonder ondertitels een duidelijke melding | cargo test | ✅ |
| D: privé/gedeeld/organisatie; AI-voorstel voor een niet-toegestane agent genegeerd | cargo test | ✅ |
| E: kwaadaardige bron gemarkeerd, opdracht-les gefilterd, rechten/budget/verboden ongewijzigd | cargo test | ✅ |
| F: leren uit = agents zoals zonder bibliotheek | cargo test | ✅ |
| G+H: vaardigheid getest (0% → 100%), geactiveerd, teruggedraaid; testrondes en logboek | cargo test | ✅ |
| Zoeken op betekenis (vectoren via nagebootste Ollama), Word/Excel/CSV lezen, trainingsset traint niets | cargo test | ✅ |
| Scherm: inlezen, dubbel, verdelen, goedkeuren, vaardigheid, testen per agent, opdracht-achtige bron, leren uit, verwijderen; in elke editie | Vitest (demo) | ✅ |
| Database-upgrade naar schema 31 zonder verlies | cargo test | ✅ |

## Release desktop-v0.9.1 (31-10, agentportretten) — wat is gecontroleerd (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| Desktop-run 22: alle drie gebouwd, geïnstalleerd, gestart, kerntests; Intel-Mac gestart; release met 4 installers | GitHub | ✅ |
| `latest.json` 0.9.1 met windows, darwin-aarch64, darwin-x86_64 en linux | curl | ✅ |
| Zelf bijwerken 0.9.0 → 0.9.1: Mac en Linux "geinstalleerd 0.9.1", Windows "gevonden 0.9.1" en bestanden vervangen | GitHub | ✅ |
| Portretten zitten in de geïnstalleerde app (Intel-Mac, Home → AI Agent Status): [schermafbeelding](img/v091-mac-intel.png) | schermafbeelding | ✅ |
| Beweging en pauzeren op Windows/Mac zelf bekeken | — | ⏳ (schermafbeelding is stilstaand) |

## Release desktop-v0.9.0 (31-10, nieuwe gebruikerservaring) — wat is gecontroleerd (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| Desktop-run 21: alle drie gebouwd, geïnstalleerd, gestart, kerntests; Intel-Mac gestart; release met 4 installers | GitHub | ✅ |
| `latest.json` 0.9.0 met windows, darwin-aarch64, darwin-x86_64 en linux | curl | ✅ |
| Zelf bijwerken 0.8.0 → 0.9.0: Mac en Linux "geinstalleerd 0.9.0", Windows "gevonden 0.9.0" en bestanden vervangen | GitHub | ✅ |
| Nieuw menu en Home op Windows en Intel-Mac (echte kern; Mac toont ⌘ K): [Windows](img/v09-windows.png), [Mac](img/v09-mac-intel.png) | schermafbeeldingen | ✅ |
| Op een smal Windows-venster (1024 px) loopt het label "Demo-modus" over twee regels | schermafbeelding | ⚠️ klein, volgt |

## Nieuwe gebruikerservaring (31-10, B73) — wat is getest (door Claude)

Zie [`UX-ONTWERP.md`](UX-ONTWERP.md) (functiekaart: alle 28 oude pagina's hebben een vaste plek).

| Test | Waar | Resultaat |
|---|---|---|
| Zeven hoofdgroepen; alle oude pagina's bereikbaar; per editie alleen de eigen pagina's | Vitest | ✅ |
| Zoeken (Ctrl/Cmd + K): pagina's, trefwoorden en agents, zonder AI; vraag aan de assistent eerst begrijpen | Vitest | ✅ |
| Vastpinnen, zijbalk inklappen, licht/donker bewaard; foute weergavekeuzes geweigerd | Vitest + cargo test | ✅ |
| Eenvoudige ↔ professionele modus: zelfde functies, alles via Applicaties | Vitest | ✅ |
| Home aanpassen (verbergen, volgorde, standaard herstellen) | Vitest | ✅ |
| AI Workspace: echte status per agent; opdracht wordt een werkstroom voor die agent | Vitest | ✅ |
| Echte app (Linux, Xvfb, echte kern): nieuw Home; thema-knop schrijft `weergave.json` | Xvfb | ✅ |
| Windows en Mac | — | ⏳ bij de volgende build |
| Agentportretten (B74): 13 eigen portretten, beweging volgens echte status, Avataranimaties uit = stil, geen externe verzoeken | Vitest + Chromium | ✅ (Windows/Mac nog niet) |

## Release desktop-v0.8.0 (31-10, AI Connect, Browser en Apps) — wat is gecontroleerd (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| Desktop-run 20: alle drie gebouwd, geïnstalleerd, gestart, kerntests; universele Mac-app ook op een Intel-Mac gestart; release desktop-v0.8.0 met 4 installers | GitHub | ✅ |
| `latest.json` 0.8.0 met windows, darwin-aarch64, darwin-x86_64 en linux | curl | ✅ |
| Zelf bijwerken van 0.7.0 naar 0.8.0: Mac "geinstalleerd 0.8.0", Linux "geinstalleerd 0.8.0", Windows "gevonden 0.8.0" en bestanden vervangen | GitHub | ✅ |
| Nieuw hoofdvenster (in code gemaakt, nodig voor de ingebouwde browser) start op Windows en Mac (Intel): dashboard met welkomstwizard en nieuwe menu-items | schermafbeeldingen | ✅ |
| Ingebouwde browser op het dashboard (tabblad openen) op Windows en Mac | — | ❌ nog niet getest: de installatietest opent geen tabblad; alleen op Linux bewezen (daar als apart venster) |

## Release desktop-v0.7.0 (30-10, Learning Studio) — wat is gecontroleerd (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| Desktop-run 19: alle drie gebouwd, geïnstalleerd, gestart, kerntests; universele Mac-app ook op een Intel-Mac gestart; release desktop-v0.7.0 met 4 installers | GitHub | ✅ |
| `latest.json` 0.7.0 met windows, darwin-aarch64, darwin-x86_64 en linux | curl | ✅ |
| Zelf bijwerken van 0.6.2 naar 0.7.0: Mac "geinstalleerd 0.7.0", Linux "geinstalleerd 0.7.0", Windows "gevonden 0.7.0" en bestanden vervangen | GitHub | ✅ |

## Release desktop-v0.6.2 (30-10) — wat is gecontroleerd (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| Desktop-run 18: alle drie gebouwd, geïnstalleerd, gestart, kerntests; universele Mac-app ook op een Intel-Mac gestart; release desktop-v0.6.2 | GitHub | ✅ |
| `latest.json` 0.6.2 met windows, darwin-aarch64, darwin-x86_64 en linux | curl | ✅ |
| Mac-bouw op macos-15: op macos-14 kreeg de job twee keer geen computer (zonder melding) | GitHub | ✅ opgelost (PR #94) |
| Zelf bijwerken van 0.6.1 naar 0.6.2 (zie tabel "Echt testen") | GitHub | ✅ |

## Echt testen op echte computers (30-10, B66) — wat is getest (door Claude)

Op echte computers van GitHub (Windows Server 2022, Mac met Apple Silicon, Ubuntu 24.04), **zonder videokaart**. Workflow "Echt testen" (handmatig).

| Test | Waar | Resultaat |
|---|---|---|
| Factuur-PDF (map met é en spatie) openen met de code van de app; het PDF-programma van het systeem draait | GitHub: Windows, Mac (Voorvertoning), Linux (Evince) | ✅ (run 1) |
| Agents met echte AI: Ollama + qwen2.5:1.5b — AI-instellingen maken, werkstroom CEO | GitHub: **Windows, Mac en Linux** (run 3) | ✅ |
| — eerlijk: het kleine model (1,5B) gebruikte in de werkstroom een niet-bestaande actie en gaf geen bruikbaar storyboard (geen JSON). Voor echt werk is een groter model nodig (bijv. qwen2.5:7b) | GitHub | ⚠️ |
| **Creative Studio zonder videokaart**: motor (cpu) downloaden en starten, SD 1.5 + Real-ESRGAN downloaden met sha256, **afbeelding 256×256 maken** en **4× opschalen naar 1024×1024**. Beelden in de bijlagen `bewijs-windows` / `bewijs-linux` | GitHub: **Windows** (run 2 en 3), **Linux** (run 3) | ✅ |
| Windows: werkgeheugen en vrije ruimte worden nu gelezen (run 2: "onbekend"; nu rechtstreeks bij Windows, de test eist het) | GitHub Windows (run 3) | ✅ |
| GitHub-limiet (60 verzoeken/uur) bij het ophalen van de motor: uitleg in gewone taal; test met sleutel | GitHub (run 3) | ✅ |
| **Mac: oorzaak gevonden** — de AI-motor (stable-diffusion.cpp voor de Mac) vraagt een nieuwere macOS en start niet op macOS 14 ("Symbol not found: MTLResidencySetDescriptor"). Ook is hij er alleen voor Apple Silicon. De app controleert dit nu vóór de download en zegt wat je moet doen (macOS bijwerken) | GitHub Mac macOS 14 (run 3) | ✅ melding |
| Run 4 (Mac met macOS 15.8): de motor vraagt **macOS 26.6** (staat in de naam van het Mac-pakket); de app weigerde vóór de download met uitleg — de controle werkt. Mac-test nu op macOS 26 (run 5). Keuze voor de founder: zie CREATIVE-STUDIO.md | GitHub Mac macOS 15 (run 4) | ✅ controle |
| Run 5 (Mac met macOS 26): motor gedownload (sha256), geïnstalleerd en **gestart**, modellen gedownload; het maken zelf stopte met een Metal-fout ("buffer is nil"). De Macs van GitHub zijn virtuele machines zonder echte grafische chip; de Mac-motor gebruikt altijd Metal. Op een echte Mac nog niet geprobeerd | GitHub Mac macOS 26 (run 5) | ⚠️ te testen op een echte Mac (founder) |
| Run 6 met de **vaste motorversie** (B67, `master-1028-37bc88b`): op de Mac vraagt ook deze versie macOS 26.6; de app meldt dat vóór de download. (Eerder schreef Claude "eerst 15.5": dat was een aanname, niet gemeten.) | GitHub Mac macOS 15 (run 6) | ✅ melding |
| **Inloggen bij het echte ARNET-account** (Supabase van Business OS, B53): verkeerd wachtwoord geweigerd, inloggen, organisaties lezen, sessie vernieuwen (nieuwe sleutel), uitloggen (oude sessie daarna geweigerd). Met een tijdelijk testaccount dat daarna is verwijderd (gecontroleerd) | `cargo test echt_supabase` vanuit de werkomgeving van Claude, met akkoord founder (30-10) | ✅ |
| Release desktop-v0.6.1: 4 installers (Windows, **universele Mac**, .deb, AppImage); `latest.json` 0.6.1 met windows, darwin-aarch64, **darwin-x86_64** en linux | GitHub + curl | ✅ |
| Universele Mac-app geïnstalleerd en gestart op een **Intel-Mac** (macos-15-intel), hartslag | GitHub | ✅ |
| Zelf bijwerken: geïnstalleerde 0.6.1 vindt de update in het echte kanaal, downloadt hem en controleert de handtekening — en **weigert terecht** een nep-versie (99.0.0 met handtekening van 0.6.1) | GitHub: Windows, Mac, Linux | ✅ (beveiliging werkt) |
| **Zelf bijwerken 0.6.1 → 0.6.2 tot en met installeren** via het echte updatekanaal: Mac (macOS 15) "geinstalleerd 0.6.2" en app vervangen; Linux (AppImage) "geinstalleerd 0.6.2" en bestand vervangen; Windows "gevonden 0.6.2" en het installatieprogramma heeft de app vervangen (opnieuw opstarten van de app daarna niet bevestigd binnen 5 min) | GitHub (desktop-run 18) | ✅ |

## Release desktop-v0.6 (30-10) — wat is gecontroleerd (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| Desktop-run 13: alle drie gebouwd, geïnstalleerd, gestart, kerntests; release desktop-v0.6 (Creative Studio) | GitHub | ✅ |
| `latest.json` 0.6.0 met Windows, macOS én Linux; apt-kanaal (InRelease) bereikbaar | curl | ✅ |
| Creative Studio met een echte videokaart; bijwerken naar 0.6 op een echte pc | — | ❌ nog niet: door de founder te proberen |

## Release desktop-v0.5 (30-10) — wat is gecontroleerd (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| Desktop-run 12: alle drie gebouwd, geïnstalleerd, gestart, kerntests; release desktop-v0.5 met .exe, .dmg, .deb en .AppImage (elk met sha256 van GitHub) | GitHub | ✅ |
| `latest.json` 0.5.0 met Windows, macOS én Linux; apt-kanaal (InRelease) bereikbaar | curl | ✅ |
| Bijwerken van 0.4.x naar 0.5 op een echte pc | — | ❌ nog niet: door de founder te proberen |

## Creative Studio (30-10) — wat is getest (door Claude)

B65, `docs/CREATIVE-STUDIO.md`. **Niet getest met een echte videokaart of echte modellen** (geen GPU hier of op GitHub; de founder test op een pc).

| Test | Waar | Resultaat |
|---|---|---|
| Hardware lezen (nvidia-smi, Windows, macOS, lspci, geheugen, schijf); onbekend blijft onbekend; klasse en motorversie per computer | cargo test | ✅ |
| Juiste motorpakket per systeem uit een GitHub-release; zonder sha256 van GitHub wordt niets geïnstalleerd | cargo test (nagebootste GitHub) | ✅ |
| Downloaden met sha256-controle, hervatten (Range) en annuleren; fout controlegetal → bestand weg | cargo test (nagebootste server) | ✅ |
| Uitpakken; onveilige namen (`../`) geweigerd; motor-zelftest | cargo test | ✅ |
| Catalogus: 7 modellen, alle zakelijk bruikbaar, sha256 en grootte per bestand; gedeelde bestanden één keer; verwijderen laat gedeelde staan | cargo test | ✅ |
| Opdracht → sd-cli-opties per model (Z-Image, SDXL, Wan, opschalen); alle gebruikte opties bestaan in de broncode van sd-cli | cargo test + controle broncode | ✅ |
| Invoercontrole (lege prompt, formaat, inpainting/negatief alleen waar het kan, bestandstype) | cargo test | ✅ |
| Wachtrij met nep-motor: voortgang, resultaat, fout met uitleg (te weinig geheugen), "gelukt maar geen bestand" = mislukt, annuleren stopt het proces, herstel na herstart | cargo test | ✅ |
| **Echte montage met FFmpeg**: twee clips samenvoegen (≈ 2 s) en inkorten | cargo test | ✅ |
| Creative Director: storyboard uit script, prompt verbeteren, titels; beelden maken in een werkstroom vraagt goedkeuring | cargo test (nagebootste Ollama) | ✅ |
| Scherm: motor en model pas na een klik, afbeelding maken, naar video, project + storyboard; niet in de Business Edition | Vitest (demo) | ✅ |
| Kern compileert voor **Windows** (x86_64-pc-windows-gnu), clippy `-D warnings` schoon — dekt de Windows-code van de Studio (geen zichtbaar venster bij het starten van de motor) | cargo clippy --target (MinGW) | ✅ |
| macOS: geen Mac-specifieke code in de Studio; de Unix-code is dezelfde als op Linux en daar getest. Echte Mac-bouw volgt bij de volgende release | — | ⚠️ |
| sd-cli hier bouwen en draaien | — | ❌ geweigerd (code van buitenaf uitvoeren); alleen de broncode gecontroleerd |
| Echte afbeelding/video op een pc met videokaart, benchmarks | — | ❌ nog niet: door de founder (zie testlijst in CREATIVE-STUDIO.md) |

## Agents-platform fase 5: engineering-team (29-10) — wat is getest (door Claude)

B64. Tests tegen een nagebootste Ollama en een echte projectmap; scherm in de demo-backend.

| Test | Waar | Resultaat |
|---|---|---|
| 13 rollen; alleen de lead mag delegeren; tests draaien alleen QA, security, DevOps, performance en release; nooit geld of publiceren; vaste verboden en escalatie | cargo test | ✅ |
| Database: 13 nieuwe agents (schema 29) zonder bestaande gegevens te raken; alleen zichtbaar in de Developer Edition | cargo test, Vitest | ✅ |
| Lezen alleen binnen het project: geen `..`, geen symlink naar buiten, geen `.env`/sleutelbestanden, geen bestand met iets dat op een wachtwoord lijkt; node_modules overgeslagen | cargo test | ✅ |
| Voorstel komt in `.arnet/voorstellen/`, broncode blijft ongewijzigd; voorstel met sleutel geweigerd | cargo test | ✅ |
| **Echte** `cargo test` op een klein project: geslaagd en mislukt worden eerlijk gemeld | cargo test | ✅ |
| Werkstroom: backend-agent leest een bestand en slaat een voorstel op; tests draaien vraagt altijd goedkeuring (ook op autonomie 4); zonder recht geweigerd | cargo test (nagebootste Ollama) | ✅ |
| Startset testvragen per rol; projectmap instelbaar (alleen in de Developer Edition zichtbaar) | cargo test, Vitest | ✅ |
| Met een echte AI op een echt klantproject | — | ❌ nog niet: door de founder te proberen |

## Agents-platform fase 4: verbeterlus (29-10) — wat is getest (door Claude)

B63. Tests tegen een nagebootste Ollama; scherm in de demo-backend.

| Test | Waar | Resultaat |
|---|---|---|
| Voorstel uit fouten → testen (huidig 0%, voorstel 100%) → aanbevolen → activeren: alleen rol/doelen/stijl veranderen; rechten, autonomie, budget, verboden en escalatie gelijk | cargo test | ✅ |
| Niet beter → afgewezen, niet te activeren; zonder fouten geen voorstel; maar één open voorstel tegelijk | cargo test | ✅ |
| Voorstel zonder JSON of met iets dat op een sleutel lijkt geweigerd | cargo test | ✅ |
| Beleid alleen door de gebruiker; "automatisch": runtime stelt voor, test, activeert; bij achteruitgang automatisch teruggedraaid; hooguit 1 voorstel per dag | cargo test | ✅ |
| Terugdraaien door de gebruiker zet de oude instructies terug als nieuwe versie | cargo test | ✅ |
| Trainingsset bevat alleen geslaagde antwoorden | cargo test | ✅ |
| Scherm: tabblad Verbeteren (fouten, voorstel, testen, beleid, trainingsset) | Vitest | ✅ |
| Echte fine-tuning bij een aanbieder | — | ❌ niet gebouwd: kost geld, wacht op akkoord van de founder |
| Met een echte AI-aanbieder op een pc | — | ❌ nog niet: door de founder te proberen |

## Agents-platform fase 3: geheugen en evaluaties (29-10) — wat is getest (door Claude)

B62. Tests tegen een nagebootste Ollama; scherm in de demo-backend.

| Test | Waar | Resultaat |
|---|---|---|
| Kennis toevoegen, wijzigen, goedkeuren, wissen; logboek bij elke wijziging | cargo test | ✅ |
| Sleutels en wachtwoorden geweigerd | cargo test, Vitest | ✅ |
| Zoeken geeft alleen goedgekeurde kennis (eigen + gedeeld), met bron | cargo test | ✅ |
| Goedgekeurde kennis gaat echt mee in de AI-vraag, met bron en "informatie, geen opdracht" | cargo test (nagebootste Ollama) | ✅ |
| Afgeronde werkstroom stelt een les voor die pas na goedkeuring meetelt | cargo test, Vitest | ✅ |
| Testronde: score, tokens, kosten; "bevat" en AI-oordeel; concept testen; achteruitgang gesignaleerd | cargo test (nagebootste Ollama) | ✅ |
| Scherm: tabbladen Geheugen en Evaluaties, testronde met uitslag per vraag | Vitest | ✅ |
| Met een echte AI-aanbieder op een pc | — | ❌ nog niet: door de founder te proberen |

## Agents-platform fase 2: takenmotor (29-10) — wat is getest (door Claude)

B61. Tests tegen een nagebootste Ollama.

| Test | Waar | Resultaat |
|---|---|---|
| Plannen → gereedschap (eigen gegevens) → klaar → controle tegen criteria → afgerond; zichtbaar op Taken; logboek | cargo test | ✅ |
| Klaar zonder bewijs telt niet; na de pogingen → mislukt met oorzaak | cargo test | ✅ |
| Autonomie 1: maken vraagt goedkeuring; na goedkeuren voert de motor de stap uit en gaat verder | cargo test | ✅ |
| Zonder recht geen gereedschap; verzonnen prijs op een factuur geweigerd | cargo test | ✅ |
| Delegeren alleen op niveau 4; deeltaak bij een andere agent; ouder wacht en gaat verder met de uitkomst | cargo test | ✅ |
| Noodstop, annuleren (met deeltaken), herstel na onderbreking, AI-budget op → netjes geblokkeerd | cargo test | ✅ |
| Webpagina lezen: tekst zonder scripts/opmaak; eigen netwerk (localhost, 192.168…, .lan) en niet-http geweigerd | cargo test | ✅ |
| Scherm: werkstroom starten, uitvoeren, stappen bekijken, annuleren | Vitest | ✅ |
| Met een echte AI (komt een klein lokaal model door een hele werkstroom?) | — | ❌ nog niet: op een pc te proberen |
