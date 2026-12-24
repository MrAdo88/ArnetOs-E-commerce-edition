import { AI_PROVIDERS } from "./rules";
import type { Page } from "./navigatie";
import type { AiProvider, AppsOverview, GrowthChannel, SecretName, SecretStatus, Settings } from "./types";

/**
 * Alle koppelingen van ARNET op één plek (B99, IntegrationThemeRegistry). Eén console
 * (AdaptiveIntegrationConsole) haalt hier uiterlijk én inhoud uit; er zijn geen aparte schermen
 * per dienst. Alleen wat ARNET echt kan staat erin: geen beloofde functies, geen verzonnen cijfers.
 * Een nieuwe dienst zonder eigen thema krijgt vanzelf de ARNET-stijl met zijn logo.
 */

export type ConnectMethod = "oauth" | "sleutel" | "webhook" | "openbaar" | "lokaal";
export type IntegrationCategory = "werk" | "verkoop" | "marketing" | "stream" | "ai" | "account";
export type IntegrationStatus = "verbonden" | "ingesteld" | "niet";

export interface BrandTheme {
  /** Hoofdkleur van de dienst (knoppen, actieve stap, schakelaars). */
  accent: string;
  /** Zachte achtergrondtint in het lichte thema. */
  soft: string;
  /** Decoratief motief rechtsboven. */
  art: "google" | "microsoft" | "wave" | "studio" | "shop" | "glow";
}

/** Waar de echte velden staan als ze niet in de console zelf zitten. */
export type SetupPlace = { page: Page; focus?: string; label: string };

/** Welke echte controle "Verbinding testen" doet (alleen als die bestaat). */
export type TestKind = "inbox" | "agenda" | "notion" | "shopify" | "metaads" | "obs" | "smtp" | "melding" | "supabase" | "ollama" | `ai:${AiProvider}`;

export interface IntegrationManifest {
  id: string;
  name: string;
  /** Logo's (BrandIcon-namen); de eerste is het hoofdlogo. */
  brands: string[];
  category: IntegrationCategory;
  /** Eén zin op de kaart en bovenaan de console. */
  lead: string;
  method: ConnectMethod;
  theme: BrandTheme | null;
  /** Wat ARNET met deze koppeling kan. */
  can: string[];
  /** Wat ARNET mag, met de technische naam (scope) erachter. */
  rights: [string, string][];
  /** Voorbereiden bij de dienst zelf, met officiële links. */
  prepare: { text: string; link?: { label: string; url: string } }[];
  /** Kan in de console zelf gekoppeld worden; anders: waar de velden staan. */
  connectHere?: "google" | "microsoft" | "meta" | "notion";
  setup?: SetupPlace;
  /** Echte schakelaars (settings.apps_off), alleen waar de kern ze afdwingt. */
  options?: { key: string; label: string; text: string; icon: string }[];
  /** Wat (nog) niet kan, eerlijk benoemd. */
  notYet?: string;
  test?: TestKind;
  tip: string;
  /** Wat je kunt doen als het werkt. */
  next: string;
}

const T = {
  google: { accent: "#1a73e8", soft: "#eef4fe", art: "google" },
  microsoft: { accent: "#0f6cbd", soft: "#ebf3fc", art: "microsoft" },
  meta: { accent: "#0866ff", soft: "#eaf2ff", art: "wave" },
  twitch: { accent: "#9146ff", soft: "#f3ecff", art: "studio" },
  shopify: { accent: "#5e8e3e", soft: "#eef6e8", art: "shop" },
  youtube: { accent: "#e00000", soft: "#fdecec", art: "glow" },
  tiktok: { accent: "#111111", soft: "#eefbfb", art: "glow" },
  pinterest: { accent: "#bd081c", soft: "#fdecee", art: "glow" },
  notion: { accent: "#191919", soft: "#f4f4f2", art: "glow" },
  zapier: { accent: "#ff4f00", soft: "#fff1ea", art: "glow" },
  whatsapp: { accent: "#128c4a", soft: "#e9f9ef", art: "glow" },
  supabase: { accent: "#249361", soft: "#eaf8f1", art: "glow" },
  analytics: { accent: "#e37400", soft: "#fdf3e7", art: "glow" },
  claude: { accent: "#c15f3c", soft: "#fbf0eb", art: "glow" },
  openai: { accent: "#10a37f", soft: "#e8f7f2", art: "glow" },
  gemini: { accent: "#3d6ff0", soft: "#edf2fe", art: "glow" },
} satisfies Record<string, BrandTheme>;

