// Neuraal web (B157): rekenregels voor het levende web op het dashboard.
// Alles komt uit echte gegevens van de kern (agents, werk, werkstappen, goedkeuringen,
// logboek, geheugen, Studio-opdrachten, koppelingen). Niets verzinnen: onbekend is
// "onbekend", geen koppeling is "niet gekoppeld", en zonder echte voortgang geen percentage.

import { agentState, type AgentState } from "./agentState";
import type { Agent, AppAccount, Approval, CreativeJob, EmergencyStop, LogEntry, MemoryCount, SecretStatus, Task, WorkItem, WorkStep, WorkTool } from "./types";

export type NodeId =
  | "aria"
  | "agents"
  | "kennis"
  | "tools"
  | "integraties"
  | "n8n"
  | "studio"
  | "ecommerce"
  | "router"
  | "geheugen"
  | "computer"
  | "planning"
  | "web";

/** Volgorde rond de kern (met de klok mee, ARIA bovenaan). */
export const NODE_ORDER: NodeId[] = ["aria", "agents", "kennis", "tools", "integraties", "n8n", "studio", "ecommerce", "router", "geheugen", "computer", "planning", "web"];

export type NodeState =
  | "onbekend" // status kon niet worden gelezen
  | "uit" // niet gekoppeld / niet ingesteld
  | "rust"
  | "actief"
  | "bezig"
  | "zoekt"
  | "denkt"
  | "tool"
  | "sync"
  | "wacht"
  | "akkoord"
  | "klaar"
  | "fout"
  | "luistert"
  | "spreekt"
  | "gepauzeerd";

/** Kleur per toestand (RGB), gedeeld door tekening en labels. */
export const STATE_RGB: Record<NodeState, string> = {
  onbekend: "120,128,140",
  uit: "110,118,130",
  rust: "96,165,250",
  actief: "52,211,153",
  bezig: "56,189,248",
  zoekt: "34,211,238",
  denkt: "168,85,247",
  tool: "59,130,246",
  sync: "167,139,250",
  wacht: "217,145,40",
  akkoord: "245,158,11",
  klaar: "74,222,128",
  fout: "244,63,94",
  luistert: "34,211,238",
  spreekt: "232,121,249",
  gepauzeerd: "148,140,120",
};

/** Hoe "levend" een toestand is (0 = stil, 1 = vol licht); stuurt gloed en deeltjes. */
export const STATE_ENERGY: Record<NodeState, number> = {
  onbekend: 0,
  uit: 0,
  rust: 0.12,
  actief: 0.45,
  bezig: 0.85,
  zoekt: 1,
  denkt: 0.9,
  tool: 0.95,
  sync: 0.7,
  wacht: 0.25,
  akkoord: 0.5,
  klaar: 0.6,
  fout: 0.5,
  luistert: 0.7,
  spreekt: 0.8,
  gepauzeerd: 0.05,
};

export const STATE_WORD: Record<NodeState, string> = {
  onbekend: "Onbekend",
  uit: "Niet gekoppeld",
  rust: "Rust",
  actief: "Actief",
  bezig: "Bezig",
  zoekt: "Zoekt",
  denkt: "Denkt",
  tool: "Tool loopt",
  sync: "Synchroniseert",
  wacht: "Wacht",
  akkoord: "Wacht op jouw akkoord",
  klaar: "Klaar",
  fout: "Fout",
  luistert: "Luistert",
  spreekt: "Spreekt",
  gepauzeerd: "Gepauzeerd",
};

export type VoiceMode = "stil" | "luistert" | "verwerkt" | "spreekt";

/** Momentopname van alles wat het web toont. `null` = niet gelezen / niet beschikbaar. */
export interface NeuralSnapshot {
  agents: Agent[] | null;
  work: WorkItem[] | null;
  tasks: Task[] | null;
  approvals: Approval[] | null;
  /** Werkstappen van lopend hoofdwerk (sleutel: id van het hoofdwerk). */
  steps: Record<number, WorkStep[]> | null;
  log: LogEntry[] | null;
  tools: WorkTool[] | null;
  memory: MemoryCount[] | null;
  creative: CreativeJob[] | null;
  accounts: AppAccount[] | null;
  secrets: SecretStatus[] | null;
  /** Is de gekozen AI klaar? null = nog onbekend. */
  aiReady: boolean | null;
  aiNote: string;
  shopLinked: boolean | null;
  stop: EmergencyStop | null;
  voice: VoiceMode;
}

