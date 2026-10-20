export type AiProvider = "ollama" | "openai" | "anthropic";

export interface Settings {
  ai_provider: AiProvider;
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
