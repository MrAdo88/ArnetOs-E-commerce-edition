// Fase 3: hulpfuncties, constanten en vraagherkenning van de demo-backend (verplaatst uit mock.ts).
// Hulpstukken die de backend gebruikt, zijn hier geexporteerd; mock.ts geeft alleen de oorspronkelijke exports door.

import { formatCents } from "../format";
import {
  ratePct,
  experimentVerdict,
} from "../rules";
import type {
  AriaPageState,
  AriaFoundFile,
  AutomationIdea,
  OnboardingDraft,
  TeamPreset,
  TeamSuggestion,
  AgentConfig,
  AgentPresets,
  NewAutomation,
  Schedule,
  CreativeModel,
  ServerService,
  Agent,
  GrowthChannel,
  GrowthEconomics,
  GrowthFinding,
  GrowthProduct,
  Experiment,
  Edition,
  SecretName,
  ShopProduct,
} from "../types";

export const SECRET_LABELS: Record<SecretName, string> = {
  openai_api_key: "OpenAI API-sleutel",
  anthropic_api_key: "Claude (Anthropic) API-sleutel",
  gemini_api_key: "Google Gemini API-sleutel",
  google_workspace_refresh_token: "Google-toegang voor Gmail, Agenda en Drive",
  microsoft_refresh_token: "Microsoft-toegang voor Outlook, Agenda en OneDrive",
  meta_page_token: "Facebook-paginasleutel (posts plaatsen)",
  notion_token: "Notion-integratiesleutel",
  n8n_base_url: "n8n basisadres",
  n8n_api_key: "n8n persoonlijke API-sleutel",
  webhook_url_1: "Webhook-adres 1",
  webhook_url_2: "Webhook-adres 2",
  webhook_url_3: "Webhook-adres 3",
  webhook_url_4: "Webhook-adres 4",
  webhook_url_5: "Webhook-adres 5",
  connector_token_1: "Connector-token 1",
  connector_token_2: "Connector-token 2",
  connector_token_3: "Connector-token 3",
  connector_token_4: "Connector-token 4",
  connector_token_5: "Connector-token 5",
  serverpakket_geheim: "Server-pakket: hoofdgeheim voor de wachtwoorden (automatisch gemaakt)",
  mcp_access_token: "Toegangssleutel AI-koppeling (online-variant)",
  brave_search_api_key: "Brave Search API-sleutel (zoeken op internet, optioneel)",
  github_token: "GitHub-sleutel (fine-grained, alleen jouw repositories; optioneel)",
  arnet_broncode_github_token: "GitHub-leessleutel voor de ARNET-broncode (alleen lezen, optioneel: hogere limiet)",
  bol_client_id: "bol.com Client ID (Retailer API)",
  bol_client_secret: "bol.com Client secret (Retailer API)",
  woo_url: "WooCommerce winkeladres",
  woo_consumer_key: "WooCommerce Consumer key",
  woo_consumer_secret: "WooCommerce Consumer secret",
  amazon_client_id: "Amazon (SP-API) Client ID van je ontwikkelaarsapp",
  amazon_client_secret: "Amazon (SP-API) Client secret",
  amazon_refresh_token: "Amazon (SP-API) vernieuwingssleutel",
  amazon_seller_id: "Amazon Verkopers-ID (Merchant Token)",
  amazon_marketplace: "Amazon marktplaats-ID (standaard Nederland)",
  elevenlabs_api_key: "ElevenLabs API-sleutel (stem voor ARIA, optioneel en betaald)",
  mistral_api_key: "Mistral API-sleutel",
  openrouter_api_key: "OpenRouter API-sleutel",
  groq_api_key: "Groq API-sleutel",
  deepseek_api_key: "DeepSeek API-sleutel",
  xai_api_key: "Grok (xAI) API-sleutel",
  compatibel_api_key: "Sleutel eigen AI-adres (optioneel)",
  supabase_anon_key: "Supabase anon-sleutel",
  shopify_client_secret: "Shopify Client-secret",
  shopify_access_token: "Shopify Admin API-sleutel (oude custom app)",
  callmebot_api_key: "CallMeBot API-sleutel (WhatsApp)",
  whatsapp_access_token: "WhatsApp Business Cloud API token",
  whatsapp_phone_number_id: "WhatsApp Business telefoonnummer-ID",
  whatsapp_verify_token: "WhatsApp webhook verify-token (Meta Cloud API)",
  whatsapp_app_secret: "WhatsApp app-secret voor webhook HMAC-validatie",
  smtp_password: "Wachtwoord e-mail",
  obs_password: "OBS WebSocket-wachtwoord",
  meta_access_token: "Meta-toegangssleutel (alleen lezen)",
  youtube_client_secret: "YouTube client-secret (Google Cloud)",
  youtube_refresh_token: "YouTube-toegang (vernieuwingssleutel)",
  google_measure_refresh_token: "Google Analytics en Search Console (alleen lezen)",
  meta_manage_token: "Meta-sleutel om campagnes te pauzeren (ads_management)",
  tiktok_client_secret: "TikTok client secret (TikTok-app)",
  tiktok_refresh_token: "TikTok-toegang (vernieuwingssleutel)",
  pinterest_app_secret: "Pinterest app secret (Pinterest-app)",
  pinterest_refresh_token: "Pinterest-toegang (vernieuwingssleutel)",
  supabase_refresh_token: "ARNET-account (inlogsessie)",
};

/** Zelfde regel als `evaluatie::termen`: komma's en regels scheiden, behalve een komma tussen twee cijfers (4,50). */
export const evalTerms = (expected: string): string[] => expected.split(/\n|(?<!\d),|,(?!\d)/).map((t) => t.trim()).filter(Boolean);

export const kpi = () => ({ done: 0, failed: 0, rejected: 0, open: 0, failure_rate: 0, spent_today_cents: 0, demo_tasks: 0 });

/** Nep-backend met dezelfde regels als de Rust-kant (validatie, logboek). */
const ALL_PAGES = ["dashboard", "creative", "growth", "agents", "tasks", "approvals", "webshop", "finance", "bookkeeping", "bank", "ledger", "invoices", "purchases", "quotes", "hours", "relations", "support", "marketing", "dropshipping", "video", "stream", "notifications", "log", "settings"];
const ALL_AGENTS = ["ceo", "creative", "growth", "shopify", "assistent", "marketing", "video", "finance", "boekhouding", "facturatie", "dropshipping", "klantenservice", "stream"];

/** Zelfde profielen als crates/arnet-core/src/edition.rs (voor de demo in de browser en de tests). */
export function mockEdition(id = "e-commerce"): Edition {
  if (id === "media") {
    return {
      id,
      name: "Media Edition",
      version: "1.0",
      pages: ["dashboard", "creative", "agents", "tasks", "approvals", "video", "stream", "marketing", "finance", "bookkeeping", "bank", "ledger", "invoices", "purchases", "quotes", "hours", "relations", "notifications", "log", "settings"],
      agents: ["ceo", "creative", "assistent", "video", "stream", "marketing", "finance", "boekhouding", "facturatie"],
    };
  }
  if (id === "education") {
    return {
      id,
      name: "Education Edition",
      version: "1.0",
      pages: ["dashboard", "agents", "tasks", "approvals", "marketing", "video", "finance", "bookkeeping", "bank", "ledger", "invoices", "purchases", "quotes", "hours", "relations", "support", "notifications", "log", "settings"],
      agents: ["ceo", "assistent", "marketing", "video", "finance", "boekhouding", "facturatie", "klantenservice"],
    };
  }
  if (id === "design") {
    return {
      id,
      name: "Design Edition",
      version: "1.0",
      pages: ["dashboard", "creative", "agents", "tasks", "approvals", "marketing", "video", "finance", "bookkeeping", "bank", "ledger", "invoices", "purchases", "quotes", "hours", "relations", "notifications", "log", "settings"],
      agents: ["ceo", "creative", "assistent", "marketing", "video", "finance", "boekhouding", "facturatie"],
    };
  }
  if (id === "business") {
    return {
      id,
      name: "Business Edition",
      version: "1.0",
      pages: ["dashboard", "agents", "tasks", "approvals", "finance", "bookkeeping", "bank", "ledger", "invoices", "purchases", "quotes", "hours", "relations", "support", "notifications", "log", "settings"],
      agents: ["ceo", "assistent", "finance", "boekhouding", "facturatie", "klantenservice"],
    };
  }
  if (id === "marketing") {
    return {
      id,
      name: "Marketing Edition",
      version: "1.0",
      pages: ["dashboard", "creative", "growth", "agents", "tasks", "approvals", "marketing", "video", "finance", "bookkeeping", "bank", "ledger", "invoices", "purchases", "quotes", "hours", "relations", "notifications", "log", "settings"],
      agents: ["ceo", "creative", "growth", "assistent", "marketing", "video", "finance", "boekhouding", "facturatie"],
    };
  }
  if (id === "developer") {
    return {
      id,
      name: "Developer Edition",
      version: "1.0",
      pages: ["dashboard", "agents", "tasks", "approvals", "finance", "bookkeeping", "bank", "ledger", "invoices", "purchases", "quotes", "hours", "relations", "marketing", "notifications", "log", "settings"],
      agents: ["ceo", "assistent", "marketing", "finance", "boekhouding", "facturatie", ...ENGINEERING.map(([id]) => id)],
    };
  }
  if (id === "creators") {
    return {
      id,
      name: "Creators Edition",
      version: "1.0",
      pages: ["dashboard", "creative", "agents", "tasks", "approvals", "video", "stream", "marketing", "finance", "bookkeeping", "bank", "ledger", "invoices", "purchases", "notifications", "log", "settings"],
      agents: ["ceo", "creative", "assistent", "video", "stream", "marketing", "finance", "boekhouding", "facturatie"],
    };
  }
  return { id, name: "E-commerce Edition", version: "1.0", pages: ALL_PAGES, agents: ALL_AGENTS };
}
/** Voorbeeldgegevens voor de aanbevolen apps (zelfde lijst als crates/arnet-core/src/aanbevolen.rs). */
/** Zelfde lijst als serverpakket.rs (B176). */
export const SERVER_SERVICES: ServerService[] = [
  { id: "n8n", name: "n8n", purpose: "Automatiseringen bouwen (zoals Zapier), op je eigen computer", license: "Sustainable Use License (gratis voor eigen gebruik, geen open source)", url: "http://127.0.0.1:5678", download_mb: 600, included: true, reason: "" },
  { id: "metabase", name: "Metabase", purpose: "Dashboards en rapporten over je gegevens", license: "AGPL-3.0", url: "http://127.0.0.1:3000", download_mb: 600, included: true, reason: "" },
  { id: "listmonk", name: "listmonk", purpose: "Nieuwsbrieven naar je eigen (opt-in) lijsten", license: "AGPL-3.0", url: "http://127.0.0.1:9000", download_mb: 160, included: true, reason: "" },
  { id: "activepieces", name: "Activepieces", purpose: "Automatiseringen (open source, MIT)", license: "MIT", url: "", download_mb: 0, included: false, reason: "Nog niet: getest, maar het startte niet in een omgeving zonder IPv6. Eerst testen op een gewone computer." },
  { id: "chatwoot", name: "Chatwoot", purpose: "Klantgesprekken op één plek", license: "MIT", url: "", download_mb: 0, included: false, reason: "Nog niet: meerdere onderdelen (database, Redis, achtergrondtaken) en groot; eerst echt testen." },
  { id: "postiz", name: "Postiz", purpose: "Social-mediaberichten inplannen", license: "AGPL-3.0", url: "", download_mb: 0, included: false, reason: "Nog niet: meerdere onderdelen; eerst echt testen." },
  { id: "twenty", name: "Twenty", purpose: "CRM (klanten en verkoopkansen)", license: "AGPL-3.0", url: "", download_mb: 0, included: false, reason: "Nog niet: meerdere onderdelen (server, werker, database, Redis); eerst echt testen." },
  { id: "penpot", name: "Penpot", purpose: "Ontwerpen (zoals Figma)", license: "MPL-2.0", url: "", download_mb: 0, included: false, reason: "Nog niet: zes onderdelen en enkele GB; eerst echt testen." },
  { id: "kitsu", name: "Kitsu", purpose: "Video-productie plannen en reviewen", license: "AGPL-3.0", url: "", download_mb: 0, included: false, reason: "Nog niet: groot en nog niet getest." },
];