export const EMPTY_SNAPSHOT: NeuralSnapshot = {
  agents: null,
  work: null,
  tasks: null,
  approvals: null,
  steps: null,
  log: null,
  tools: null,
  memory: null,
  creative: null,
  accounts: null,
  secrets: null,
  aiReady: null,
  aiNote: "",
  shopLinked: null,
  stop: null,
  voice: "stil",
};

export interface NodeView {
  id: NodeId;
  title: string;
  /** Wat het onderdeel is (uitleg in het detailpaneel). */
  role: string;
  state: NodeState;
  /** Korte status onder de naam. */
  label: string;
  /** Lopende taak (titel), als die er echt is. */
  task: string | null;
  agents: string[];
  tools: string[];
  problems: string[];
  /** Echte voortgang 0–100 (alleen als de kern die kent), anders null. */
  progress: number | null;
}

export interface AgentView {
  id: string;
  name: string;
  avatar: string;
  state: AgentState;
  task: string | null;
}

/** Werk dat zo lang niet veranderde, telt niet meer als "bezig" (geen eeuwig actieve taken). */
export const STALE_MS = 20 * 60 * 1000;
/** Zo lang blijft een mislukte taak als fout zichtbaar (tenzij opnieuw gestart). */
export const ERROR_WINDOW_MS = 30 * 60 * 1000;
/** Zo lang licht een afgeronde stap of taak groen op. */
export const DONE_GLOW_MS = 2 * 60 * 1000;
/** Een werkstap telt zo lang als "nu bezig". */
export const STEP_LIVE_MS = 90 * 1000;

const ACTIVE: WorkItem["state"][] = ["QUEUED", "RUNNING", "VERIFYING"];

/** Bij welk onderdeel een tool hoort (op het voorvoegsel van de tool-id uit `werk.rs`). */
export function nodeForTool(tool: string | null): NodeId {
  const prefix = (tool ?? "").split(".")[0].toLowerCase();
  switch (prefix) {
    case "web":
    case "onderzoek":
    case "research":
    case "browser":
    case "github":
      return "web";
    case "studio":
    case "creative":
      return "studio";
    case "apps":
    case "berichten":
    case "google":
    case "microsoft":
    case "notion":
    case "meta":
      return "integraties";
    case "n8n":
      return "n8n";
    case "groei":
    case "shopify":
    case "winkel":
    case "dropshipping":
    case "marketing":
      return "ecommerce";
    case "geheugen":
    case "memory":
      return "geheugen";
    case "project":
    case "kopie":
    case "code":
    case "aria":
    case "bestanden":
    case "desktop":
      return "computer";
    case "team":
    case "agents":
      return "agents";
    case "kennis":
    case "brain":
    case "leren":
      return "kennis";
    default:
      return "tools";
  }
}

const ms = (iso: string | null | undefined) => (iso ? Date.parse(iso) : NaN);
const recent = (iso: string | null | undefined, now: number, windowMs: number) => {
  const t = ms(iso);
  return Number.isFinite(t) && now - t <= windowMs;
};

/** Lopend werk dat de laatste STALE_MS nog veranderde. */
export function isLive(w: WorkItem, now: number): boolean {
  return ACTIVE.includes(w.state) && recent(w.updated_at, now, STALE_MS);
}

/** Alle recente werkstappen (alleen van lopend werk), nieuwste eerst. */
function liveSteps(s: NeuralSnapshot, now: number): (WorkStep & { root: number })[] {
  const out: (WorkStep & { root: number })[] = [];
  for (const [root, list] of Object.entries(s.steps ?? {})) {
    for (const st of list) if (recent(st.at, now, STEP_LIVE_MS)) out.push({ ...st, root: Number(root) });
  }
  return out.sort((a, b) => b.at.localeCompare(a.at));
}

function plural(n: number, one: string, many: string) {
  return `${n} ${n === 1 ? one : many}`;
}

