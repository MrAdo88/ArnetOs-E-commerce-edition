# ARNET Growth Commander

De Growth Commander maakt producten zichtbaar en helpt verkopen, zonder te beloven dat iets viraal
gaat. Fase **10.1 (MVP)** staat in de **adviseursstand**: hij onderzoekt, rekent, stelt een diagnose
en maakt een plan. Hij plaatst niets, wijzigt niets en geeft geen geld uit.

![Producten en winst per verkoop](img/groei-producten.png)

## 1. Architectuuranalyse (zoals het project echt is)

De opdracht noemde de repository `business-os` (Next.js, Supabase, Render). Die gebruiken we op
verzoek van de founder **niet**. ARNET OS is dit project, en dat werkt zo:

| Laag | Techniek | Waar |
|---|---|---|
| Kern en agents | Rust-crate `arnet-core` | `crates/arnet-core/src` |
| Database | SQLite per gebruiker (`~/.local/share/arnet-os/arnet.db`), migraties met `PRAGMA user_version` | `db.rs` |
| Desktop-app | Tauri 2 + React/TypeScript | `apps/command-center` |
| Achtergrond-agents | `arnet-agentd` (systemd-gebruikersdienst), één "tick" per minuut, noodstop vóór elke actie | `runtime/`, `runtime.rs` |
| Geheimen | Systeem-keyring (Secret Service) | `secrets.rs` |
| Veiligheid | Goedkeuringen, limieten per agent en per platform, actielogboek, noodstop | `approvals.rs`, `store.rs` |
| AI | Ollama (lokaal), OpenAI of Claude | `ai.rs` |
| Besturingssysteem | Debian 13 live-build ISO per editie | `iso/` |

Gevolgen voor het ontwerp:
- **Eén gebruiker, één bedrijf per pc.** "Tenancy-isolatie" betekent hier: elke Linux-gebruiker heeft
  een eigen database en keyring. Er is geen gedeelde server.
- **Geen Next.js of Render nodig.** De Growth Commander is een Rust-module met een Tauri-pagina.

## 2. Wat er al was (capaciteiten vóór 10.1)

| Onderdeel | Status | Module |
|---|---|---|
| Shopify-producten, voorraad, bestellingen (30 dagen), SEO-velden, foto's | ✅ alleen lezen | `shopify.rs` |
| Meta Ads: account, campagnes, weergaven, klikken, uitgaven, aankopen (7 dagen) | ✅ alleen lezen | `marketing.rs` |
| Advies pauzeren/verhogen op ROAS | ✅ advies | `marketing.rs` |
| SEO-controle productpagina's | ✅ | `marketing.rs` |
| Social- en e-mailconcepten (AI of sjabloon, verzint niets) | ✅ | `marketing.rs` |
| UTM-links | ✅ | `utm.rs` |
| Productvideo 9:16, stiltes knippen, shorts, ondertitels (lokaal) | ✅ | `video.rs`, `subtitles.rs` |
| Inkoopprijzen, leveranciers, verzendkosten, marge | ✅ | `finance.rs`, `dropshipping.rs` |
| Goedkeuringen, limieten, noodstop, actielogboek | ✅ | `approvals.rs`, `store.rs` |

## 3. Gap-analyse (prompt ↔ werkelijkheid)

| Gevraagd | Na 10.1 | Wat ontbreekt |
|---|---|---|
| Product-onboarding | ✅ uit Shopify of met de hand (ook dienst of app) | Webpagina automatisch uitlezen |
| Rendabiliteit (marge, break-even CAC/ROAS) | ✅ met aannames en "ontbreekt" | Retouren, CLV |
| Diagnose met bewijs (scenario A/B/C) | ✅ regels op echte data; vastgesteld/vermoeden/geen gegevens | Per-product advertentiekoppeling (nu account-breed) |
| Plan zonder budget (€0) | ✅ 6 ideeën in 2 weken, gebruiker plaatst zelf | Video automatisch maken uit plan (10.2) |
| Kanaaloverzicht (capability registry) | ✅ eerlijk gelabeld | Nieuwe koppelingen |
| Uitvoeringsgeschiedenis | ✅ runs met status, onderbroken runs herkend, geplande runs (10.4) | — |
| Analytics (GA4, Search Console) | ❌ | OAuth-koppelingen (10.3) |
| Automatisch plaatsen (TikTok, YouTube, Instagram, Pinterest) | ✅ YouTube (10.2), TikTok en Pinterest (10.5), altijd na goedkeuring | Instagram (Meta-app met review); openbaar plaatsen vraagt per platform een audit/Standard-toegang |
| Campagnes maken/wijzigen | ❌ | Schrijfrechten + goedkeuringen + stop-loss (10.3) |
| Trend Radar | ✅ eigen gegevens (10.4) | Externe trends: geen gratis officiële API — bewust weggelaten |
| Experimenten (A/B) | ✅ (10.4) | Klikratio als maatstaf (nu: aankopen per bezoeker) |
| Modi Adviseur / Geassisteerd / Autopilot | ✅ (10.4) | Autopilot voor meer kanalen (10.5) |
| Partnerships / outreach | ❌ | Alleen concepten, geen massaberichten (later) |
| Groeigeheugen en playbooks | ✅ (10.5) | Meer playbooks per editie |
| Google Ads | ❌ | Uitgesteld: vraagt een managersaccount en een goedgekeurde developer token (eerst alleen testaccounts) |

