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

## Fase 2 — ARIA → voorstel → inactief concept (8 november 2026)

Nu aanwezig op deze **draft-branch** (niet gemerged):
- ARIA herkent expliciete verzoeken met **n8n + workflow/automatisering + maak/bouw/create**.
  Andere vragen en niet-n8n-opdrachten gaan gewoon naar het gesprek.
- Het opdrachtvoorstel wordt uitsluitend in de tijdelijke UI-context gezet en opent de n8n-console.
  ARIA meldt **nooit** dat er al een workflow bestaat; geen LLM mag direct schrijven.
- De gebruiker ziet naam en doel, bevestigt het aanmaken eerst in het scherm en daarna nogmaals
  met een duidelijke bevestiging. Zonder n8n-account of bij ARNET-noodstop wordt niet geschreven.
- Het Rust-gedeelte accepteert uitsluitend korte namen/doelen en bouwt zelf een vaste graph:
  **Manual Trigger**, zonder verbonden nodes, credentials, planning, webhook of externe acties.
  \`description\` en node-notities tonen de gevraagde uiteindelijke taak; implementatie van echte
  businessstappen is bewust niet geclaimd.
- Het concept wordt via \`POST /api/v1/workflows\` verstuurd met \`Idempotency-Key\`;
  bij netwerkonzekerheid hergebruikt de UI dezelfde code zodat retries niet stil dubbel creëren.
- Responsecontrole weigert een onverwacht actieve/gepubliceerde workflow (\`active\` en
  \`activeVersionId\`); registratie in het actielogboek bewaart alleen het ID.
- Bijkomende unit- en UI-regressietests voor intentherkenning, veilige graph, vereiste bevestiging,
  omvang en onveilige paden. **De echte n8n API roundtrip is nog niet getest.**

Instructie: zeg tegen ARIA bijvoorbeeld:
"Maak een n8n-workflow om nieuwe webshopbestellingen te controleren." ARIA opent het voorstel.
Koppel eerst jouw n8n-instance en bevestig zelf als je een **inactief** concept wilt opslaan.
Maak de echte uitvoerende stappen daarna handmatig in n8n voordat je ze activeert.

**Begrenzing:** dit is nog géén vrije LLM-gebaseerde workflowgenerator. Vooral het koppelen van
Shopify, Gmail, Meta en andere write-acties met automatische uitvoering vereist een afzonderlijke
toestemmings- en beveiligingslaag. AI-gegenereerde n8n-node-JSON wordt bewust niet doorgestuurd.

n8n Public API volgens de officiële documentatie: beschikbaar op n8n Cloud Starter/Pro/Enterprise
en alle self-hosted edities, maar niet tijdens de n8n Cloud free trial. De create-workflow API vraagt
\`name\`, \`nodes\`, \`connections\` en \`settings\`; de opgegeven idempotency-header is ondersteund.

## Fase 3 — veilige inspectie vóór wijzigen (8 november 2026)

Toegevoegd in dezelfde draft-PR:
- **Veiligheidscontrole** per bestaande workflow: `GET /api/v1/workflows/{id}` op de Rust-kant.
- Alleen workflow-ID, naam, versie, nodeaantallen en hooguit twaalf node-typen worden naar de
  interface gestuurd; parameters, credentials, webhookgeheimen en uitvoeringspayloads blijven weg.
- Een bestaande workflow kan vanuit ARNET pas geactiveerd of gedeactiveerd worden nadat de
  actuele inspectie is geopend. Alle nodes behalve de Manual Trigger worden voorzichtig als
  **mogelijk uitvoerend** aangeduid; dat is geen garantie van veiligheid.
- Bij activatie controleert de Rust-kant `versionId` opnieuw tegen de waarde uit de inspectie.
  Bij een verschil wordt de wijziging geweigerd; opnieuw inspecteren is verplicht.
- De native bevestigingsdialoog, noodstop en actielogboek blijven van kracht. Bij verwijderen van
  de verbinding of het verversen van de lijst vervalt de eerdere inspectie.
- Voor oudere n8n-versies zonder `versionId` is activeren/deactiveren vanuit ARNET bewust
  geblokkeerd. Een workflow kan wel gewoon in n8n zelf worden gewijzigd.
- **Beperking:** de n8n-activate-API biedt geen atomaire compare-and-swap op `versionId`.
  Tussen de hercontrole en de externe wijziging kan een kleine race ontstaan. Pas na echte
  platform- en serveracceptatie is deze workflow geschikt voor productie.

Officiële specificatie: https://docs.n8n.io/connect/n8n-api/workflow.md
(secties 'Retrieve a workflow' en 'Create a workflow').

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
