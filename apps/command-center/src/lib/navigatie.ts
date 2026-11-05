// Indeling van ARNET in zeven hoofdgroepen (B73). Elke bestaande pagina heeft precies één plek;
// niets is weggehaald. Zoeken (Ctrl/Cmd + K) vindt elke pagina ook op naam en trefwoord.

import {
  Activity,
  AudioLines,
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
  Wallet,
  Workflow,
  type LucideIcon,
} from "lucide-react";

export type Page =
  | "dashboard"
  | "workspace"
  | "launcher"
  | "projects"
  | "creative"
  | "learning"
  | "voice"
  | "apps"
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

export type GroupId = "home" | "ai" | "apps" | "workflows" | "projects" | "activity" | "settings";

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
  dashboard: { label: "Home", icon: House, group: "home", hint: "Je overzicht van vandaag", keywords: "dashboard start overzicht" },
  workspace: { label: "Overzicht", icon: BotMessageSquare, group: "ai", hint: "Al je agents en wat ze doen", keywords: "ai workspace agents status" },
  agents: { label: "Agents", icon: Bot, group: "ai", hint: "Agents instellen, opdrachten en limieten", keywords: "opdracht budget limiet autonomie" },
  learning: { label: "Learning Studio", icon: GraduationCap, group: "ai", hint: "Agents slimmer maken met je eigen kennis", keywords: "kennis leren bronnen", color: "#8b5cf6" },
  voice: { label: "Voice Studio", icon: AudioLines, group: "ai", hint: "Praten met je agents, stemmen en voice-overs", keywords: "spraak stem microfoon voorlezen voice-over whisper piper", color: "#dc2626" },
  aiconnect: { label: "AI Connect", icon: Cpu, group: "ai", hint: "Kies je AI, lokale modellen, AI-koppeling", keywords: "ollama openai claude gemini mcp model", color: "#6366f1" },
  launcher: { label: "Alle applicaties", icon: LayoutGrid, group: "apps", hint: "Alles wat ARNET kan", keywords: "apps programma's" },
  webshop: { label: "Webshop", icon: Store, group: "apps", hint: "Shopify: bestellingen, producten, voorraad", keywords: "shopify bestellingen producten voorraad", color: "#2563eb" },
  growth: { label: "Groei", icon: TrendingUp, group: "apps", hint: "Groeiplannen, video's en experimenten", keywords: "youtube tiktok pinterest experiment", color: "#16a34a" },
  marketing: { label: "Marketing", icon: Megaphone, group: "apps", hint: "Advertenties, SEO, contentkalender", keywords: "meta advertenties seo campagne utm contentkalender", color: "#db2777" },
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
  video: { label: "Video", icon: Clapperboard, group: "apps", hint: "Video's maken en bewerken", keywords: "film shorts ondertitels", color: "#e11d48" },
  stream: { label: "Livestream", icon: Radio, group: "apps", hint: "Streams plannen, OBS, clips", keywords: "twitch obs stream clips", color: "#9333ea" },
  creative: { label: "Creative Studio", icon: Sparkles, group: "apps", hint: "Afbeeldingen en video's maken met AI", keywords: "afbeelding beeld ai video storyboard", color: "#a855f7" },
  browser: { label: "Browser", icon: Globe, group: "apps", hint: "Websites en AI-diensten openen", keywords: "internet web ai hub", color: "#0ea5e9" },
  tasks: { label: "Taken", icon: ListChecks, group: "workflows", hint: "Werkstromen, taken en automatiseringen", keywords: "werkstroom workflow taak automatisering planner planning schema herhalen iedere elke" },
  apps: { label: "Koppelingen", icon: Plug, group: "workflows", hint: "Gmail, Outlook, agenda, Notion, Zapier", keywords: "apps gmail outlook agenda notion zapier make n8n webhook drive onedrive instagram facebook" },
  projects: { label: "Projecten", icon: FolderOpen, group: "projects", hint: "Je projecten op één plek", keywords: "project map storyboard" },
  approvals: { label: "Goedkeuringen", icon: CheckCircle2, group: "activity", hint: "Wat op jouw akkoord wacht", keywords: "akkoord goedkeuren" },
  notifications: { label: "Meldingen", icon: Bell, group: "activity", hint: "Berichten en waarschuwingen", keywords: "melding bericht whatsapp" },
  log: { label: "Actielogboek", icon: ScrollText, group: "activity", hint: "Alles wat er gebeurde: wie, wat, wanneer", keywords: "logboek geschiedenis" },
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
  { id: "home", label: "Home", icon: House, pages: ["dashboard"] },
  { id: "ai", label: "AI Workspace", icon: BotMessageSquare, pages: ["workspace", "agents", "learning", "voice", "aiconnect"] },
  {
    id: "apps",
    label: "Applicaties",
    icon: LayoutGrid,
    pages: ["launcher", "webshop", "growth", "marketing", "dropshipping", "support", "relations", "finance", "invoices", "quotes", "purchases", "bookkeeping", "bank", "ledger", "hours", "video", "stream", "creative", "browser"],
  },
  { id: "workflows", label: "Workflows", icon: Workflow, pages: ["tasks", "apps"] },
  { id: "projects", label: "Projecten", icon: FolderOpen, pages: ["projects"] },
  { id: "activity", label: "Activiteit", icon: Activity, pages: ["approvals", "notifications", "log"] },
  { id: "settings", label: "Instellingen", icon: Settings, pages: ["settings"] },
];

/** Pagina's die in elke editie staan (kern van ARNET). */
const CORE: Page[] = ["dashboard", "workspace", "launcher", "projects", "learning", "voice", "apps", "aiconnect", "browser", "agents", "tasks", "approvals", "notifications", "log", "settings"];

/** Pagina's in de eenvoudige modus (B69): de rest blijft bereikbaar via Applicaties en zoeken. */
export const SIMPLE_PAGES: Page[] = ["dashboard", "workspace", "launcher", "projects", "apps", "agents", "tasks", "approvals", "webshop", "invoices", "marketing", "notifications", "log", "settings"];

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