## 4. Stappenplan

| Fase | Inhoud | Klaar als |
|---|---|---|
| **10.1** ✅ | Onboarding, rendabiliteit, diagnose met bewijs, €0-plan, kanalen, geschiedenis, adviseursstand | Werkt in de echte app op echte (test)gegevens |
| **10.2** ✅ (code) | Idee aanpassen, video + omslag per idee, YouTube koppelen (OAuth/PKCE), plaatsen na goedkeuring met controle via het video-ID, kalender, cijfers lezen — zie §10 | Echte plaatsing nog niet getest: wacht op het Google Cloud-project van de founder |
| **10.3** ✅ (code) | Meten met GA4 en Search Console (alleen lezen), aankopen per bron naast elkaar met waarschuwingen, bezoek per product in de diagnose, Meta-campagne pauzeren na goedkeuring, stop-loss — zie §11 | Echte koppeling wacht op Google- en Meta-sleutels van de founder |
| **10.4** ✅ (code) | Experimenten (hypothese, varianten, minimale steekproef, statistische toets), trendradar uit eigen gegevens, dagelijkse analyses in de agent-runtime, standen Adviseur / Geassisteerd / Autopilot — zie §12 | Winnaar alleen bij voldoende data; autopilot echt getest zodra YouTube gekoppeld is |
| **10.5** ✅ (code) | TikTok en Pinterest plaatsen na goedkeuring, groeigeheugen, playbooks per doel — zie §13. Google Ads uitgesteld (zie hieronder) | Echte plaatsing wacht op de TikTok- en Pinterest-app van de founder |

## 5. Datamodel (schema 20)

| Entiteit uit de prompt | Tabel | Opmerking |
|---|---|---|
| Product (+ Business-doel, budget) | `growth_products` | Shopify-koppeling via `shopify_id` (uniek) |
| AgentExecution / DecisionLog | `growth_runs` + actielogboek | Hooguit één lopende run per product (unieke index) |
| Recommendation / GrowthHypothesis | `growth_findings` | Met zekerheid en bewijs (JSON) |
| Publication (gepland) | `growth_plan_items` | Status `concept`, `geplaatst` (door de gebruiker) of `overgeslagen` |
| ChannelConnection | berekend (`growth::channels`) | Uit instellingen en laatste ophaalmoment |
| Campaign, AdGroup, SpendRecord, PerformanceSnapshot | bestaande `ad_campaigns`, `ad_insights` | Alleen lezen |
| Conversion | bestaande `shopify_orders` / `shopify_order_lines` | Alleen betaalde, niet-geannuleerde bestellingen |
| ApprovalRequest | bestaande `approvals` | Nog niet nodig in 10.1 (geen acties) |
| Experiment, TrendSignal, CreativeAsset, MarketingEvent | — | Volgen in 10.2–10.4 |

## 6. Hoe de diagnose werkt

Volgorde: eerst wat het grootste probleem is, en een oorzaak gaat vóór het gevolg.
1. **Aanbod niet klaar**: niet actief, uitverkocht of geen foto.
2. **Verlies per verkoop**: marge ≤ 0.
3. **Meting klopt niet**: Meta telt meer aankopen dan de winkel heeft, of meet geen aankopen terwijl de winkel verkoopt.
4. **Klikken zonder aankopen**: ≥ 100 klikken en 0 aankopen.
5. **Weinig klikken**: ≥ 1.000 weergaven en een klikratio onder 1% (vuistregel).
6. **Advertenties onrendabel**: ROAS onder de break-even-ROAS, vanaf €20 uitgaven.
7. **Te weinig zichtbaarheid**: klaar, geen verkopen en geen advertentieprobleem. Dit is een **vermoeden**.
8. **Eerst gegevens**: te weinig om te beoordelen.
9. **Groeit**: er wordt verkocht.

Meta-cijfers gelden voor het **hele advertentieaccount**, en dat staat bij elke bevinding.
Bezoekers en conversieratio zijn **niet gemeten** (geen GA4-koppeling); dat staat er altijd eerlijk bij.

![Bevindingen met bewijs](img/groei-bewijs.png)

## 7. Acceptatietests (prompt §24)

