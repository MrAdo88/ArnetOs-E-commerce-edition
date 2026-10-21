// Verbinding met de Rust-kant (Tauri). Buiten Tauri (browser, tests) wordt een
// nep-backend in het geheugen gebruikt, zodat de interface zonder app te bekijken is.

import { invoke } from "@tauri-apps/api/core";
import type {
  Agent,
  Approval,
  ApprovalStatus,
  Briefing,
  CheckResult,
  EmergencyStop,
  LogEntry,
  Platform,
  RuntimeInfo,
  SecretName,
  SecretStatus,
  Settings,
  ShopInfo,
  ShopOrder,
  ShopProduct,
  ShopSummary,
  Task,
} from "./types";

export interface Backend {
  getSettings(): Promise<Settings>;
  saveSettings(settings: Settings): Promise<string[]>;
  secretStatus(): Promise<SecretStatus[]>;
  setSecret(name: SecretName, value: string): Promise<void>;
  deleteSecret(name: SecretName): Promise<void>;
  getEmergencyStop(): Promise<EmergencyStop>;
  setEmergencyStop(active: boolean, reason: string): Promise<EmergencyStop>;
  readLog(limit: number): Promise<LogEntry[]>;
  checkOllama(): Promise<CheckResult>;
  testSupabase(): Promise<CheckResult>;
  listAgents(): Promise<Agent[]>;
  setAgentLimits(agentId: string, autoLimitCents: number, hardLimitCents: number | null): Promise<Agent>;
  listPlatforms(): Promise<Platform[]>;
  setPlatformLimit(platform: string, hardLimitCents: number | null): Promise<void>;
  listTasks(limit: number): Promise<Task[]>;
  listApprovals(status: ApprovalStatus | null, limit: number): Promise<Approval[]>;
  decideApproval(id: number, approve: boolean): Promise<Approval>;
  runtimeStatus(): Promise<RuntimeInfo>;
  latestBriefing(): Promise<Briefing | null>;
  clearDemo(): Promise<void>;
  shopifyTest(): Promise<ShopInfo>;
  shopifySyncNow(): Promise<ShopSummary>;
  shopifySummary(): Promise<ShopSummary>;
  shopifyProducts(): Promise<ShopProduct[]>;
  shopifyOrders(limit: number): Promise<ShopOrder[]>;
}

export const tauriBackend: Backend = {
  getSettings: () => invoke("get_settings"),
  saveSettings: (settings) => invoke("save_settings", { settings }),
  secretStatus: () => invoke("secret_status"),
  setSecret: (name, value) => invoke("set_secret", { name, value }),
  deleteSecret: (name) => invoke("delete_secret", { name }),
  getEmergencyStop: () => invoke("get_emergency_stop"),
  setEmergencyStop: (active, reason) => invoke("set_emergency_stop", { active, reason }),
  readLog: (limit) => invoke("read_log", { limit }),
  checkOllama: () => invoke("check_ollama"),
  testSupabase: () => invoke("test_supabase"),
  listAgents: () => invoke("list_agents"),
  setAgentLimits: (agentId, autoLimitCents, hardLimitCents) =>
    invoke("set_agent_limits", { agentId, autoLimitCents, hardLimitCents }),
  listPlatforms: () => invoke("list_platforms"),
  setPlatformLimit: (platform, hardLimitCents) => invoke("set_platform_limit", { platform, hardLimitCents }),
  listTasks: (limit) => invoke("list_tasks", { limit }),
  listApprovals: (status, limit) => invoke("list_approvals", { status, limit }),
  decideApproval: (id, approve) => invoke("decide_approval", { id, approve }),
  runtimeStatus: () => invoke("runtime_status"),
  latestBriefing: () => invoke("latest_briefing"),
  clearDemo: () => invoke("clear_demo"),
  shopifyTest: () => invoke("shopify_test"),
  shopifySyncNow: () => invoke("shopify_sync_now"),
  shopifySummary: () => invoke("shopify_summary"),
  shopifyProducts: () => invoke("shopify_products"),
  shopifyOrders: (limit) => invoke("shopify_orders", { limit }),
};

const SECRET_LABELS: Record<SecretName, string> = {
  openai_api_key: "OpenAI API-sleutel",
  anthropic_api_key: "Claude (Anthropic) API-sleutel",
  supabase_anon_key: "Supabase anon-sleutel",
  shopify_client_secret: "Shopify Client-secret",
  shopify_access_token: "Shopify Admin API-sleutel (oude custom app)",
};

const kpi = () => ({ done: 0, failed: 0, rejected: 0, open: 0, failure_rate: 0, spent_today_cents: 0 });

