# ARNET OS 0.9.2 — gebruikersacceptatie / acceptance gate

Status: **automatische browser-UAT toegevoegd in een geïsoleerde PR; geen release of deployment**.

## Wat is wél en niet bewezen

De vorige PR-keten #133–#140 is volledig in `main` geïntegreerd; de algemene main-CI was groen op commit `e95911e02e260f8f7d74a8487a4031e4d5c547e3`. Native Rust-tests en install/start-heartbeat-smokes voor Windows, macOS en Linux waren groen op de identieke codeboom, vóór de merge.

Deze fase voegt échte gebruikerskliks toe in een headless **Chromium**-browser op Ubuntu CI. De interface gebruikt bewust de lokale **in-memory mock backend** als de app niet in Tauri draait. Er worden geen echte accounts, tokens, aankopen, e-mails of API-calls gebruikt. Externe browserrequests worden geweigerd.

| Test / gebruikersscenario | Automatisch bewijs | Nog vereist |
| --- | --- | --- |
| Dashboard, zijmenu en AI Workspace | Chromium-clicks + screenshot + JSON | Menselijke visuele en toegankelijkheidscontrole |
| Agentwerkstroom aanmaken, uitvoeren en bewijs bekijken | Chromium-clicks met demo-uitkomst | Echte Ollama/modelwerkstroom, live brondata en audittrail |
| Goedkeuring afwijzen en historie zien | Chromium-clicks op demoactie | Reële connector, ontvangst en niet-uitvoeren bevestigd |
| Noodstop activeren, taak blokkeren en hervatten | Chromium-clicks op mock runtime | Native stop, crash/herstel, race en externe effecten |
| Windows / macOS / Linux installers | Bestaande build/install/heartbeat CI | Interactie in Tauri-WebView, toetsenbord/touchpad/schermlezer |
| OAuth: Gmail, Outlook, Shopify | NIET UITGEVOERD | Testaccounts en expliciete autorisatie |
| Betalingen / publicaties / berichten | NIET UITGEVOERD | Gecontroleerde sandbox + menselijke goedkeuring |
| Paid model budget en live Ollama | NIET UITGEVOERD | Geïsoleerde provider- en limietacceptatie |

## Bewijs en go/no-go

Het GitHub Actions-artefact `arnet-092-chromium-uat` bevat per scenario een screenshot en een JSON-samenvatting met PASS/FAIL. Alle scenario's moeten slagen; een mislukte test mag niet worden gemaskeerd. Tests gebruiken de exact gecontroleerde PR-head.

**Kritisch:** een groene mock-browser-UAT en installer-smoke zijn geen volledige native desktop- of live-koppelingsacceptatie. Geen release, tag of automatische deployment. Voor productie geldt een afzonderlijke gebruikersacceptatie en waar nodig live sandbox/OAuth-validatie.

### Beveiliging van de testomgeving

- GitHub workflow: `contents: read`; checkout zonder persistente credentials; uitsluitend eigen PR-branche.
- Geen GitHub secrets, cloudprovider-keys, ondertekening, distributie of betaalde tokens.
- Chromium heeft een netwerkfilter dat alleen `localhost` / `127.0.0.1` accepteert.
- Tijdelijk Playwright `1.56.1` in CI, zonder wijziging van production package-lock.
- Bewijsretentie: zeven dagen.