| # | Test | Status 10.1 | Hoe |
|---|---|---|---|
| 1 | Productinformatie correct geïmporteerd | ✅ | `shopify_import_zonder_dubbelen`, echte app |
| 2 | Aanbevelingen noemen hun data | ✅ | Bewijs per bevinding (`uitverkocht_en_zonder_foto_is_niet_klaar`) |
| 3 | Ontbrekende analytics nooit verzonnen | ✅ | `zonder_gegevens_wordt_niets_verzonnen` + interfacetest |
| 4 | Conversies gededupliceerd | 🔄 deels | Dubbeltelling Meta ↔ winkel wordt gesignaleerd (`meta_telt_meer_dan_de_winkel`); echte deduplicatie volgt in 10.3 |
| 5 | Plaatsen faalt veilig zonder toestemming | n.v.t. | Er bestaat nog geen plaatsingscode; status "geplaatst" kan alleen de gebruiker zetten |
| 6 | Mislukte upload niet als succes | n.v.t. | Volgt in 10.2 |
| 7 | Nooit boven goedgekeurde limieten | ✅ | Agent `growth` heeft limiet €0; de module heeft geen enkele betaal- of schrijfactie |
| 8 | Stop-loss | ⏳ | 10.3 |
| 9 | Herhaalde taken geven geen dubbele acties | ✅ | Eén lopende run per product (`noodstop_en_dubbele_analyse`) |
| 10 | Tenants gescheiden | ✅ door ontwerp | Database en keyring per Linux-gebruiker |
| 11 | Experimenten bewaard | ✅ (10.4) | Experimenten, varianten en conclusie in de database (`experiment_met_links_ga4_en_handmatige_cijfers`) |
| 12 | Elke wijziging uitlegbaar | ✅ | Runs + bevindingen + actielogboek |
| 13 | Toestemming intrekken | ✅ bestaand | Sleutels verwijderen bij Instellingen; noodstop |
| 14 | €0-stand activeert geen betaalde diensten | ✅ | Plan maakt alleen concepten (`plan_zonder_budget_plaatst_niets`) |
| 15 | Consistente perioden | ✅ | Periode en ophaalmoment bij elk bewijs |
| 16 | Losgekoppelde koppeling: duidelijke melding | ✅ | `kanalen_eerlijk_gelabeld` |
| 17 | API-fouten zonder eindeloze herhaling | ✅ bestaand | Shopify- en Meta-ophalen loggen de fout en wachten tot de volgende ronde |
| 18 | Werkt in ARNET OS | ✅ | Echte Tauri-app getest (Xvfb), schermfoto's hierboven |
| 19 | Onderbroken workflows hervatten | ✅ | Hangende run → "onderbroken", daarna opnieuw (`noodstop_en_dubbele_analyse`) |
| 20 | Volledige gebruikersflow | 🔄 | Stap 1–5 (begrijpen → plan) werken; 6–10 (plaatsen, meten, optimaliseren, opschalen, leren) volgen |

Alle tests in `growth.rs` draaien op een database in het geheugen met **nagebootste** gegevens. De
schermfoto's komen van de echte app met een testdatabase. Er is **geen** echte winkel en **geen**
echt advertentieaccount gebruikt.

## 8. Wat nodig is van de founder (latere fases)

- **10.2:** een Google Cloud-project met de YouTube Data API (gratis quotum), en per platform een
  ontwikkelaarsaccount (TikTok, Meta-app voor Instagram-plaatsing). Goedkeuring van TikTok en Meta
  kan weken duren.
- **10.3:** toegang tot GA4 en Search Console (OAuth), en een Meta-sleutel mét `ads_management`
  als ARNET campagnes mag pauzeren. Dat gebeurt altijd met goedkeuring.

## 9. Zelf testen

1. Command Center → **Groei** (E-commerce- of Marketing-editie).
2. **Uit Shopify toevoegen**, of **Product toevoegen** (ook een dienst of cursus kan).
3. Vul de inkoopprijs in, dan zie je de **winst per verkoop**.
4. Klik **Waarom verkoopt dit (niet)?** en lees de diagnose en het bewijs.
5. Klik **Groeien zonder budget**: je krijgt 6 ideeën. Vul de [haken] in, plaats zelf, en klik daarna op
   **Zelf geplaatst**.

## 10. Fase 10.2: content en plaatsen

![Plan met Aanpassen en Video maken](img/groei-plan-aanpassen.png)

**Wat het doet**
1. **Idee aanpassen:** de [invulplekken] uit het plan vul je zelf in. Een video of een YouTube-titel
   met [haken] erin wordt geweigerd: ARNET verzint geen eigenschappen.
2. **Video maken:** staande video (1080×1920) van de productfoto's uit Shopify. De opening staat in
   het eerste beeld, verder de prijs en het slotbeeld "Link in de beschrijving". Daarbij komt een
   omslagafbeelding (JPG) voor Pinterest of Instagram. Alles gebeurt op de eigen pc, in
   `~/Video's/ARNET/Groei`. De opening mag hooguit 60 tekens zijn, zodat hij in beeld past.
3. **YouTube koppelen:** met je eigen gratis Google Cloud-project. De browser opent bij Google
   (OAuth 2.0 voor desktop-apps met PKCE en `state`) en ARNET ziet je wachtwoord nooit.
   - Rechten: `youtube.upload` en `youtube.readonly`. Geen rechten om te verwijderen of het kanaal te
     wijzigen.
   - Het client-secret en de vernieuwingssleutel staan in de keyring.
   - **Ontkoppelen** trekt de toegang in bij Google en wist alles lokaal.