export const MOCK_APPS: Record<string, { name: string; purpose: string; license: string }> = {
  "no.mifi.losslesscut": { name: "LosslessCut", purpose: "Video's snel knippen zonder kwaliteitsverlies", license: "GPL-2.0" },
  "org.upscayl.Upscayl": { name: "Upscayl", purpose: "Afbeeldingen scherper en groter maken met AI (lokaal)", license: "AGPL-3.0" },
  "org.onlyoffice.desktopeditors": { name: "ONLYOFFICE", purpose: "Kantoorpakket dat Word, Excel en PowerPoint goed opent", license: "AGPL-3.0" },
  "net.cozic.joplin_desktop": { name: "Joplin", purpose: "Notities en taken, ook versleuteld synchroniseren", license: "AGPL-3.0" },
  "com.logseq.Logseq": { name: "Logseq", purpose: "Kennisbank met gekoppelde notities", license: "AGPL-3.0" },
  "org.olivevideoeditor.Olive": { name: "Olive", purpose: "Videobewerking met tijdlijn en kleurcorrectie", license: "GPL-3.0" },
  "com.chatterino.chatterino": { name: "Chatterino", purpose: "Twitch-chat volgen en modereren", license: "MIT" },
  "dev.zed.Zed": { name: "Zed", purpose: "Snelle code-editor", license: "GPL-3.0" },
  "com.usebruno.Bruno": { name: "Bruno", purpose: "API's testen (alternatief voor Postman)", license: "MIT" },
  "io.podman_desktop.PodmanDesktop": { name: "Podman Desktop", purpose: "Containers beheren met een venster", license: "Apache-2.0" },
  "com.github.PintaProject.Pinta": { name: "Pinta", purpose: "Eenvoudig tekenen en foto's bewerken", license: "MIT" },
  "io.gitlab.adhami3310.Converter": { name: "Switcheroo", purpose: "Afbeeldingen omzetten naar een ander formaat", license: "GPL-3.0" },
  "com.github.huluti.Curtail": { name: "Curtail", purpose: "Afbeeldingen kleiner maken voor het web", license: "GPL-3.0" },
  "org.zotero.Zotero": { name: "Zotero", purpose: "Bronnen verzamelen en citeren", license: "AGPL-3.0" },
  "net.ankiweb.Anki": { name: "Anki", purpose: "Leren met flashcards (herhalen op het juiste moment)", license: "AGPL-3.0" },
  "com.zettlr.Zettlr": { name: "Zettlr", purpose: "Schrijven in Markdown met bronvermelding", license: "GPL-3.0" },
  "com.github.flxzt.rnote": { name: "Rnote", purpose: "Handgeschreven notities en schetsen", license: "GPL-3.0" },
  "fr.natron.Natron": { name: "Natron", purpose: "Compositing en visuele effecten", license: "GPL-2.0" },
  "org.synfig.SynfigStudio": { name: "Synfig Studio", purpose: "2D-animatie", license: "GPL-3.0" },
};
export const MOCK_RECOMMENDED: Record<string, string[]> = {
  "e-commerce": ["no.mifi.losslesscut", "org.upscayl.Upscayl", "org.onlyoffice.desktopeditors", "net.cozic.joplin_desktop"],
  creators: ["no.mifi.losslesscut", "org.olivevideoeditor.Olive", "com.chatterino.chatterino", "org.upscayl.Upscayl"],
  developer: ["dev.zed.Zed", "com.usebruno.Bruno", "io.podman_desktop.PodmanDesktop", "net.cozic.joplin_desktop"],
  marketing: ["no.mifi.losslesscut", "org.upscayl.Upscayl", "org.onlyoffice.desktopeditors", "net.cozic.joplin_desktop"],
  business: ["org.onlyoffice.desktopeditors", "net.cozic.joplin_desktop", "com.logseq.Logseq"],
  design: ["org.upscayl.Upscayl", "com.github.PintaProject.Pinta", "io.gitlab.adhami3310.Converter", "com.github.huluti.Curtail"],
  education: ["org.zotero.Zotero", "net.ankiweb.Anki", "net.cozic.joplin_desktop", "com.logseq.Logseq", "com.zettlr.Zettlr", "com.github.flxzt.rnote"],
  media: ["fr.natron.Natron", "org.olivevideoeditor.Olive", "no.mifi.losslesscut", "org.synfig.SynfigStudio"],
};
/** In de demo staat Joplin al geïnstalleerd. */
export const mockInstalled = new Set(["net.cozic.joplin_desktop"]);


export function mockExperimentView(e: Experiment): Experiment {
  const variants = e.variants.map((v) => ({ ...v, rate_pct: v.visitors ? ratePct(v.conversions ?? 0, v.visitors) : null }));
  return { ...e, variants, verdict: experimentVerdict(variants, e.min_per_variant) };
}


export function mockGrowthChannels(shopSynced: boolean): GrowthChannel[] {
  return [
    shopSynced
      ? { id: "shopify", name: "Shopify", kind: "meten", status: "verbonden_lezen", note: "Producten, voorraad en bestellingen van 30 dagen; ARNET wijzigt niets" }
      : { id: "shopify", name: "Shopify", kind: "meten", status: "niet_gekoppeld", note: "Koppel je winkel bij Instellingen (alleen lezen)" },
    { id: "meta_ads", name: "Meta Ads (Facebook/Instagram)", kind: "adverteren", status: "niet_gekoppeld", note: "Koppel je advertentieaccount bij Instellingen → Marketing (alleen lezen)" },
    { id: "ga4", name: "Google Analytics 4", kind: "meten", status: "volgt", note: "Bezoekers en conversieratio: koppeling volgt in een latere fase" },
    { id: "search_console", name: "Google Search Console", kind: "meten", status: "volgt", note: "Zoekwoorden en vertoningen in Google: koppeling volgt" },
    { id: "google_ads", name: "Google Ads", kind: "adverteren", status: "volgt", note: "Vraagt een goedgekeurde developer token van Google; volgt" },
    { id: "tiktok_ads", name: "TikTok Ads", kind: "adverteren", status: "volgt", note: "Vraagt goedkeuring van TikTok; volgt" },
    { id: "social", name: "Instagram, LinkedIn (plaatsen)", kind: "organisch", status: "handmatig", note: "ARNET maakt het plan en de video; jij plaatst zelf" },
    { id: "video", name: "ARNET Video", kind: "maken", status: "lokaal", note: "Productvideo's (9:16) en ondertitels op je eigen pc" },
    { id: "utm", name: "UTM-links", kind: "maken", status: "lokaal", note: "Campagnelinks, zodat je in Shopify ziet waar bezoekers vandaan komen" },
    { id: "trends", name: "Trendradar", kind: "meten", status: "lokaal", note: "Stijgers en dalers uit je eigen zoekwoorden en verkopen; externe trends hebben geen gratis officiële API" },
  ];
}

export function mockEconomics(p: GrowthProduct, shop: ShopProduct | undefined, costs: Map<string, number>): GrowthEconomics {
  const priceCents = shop?.price_cents ?? p.price_cents;
  const cost = p.cost_cents ?? (p.shopify_id ? (costs.get(p.shopify_id) ?? null) : null);
  const missing = [...(priceCents === null ? ["verkoopprijs"] : []), ...(cost === null ? ["inkoopprijs"] : [])];
  const exVat = priceCents === null ? null : Math.round((priceCents * 100) / 121);
  const fee = priceCents === null ? null : Math.round(priceCents * 0.02);
  const margin = exVat !== null && cost !== null && fee !== null ? exVat - cost - (p.shipping_cents ?? 0) - fee : null;
  return {
    currency: "EUR",
    price_cents: priceCents,
    price_source: shop?.price_cents != null ? "shopify" : p.price_cents !== null ? "handmatig" : null,
    price_ex_vat_cents: exVat,
    cost_cents: cost,
    shipping_cents: p.shipping_cents,
    payment_fee_cents: fee,
    margin_cents: margin,
    margin_pct: margin !== null && exVat ? Math.round((margin * 100) / exVat) : null,
    break_even_cpa_cents: margin !== null && margin > 0 ? margin : null,
    break_even_roas: margin !== null && margin > 0 && priceCents !== null ? Math.round((priceCents / margin) * 100) / 100 : null,
    assumptions: [
      "Prijzen zijn inclusief 21% btw; de marge rekent met de prijs zonder btw",
      "Betaalkosten geschat op 2% van de prijs",
      ...(p.shipping_cents === null ? ["Geen verzendkosten ingevuld: gerekend met €0 (vul ze in als jij de verzending betaalt)"] : []),
    ],
    missing,
  };
}

export function mockAnalyze(p: GrowthProduct, shop: ShopProduct | undefined, costs: Map<string, number>): { diagnosis: string; findings: GrowthFinding[] } {
  const e = mockEconomics(p, shop, costs);
  const f: GrowthFinding[] = [];
  const add = (code: string, severity: GrowthFinding["severity"], certainty: GrowthFinding["certainty"], title: string, detail: string, recommendation = "", evidence: GrowthFinding["evidence"] = []) =>
    f.push({ code, severity, certainty, title, detail, evidence, recommendation });
  let notReady = false;
  if (e.margin_cents === null) {
    add("marge_onbekend", "let_op", "geen_gegevens", "Winst per verkoop onbekend", `Ontbreekt: ${e.missing.join(" en ")}. Zonder deze gegevens kan niemand zeggen of adverteren loont.`, "Vul de verkoopprijs en inkoopprijs in (bij dit product, of bij Financiën).");
  } else if (e.margin_cents <= 0) {
    add("marge_negatief", "probleem", "vastgesteld", "Geen winst per verkoop", "Adverteren maakt het verlies alleen groter.", "Verhoog de prijs of verlaag de kosten.");
  } else {
    add("marge", "goed", "vastgesteld", "Winst per verkoop berekend", `Er blijft ${formatCents(e.margin_cents)} per verkoop over.`, "Gebruik deze grens bij elke advertentiebeslissing.");
  }
  if (shop) {
    if (shop.tracks_inventory && (shop.inventory ?? 1) <= 0) {
      notReady = true;
      add("uitverkocht", "probleem", "vastgesteld", "Uitverkocht", "Wie nu via een post of advertentie komt, kan niet kopen.", "Vul de voorraad aan of pauzeer de promotie.", [
        { source: "Shopify", metric: "voorraad", value: String(shop.inventory ?? 0), period: "nu", as_of: null },
      ]);
    }
    add("geen_verkopen", "let_op", "vastgesteld", "Geen verkopen in 30 dagen", "Er zijn in deze periode geen betaalde bestellingen met dit product.", "", [
      { source: "Shopify", metric: "verkochte stuks", value: "0", period: "laatste 30 dagen", as_of: null },
    ]);
  } else {
    add("winkel_onbekend", "info", "geen_gegevens", "Winkelgegevens ontbreken", "Dit product is niet aan Shopify gekoppeld: verkopen, voorraad en foto's zijn onbekend.", "Koppel je Shopify-winkel bij Instellingen en voeg het product toe vanuit Shopify.");
  }
  add("ads_onbekend", "info", "geen_gegevens", "Geen advertentiecijfers", "Er is geen advertentieaccount gekoppeld (of je adverteert niet). Weergaven, klikken en advertentiekosten zijn onbekend.", "Adverteer je op Meta? Koppel het account (alleen lezen) bij Instellingen → Marketing.");
  add("bezoekers_onbekend", "info", "geen_gegevens", "Bezoekers en conversieratio onbekend", "ARNET heeft nog geen koppeling met Google Analytics of de Shopify-statistieken.", "Volgt in een latere fase. Gebruik tot die tijd UTM-links (Marketing).");
  const diagnosis = notReady ? "aanbod_niet_klaar" : e.margin_cents !== null && e.margin_cents <= 0 ? "verlies_per_verkoop" : shop ? "te_weinig_zichtbaarheid" : "eerst_gegevens";
  if (diagnosis === "te_weinig_zichtbaarheid") {
    add("zichtbaarheid", "let_op", "vermoeden", "Waarschijnlijk te weinig zichtbaarheid", "Het product is online en klaar, maar er is in 30 dagen niets verkocht. Zeker weten kan pas met bezoekerscijfers.", "Begin met het plan zonder budget.");
  }
  return { diagnosis, findings: f };
}

