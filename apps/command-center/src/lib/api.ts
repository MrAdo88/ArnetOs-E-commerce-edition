// Verbinding met de Rust-kant (Tauri). Buiten Tauri (browser, tests) wordt een
// nep-backend in het geheugen gebruikt, zodat de interface zonder app te bekijken is.

import { invoke } from "@tauri-apps/api/core";
import type { CheckResult, EmergencyStop, LogEntry, SecretName, SecretStatus, Settings } from "./types";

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
};

const SECRET_LABELS: Record<SecretName, string> = {
  openai_api_key: "OpenAI API-sleutel",
  anthropic_api_key: "Claude (Anthropic) API-sleutel",
  supabase_anon_key: "Supabase anon-sleutel",
};

/** Nep-backend met dezelfde regels als de Rust-kant (validatie, logboek). */
export function createMockBackend(): Backend {
  let settings: Settings = {
    ai_provider: "ollama",
    ollama_url: "http://localhost:11434",
    supabase_url: "",
    demo_mode: true,
  };
  const secrets = new Set<SecretName>();
  let stop: EmergencyStop = { active: false, since: null, reason: null };
  const log: LogEntry[] = [];
  const append = (action: string, detail: string) =>
    log.push({ time: new Date().toISOString(), actor: "gebruiker", action, detail });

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
      if (next.demo_mode !== settings.demo_mode)
        changes.push(`Demo-modus: ${settings.demo_mode ? "aan" : "uit"} → ${next.demo_mode ? "aan" : "uit"}`);
      if (next.ollama_url !== settings.ollama_url)
        changes.push(`Ollama-adres: ${settings.ollama_url} → ${next.ollama_url}`);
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
        ? { active, since: new Date().toISOString(), reason: reason.trim() || "Geen reden opgegeven" }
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
