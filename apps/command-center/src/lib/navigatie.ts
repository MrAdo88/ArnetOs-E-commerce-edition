// Indeling van ARNET "onder één dak" (B332, vervangt de elf groepen van B92): Vandaag, ARIA, Winkel, Geld,
// Klanten en reclame, Hulpjes en Gereedschap, plus Workspaces. Elke bestaande pagina heeft precies één plek;
// niets is weggehaald (controlelijst: docs/FUNCTIELIJST.md).
// Instellingen staat in de bovenbalk. Zoeken (Ctrl/Cmd + K) vindt elke pagina op naam en trefwoord.

import {
  AudioLines,
  HardDriveDownload,
  Bell,
  BookOpen,
  BookText,
  Bot,
  CalendarCheck,
  BotMessageSquare,
  CheckCircle2,
  Clapperboard,
  ClipboardList,
  Clock,
  Cpu,
  FileText,
  FolderOpen,
  Globe,
  GraduationCap,
  Headphones,
  House,
  Inbox,
  Landmark,
  LayoutGrid,
  ListChecks,
  Megaphone,
  Package,
  Plug,
  Radio,
  Rocket,
  ScrollText,
  Settings,
  Sparkles,
  Store,
  TrendingUp,
  Users,
  UsersRound,
  WandSparkles,
  Wallet,
  Wrench,
  LayoutDashboard,
  Zap,
  type LucideIcon,
  MessagesSquare,
} from "lucide-react";

export type Page =
  | "dashboard"
  | "team"
  | "welkom"
  | "automations"
  | "files"
  | "downloads"
  | "koppeling"
  | "workspace"
  | "sessies"
  | "launcher"
  | "projects"
  | "creative"
  | "learning"
  | "voice"
  | "apps"
  | "software"
  | "commander"
  | "connectors"
  | "serverpack"
  | "aiconnect"
  | "browser"
  | "growth"
  | "exposure"
  | "agents"
  | "tasks"
  | "approvals"
  | "webshop"
  | "finance"
  | "bookkeeping"
  | "bank"
  | "ledger"
  | "invoices"
  | "purchases"
  | "quotes"
  | "hours"
  | "relations"
  | "support"
  | "marketing"
  | "dropshipping"
  | "video"
  | "stream"
  | "notifications"
  | "log"
  | "settings";

export type GroupId = "vandaag" | "aria" | "winkel" | "geld" | "klanten" | "exposure" | "hulpjes" | "gereedschap" | "workspaces" | "settings";

export interface PageInfo {
  label: string;
  icon: LucideIcon;
  group: GroupId;
  /** Korte uitleg (zoeken en het overzicht Applicaties). */
  hint: string;
  /** Extra zoekwoorden. */
  keywords?: string;
  /** Kleur van het app-icoon in Snel starten en Applicaties. */
  color?: string;
}