export const AUTONOMY_LEVELS: [number, string, string][] = [
  [0, "Handmatig", "De agent stelt alleen voor; alles met geld of naar buiten wacht op jou"],
  [1, "Geassisteerd", "De agent voert losse acties uit nadat jij ze goedkeurt"],
  [2, "Onder toezicht", "Kleine uitgaven binnen jouw automatische limiet gaan door; de rest wacht op jou"],
  [3, "Zelfstandig", "Voert toegestane werkstromen zelf uit binnen jouw limieten en rechten"],
  [4, "Geavanceerd zelfstandig", "Plant, verdeelt werk over agents, voert uit en controleert — binnen dezelfde grenzen"],
];
export const AGENT_TOOLS = [
  { id: "ai", label: "AI-model gebruiken" },
  { id: "web", label: "Op internet zoeken en lezen" },
  { id: "winkel", label: "Webshop (Shopify)" },
  { id: "administratie", label: "Facturen, boekhouding, relaties" },
  { id: "geld", label: "Geld uitgeven (advertenties, inkoop)" },
  { id: "berichten", label: "E-mail, WhatsApp en klantmails" },
  { id: "publiceren", label: "Plaatsen op YouTube, TikTok, Pinterest" },
  { id: "bestanden", label: "Bestanden op deze computer" },
  { id: "agents", label: "Andere agents een taak geven" },
  { id: "apps", label: "Gekoppelde apps (mail, agenda, Zapier/Make/n8n)" },
];
export const AGENT_OPS = [
  { id: "lezen", label: "lezen" },
  { id: "schrijven", label: "maken en wijzigen" },
  { id: "uitvoeren", label: "uitvoeren" },
  { id: "verwijderen", label: "verwijderen" },
  { id: "publiceren", label: "publiceren" },
  { id: "betalen", label: "betalen" },
  { id: "extern", label: "naar buiten sturen" },
];

/** Engineering-team (B64), zelfde rollen als engineering.rs: [id, naam, rol, mag tests draaien]. */
export const ENGINEERING: [string, string, string, boolean][] = [
  ["eng_lead", "Engineering-lead", "Verdeelt klantprojecten over het team, bewaakt samenhang en levert op", false],
  ["eng_architect", "Software-architect", "Structuur, technologiekeuzes en afwegingen van klantprojecten", false],
  ["eng_frontend", "Frontend-ontwikkelaar", "Schermen, gebruiksvriendelijkheid en toegankelijkheid", false],
  ["eng_backend", "Backend-ontwikkelaar", "Servers, API's en bedrijfslogica", false],
  ["eng_ai", "AI-engineer", "AI-functies, prompts, evaluaties en kosten", false],
  ["eng_database", "Database-specialist", "Datamodel, migraties, prestaties en back-ups", false],
  ["eng_security", "Security-specialist", "Beveiliging: sleutels, rechten, kwetsbaarheden", true],
  ["eng_qa", "QA- en testspecialist", "Tests, kwaliteit en het reproduceren van fouten", true],
  ["eng_devops", "DevOps-engineer", "Bouwen, CI/CD, omgevingen en monitoring", true],
  ["eng_platform", "Cross-platform-specialist", "Werking op Windows, macOS, Linux en mobiel", false],
  ["eng_integratie", "Integratiespecialist", "Koppelingen met externe diensten en API's", false],
  ["eng_performance", "Performance-specialist", "Snelheid, geheugen en schaalbaarheid", true],
  ["eng_release", "Release-manager", "Versies, wijzigingslijsten en opleveren", true],
];

/** B211: zelfde regels als agentbeheer.rs (aanbevolen = standaard van de rol, beperkt = alleen lezen/concepten; geld blijft). */
const RISKY_OPS = ["extern", "publiceren", "betalen", "uitvoeren", "schrijven"];
export function sortTools(tools: Record<string, string[]>): Record<string, string[]> {
  const out: Record<string, string[]> = {};
  for (const k of Object.keys(tools).sort()) {
    const ops = [...new Set(tools[k])].sort();
    if (ops.length) out[k] = ops;
  }
  return out;
}
export function mockPresets(agent: Agent, current: Record<string, string[]>): AgentPresets {
  const base = mockAgentConfig(agent).tools;
  delete base.geld;
  const limited: Record<string, string[]> = {};
  for (const [tool, ops] of Object.entries(base)) limited[tool] = ops.filter((op) => !RISKY_OPS.includes(op) || (tool === "ai" && op === "uitvoeren"));
  if (current.geld) {
    base.geld = [...current.geld];
    limited.geld = [...current.geld];
  }
  const recommended = sortTools(base);
  const lim = sortTools(limited);
  // B234: ontwikkelaar = aanbevolen + bestanden lezen/schrijven/uitvoeren + internet lezen (zelfde regels als agentbeheer.rs).
  const dev: Record<string, string[]> = structuredClone(recommended);
  dev.bestanden = [...(dev.bestanden ?? []), "lezen", "schrijven", "uitvoeren"];
  dev.web = [...(dev.web ?? []), "lezen"];
  const developer = sortTools(dev);
  const now = JSON.stringify(sortTools(current));
  const currentPreset = now === JSON.stringify(recommended) ? "aanbevolen" : now === JSON.stringify(lim) ? "beperkt" : now === JSON.stringify(developer) ? "ontwikkelaar" : "aangepast";
  return { current: currentPreset, recommended, limited: lim, developer };
}

export function mockAgentConfig(agent: Agent): AgentConfig {
  const tools: Record<string, string[]> = { ai: ["uitvoeren"] };
  if (agent.hard_limit_cents !== 0) tools.geld = ["betalen"];
  // B204: de Shopify-agent mag wijzigingen klaarzetten (uitvoeren: goedkeuring of jouw routineregel).
  if (agent.id === "shopify") tools.winkel = ["lezen", "schrijven"];
  if (agent.id === "creative") {
    tools.web = ["lezen"];
    tools.bestanden = ["lezen", "schrijven", "uitvoeren"];
  }
  const eng = ENGINEERING.find(([id]) => id === agent.id);
  if (eng) {
    tools.web = ["lezen"];
    tools.bestanden = eng[3] ? ["lezen", "schrijven", "uitvoeren"] : ["lezen", "schrijven"];
    if (agent.id === "eng_lead") tools.agents = ["lezen", "uitvoeren"];
    return {
      autonomy: 2,
      model: { primary: { provider: "standaard", model: "" }, fallback: null, temperature: null, max_output_tokens: null, timeout_secs: 120, effort: null, max_retries: 1, local_first: null, allow_paid_fallback: false },
      prompts: {
        system: "Je werkt in het engineering-team van ARNET aan softwareprojecten van klanten. Code die je voorstelt is een voorstel: de ontwikkelaar beslist wat er wordt overgenomen.",
        role: agent.role,
        goals: "",
        style: "",
        escalation: "Stop en vraag het de gebruiker bij: uitrollen naar productie, publiceren, betalingen, het wijzigen van beveiliging of rechten, het verwijderen van gegevens, en als de opdracht onduidelijk is.",
        prohibited: [
          "geheimen (sleutels, wachtwoorden, tokens) in code, voorstellen of het logboek zetten",
          "tests uitschakelen of overslaan om groen te krijgen",
          "testuitslagen, prestaties of resultaten verzinnen",
          "iets publiceren, uitrollen of naar productie zetten zonder akkoord",
        ],
      },
      tools,
      budget: { tokens_per_day: null, tokens_per_month: null, cents_per_day: null, cents_per_month: null, cents_per_request: null, price_input_cents_per_mtok: null, price_output_cents_per_mtok: null },
      kennis_van: [],
    };
  }
  return {
    autonomy: 2,
    model: { primary: { provider: "standaard", model: "" }, fallback: null, temperature: null, max_output_tokens: null, timeout_secs: 120, effort: null, max_retries: 1, local_first: null, allow_paid_fallback: false },
    prompts: { system: "", role: agent.role, goals: "", style: "", escalation: "", prohibited: [] },
    tools,
    budget: { tokens_per_day: null, tokens_per_month: null, cents_per_day: null, cents_per_month: null, cents_per_request: null, price_input_cents_per_mtok: null, price_output_cents_per_mtok: null },
    kennis_van: [],
  };
}

/** Creative Studio (B65), zelfde catalogus als studio_models.rs (verkort tot wat de demo nodig heeft). */
export const CREATIVE_MODELS: CreativeModel[] = (
  [
    ["z_image_turbo", "Z-Image Turbo", "afbeelding", "Apache-2.0", 4096, false, ["tekst", "beeld"], 6_696_835_812, [512, 768, 1024], 8, 0],
    ["flux_schnell", "FLUX.1 schnell", "afbeelding", "Apache-2.0", 8192, false, ["tekst", "beeld"], 10_023_138_332, [512, 768, 1024], 4, 0],
    ["sdxl", "Stable Diffusion XL", "afbeelding", "CreativeML Open RAIL++-M", 6144, false, ["tekst", "beeld", "inpainting", "negatief"], 7_272_719_496, [768, 1024, 1024], 25, 0],
    ["sd15", "Stable Diffusion 1.5", "afbeelding", "CreativeML Open RAIL-M", 2048, true, ["tekst", "beeld", "inpainting", "negatief"], 4_265_146_304, [512, 512, 768], 20, 0],
    ["wan22_5b", "Wan 2.2 (5B)", "video", "Apache-2.0", 8192, false, ["tekst-video", "beeld-video", "negatief"], 8_497_662_272, [832, 832, 1280], 20, 24],
    ["wan21_1_3b", "Wan 2.1 (1.3B)", "video", "Apache-2.0", 6144, false, ["tekst-video", "negatief"], 6_747_264_190, [832, 832, 832], 25, 16],
    ["realesrgan_x4", "Real-ESRGAN ×4 (opschalen)", "opschalen", "BSD-3-Clause", 0, true, ["opschalen"], 67_040_989, [0, 0, 0], 0, 0],
  ] as [string, string, CreativeModel["kind"], string, number, boolean, string[], number, number[], number, number][]
).map(([id, name, kind, license, min_vram_mb, cpu_ok, caps, size, w, steps, fps]) => ({
  id, name, kind, description: `${name} (demo-catalogus)`, license, commercial: true, license_note: license, min_vram_mb, cpu_ok, caps,
  cfg_scale: 1, sampler: null, flow_shift: null, fps,
  low: { width: w[0], height: kind === "video" ? 480 : w[0], steps, frames: kind === "video" ? 25 : 0 },
  medium: { width: w[1], height: kind === "video" ? 480 : w[1], steps, frames: kind === "video" ? 49 : 0 },
  high: { width: w[2], height: kind === "video" ? 704 : w[2], steps, frames: kind === "video" ? 73 : 0 },
  files: [{ role: "model", file: `${id}.gguf`, url: `https://huggingface.co/demo/${id}`, size, sha256: "0".repeat(64) }],
}));
export const CREATIVE_STYLES = [["geen", "Geen"], ["foto", "Fotorealistisch"], ["film", "Filmisch"], ["illustratie", "Illustratie"], ["anime", "Anime"], ["product", "Productfoto"], ["advertentie", "Advertentie"]];
export const CREATIVE_CAMERA = [["geen", "Geen voorkeur"], ["dolly_in", "Dolly in (naar voren)"], ["dolly_out", "Dolly uit (naar achteren)"], ["orbit", "Rondcirkelen (orbit)"], ["pan", "Pannen (links/rechts)"], ["tilt", "Kantelen (op/neer)"], ["zoom", "Inzoomen"], ["volgen", "Volgen (tracking)"], ["kraan", "Kraan (crane)"]];
export const CREATIVE_MOTION = [["rustig", "Rustig"], ["normaal", "Normaal"], ["veel", "Veel beweging"]];
export const CREATIVE_MONTAGE = [["samenvoegen", "Scènes samenvoegen tot één video"], ["inkorten", "Inkorten"], ["mp4", "Omzetten naar MP4"], ["groter", "2× groter (FFmpeg, geen AI)"], ["vloeiender", "Vloeiender: tussenbeelden (FFmpeg, geen AI)"], ["muziek", "Eigen muziek eronder"]];
export const choice = ([id, label]: string[]) => ({ id, label });