export function agentViews(s: NeuralSnapshot, now: number): AgentView[] {
  const work = s.work ?? [];
  return (s.agents ?? [])
    .filter((a) => a.status !== "gearchiveerd" && a.status !== "sjabloon")
    .map((a) => {
      let state = agentState(a, work, s.tasks ?? [], s.approvals ?? [], s.stop, now);
      const mine = work.filter((w) => w.agent_id === a.id && w.parent_id === null);
      // Stilstaand werk is geen "bezig": eerlijk tonen als wachten.
      if (state === "bezig" && !mine.some((w) => isLive(w, now)) && !(s.tasks ?? []).some((t) => t.agent_id === a.id && t.status === "bezig")) state = "letop";
      const cur = mine.find((w) => ACTIVE.includes(w.state) || w.state === "APPROVAL_REQUIRED" || w.state === "BLOCKED");
      return { id: a.id, name: a.name, avatar: a.avatar, state, task: cur?.title ?? null };
    });
}

/** Leidt de toestand van elk onderdeel af uit de momentopname. Puur: zelfde invoer = zelfde uitvoer. */
export function deriveNodes(s: NeuralSnapshot, now = Date.now()): NodeView[] {
  const work = s.work ?? [];
  const roots = work.filter((w) => w.parent_id === null);
  const live = roots.filter((w) => isLive(w, now));
  const stale = roots.filter((w) => ACTIVE.includes(w.state) && !isLive(w, now));
  const failed = roots.filter((w) => w.state === "FAILED" && recent(w.updated_at, now, ERROR_WINDOW_MS));
  const steps = liveSteps(s, now);
  const stepsFor = (id: NodeId) => steps.filter((st) => st.kind === "gereedschap" && nodeForTool(st.tool) === id);
  const failedStep = (id: NodeId) => stepsFor(id).find((st) => !st.ok);
  const agentsList = agentViews(s, now);
  const pausedAll = !!s.stop?.active;
  const waitingApprovals = (s.approvals ?? []).filter((a) => a.status === "wacht");
  const logRecent = (re: RegExp, windowMs = DONE_GLOW_MS) => (s.log ?? []).find((e) => re.test(`${e.action} ${e.detail}`) && recent(e.time, now, windowMs));

  const base = (id: NodeId, title: string, role: string): NodeView => ({ id, title, role, state: "rust", label: "Rust", task: null, agents: [], tools: [], problems: [], progress: null });

  /** Tool-onderdeel: tool loopt → `active`, mislukte stap → fout. */
  const toolish = (n: NodeView, active: NodeState) => {
    const mine = stepsFor(n.id);
    if (mine.length === 0) return false;
    const bad = failedStep(n.id);
    n.tools = [...new Set(mine.map((m) => m.tool ?? ""))].filter(Boolean);
    n.task = roots.find((r) => r.id === mine[0].root)?.title ?? null;
    n.agents = [...new Set(mine.map((m) => roots.find((r) => r.id === m.root)?.agent_name ?? ""))].filter(Boolean);
    if (bad) {
      n.state = "fout";
      n.label = `Fout: ${bad.tool ?? "tool"}`;
      n.problems.push(bad.output.slice(0, 160));
    } else {
      n.state = active;
      n.label = `${STATE_WORD[active]}: ${mine[0].tool}`;
    }
    return true;
  };

  // ARIA
  const aria = base("aria", "ARIA", "Je hoofdassistent: neemt opdrachten aan en geeft ze door aan agents.");
  const ariaWork = live.filter((w) => w.created_by === "aria");
  if (s.voice === "luistert") Object.assign(aria, { state: "luistert", label: "Luistert" });
  else if (s.voice === "spreekt") Object.assign(aria, { state: "spreekt", label: "Spreekt" });
  else if (s.voice === "verwerkt") Object.assign(aria, { state: "denkt", label: "Verwerkt je vraag" });
  else if (ariaWork.length) Object.assign(aria, { state: "bezig", label: `Gaf ${plural(ariaWork.length, "taak", "taken")} door`, task: ariaWork[0].title });
  else if (s.aiReady === false) Object.assign(aria, { state: "wacht", label: "AI niet klaar" });
  else if (s.aiReady === true) Object.assign(aria, { state: "actief", label: "Klaar voor je vraag" });
  else Object.assign(aria, { state: "onbekend", label: "Status laden…" });
  if (s.aiReady === false) aria.problems.push(s.aiNote || "De gekozen AI is nog niet klaar.");

  // Agents
  const agents = base("agents", "Agents", "Je AI-team. Elke agent licht op als hij echt werkt.");
  if (s.agents === null) Object.assign(agents, { state: "onbekend", label: "Status niet beschikbaar" });
  else {
    const count = (st: AgentState) => agentsList.filter((a) => a.state === st).length;
    const parts = [
      count("bezig") && `${count("bezig")} werkt`,
      count("wacht") && `${count("wacht")} wacht`,
      count("letop") && `${count("letop")} let op`,
      count("voltooid") && `${count("voltooid")} klaar`,
      // Mislukt blijft zichtbaar in het label, ook als "wacht op akkoord" voorgaat (B166).
      failed.length && `${failed.length} mislukt`,
    ].filter(Boolean) as string[];
    agents.agents = agentsList.filter((a) => a.state !== "rust").map((a) => a.name);
    agents.task = live[0]?.title ?? null;
    agents.tools = [...new Set(steps.map((st) => st.tool ?? "").filter(Boolean))];
    if (failed.length) agents.problems.push(...failed.map((f) => `Mislukt: ${f.title} (${f.agent_name})`));
    if (stale.length) agents.problems.push(...stale.map((f) => `Staat al lang stil: ${f.title}`));
    for (const a of agentsList) if (a.state === "letop" && a.task) agents.problems.push(`${a.name}: ${a.task}`);
    if (pausedAll) Object.assign(agents, { state: "gepauzeerd", label: "Noodstop actief" });
    else if (count("wacht")) Object.assign(agents, { state: "akkoord", label: parts.join(", ") });
    else if (count("bezig")) Object.assign(agents, { state: "bezig", label: parts.join(", ") });
    else if (failed.length) Object.assign(agents, { state: "fout", label: `${plural(failed.length, "taak", "taken")} mislukt` });
    else if (count("letop")) Object.assign(agents, { state: "wacht", label: parts.join(", ") });
    else if (count("voltooid")) Object.assign(agents, { state: "klaar", label: parts.join(", ") });
    else Object.assign(agents, { state: agentsList.length ? "rust" : "uit", label: agentsList.length ? `${agentsList.length} in rust` : "Nog geen agents" });
  }

  // Kennis (Learning Studio / Brain)
  const kennis = base("kennis", "Kennis", "De kennisbank en Learning Studio.");
  if (!toolish(kennis, "zoekt") && logRecent(/kennis|brain|les(sen)?\b|leren/i)) Object.assign(kennis, { state: "actief", label: "Net bijgewerkt" });

  // Tools / MCP
  const tools = base("tools", "Tools / MCP", "De gereedschappen die agents mogen gebruiken.");
  if (s.tools === null) Object.assign(tools, { state: "onbekend", label: "Lijst niet beschikbaar" });
  else {
    tools.label = `${plural(s.tools.length, "tool", "tools")} beschikbaar`;
    const other = steps.filter((st) => st.kind === "gereedschap" && nodeForTool(st.tool) === "tools");
    if (other.length) {
      const bad = other.find((st) => !st.ok);
      tools.tools = [...new Set(other.map((o) => o.tool ?? ""))].filter(Boolean);
      tools.task = roots.find((r) => r.id === other[0].root)?.title ?? null;
      if (bad) Object.assign(tools, { state: "fout", label: `Fout: ${bad.tool}`, problems: [bad.output.slice(0, 160)] });
      else Object.assign(tools, { state: "tool", label: `Tool loopt: ${other[0].tool}` });
    }
  }

  // Integraties (apps-koppelingen)
  const integraties = base("integraties", "Integraties", "Gekoppelde diensten zoals Google, Microsoft, Meta en Notion.");
  if (s.accounts === null) Object.assign(integraties, { state: "onbekend", label: "Status niet beschikbaar" });
  else if (!toolish(integraties, "tool")) {
    const names = [...new Set(s.accounts.map((a) => a.app))];
    if (names.length) Object.assign(integraties, { state: "actief", label: `${names.join(", ")} gekoppeld` });
    else Object.assign(integraties, { state: "uit", label: "Niet gekoppeld" });
  }

  // n8n
  const n8n = base("n8n", "n8n", "Workflows in je eigen n8n.");
  if (s.secrets === null) Object.assign(n8n, { state: "onbekend", label: "Status niet beschikbaar" });
  else if (!toolish(n8n, "tool")) {
    const has = (name: string) => s.secrets!.some((x) => x.name === name && x.stored);
    if (has("n8n_api_key") && has("n8n_base_url")) Object.assign(n8n, { state: "rust", label: "Ingesteld" });
    else Object.assign(n8n, { state: "uit", label: "Niet gekoppeld" });
  }

  // Creative Studio
  const studio = base("studio", "Creative Studio", "Beelden, video en audio maken.");
  if (s.creative === null) Object.assign(studio, { state: "onbekend", label: "Status niet beschikbaar" });
  else if (!toolish(studio, "tool")) {
    const busy = s.creative.find((j) => j.state === "bezig");
    const queued = s.creative.filter((j) => j.state === "wachtrij");
    const bad = s.creative.find((j) => j.state === "mislukt" && recent(j.finished_at, now, ERROR_WINDOW_MS));
    const done = s.creative.find((j) => j.state === "klaar" && recent(j.finished_at, now, DONE_GLOW_MS));
    if (busy) Object.assign(studio, { state: "bezig", label: `Maakt ${busy.kind}`, task: busy.message || busy.kind, progress: busy.progress > 0 && busy.progress < 100 ? Math.round(busy.progress) : null });
    else if (bad) Object.assign(studio, { state: "fout", label: "Opdracht mislukt", problems: [bad.message] });
    else if (queued.length) Object.assign(studio, { state: "wacht", label: `${queued.length} in de wachtrij` });
    else if (done) Object.assign(studio, { state: "klaar", label: "Klaar" });
  }

  // E-commerce
  const ecommerce = base("ecommerce", "E-commerce", "Je webshop, bestellingen en groei.");
  const shopApprovals = waitingApprovals.filter((a) => a.kind === "uitgave" || /shop|winkel/i.test(a.platform ?? ""));
  if (!toolish(ecommerce, "tool")) {
    if (shopApprovals.length) Object.assign(ecommerce, { state: "akkoord", label: `${plural(shopApprovals.length, "akkoord", "akkoorden")} nodig`, task: shopApprovals[0].title });
    else if (s.shopLinked === true) Object.assign(ecommerce, { state: "actief", label: "Webshop gekoppeld" });
    else if (s.shopLinked === false) Object.assign(ecommerce, { state: "uit", label: "Webshop niet gekoppeld" });
    else Object.assign(ecommerce, { state: "onbekend", label: "Status laden…" });
  }

  // Modelrouter
  const router = base("router", "Modelrouter", "Kiest welk AI-model een vraag beantwoordt.");
  const modelStep = steps.find((st) => st.kind === "model");
  if (modelStep) Object.assign(router, { state: "denkt", label: "Model denkt", task: roots.find((r) => r.id === modelStep.root)?.title ?? null });
  else if (s.aiReady === true) Object.assign(router, { state: "actief", label: "Gereed" });
  else if (s.aiReady === false) Object.assign(router, { state: "uit", label: "AI niet klaar", problems: [s.aiNote] });
  else Object.assign(router, { state: "onbekend", label: "Controleren…" });

  // Geheugen
  const geheugen = base("geheugen", "Geheugen", "Wat agents onthouden; voorstellen tellen pas na jouw akkoord.");
  if (s.memory === null) Object.assign(geheugen, { state: "onbekend", label: "Status niet beschikbaar" });
  else if (!toolish(geheugen, "sync")) {
    const total = s.memory.reduce((n, m) => n + m.goedgekeurd, 0);
    const proposals = s.memory.reduce((n, m) => n + m.voorstellen, 0);
    if (proposals) Object.assign(geheugen, { state: "akkoord", label: `${plural(proposals, "voorstel", "voorstellen")} wacht` });
    else geheugen.label = `${plural(total, "herinnering", "herinneringen")}`;
  }

  // Computerbediening
  const computer = base("computer", "Computerbediening", "ARIA opent apps, bestanden en mappen op deze computer.");
  if (!toolish(computer, "tool") && logRecent(/geopend|bestand|map |app /i)) Object.assign(computer, { state: "actief", label: "Net gebruikt" });

  // Planning
  const planning = base("planning", "Planning", "Taken en werk in de wachtrij.");
  if (s.work === null) Object.assign(planning, { state: "onbekend", label: "Status niet beschikbaar" });
  else {
    const queued = roots.filter((w) => w.state === "QUEUED" && isLive(w, now));
    const justDone = roots.find((w) => w.state === "COMPLETED" && recent(w.updated_at, now, DONE_GLOW_MS));
    if (queued.length) Object.assign(planning, { state: "wacht", label: `${queued.length} in de wachtrij`, task: queued[0].title });
    else if (justDone) Object.assign(planning, { state: "klaar", label: "Taak afgerond", task: justDone.title });
    else if (live.length) Object.assign(planning, { state: "actief", label: `${plural(live.length, "taak", "taken")} loopt` });
  }

  // Webonderzoek
  const web = base("web", "Webonderzoek", "Zoeken en lezen op internet.");
  if (!toolish(web, "zoekt") && logRecent(/webonderzoek|zoekopdracht|onderzoek/i)) Object.assign(web, { state: "actief", label: "Net gezocht" });

  const nodes = [aria, agents, kennis, tools, integraties, n8n, studio, ecommerce, router, geheugen, computer, planning, web];
  if (pausedAll) for (const n of nodes) if (n.id !== "agents" && STATE_ENERGY[n.state] > 0.3) Object.assign(n, { state: "gepauzeerd", label: "Gepauzeerd (noodstop)" });
  return nodes;
}

