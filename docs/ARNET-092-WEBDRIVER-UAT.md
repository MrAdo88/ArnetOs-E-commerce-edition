# ARNET OS 0.9.2 — native desktop gebruikersacceptatie (fase 2)

## Doel en afbakening
Deze acceptatietest start een **echt geïnstalleerde ARNET Desktop 0.9.2** op een schone **Ubuntu 22.04** GitHub-runner. Met de officiële **Tauri WebDriver** en **WebKitWebDriver** wordt de native WebKitGTK-interface bediend. De app gebruikt de werkelijke lokale **Rust/Tauri IPC en lokale gegevensopslag**, niet de mock-backend uit de Chromium-test van PR #142.

## Scenario's

| Scenario | Bewijsvereiste | Resultaat |
| --- | --- | --- |
| NATIVE-01 | Geïnstalleerde app toont Dashboard, Tauri JS-internals zijn aanwezig, actieve noodstop-banner en gezonde runtime-heartbeat | Alleen PASS na echte run |
| NATIVE-02 | Finance-agent gekozen via WebDriver-toetsenbord; unieke taak via echte Rust-IPC met ID en agent gecontroleerd; runtime `paused=true`; `Nu uitvoeren` verwerkt 0 taken; specifieke taak blijft in wachtrij zonder uitvoeringsstappen en wordt gericht geannuleerd | Alleen PASS na echte run |
| NATIVE-03 | WebKit reload: exact dezelfde taak-ID, Finance-agent, geannuleerde status en alleen een annuleringnotitie komen uit persistente Rust-opslag terug; noodstop blijft zowel in runtime als UI actief | Alleen PASS na echte run |

Voor elk PASS-scenario is een geldige PNG-screenshot verplicht; mislukte bewijsopslag geeft een rode test. Native IPC wordt uitsluitend gebruikt voor read-only controles (`work_list`, `work_steps`, `runtime_status`); alle taakmutaties blijven echte gebruikersinteracties via WebDriver.

Screenshots, begrensde runtimegegevens, een testverslag met PASS/FAIL en de Tauri WebDriver-startlogs worden 7 dagen in het GitHub Actions-artifact `arnet-092-native-webkit-uat` opgeslagen.

## Veiligheidsmaatregelen
- Alleen exacte head van de eigen PR-branch, zonder checkout-credentials.
- Een nieuwe noodstop wordt vóór het opstarten geactiveerd en pas na tests verwijderd door de tijdelijke runner.
- Geen OAuth-secrets, API-sleutels, signeringssleutels, betaalde aanbieders of gekoppelde accounts.
- Er wordt geen uitgaande businessactie, betaling, AI-inferentie, auto-update of deployment aangevraagd.
- De enige interactie met workflowgegevens betreft een geïsoleerde tijdelijke UAT-taak.
- Als native WebDriver / WebKitGTK niet werkt, moet de test **FAIL** melden in plaats van de Chromium-demo als vervanging te presenteren.

## Grenzen en volgende tests
- **Windows/macOS native user-interaction: NOT_RUN.** Eerdere desktoptests bewezen installatie, start en heartbeat, niet interactie.
- **Live Ollama / ARNET LLM-inferentie: NOT_RUN.** Dit wordt een aparte acceptatie met kleine lokale modellen en expliciete kostenmodus.
- **OAuth/Gmail/Outlook/Shopify: NOT_RUN.** Alleen verantwoord testen in expliciet geautoriseerde sandbox-accounts.
- **Menselijke toegankelijkheids- en ergonomieacceptatie: NOT_RUN.**
- Geen merge of release zonder groene acceptatie en expliciet vervolgadvies.