export type AiProvider = "ollama" | "openai" | "anthropic";

export interface Settings {
  ai_provider: AiProvider;
  ai_model: string;
  ollama_url: string;
  supabase_url: string;
  demo_mode: boolean;
}

export type SecretName = "openai_api_key" | "anthropic_api_key" | "supabase_anon_key";

export interface SecretStatus {
  name: SecretName;
  label: string;
  stored: boolean;
}

export interface EmergencyStop {
  active: boolean;
  since: string | null;
  reason: string | null;
}

export interface LogEntry {
  time: string;
  actor: string;
  action: string;
  detail: string;
}

export interface CheckResult {
  ok: boolean;
  message: string;
  models: string[];
}

// --- Fase 3: agents, taken, goedkeuringen ---

export interface Kpi {
  done: number;
  failed: number;
  rejected: number;
  open: number;
  failure_rate: number;
  spent_today_cents: number;
}

export interface Agent {
  id: string;
  name: string;
  role: string;
  phase: number;
  auto_limit_cents: number;
  hard_limit_cents: number | null;
  kpi: Kpi;
  signal: string | null;
}

export interface Platform {
  platform: string;
  label: string;
  hard_limit_cents: number | null;
  spent_today_cents: number;
}

export type TaskStatus = "nieuw" | "bezig" | "wacht_op_goedkeuring" | "klaar" | "mislukt" | "afgewezen" | "geblokkeerd";

export interface Task {
  id: number;
  agent_id: string;
  agent_name: string;
  title: string;
  detail: string;
  status: TaskStatus;
  demo: boolean;
  result: string | null;
  created_at: string;
  updated_at: string;
}

export type ApprovalStatus = "wacht" | "goedgekeurd" | "automatisch" | "afgewezen" | "geblokkeerd";

export interface Approval {
  id: number;
  task_id: number;
  agent_id: string;
  agent_name: string;
  kind: "uitgave" | "actie";
  title: string;
  detail: string;
  amount_cents: number | null;
  platform: string | null;
  platform_label: string | null;
  status: ApprovalStatus;
  reason: string | null;
  created_at: string;
  decided_at: string | null;
  decided_by: string | null;
  executed_at: string | null;
}

export interface RuntimeStatus {
  version: string;
  pid: number;
  started_at: string;
  last_tick: string;
  tick_seconds: number;
  paused: boolean;
  demo_mode: boolean;
  last_error: string | null;
}

export interface RuntimeInfo {
  alive: boolean;
  status: RuntimeStatus | null;
}

export interface Briefing {
  day: string;
  source: string;
  text: string;
  created_at: string;
}