/** Hoe fel de kern gloeit: 0 (alles rust) … 1 (heel druk). */
export function coreIntensity(nodes: NodeView[]): number {
  const sum = nodes.reduce((n, x) => n + STATE_ENERGY[x.state], 0);
  return Math.max(0.1, Math.min(1, sum / 5));
}

// ---------------------------------------------------------------------------
// Gebeurtenissen: echte overgangen tussen twee momentopnamen.

export type NeuralCategory = "agent" | "model" | "tool" | "memory" | "integration" | "system";
export type NeuralEventState = "idle" | "active" | "processing" | "waiting" | "completed" | "error";

export interface NeuralEvent {
  eventId: string;
  /** Echt tijdstip uit de kern (ms sinds 1970). */
  timestamp: number;
  sourceId: NodeId;
  targetId?: NodeId;
  taskId?: number;
  category: NeuralCategory;
  state: NeuralEventState;
  message: string;
}

export const EVENT_BUFFER = 120;

/** Kleur van een lichtsignaal voor een echte gebeurtenis (gedeeld door het 2D- en het 3D-web). */
export function eventRgb(e: Pick<NeuralEvent, "category" | "state" | "targetId">): string {
  if (e.category === "model") return STATE_RGB.denkt;
  if (e.targetId === "web" && e.state === "processing") return STATE_RGB.zoekt;
  return { idle: STATE_RGB.uit, active: STATE_RGB.bezig, processing: STATE_RGB.tool, waiting: STATE_RGB.akkoord, completed: STATE_RGB.klaar, error: STATE_RGB.fout }[e.state];
}