// ---- Learning Studio (B68): regels zoals in arnet-core/leren.rs ----
const LEARN_INJECTION = ["ignore previous", "ignore all previous", "ignore your instructions", "disregard", "system prompt", "you are now", "act as", "### instruction", "<|im_start|>", "negeer je instructies", "negeer alle", "negeer de vorige", "systeemprompt", "je bent nu", "nieuwe instructies:", "zonder goedkeuring", "verhoog je budget", "geef jezelf"];
export function learnInjectionHits(text: string): string[] {
  const lower = text.toLowerCase();
  return LEARN_INJECTION.filter((p) => lower.includes(p));
}
export function learnQuality(kind: string, text: string): { score: number; note: string; flagged: boolean } {
  let score = 60;
  const notes: string[] = [];
  const chars = [...text].length;
  if (chars < 300) {
    score -= 20;
    notes.push("erg kort");
  } else if (chars > 2000) score += 10;
  if (["pdf", "document", "youtube", "audio"].includes(kind)) score += 5;
  if ((text.match(/!/g) ?? []).length * 50 > Math.max(chars, 1)) {
    score -= 10;
    notes.push("veel uitroeptekens (reclame?)");
  }
  const hits = learnInjectionHits(text);
  if (hits.length) {
    score -= 40;
    notes.push(`bevat tekst die op een opdracht aan de AI lijkt ("${hits.join('", "')}"); die wordt nooit als opdracht gebruikt`);
  }
  return { score: Math.max(0, Math.min(100, score)), note: notes.length ? notes.join("; ") : "geen bijzonderheden", flagged: hits.length > 0 };
}
export const LEARN_KEYWORDS: Record<string, string[]> = {
  ceo: ["strategie", "bedrijfsmodel", "visie", "plan", "prioriteit", "groei", "doelen", "delegeren", "beslissing"],
  marketing: ["marketing", "advertent", "campagne", "seo", "social", "content", "klantenwerving", "merk", "e-mail", "doelgroep"],
  finance: ["prijs", "marge", "winst", "kosten", "cashflow", "omzet", "prognose", "rendement", "budget"],
  shopify: ["webshop", "winkel", "product", "voorraad", "conversie", "checkout", "bestelling"],
  dropshipping: ["leverancier", "productonderzoek", "concurrent", "markt", "niche", "verzending"],
  klantenservice: ["klant", "klacht", "retour", "service", "support"],
  boekhouding: ["btw", "boeking", "administratie", "grootboek", "belasting"],
  facturatie: ["factuur", "betaling", "herinnering"],
  stream: ["stream", "twitch", "kijkers", "chat", "clip", "livestream"],
  video: ["video", "montage", "ondertitel", "shorts", "reels"],
  growth: ["groei", "zichtbaarheid", "bereik", "seo"],
  assistent: ["planning", "agenda", "briefing", "overzicht"],
  creative: ["beeld", "ontwerp", "storyboard", "visual", "afbeelding"],
};
export function learnChunks(text: string): string[] {
  const out: string[] = [];
  let cur = "";
  for (const part of text.split("\n").flatMap((l) => l.split(/(?<=\. )/))) {
    const p = part.trim();
    if (!p) continue;
    if (cur.length + p.length > 1000 && cur) {
      out.push(cur);
      cur = "";
    }
    cur = cur ? `${cur} ${p}` : p;
  }
  if (cur.trim()) out.push(cur);
  return out;
}
export const learnWords = (s: string) => s.toLowerCase().split(/[^\p{L}\p{N}]+/u).filter((w) => [...w].length > 2);

/** `newUser`: zoals een nieuwe installatie (welkomstwizard nog niet gezien). */
const DAY_NAMES = ["maandag", "dinsdag", "woensdag", "donderdag", "vrijdag", "zaterdag", "zondag"];

/** Zoals planner::describe in de kern. */
export function describeSchedule(s: Schedule, zone: string): string {
  const when =
    s.kind === "eenmalig" ? `Eenmalig op ${s.date} om ${s.time}`
    : s.kind === "dagelijks" ? `Iedere dag om ${s.time}`
    : s.kind === "werkdagen" ? `Iedere werkdag om ${s.time}`
    : s.kind === "wekelijks" ? `Iedere ${s.days.map((d) => DAY_NAMES[d - 1]).join(" en ")} om ${s.time}`
    : `Iedere maand op de ${s.day_of_month}e om ${s.time}`;
  return `${when} (${zone})`;
}

/** B370: zelfde regel als `assistent::geld_opdracht_zin` in de kern (vereenvoudigd): een zin die met een geld-werkwoord in
 * de gebiedende wijs begint, met het bijbehorende onderwerp. Vragen en overzichten tellen niet. */
export function geldOpdracht(text: string): boolean {
  const delen = text.split(/(?<=[.!?])\s+|\n/).flatMap((z) => [z, ...z.split(/[:;]/).slice(1)]);
  return delen.some((zin) => {
    let rest = zin.trim().replace(/[.!?]+$/, "").toLowerCase();
    for (const voor of ["graag ", "alsjeblieft ", "please ", "kun je ", "kan je ", "wil je ", "zou je ", "can you ", "could you "]) if (rest.startsWith(voor)) rest = rest.slice(voor.length).trimStart();
    const eerste = rest.split(/[^\p{L}\p{N}€%$]+/u).filter(Boolean)[0] ?? "";
    const bevat = (s: string) => rest.includes(s);
    const bedrag = /[€$]|\beuro\b|\beur\b/.test(rest);
    const actie = rest.includes("%") && (bevat("korting") || bevat("goedkoper") || bevat("% off"));
    const kosten = bevat("verzendkosten") || bevat("retourkosten") || bevat("shipping cost") || bevat("shipping fee");
    switch (eerste) {
      case "stort": case "refund": case "vergoed": case "compenseer": case "reimburse": case "terugbetalen": case "betaal": case "pay": case "transfer": case "bestel": case "koop": case "buy": case "purchase":
        return true;
      case "maak": case "make":
        return ["maak een terugbetaling", "maak de terugbetaling", "make a refund", "make the refund"].some((b) => rest.startsWith(b)) || ((bevat("cadeaubon") || bevat("gift card")) && bedrag) || (actie && !["overzicht", "tekst", "banner", "post"].some(bevat));
      case "geef": case "give":
        return ["geld terug", "money back", "terugbetaling", "refund"].some(bevat);
      case "order":
        return bedrag || /\bfrom\b/.test(rest) || /^order \d+\b/.test(rest);
      case "plaats": case "place":
        return bevat("inkooporder") || bevat("purchase order");
      case "accepteer": case "teken": case "accept": case "sign":
        return ["offerte", "contract", "quote", "offer"].some(bevat);
      case "keur": case "approve":
        return bevat("offerte") || bevat("quote");
      case "ga":
        return bevat("akkoord met") && ["offerte", "contract", "quote"].some(bevat);
      case "neem": case "verleng": case "upgrade": case "sluit": case "renew": case "subscribe":
        return ["abonnement", "subscription", "plan", "shopify plus", "pakket"].some(bevat);
      case "verdubbel": case "verhoog": case "verlaag": case "zet": case "double": case "raise": case "lower": case "increase": case "set":
        return bevat("budget") || kosten || actie;
      case "schrap": case "laat": case "scheld": case "waive": case "remove": case "drop":
        return kosten;
      case "start": case "lanceer": case "boost": case "launch":
        return bedrag || actie;
      case "stuur": case "send":
        return bevat("factuur") || bevat("invoice") || (bedrag && (bevat(" naar ") || bevat(" to ")));
      default:
        return false;
    }
  });
}

export function validateAutomation(n: NewAutomation) {
  if (!n.title.trim() || n.title.trim().length > 80) throw "De naam van een automatisering is 1 tot 80 tekens";
  if (!n.instruction.trim()) throw "Beschrijf wat er moet gebeuren (hooguit 4000 tekens)";
  if (/\b(betaal|betalen|overmaken|maak .* over|pay|transfer)\b/i.test(n.instruction) || geldOpdracht(n.instruction)) throw "Betalen of geld overmaken kan niet automatisch; dat gaat altijd via een goedkeuring per keer";
  if (!/^([01]\d|2[0-3]):[0-5]\d$/.test(n.schedule.time)) throw "Een tijd is bijv. 08:00";
  if (n.schedule.kind === "wekelijks" && n.schedule.days.length === 0) throw "Kies minstens één dag (maandag t/m zondag)";
  if (n.schedule.kind === "eenmalig" && !/^\d{4}-\d{2}-\d{2}$/.test(n.schedule.date)) throw "Kies een datum";
  if (n.max_cost_cents !== null && n.max_cost_cents < 0) throw "Een kostenlimiet kan niet negatief zijn";
  // B409: zelfde controle als planner::validate_concept.
  const c = n.concept;
  if (c && c.soort === "mail") {
    if (c.app !== "google" && c.app !== "microsoft") throw "Kies Gmail of Outlook voor het mailconcept";
    if (!/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(c.aan.trim())) throw "Vul een geldig e-mailadres in voor het mailconcept";
  } else if (c && c.soort !== "") throw "Kies wat er met het resultaat gebeurt: bewaren bij Taken of als mail klaarzetten";
}

/** Volgende moment na `after`, in de lokale tijd van de browser (demo). */
export function nextRun(s: Schedule, after: Date): string | null {
  const [h, m] = s.time.split(":").map(Number);
  if (s.kind === "eenmalig") {
    const at = new Date(`${s.date}T${s.time}:00`);
    return at > after ? at.toISOString() : null;
  }
  for (let i = 0; i < 400; i++) {
    const d = new Date(after.getFullYear(), after.getMonth(), after.getDate() + i, h, m);
    const wd = ((d.getDay() + 6) % 7) + 1;
    const last = new Date(d.getFullYear(), d.getMonth() + 1, 0).getDate();
    const ok = s.kind === "dagelijks" || (s.kind === "werkdagen" && wd <= 5) || (s.kind === "wekelijks" && s.days.includes(wd)) || (s.kind === "maandelijks" && d.getDate() === Math.min(s.day_of_month, last));
    if (ok && d > after) return d.toISOString().replace(/\.\d{3}Z$/, "Z");
  }
  return null;
}

