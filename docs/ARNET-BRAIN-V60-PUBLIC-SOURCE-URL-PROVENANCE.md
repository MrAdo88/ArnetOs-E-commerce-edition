# ARNET Brain V60 — strengere bronverwijzingen, zonder netwerkverzoeken

**Draft-only security hardening, stacked on PR #203 (V58/V59).**

## Risico en grens

Ook een geldig Ed25519-ondertekend kennismanifest kan een bronverwijzing
bevatten die voor gebruikers misleidend is, bijvoorbeeld een URL met een
gebruikersnaam, een lokale netwerkbestemming, een IP-adres, een vervalste
hostname, een vreemde poort of een poging de opmaak van de bronlabel te
doorbreken. Authenticiteit van de uitgever betekent niet dat een aangehaalde
website betrouwbaar, actueel, eerlijk of vrij van phishing is.

## Implementatie

- Eén gedeelde, conservatieve parserloze URL-vormcontrole
  `safe_public_source_url` voor zowel het importeren van het getekende
  manifest als de laatste controle voordat openbare kennisnotities aan
  een model worden doorgegeven.
- Accepteert alleen `https://` met een ondubbelzinnige ASCII-DNS-hostname
  met minstens twee labels en een alfabetisch top-level domein.
- Weigert expliciet URL's met userinfo (`@`), IP-literals, poorten,
  lokale of enkelvoudige hostnamen, lege/ongeldige DNS-labels,
  backslashes, controle- en witruimtetekens, Unicode-homografen en tekens
  die labels of HTML/Markdown-context kunnen vervalsen.
- Deze beveiliging voert **geen HTTP-, DNS-, browser-, AI-provider- of
  Supabase-aanroepen** uit. Een toegestane URL is nog steeds onbetrouwbare
  brondata; dit is geen phishingdetector, domeinreputatiecontrole of
  webinhoudvalidatie.
- Afwijzen gebeurt vóór het bijwerken van lokale openbare kennistabellen.
  In bestaande databases wordt een onveilige verwijzing niet als
  kenniscontext gepresenteerd.
- De vijf meegeleverde basisfeiten blijven beschikbaar en hun opslag
  in immutable appbytes blijft ongewijzigd.

## Regressies

- Geldige HTTPS-bronnen met paden, queryparameters en fragmenten;
  ongeldige protocollen, IP/localhost, vervalste userinfo, foutieve
  hostlabels, Unicode en controle-/opmaaktekens.
- Een correct gesigneerd manifest met bijbehorende checksum en een
  vervalste URL moet **atomair vóór een databasewrite falen**.
- Een lokaal geldige checksum bij een foutieve bron is niet voldoende
  om deze als betrouwbare bron te presenteren.
- Reguliere CI + gerichte platformtests op Windows, macOS en Ubuntu
  voor exact dezelfde commit.

## Openstaande releasepoorten

Strikte bronnamen en een handtekening bewijzen geen waarheid of
daadwerkelijke websiteveiligheid. De uitgeverssleutels blijven
productiematig **leeg**; publiek synchroniseren is niet aangezet.
Internationaal gebruik van IDN-URL's, DNS-naambeleid, echte modeltests
tegen promptinjectie, packaged desktop-E2E en onafhankelijke
beveiligingsreview vergen een aparte ontwerp- en acceptatiefase.
Er is geen bypass van gebruikersrechten of providerkostencontroles.

**Geen merges, Ready, deployments, productiecredentials, live database-
mutaties of wijzigingen aan andere repositories.**