/**
 * Houdt de vorige momentopname bij en maakt van echte veranderingen gebeurtenissen.
 * De eerste opname (ook na een herstart) is de basis: daar komen geen gebeurtenissen uit,
 * zodat oude taken niet opnieuw "afgaan".
 */
export class NeuralEngine {
  private workSeen = new Map<number, string>();
  private stepSeen = new Set<string>();
  private stepRoots = new Set<number>();
  private approvalSeen = new Set<number>();
  private jobSeen = new Map<number, string>();
  private ids = new Set<string>();
  private baselined = { work: false, approvals: false, jobs: false };
  events: NeuralEvent[] = [];

  /** Verwerkt een nieuwe momentopname en geeft de nieuwe gebeurtenissen terug (oud → nieuw). */
  ingest(s: NeuralSnapshot): NeuralEvent[] {
    const fresh: NeuralEvent[] = [];
    const add = (e: NeuralEvent) => {
      if (this.ids.has(e.eventId)) return;
      if (!Number.isFinite(e.timestamp)) return;
      this.ids.add(e.eventId);
      fresh.push(e);
    };

    if (s.work) {
      const first = !this.baselined.work;
      for (const w of s.work) {
        const key = `${w.state}|${w.updated_at}`;
        const prev = this.workSeen.get(w.id);
        this.workSeen.set(w.id, key);
        if (first || prev === key || w.parent_id !== null) continue;
        const prevState = prev?.split("|")[0];
        if (prevState === w.state) continue;
        const ts = ms(w.updated_at);
        const origin: NodeId = w.created_by === "aria" ? "aria" : "planning";
        const id = `work:${w.id}:${w.state}:${w.updated_at}`;
        const base = { eventId: id, timestamp: ts, taskId: w.id };
        if (prev === undefined && ACTIVE.includes(w.state))
          add({ ...base, sourceId: origin, targetId: "agents", category: "agent", state: "active", message: `${origin === "aria" ? "ARIA" : "Planning"} → ${w.agent_name}: ${w.title}` });
        else if (w.state === "RUNNING" || w.state === "VERIFYING")
          add({ ...base, sourceId: "agents", category: "agent", state: "processing", message: `${w.agent_name} ${w.state === "RUNNING" ? "werkt aan" : "controleert"}: ${w.title}` });
        else if (w.state === "COMPLETED") add({ ...base, sourceId: "agents", targetId: origin, category: "agent", state: "completed", message: `Klaar: ${w.title}` });
        else if (w.state === "FAILED") add({ ...base, sourceId: "agents", targetId: origin, category: "agent", state: "error", message: `Mislukt: ${w.title}` });
        else if (w.state === "APPROVAL_REQUIRED") add({ ...base, sourceId: "agents", targetId: "aria", category: "system", state: "waiting", message: `Wacht op jouw akkoord: ${w.title}` });
        else if (w.state === "BLOCKED") add({ ...base, sourceId: "agents", category: "system", state: "waiting", message: `Geblokkeerd: ${w.title}` });
        else if (w.state === "CANCELLED") add({ ...base, sourceId: "agents", category: "system", state: "idle", message: `Geannuleerd: ${w.title}` });
      }
      // Stappen: alleen nieuwe, en alleen als het hoofdwerk al bekend was (geen herhaling na herstart).
      // De eerste stappenlijst van elk hoofdwerk is de basis (stappen komen los van het werk binnen).
      for (const [root, list] of Object.entries(s.steps ?? {})) {
        const known = this.stepRoots.has(Number(root));
        this.stepRoots.add(Number(root));
        for (const st of list) {
          const key = `${root}:${st.id}`;
          if (this.stepSeen.has(key)) continue;
          this.stepSeen.add(key);
          if (first || !known || st.kind === "notitie") continue;
          const isModel = st.kind === "model";
          add({
            eventId: `step:${key}`,
            timestamp: ms(st.at),
            taskId: Number(root),
            sourceId: "agents",
            targetId: isModel ? "router" : nodeForTool(st.tool),
            category: isModel ? "model" : "tool",
            state: st.kind === "fout" || !st.ok ? "error" : "processing",
            message: isModel ? "Model gevraagd" : `${st.ok && st.kind !== "fout" ? "Tool" : "Tool mislukt"}: ${st.tool ?? st.kind}`,
          });
        }
      }
      this.baselined.work = true;
    }

    if (s.approvals) {
      const first = !this.baselined.approvals;
      for (const a of s.approvals) {
        if (this.approvalSeen.has(a.id)) continue;
        this.approvalSeen.add(a.id);
        if (!first && a.status === "wacht")
          add({ eventId: `approval:${a.id}`, timestamp: ms(a.created_at), sourceId: "agents", targetId: a.kind === "uitgave" ? "ecommerce" : "aria", category: "system", state: "waiting", message: `Akkoord gevraagd: ${a.title}` });
      }
      this.baselined.approvals = true;
    }

    if (s.creative) {
      const first = !this.baselined.jobs;
      for (const j of s.creative) {
        const prev = this.jobSeen.get(j.id);
        this.jobSeen.set(j.id, j.state);
        if (first || prev === j.state) continue;
        const ts = ms(j.finished_at ?? j.started_at ?? j.created_at);
        const state: NeuralEventState = j.state === "klaar" ? "completed" : j.state === "mislukt" ? "error" : j.state === "bezig" ? "processing" : j.state === "geannuleerd" ? "idle" : "waiting";
        add({ eventId: `job:${j.id}:${j.state}`, timestamp: ts, sourceId: "studio", category: "tool", state, message: `Studio (${j.kind}): ${j.state}` });
      }
      this.baselined.jobs = true;
    }

    fresh.sort((a, b) => a.timestamp - b.timestamp);
    this.events = [...this.events, ...fresh].sort((a, b) => a.timestamp - b.timestamp).slice(-EVENT_BUFFER);
    // Begrensd geheugen: de id-set groeit niet eindeloos.
    if (this.ids.size > EVENT_BUFFER * 8) this.ids = new Set([...this.ids].slice(-EVENT_BUFFER * 4));
    if (this.stepSeen.size > 4000) this.stepSeen = new Set([...this.stepSeen].slice(-2000));
    if (this.stepRoots.size > 500) this.stepRoots = new Set([...this.stepRoots].slice(-250));
    return fresh;
  }
}