export const PAGES: Record<Page, PageInfo> = {
  dashboard: { label: "Overzicht", icon: House, group: "vandaag", hint: "Je overzicht van vandaag", keywords: "dashboard home start overzicht" },
  automations: { label: "Automatiseringen", icon: Zap, group: "hulpjes", hint: "Tijdschema's en Als-Dan bedrijfsregels (event-triggers)", keywords: "planner planning schema herhalen iedere elke automatisch als dan trigger regel gebeurtenis", color: "#f59e0b" },
  files: { label: "Bestanden", icon: FolderOpen, group: "gereedschap", hint: "Wat ARNET voor je maakte en bewaarde", keywords: "documenten pdf export map", color: "#3b82f6" },
  downloads: { label: "Downloads", icon: HardDriveDownload, group: "gereedschap", hint: "Downloads en installaties met voortgang", keywords: "download installeren voortgang model update wachtrij", color: "#14b8a6" },
  sessies: { label: "Gesprekken", icon: MessagesSquare, group: "aria", hint: "Werksessies met ARIA en je agents: zoeken, vastpinnen, archiveren en live meekijken", keywords: "sessies sessie gesprek chat werkplek uaw geschiedenis zoeken archief" },
  workspace: { label: "Alle hulpjes", icon: BotMessageSquare, group: "hulpjes", hint: "Al je agents en wat ze doen", keywords: "mijn hulpjes overzicht agents ai workspace ai workspace agents status" },
  team: { label: "Mijn team", icon: UsersRound, group: "hulpjes", hint: "Je eigen team: agents toevoegen, aanpassen, pauzeren en archiveren", keywords: "team persoonlijk agent toevoegen dupliceren archiveren specialist" },
  welkom: { label: "Mijn team personaliseren", icon: WandSparkles, group: "hulpjes", hint: "De openingswizard: taal, account, bedrijf, doelen en je team", keywords: "wizard welkom onboarding taal account personaliseren" },
  agents: { label: "Opdrachten en instellingen", icon: Bot, group: "hulpjes", hint: "Agents instellen, opdrachten en limieten", keywords: "hulpjes instellen agents opdracht budget limiet autonomie" },
  learning: { label: "Kennis en leren", icon: GraduationCap, group: "hulpjes", hint: "Agents slimmer maken met je eigen kennis", keywords: "learning studio kennis leren bronnen", color: "#8b5cf6" },
  voice: { label: "Voice Studio", icon: AudioLines, group: "klanten", hint: "Praten met je agents, stemmen en voice-overs", keywords: "spraak stem microfoon voorlezen voice-over whisper piper", color: "#dc2626" },
  aiconnect: { label: "AI kiezen", icon: Cpu, group: "gereedschap", hint: "Kies je AI, lokale modellen, AI-koppeling", keywords: "ai connect ollama openai claude gemini mcp model", color: "#6366f1" },
  launcher: { label: "Alle onderdelen", icon: LayoutGrid, group: "gereedschap", hint: "Alles wat ARNET kan", keywords: "alle applicaties applicaties apps programma's" },
  webshop: { label: "Webshop", icon: Store, group: "winkel", hint: "Shopify: bestellingen, producten, voorraad", keywords: "shopify bestellingen producten voorraad", color: "#2563eb" },
  growth: { label: "Groei", icon: TrendingUp, group: "klanten", hint: "Groeiplannen, video's en experimenten", keywords: "youtube tiktok pinterest experiment", color: "#16a34a" },
  exposure: {
    label: "Exposure",
    icon: Rocket,
    group: "exposure",
    hint: "Clippers & grote accounts zoeken, tarief-outreach, deals, eigen posts en Groot Exposure-Plan",
    keywords: "exposure promo clipper clippers tiktok youtube instagram facebook x snapchat reddit outreach cpm bereik viral media-kit",
    color: "#10b981",
  },
  marketing: { label: "Marketing", icon: Megaphone, group: "klanten", hint: "Advertenties, SEO, contentkalender en Concurrentie-radar", keywords: "meta advertenties seo campagne utm contentkalender concurrent prijsbewaker marktradar", color: "#db2777" },
  dropshipping: { label: "Dropshipping", icon: Package, group: "winkel", hint: "Leveranciers en bestellingen doorzetten", keywords: "leverancier", color: "#ea580c" },
  support: { label: "Klantenservice", icon: Headphones, group: "winkel", hint: "Klantvragen en antwoorden", keywords: "mail klant vraag", color: "#0d9488" },
  relations: { label: "Relaties", icon: Users, group: "klanten", hint: "Klanten, leveranciers en Klant-RFM & Win-Back Radar", keywords: "crm klanten contacten rfm winback vip retentie loyaal", color: "#0891b2" },
  finance: { label: "Financiën", icon: Wallet, group: "geld", hint: "Winst, cashflow-radar, BTW-spaarpot, vaste lasten en CEO-Scorecard", keywords: "winst kosten marge cashflow liquiditeit runway vaste lasten spaarpot btw simulator scorecard gezondheid weekrapport", color: "#059669" },
  invoices: { label: "Facturen", icon: FileText, group: "geld", hint: "Facturen, betalingsherinneringen-keten en terugkerende abonnementen", keywords: "factuur betaling herinneringen aanmaning abonnement retainer terugkerend", color: "#0ea5e9" },
  quotes: { label: "Offertes", icon: ClipboardList, group: "geld", hint: "Offertes maken", keywords: "offerte", color: "#0284c7" },
  purchases: { label: "Inkoop", icon: Inbox, group: "winkel", hint: "Inkoopfacturen en betalen", keywords: "inkoopfactuur te betalen", color: "#64748b" },
  bookkeeping: { label: "Boekhouding", icon: BookOpen, group: "geld", hint: "Kasboek, btw-aangifte, export", keywords: "btw aangifte kasboek auditfile", color: "#7c3aed" },
  bank: { label: "Bank", icon: Landmark, group: "geld", hint: "Bankafschriften en koppelen", keywords: "bank afschrift", color: "#475569" },
  ledger: { label: "Grootboek", icon: BookText, group: "geld", hint: "Rekeningen, balans en memoriaal", keywords: "balans memoriaal", color: "#4f46e5" },
  hours: { label: "Uren", icon: Clock, group: "geld", hint: "Uren bijhouden en factureren", keywords: "timer tijd", color: "#ca8a04" },
  video: { label: "Video", icon: Clapperboard, group: "klanten", hint: "Video's maken en bewerken", keywords: "film shorts ondertitels", color: "#e11d48" },
  stream: { label: "Livestream", icon: Radio, group: "winkel", hint: "Streams plannen, OBS, clips", keywords: "twitch obs stream clips", color: "#9333ea" },
  creative: { label: "Creative Studio", icon: Sparkles, group: "klanten", hint: "Afbeeldingen en video's maken met AI", keywords: "afbeelding beeld ai video storyboard", color: "#a855f7" },
  browser: { label: "Browser", icon: Globe, group: "gereedschap", hint: "Websites en AI-diensten openen", keywords: "internet web ai hub", color: "#0ea5e9" },
  commander: { label: "Plannen", icon: CalendarCheck, group: "aria", hint: "Gewone taal → plan voor meerdere agents; skills en werkstromen", keywords: "task commander plan opdracht plannen skill skills werkstroom werkstromen workflow bibliotheek commander" },
  tasks: { label: "Taken", icon: ListChecks, group: "aria", hint: "Werkstromen en taken van agents", keywords: "werkstroom workflow taak" },
  koppeling: { label: "Koppeling instellen", icon: Plug, group: "gereedschap", hint: "Eén koppeling instellen en beheren", keywords: "koppeling integratie verbinden" },
  serverpack: { label: "Server-pakket", icon: HardDriveDownload, group: "gereedschap", hint: "Zelf gehoste programma's: n8n, Metabase, listmonk", keywords: "server docker podman container n8n metabase listmonk zelf hosten" },
  connectors: { label: "Koppelingen (gevorderd)", icon: Plug, group: "gereedschap", hint: "Software van buiten koppelen via MCP, met een recht per tool", keywords: "connectors mcp connector server tools koppelen programma https rechten" },
  software: { label: "Software-register", icon: LayoutGrid, group: "gereedschap", hint: "Alle software: op je computer, gekoppeld, en wat agents mogen", keywords: "software register programma's tools edities matrix rechten geïnstalleerd" },
  apps: { label: "Koppelingen", icon: Plug, group: "gereedschap", hint: "Gmail, Outlook, agenda, Notion, Zapier", keywords: "apps gmail outlook agenda notion zapier make n8n webhook drive onedrive instagram facebook" },
  projects: { label: "Projecten", icon: FolderOpen, group: "hulpjes", hint: "Je projecten op één plek", keywords: "project map storyboard" },
  approvals: { label: "Goedkeuringen", icon: CheckCircle2, group: "hulpjes", hint: "Wat op jouw akkoord wacht", keywords: "akkoord goedkeuren" },
  notifications: { label: "Meldingen", icon: Bell, group: "vandaag", hint: "Berichten en waarschuwingen", keywords: "melding bericht whatsapp" },
  log: { label: "Actielogboek", icon: ScrollText, group: "vandaag", hint: "Alles wat er gebeurde: wie, wat, wanneer", keywords: "logboek geschiedenis" },
  settings: { label: "Instellingen", icon: Settings, group: "settings", hint: "Bedrijf, AI, koppelingen, updates, weergave", keywords: "instelling sleutel update weergave thema" },
};

