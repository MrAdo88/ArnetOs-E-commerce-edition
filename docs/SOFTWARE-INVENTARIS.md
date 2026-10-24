# Software-inventaris per editie (onderzoek, 24-10-2026)

Wat staat er al in ARNET OS, wat is er gratis te krijgen en wat kunnen we zelf bouwen, voor de tools uit
de "Software & Agent Capability"-prompt (v2.1). Dit is **onderzoek**; er is nog niets aan de ISO's
veranderd.

**Hoe gecontroleerd**
- **In ARNET:** de pakketlijsten per editie (`iso/edities/*/pakketten.list.chroot`), de basislijst en de
  agent-modules in `crates/arnet-core/src`.
- **Debian 13:** opgezocht via sources.debian.org.
- **Flathub:** opgezocht via de Flathub-API. Flathub-apps zijn in ARNET te installeren via de app Ontdekken.
- **Open-source alternatieven:** gezocht op GitHub, AlternativeTo, OpenAlternative en vergelijkingssites.
- **TAAFT (There's An AI For That):** de zoekmachine gaf geen bruikbare TAAFT-pagina's. TAAFT noemt
  vooral betaalde clouddiensten, dus voor open source was GitHub de betere bron.

**Tekens**

| Teken | Betekenis |
|---|---|
| ✅ | zit al in de ISO |
| 🧩 | zelf gebouwd in ARNET (agent of functie in het Command Center) |
| 🔄 | gedeeltelijk: het werkt nu, maar nog niet alles |
| ➕ | gratis en open source in Debian 13: kan direct in de ISO |
| 📦 | gratis via Flathub (één klik in Ontdekken; niet in de ISO, scheelt ruimte) |
| 🐳 | gratis zelf te hosten (draait als dienst in Podman/Docker; zwaarder) |
| 🔌 | officiële API, gratis met een eigen account; de koppeling bouwen wij |
| 🛠️ | haalbaar om zelf te bouwen in ARNET |
| 💰 | alleen betaald of gesloten: "extern, eigen account nodig" |
| ⚠️ | let op (licentie, wetgeving, hardware) |

Licenties en aantallen komen van de projectpagina's en vergelijkingssites, op de datum hierboven.
Controleer ze nog eens voordat iets in de ISO komt.

---

## Algemeen (alle edities)

| Onderdeel uit de prompt | Nu in ARNET | Gratis route | Advies |
|---|---|---|---|
| Goedkeuring voor geld, bulk en verwijderen | ✅🧩 `approvals.rs`: uitgavenlimieten per agent, goedkeuringen | — | Uitbreiden naar bulk-outreach en deployments |
| Volledig actielogboek | ✅🧩 `store.rs` | — | — |
| Noodstop | ✅🧩 vóór elke actie gecontroleerd (`runtime.rs`) | — | — |
| API-sleutels in de keyring | ✅🧩 `secrets.rs` | — | — |
| AI-aanbieder | ✅🧩 Ollama (lokaal), OpenAI, Claude (`ai.rs`) | Ollama is gratis en lokaal | — |
| Spraak naar tekst | ✅🧩 whisper.cpp ingebouwd (MIT, `third_party/whisper`) | — | Ook gebruiken voor colleges en podcasts |
| Taken en verdeling | 🔄🧩 `tasks.rs` + CEO-agent (`ceo.rs`) | — | 🛠️ **Task Commander**: gewone taal omzetten in een plan voor meerdere agents |
| Universal Software Connector (API → MCP → browser) | ❌ | MCP is een open standaard; Playwright (Apache-2.0) voor toegestane browserbediening | 🛠️ Eén koppellaag met rechten per tool |
| Skill Engine en Workflow Library | ❌ | n8n (gratis zelf hosten voor eigen gebruik; ⚠️ "Sustainable Use License", geen OSI-open source), Activepieces (MIT), Node-RED (Apache-2.0) | 🛠️ Eigen skills in ARNET met goedkeuringsmomenten; n8n of Activepieces optioneel als koppeling |

---

## 1. E-commerce

| Tool | Nu in ARNET | Gratis alternatief / route | Zelf bouwen? |
|---|---|---|---|
| Shopify Admin API | 🔄🧩 lezen werkt (producten, bestellingen, voorraad); schrijven is geblokkeerd | — | 🛠️ Schrijven (prijs, voorraad, product) met goedkeuring per wijziging |
| Amazon Seller Central / SP-API | ❌ | 🔌 SP-API, gratis voor verkopers (registratie als ontwikkelaar) | 🛠️ |
| bol.com Retailer API | ❌ | 🔌 gratis voor bol-verkopers | 🛠️ **Prioriteit voor Nederland** |
| Etsy, eBay | ❌ | 🔌 Etsy Open API v3, eBay-API's | 🛠️ |
| TikTok Shop | ❌ | 🔌 Partner-API (goedkeuring van TikTok nodig) | Later |
| DSers / AutoDS | 💰 | 🔌 CJdropshipping-, Printful- en Printify-API's | 🔄🧩 `dropshipping.rs` bewaakt al leveranciers en marges; 🛠️ koppelingen |
| Keepa | 💰 (betaalde API) | Geen gratis gelijkwaardige bron | 🛠️ Eigen prijshistorie opbouwen uit de eigen API-gegevens |
| Helium 10 / Jungle Scout | 💰 | Geen open-source variant gevonden ([AlternativeTo](https://alternativeto.net/software/helium10/)) | 🛠️ Product Research op SP-API + bol-API + eigen margecalculator |
| Google Ads + Merchant Center | ❌ | 🔌 Google Ads API (developer token, goedkeuring nodig), Merchant API | 🛠️ Eerst alleen lezen + advies, net als bij Meta |
| Meta Ads | 🔄🧩 alleen lezen + advies (`marketing.rs`) | — | 🛠️ Wijzigingen alleen met goedkeuring |
| TikTok Ads | ❌ | 🔌 TikTok Marketing API | 🛠️ |
| Klaviyo / Brevo / Mailchimp | ❌ | 🐳 listmonk (AGPL-3.0), Mautic (GPL-3.0); Brevo en Mailchimp hebben een gratis instap | 🛠️ Koppeling, alleen opt-in-lijsten |
| Exact Online / Moneybird / Odoo | ✅🧩 **eigen administratie**: boekhouding, grootboek, facturen, inkoop, bank (CAMT.053), btw-aangifte, auditfile (XAF) | ➕ GnuCash, KMyMoney; 🐳 Odoo CE, ERPNext | Koppeling met Exact of Moneybird alleen als de boekhouder dat wil |
| Gorgias / Tidio / Chatwoot | 🔄🧩 `klantenservice.rs`: mail lezen + conceptantwoorden | 🐳 Chatwoot, FreeScout, Zammad | 🛠️ Eigen afhandeling van standaardtickets met goedkeuring |
| Apify / Browse AI | ❌ | Crawlee (Apache-2.0, van Apify zelf), 🐳 [Maxun](https://github.com/getmaxun/maxun) (AGPL-3.0) | 🛠️ Alleen sites en API's die het toestaan |
| n8n / Make | ❌ | Zie "Algemeen" | — |

| Agent uit de prompt | Status nu | Wat nodig is |
|---|---|---|
| Product Discovery | ❌ | 🛠️ Marktplaats-API's + margeberekening + concepttekst voor de listing |
| Competitor Research | ❌ | 🛠️ Alleen officiële bronnen; geen scraping die verboden is |
| Shopify Operations | 🔄 alleen lezen | 🛠️ Schrijven met goedkeuring |
| Advertising | 🔄 Meta: lezen + advies | 🛠️ Google/TikTok; budget wijzigen alleen met goedkeuring |
| Customer Support | 🔄 concepten | 🛠️ Versturen na goedkeuring of binnen ingestelde regels |
| Profitability | 🔄 winst per product (`finance.rs`) | 🛠️ Landed cost + break-even |

---

## 2. Creators (streamers en makers)

| Tool | Nu in ARNET | Gratis alternatief / route | Zelf bouwen? |
|---|---|---|---|
| OBS Studio | ✅ + 🧩 met één klik koppelen, meekijken (`stream.rs`) | — | — |
| Streamlabs / StreamElements | 💰 vooral Windows/web | OBS + eigen stream-agent | 🛠️ Overlays en meldingen als OBS-browserbron |
| Streamer.bot | 💰 gratis maar gesloten, alleen Windows | — | 🛠️ Eigen stream-agent (draait al deels) |
| DaVinci Resolve | 💰 gratis versie is gesloten; mag niet in onze ISO | ✅ Kdenlive, Shotcut; 📦 Olive | Gebruiker kan Resolve zelf downloaden |
| CapCut | ⚠️ geen Linux-app (wel web) | ✅ Kdenlive | — |
| FFmpeg | ✅ | — | — |
| LosslessCut | ❌ | 📦 Flathub (GPL-2.0) | — |
| Whisper / faster-whisper | ✅🧩 whisper.cpp ingebouwd (ondertitels) | — | — |
| PySceneDetect | ❌ | pip (BSD-3); FFmpeg heeft ook scènedetectie ingebouwd | 🛠️ Scènedetectie via FFmpeg, zonder extra programma |
| OpusClip / Eklipse / Vizard | 💰 | Open source: [autoclip (artbyjazi)](https://github.com/artbyjazi/autoclip) (MIT; Whisper + Ollama, lokaal), OpenClip | 🛠️ **Zelf bouwen, we zijn er al ver mee**: `stream.rs` maakt clips en leest de Twitch-chat, `subtitles.rs` maakt ondertitels |
| yt-dlp | ❌ | ➕ Debian 13 | ⚠️ Alleen eigen of toegestane media |
| Runway / Kling / Pika / Luma | 💰 cloud | Wan 2.2 (Apache-2.0) lokaal via ComfyUI (GPL-3.0) | ⚠️ Videokaart met ±8–16 GB VRAM nodig; anders extern |
| Canva | 💰 web (gratis instap) | ✅ GIMP, Krita, Inkscape; Penpot (MPL-2.0, web) | 🛠️ Thumbnail-sjablonen |
| Audacity / REAPER | ✅ Audacity (Creators) | REAPER: 💰 betaalde licentie (📦 Flathub); ✅ Ardour in Media | — |
| YouTube Studio / TikTok / Buffer / Metricool | ❌ | 🔌 YouTube Data API (gratis quotum), TikTok Content Posting API (goedkeuring); 🐳 Postiz (AGPL-3.0) | 🛠️ Inplannen + plaatsen met goedkeuring |

| Agent | Status nu | Wat nodig is |
|---|---|---|
| Viral Moment Detection + Search & Clip | 🔄 momenten markeren + clips maken | 🛠️ Automatisch zoeken: piek in de chat + luidheid + transcript + score van Ollama, dan een 9:16-clip met ondertitels |
| Video Editor | 🔄 productvideo's (`video.rs`) | 🛠️ Ruwe montage + proxy's via FFmpeg/MLT (Kdenlive-project) |
| Thumbnail + Title | ❌ | 🛠️ Frame kiezen + sjabloon + titelvoorstellen |
| Content Calendar & Publishing | 🔄 streams plannen | 🛠️ Publiceren via officiële API's met goedkeuring |
| Live Chat Moderator | 🔄 Twitch-chat anoniem meelezen | 🛠️ Modereren via de officiële Twitch-API; ⚠️ Kick: officiële API controleren |
| Growth & Sponsorship | 🔄 offertes en facturen | 🛠️ Sponsor-overzicht in Relaties |

---

## 3. Developer

| Tool | Nu in ARNET | Gratis alternatief / route | Zelf bouwen? |
|---|---|---|---|
| VS Code / VSCodium | ✅ VSCodium | — | — |
| Cursor | 💰 gesloten | ✅ VSCodium + open-source AI-extensies | — |
| Zed | ❌ | 📦 Flathub | — |
| Neovim | ✅ | — | — |
| Git, GitHub, Lazygit | ✅ git, git-lfs, gh, lazygit, meld | GitLab: officiële CLI (te controleren) | — |
| Docker / Podman / Distrobox | ✅ Podman (+ docker-commando), Buildah, Distrobox | — | — |
| PostgreSQL, Redis | ✅ (+ MariaDB, SQLite) | — | — |
| Supabase | ❌ (wel als database-keuze in het Command Center) | 🐳 zelf hosten (Apache-2.0) | — |
| MongoDB | ❌ | ⚠️ niet in Debian (SSPL-licentie); als Podman-container | — |
| Playwright, Cypress, Vitest, Pytest | ❌ | npm/pip, allemaal open source | Per project installeren |
| Aider, Continue, Cline, Roo Code, OpenHands, Codex CLI | ❌ | Open source (Apache-2.0/MIT); extensies via Open VSX | 🛠️ Eén klik "AI-codeerhulp installeren" |
| Claude Code | ❌ | 💰 eigen account | — |
| Postman / Insomnia / Bruno | ✅ HTTPie | 📦 Bruno (MIT), Insomnia | — |
| Render / Vercel / Railway | 💰 SaaS | 🐳 Coolify (Apache-2.0), Dokploy | — |
| Terraform | ⚠️ BSL-licentie | OpenTofu (MPL-2.0), losse download | — |
| Semgrep, Trivy, ESLint | ✅ ShellCheck, pre-commit | Semgrep CE (pip), Trivy (Apache-2.0); ESLint via npm (Debian-versie is oud) | — |

| Agent | Status nu | Wat nodig is |
|---|---|---|
| Architect, Coding, Debugging, Review, Testing | 🔄 werkplekoverzicht, alleen lezen (`devtools.rs`) | 🛠️ Via Aider/OpenHands in een afgeschermde container (Podman) |
| DevOps (branch, PR, CI, deploy) | ❌ | 🛠️ Via `gh` en git; **deploy en merge alleen met goedkeuring** |
| Documentation & Repo Maintenance | ❌ | 🛠️ |

---

## 4. Design & Creative

| Tool | Nu in ARNET | Gratis alternatief / route | Zelf bouwen? |
|---|---|---|---|
| Figma | 💰 web, gesloten | Penpot (MPL-2.0; web of 🐳 zelf hosten) | — |
| Canva | 💰 | Penpot, Inkscape, Scribus | 🛠️ Sjablonen |
| GIMP, Krita, Inkscape, Blender, Scribus, FontForge | ✅ (+ darktable, MyPaint, Gpick, Flameshot, ImageMagick) | — | — |
| Photopea | 💰 gratis web, gesloten | ✅ GIMP | — |
| digiKam | ❌ | ➕ Debian 13 | Toevoegen aan de ISO |
| AI-beelden maken | ❌ | ComfyUI (GPL-3.0) lokaal | ⚠️ Videokaart nodig |
| Achtergrond verwijderen | ❌ | rembg (MIT) | 🛠️ Knop "Achtergrond weg" |
| Vectoriseren | ✅ Inkscape (Trace Bitmap) | vtracer (MIT), potrace | — |
| Upscalen | ❌ | 📦 Upscayl (AGPL-3.0) | — |

| Agent | Status nu | Wat nodig is |
|---|---|---|
| Asset Management | 🔄 recente ontwerpen + "Klaar voor web" (`designtools.rs`) | 🛠️ Tags en zoeken (digiKam) |
| Creative Director, Brand Identity, Graphic Design, UI/UX, Illustration | ❌ | 🛠️ Moodboards en concepten met de AI; bestanden blijven bewerkbaar (SVG, XCF, KRA) |
| Client Presentation | ❌ | 🛠️ Presentatie-PDF via LibreOffice Impress |

---

## 5. Marketing

| Tool | Nu in ARNET | Gratis alternatief / route | Zelf bouwen? |
|---|---|---|---|
| Google, Meta, TikTok, LinkedIn Ads | 🔄 Meta alleen lezen | 🔌 officiële API's (goedkeuring per platform) | 🛠️ |
| Semrush / Ahrefs / DataForSEO | 💰 (DataForSEO: betalen per gebruik) | 🔌 Google Search Console API (gratis); 🐳 SerpBear (rank tracker) | 🔄🧩 SEO-controle op Shopify-gegevens bestaat |
| Screaming Frog | 💰 (gratis tot 500 URL's, gesloten) | ✅ LinkChecker | 🛠️ Eigen SEO-crawler, alleen voor de eigen site |
| Apify, Playwright, Browse AI | ❌ | Crawlee, Playwright, 🐳 Maxun | ⚠️ Alleen toegestane bronnen |
| HubSpot / Pipedrive | 💰 (HubSpot heeft een gratis CRM) | 🐳 Twenty (AGPL-3.0), EspoCRM, SuiteCRM | 🔄🧩 Relaties bestaan al |
| Apollo / Clay / Hunter / Snov.io | 💰 (databedrijven) | Geen open-source gegevensbron | ⚠️ AVG: alleen rechtmatig verkregen gegevens |
| Instantly / Lemlist / Smartlead | 💰 | Geen open-source cold-email-tool gevonden; listmonk/Mautic alleen voor opt-in | 🛠️ Eigen "compliant outreach": eigen mailbox, kleine aantallen, afmeldlijst, goedkeuring per batch. ⚠️ Ongevraagde e-mail kent in Nederland strenge regels (Telecommunicatiewet, AVG): laat dit eerst juridisch toetsen |
| Buffer / Metricool / Publer | 💰 | 🐳 Postiz (AGPL-3.0) | 🛠️ Of eigen planner via de officiële API's |
| n8n / Make / Activepieces | ❌ | Zie "Algemeen" | — |
| WhatsApp Business Platform | 🔄 meldingen aan jezelf via CallMeBot (`notify.rs`) | 🔌 WhatsApp Cloud API (⚠️ gesprekken kosten geld: goedkeuring nodig) | 🛠️ |
| UTM-links | ✅🧩 `utm.rs` | — | — |

| Agent | Status nu | Wat nodig is |
|---|---|---|
| Lead Generation + Qualification | ❌ | 🛠️ Alleen rechtmatige bronnen; score per lead |
| Personalized Outreach | ❌ | 🛠️ Concepten + goedkeuring + afmeldlijst |
| SEO | 🔄 controle op Shopify-gegevens | 🛠️ Search Console + eigen crawler |
| Google/Meta/TikTok Ads | 🔄 Meta lezen + advies | 🛠️ |
| Social Media + Content Ops | 🔄 conceptteksten | 🛠️ Inplannen + plaatsen met goedkeuring |
| Analytics + Client Reporting | ❌ | 🛠️ Maandrapport als PDF |

---

## 6. Business / Office

| Tool | Nu in ARNET | Gratis alternatief / route | Zelf bouwen? |
|---|---|---|---|
| Exact Online / Moneybird | ✅🧩 eigen administratie (zie E-commerce) + uren + offertes + relaties | — | Koppeling optioneel |
| Odoo / ERPNext | ❌ | 🐳 Odoo CE (LGPL), ERPNext (GPL) | Niet nodig naast de eigen administratie |
| HubSpot / Pipedrive / Zoho CRM | 🔄🧩 Relaties | 🐳 Twenty, EspoCRM | 🛠️ Pijplijn (deals) in Relaties |
| LibreOffice / ONLYOFFICE | ✅ LibreOffice (alle onderdelen) | 📦 ONLYOFFICE | — |
| Notion / ClickUp / Plane | 💰 | 🐳 Plane (AGPL-3.0); 📦 Joplin, Logseq | — |
| n8n | ❌ | Zie "Algemeen" | — |
| Metabase / Superset | ❌ | 🐳 Metabase (AGPL-3.0), Superset (Apache-2.0) | 🔄🧩 Financiën-dashboard bestaat |
| Thunderbird / Outlook / Gmail | ✅ Thunderbird; 🧩 IMAP lezen | 🔌 Gmail API, Microsoft Graph | 🛠️ |
| Agenda | ❌ | ➕ Kontact/KOrganizer (Debian 13, CalDAV) | 🛠️ Scheduling-agent |
| Overig | ✅ printen/scannen, OCR (ocrmypdf, Nederlands), PDF Arranger, KeePassXC | — | — |

| Agent | Status nu | Wat nodig is |
|---|---|---|
| Executive Assistant | 🔄🧩 meldingen + dagbriefing (CEO-agent) | 🛠️ Mail → taken |
| Finance / Bookkeeping | ✅🧩 | — |
| Invoicing | ✅🧩 versturen alleen met goedkeuring | — |
| CRM | 🔄 | 🛠️ Deals en opvolging |
| Email Assistant | 🔄 concepten | 🛠️ |
| Scheduling | ❌ | 🛠️ CalDAV-agenda |
| Document | 🔄 OCR | 🛠️ Documenten herkennen en archiveren |
| Business Intelligence | 🔄 | 🛠️ |

---

## 7. Education / Student

| Tool | Nu in ARNET | Gratis alternatief / route | Zelf bouwen? |
|---|---|---|---|
| Obsidian | ❌ | 📦 Flathub (gratis, maar gesloten); open: 📦 Logseq (AGPL), Joplin (AGPL), Zettlr (GPL); ➕ Ghostwriter | — |
| Zotero | ❌ | 📦 Flathub (AGPL-3.0) | 🛠️ Citation-agent via Zotero/BibTeX |
| Anki | ❌ | 📦 Flathub (AGPL-3.0); niet in Debian 13 | 🛠️ Flashcards exporteren als Anki-pakket |
| JupyterLab | ❌ | ➕ Debian 13 | Toevoegen aan de ISO |
| LaTeX / Overleaf | ❌ | ➕ TeX Live + TeXstudio (Debian 13); 🐳 Overleaf CE (AGPL) | — |
| PDF-tools | ✅ Okular, PDF Arranger, Xournal++ | ➕ ocrmypdf (staat nu alleen in Business) | — |
| Onderzoeksdatabases | ❌ | 🔌 OpenAlex, Crossref, arXiv, Semantic Scholar: gratis API's | 🛠️ Research-agent **met bronvermelding** |
| Whisper (colleges) | ✅🧩 whisper.cpp | — | 🛠️ Knop "College uitschrijven" |
| Overig | ✅ Calibre, KAlgebra, KmPlot, OBS, Kdenlive; 🧩 hand-out-PDF + QR (`edutools.rs`) | — | — |

| Agent | Status nu | Wat nodig is |
|---|---|---|
| Research, Literature Review, Citation | ❌ | 🛠️ Open API's + bronvermelding |
| Study Planner, Tutor, Writing Feedback | ❌ | 🛠️ Met Ollama, lokaal |
| Flashcard | ❌ | 🛠️ Export naar Anki |
| Course Creation | 🔄 hand-outs | 🛠️ |

---

## 8. Media / Pro Video

| Tool | Nu in ARNET | Gratis alternatief / route | Zelf bouwen? |
|---|---|---|---|
| DaVinci Resolve | 💰 gratis versie is gesloten; niet in onze ISO | ✅ Kdenlive; 📦 Olive | Gebruiker kan Resolve zelf installeren |
| FFmpeg, Kdenlive | ✅ | — | — |
| Blender | ❌ in Media (✅ in Design) | ➕ Debian 13 | Toevoegen |
| Natron | ❌ | 📦 Flathub (GPL-2.0) | — |
| REAPER / Ardour | ✅ Ardour + plug-ins (LSP, x42, Calf) | REAPER: 💰 | — |
| Whisper + PySceneDetect | ✅🧩 whisper.cpp | Scènedetectie via FFmpeg | 🛠️ |
| Runway / Kling / Pika | 💰 | Wan 2.2 via ComfyUI | ⚠️ Videokaart nodig |
| digiKam | ❌ | ➕ Debian 13 | Toevoegen |
| Kitsu / Frame.io (review) | 💰 Frame.io | 🐳 Kitsu (AGPL-3.0) | — |
| Render-wachtrij | ❌ | 🐳 Flamenco (Blender, GPL-3.0) | 🛠️ Eenvoudige FFmpeg-wachtrij in ARNET |
| Kleurcorrectie | ⚠️ alleen basis in Kdenlive | DaVinci blijft de standaard (extern) | — |
| Overig | ✅ HandBrake, MKVToolNix, MediaInfo, Subtitle Editor, Kid3, SoX; 🧩 "Podcast klaar" (−16 LUFS) | — | — |

| Agent | Status nu | Wat nodig is |
|---|---|---|
| Scene Detection, Footage Research | ❌ | 🛠️ FFmpeg-scènes + transcript doorzoeken |
| Audio Post | 🔄🧩 luidheid op podcastnorm | 🛠️ Ruisonderdrukking, normaliseren per clip |
| Render Management, Delivery | ❌ | 🛠️ Wachtrij + exportprofielen (YouTube, Netflix-achtig, podcast) |
| Production Manager, Editing, Color, Motion Graphics, AI Video | ❌ | 🛠️ Stap voor stap; kleur en AI-video hangen af van de hardware |

---

## Samenvatting

**Wat er al is**
- Alle edities hebben de veiligheidslaag: goedkeuringen, limieten, actielogboek, noodstop en keyring.
- Er is een complete eigen administratie, OBS-koppeling, clips, ondertitels (lokaal), Shopify en Meta
  (lezen), klantenservice-concepten en een werkplekoverzicht per editie.

**Vier routes, in volgorde van moeite**
1. **Gratis en direct in de ISO (Debian 13, ➕):** digiKam, yt-dlp, JupyterLab, TeX Live + TeXstudio,
   Kontact/KOrganizer, Ghostwriter, Pandoc, ocrmypdf (ook buiten Business) en Blender in Media.
   Kost alleen ISO-ruimte.
2. **Eén klik via Flathub (📦), niet in de ISO:** Zotero, Anki, Joplin/Logseq, LosslessCut, Bruno, Zed,
   ONLYOFFICE, Natron, Olive en Upscayl. Voorstel: een lijst "Aanbevolen voor jouw editie" in het
   Command Center.
3. **Zelf bouwen in ARNET (🛠️), grootste winst:**
   1. Viral Clip (Creators; deels al gebouwd);
   2. bol.com-koppeling + Product Research (E-commerce);
   3. Shopify schrijven met goedkeuring;
   4. publiceren op YouTube/TikTok met goedkeuring;
   5. research-agent met bronvermelding (Education);
   6. "compliant outreach" (Marketing, na een juridische check);
   7. Task Commander + Skill Engine (alle edities).
4. **Zelf hosten (🐳), optioneel en zwaarder:** n8n/Activepieces, Chatwoot, listmonk, Postiz, Twenty,
   Maxun, Penpot, Metabase en Kitsu. Voorstel: later een los "ARNET Server-pakket", niet standaard op elke
   pc.

**Blijft extern (💰, eigen account):** Helium 10, Jungle Scout, Keepa, Semrush, Ahrefs, Apollo, Clay,
Instantly, Lemlist, Cursor, Claude Code, Figma, Canva, DaVinci Resolve, REAPER, Runway, Kling, Pika,
Frame.io, Exact Online en Moneybird. In de registry komen ze als "extern" met hun officiële API.

**Hardware-grens:** lokale AI-video en AI-beelden (Wan 2.2, ComfyUI) hebben een videokaart met ongeveer
8–16 GB nodig. Zonder videokaart blijft dat een externe dienst.

## Bronnen
- Debian-pakketten: [sources.debian.org](https://sources.debian.org/)
- Flathub-apps: [flathub.org](https://flathub.org/)
- Clip-tools: [GitHub-topic opus-clip](https://github.com/topics/opus-clip), [OpenApps: OpusClip-alternatieven](https://openapps.pro/alternatives/opusclip), [autoclip (artbyjazi)](https://github.com/artbyjazi/autoclip), [OpenSourceAlternatives: autoclip](https://www.opensourcealternatives.to/item/autoclip)
- Social planners: [AlternativeTo: Buffer](https://alternativeto.net/software/buffer), [Railway: Postiz vs Buffer](https://railway.com/deploy/postiz-vs-buffer--deploy-postiz-buffer-alternative)
- Scrapers: [Maxun op GitHub](https://github.com/getmaxun/maxun)
- Amazon-research: [AlternativeTo: Helium 10](https://alternativeto.net/software/helium10/)
- Cold e-mail: [AlternativeTo: lemlist](https://alternativeto.net/software/lemlist) (alleen commerciële alternatieven gevonden)
- Workflows: [n8n vs Activepieces (Elest.io)](https://blog.elest.io/n8n-vs-activepieces-which-self-hosted-automation-platform-in-2026/), [Automation Atlas](https://automationatlas.io/answers/activepieces-vs-n8n-open-source-2026/)
- Lokale AI-video: [InsiderLLM: Wan vs LTX](https://insiderllm.com/guides/local-ai-video-generation/), [LTX-blog](https://ltx.io/blog/open-source-video-generation-models-guide)
