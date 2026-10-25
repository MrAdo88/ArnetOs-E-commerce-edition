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
| Uitvoeringsgeschiedenis | ✅ runs met status, onderbroken runs herkend | Geplande runs via de agent-runtime |
| Analytics (GA4, Search Console) | ❌ | OAuth-koppelingen (10.3) |
| Automatisch plaatsen (TikTok, YouTube, Instagram, Pinterest) | ❌ | Officiële API's, app-goedkeuring per platform (10.2) |
| Campagnes maken/wijzigen | ❌ | Schrijfrechten + goedkeuringen + stop-loss (10.3) |
| Trend Radar | ❌ | Geen gratis officiële trend-API; onderzoek nodig (10.4) |
| Experimenten (A/B) | ❌ | Datamodel + statistiek (10.4) |
| Modi Adviseur / Geassisteerd / Autopilot | Adviseur | Geassisteerd (10.2), Autopilot binnen limieten (10.4) |
| Partnerships / outreach | ❌ | Alleen concepten, geen massaberichten (10.5) |

## 4. Stappenplan

| Fase | Inhoud | Klaar als |
|---|---|---|
| **10.1** ✅ | Onboarding, rendabiliteit, diagnose met bewijs, €0-plan, kanalen, geschiedenis, adviseursstand | Werkt in de echte app op echte (test)gegevens |
| 10.2 | Contentpijplijn: video uit het plan (ARNET Video), ondertitels, thumbnails; publicatiekalender; **eerste plaatsingskoppeling** (YouTube Data API: gratis quotum) met goedkeuring en bevestiging via het video-ID | Geplaatste video met echt ID; mislukking nooit als succes |
| 10.3 | Meting: GA4 en Search Console (OAuth), UTM-terugkoppeling, deduplicatie platform ↔ winkel; eerste advertentie-schrijfactie (Meta pauzeren) met goedkeuring en stop-loss | Bezoekers en conversie per product; stop-loss getest |
| 10.4 | Experimenten (hypothese, varianten, minimale steekproef), Trend Radar, geplande analyses in de agent-runtime, geassisteerde en autopilotstand binnen limieten | Winnaar alleen bij voldoende data |
| 10.5 | Meer kanalen (TikTok, Pinterest, Google Ads), groeigeheugen, playbooks per editie | — |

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
| 11 | Experimenten bewaard | ⏳ | 10.4 |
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
