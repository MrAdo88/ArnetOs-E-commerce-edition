// Indeling van ARNET volgens het goedgekeurde Command Workspace-ontwerp (B92, vervangt B73):
// Dashboard, Mijn Werk, Agents, Apps, Browser, Projecten, Automatiseringen, Analytics, Bestanden,
// AI Studio en Workspaces. Elke bestaande pagina heeft precies één plek; niets is weggehaald.
// Instellingen staat in de bovenbalk. Zoeken (Ctrl/Cmd + K) vindt elke pagina op naam en trefwoord.

import {
  AudioLines,
  HardDriveDownload,
  ChartColumn,
  Bell,
  BookOpen,
  BookText,
  Bot,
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
  ScrollText,
  Settings,
  Sparkles,
  Store,
  TrendingUp,
  Users,
  UsersRound,
  WandSparkles,
  Wallet,
  LayoutDashboard,
  SquareCheckBig,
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

export type GroupId = "home" | "werk" | "ai" | "apps" | "browser" | "projects" | "automations" | "analytics" | "files" | "studio" | "workspaces" | "settings";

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
  dashboard: { label: "Dashboard", icon: House, group: "home", hint: "Je overzicht van vandaag", keywords: "home start overzicht" },
  automations: { label: "Automatiseringen", icon: Zap, group: "automations", hint: "Taken die vanzelf op vaste tijden draaien", keywords: "planner planning schema herhalen iedere elke automatisch", color: "#f59e0b" },
  files: { label: "Bestanden", icon: FolderOpen, group: "files", hint: "Wat ARNET voor je maakte en bewaarde", keywords: "documenten pdf export map", color: "#3b82f6" },
  downloads: { label: "Downloads", icon: HardDriveDownload, group: "files", hint: "Downloads en installaties met voortgang", keywords: "download installeren voortgang model update wachtrij", color: "#14b8a6" },
  sessies: { label: "Sessies", icon: MessagesSquare, group: "ai", hint: "Werksessies met ARIA en je agents: zoeken, vastpinnen, archiveren en live meekijken", keywords: "sessie gesprek chat werkplek uaw geschiedenis zoeken archief" },
  workspace: { label: "Overzicht", icon: BotMessageSquare, group: "ai", hint: "Al je agents en wat ze doen", keywords: "ai workspace agents status" },
  team: { label: "Mijn team", icon: UsersRound, group: "ai", hint: "Je eigen team: agents toevoegen, aanpassen, pauzeren en archiveren", keywords: "team persoonlijk agent toevoegen dupliceren archiveren specialist" },
  welkom: { label: "Mijn team personaliseren", icon: WandSparkles, group: "ai", hint: "De openingswizard: taal, account, bedrijf, doelen en je team", keywords: "wizard welkom onboarding taal account personaliseren" },
  agents: { label: "Agents", icon: Bot, group: "ai", hint: "Agents instellen, opdrachten en limieten", keywords: "opdracht budget limiet autonomie" },
  learning: { label: "Learning Studio", icon: GraduationCap, group: "ai", hint: "Agents slimmer maken met je eigen kennis", keywords: "kennis leren bronnen", color: "#8b5cf6" },
  voice: { label: "Voice Studio", icon: AudioLines, group: "studio", hint: "Praten met je agents, stemmen en voice-overs", keywords: "spraak stem microfoon voorlezen voice-over whisper piper", color: "#dc2626" },
  aiconnect: { label: "AI Connect", icon: Cpu, group: "ai", hint: "Kies je AI, lokale modellen, AI-koppeling", keywords: "ollama openai claude gemini mcp model", color: "#6366f1" },
  launcher: { label: "Alle applicaties", icon: LayoutGrid, group: "apps", hint: "Alles wat ARNET kan", keywords: "apps programma's" },
  webshop: { label: "Webshop", icon: Store, group: "apps", hint: "Shopify: bestellingen, producten, voorraad", keywords: "shopify bestellingen producten voorraad", color: "#2563eb" },
  growth: { label: "Groei", icon: TrendingUp, group: "analytics", hint: "Groeiplannen, video's en experimenten", keywords: "youtube tiktok pinterest experiment", color: "#16a34a" },
  marketing: { label: "Marketing", icon: Megaphone, group: "analytics", hint: "Advertenties, SEO, contentkalender", keywords: "meta advertenties seo campagne utm contentkalender", color: "#db2777" },
  dropshipping: { label: "Dropshipping", icon: Package, group: "apps", hint: "Leveranciers en bestellingen doorzetten", keywords: "leverancier", color: "#ea580c" },
  support: { label: "Klantenservice", icon: Headphones, group: "apps", hint: "Klantvragen en antwoorden", keywords: "mail klant vraag", color: "#0d9488" },
  relations: { label: "Relaties", icon: Users, group: "apps", hint: "Klanten en leveranciers", keywords: "crm klanten contacten", color: "#0891b2" },
  finance: { label: "Financiën", icon: Wallet, group: "apps", hint: "Winst, kosten en rapporten", keywords: "winst kosten marge", color: "#059669" },
  invoices: { label: "Facturen", icon: FileText, group: "apps", hint: "Facturen maken en versturen", keywords: "factuur betaling", color: "#0ea5e9" },
  quotes: { label: "Offertes", icon: ClipboardList, group: "apps", hint: "Offertes maken", keywords: "offerte", color: "#0284c7" },
  purchases: { label: "Inkoop", icon: Inbox, group: "apps", hint: "Inkoopfacturen en betalen", keywords: "inkoopfactuur te betalen", color: "#64748b" },
  bookkeeping: { label: "Boekhouding", icon: BookOpen, group: "apps", hint: "Kasboek, btw-aangifte, export", keywords: "btw aangifte kasboek auditfile", color: "#7c3aed" },
  bank: { label: "Bank", icon: Landmark, group: "apps", hint: "Bankafschriften en koppelen", keywords: "bank afschrift", color: "#475569" },
  ledger: { label: "Grootboek", icon: BookText, group: "apps", hint: "Rekeningen, balans en memoriaal", keywords: "balans memoriaal", color: "#4f46e5" },
  hours: { label: "Uren", icon: Clock, group: "apps", hint: "Uren bijhouden en factureren", keywords: "timer tijd", color: "#ca8a04" },
  video: { label: "Video", icon: Clapperboard, group: "studio", hint: "Video's maken en bewerken", keywords: "film shorts ondertitels", color: "#e11d48" },
  stream: { label: "Livestream", icon: Radio, group: "apps", hint: "Streams plannen, OBS, clips", keywords: "twitch obs stream clips", color: "#9333ea" },
  creative: { label: "Creative Studio", icon: Sparkles, group: "studio", hint: "Afbeeldingen en video's maken met AI", keywords: "afbeelding beeld ai video storyboard", color: "#a855f7" },
  browser: { label: "Browser", icon: Globe, group: "browser", hint: "Websites en AI-diensten openen", keywords: "internet web ai hub", color: "#0ea5e9" },
  commander: { label: "Task Commander", icon: ListChecks, group: "werk", hint: "Gewone taal → plan voor meerdere agents; skills en werkstromen", keywords: "plan opdracht plannen skill skills werkstroom werkstromen workflow bibliotheek commander" },
  tasks: { label: "Taken", icon: ListChecks, group: "werk", hint: "Werkstromen en taken van agents", keywords: "werkstroom workflow taak" },
  koppeling: { label: "Koppeling instellen", icon: Plug, group: "apps", hint: "Eén koppeling instellen en beheren", keywords: "koppeling integratie verbinden" },
  serverpack: { label: "Server-pakket", icon: HardDriveDownload, group: "apps", hint: "Zelf gehoste programma's: n8n, Metabase, listmonk", keywords: "server docker podman container n8n metabase listmonk zelf hosten" },
  connectors: { label: "Connectors", icon: Plug, group: "apps", hint: "Software van buiten koppelen via MCP, met een recht per tool", keywords: "mcp connector server tools koppelen programma https rechten" },
  software: { label: "Software-register", icon: LayoutGrid, group: "apps", hint: "Alle software: op je computer, gekoppeld, en wat agents mogen", keywords: "software register programma's tools edities matrix rechten geïnstalleerd" },
  apps: { label: "Koppelingen", icon: Plug, group: "apps", hint: "Gmail, Outlook, agenda, Notion, Zapier", keywords: "apps gmail outlook agenda notion zapier make n8n webhook drive onedrive instagram facebook" },
  projects: { label: "Projecten", icon: FolderOpen, group: "projects", hint: "Je projecten op één plek", keywords: "project map storyboard" },
  approvals: { label: "Goedkeuringen", icon: CheckCircle2, group: "werk", hint: "Wat op jouw akkoord wacht", keywords: "akkoord goedkeuren" },
  notifications: { label: "Meldingen", icon: Bell, group: "werk", hint: "Berichten en waarschuwingen", keywords: "melding bericht whatsapp" },
  log: { label: "Actielogboek", icon: ScrollText, group: "werk", hint: "Alles wat er gebeurde: wie, wat, wanneer", keywords: "logboek geschiedenis" },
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
  { id: "home", label: "Dashboard", icon: House, pages: ["dashboard"] },
  { id: "werk", label: "Mijn Werk", icon: SquareCheckBig, pages: ["tasks", "commander", "approvals", "notifications", "log"] },
  { id: "ai", label: "Agents", icon: Bot, pages: ["workspace", "sessies", "agents", "learning", "aiconnect"] },
  // B211: "Mijn team" (toevoegen/archiveren) zit in het agentscherm achter een knop; geen aparte menuregel meer.
  {
    id: "apps",
    label: "Apps",
    icon: LayoutGrid,
    pages: ["launcher", "apps", "connectors", "software", "serverpack", "webshop", "dropshipping", "support", "relations", "finance", "invoices", "quotes", "purchases", "bookkeeping", "bank", "ledger", "hours", "stream"],
  },
  { id: "browser", label: "Browser", icon: Globe, pages: ["browser"] },
  { id: "projects", label: "Projecten", icon: FolderOpen, pages: ["projects"] },
  { id: "automations", label: "Automatiseringen", icon: Zap, pages: ["automations"] },
  { id: "analytics", label: "Analytics", icon: ChartColumn, pages: ["growth", "marketing"] },
  { id: "files", label: "Bestanden", icon: FolderOpen, pages: ["files", "downloads"] },
  { id: "studio", label: "AI Studio", icon: Sparkles, pages: ["creative", "video", "voice"] },
  /** Workspaces heeft geen eigen pagina: de knop klapt de lijst met workspaces open (zijbalk). */
  { id: "workspaces", label: "Workspaces", icon: LayoutDashboard, pages: [] },
  /** Instellingen: tandwiel in de bovenbalk (niet in de zijbalk). */
  { id: "settings", label: "Instellingen", icon: Settings, pages: ["settings"] },
];

