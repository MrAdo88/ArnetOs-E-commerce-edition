# n8n — native integratie (eerste functionele implementatie)

## Doel en reikwijdte

ARNET Desktop kan een **eigen n8n Cloud- of self-hosted-instantie** verbinden met de n8n Public API.
Onder **Apps → Koppelingen → n8n** kan de gebruiker het basisadres en een persoonlijke API-sleutel
invullen. Beide blijven in de **workspace-gescheiden OS-keyring**, nooit in React, logs, instellingen
of het project opgeslagen na invoer. De client stuurt de sleutel alleen naar de ingestelde n8n-host.

Gebouwd in deze branch:
- n8n Public API: verbinding testen, workflows (met paginering) en laatste uitvoeringen lezen.
- Workflows activeren/deactiveren op expliciete bevestiging, met ARNET-noodstop voor activatie en auditlog.
- Veilig adresbeleid: HTTPS naar publiek DNS; lokaal HTTP uitsluitend localhost/127.0.0.1;
  DNS-antwoorden aan verbinding gepind; privénetwerken en redirects/proxy's geblokkeerd.
- Verbinding ontkoppelen wist de twee secrets uit de keyring.
- n8n krijgt een **eigen** koppeling zonder de bestaande gecombineerde Zapier/Make/webhook-koppeling te breken.
- n8n starten via **Apps → Webhooks**: productie-Webhook-node in n8n, URL opslaan in een van de 5
  slots, daarna voorstel via ARNET-goedkeuringen. Niet automatisch via Public API.

**Belangrijk:** de n8n Public API biedt geen universele veilige `run workflow`-aanroep voor
elk type trigger. De bestaande gecontroleerde productie-webhooks zijn de expliciete uitvoerroute;
andere trigger-typen moeten eerst in n8n zelf worden ingericht.

## Gebruikersstappen

1. Maak een persoonlijke sleutel via **n8n → Settings → n8n API**, met minimale scopes waar beschikbaar.
2. Open **Apps → Koppelingen → n8n**. Vul het basisadres in (bijv. `https://my-workflows.n8n.cloud`)
   en de sleutel. Klik **Opslaan en verbinding testen**.
3. Bekijk workflows en vraag de uitvoeringen op. Activeren/deactiveren vraagt bevestiging en mag niet
   langs de ARNET-noodstop.
4. Voor een concrete workflow: voeg een **Webhook Trigger** toe in n8n, publiceer/activeer die,
   kopieer de productie-URL en configureer deze onder **Apps → Webhooks**.
5. Laat ARIA of een agent een webhook-voorstel maken; keur de externe actie apart goed.
6. Kies **Ontkoppelen** om de opgeslagen n8n-gegevens te verwijderen.

## Acceptatie- en beveiligingsmatrix

| Controle | Verwacht | Status |
|---|---|---|
| Unit: toegestaan HTTPS of HTTP localhost | Geldige origin | Toegevoegd, CI nodig |
| Unit: URL met credentials, pad, query, interne IPv4, HTTP remote | Weigeren | Toegevoegd, CI nodig |
| Unit: workflow-ID als URL-injectie | Weigeren | Toegevoegd, CI nodig |
| Unit: activatie zonder expliciete bevestiging | Weigeren vóór netwerk | Toegevoegd, CI nodig |
| Bestaande DNS-rebinding/redirect-SSRF tests | Nog groen | Bestaande suite, CI nodig |
| n8n Cloud: sleutel bewaren, testen, workflows/executies lezen | Echt account | NIET GETEST (sleutel nodig) |
| Self-hosted n8n op localhost:5678 | Echte lokale instance | NIET GETEST |
| Workflows activeren/deactiveren + noodstop | End-to-end | NIET GETEST |
| Webhook in ARNET voorstellen en goedkeuren → n8n uitvoering | End-to-end | NIET GETEST |
| Windows, macOS, Linux desktop | Native acceptatie | NIET GETEST |
| n8n-versieverschillen / foutcodes / paginering | Compatibiliteit | NIET GETEST |

## Veiligheidsgrenzen / open vervolg

- De app beheert **nog geen** n8n workflow-editor, credentials binnen n8n, import/export,
  rollen, triggers op schema, queue-management of inkomende n8n webhook-notificaties.
- Geen spontane workflow-aanmaak door AI. Geen geheimen terug naar UI en geen API-aanroepen door webpagina's.
- API-rechten van de ingestelde n8n-sleutel bepalen wat n8n toestaat; minimaal rechten gebruiken.
- De bestaande ARNET approval-flow moet ook bij achtergrondtaken worden afgedwongen.
- Voor productie-release: automatische tests **groen op exact head-SHA**, echte n8n-acceptatie,
  platformtests, beveiligingsreview en afzonderlijke merge-goedkeuring.
- Het n8n-licentie-/embeddingbeleid moet vóór commerciële hosted/OEM-integratie juridisch worden nagegaan.

Official docs: https://docs.n8n.io/api/
