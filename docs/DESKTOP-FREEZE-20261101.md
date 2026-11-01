# Windows-bediening en ingebouwde browser

Aanleiding: na installatie van proefbuild73e0029 meldt de gebruiker vastlopen, niet reagerende knoppen/touchpad en een niet werkende browser. In het bestaande profiel is demo-modus actief. De live controle kon Home en Instellingen openen, maar zag geen scrollreactie op twee muiswielproeven; achtergrondstatus bleef op Laden/Controleren staan. Dat is geen geslaagde desktopacceptatie voor dit profiel.

## Concrete correcties

- Browseropdrachten die native vensters of child-WebViews maken, waren synchroon. Op Windows kan dat de UI-thread blokkeren. De vier creatieroutes gebruiken nu een asynchrone opdracht en een blocking worker. Zie de [waarschuwing voor de gebruikte Tauri2.12.4](https://docs.rs/tauri/2.12.4/tauri/webview/struct.WebviewWindowBuilder.html).
- Zestien opslag-/statusopdrachten van het beginscherm draaien buiten de UI-thread. Tauri ondersteunt hiervoor [command(async)](https://docs.rs/tauri/2.12.4/tauri/attr.command.html).
- Een database op schema36 wordt zonder migratieschrijftransactie geopend. Een regressie houdt een andere writer open en eist dat de lezer alleen gecommitteerde gegevens ziet. Echte migraties blijven atomair en controleren de versie opnieuw onder hun write lock.
- Polling houdt één native verzoek tegelijk actief, ook wanneer de schermdeadline verloopt. Er is back-off na fouten; late antwoorden en antwoorden na unmount overschrijven geen actuele gegevens. AI/runtime tonen bij fouten of timeout een concrete onbeschikbaarheid.
- De proefinstaller heeft nu versie0.9.2. Bestaande profielen en demo-instellingen worden behouden; er worden geen gegevens of credentials gewist en echte agents worden niet automatisch aangezet.

## Vereiste validatie

Naast de gewone regressies opent de Windows-proef via de echte Dashboard-interface een lokale website in een native child-WebView, navigeert en ontkoppelt die, en opent een zelfstandig browservenster. De website moet bevoorrechte ARNET-IPC geweigerd krijgen. Daarna moeten het hoofdvenster en get_settings blijven reageren.

Een alleen op de tijdelijke GitHub-runner toegelaten inputprobe stuurt echte Windows-muisklikken en muiswielberichten naar het juiste proces/venster; de test eist navigatie en gewijzigde scrollpositie. Dit is geen fysieke touchpadtest op het gebruikersapparaat. Demo-modus is in dit testprofiel uit, de noodstop blijft aan. Geen echte aanmeldingen, modellen of bedrijfsacties nodig.

De zeven nieuwe gerichte frontendregressies, TypeScript en de productiebuild zijn geslaagd. Een volledige parallelle lokale run gaf twee vijfseconden-testtimeouts; beide gevallen slagen afzonderlijk en de volledige seriële run heeft 111/111 tests PASS bij dezelfde deadlines. De CI voert de interfacetests met één worker uit om CPU-concurrentie tussen zware DOM-tests te voorkomen. Dit verhoogt geen testdeadline en verwijdert geen test.

Rust en de echte native regressies moeten op de nieuwe commit slagen voordat een nieuwe proefinstaller als gevalideerd wordt aangeboden. De eerder op verzoek overgeslagen aanmeldtest blijft NOT_RUN. Geen merge/deploy of publieke automatische update.