/** Pagina's die in elke editie staan (kern van ARNET). */
const CORE: Page[] = ["koppeling", "dashboard", "team", "welkom", "automations", "files", "downloads", "sessies", "workspace", "launcher", "projects", "learning", "voice", "apps", "connectors", "software", "serverpack", "commander", "aiconnect", "browser", "agents", "tasks", "approvals", "notifications", "log", "settings"];

/** Pagina's in de eenvoudige modus (B69): de rest blijft bereikbaar via Applicaties en zoeken. */
export const SIMPLE_PAGES: Page[] = ["koppeling", "dashboard", "team", "welkom", "automations", "files", "downloads", "browser", "creative", "growth", "sessies", "workspace", "launcher", "projects", "apps", "connectors", "software", "agents", "tasks", "commander", "approvals", "webshop", "invoices", "marketing", "notifications", "log", "settings"];

export function allowedPages(editionPages: string[] | null): Page[] {
  const all = Object.keys(PAGES) as Page[];
  return editionPages ? all.filter((p) => CORE.includes(p) || editionPages.includes(p)) : all;
}

export function groupOf(page: Page): Group {
  return GROUPS.find((g) => g.id === PAGES[page].group)!;
}

/** Standaard in Snel starten als de gebruiker (nog) niets heeft vastgepind. */
export const DEFAULT_QUICK: Page[] = ["webshop", "invoices", "marketing", "video", "creative", "browser", "support", "hours", "stream", "finance"];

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