export interface Group {
  id: GroupId;
  label: string;
  icon: LucideIcon;
  /** Eerste pagina = waar de groep opent. */
  pages: Page[];
}

export const GROUPS: Group[] = [
  { id: "vandaag", label: "Vandaag", icon: House, pages: ["dashboard", "notifications", "log"] },
  { id: "aria", label: "ARIA", icon: MessagesSquare, pages: ["sessies", "tasks", "commander"] },
  { id: "winkel", label: "Winkel", icon: Store, pages: ["webshop", "support", "dropshipping", "purchases", "stream"] },
  { id: "geld", label: "Geld", icon: Wallet, pages: ["invoices", "quotes", "bank", "bookkeeping", "hours", "finance"] },
  { id: "klanten", label: "Klanten en reclame", icon: Megaphone, pages: ["relations", "marketing", "growth", "creative", "video", "voice"] },
  { id: "exposure", label: "Exposure", icon: Rocket, pages: ["exposure"] },
  // B211: "Mijn team" (toevoegen/archiveren) zit in het agentscherm achter een knop; geen aparte menuregel.
  { id: "hulpjes", label: "Hulpjes", icon: Bot, pages: ["workspace", "approvals", "agents", "automations", "learning", "projects"] },
  { id: "gereedschap", label: "Gereedschap", icon: Wrench, pages: ["files", "browser", "downloads", "launcher", "apps", "aiconnect"] },
  /** Workspaces heeft geen eigen pagina: de knop klapt de lijst met workspaces open (zijbalk). */
  { id: "workspaces", label: "Workspaces", icon: LayoutDashboard, pages: [] },
  /** Instellingen: tandwiel in de bovenbalk (niet in de zijbalk). */
  { id: "settings", label: "Instellingen", icon: Settings, pages: ["settings"] },
];