const mailOptions = (app: string) => [
  { key: `${app}.mail`, label: "Inbox", text: "Ongelezen mail zien en een antwoord laten voorbereiden", icon: app === "google" ? "gmail" : "microsoft" },
  { key: `${app}.agenda`, label: "Agenda", text: "Je afspraken in ARNET OS en in de dagbriefing", icon: "agenda" },
  { key: `${app}.bestanden`, label: app === "google" ? "Drive" : "OneDrive", text: "Bestanden zoeken en naar de Learning Studio zetten", icon: "bestanden" },
];

const AI_LINKS: Partial<Record<AiProvider, [string, string]>> = {
  openai: ["platform.openai.com → API-sleutels", "https://platform.openai.com/api-keys"],
  anthropic: ["console.anthropic.com → API-sleutels", "https://console.anthropic.com/settings/keys"],
  gemini: ["Google AI Studio → API-sleutel", "https://aistudio.google.com/app/apikey"],
  mistral: ["console.mistral.ai → API-sleutels", "https://console.mistral.ai/api-keys"],
  openrouter: ["openrouter.ai → Keys", "https://openrouter.ai/keys"],
  groq: ["console.groq.com → API Keys", "https://console.groq.com/keys"],
  deepseek: ["platform.deepseek.com → API keys", "https://platform.deepseek.com/api_keys"],
  xai: ["console.x.ai → API-sleutels", "https://console.x.ai"],
};
const AI_BRAND: Partial<Record<AiProvider, string>> = { openai: "openai", anthropic: "claude", gemini: "gemini", mistral: "mistral", openrouter: "openrouter", groq: "groq", deepseek: "deepseek", xai: "grok", ollama: "ollama" };
const AI_THEME: Partial<Record<AiProvider, BrandTheme>> = { openai: T.openai, anthropic: T.claude, gemini: T.gemini };

const aiManifests: IntegrationManifest[] = AI_PROVIDERS.filter((p) => p.id !== "ollama").map((p) => ({
  id: `ai-${p.id}`,
  name: p.label,
  brands: AI_BRAND[p.id] ? [AI_BRAND[p.id]!] : [],
  category: "ai",
  lead: p.note,
  method: "sleutel",
  theme: AI_THEME[p.id] ?? null,
  can: ["Je agents en ARIA laten denken en schrijven met dit model", "Kosten per agent bijhouden, met een grens per maand"],
  rights: [
    ["Tekst naar de dienst sturen, alleen als een agent het nodig heeft", "API"],
    ["Kosten: per gebruik bij de dienst; onbekende kosten tellen nooit als € 0", "€"],
    ["Je sleutel: alleen in de beveiligde opslag van je computer", "keyring"],
  ],
  prepare: AI_LINKS[p.id] ? [{ text: "Maak een API-sleutel bij de dienst zelf.", link: { label: AI_LINKS[p.id]![0], url: AI_LINKS[p.id]![1] } }] : [{ text: "Vul het adres van je eigen AI-server in (OpenAI-compatibel)." }],
  setup: { page: "settings", focus: "ai-aanbieder", label: "Instellingen → AI-aanbieder" },
  test: `ai:${p.id}` as TestKind,
  tip: "Tip: stel per agent een maandgrens in. Verbinding testen haalt alleen de modellenlijst op en kost niets.",
  next: "Kies bij Instellingen → AI-aanbieder of per agent dit model.",
}));