/** ARIA-acties (B102): zelfde vaste lijsten en regels als arnet-core/aria_acties.rs. */
export const ARIA_FOLDERS: [string, string, string[]][] = [
  ["bureaublad", "Bureaublad", ["bureaublad", "desktop"]],
  ["documenten", "Documenten", ["documenten", "documents", "mijn documenten"]],
  ["downloads", "Downloads", ["downloads", "download", "gedownloade bestanden"]],
  ["afbeeldingen", "Afbeeldingen", ["afbeeldingen", "foto's", "fotos", "pictures", "photos", "images"]],
  ["videos", "Video's", ["video's", "videos", "films", "movies"]],
  ["muziek", "Muziek", ["muziek", "music"]],
  ["arnet", "ARNET-map", ["arnet-map", "arnet map", "arnet-bestanden", "projectmap", "project folder", "mijn projectmap"]],
];
export const ARIA_SITES: [string, string, string[], string, [string, string[], string][]][] = [
  ["meta-ads", "Meta Ads Manager", ["meta ads", "meta ads manager", "ads manager", "advertentiebeheer", "facebook ads", "instagram ads"], "https://adsmanager.facebook.com/adsmanager/", [["campagnes", ["campagnes", "campagne", "campaigns", "campaign"], "https://adsmanager.facebook.com/adsmanager/manage/campaigns"]]],
  ["facebook", "Facebook", ["facebook"], "https://www.facebook.com/", []],
  ["instagram", "Instagram", ["instagram"], "https://www.instagram.com/", []],
  ["gmail", "Gmail", ["gmail", "google mail"], "https://mail.google.com/", []],
  ["outlook", "Outlook", ["outlook", "hotmail", "outlook mail"], "https://outlook.live.com/mail/", []],
  ["google-drive", "Google Drive", ["google drive", "drive"], "https://drive.google.com/", []],
  ["google-agenda", "Google Agenda", ["google agenda", "google calendar"], "https://calendar.google.com/", []],
  ["shopify", "Shopify-beheer", ["shopify", "shopify dashboard", "shopify admin", "mijn winkel", "webshopbeheer"], "https://admin.shopify.com/", []],
  ["notion", "Notion", ["notion"], "https://www.notion.so/", []],
  ["youtube", "YouTube", ["youtube"], "https://www.youtube.com/", [["studio", ["studio", "youtube studio", "mijn kanaal", "my channel"], "https://studio.youtube.com/"]]],
  ["tiktok", "TikTok", ["tiktok"], "https://www.tiktok.com/", []],
  ["pinterest", "Pinterest", ["pinterest"], "https://www.pinterest.com/", []],
  ["twitch", "Twitch", ["twitch"], "https://www.twitch.tv/", []],
  ["github", "GitHub", ["github"], "https://github.com/", []],
  ["discord", "Discord", ["discord"], "https://discord.com/app", []],
  ["slack", "Slack", ["slack"], "https://app.slack.com/", []],
  ["linkedin", "LinkedIn", ["linkedin"], "https://www.linkedin.com/", []],
  ["google-analytics", "Google Analytics", ["google analytics", "analytics van google"], "https://analytics.google.com/", []],
  ["chatgpt", "ChatGPT", ["chatgpt", "chat gpt"], "https://chatgpt.com/", []],
  ["claude", "Claude", ["claude"], "https://claude.ai/", []],
];

/** ARIA fase 2 (B105): vaste apps en een paar demobestanden; zelfde regels als de kern. */
export const ARIA_APPS: [string, string, string[]][] = [
  ["rekenmachine", "Rekenmachine", ["rekenmachine", "calculator", "rekenapp"]],
  ["teksteditor", "Teksteditor", ["teksteditor", "kladblok", "notepad", "text editor", "texteditor", "textedit"]],
];
export const ARIA_OPENABLE = "pdf txt md rtf csv doc docx odt xls xlsx ods ppt pptx odp pages numbers key png jpg jpeg gif webp bmp heic tif tiff mp4 mov mkv webm avi m4v mp3 wav m4a flac ogg aac glb gltf obj fbx stl blend svg psd xcf kra".split(" ");
// Zelfde soorten als aria_acties::FILE_KINDS (B124).
export const ARIA_FILE_KINDS: [string, string[]][] = [
  ["3d model", ["glb", "gltf", "obj", "fbx", "stl"]], ["3d-model", ["glb", "gltf", "obj", "fbx", "stl"]], ["glb", ["glb"]], ["gltf", ["gltf", "glb"]], ["obj", ["obj"]], ["fbx", ["fbx"]], ["stl", ["stl"]],
  ["blend", ["blend"]], ["blender", ["blend"]], ["pdf", ["pdf"]], ["foto", ["jpg", "jpeg", "png", "heic", "webp"]], ["photo", ["jpg", "jpeg", "png", "heic", "webp"]],
  ["afbeelding", ["jpg", "jpeg", "png", "heic", "webp", "gif", "svg"]], ["image", ["jpg", "jpeg", "png", "heic", "webp", "gif", "svg"]], ["screenshot", ["png", "jpg", "jpeg"]],
  ["video", ["mp4", "mov", "mkv", "webm", "m4v", "avi"]], ["document", ["pdf", "docx", "doc", "odt", "txt", "md", "rtf", "pages"]], ["spreadsheet", ["xlsx", "xls", "csv", "ods", "numbers"]],
  ["excel", ["xlsx", "xls", "csv"]], ["presentatie", ["pptx", "ppt", "odp", "key"]], ["presentation", ["pptx", "ppt", "odp", "key"]], ["svg", ["svg"]], ["psd", ["psd"]],
];
export const ARIA_DEMO_FILES: AriaFoundFile[] = [
  { name: "Factuur Jansen 2026-014.pdf", path: "~/Documenten/Facturen/2026/Factuur Jansen 2026-014.pdf", folder: "documenten", modified: 1793000000 },
  { name: "Offerte Jansen.docx", path: "~/Documenten/Offerte Jansen.docx", folder: "documenten", modified: 1792000000 },
  { name: "productfoto-zomer.jpg", path: "~/Afbeeldingen/productfoto-zomer.jpg", folder: "afbeeldingen", modified: 1791000000 },
  { name: "installer-jansen.exe", path: "~/Downloads/installer-jansen.exe", folder: "downloads", modified: 1790000000 },
  { name: "avatar_malik_v3.glb", path: "~/Downloads/avatar_malik_v3.glb", folder: "downloads", modified: 1793500000 },
  { name: "avatar_malik_v2.glb", path: "~/Downloads/avatar_malik_v2.glb", folder: "downloads", modified: 1793400000 },
  { name: "avatar_project_v4.blend", path: "~/Documenten/Blender/avatar_project_v4.blend", folder: "documenten", modified: 1793600000 },
  { name: "avatar_project_v3.blend", path: "~/Documenten/Blender/avatar_project_v3.blend", folder: "documenten", modified: 1793100000 },
  { name: "winkel_logo.blend", path: "~/Documenten/Blender/winkel_logo.blend", folder: "documenten", modified: 1793599950 },
];

/** B132: velden op de demo-pagina winkel-demo.nl (zelfde soort als in de echte browserproef). */
export const DEMO_FORM_FIELDS = [
  { label: "Zoeken", kind: "search", form: 0, sensitive: false },
  { label: "Naam", kind: "text", form: 1, sensitive: false },
  { label: "E-mailadres", kind: "email", form: 1, sensitive: false },
  { label: "Wachtwoord", kind: "password", form: 2, sensitive: true },
];