4. **Op YouTube zetten:** ARNET vraagt eerst **goedkeuring**; die staat op de pagina Goedkeuringen.
   - Pas na "ja" plaatst de agent-runtime de video, met het resumable-uploadprotocol.
   - **Geplaatst** betekent: YouTube gaf een video-ID én die video is daarna op te vragen.
   - Anders is de status **mislukt** (met de reden) of **onzeker** (ID gekregen maar niet terug te
     vinden, of een upload die halverwege afbrak). Bij onzeker probeert ARNET nooit vanzelf opnieuw,
     zodat er geen dubbele video komt.
   - Dezelfde video gaat hooguit één keer naar YouTube (unieke index in de database).
5. **Cijfers ophalen:** weergaven, likes en reacties van geplaatste video's, alleen lezen.
6. **Kalender:** ideeën en publicaties van alle producten vanaf vorige week.

![Kalender en YouTube koppelen](img/groei-kalender-youtube.png)

**Eerlijke beperkingen**
- **Privé:** Google zet video's van een nog niet gecontroleerd (geaudit) API-project altijd op
  privé, ook als je openbaar kiest. Openbaar zetten doe je zelf in YouTube Studio, of je vraagt een
  audit aan bij Google ([videos.insert](https://developers.google.com/youtube/v3/docs/videos/insert)).
  ARNET zegt dit bij de goedkeuring en na het plaatsen.
- **Quotum:** volgens de officiële tabel kost een upload 100 eenheden en heb je standaard 10.000 per
  dag. Sommige handleidingen noemen nog 1.600 eenheden. Kijk in de Cloud Console wat er voor jouw
  project geldt.
- **Testgebruikers:** zolang het project in de testfase staat, kunnen alleen de opgegeven
  testgebruikers inloggen, en verloopt de toegang mogelijk na 7 dagen. Dan koppel je opnieuw.
- **Video maken** downloadt de productfoto's uit Shopify; zonder internet lukt dat niet. De app meldt
  dat netjes.
- **TikTok, Instagram en Pinterest:** nog handmatig. Hun API's vragen app-goedkeuring.

**YouTube instellen (founder)**
1. Ga naar console.cloud.google.com → Nieuw project, bijvoorbeeld "ARNET OS".
2. Ga naar API's en services → Bibliotheek → "YouTube Data API v3" → Inschakelen.
3. Ga naar OAuth-toestemmingsscherm → Extern → vul de appnaam in → voeg jezelf toe als **testgebruiker**.
4. Ga naar Inloggegevens → OAuth-client-ID maken → type **Desktop-app**. Kopieer het client-ID en het client-secret.
5. Ga in ARNET naar Groei → YouTube koppelen → vul beide in → **Gegevens opslaan** → **YouTube koppelen**.

**Acceptatietests die hierdoor veranderen (§7)**

| # | Test | Status 10.2 | Hoe |
|---|---|---|---|
| 5 | Plaatsen faalt veilig zonder toestemming | ✅ | Zonder gekoppeld kanaal geen aanvraag; zonder goedkeuring geen upload; zonder sleutels "mislukt" (`plaatsen_vraagt_eerst_goedkeuring…`, `mislukt_en_onzeker…`) |
| 6 | Mislukte upload niet als succes | ✅ | Quotum op, geen uploadadres, geen ID, niet terug te vinden → mislukt/onzeker (`mislukte_upload_is_geen_succes`) |
| 9 | Geen dubbele acties | ✅ | Goedkeuring eerst als uitgevoerd gemarkeerd, publicatie alleen vanuit "wacht" naar "bezig", unieke index per video en platform, afgebroken upload → onzeker |
| 13 | Toestemming intrekken | ✅ | Ontkoppelen trekt de toegang in bij Google en wist de sleutel |
| 19 | Onderbroken workflows | ✅ | Afgebroken upload → onzeker, nooit automatisch opnieuw |

## 11. Fase 10.3: meten en de eerste advertentie-actie

![Bronnen naast elkaar in de diagnose](img/groei-meting-vergelijking.png)

**Meten (alleen lezen)**
- **Google Analytics 4:**
  - bezoek per bron, medium en campagne over 28 dagen; UTM-links van Marketing verschijnen hier;
  - paginaweergaven per pagina;
  - totalen van de laatste 7 dagen, dezelfde dagen als Meta.
- **Search Console:** vertoningen, klikken en positie per pagina, plus de top 50 zoekwoorden. Search
  Console loopt ±3 dagen achter, dus de periode schuift mee.
- **Koppelen:** met hetzelfde Google Cloud-project als YouTube, maar een eigen toegang met alleen
  `analytics.readonly` en `webmasters.readonly`. De vernieuwingssleutel staat in de keyring.
  Ontkoppelen trekt de toegang in.
- **Ophalen:** de agent-runtime haalt elke 6 uur op. Na een mislukte poging probeert hij ook pas na
  6 uur opnieuw, dus geen eindeloze herhaling. Met **Nu ophalen** kan het meteen.
- **Aankopen per bron naast elkaar:** winkel (de echte verkopen), Meta en GA4 over dezelfde 7 dagen.
  Ze worden **nooit opgeteld**. Een waarschuwing volgt als:
  - Meta meer telt dan de winkel;
  - GA4 meer telt dan de winkel;
  - GA4 geen aankopen meet terwijl de winkel verkoopt.

  Meta telt alleen mee als het precies dezelfde dagen zijn.
- **In de diagnose:**
  - Bezoek aan de productpagina (via de productlink) en "verkochte stuks per sessie (ongeveer)",
    met de kanttekening dat de perioden 2 dagen verschillen.
  - **Nieuwe hoofddiagnose** "Er komen bezoekers, maar er wordt niet gekocht": vanaf 100 sessies
    zonder verkoop.
  - "Te weinig zichtbaarheid" wordt **vastgesteld** in plaats van een vermoeden als er gemeten is
    (minder dan 100 sessies).
  - Search Console laat zien of en hoe vaak de pagina in Google staat.
  - Zonder productlink staat er eerlijk "Productlink ontbreekt".

![Meten en advertenties](img/groei-meten-advertenties.png)

**Meta-campagne pauzeren**
- **Alleen pauzeren:** er bestaat geen code om een budget te verhogen, een campagne te maken of aan
  te zetten. Pauzeren stopt uitgaven en is in Meta Advertentiebeheer met één klik terug te draaien.
- **Aparte sleutel** met `ads_management` (`meta_manage_token`). De leessleutel van de
  Marketing-agent blijft alleen-lezen.
- **Altijd eerst goedkeuring** (pagina Goedkeuringen, platform Meta Ads). Daarna pauzeert de
  agent-runtime en vraagt de status op bij Meta. **Gepauzeerd** staat er alleen als Meta
  `PAUSED`/`CAMPAIGN_PAUSED` terugmeldt; anders "mislukt" of "onzeker".
- **Stop-loss** (standaard uit):
  - Werking: een actieve campagne met in 7 dagen ≥ het ingestelde bedrag aan uitgaven en een ROAS
    (volgens Meta) onder de grens. Dan vraagt ARNET goedkeuring om te pauzeren, hooguit één keer
    per 24 uur per campagne.
  - **Meteen pauzeren zonder goedkeuring** kan alleen als je dat vinkje zelf aanzet. Ook dan volgen
    een melding en een regel in het actielogboek.
- **Veilig:** hooguit één open actie per campagne, een goedkeuring wordt nooit twee keer uitgevoerd,
  en de noodstop houdt de stop-loss tegen.

![Pauzeren op de pagina Goedkeuringen](img/groei-pauzeren-goedkeuring.png)

**Instellen (founder)**
1. **Google Cloud** (zelfde project als YouTube): zet onder Bibliotheek ook de **Google Analytics
   Data API** en de **Google Search Console API** aan.
2. **GA4:** Analytics → Beheer → Property-details → kopieer het **property-ID** (alleen cijfers).
3. **Search Console:** kopieer de naam van je eigendom, bijvoorbeeld `sc-domain:jouwwinkel.nl` of
   `https://jouwwinkel.nl/`.
4. In ARNET: **Groei → Meten** → vul beide in → **Meetgegevens opslaan** → **Koppelen (alleen lezen)** → **Nu ophalen**.
5. **Meta (alleen als je wilt laten pauzeren):** maak in Meta Bedrijfsinstellingen een
   systeemgebruiker met het recht `ads_management` voor je advertentieaccount, kopieer de sleutel →
   **Groei → Advertenties → Sleutel opslaan**.
6. **Stop-loss:** vul een bedrag en een ROAS-grens in, bijvoorbeeld €50 en 1,0. Laat het vinkje
   "meteen pauzeren" uit, tenzij je ARNET dat echt toevertrouwt.

**Acceptatietests (§7) na 10.3**

| # | Test | Status | Hoe |
|---|---|---|---|
| 4 | Conversies niet dubbel geteld | ✅ voor de weergave | Bronnen naast elkaar, nooit opgeteld; dubbeltelling gesignaleerd (`vergelijking_telt_niet_op_en_waarschuwt`). Het samenvoegen van browser- en servergebeurtenissen (pixel + CAPI) gebeurt in Meta zelf |
| 7 | Nooit boven limieten | ✅ | De enige advertentie-actie is pauzeren (vermindert uitgaven); geen code voor budget of aanzetten |
| 8 | Stop-loss werkt | ✅ | `stop_loss_vraagt_goedkeuring_of_pauzeert_als_toegestaan` + echte runtime-ronde (vroeg goedkeuring aan) |
| 9 | Geen dubbele acties | ✅ | Eén open actie per campagne, goedkeuring eerst als uitgevoerd gemarkeerd, stop-loss max. 1× per 24 uur |
| 13 | Toestemming intrekken | ✅ | Ontkoppelen (Google) trekt in; Meta-sleutel verwijderen bij Instellingen |
| 16 | Losgekoppeld: duidelijke melding | ✅ | Kanalen met echte status; "niet gemeten" is geen 0 (`niets_gemeten_is_geen_nul`) |
| 17 | API-fouten zonder eindeloze herhaling | ✅ | Laatste poging telt, niet alleen een geslaagde (`na_een_poging_pas_later_opnieuw`) |

## 12. Fase 10.4: experimenten, trendradar, geplande analyses en autopilot

### Experimenten (A/B-test) — `growth_auto.rs`

- **Opzet:** naam, hypothese ("wat verwacht je en waarom?"), 2 of 3 varianten en een minimale
  steekproef per variant (standaard 200 bezoekers, minimaal 30).
- **Meten:** elke variant krijgt een eigen link met UTM-codes
  (`utm_campaign=arnet-exp-<nr>-a`). GA4 haalt die campagnes los op, vanaf de startdag van het oudste
  lopende experiment (hooguit 365 dagen terug), zodat ze niet wegvallen achter drukkere bronnen.
  Wie geen GA4 heeft, vult bezoekers en aankopen zelf in; dat staat er dan ook bij ("zelf ingevuld").
- **Beoordelen** (knop "Nu beoordelen", of elke dag in Geassisteerd/Autopilot):
  1. Nog geen cijfers → "geen gegevens" (nooit 0 verzinnen; 0 alleen als GA4 ná de start is opgehaald).
  2. Een variant onder de minimale steekproef → "nog te weinig bezoekers".
  3. Minder dan 5 aankopen (of niet-aankopen) per variant → "te weinig aankopen" (de toets is dan niet
     betrouwbaar).
  4. Tweezijdige z-toets op twee proporties. Winnaar alleen bij p < 0,05 (bij 3 varianten
     p < 0,025, Bonferroni-correctie) tegen élke andere variant.
  5. Na 3× de steekproef nog geen significant verschil → "geen verschil" (afgerond).
- Een afgerond experiment ligt vast: cijfers kunnen niet meer worden aangepast. Stoppen zonder
  conclusie kan, met de stand op dat moment erbij. Alles staat in het actielogboek.

### Trendradar

Alleen **eigen gegevens**, steeds twee even lange periodes naast elkaar:

| Bron | Vergelijking | Stijgt / nieuw | Daalt |
|---|---|---|---|
| Search Console (zoekwoorden) | 28 dagen tegen de 28 dagen ervoor | ≥ 50 vertoningen en ≥ 1,5× | was ≥ 50 en nu ≤ de helft |
| Shopify (betaalde verkopen) | 14 dagen tegen de 14 dagen ervoor | ≥ 3 stuks en ≥ 1,5× | was ≥ 3 en nu ≤ de helft |

Trends buiten de winkel (Google Trends, TikTok Creative Center) hebben **geen gratis officiële API**.
ARNET laat die weg en zegt dat er ook bij.

### Werkstanden (instelling `growth_mode`)

| Stand | Wat ARNET zelf doet | Wat altijd goedkeuring vraagt |
|---|---|---|
| **Adviseur** (standaard) | Niets automatisch; alleen op jouw knop | Elke actie |
| **Geassisteerd** | Eén keer per dag alle producten analyseren (zichtbaar als "gepland") en lopende experimenten beoordelen | Elke actie |
| **Autopilot** | Daarnaast: geplande video-ideeën (dag ≤ vandaag) **die jij hebt ingevuld** en waar een video bij is, privé op YouTube zetten, hooguit `growth_autopilot_max_per_day` per dag (0–5, standaard 1) | Alles met geld: budgetten, betalingen en advertentie-uitgaven blijven altijd bij jou |

Veiligheid van de autopilot:
- Hij geeft de goedkeuring zichtbaar als "Autopilot (Groei)". Dat staat bij de goedkeuring, in het
  logboek en als label bij de publicatie.
- Een idee dat al eens is aangeboden (ook als het is afgewezen of mislukt) probeert hij niet opnieuw.
- Hij kijkt hooguit één keer per uur en doet niets bij de noodstop.
- Aanzetten vraagt een extra bevestiging.

### Zelf testen

1. Ga naar **Groei** en kies een product. Klik bij **Experimenten** op **Experiment starten**.
2. Vul twee varianten in en sla op. Elke variant krijgt een eigen link.
3. Klik **Cijfers invullen** (bijvoorbeeld A: 1000 bezoekers / 50 aankopen, B: 1000 / 80) en dan
   **Nu beoordelen**. Je krijgt: "Variant B wint … p = 0,0065".
   - Met 150 bezoekers per variant krijg je "nog te weinig bezoekers".
4. Kies bovenaan de werkstand en klik **Stand opslaan**. De wijziging staat in het actielogboek.
5. De **Trendradar** vult zich zodra Search Console en/of Shopify gekoppeld zijn.

### Wat getest is

- Kerntests (`growth_auto.rs`, 8 tests):
  - p-waarde gecontroleerd met Python;
  - winnaar alleen bij genoeg gegevens, ook bij 3 varianten;
  - links, GA4- en handmatige cijfers;
  - trends uit zoekwoorden en verkopen;
  - dagelijkse analyse één keer per dag en niet bij de noodstop;
  - autopilot binnen de daglimiet, nooit opnieuw, niet bij de noodstop of zonder YouTube.
- Meettest: experimentlinks worden los uit GA4 opgehaald, vanaf de startdag van het experiment.
- Interfacetest: experiment (ook onzin invullen geeft een melding), werkstand en trendradar.
- Echte app (Xvfb) en echte runtime: experiment tot "Winnaar gevonden", dagelijkse analyse en de
  autopilot (precies één video per dag goedgekeurd, zonder YouTube-sleutel eerlijk "mislukt").
- **Niet echt getest:** GA4 met echte experimentlinks en de autopilot met een echte YouTube-upload.
  Dat wacht op het Google Cloud-project van de founder.

## 12b. Cijfers van TikTok en Instagram lezen (B350) — `sociale_cijfers.rs`

- **Alleen lezen.** ARNET plaatst of wijzigt hiermee niets.
- **TikTok:** volgers, likes en aantal video's (`GET /v2/user/info/`, recht `user.info.stats`) en de laatste 10
  video's met weergaven, likes, reacties en keren gedeeld (`POST /v2/video/list/`, recht `video.list`). Die rechten
  vraagt ARNET alleen bij "Koppel opnieuw met cijfers" (`tiktok::STATS_SCOPES`); de gewone koppeling vraagt alleen
  `user.info.basic,video.publish`, zodat wie de Display API niet heeft gewoon kan blijven plaatsen.
- **Instagram:** volgers en aantal posts van het bedrijfs- of creatoraccount (`/{ig-id}?fields=…`) en de laatste 10
  posts met likes, reacties, moment en link (`/{ig-id}/media`). Zelfde paginasleutel en Graph-adres als bij het
  plaatsen (`meta_posts.rs`); rechten `instagram_basic`, `pages_read_engagement` en meestal ook `pages_show_list`
  (die heb je al voor het plaatsen). **Bereik en vertoningen
  (insights) leest ARNET niet**: daarvoor is het extra recht `instagram_manage_insights` nodig.
- **Wanneer:** op verzoek (Groei → "Cijfers ophalen") en één keer per dag in de agent-runtime, per gekoppeld kanaal;
  na een mislukte poging opnieuw na ±2 uur. Mislukt het bewaren zelf (bijv. schijf vol), dan wacht de runtime ook
  ±2 uur (in het geheugen onthouden), zodat hij niet elke ronde het netwerk op gaat.
- **Ontkoppelen** (of een ander account koppelen) haalt de bewaarde stand van dat kanaal weg; een niet (meer)
  gekoppeld kanaal toont nooit oude cijfers als huidige stand, ook niet aan ARIA.
- Een ronde leest het bestand na het ophalen opnieuw en vervangt alleen de eigen kanalen.
- **Bewaard** in `sociale-cijfers.json` in de gegevensmap (geen databasewijziging): per kanaal het moment van de
  laatste poging, van de laatste geslaagde poging en de fout. Bij een fout blijft de vorige stand staan.
- **Eerlijk:** een getal dat TikTok of Instagram niet geeft (bijv. verborgen likes) is "onbekend", nooit 0. Ontbreekt
  een recht, dan zegt ARNET welk recht en dat je opnieuw moet koppelen. Elke ophaalronde staat in het actielogboek.
- **ARIA** krijgt de bewaarde stand mee als het gesprek over TikTok, Instagram, volgers, views of likes gaat, met de
  ophaaldatum, en "nog niet opgehaald" als er niets is.
- **Getest:** tegen de nagebootste server (`youtube::tests::server`), ook fouten en ontbrekende rechten. **Niet getest**
  tegen het echte TikTok of Instagram.

## 13. Fase 10.5: TikTok, Pinterest, groeigeheugen en playbooks

### TikTok — `tiktok.rs`, `growth_channels.rs`

- **Koppelen:**
  - officiële Login Kit for Desktop: de browser opent bij TikTok en keert terug naar `http://127.0.0.1:<poort>/callback/`;
  - met PKCE; TikTok wil de controlewaarde **hex**-gecodeerd, anders dan Google;
  - rechten: `user.info.basic` en `video.publish`. Alleen met de knop "Koppel opnieuw met cijfers" (B350) vraagt
    ARNET ook `user.info.stats` (volgers, likes) en `video.list` (cijfers per video), alleen lezen. Die moeten dan aan
    staan in de eigen app op developers.tiktok.com (product Display API); zonder die rechten blijven gewoon koppelen
    en plaatsen werken;
  - het client secret en de vernieuwingssleutel staan in de keyring;
  - TikTok kan bij het vernieuwen een nieuwe sleutel geven; die wordt meteen bewaard.
- **Plaatsen:**
  - eerst goedkeuring, daarna door de runtime;
  - vóór elke plaatsing vraagt ARNET bij TikTok welke zichtbaarheid het account toestaat, en hoe lang een video mag zijn;
  - het bestand gaat in stukken volgens de regels van TikTok (onder 64 MB in één keer);
  - TikTok verwerkt de video daarna. De status is dan "verwerken" en de runtime vraagt elke 2 minuten na.
  - **Geplaatst** = TikTok meldt `PUBLISH_COMPLETE`;
  - `FAILED` = **mislukt**, met de reden van TikTok in gewone taal;
  - na 24 uur nog niet klaar = **onzeker**.
- **Belangrijk:**
  - zolang de TikTok-app van de founder niet door TikTok is gecontroleerd (audit), plaatst TikTok alles **privé** en alleen op een **privé-account**;
  - dat staat bij elke aanvraag;
  - "verborgen" bestaat niet op TikTok.

### Pinterest — `pinterest.rs`

- **Koppelen:**
  - OAuth naar `http://localhost:8085/` (vaste poort, exact zo registreren);
  - rechten: borden en pins lezen/schrijven, account lezen. Geen advertenties.
- **Testomgeving:**
  - standaard aan (sandbox, `api-sandbox.pinterest.com`);
  - een nieuwe app heeft Trial-toegang, en dan kan niemand anders je pins zien;
  - in de sandbox worden sleutels, borden en pins allemaal bij de sandbox gemaakt;
  - zonder bord maakt ARNET het bord "ARNET test";
  - ARNET onthoudt per koppeling of het de sandbox is.
- **Een pin:**
  - de omslagafbeelding van een video;
  - titel ≤ 100 en beschrijving ≤ 500 tekens;
  - een link naar het product met UTM-codes (`utm_source=pinterest&utm_medium=social&utm_campaign=arnet-groei`).
- **Geplaatst** = Pinterest geeft een ID én de pin is daarna op te vragen. Anders onzeker of mislukt.

### Groeigeheugen — `growth_memory.rs`

- **Lessen:**
  - de conclusie van elk afgerond experiment wordt automatisch bewaard;
  - bij de upgrade naar schema 24 ook die van eerder afgeronde experimenten;
  - de gebruiker kan zelf lessen noteren, per product of voor alle producten.
- **Inzichten:**
  - gemiddelde weergaven per soort video;
  - alleen als er van minstens twee soorten elk 2 video's met cijfers zijn;
  - met de waarschuwing dat weergaven nog niets zeggen over verkopen.
- **Gebruik in het AI-plan:** de lessen gaan mee als richting. Het model mag er geen feiten over het product uit afleiden.

### Playbooks

Elk playbook is een plan van twee weken met 6 ideeën, de woorden tussen [haken] vul je zelf in, en een eigen oproep onder elk idee:

| Playbook | Standaard bij doel | Kern |
|---|---|---|
| Meer verkopen | verkoop | Probleem → oplossing, demonstratie, veelgestelde vraag (zoals in 10.1) |
| Nieuw product lanceren | — | Aankondiging, onthulling, demonstratie, mail aan klanten die toestemming gaven |
| Meer bekendheid | bekendheid | Achter de schermen, nuttige tips, ervaring van een klant (met toestemming) |
| Klanten werven (diensten) | leads | Probleem herkennen, praktijkvoorbeeld zonder namen, uitnodiging voor een gesprek |

### Uitgesteld: Google Ads

- De Google Ads API vraagt een managersaccount en een developer token.
- Met een nieuwe token werkt ARNET alleen met testaccounts. Echte accounts vragen een aanvraag voor Basic-toegang bij Google.
- We bouwen de koppeling (lezen en pauzeren, zoals Meta) pas als de founder dat account en die token heeft. Anders zou het om blind gebouwde code gaan voor echte advertentieaccounts.

### Ook opgelost

Op de pagina Goedkeuringen stond bij elke uitgevoerde aanvraag "Uitgevoerd (demo)", ook bij echte en mislukte. Nu staat er "Opgepakt door de agent · uitkomst bij Taken".

### Zelf testen

1. Ga naar **Groei** en kies een product. Kies bij **Plan zonder budget** een playbook en klik **Groeien zonder budget**.
2. Vul een idee in en klik **Video maken**. Daarna zie je **Op TikTok zetten…** en **Pin maken…**.
3. Koppel TikTok en Pinterest met de kaarten onderaan (je eigen apps, zie hieronder). Vraag goedkeuring aan en keur goed bij **Goedkeuringen**.
4. Klik bij **Groeigeheugen** op **Les noteren**.

### Wat de founder nodig heeft

- **TikTok:**
  - een gratis app op developers.tiktok.com met Login Kit (Desktop, terugkeeradres `http://127.0.0.1:*/callback/`) en Content Posting API (Direct Post);
  - voor openbaar plaatsen: de controle (audit) van TikTok aanvragen.
- **Pinterest:**
  - een zakelijk account en een gratis app op developers.pinterest.com, met terugkeeradres `http://localhost:8085/`;
  - voor echte pins: Standard-toegang aanvragen (met een demovideo van het inloggen).

