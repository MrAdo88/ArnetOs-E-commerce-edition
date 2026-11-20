// Pure toestand van een agent (B73), los van React, zodat ook lib/neural.ts hem kan gebruiken
// zonder een kringverwijzing via App. AgentAvatar exporteert hem opnieuw.
import type { AgentStatus } from "./avatars";
import type { Agent, Approval, EmergencyStop, Task, WorkItem } from "./types";

export type AgentState = AgentStatus;

export const STATE_LABEL: Record<AgentState, string> = {
  bezig: "Bezig",
  wacht: "Wacht op jou",
  letop: "Let op",
  rust: "Rust",
  gepauzeerd: "Gepauzeerd",
  voltooid: "Klaar",
};

/** Hoe lang een agent na afgerond werk "Klaar" toont (daarna rust). */
export const DONE_WINDOW_MS = 2 * 60 * 1000;

const ACTIVE: WorkItem["state"][] = ["RUNNING", "VERIFYING", "QUEUED"];

/**
 * De echte toestand van ARIA zelf (B228), afgeleid uit het werk dat ARIA heeft uitgezet
 * (`created_by === "aria"`). Nooit verzonnen: zonder werk is ARIA in rust; de noodstop gaat voor alles.
 * Een fout of "klaar" telt twee minuten; daarna keert ARIA terug naar rust.
 */
export function ariaWorkState(work: WorkItem[], stop: EmergencyStop | null, now = Date.now()): AgentState {
  if (stop?.active) return "gepauzeerd";
  const mine = work.filter((w) => w.created_by === "aria");
  const fresh = (w: WorkItem, ms: number) => now - Date.parse(w.updated_at) < ms;
  if (mine.some((w) => w.state === "APPROVAL_REQUIRED")) return "wacht";
  if (mine.some((w) => (w.state === "BLOCKED" || w.state === "FAILED") && fresh(w, DONE_WINDOW_MS))) return "letop";
  // Zelfde grens als het neurale web: werk dat twintig minuten niet veranderde, telt niet als "bezig".
  if (mine.some((w) => ACTIVE.includes(w.state) && fresh(w, 20 * 60 * 1000))) return "bezig";
  const latest = mine.filter((w) => w.parent_id === null).sort((a, b) => b.updated_at.localeCompare(a.updated_at))[0];
  if (latest?.state === "COMPLETED" && fresh(latest, DONE_WINDOW_MS)) return "voltooid";
  return "rust";
}

/**
 * De echte toestand van een agent (B73), afgeleid uit zijn werk, taken en goedkeuringen.
 * Nooit verzonnen: zonder werk is een agent in rust; de noodstop gaat voor alles.
 */
export function agentState(agent: Agent, work: WorkItem[], tasks: Task[], approvals: Approval[], stop: EmergencyStop | null, now = Date.now()): AgentState {
  if (stop?.active) return "gepauzeerd";
  const mine = work.filter((w) => w.agent_id === agent.id);
  if (approvals.some((a) => a.agent_id === agent.id && a.status === "wacht") || mine.some((w) => w.state === "APPROVAL_REQUIRED")) return "wacht";
  if (mine.some((w) => ACTIVE.includes(w.state)) || tasks.some((t) => t.agent_id === agent.id && t.status === "bezig")) return "bezig";
  if (agent.signal || mine.some((w) => w.state === "BLOCKED")) return "letop";
  // Net klaar: het laatste hoofdwerk is afgerond, minder dan twee minuten geleden.
  const latest = mine.filter((w) => w.parent_id === null).sort((a, b) => b.updated_at.localeCompare(a.updated_at))[0];
  if (latest?.state === "COMPLETED" && now - Date.parse(latest.updated_at) < DONE_WINDOW_MS) return "voltooid";
  return "rust";
}