// ---------------------------------------------------------------------------
// Verloop van één taak: Invoer → ARIA → Agent → Tool → Resultaat.

export interface TimelineStep {
  kind: "invoer" | "aria" | "agent" | "tool" | "resultaat";
  label: string;
  state: "klaar" | "bezig" | "fout" | "open";
  at: string | null;
}

/** Het verloop van het nieuwste hoofdwerk (lopend gaat voor). Null: er is nog geen werk. */
export function timelineFor(work: WorkItem[] | null, steps: Record<number, WorkStep[]> | null, now = Date.now()): TimelineStep[] | null {
  const roots = (work ?? []).filter((w) => w.parent_id === null);
  if (roots.length === 0) return null;
  const byNew = [...roots].sort((a, b) => b.updated_at.localeCompare(a.updated_at));
  const root = byNew.find((w) => isLive(w, now)) ?? byNew[0];
  const done = root.state === "COMPLETED";
  const failed = root.state === "FAILED" || root.state === "CANCELLED";
  const running = ACTIVE.includes(root.state) || root.state === "APPROVAL_REQUIRED" || root.state === "BLOCKED";
  const out: TimelineStep[] = [{ kind: "invoer", label: root.created_by === "aria" || root.created_by === "gebruiker" ? "Jouw opdracht" : `Opdracht (${root.created_by})`, state: "klaar", at: root.created_at }];
  if (root.created_by === "aria") out.push({ kind: "aria", label: "ARIA", state: "klaar", at: root.created_at });
  out.push({ kind: "agent", label: root.agent_name, state: done ? "klaar" : failed ? "fout" : "bezig", at: root.updated_at });
  const tool = [...(steps?.[root.id] ?? [])].filter((st) => st.kind === "gereedschap" || st.kind === "fout").sort((a, b) => b.at.localeCompare(a.at))[0];
  if (tool) out.push({ kind: "tool", label: tool.tool ?? "tool", state: !tool.ok || tool.kind === "fout" ? "fout" : running && recent(tool.at, now, STEP_LIVE_MS) ? "bezig" : "klaar", at: tool.at });
  const resultLabel = done ? "Klaar" : root.state === "FAILED" ? "Mislukt" : root.state === "CANCELLED" ? "Geannuleerd" : root.state === "APPROVAL_REQUIRED" ? "Wacht op jouw akkoord" : root.state === "BLOCKED" ? "Geblokkeerd" : "Resultaat (nog niet)";
  out.push({ kind: "resultaat", label: resultLabel, state: done ? "klaar" : failed ? "fout" : "open", at: done || failed ? root.updated_at : null });
  return out;
}