/** Nep-backend met dezelfde regels als de Rust-kant (validatie, logboek). */
export function createMockBackend(): Backend {
  let settings: Settings = {
    ai_provider: "ollama",
    ai_model: "",
    ollama_url: "http://localhost:11434",
    supabase_url: "",
    demo_mode: true,
    shopify_shop: "",
    shopify_client_id: "",
  };
  let shopSynced = false;
  const emptySummary = (): ShopSummary => ({
    shop_name: null,
    currency: null,
    last_sync: null,
    last_error: null,
    revenue_today_cents: 0,
    orders_today: 0,
    revenue_last_7_days: [0, 0, 0, 0, 0, 0, 0],
    low_stock: [],
    product_count: 0,
  });
  const syncedSummary = (): ShopSummary => ({
    shop_name: "Testwinkel",
    currency: "EUR",
    last_sync: now(),
    last_error: null,
    revenue_today_cents: 4990,
    orders_today: 1,
    revenue_last_7_days: [0, 0, 0, 0, 0, 10000, 4990],
    low_stock: ["Bamboe telefoonhoes"],
    product_count: 2,
  });
  const shopProducts: ShopProduct[] = [
    { id: "1", title: "Bamboe telefoonhoes", status: "ACTIVE", inventory: 3, tracks_inventory: true, price_cents: 2495 },
    { id: "2", title: "Yogamat Pro", status: "ACTIVE", inventory: 40, tracks_inventory: true, price_cents: 3900 },
  ];
  const secrets = new Set<SecretName>();
  let stop: EmergencyStop = { active: false, since: null, reason: null };
  const log: LogEntry[] = [];
  const now = () => new Date().toISOString();
  const append = (action: string, detail: string, actor = "gebruiker") => log.push({ time: now(), actor, action, detail });

  const agents: Agent[] = [
    { id: "ceo", name: "CEO", role: "Verdeelt taken en bewaakt prestaties", phase: 3, auto_limit_cents: 0, hard_limit_cents: 0, kpi: kpi(), signal: null },
    { id: "shopify", name: "Shopify", role: "Producten, voorraad en bestellingen (alleen lezen)", phase: 4, auto_limit_cents: 0, hard_limit_cents: 0, kpi: kpi(), signal: null },
    { id: "marketing", name: "Marketing", role: "Advertenties en campagnes", phase: 6, auto_limit_cents: 0, hard_limit_cents: 10_000, kpi: { ...kpi(), done: 3, open: 1 }, signal: null },
    {
      id: "dropshipping",
      name: "Dropshipping",
      role: "Productonderzoek en leveranciers",
      phase: 6,
      auto_limit_cents: 0,
      hard_limit_cents: 2_500,
      kpi: { ...kpi(), done: 1, failed: 3, failure_rate: 0.75 },
      signal: "Dropshipping onderpresteert: 75% van de taken mislukt (3 van 4).",
    },
  ];
  const platforms: Platform[] = [{ platform: "meta_ads", label: "Meta Ads", hard_limit_cents: null, spent_today_cents: 0 }];
  const tasks: Task[] = [
    { id: 2, agent_id: "marketing", agent_name: "Marketing", title: "Campagne analyseren", detail: "", status: "wacht_op_goedkeuring", demo: true, result: null, created_at: now(), updated_at: now() },
    { id: 1, agent_id: "dropshipping", agent_name: "Dropshipping", title: "Leverancier zoeken", detail: "", status: "mislukt", demo: true, result: "Geen reactie", created_at: now(), updated_at: now() },
  ];
  const approvals: Approval[] = [
    {
      id: 1,
      task_id: 2,
      agent_id: "marketing",
      agent_name: "Marketing",
      kind: "uitgave",
      title: "Meta Ads-dagbudget verhogen",
      detail: "Rendement 34% boven doel.",
      amount_cents: 3_000,
      platform: "meta_ads",
      platform_label: "Meta Ads",
      status: "wacht",
      reason: null,
      created_at: now(),
      decided_at: null,
      decided_by: null,
      executed_at: null,
    },
  ];

  return {
    async getSettings() {
      return { ...settings };
    },
    async saveSettings(next) {
      if (next.supabase_url && !next.supabase_url.startsWith("https://")) {
        throw "Supabase-adres moet beginnen met https://";
      }
      const changes: string[] = [];
      if (next.ai_provider !== settings.ai_provider)
        changes.push(`AI-aanbieder: ${settings.ai_provider} → ${next.ai_provider}`);
      if (next.ai_model !== settings.ai_model)
        changes.push(`AI-model: ${settings.ai_model || "(leeg)"} → ${next.ai_model || "(leeg)"}`);
      if (next.demo_mode !== settings.demo_mode)
        changes.push(`Demo-modus: ${settings.demo_mode ? "aan" : "uit"} → ${next.demo_mode ? "aan" : "uit"}`);
      if (next.ollama_url !== settings.ollama_url)
        changes.push(`Ollama-adres: ${settings.ollama_url} → ${next.ollama_url}`);
      if (next.shopify_shop !== settings.shopify_shop)
        changes.push(`Shopify-winkel: ${settings.shopify_shop || "(leeg)"} → ${next.shopify_shop || "(leeg)"}`);
      if (next.supabase_url !== settings.supabase_url)
        changes.push(`Supabase-adres: ${settings.supabase_url || "(leeg)"} → ${next.supabase_url || "(leeg)"}`);
      changes.forEach((c) => append("Instelling gewijzigd", c));
      settings = { ...next };
      return changes;
    },
    async secretStatus() {
      return (Object.keys(SECRET_LABELS) as SecretName[]).map((name) => ({
        name,
        label: SECRET_LABELS[name],
        stored: secrets.has(name),
      }));
    },
    async setSecret(name, value) {
      if (!value.trim()) throw "De sleutel is leeg";
      secrets.add(name);
      append("Sleutel opgeslagen in keyring", SECRET_LABELS[name]);
    },
    async deleteSecret(name) {
      secrets.delete(name);
      append("Sleutel verwijderd uit keyring", SECRET_LABELS[name]);
    },
    async getEmergencyStop() {
      return { ...stop };
    },
    async setEmergencyStop(active, reason) {
      stop = active
        ? { active, since: now(), reason: reason.trim() || "Geen reden opgegeven" }
        : { active: false, since: null, reason: null };
      append(active ? "Noodstop geactiveerd" : "Noodstop opgeheven", active ? stop.reason ?? "" : reason.trim());
      return { ...stop };
    },
    async readLog(limit) {
      return [...log].reverse().slice(0, limit);
    },
    async checkOllama() {
      return { ok: false, message: "Voorbeeldweergave: geen verbinding met Ollama", models: [] };
    },
    async testSupabase() {
      return { ok: false, message: "Voorbeeldweergave: geen verbinding met Supabase", models: [] };
    },
    async listAgents() {
      return agents.map((a) => ({ ...a, kpi: { ...a.kpi } }));
    },
    async setAgentLimits(agentId, autoLimitCents, hardLimitCents) {
      const a = agents.find((x) => x.id === agentId);
      if (!a) throw `Onbekende agent: ${agentId}`;
      if (hardLimitCents !== null && autoLimitCents > hardLimitCents)
        throw "De automatische limiet mag niet hoger zijn dan de harde limiet";
      a.auto_limit_cents = autoLimitCents;
      a.hard_limit_cents = hardLimitCents;
      append("Limieten gewijzigd", a.name);
      return { ...a };
    },
    async listPlatforms() {
      return platforms.map((p) => ({ ...p }));
    },
    async setPlatformLimit(platform, hardLimitCents) {
      const p = platforms.find((x) => x.platform === platform);
      if (!p) throw `Onbekend platform: ${platform}`;
      p.hard_limit_cents = hardLimitCents;
      append("Platformlimiet gewijzigd", p.label);
    },
    async listTasks(limit) {
      return tasks.slice(0, limit).map((t) => ({ ...t }));
    },
    async listApprovals(status, limit) {
      return approvals.filter((a) => status === null || a.status === status).slice(0, limit).map((a) => ({ ...a }));
    },
    async decideApproval(id, approve) {
      const a = approvals.find((x) => x.id === id);
      if (!a) throw `Goedkeuring ${id} bestaat niet`;
      if (a.status !== "wacht") throw "Deze goedkeuring is al afgehandeld";
      a.status = approve ? "goedgekeurd" : "afgewezen";
      a.decided_at = now();
      a.decided_by = "gebruiker";
      const t = tasks.find((x) => x.id === a.task_id);
      if (t) t.status = approve ? "bezig" : "afgewezen";
      append(approve ? "Goedgekeurd" : "Afgewezen", `${a.agent_name} — ${a.title}`);
      return { ...a };
    },
    async runtimeStatus() {
      return { alive: false, status: null };
    },
    async latestBriefing() {
      return null;
    },
    async clearDemo() {
      tasks.length = 0;
      approvals.length = 0;
      append("Demogegevens gewist", "");
    },
    async shopifyTest() {
      if (!settings.shopify_shop) throw "Vul eerst de winkelnaam in";
      return { name: "Testwinkel", currency: "EUR", domain: settings.shopify_shop };
    },
    async shopifySyncNow() {
      if (!settings.shopify_shop) throw "Vul eerst de winkelnaam in";
      shopSynced = true;
      append("Winkelgegevens gelezen (handmatig)", "Testwinkel: 2 producten");
      return syncedSummary();
    },
    async shopifySummary() {
      return shopSynced ? syncedSummary() : emptySummary();
    },
    async shopifyProducts() {
      return shopSynced ? shopProducts.map((p) => ({ ...p })) : [];
    },
    async shopifyOrders() {
      return shopSynced
        ? [{ id: "1", name: "#1001", created_at: now(), financial_status: "PAID", cancelled: false, total_cents: 4990 }]
        : [];
    },
  };
}

const inTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

export const backend: Backend = inTauri ? tauriBackend : createMockBackend();

/** Tauri geeft fouten als tekst terug; maak er altijd een leesbare melding van. */
export function errorText(e: unknown): string {
  if (typeof e === "string") return e;
  if (e instanceof Error) return e.message;
  return "Onbekende fout";
}