export const INTEGRATIONS: IntegrationManifest[] = [
  {
    id: "google",
    name: "Gmail",
    brands: ["gmail", "google"],
    category: "werk",
    lead: "Breng je mail, agenda en Drive-bestanden naar ARNET OS. Je agents helpen met antwoorden en planning; versturen gebeurt alleen na jouw goedkeuring.",
    method: "oauth",
    theme: T.google,
    can: ["Ongelezen mail lezen en een antwoord laten voorbereiden", "Je agenda lezen en een afspraak voorstellen", "Drive-bestanden zoeken en naar de Learning Studio zetten"],
    rights: [["Je Gmail lezen", "gmail.readonly"], ["Mail versturen, alleen na jouw goedkeuring per mail", "gmail.send"], ["Je Google Agenda lezen en een afspraak voorstellen", "calendar.events"], ["Bestanden in Drive lezen", "drive.readonly"]],
    prepare: [
      { text: "Gebruik het Google Cloud-project van YouTube (client-ID en -secret bij Groei → YouTube koppelen)." },
      { text: "Zet de Gmail-, Calendar- en Drive-API aan.", link: { label: "API-bibliotheek openen", url: "https://console.cloud.google.com/apis/library" } },
      { text: "Voeg jezelf toe als testgebruiker op het toestemmingsscherm.", link: { label: "Toestemmingsscherm openen", url: "https://console.cloud.google.com/apis/credentials/consent" } },
    ],
    connectHere: "google",
    options: mailOptions("google"),
    test: "inbox",
    tip: "Tip: laat Inbox en Agenda aan voor een goede dagbriefing. Wat je uitzet, leest ARNET echt niet meer.",
    next: "Bekijk je mail en agenda hieronder bij Koppelingen, of vraag ARIA \"wat staat er in mijn inbox?\".",
  },
  {
    id: "microsoft",
    name: "Outlook",
    brands: ["microsoft"],
    category: "werk",
    lead: "Breng je Outlook-mail, agenda en OneDrive naar ARNET OS. Versturen en afspraken maken gebeurt alleen na jouw goedkeuring.",
    method: "oauth",
    theme: T.microsoft,
    can: ["Ongelezen Outlook-mail lezen en beantwoorden", "Je Outlook-agenda lezen en een afspraak voorstellen", "OneDrive-bestanden naar de Learning Studio zetten"],
    rights: [["Je mail lezen", "Mail.Read"], ["Mail versturen, alleen na jouw goedkeuring", "Mail.Send"], ["Agenda lezen en een afspraak voorstellen", "Calendars.ReadWrite"], ["Bestanden in OneDrive lezen", "Files.Read"]],
    prepare: [
      { text: "Maak een gratis app-registratie: persoonlijke én werkaccounts, platform \"Mobiele en desktoptoepassingen\", omleiding http://localhost.", link: { label: "Microsoft Entra openen", url: "https://entra.microsoft.com/#view/Microsoft_AAD_RegisteredApps/ApplicationsListBlade" } },
      { text: "Kopieer de toepassings-ID (client-ID); die vul je bij Koppelen in." },
    ],
    connectHere: "microsoft",
    options: mailOptions("microsoft"),
    test: "inbox",
    tip: "Tip: Microsoft vraagt nu nog je eigen app-registratie; dat is eenmalig en gratis.",
    next: "Bekijk je mail en agenda hieronder bij Koppelingen.",
  },
  {
    id: "meta",
    name: "Instagram en Facebook",
    brands: ["instagram", "facebook"],
    category: "marketing",
    lead: "Plan posts op je Facebook-pagina en het Instagram-bedrijfsaccount dat eraan hangt. Elke post vraagt jouw goedkeuring.",
    method: "sleutel",
    theme: T.meta,
    can: ["Posts uit de contentkalender inplannen op Facebook en Instagram"],
    rights: [["Posts plaatsen, alleen na jouw goedkeuring per post", "pages_manage_posts"], ["Instagram-bedrijfsaccount gebruiken", "instagram_content_publish"]],
    prepare: [
      { text: "Maak een Meta-app met de rechten pages_manage_posts, pages_read_engagement, instagram_basic en instagram_content_publish.", link: { label: "Meta for Developers openen", url: "https://developers.facebook.com/apps/" } },
      { text: "Maak een paginasleutel (Page access token) en zoek het ID van je pagina op.", link: { label: "Graph API Explorer openen", url: "https://developers.facebook.com/tools/explorer/" } },
    ],
    connectHere: "meta",
    tip: "Tip: Instagram moet een bedrijfs- of creatoraccount zijn dat aan je Facebook-pagina hangt.",
    next: "Plan een post in de Contentkalender; hij wacht dan op jouw goedkeuring.",
  },
  {
    id: "metaads",
    name: "Meta Ads",
    brands: ["meta"],
    category: "marketing",
    lead: "Bekijk de resultaten van je Facebook- en Instagram-advertenties en krijg advies. ARNET verandert niets aan je campagnes zonder jouw goedkeuring.",
    method: "sleutel",
    theme: T.meta,
    can: ["Campagnecijfers lezen: uitgaven, klikken en opbrengst zoals Meta ze meldt", "Advies van de Marketing-agent", "Een campagne pauzeren voorstellen (aparte sleutel, altijd jouw akkoord)"],
    rights: [["Advertentiecijfers lezen", "ads_read"], ["Campagne pauzeren: alleen met aparte sleutel en per keer jouw akkoord", "ads_management"], ["Budget verhogen: nooit automatisch, altijd via Goedkeuringen", "—"]],
    prepare: [{ text: "Maak in Meta Bedrijfsbeheer een systeemgebruiker met alleen leesrechten (ads_read) en kopieer de sleutel en je advertentieaccount-ID.", link: { label: "Meta Bedrijfsbeheer openen", url: "https://business.facebook.com/settings/system-users" } }],
    setup: { page: "settings", focus: "marketing", label: "Instellingen → Marketing" },
    test: "metaads",
    tip: "Tip: begin met alleen lezen. Pauzeren kun je later aanzetten; het vraagt dan elke keer jouw akkoord.",
    next: "Bekijk je campagnes bij Analytics → Marketing.",
  },
  {
    id: "notion",
    name: "Notion",
    brands: ["notion"],
    category: "werk",
    lead: "Zoek Notion-pagina's en zet ze in de Learning Studio. Een nieuwe pagina maken gebeurt alleen na jouw goedkeuring.",
    method: "sleutel",
    theme: T.notion,
    can: ["Pagina's zoeken en in de Learning Studio zetten", "Een nieuwe pagina maken (na jouw goedkeuring)"],
    rights: [["Alleen de pagina's die jij met de integratie deelt", "interne integratie"], ["Pagina maken, alleen na jouw goedkeuring", "insert content"]],
    prepare: [
      { text: "Maak een interne integratie en kopieer de sleutel.", link: { label: "Notion-integraties openen", url: "https://www.notion.so/my-integrations" } },
      { text: "Deel daarna in Notion de pagina's die ARNET mag zien met die integratie (••• → Verbindingen)." },
    ],
    connectHere: "notion",
    test: "notion",
    tip: "Tip: ARNET ziet alleen pagina's die je zelf met de integratie deelt.",
    next: "Zoek een pagina bij \"Bestanden en Notion\" op deze pagina.",
  },
  {
    id: "n8n",
    name: "n8n",
    brands: ["n8n"],
    category: "werk",
    lead: "Beheer workflows en uitvoeringen via je eigen n8n Cloud of self-hosted installatie. Uitvoeren via bestaande goedgekeurde webhooks.",
    method: "sleutel",
    theme: { accent: "#ed4b71", soft: "#fff1f5", art: "wave" },
    can: ["Eigen n8n-omgeving met API-sleutel verbinden", "Workflows en uitvoeringen lezen", "Workflows met expliciete bevestiging activeren of deactiveren", "Productiewebhooks via ARNET-goedkeuringen starten"],
    rights: [["Workflows en uitvoeringen lezen", "n8n API"], ["Activeren of deactiveren, alleen na bevestiging", "n8n API"], ["Externe uitvoering vereist ARNET-goedkeuring", "webhook"]],
    prepare: [{ text: "Open n8n → Settings → n8n API om je persoonlijke API-sleutel aan te maken.", link: { label: "n8n API-instructies", url: "https://docs.n8n.io/api/" } }],
    setup: { page: "koppeling", focus: "n8n", label: "n8n beheren" },
    tip: "Tip: maak een aparte n8n-API-sleutel voor ARNET met de minimaal benodigde rechten.",
    notYet: "Echte koppeling met jouw n8n-account en end-to-end uitvoering is nog niet getest; achtergrondacties en workflow-editor zijn niet inbegrepen.",
    next: "Je kunt workflows bekijken, uitvoeringen controleren en goedgekeurde webhooks starten.",
  },
  {
    id: "webhook",
    name: "Zapier, Make en n8n",
    brands: ["zapier", "make", "n8n"],
    category: "werk",
    lead: "Bereik duizenden andere apps (Google Sheets, Slack, Trello, HubSpot) via je eigen zap of scenario. Elk bericht wacht op jouw goedkeuring.",
    method: "webhook",
    theme: T.zapier,
    can: ["Gegevens naar je zap of scenario sturen, na jouw goedkeuring", "Hooguit 5 webhook-adressen"],
    rights: [["Berichten versturen naar jouw webhook, per keer jouw akkoord", "webhook"], ["Het adres staat alleen in de keyring (het is geheim)", "keyring"]],
    prepare: [
      { text: "Zapier: \"Webhooks by Zapier → Catch Hook\".", link: { label: "Zapier openen", url: "https://zapier.com/apps/webhook/integrations" } },
      { text: "Make: \"Webhooks → Custom webhook\".", link: { label: "Uitleg van Make", url: "https://www.make.com/en/help/tools/webhooks" } },
      { text: "n8n: een \"Webhook\"-stap, productie-URL kopiëren.", link: { label: "Uitleg van n8n", url: "https://docs.n8n.io/integrations/builtin/core-nodes/n8n-nodes-base.webhook/" } },
    ],
    setup: { page: "apps", focus: "webhooks", label: "Koppelingen → Zapier, Make en n8n" },
    tip: "Tip: geef elke webhook een duidelijke naam, bijv. \"Zapier: bestellingen naar Sheets\".",
    next: "Laat een agent of ARIA iets naar je webhook sturen; dat wacht op jouw goedkeuring.",
  },
  {
    id: "shopify",
    name: "Shopify",
    brands: ["shopify"],
    category: "verkoop",
    lead: "Bestellingen, producten en voorraad van je webshop in ARNET OS. ARNET leest alleen; het verandert niets in je winkel.",
    method: "sleutel",
    theme: T.shopify,
    can: ["Bestellingen, omzet, producten en voorraad lezen", "Echte cijfers op het Dashboard en in Finance"],
    rights: [["Bestellingen, producten en voorraad lezen", "read_orders, read_products, read_inventory"], ["Iets wijzigen in je winkel", "nooit"]],
    prepare: [
      { text: "Maak in je Shopify-beheer een eigen app met alleen leesrechten en installeer hem.", link: { label: "Uitleg van Shopify", url: "https://help.shopify.com/en/manual/apps/app-types/custom-apps" } },
      { text: "Kopieer de Admin API-sleutel (shpat_…) en je winkeladres (jouwwinkel.myshopify.com)." },
    ],
    setup: { page: "settings", focus: "webshop", label: "Instellingen → Webshop" },
    test: "shopify",
    tip: "Tip: na het koppelen haalt ARNET 60 dagen bestellingen op; daarna zie je echte omzet op het Dashboard.",
    next: "Bekijk Webshop of het Dashboard.",
  },
  {
    id: "youtube",
    name: "YouTube",
    brands: ["youtube"],
    category: "marketing",
    lead: "Productvideo's uploaden en de weergaven bijhouden. Plaatsen gebeurt alleen na jouw goedkeuring.",
    method: "oauth",
    theme: T.youtube,
    can: ["Video's uploaden (na jouw goedkeuring)", "Weergaven, likes en reacties lezen"],
    rights: [["Video's uploaden, per video jouw akkoord", "youtube.upload"], ["Statistieken lezen", "youtube.readonly"]],
    prepare: [{ text: "Maak in Google Cloud een OAuth-client (Desktop-app) en zet de YouTube Data API aan.", link: { label: "Google Cloud openen", url: "https://console.cloud.google.com/apis/library/youtube.googleapis.com" } }],
    setup: { page: "growth", label: "Groei → Kanalen" },
    tip: "Tip: begin met video's op \"niet vermeld\" en zet ze zelf openbaar.",
    next: "Maak een productvideo bij Groei.",
  },
  {
    id: "tiktok",
    name: "TikTok",
    brands: ["tiktok"],
    category: "marketing",
    lead: "Video's als concept naar je TikTok-inbox sturen. Plaatsen doe je zelf in de app; ARNET plaatst niets zonder jou.",
    method: "oauth",
    theme: T.tiktok,
    can: ["Video naar je TikTok-inbox sturen als concept (na jouw goedkeuring)"],
    rights: [["Video uploaden naar je inbox", "video.upload"], ["Zelf plaatsen", "nooit"]],
    prepare: [{ text: "Maak een TikTok-app met Content Posting API en vul client key en secret in.", link: { label: "TikTok for Developers", url: "https://developers.tiktok.com/apps" } }],
    setup: { page: "growth", label: "Groei → Kanalen" },
    tip: "Tip: de video komt als concept in je TikTok-app; daar kies je muziek en plaats je hem.",
    next: "Maak een video bij Groei en kies TikTok.",
  },
  {
    id: "pinterest",
    name: "Pinterest",
    brands: ["pinterest"],
    category: "marketing",
    lead: "Pins met je productvideo's plaatsen, na jouw goedkeuring per pin.",
    method: "oauth",
    theme: T.pinterest,
    can: ["Een pin plaatsen op je bord (na jouw goedkeuring)"],
    rights: [["Pins maken, per pin jouw akkoord", "pins:write"], ["Je borden lezen", "boards:read"]],
    prepare: [{ text: "Maak een Pinterest-app en vul het app-ID en secret in.", link: { label: "Pinterest Developers", url: "https://developers.pinterest.com/apps/" } }],
    setup: { page: "growth", label: "Groei → Kanalen" },
    tip: "Tip: begin in de sandbox van Pinterest om te oefenen.",
    next: "Plaats een pin vanuit Groei.",
  },
  {
    id: "analytics",
    name: "Google Analytics",
    brands: ["googleanalytics"],
    category: "marketing",
    lead: "Bezoekers en conversie van je webshop uit Google Analytics en Search Console, alleen lezen.",
    method: "oauth",
    theme: T.analytics,
    can: ["Bezoeken, conversie en zoekwoorden lezen", "Conversie op het Dashboard"],
    rights: [["Analytics lezen", "analytics.readonly"], ["Search Console lezen", "webmasters.readonly"]],
    prepare: [{ text: "Gebruik hetzelfde Google Cloud-project als YouTube en zet de Analytics Data API aan.", link: { label: "Google Cloud openen", url: "https://console.cloud.google.com/apis/library/analyticsdata.googleapis.com" } }],
    setup: { page: "growth", label: "Groei → Meten" },
    tip: "Tip: vul je property-ID en je Search Console-site in; daarna zie je conversie op het Dashboard.",
    next: "Bekijk Analytics.",
  },
  {
    id: "twitch",
    name: "Twitch",
    brands: ["twitch"],
    category: "stream",
    lead: "Lees de chat van je kanaal mee terwijl je live bent en laat de Stream-assistent vragen voor je klaarzetten. ARNET stuurt nooit een chatbericht.",
    method: "openbaar",
    theme: T.twitch,
    can: ["Chat meelezen tijdens je stream, alleen lezen", "Vragen uit de chat laten klaarzetten door de Stream-assistent", "Je geplande streams in Livestream en de contentkalender"],
    rights: [["Openbare chat lezen (zonder in te loggen)", "anoniem"], ["Chatberichten versturen", "nooit"]],
    prepare: [{ text: "Je hebt alleen je kanaalnaam nodig, bijv. twitch.tv/jouwkanaal." }],
    setup: { page: "settings", focus: "livestream", label: "Instellingen → Livestream" },
    notYet: "Streammeldingen, clips en kanaalcijfers: kan pas met inloggen bij Twitch (een eigen Twitch-app).",
    tip: "Tip: zet de Stream-assistent aan; dan mis je geen vraag terwijl je live bent.",
    next: "Open Livestream tijdens je stream.",
  },
  {
    id: "obs",
    name: "OBS Studio",
    brands: ["obs"],
    category: "stream",
    lead: "ARNET ziet of je live bent of opneemt en waarschuwt bij haperingen, via OBS op je eigen computer.",
    method: "lokaal",
    theme: null,
    can: ["Zien of je live bent of opneemt", "Waarschuwen bij weggevallen beelden"],
    rights: [["Status van OBS lezen", "obs-websocket"], ["Je stream starten of stoppen", "nooit vanzelf"]],
    prepare: [{ text: "Zet in OBS Extra → WebSocket-serverinstellingen de server aan en kopieer het wachtwoord." }],
    setup: { page: "settings", focus: "livestream", label: "Instellingen → Livestream" },
    test: "obs",
    tip: "Tip: \"OBS automatisch koppelen\" bij Livestream zoekt de instellingen voor je.",
    next: "Open Livestream.",
  },
  {
    id: "email",
    name: "E-mail (eigen mailserver)",
    brands: [],
    category: "verkoop",
    lead: "Facturen versturen en klantmails lezen via je eigen e-mailadres (SMTP en IMAP).",
    method: "sleutel",
    theme: null,
    can: ["Facturen en herinneringen versturen (na jouw goedkeuring)", "Klantmails lezen en een antwoord laten voorbereiden"],
    rights: [["Mail versturen, per keer jouw akkoord", "SMTP"], ["Inbox lezen (Klantenservice)", "IMAP"]],
    prepare: [{ text: "Zoek bij je mailprovider de SMTP- en IMAP-server op. Gebruik bij Gmail of Outlook een app-wachtwoord." }],
    setup: { page: "settings", focus: "facturen", label: "Instellingen → Facturen en e-mail" },
    test: "smtp",
    tip: "Tip: gebruik een app-wachtwoord, nooit je gewone wachtwoord.",
    next: "Stuur een factuur of open Klantenservice.",
  },
  {
    id: "whatsapp",
    name: "WhatsApp (Meldingen & ARIA-chat)",
    brands: ["whatsapp"],
    category: "account",
    lead: "Ontvang proactieve meldingen via CallMeBot of chat tweerichtings met ARIA via Meta WhatsApp Business Cloud API.",
    method: "sleutel",
    theme: T.whatsapp,
    can: ["Meldingen sturen: goedkeuringen, budget, briefing", "Tweerichtings chatten met ARIA & opdrachten na JA-bevestiging"],
    rights: [["Berichten naar toegestane nummers (whitelist)", "Meta Cloud API / CallMeBot"], ["Onbekende nummers & groepschats", "stilzwijgend genegeerd"]],
    prepare: [
      { text: "Voor alleen meldingen: vraag een gratis CallMeBot-sleutel aan.", link: { label: "Uitleg van CallMeBot", url: "https://www.callmebot.com/blog/free-api-whatsapp-messages/" } },
      { text: "Voor tweerichtings-chat met ARIA: vul bij Instellingen → Meldingen je Meta Cloud API sleutels, whitelist en webhook-URL in." },
    ],
    setup: { page: "settings", focus: "meldingen", label: "Instellingen → Meldingen" },
    test: "melding",
    tip: "Tip: uitvoerende opdrachten via WhatsApp worden pas gestart nadat jij expliciet JA antwoordt.",
    next: "Stel je WhatsApp-koppeling en stille uren in bij Meldingen.",
  },
  {
    id: "supabase",
    name: "ARNET-account (Supabase)",
    brands: ["supabase"],
    category: "account",
    lead: "Inloggen met je ARNET-account. Je bedrijfsgegevens blijven op je eigen computer.",
    method: "sleutel",
    theme: T.supabase,
    can: ["Inloggen met je ARNET-account", "Je organisatie en rol zien"],
    rights: [["Je inlogsessie", "auth"], ["Je bedrijfsgegevens", "blijven op je computer"]],
    prepare: [{ text: "Vul het Supabase-adres en de anon-sleutel van het ARNET-project in." }],
    setup: { page: "settings", focus: "account", label: "Instellingen → ARNET-account" },
    test: "supabase",
    tip: "Tip: je wachtwoord wordt nooit bewaard; alleen de inlogsessie, in de keyring.",
    next: "Log in bij Instellingen → ARNET-account.",
  },
  {
    id: "ollama",
    name: "Ollama (gratis, op je computer)",
    brands: ["ollama"],
    category: "ai",
    lead: "Gratis AI op je eigen computer, zonder internet en zonder kosten.",
    method: "lokaal",
    theme: null,
    can: ["Je agents en ARIA laten werken zonder kosten", "Modellen downloaden en beheren bij AI kiezen"],
    rights: [["Alles blijft op je computer", "lokaal"], ["Kosten", "€ 0"]],
    prepare: [{ text: "Installeer Ollama en download een model.", link: { label: "ollama.com openen", url: "https://ollama.com/download" } }],
    setup: { page: "aiconnect", label: "AI kiezen" },
    test: "ollama",
    tip: "Tip: begin met Qwen2.5 3B; met 7B of meer zijn antwoorden slimmer maar trager.",
    next: "Kies bij AI kiezen je model.",
  },
  ...aiManifests,
];

