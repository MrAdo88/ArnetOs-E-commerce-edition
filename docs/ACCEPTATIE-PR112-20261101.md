# Acceptatiestatus en beoordeling van open tests

## Actuele stand na commit 93579ae

De oudere reviewnotities hieronder zijn historisch. De implementatie en lockbestanden zijn inmiddels gebouwd en getest. De gewone CI-run [41299844474](https://github.com/MrAdo88/ArnetOs-E-commerce-edition/actions/runs/41299844474) is volledig groen: 490 kerntests, 104 interfacetests, 9 desktoptests, Clippy, builds, drie PDF-readerketencontroles en audits volgens de hieronder beschreven uitzonderingen.

| Acceptatiepunt | Vastgesteld bewijs en grens |
|---|---|
| 1. Herstel oude back-up en crashherstel | PASS voor een geïsoleerde, geldig versleutelde schema34-fixture, tien procescrashgevallen, opslagfouten en herstel na heropenen. Geen klantback-up of fysieke stroomuitval getest. Database, instellingen en logverplichting delen één SQL-commit; het logbestand wordt herstelbaar en ontdubbeld gepubliceerd. |
| 2. Twee vensters en verouderde instellingen | PASS met twee daadwerkelijk geïnstalleerde Windows-appprocessen, afzonderlijke WebViews, echte Tauri-IPC en SQLite: oude invoer geweigerd, actuele opslag behouden, expliciet herladen en opnieuw opslaan bevestigd. Ook de parallelle JSON-schrijftest is op Windows groen. |
| 3. Native installatie, vensters en integraties | Windows NSIS, macOS DMG op hostarchitectuur, Linux deb en AppImage starten daadwerkelijk met venster, verse gepauzeerde hartslag en screenshot. Veilige echte keyringtests zijn op alle drie platformen groen. Mac-PDF is visueel bevestigd. Windows PDF-routing startte Edge, maar de screenshot toonde een welkomstscherm: zichtbare factuur dus nog geen PASS. Linux PDF-opening liep nog; de testharnascorrectie hieronder moet opnieuw worden uitgevoerd. OAuth, tokenrefresh, echte AI-inference, fysieke touchpad en Intel-Mac zijn NOT_RUN. |
| 4. Tests, uitzonderingen en logherstel beoordelen | Review/remediatie PASS: bereikbare PDF-readerkwetsbaarheid opgelost, lockketen afgedwongen, keyringtest geïsoleerd en logherstel duurzaam gemaakt. Zeven ingeperkte audituitzonderingen blijven expliciete beperkingen; glib-onbereikbaarheid is niet bewezen. |

In native run [41299844486](https://github.com/MrAdo88/ArnetOs-E-commerce-edition/actions/runs/41299844486) is de publieke onderzoekstest met OpenAlex, Crossref en arXiv ieder afzonderlijk geslaagd. Synthetische factuurgeneratie en de veilige sleutelopslagtest slagen eveneens. De vijf nog niet uitgevoerde oorspronkelijke omgevingstests zijn Supabase-account, OBS, Studio, Whisper en Ollama. De aanwezige lokale modelcache is op zichzelf geen bewijs van werkende inference. Een bestaande ARNET-testkoppeling is aangeboden, maar project/account en configuratielocatie zijn nog niet aangewezen; workflowgereedheid rapporteert uitsluitend `false`, zonder geheimen te lezen.

## Laatste correctie van het PDF-testharnas

Een viewerproces of groene test alleen bewijst geen zichtbare factuur. De Windows-proef start voortaan de browser op de tijdelijke runner zonder eerste-startscherm en gebruikt daarna ongewijzigd de echte Rust-opener. De eerste aangescherpte proef op 3d8bed8 faalde omdat Edge voor dit standaardprofiel geen bereikbare CDP-testpoort aanbood. De correctie gebruikt native venstercontrole: één zichtbaar browservenster vóór de proef, daarna in hetzelfde vastgelegde proces de exacte fixture-URL uit de adresbalk via alleen-lezen Windows UI Automation, op de voorgrond met screenshot. Ook fixturehash, executable en venstereigenaar worden gecontroleerd. Een bestandsnaam in de titel alleen is onvoldoende, omdat de PDF-metadata een andere titel kan bevatten. De test navigeert niet zelf naar het bestand en verandert geen browserbeleid of bestandskoppeling. De screenshot moet daarna handmatig de herkenbare synthetische factuur tonen voordat rendering PASS krijgt.

Uitvoer van de openertest gaat naar een regulier logbestand in plaats van een tee-pipe, zodat een GUI-kindproces de afsluiting niet kan vasthouden. De PDF-stap krijgt een eigen tijdslimiet. Dit verandert uitsluitend het acceptatieharnas; productiecode blijft gelijk aan 93579ae. De nieuwe run bepaalt de einduitslag; het losse eindrapport en de PR-beschrijving worden daarop bijgewerkt zonder extra codepush. Niet mergen of deployen zolang volledige acceptatie ontbreekt.

Run [41302484596](https://github.com/MrAdo88/ArnetOs-E-commerce-edition/actions/runs/41302484596) op 3d8bed8 is volledig SUCCESS. Native run [41302484670](https://github.com/MrAdo88/ArnetOs-E-commerce-edition/actions/runs/41302484670) heeft macOS en Linux volledig doorstaan; screenshots van app en herkenbare factuur (€203,30) zijn handmatig gecontroleerd. OpenAlex, Crossref en arXiv zijn ieder afzonderlijk groen. Windows-installatie en beide echte appvensters zijn groen; uitsluitend de oude CDP-voorbereiding van de PDF-proef faalde. De nu ingediende native venster-/adresbalkcontrole vervangt die voorbereiding; bij ontbrekend routingbewijs luidt het oordeel NOT_VERIFIED, niet automatisch een productiefout.

## Historische review bij basiscommit 4bf8fcc

Beoordeeld tegen broncode van PR #112, basiscommit `4bf8fcc`. Geen echte sleutels gelezen of geschreven. Geen externe accounts of generatie gestart. Deze review heeft zelf geen Rust-tests uitgevoerd: een lokale toolchain was bij aanvang niet beschikbaar. Nieuwe wijzigingen wachten op lockfilegeneratie en echte uitvoering door de coördinator/CI.

## Belangrijkste bevindingen

**FAIL op de oude toestand: bereikbare PDF-denial-of-service.** `leren.rs::extract_file` leest gebruikers-PDF's via `pdf-extract 0.9.0 -> lopdf 0.36.0`. De globale uitzondering voor RUSTSEC-2026-0187 beweerde ten onrechte dat ARNET geen PDF's leest. De kwetsbaarheid raakt versies vóór 0.42 en beëindigt het proces; `catch_unwind` beschermt daar niet tegen. Dit is vastgesteld uit de werkelijke reader-aanroep en Cargo-lockketen, niet alleen uit een theoretische mogelijkheid. [Officiële RustSec-melding](https://rustsec.org/advisories/RUSTSEC-2026-0187.html).

Voorgestelde en lokaal geschreven oplossing: `pdf-extract 0.12.1` gebruikt `lopdf ^0.42` met begrensde objectdiepte. De bestaande extractie-API blijft beschikbaar. Een regressietest stuurt een geldige minimale PDF met 10.380 geneste arrays door de echte reader in een afzonderlijk testproces. Dat proces moet een gewone fout opleveren en binnen 30 seconden stoppen; een abort/signaal faalt de test. Een aanvullende Python-controle controleert alle drie de lockbestanden, zodat de writer-uitzondering geen oudere readerketen meer kan verbergen. [Upstream pdf-extract-manifest](https://raw.githubusercontent.com/jrmuizel/pdf-extract/master/Cargo.toml), [lopende gepatchte parser](https://raw.githubusercontent.com/J-F-Liu/lopdf/v0.42.0/src/parser/mod.rs).

**FAIL op de oude keyringtest: onveilige testisolatie.** `keyring_round_trip` verwijderde eerst de echte `arnet-os/anthropic_api_key` en doorliep daarna status van alle productiecredentialnamen. Die test mag niet zomaar op een gebruikersaccount worden uitgevoerd. De gewijzigde test gebruikt een willekeurige, alleen in tests beschikbare, thread-lokale servicenaam en ruimt alleen zijn eigen dummycredential op. De productiebuild kent deze override niet. Nog te bouwen/uitvoeren vóór PASS.

## Negen overgeslagen tests

| Test | Benodigde omgeving en grens | Reviewstatus |
|---|---|---|
| `account::echt_supabase_inloggen_vernieuwen_uitloggen` | Toegewijd testproject, publieke projectkey, testaccount en wachtwoord uit veilige invoer. Doet echte login, refresh en logout; gebruikt geheugenopslag en tijdelijke appmap. Niet gelijk aan Google/Microsoft-OAuth of een echte desktoplogin. | BLOCKED totdat een geschikt testaccount/project beschikbaar is |
| `facturatie::echte_pdf_voor_openen` | Rust en `ARNET_TEST_PDF_DIR` naar een tijdelijke proefmap. Maakt uitsluitend een synthetische factuur-PDF. | Uitvoerbaar zonder echte accountgegevens; nog niet hier uitgevoerd |
| `onderzoek::echte_bronnen` | Rust en toegang tot OpenAlex, Crossref en arXiv. Alleen publieke zoekaanvragen. Test eist nu alleen minstens één bron, dus een PASS bewijst niet dat alle drie diensten werken; waarschuwingen apart beoordelen. | Uitvoerbaar met netwerk; nog niet hier uitgevoerd |
| `secrets::keyring_round_trip` | Native sleutelopslag. Eerst de isolatiecorrectie bouwen; oude test nooit op productiecredentials uitvoeren. | Oude test FAIL veilig uitvoerbaarheidscriterium; aangepaste test nog uit te voeren |
| `stream::obs_setup_works_with_real_obs` | Echte OBS-installatie en scherm. Start `obs`, zet `XDG_CONFIG_HOME` naar tempmap; deze isolatie is Linux-specifiek en bewijst geen Windows/macOS-profielisolatie. | BLOCKED zonder geschikte OBS-testomgeving |
| `studio::echt_motor_model_afbeelding_en_opschalen` | Motor plus modellen, circa 4,5 GB download en rekentijd; tijdelijke database/output. Niet uitgevoerd en geen generatie gestart. | BLOCKED zonder beschikbare motor/modellen en toegestaan download-/rekentraject |
| `subtitles::real_whisper_makes_subtitles` | ffmpeg, whisper.cpp executable, model, echte maar niet-gevoelige spraakfixture en drie `ARNET_WHISPER_*`-variabelen. | BLOCKED zonder motor/model/fixture |
| `werk::echt_ollama_agents_werkstroom_en_storyboard` | Lokale Ollama-server plus bestaand model (standaard qwen2.5:1.5b); tijdelijke appdata. Test zet echte lokale modelinference in gang. | BLOCKED zonder lokale server/model |
| `openen::echt_openen_met_het_standaardprogramma` | Native PDF-programma en synthetische `ARNET_TEST_OPEN`-fixture. De test alleen start het programma; de bestaande workflow moet daarnaast proces/schermafbeelding controleren. | Uitvoerbaar als native testbinary en viewer beschikbaar zijn; nog niet hier uitgevoerd |

## Zeven audituitzonderingen

| Advisory | Werkelijke keten en beoordeling |
|---|---|
| RUSTSEC-2026-0187, lopdf | Oude readerketen is aantoonbaar kwetsbaar: FAIL. Upgrade reader naar >=0.42. Alleen `printpdf 0.7.0 -> lopdf 0.31.0` mag daarna als writer-only uitzondering blijven. De nieuwe lockchecker moet in CI worden opgenomen. |
| RUSTSEC-2026-0192, ttf-parser | Ononderhouden pakket, geen gepatchte versie of specifieke kwetsbaarheid volgens RustSec. Via printpdf/owned_ttf_parser en na readerupgrade mogelijk ook lopdf. Factuurfonts zijn ingebouwde bestanden. Onderhoudsrisico blijft; dit is geen bewijs dat alle PDF-fontverwerking veilig is. [RustSec](https://rustsec.org/advisories/RUSTSEC-2026-0192.html). |
| RUSTSEC-2026-0370, zvariant | Ononderhouden zelfstandige crate. Huidig 4.2.0 via Linux Secret Service/D-Bus. Upstream verhuisde naar zbus 6 wire-module; geen gepatchte oude versie. Migratie is een afzonderlijke keyringadapterwijziging, geen simpele patchbump. [RustSec](https://rustsec.org/advisories/RUSTSEC-2026-0370.html). |
| RUSTSEC-2026-0371, zbus_names | Huidig 3.0.0 in dezelfde D-Bus-keten, ononderhouden en verhuisd naar zbus 6 names-module. Onderhoudsrisico blijft. [RustSec](https://rustsec.org/advisories/RUSTSEC-2026-0371.html). |
| RUSTSEC-2026-0372, zvariant_derive | Huidig 4.2.0; ononderhouden derive-crate en verhuisd naar zbus 6. Geen specifiek bekend lek vastgesteld door deze advisory. [RustSec](https://rustsec.org/advisories/RUSTSEC-2026-0372.html). |
| RUSTSEC-2024-0370, proc-macro-error | Huidig 1.0.4, gebruikt tijdens bouwen via GTK/Tauri-macro's. Advisory gaat over ontbrekend onderhoud, niet een concrete runtimekwetsbaarheid. Niet verwijderd of breder uitgezonderd. [RustSec](https://rustsec.org/advisories/RUSTSEC-2024-0370.html). |
| RUSTSEC-2024-0429, glib | Huidig 0.18.5 via Linux GTK/Tauri is getroffen; >=0.20 is gepatcht. Geen gebruik van VariantStrIter/str_iter gevonden in ARNET-broncode. Dit bewijst niet dat GTK/Tauri transitief nooit die functies bereikt. Uitzondering blijft daarom een expliciete beperking, niet een bewezen onbereikbaarheids-PASS. [RustSec](https://rustsec.org/advisories/RUSTSEC-2024-0429.html). |

## Uitgevoerde controles

- Broncode/lockketenreview: uitgevoerd op de exacte corebestanden van basiscommit 4bf8fcc; lockbestanden uit de bestaande validatiekopie hebben de genoemde reader/writer-versies.
- Python-syntaxcontrole van `tools/check-pdf-reader.py`: PASS.
- Nieuwe lockchecker op de oude corelock: verwachte FAIL, specifiek `pdf-extract 0.9.0 ... vulnerable lopdf 0.36.0`. Dit toont dat de checker de ongeldige uitzondering daadwerkelijk detecteert.
- Rust-regressietests, nieuwe lockbestanden en echte keyringtest: nog niet uitgevoerd door deze agent; coördinator moet definitieve uitslagen toevoegen.

De review is inhoudelijk afgerond; releaseacceptatie is niet volledig PASS zolang de daadwerkelijke omgevingstests ontbreken en de PDF-remediatie niet gebouwd en getest is.

## Aanvullende acceptatiefixes

Schema 36 voegt een duurzame SQL-verplichting voor logherstel toe. Database, instellingen en verplichting worden samen teruggezet; logpublicatie wordt na een crash precies eenmaal hervat. Dit is geen fysieke transactie over twee bestanden. Nieuwe regressies omvatten een schema34-back-upfixture, tien procescrashgevallen, opslagfouten, een herhaalde herstelpoging op dezelfde verbinding en noodstopconflicten.

De interface bewaart conflicten ook bij herhaald verversen en heeft een expliciete opnieuw-laden-actie. Twee onafhankelijke gerenderde React-apps met gedeelde demo-opslag plus trage saves zijn getest. Lokale interface: 104 tests PASS, TypeScript PASS, productiebuild PASS. Dit bewijst nog geen twee native vensters.

De drie lockbestanden zijn bijgewerkt naar pdf-extract 0.12.1 / lopdf 0.42.0. De lockketencontrole is op alle drie PASS; bouwen/Rust-regressies volgen in CI. Rust-version is verhoogd naar 1.85 vanwege de directe nieuwe parservereiste; de volledige afhankelijkheidsboom is hier niet op de minimale compiler gecertificeerd.

De nieuwe native workflow test uitsluitend PR112 op de exacte head-commit, zonder release/deploy, met tijdelijke runnerprofielen, noodstop aan, installatie/start/hartslag/screenshot en veilige sleutelopslag. OAuth is expliciet NOT_RUN zolang concrete testkoppeling en interactieve aanmelding ontbreken. Mac-test betreft de native hostarchitectuur; Intel, fysieke touchpad en stroomuitval blijven NOT_RUN. De daadwerkelijke CI-resultaten bepalen welke voorbereide tests PASS zijn.

## Eerste gecombineerde CI en platformcorrectie

Commit 4b54391: interface 104 PASS; Linux-kern 490 PASS, 0 FAIL, 8 overgeslagen. Clippy vond drie bestaande map_or-expressies die door de verhoging van rust-version naar 1.85 met is_none_or kunnen worden vereenvoudigd; die zijn zonder gedrag te veranderen aangepast. De Windows-run vond een echte race bij parallelle JSON-publicatie. write_json gebruikt nu een eigen procesoverschrijdende lock per doelbestand. De oorspronkelijke parallelle regressietest blijft ongewijzigd.

De native Windows-proef is uitgebreid met twee afzonderlijke geïnstalleerde appprocessen/WebView2-vensters. Een Playwright-CDP-test gebruikt de echte Tauri-IPC en SQLite, schrijft via de zichtbare instellingeninterface, eist afwijzing van de oude versie, controleert de bewaarde databasewaarde en test expliciet herladen en opnieuw opslaan. Alleen een wegwerp-runnerprofiel met noodstop aan wordt gebruikt. Dit is nog geen fysieke touchpadtest. Deze nieuwe proef wacht op uitvoering.

De openbare onderzoekstest controleert voortaan OpenAlex, Crossref en arXiv afzonderlijk; een werkende dienst kan een storing bij een andere niet verbergen. De Linux-native-run voert deze internettest expliciet uit.