/** Pagina's die in elke editie staan (kern van ARNET). */
const CORE: Page[] = ["koppeling", "dashboard", "team", "welkom", "automations", "exposure", "files", "downloads", "sessies", "workspace", "launcher", "projects", "learning", "voice", "apps", "connectors", "software", "serverpack", "commander", "aiconnect", "browser", "agents", "tasks", "approvals", "notifications", "log", "settings"];

/** Pagina's in de eenvoudige modus (B69): de rest blijft bereikbaar via Applicaties en zoeken. */
export const SIMPLE_PAGES: Page[] = ["koppeling", "dashboard", "team", "welkom", "automations", "exposure", "files", "downloads", "browser", "creative", "growth", "sessies", "workspace", "launcher", "projects", "apps", "connectors", "software", "agents", "tasks", "commander", "approvals", "webshop", "invoices", "marketing", "notifications", "log", "settings"];

export function allowedPages(editionPages: string[] | null): Page[] {
  const all = Object.keys(PAGES) as Page[];
  return editionPages ? all.filter((p) => CORE.includes(p) || editionPages.includes(p)) : all;
}

/**
 * Samengevoegde schermen (B352): één pagina met tabbladen in plaats van losse, overlappende pagina's. De oude pagina's
 * blijven bestaan (zoeken, vastzetten, links); ze openen als tabblad. De eerste is waar het menu naartoe gaat.
 */
export interface Merged {
  /** Sleutel voor de vertaling (merged.<id>). */
  id: string;
  title: string;
  tabs: { page: Page; label: string }[];
}
export const MERGED: Merged[] = [
  {
    id: "boekhouding",
    title: "Boekhouding",
    tabs: [
      { page: "bookkeeping", label: "Btw en kasboek" },
      { page: "finance", label: "Winst en kosten" },
      { page: "ledger", label: "Grootboek" },
    ],
  },
  {
    id: "koppelingen",
    title: "Koppelingen",
    tabs: [
      { page: "apps", label: "Apps koppelen" },
      { page: "connectors", label: "Gevorderd" },
      { page: "software", label: "Software-overzicht" },
      { page: "serverpack", label: "Eigen server" },
    ],
  },
];

/** Het samengevoegde scherm waar deze pagina een tabblad van is (of niets). */
export function mergedOf(page: Page): Merged | undefined {
  return MERGED.find((m) => m.tabs.some((t) => t.page === page));
}

/** De pagina die in het menu staat voor deze pagina (het eerste tabblad), of de pagina zelf. */
export function menuPageOf(page: Page): Page {
  return mergedOf(page)?.tabs[0].page ?? page;
}

export function groupOf(page: Page): Group {
  return GROUPS.find((g) => g.id === PAGES[page].group)!;
}

/** Standaard in Snel starten als de gebruiker (nog) niets heeft vastgepind. */
export const DEFAULT_QUICK: Page[] = ["exposure", "webshop", "invoices", "marketing", "video", "creative", "browser", "support", "hours", "stream", "finance"];

/** Zoeken op label, uitleg en trefwoorden; de beste treffers eerst. */
export function searchPages(query: string, pages: Page[]): Page[] {
  const q = query.trim().toLowerCase();
  if (!q) return pages;
  const score = (p: Page) => {
    const i = PAGES[p];
    const label = i.label.toLowerCase();
    if (label.startsWith(q)) return 3;
    if (label.includes(q)) return 2;
    if (`${i.hint} ${i.keywords ?? ""} ${groupOf(p).label}`.toLowerCase().includes(q)) return 1;
    return 0;
  };
  return pages
    .map((p) => [p, score(p)] as const)
    .filter(([, s]) => s > 0)
    .sort((a, b) => b[1] - a[1])
    .map(([p]) => p);
}