export const CATEGORY_LABEL: Record<IntegrationCategory, string> = {
  werk: "Mail, agenda en documenten",
  verkoop: "Verkopen en facturen",
  marketing: "Marketing en social",
  stream: "Livestream",
  ai: "AI",
  account: "Account en meldingen",
};

export const METHOD_TEXT: Record<ConnectMethod, string> = {
  oauth: "Inloggen bij de dienst zelf (officieel, OAuth). Je wachtwoord komt nooit in ARNET.",
  sleutel: "Een sleutel uit de dienst plakken. ARNET bewaart hem alleen in de beveiligde opslag van je computer.",
  webhook: "Een webhook-adres uit de dienst plakken. ARNET bewaart het alleen in de keyring (het is geheim).",
  openbaar: "Geen inlog nodig: ARNET leest alleen wat openbaar is.",
  lokaal: "Draait op je eigen computer; er gaat niets naar internet.",
};

export const METHOD_SHORT: Record<ConnectMethod, string> = {
  oauth: "Officieel inloggen",
  sleutel: "Sleutel plakken",
  webhook: "Webhook-adres",
  openbaar: "Geen inlog",
  lokaal: "Op je computer",
};

export const integration = (id: string) => INTEGRATIONS.find((i) => i.id === id);

/** Stappen, aangepast aan de manier van koppelen en wat de dienst kan. */
export function stepsFor(m: IntegrationManifest): string[] {
  const connect = m.method === "oauth" ? "Inloggen" : m.method === "openbaar" ? "Kanaal" : m.method === "lokaal" ? "Instellen" : m.method === "webhook" ? "Adres" : "Sleutel";
  return ["Overzicht", connect, ...(m.options?.length ? ["Kiezen"] : []), "Controleren"];
}

