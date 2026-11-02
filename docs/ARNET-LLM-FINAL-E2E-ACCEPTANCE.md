# ARNET LLM — laatste end-to-end Windows-gebruikersacceptatie

Deze geïsoleerde GitHub Actions-test installeert een echte ongesigneerde Windows NSIS desktopapp en bestuurt de echte WebView2-interface en native Windows-bestandskiezer.

De geteste model- en runtimebestanden worden eerst gedownload vanaf de officieel gepinde leveranciers en vergeleken met de bekende SHA-256 waarden uit de eerdere releasevalidatie.

## Testketen
1. Weigert een lokale agenttaak zonder toestemming of opgeslagen lokale aanbieder.
2. Start via de UI de officiële llama.cpp CPU ZIP-import; de native Windows-filepicker kiest het bestand en valideert het archief.
3. Importeert het echte stories15M GGUF-model via de native picker na licentiebevestiging en hashcontrole.
4. Voert het echte lokale model uit op de CPU vanuit AI Connect.
5. Kiest voor de Marketing-agent het geverifieerde model via de UI, slaat de configuratie in SQLite op en controleert dat er geen fallback is.
6. Weigert taken zolang de noodstop actief is; de gebruiker hervat zichtbaar de agents.
7. Vereist eenmalige toestemming voor een teksttaak, toont de echte lokale uitvoer, zet toestemming daarna terug naar uit.
8. Controleert dat globale AI-instellingen onveranderd zijn en prompttekst niet in de auditlog staat; onbekend tokenverbruik wordt niet verzonnen.

Een fout leidt tot FAIL en bewaart diagnostische gegevens. De test publiceert geen release en merge niets. Alleen Windows x64 CPU met tiny testmodel wordt via de volledige UI beproefd; andere desktopplatforms, fysieke langdurige stabiliteit, GPU, grote modellen en code signing blijven buiten scope.