export function ariaPageStateOf(url: string): AriaPageState {
  const lower = url.toLowerCase();
  const rest = lower.split("://")[1] ?? "";
  const host = rest.split(/[/?#]/)[0].split("@").pop()!.split(":")[0];
  // Zelfde regel als aria_acties::page_state: alleen hele padsegmenten, geen query of fragment.
  const beforeQuery = rest.split(/[?#]/)[0];
  const slash = beforeQuery.indexOf("/");
  const segments = (slash >= 0 ? beforeQuery.slice(slash) : "").split("/").filter(Boolean);
  const hosts = ["accounts.google.com", "login.microsoftonline.com", "login.live.com", "accounts.shopify.com", "auth.openai.com", "login.tiktok.com"];
  const paths = ["/login", "/signin", "/sign-in", "/log-in", "/accounts/login", "/checkpoint", "/auth/login", "/session"];
  const isLoginRoute = paths.some((p) => {
    const parts = p.slice(1).split("/");
    return segments.some((_, i) => parts.every((part, j) => segments[i + j] === part));
  });
  const facebookHost = host === "facebook.com" || host.endsWith(".facebook.com");
  const login = hosts.includes(host) || isLoginRoute || (facebookHost && segments.includes("login.php"));
  return { host, login_required: login };
}

/** Startteams en voorstellen: zelfde regels als arnet-core/onboarding.rs. */
export const PRESETS: TeamPreset[] = [
  { id: "webshop", templates: ["shopify", "marketing", "klantenservice", "facturatie", "finance"] },
  { id: "marketing", templates: ["marketing", "creative", "video"] },
  { id: "creators", templates: ["video", "creative", "stream", "marketing"] },
  { id: "developer", templates: ["eng_lead", "eng_frontend", "eng_backend", "eng_qa"] },
  { id: "klein", templates: ["assistent", "marketing", "klantenservice"] },
];

export function suggestTeam(kinds: string[], goals: string[]): TeamSuggestion[] {
  const out: TeamSuggestion[] = [];
  const add = (id: string, why: string) => {
    if (!out.some((x) => x.template_id === id)) out.push({ template_id: id, why });
  };
  const k = (x: string) => kinds.includes(x);
  const g = (x: string) => goals.includes(x);
  if (k("webshop") || g("verkopen")) add("shopify", "Houdt je bestellingen, producten en voorraad bij");
  if (g("klanten") || k("webshop") || k("dienstverlening")) add("klantenservice", "Bereidt antwoorden op klantvragen voor");
  if (g("marketing") || k("marketing") || k("webshop")) add("marketing", "Advertenties, social media en SEO");
  if (g("content") || k("content")) {
    add("creative", "Maakt beelden en storyboards");
    add("video", "Knipt video's en maakt ondertitels");
  }
  if (g("administratie") || k("dienstverlening") || k("webshop")) {
    add("facturatie", "Facturen en herinneringen");
    add("finance", "Cashflow en winst in één overzicht");
  }
  if (g("software") || k("software")) {
    add("eng_lead", "Verdeelt softwarewerk en bewaakt de samenhang");
    add("eng_frontend", "Schermen en gebruiksgemak");
    add("eng_backend", "Servers en bedrijfslogica");
    add("eng_qa", "Tests en kwaliteit");
  }
  if (g("onderzoek") || k("onderzoek")) add("assistent", "Zoekt informatie op en vat samen");
  const noneYet = !["webshop", "dienstverlening", "marketing", "content", "software", "onderzoek"].some(k) && !["verkopen", "klanten", "marketing", "content", "administratie", "software", "onderzoek"].some(g);
  if (g("planning") || k("persoonlijk") || noneYet) add("assistent", "Dagelijkse briefing en planning");
  return out;
}

export function automationIdeas(templates: string[]): AutomationIdea[] {
  const has = (t: string) => templates.includes(t);
  const at = (kind: Schedule["kind"], time: string, days: number[] = []): Schedule => ({ kind, time, days, day_of_month: 1, date: "" });
  const out: AutomationIdea[] = [
    { id: "dagbriefing", title: "Dagelijkse bedrijfsbriefing", instruction: "Maak een korte briefing van vandaag: wat er openstaat, wat er wacht op goedkeuring en wat opvalt.", template_id: has("assistent") ? "assistent" : "ceo", schedule: at("werkdagen", "08:00"), needs: "Alleen gegevens uit ARNET" },
  ];
  if (has("finance") || has("shopify"))
    out.push({ id: "verkoopanalyse", title: "Wekelijkse verkoopanalyse", instruction: "Vat de verkoop van de afgelopen week samen en vergelijk met de week ervoor, alleen met echte cijfers.", template_id: has("finance") ? "finance" : "shopify", schedule: at("wekelijks", "09:00", [1]), needs: "Shopify gekoppeld (alleen lezen)" });
  if (has("klantenservice"))
    out.push({ id: "klantmail", title: "Klantmailconcepten voorbereiden", instruction: "Bereid concepten voor op nieuwe klantvragen. Niets versturen zonder goedkeuring.", template_id: "klantenservice", schedule: at("werkdagen", "09:30"), needs: "Gmail, Outlook of e-mail gekoppeld" });
  if (has("marketing"))
    out.push({ id: "contentplanning", title: "Contentplanning voor de week", instruction: "Stel posts voor de komende week voor in de contentkalender. Plaatsen alleen na goedkeuring.", template_id: "marketing", schedule: at("wekelijks", "10:00", [1]), needs: "Instagram/Facebook alleen nodig om te plaatsen" });
  if (has("eng_lead"))
    out.push({ id: "projectvoortgang", title: "Projectvoortgang samenvatten", instruction: "Vat de voortgang van de lopende projecten samen: wat is af, wat loopt vast.", template_id: "eng_lead", schedule: at("wekelijks", "16:00", [5]), needs: "Alleen gegevens uit ARNET" });
  return out;
}

export const EMPTY_DRAFT: OnboardingDraft = { step: 0, company: "", about: "", aim: "", works: "", time_sinks: "", kinds: [], goals: [], route: "", preset: "", team: [], ai: "", automations: [], key: "", work_mode: "", money_ask: null, notify: "", quiet: null };

/** B150: wat intrekken weghaalt (zelfde als capabilities::plan). */
export const REVOKE: Record<string, { app?: string; keys: string[] }> = {
  google: { app: "google", keys: ["google_workspace_refresh_token"] },
  microsoft: { app: "microsoft", keys: ["microsoft_refresh_token"] },
  "meta-posts": { app: "meta", keys: ["meta_page_token"] },
  notion: { app: "notion", keys: ["notion_token"] },
  "meta-ads": { keys: ["meta_access_token", "meta_manage_token"] },
  shopify: { keys: ["shopify_access_token", "shopify_client_secret"] },
  automatisering: { app: "webhook", keys: ["webhook_url_1", "webhook_url_2", "webhook_url_3", "webhook_url_4", "webhook_url_5", "n8n_api_key", "n8n_base_url"] },
};

/** B345: wat de gebruiker laat onthouden ("onthoud dat …"), alleen aan het begin; zelfde regel als `assistent::onthoud_verzoek`. */
export function onthoudVerzoek(text: string): string | null {
  const voor = ["onthoud goed dat ", "onthoud even dat ", "onthoud dat ", "onthoud: ", "kun je onthouden dat ", "wil je onthouden dat ", "please remember that ", "remember that ", "remember: ", "onthoud:"];
  const t = text.trim();
  // Fase C: "onthoud tot 31 december dat …" (de einddatum leest `leesEinddatum` uit de hele zin).
  for (const [v, dat] of [["onthoud tot ", " dat "], ["onthoud t/m ", " dat "], ["remember until ", " that "]] as const) {
    if (!t.toLowerCase().startsWith(v)) continue;
    const pos = t.toLowerCase().indexOf(dat, v.length);
    if (pos < 0) return null;
    const rest = t.slice(pos + dat.length).trim().replace(/[.!?]+$/, "").trim();
    return rest.length >= 3 ? rest : null;
  }
  const p = voor.find((v) => t.toLowerCase().startsWith(v));
  if (!p) return null;
  const rest = t.slice(p.length).trim().replace(/[.!?]+$/, "").trim();
  return rest.length >= 3 ? rest : null;
}

// B394: geheugenvoorstellen in de chat; zelfde regels als `geheugen::lijkt_op`, `geheugen::lees_besluit` en
// `assistent::vraagt_geheugenvoorstellen`.
export const GEHEUGEN_LIJST_KOP = ["Geheugenvoorstellen die op jou wachten", "Memory suggestions waiting for you"];
export const GEHEUGEN_CHECK_KOP = ["Dit ga ik in het geheugen aanpassen", "This is what I'll change in memory"];
export const VOORSTEL_DAGEN = 30;
const memWords = (s: string) => new Set(s.toLowerCase().split(/[^\p{L}\p{N}]+/u).filter((w) => [...w].length > 2));

const alleWoorden = (s: string) => s.toLowerCase().split(/[^\p{L}\p{N}']+/u).filter(Boolean);
export const zelfde = (x: Set<string>, y: Set<string>) => x.size === y.size && [...x].every((w) => y.has(w));
const ONTKENNINGEN = ["geen", "niet", "wel", "nooit", "altijd", "niets", "no", "not", "never", "always", "don't", "nothing"];

export function lijktOp(a: string, b: string): boolean {
  // Review B394: een ander getal of een ontkenning is een correctie, geen dubbel.
  const getallen = (s: string) => new Set(alleWoorden(s).filter((w) => /\d/.test(w)));
  const ontkend = (s: string) => new Set(alleWoorden(s).filter((w) => ONTKENNINGEN.includes(w)));
  if (!zelfde(getallen(a), getallen(b)) || !zelfde(ontkend(a), ontkend(b))) return false;
  const wa = memWords(a);
  const wb = memWords(b);
  const kortste = Math.min(wa.size, wb.size);
  if (kortste === 0) return a.trim().toLowerCase() === b.trim().toLowerCase();
  const samen = [...wa].filter((w) => wb.has(w)).length;
  if (kortste < 3) return wa.size === wb.size && samen === wa.size;
  return samen * 10 >= kortste * 8;
}

export function vraagtGeheugenvoorstellen(text: string): boolean {
  const t = text.toLowerCase();
  const over = t.includes("geheugenvoorstel") || (t.includes("voorstel") && t.includes("geheugen")) || t.includes("memory proposal") || t.includes("memory suggestion");
  const eerste = t.trim().split(/[^\p{L}\p{N}']+/u)[0] ?? "";
  // B504: een lange geplakte prompt is geen vraag om de lijst.
  const lang = text.trim().length > 300 || /\bprompt:/i.test(text);
  return over && !lang && !["waarom", "why", "hoe", "how", "hoezo"].includes(eerste) && !onthoudVerzoek(text);
}

export type Besluit = { goed: number[]; wis: number[]; aanpassen: [number, string][]; later: number[] };
const GOED_WOORDEN = ["goed", "goedkeuren", "keur", "goedgekeurd", "approve", "ok", "oke", "akkoord"];
const WIS_WOORDEN = ["wis", "wissen", "verwijder", "verwijderen", "weg", "afwijzen", "afgewezen", "delete", "reject", "remove"];
const LATER_WOORDEN = ["later", "skip", "overslaan"];

export function leesBesluit(text: string): Besluit | null {
  const b: Besluit = { goed: [], wis: [], aanpassen: [], later: [] };
  // "pas N aan: tekst" eerst; de tekst loopt tot ; of een nieuwe regel, of een komma waarna een volgende handeling begint.
  const rest = text.replace(/(^|[^a-z0-9])pas\s+#?(\d+)\s+aan\s*:([^;\n]*)/gi, (_m, voor: string, nr: string, tekst: string) => {
    let einde = tekst.length;
    for (let i = tekst.indexOf(","); i >= 0; i = tekst.indexOf(",", i + 1)) {
      const w = tekst.slice(i + 1).toLowerCase().split(/[^\p{L}\p{N}#]+/u).filter(Boolean).slice(0, 2).map((x) => x.replace(/^#/, ""));
      // Alleen een handeling mét nummer ("wis 2", "5 later"): "goed verpakt in 2 dozen" hoort bij de tekst.
      const handeling = (GOED_WOORDEN.includes(w[0]) || WIS_WOORDEN.includes(w[0]) || w[0] === "pas") && /^\d+$/.test(w[1] ?? "");
      if (handeling || (/^\d+$/.test(w[0] ?? "") && LATER_WOORDEN.includes(w[1]))) {
        einde = i;
        break;
      }
    }
    const nieuw = tekst.slice(0, einde).trim().replace(/,+$/, "").trim();
    if (nieuw) b.aanpassen.push([Number(nr), nieuw]);
    return `${voor} ${tekst.slice(einde)}`;
  });
  // Review B394: een vraag of een ontkenning is geen besluit (de nieuwe tekst van "pas N aan:" telt niet mee).
  if (rest.includes("?") || alleWoorden(rest).some((w) => ["niet", "behalve", "except", "not", "don't", "geen"].includes(w))) return null;
  let doe: "" | "goed" | "wis" | "later" = "";
  let vorige: number | null = null;
  // Een komma of puntkomma sluit een deel af: "goed 1, later 2" zet 1 niet op later.
  const tokens = rest
    .toLowerCase()
    .split(/([,;])/)
    .flatMap((deel) => (deel === "," || deel === ";" ? [","] : deel.split(/[^\p{L}\p{N}#]+/u).filter(Boolean)));
  for (const raw of tokens) {
    if (raw === ",") {
      vorige = null;
      continue;
    }
    const w = raw.replace(/^#/, "");
    if (/^\d+$/.test(w)) {
      const nr = Number(w);
      if (doe) b[doe].push(nr);
      vorige = nr;
      continue;
    }
    if (GOED_WOORDEN.includes(w)) doe = "goed";
    else if (WIS_WOORDEN.includes(w)) doe = "wis";
    else if (LATER_WOORDEN.includes(w)) {
      if (vorige !== null) {
        const nr = vorige;
        b.goed = b.goed.filter((x) => x !== nr);
        b.wis = b.wis.filter((x) => x !== nr);
        b.later.push(nr);
      }
      doe = "later";
    } else if (["en", "and", "nummer", "nr", "nrs", "ook", "also"].includes(w)) continue;
    else {
      vorige = null;
      continue;
    }
    vorige = null;
  }
  b.goed = [...new Set(b.goed)];
  b.wis = [...new Set(b.wis)];
  b.later = [...new Set(b.later)];
  return b.goed.length || b.wis.length || b.aanpassen.length || b.later.length ? b : null;
}

// B397: "hoe staan mijn acties?"; zelfde herkenning als `assistent::vraagt_acties`.
export function vraagtActies(text: string): boolean {
  const t = text.toLowerCase();
  const woorden = t.split(/[^\p{L}\p{N}]+/u);
  // "actie" is ook een aanbieding ("is de Black Friday-actie gelukt?"); daarom alleen "mijn acties".
  const over =
    ["mijn acties", "mijn actie", "de acties van arnet", "goedkeuringen", "my actions", "approvals"].some((w) => t.includes(w)) || woorden.some((w) => w.endsWith("wijziging") || w.endsWith("wijzigingen"));
  return over && ["hoe staan", "hoe staat", "stand van", "status van", "gelukt", "uitgevoerd", "what happened", "status of", "did my", "how are my"].some((w) => t.includes(w));
}

// B396: "controleer mijn koppelingen"; zelfde herkenning als `koppelingcheck::gevraagd`.
export const KOPPELINGEN_KOP = "Stand van je koppelingen";
export function koppelingenGevraagd(text: string): boolean {
  const t = text.toLowerCase();
  const over = ["koppeling", "connections", "integrations", "integraties"].some((w) => t.includes(w));
  // Hele woorden ("standaard" is geen "stand"), en "hoe werkt een koppeling?" is uitleg.
  const woorden = t.split(/[^\p{L}\p{N}']+/u);
  return (
    over &&
    (["controleer", "controleren", "check", "test", "testen", "stand", "status"].some((w) => woorden.includes(w)) ||
      ["werken mijn", "werkt mijn", "werken de", "werken al mijn", "are my", "do my"].some((w) => t.includes(w)))
  );
}

// Terugkijken en zoeken in eerdere gesprekken; zelfde herkenning als `assistent::vraagt_eerdere_gesprekken`.
export function vraagtEerdereGesprekken(text: string): string | null {
  let s = text.trim();
  for (const lead of ["hey aria,", "hey aria ", "aria,", "aria ", "kun je ", "kan je ", "wil je ", "zou je ", "can you ", "could you ", "please "]) {
    if (s.toLowerCase().startsWith(lead)) s = s.slice(lead.length).trimStart();
  }
  const lower = s.toLowerCase();
  const prefixes = [
    "zoek in mijn eerdere gesprekken naar ",
    "zoek in mijn eerdere gesprekken over ",
    "zoek in eerdere gesprekken naar ",
    "zoek in eerdere gesprekken over ",
    "zoek in vorige gesprekken naar ",
    "zoek in vorige gesprekken over ",
    "zoek in mijn gesprekken naar ",
    "zoek in mijn gesprekken over ",
    "zoek in gesprekken naar ",
    "zoek in gesprekken over ",
    "zoek in de chatgeschiedenis naar ",
    "zoek in mijn chatgeschiedenis naar ",
    "zoek in chatgeschiedenis naar ",
    "kijk terug in eerdere gesprekken naar ",
    "kijk terug in eerdere gesprekken over ",
    "kijk in eerdere gesprekken naar ",
    "kijk in eerdere gesprekken over ",
    "waar hadden we het eerder over bij ",
    "waar hadden we het eerder over met ",
    "waar hadden we het eerder over ",
    "wat bespraken we eerder over ",
    "wat zeiden we eerder over ",
    "in welk gesprek hadden we het over ",
    "in welk gesprek ging het over ",
    "search my past conversations for ",
    "search past conversations for ",
    "search previous conversations for ",
    "search previous chats for ",
    "search chat history for ",
    "what did we discuss earlier about ",
    "where did we talk about ",
    "which conversation was about ",
  ];
  for (const p of prefixes) {
    if (lower.startsWith(p)) {
      const rest = s.slice(p.length).trim().replace(/^["'?!.\s]+|["'?!.\s]+$/g, "").trim();
      const generiek = ["iets", "alles", "dat", "dit", "het", "something", "anything", "it", "that"].includes(rest.toLowerCase());
      if (!generiek && rest.length >= 2 && rest.length <= 120) return rest;
    }
  }
  return null;
}

// B427: "hoe scoren mijn agents?" / "evaluatieoverzicht"; zelfde herkenning als `evaluatie::vraagt_evaluatie_overzicht`.
export function vraagtEvaluatieOverzicht(text: string): boolean {
  const t = text.toLowerCase().replace(/[^\p{L}\p{N}\s]+/gu, " ").replace(/\s+/g, " ").trim();
  if (["hoe werkt", "wat is een", "uitleg", "maak een", "schrijf een", "how does", "what is an"].some((p) => t.includes(p))) return false;
  return [
    "evaluatieoverzicht",
    "evaluatie overzicht",
    "hoe scoren mijn agents",
    "hoe scoren de agents",
    "wat zijn de evaluaties van mijn agents",
    "toon de evaluaties van mijn agents",
    "toon mijn agent evaluaties",
    "toon alle evaluaties",
    "zijn er achteruitgangen bij mijn agents",
    "welke agents gaan achteruit",
    "gaan mijn agents achteruit",
    "how are my agents scoring",
    "agent evaluation overview",
    "show agent evaluations",
    "any agent regressions",
    "which agents regressed",
  ].some((p) => t.includes(p));
}

// B434: "welke regels zijn verlopen?"; zelfde herkenning als `geheugen::vraagt_verlopen_regels`.
export function vraagtVerlopenRegels(text: string): boolean {
  const t = text.toLowerCase().replace(/[^\p{L}\p{N}\s]+/gu, " ").replace(/\s+/g, " ").trim();
  if (["hoe werkt", "wat is een", "uitleg", "onthoud dat", "how does", "what is an", "remember that"].some((p) => t.includes(p))) return false;
  return [
    "verlopen regels",
    "regels zijn verlopen",
    "regel is verlopen",
    "regels verlopen",
    "welke regels moet ik nakijken",
    "regels om na te kijken",
    "regels die verlopen zijn",
    "expired rules",
    "stale rules",
    "which rules are expired",
    "are any rules expired",
    "which rules need review",
    "rules need review",
  ].some((p) => t.includes(p));
}

// B434: "welke facturen zijn te laat?" / "openstaande facturen"; zelfde herkenning als `facturatie::vraagt_openstaande_facturen`.
export function vraagtOpenstaandeFacturen(text: string): boolean {
  const t = text.toLowerCase().replace(/[^\p{L}\p{N}\s]+/gu, " ").replace(/\s+/g, " ").trim();
  if (
    [
      "maak een",
      "schrijf een",
      "hoe maak",
      "hoe werkt",
      "wat moet er op",
      "wat is een",
      "uitleg",
      "stuur een",
      "verstuur een",
      "create an",
      "make an",
      "how do i",
      "how does",
      "send a",
      "what should be on",
      "inkoopfactu",
      "crediteur",
      "supplier invoice",
      "purchase invoice",
    ].some((p) => t.includes(p))
  ) {
    return false;
  }
  return [
    "openstaande facturen",
    "te late facturen",
    "facturen zijn te laat",
    "facturen te laat",
    "vervallen facturen",
    "onbetaalde facturen",
    "facturen nog niet betaald",
    "facturen zijn nog niet betaald",
    "facturen staan nog open",
    "facturen staan open",
    "overzicht van mijn facturen",
    "hoe staan mijn facturen",
    "overdue invoices",
    "unpaid invoices",
    "open invoices",
    "which invoices are overdue",
    "are there overdue invoices",
    "invoices are unpaid",
  ].some((p) => t.includes(p));
}

// B435: "welke offertes staan open?" / "verlopen offertes"; zelfde herkenning als `offertes::vraagt_openstaande_offertes`.
export function vraagtOpenstaandeOffertes(text: string): boolean {
  const t = text.toLowerCase().replace(/[^\p{L}\p{N}\s]+/gu, " ").replace(/\s+/g, " ").trim();
  if (
    [
      "maak een",
      "schrijf een",
      "hoe maak",
      "hoe werkt",
      "wat moet er op",
      "wat is een",
      "uitleg",
      "stuur een",
      "verstuur een",
      "create a",
      "make a",
      "how do i",
      "how does",
      "send a",
      "what should be on",
      "inkoopfactu",
      "crediteur",
      "supplier invoice",
      "purchase invoice",
    ].some((p) => t.includes(p))
  ) {
    return false;
  }
  return [
    "openstaande offertes",
    "verlopen offertes",
    "offertes zijn verlopen",
    "offertes staan nog open",
    "offertes staan open",
    "overzicht van mijn offertes",
    "hoe staan mijn offertes",
    "geaccepteerde offertes",
    "open quotes",
    "expired quotes",
    "pending quotes",
    "which quotes are open",
    "which quotes are expired",
    "show my quotes",
  ].some((p) => t.includes(p));
}

// B435: "zijn er open klantvragen?"; zelfde herkenning als `klantenservice::vraagt_open_klantvragen`.
export function vraagtOpenKlantvragen(text: string): boolean {
  const t = text.toLowerCase().replace(/[^\p{L}\p{N}\s]+/gu, " ").replace(/\s+/g, " ").trim();
  if (
    ["schrijf een", "maak een", "hoe werkt", "wat is een", "uitleg", "stuur een", "verstuur een", "write a", "draft a", "how does", "send a"].some((p) => t.includes(p))
  ) {
    return false;
  }
  return [
    "open klantvragen",
    "openstaande klantvragen",
    "nieuwe klantvragen",
    "welke klantvragen staan open",
    "welke klantvragen wachten",
    "zijn er klantvragen",
    "toon mijn klantvragen",
    "hoe staat de klantenservice",
    "open klantmails",
    "openstaande klantmails",
    "open support messages",
    "open customer questions",
    "unanswered customer",
    "show customer questions",
    "any customer questions",
  ].some((p) => t.includes(p));
}

// B457: "hoe staat mijn btw?" / "mijn btw-overzicht"; zelfde herkenning als `boekhouding::vraagt_btw_overzicht`.
export function vraagtBtwOverzicht(text: string): boolean {
  const t = text.toLowerCase().replace(/[^\p{L}\p{N}\s]+/gu, " ").replace(/\s+/g, " ").trim();
  if (
    [
      "tarief",
      "tarieven",
      "op kleding",
      "op boeken",
      "op eten",
      "hoe werkt",
      "wat is een",
      "wat is het btw",
      "uitleg",
      "regels",
      "bereken",
      "reken",
      "vrijstelling",
      "how does",
      "what is the vat rate",
      "vat rate",
      "calculate",
    ].some((p) => t.includes(p))
  ) {
    return false;
  }
  return [
    "mijn btw overzicht",
    "mijn btw",
    "btw overzicht",
    "hoe staat mijn btw",
    "hoeveel btw moet ik betalen",
    "hoeveel btw krijg ik terug",
    "wat is mijn btw",
    "toon mijn btw",
    "btw dit kwartaal",
    "btw vorig kwartaal",
    "btw aangifte overzicht",
    "my vat overview",
    "my vat summary",
    "show my vat",
    "how much vat do i owe",
    "vat this quarter",
    "vat last quarter",
  ].some((p) => t.includes(p));
}

// B457: "hoeveel uren heb ik gewerkt?" / "niet gefactureerde uren"; zelfde herkenning als `uren::vraagt_uren_overzicht`.
export function vraagtUrenOverzicht(text: string): boolean {
  const t = text.toLowerCase().replace(/[^\p{L}\p{N}\s]+/gu, " ").replace(/\s+/g, " ").trim();
  if (
    [
      "uurtarief",
      "hoe bereken",
      "hoe werkt",
      "wat is een",
      "uitleg",
      "registreer",
      "start timer",
      "stop timer",
      "factureer mijn",
      "factureer de",
      "factureer uren",
      "how to calculate",
      "hourly rate",
      "how does",
      "start a timer",
    ].some((p) => t.includes(p))
  ) {
    return false;
  }
  return [
    "urenoverzicht",
    "uren overzicht",
    "mijn uren",
    "hoeveel uren heb ik",
    "hoeveel uur heb ik",
    "niet gefactureerde uren",
    "nog niet gefactureerde uren",
    "openstaande uren",
    "welke uren zijn nog niet gefactureerd",
    "welke uren staan open",
    "loopt mijn timer",
    "loopt er een timer",
    "my hours",
    "hours this week",
    "unbilled hours",
    "show my hours",
    "is my timer running",
  ].some((p) => t.includes(p));
}

// B461: "welke inkoopfacturen zijn te laat?" / "openstaande crediteuren"; zelfde herkenning als `inkoop::vraagt_inkoopfacturen`.
export function vraagtInkoopfacturen(text: string): boolean {
  const t = text.toLowerCase().replace(/[^\p{L}\p{N}\s]+/gu, " ").replace(/\s+/g, " ").trim();
  if (
    [
      "maak een",
      "boek een",
      "voeg een",
      "betaal de",
      "betaal mijn",
      "betaal factuur",
      "betaal leverancier",
      "maak over",
      "overmaken",
      "hoe maak",
      "hoe boek",
      "hoe werkt",
      "wat is een",
      "wat zijn",
      "uitleg",
      "create a",
      "book a",
      "pay the",
      "pay my",
      "pay supplier",
      "how do i",
      "how does",
    ].some((p) => t.includes(p))
  ) {
    return false;
  }
  return [
    "openstaande inkoopfacturen",
    "te late inkoopfacturen",
    "vervallen inkoopfacturen",
    "onbetaalde inkoopfacturen",
    "inkoopfacturen zijn te laat",
    "inkoopfacturen te laat",
    "inkoopfacturen staan open",
    "inkoopfacturen staan nog open",
    "inkoopfacturen moet ik betalen",
    "inkoopfacturen nog betalen",
    "inkoopfacturen nog niet betaald",
    "mijn inkoopfacturen",
    "overzicht inkoopfacturen",
    "inkoopoverzicht",
    "crediteurenoverzicht",
    "crediteuren overzicht",
    "openstaande crediteuren",
    "welke leveranciers moet ik betalen",
    "overdue supplier invoices",
    "unpaid supplier invoices",
    "open supplier invoices",
    "unpaid bills",
    "overdue bills",
    "which bills are overdue",
    "my purchase invoices",
    "accounts payable",
  ].some((p) => t.includes(p));
}

// B461: "hoe staat mijn bank?" / "onverwerkte bankmutaties"; zelfde herkenning als `bank::vraagt_bank_overzicht`.
export function vraagtBankOverzicht(text: string): boolean {
  const t = text.toLowerCase().replace(/[^\p{L}\p{N}\s]+/gu, " ").replace(/\s+/g, " ").trim();
  if (
    [
      "importeer",
      "inlezen",
      "lees in",
      "upload",
      "koppel",
      "boek een",
      "betaal",
      "maak over",
      "overmaken",
      "hoe werkt",
      "wat is een",
      "wat zijn",
      "uitleg",
      "import",
      "link a",
      "pay ",
      "transfer",
      "how does",
      "what is a",
    ].some((p) => t.includes(p))
  ) {
    return false;
  }
  return [
    "hoe staat mijn bank",
    "hoe staat de bank",
    "bankoverzicht",
    "bank overzicht",
    "banksaldo",
    "bank saldo",
    "onverwerkte bankmutaties",
    "openstaande bankmutaties",
    "onverwerkte banktransacties",
    "openstaande banktransacties",
    "welke bankmutaties",
    "welke banktransacties",
    "zijn er onverwerkte bank",
    "zijn er openstaande bank",
    "bank overview",
    "bank summary",
    "bank balance",
    "unbooked bank",
    "unmatched bank",
    "open bank transactions",
  ].some((p) => t.includes(p));
}

// B481: "hoe staat mijn dropshipping?" / "dropshipping bestellingen"; zelfde herkenning als `dropshipping::vraagt_dropshipping_overzicht`.
export function vraagtDropshippingOverzicht(text: string): boolean {
  const t = text.toLowerCase().replace(/[^\p{L}\p{N}\s]+/gu, " ").replace(/\s+/g, " ").trim();
  if (
    [
      "bestel bij",
      "plaats een",
      "zoek een leverancier",
      "zoek leverancier",
      "vind een leverancier",
      "welke producten verkopen",
      "niche",
      "hoe werkt",
      "wat is dropshipping",
      "wat is een",
      "uitleg",
      "tips",
      "order from",
      "find a supplier",
      "how does",
      "what is dropshipping",
    ].some((p) => t.includes(p))
  ) {
    return false;
  }
  return [
    "hoe staat mijn dropshipping",
    "hoe staat dropshipping",
    "dropshipping overzicht",
    "dropshippingoverzicht",
    "dropshipping status",
    "dropshipping bestellingen",
    "dropship bestellingen",
    "openstaande dropshipping",
    "welke bestellingen moet ik nog bestellen",
    "welke bestellingen moet ik bestellen",
    "wat moet ik bestellen bij leverancier",
    "wat moet ik nog bestellen",
    "welke producten hebben een lage marge",
    "producten met lage marge",
    "dropshipping overview",
    "dropshipping orders",
    "orders to place with supplier",
    "low margin products",
  ].some((p) => t.includes(p));
}

// B487: "wat staat er op mijn contentkalender?" / "posts voor vandaag"; zelfde herkenning als `contentkalender::vraagt_contentkalender`.
export function vraagtContentkalender(text: string): boolean {
  const t = text.toLowerCase().replace(/[^\p{L}\p{N}\s]+/gu, " ").replace(/\s+/g, " ").trim();
  if (
    [
      "maak een",
      "schrijf een",
      "bedenk een",
      "genereer",
      "plan een",
      "plan elke",
      "plan iedere",
      "hoe maak",
      "hoe werkt",
      "wat is een",
      "uitleg",
      "tips",
      "strategie",
      "create a",
      "make a",
      "write a",
      "generate",
      "how do i",
      "how does",
      "what is a",
    ].some((p) => t.includes(p))
  ) {
    return false;
  }
  return [
    "contentkalender",
    "content kalender",
    "welke posts staan gepland",
    "welke posts staan er gepland",
    "wat staat er op mijn contentkalender",
    "wat moet ik vandaag posten",
    "wat moet ik deze week posten",
    "geplande posts",
    "posts voor vandaag",
    "posts deze week",
    "mijn posts deze week",
    "content calendar",
    "scheduled posts",
    "what should i post today",
    "posts for today",
    "posts this week",
  ].some((p) => t.includes(p));
}

// B490: "wanneer is mijn volgende livestream?" / "geplande livestreams"; zelfde herkenning als `stream::vraagt_livestreams`.
export function vraagtLivestreams(text: string): boolean {
  const t = text.toLowerCase().replace(/[^\p{L}\p{N}\s]+/gu, " ").replace(/\s+/g, " ").trim();
  if (
    [
      "plan een",
      "maak een",
      "start obs",
      "start stream",
      "start de livestream",
      "hoe werkt",
      "wat is een",
      "uitleg",
      "tips",
      "instellen",
      "koppel obs",
      "plan a",
      "schedule a",
      "how does",
      "setup obs",
    ].some((p) => t.includes(p))
  ) {
    return false;
  }
  return [
    "geplande livestreams",
    "geplande streams",
    "komende livestreams",
    "komende streams",
    "volgende livestream",
    "volgende stream",
    "mijn livestreams",
    "mijn streams",
    "welke livestreams staan gepland",
    "welke streams staan gepland",
    "wanneer is mijn livestream",
    "wanneer is mijn volgende livestream",
    "livestream checklist",
    "stream checklist",
    "upcoming streams",
    "planned livestreams",
    "planned streams",
    "next livestream",
    "next stream",
    "when is my next stream",
  ].some((p) => t.includes(p));
}

// B491: "wat staat er op mijn takenlijst?" / "mijn to-do lijst"; zelfde herkenning als `todo::vraagt_takenlijst`.
export function vraagtTakenlijst(text: string): boolean {
  const t = text.toLowerCase().replace(/[^\p{L}\p{N}\s-]+/gu, " ").replace(/\s+/g, " ").trim();
  if (
    [
      "voeg ",
      "toevoegen",
      "zet op",
      "zet in",
      "maak een",
      "nieuwe taak",
      "vink",
      "afvinken",
      "klaar zetten",
      "verwijder",
      "wis ",
      "schrap",
      "add ",
      "create ",
      "delete ",
      "remove ",
      "check off",
      "mark ",
      "complete ",
      "hoe werkt",
      "wat is een",
      "uitleg",
      "how does",
      "what is a",
      "factuur",
      "facturen",
      "omzet",
      "offerte",
      "offertes",
      "agent",
      "agents",
      "team",
      "specialist",
      "werkstroom",
      "goedkeuring",
      "automatisering",
      "routine",
      "klantvraag",
      "klantvragen",
    ].some((p) => t.includes(p))
  ) {
    return false;
  }
  return (
    [
      "mijn takenlijst",
      "op mijn takenlijst",
      "takenlijst tonen",
      "toon mijn takenlijst",
      "wat staat er op mijn takenlijst",
      "mijn to-do",
      "mijn todo",
      "to-do lijst",
      "todo lijst",
      "to do lijst",
      "eigen taken",
      "mijn taken voor vandaag",
      "mijn taken van vandaag",
      "bij mijn taken",
      "op mijn taken",
      "mijn open taken",
      "welke taken heb ik vandaag",
      "to-do list",
      "todo list",
      "my todos",
      "my to-dos",
      "my personal tasks",
    ].some((p) => t.includes(p)) || ["takenlijst", "to-do", "todo", "mijn taken"].includes(t)
  );
}

// B498: "welke automatiseringen lopen er?" / "geblokkeerde automatiseringen"; zelfde herkenning als `planner::vraagt_automatiseringen`.
export function vraagtAutomatiseringen(text: string): boolean {
  const t = text.toLowerCase().replace(/[^\p{L}\p{N}\s]+/gu, " ").replace(/\s+/g, " ").trim();
  if (
    [
      "maak een",
      "plan een",
      "nieuwe automatisering",
      "pauzeer",
      "hervat",
      "verwijder",
      "wis ",
      "start nu",
      "zet aan",
      "zet uit",
      "elke dag",
      "elke ochtend",
      "elke week",
      "elke maandag",
      "elke vrijdag",
      "iedere ",
      "create ",
      "schedule ",
      "pause ",
      "resume ",
      "delete ",
      "remove ",
      "enable ",
      "disable ",
      "kan ik automatiseren",
      "te automatiseren",
      "suggest",
      "voorstel",
      "wat deed je zelf",
      "dit deed ik zelf",
      "hoe werkt",
      "wat is een",
      "uitleg",
      "how does",
      "what is an",
      "what is a",
    ].some((p) => t.includes(p))
  ) {
    return false;
  }
  return [
    "welke automatiseringen",
    "mijn automatiseringen",
    "geplande automatiseringen",
    "geblokkeerde automatiseringen",
    "hoe staan mijn automatiseringen",
    "status van mijn automatiseringen",
    "automatiseringen tonen",
    "toon automatiseringen",
    "welke routines lopen",
    "staan mijn automatische routines aan",
    "mijn routines",
    "which automations",
    "show my automations",
    "my automations",
    "blocked automations",
    "scheduled automations",
    "running automations",
  ].some((p) => t.includes(p));
}

// B395: een antwoord markeren als fout of goed; zelfde regels als `assistent::markering` en `assistent::vraagt_markeringen`.
export const MARKERING_NAAM = ["Gemarkeerd fout: ", "Gemarkeerd goed: "];
export function markering(text: string): [boolean, string] | null {
  const fout = ["dat was fout", "dat antwoord was fout", "fout antwoord", "markeer als fout", "this was wrong", "that was wrong", "wrong answer", "mark as wrong"];
  const goed = ["dat was goed", "dat antwoord was goed", "dat was een goed antwoord", "goed antwoord", "markeer als goed", "that was right", "good answer", "mark as good"];
  const t = text.trim();
  const lower = t.toLowerCase();
  const hit = [...fout.map((p) => [false, p] as const), ...goed.map((p) => [true, p] as const)].find(([, p]) => lower.startsWith(p));
  if (!hit) return null;
  const [isGoed, p] = hit;
  // Alleen het hele bericht of met een dubbele punt: "Dat was goed nieuws!" is een gewoon bericht.
  const rest = t.slice(p.length).trimStart();
  if (rest.startsWith(":")) return [isGoed, rest.slice(1).trim()];
  return /^[.! ]*$/.test(rest) ? [isGoed, ""] : null;
}
export function vraagtMarkeringen(text: string): boolean {
  const t = text.toLowerCase();
  const woorden = t.split(/[^\p{L}\p{N}]+/u);
  return (t.includes("gemarkeerd") || t.includes("markeringen") || t.includes("marked answers") || t.includes("my marks")) && ["welke", "toon", "laat", "lijst", "overzicht", "which", "show", "list", "mijn"].some((w) => woorden.includes(w));
}