export interface StatusSources {
  overview: AppsOverview | null;
  settings: Settings | null;
  secrets: SecretStatus[];
  channels: GrowthChannel[];
}

const stored = (s: SecretStatus[], name: SecretName) => s.some((x) => x.name === name && x.stored);

/**
 * De echte stand van een koppeling uit wat ARNET weet. "verbonden" = gekoppeld account of een
 * geverifieerd kanaal; "ingesteld" = gegevens staan er, maar ARNET heeft nog niet bewezen dat het
 * werkt (gebruik dan Verbinding testen); "niet" = niets ingevuld.
 */
export function statusOf(m: IntegrationManifest, src: StatusSources): { status: IntegrationStatus; account?: string } {
  const s = src.settings;
  const acc = (app: string) => src.overview?.accounts.find((a) => a.app === app);
  const ch = (id: string) => src.channels.find((c) => c.id === id);
  const fromChannel = (id: string) => {
    const c = ch(id);
    return c && (c.status === "verbonden_lezen" || c.status === "verbonden_plaatsen") ? "verbonden" : "niet";
  };
  // App-catalogus (B101): "ingesteld" alleen als er een webhook met de naam van de app is; of die
  // echt bij de app aankomt, bepaalt de zap of het scenario (dus nooit "verbonden").
  if (m.id.startsWith("app:")) {
    const hook = src.overview?.webhooks.find((w) => w.name.toLowerCase().includes(m.name.toLowerCase()));
    return hook ? { status: "ingesteld", account: `Webhook "${hook.name}"` } : { status: "niet" };
  }
  switch (m.id) {
    case "google":
    case "microsoft":
    case "meta":
    case "notion": {
      const a = acc(m.id);
      return a ? { status: "verbonden", account: a.account } : { status: "niet" };
    }
    case "n8n":
      return stored(src.secrets, "n8n_base_url") && stored(src.secrets, "n8n_api_key") ? { status: "ingesteld" } : { status: "niet" };
    case "webhook": {
      const n = src.overview?.webhooks.length ?? 0;
      return n ? { status: "verbonden", account: src.overview!.webhooks.map((w) => w.name).join(", ") } : { status: "niet" };
    }
    case "shopify":
      return s?.shopify_shop && stored(src.secrets, "shopify_access_token") ? { status: "ingesteld", account: s.shopify_shop } : { status: "niet" };
    case "metaads":
      return s?.meta_ad_account_id && stored(src.secrets, "meta_access_token") ? { status: "ingesteld", account: s.meta_ad_account_id } : { status: "niet" };
    case "youtube":
    case "tiktok":
    case "pinterest":
      return { status: fromChannel(m.id) };
    case "analytics":
      return stored(src.secrets, "google_measure_refresh_token") ? { status: "verbonden", account: s?.ga4_property_id || undefined } : { status: "niet" };
    case "twitch":
      return s?.twitch_channel ? { status: "ingesteld", account: s.twitch_channel } : { status: "niet" };
    case "obs":
      return s?.obs_enabled ? { status: "ingesteld", account: s.obs_url } : { status: "niet" };
    case "email":
      return s?.smtp_host && stored(src.secrets, "smtp_password") ? { status: "ingesteld", account: s.company_email || s.smtp_username } : { status: "niet" };
    case "whatsapp": {
      const hasMeta = stored(src.secrets, "whatsapp_access_token") && stored(src.secrets, "whatsapp_phone_number_id");
      const hasCallMeBot = Boolean(s?.whatsapp_phone) && stored(src.secrets, "callmebot_api_key");
      const masked = s?.whatsapp_phone ? s.whatsapp_phone.replace(/\d(?=\d{3})/g, "•") : undefined;
      if (hasMeta) return { status: "ingesteld", account: masked ? `Tweerichting · ${masked}` : "Meta Cloud API" };
      if (hasCallMeBot) return { status: "ingesteld", account: masked };
      return { status: "niet" };
    }
    case "supabase":
      return stored(src.secrets, "supabase_refresh_token") ? { status: "verbonden" } : s?.supabase_url ? { status: "ingesteld" } : { status: "niet" };
    case "ollama":
      return s?.ai_provider === "ollama" ? { status: "ingesteld", account: s.ai_model || "standaardmodel" } : { status: "niet" };
    default: {
      if (m.id.startsWith("ai-")) {
        const p = AI_PROVIDERS.find((x) => `ai-${x.id}` === m.id);
        const key = p?.secret ? stored(src.secrets, p.secret as SecretName) : false;
        const chosen = s?.ai_provider === p?.id;
        return key || (p?.id === "compatibel" && s?.ai_compat_url) ? { status: "ingesteld", account: chosen ? `standaard-AI${s?.ai_model ? ` · ${s.ai_model}` : ""}` : undefined } : { status: "niet" };
      }
      return { status: "niet" };
    }
  }
}
