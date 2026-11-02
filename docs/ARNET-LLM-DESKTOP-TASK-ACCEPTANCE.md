# ARNET LLM desktop teksttaak — interne preview

De desktopapp heeft nu een afzonderlijke eenmalige knop voor een opgeslagen ARNET LLM-agentteksttaak. Een gebruiker moet iedere taak expliciet bevestigen.

De backend accepteert alleen agent-ID, tekstvraag en toestemming; geen pad, runtimechecksum, modelnaam of API-aanbieder. De Rust-kern hercontroleert het opgeslagen model, machtigingen, noodstop en GGUF-integriteit. Er wordt nooit een betaalde fallback gebruikt.

De Windows WebView2-acceptatie test de echte ongesigneerde NSIS-installatie en UI/SQLite/IPC, en weigert veilige onopgeslagen of niet-geregistreerde modellen. Deze GUI-proef importeert geen GGUF en bewijst geen end-to-end GUI-inferentie. Echte GGUF-inferentie is afzonderlijk getest in de voorgaande release-gate.

Geen publieke release, main-merge of signering; fysieke GUI-acceptatie blijft open.
