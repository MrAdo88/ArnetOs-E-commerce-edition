import type { Agent, Approval, EmergencyStop, Task, WorkItem } from "../lib/types";

export type AgentState = "bezig" | "wacht" | "letop" | "rust" | "gepauzeerd";

export const STATE_LABEL: Record<AgentState, string> = {
  bezig: "Bezig",
  wacht: "Wacht op jou",
  letop: "Let op",
  rust: "Rust",
  gepauzeerd: "Gepauzeerd",
};

const ACTIVE: WorkItem["state"][] = ["RUNNING", "VERIFYING", "QUEUED"];

/**
 * De echte toestand van een agent (B73), afgeleid uit zijn werk, taken en goedkeuringen.
 * Nooit verzonnen: zonder werk is een agent in rust; de noodstop gaat voor alles.
 */
export function agentState(agent: Agent, work: WorkItem[], tasks: Task[], approvals: Approval[], stop: EmergencyStop | null): AgentState {
  if (stop?.active) return "gepauzeerd";
  const mine = work.filter((w) => w.agent_id === agent.id);
  if (approvals.some((a) => a.agent_id === agent.id && a.status === "wacht") || mine.some((w) => w.state === "APPROVAL_REQUIRED")) return "wacht";
  if (mine.some((w) => ACTIVE.includes(w.state)) || tasks.some((t) => t.agent_id === agent.id && t.status === "bezig")) return "bezig";
  if (agent.signal || mine.some((w) => w.state === "BLOCKED")) return "letop";
  return "rust";
}

/** Voortgang van het lopende werk: afgeronde deelstappen / alle deelstappen; null als dat niet bekend is. */
export function workProgress(root: WorkItem, work: WorkItem[]): number | null {
  const children = work.filter((w) => w.parent_id === root.id);
  if (children.length === 0) return root.state === "COMPLETED" ? 100 : null;
  return Math.round((children.filter((c) => c.state === "COMPLETED").length / children.length) * 100);
}

/** Huidig werk van een agent: eerst wat loopt of wacht, anders het laatste. */
export function currentWork(agentId: string, work: WorkItem[]): WorkItem | null {
  const mine = work.filter((w) => w.agent_id === agentId && w.parent_id === null);
  const busy = mine.find((w) => [...ACTIVE, "APPROVAL_REQUIRED", "BLOCKED"].includes(w.state));
  return busy ?? mine.sort((a, b) => b.updated_at.localeCompare(a.updated_at))[0] ?? null;
}

const HUES = [
  ["#f472b6", "#7c3aed"],
  ["#f59e0b", "#b45309"],
  ["#34d399", "#0f766e"],
  ["#60a5fa", "#1d4ed8"],
  ["#a78bfa", "#5b21b6"],
  ["#22d3ee", "#0e7490"],
  ["#fb7185", "#be123c"],
  ["#facc15", "#a16207"],
];

function hueOf(id: string) {
  let h = 0;
  for (const c of id) h = (h * 31 + c.charCodeAt(0)) >>> 0;
  return HUES[h % HUES.length];
}

/**
 * Agentfiguur (eigen tekening, geen foto) met een ring die de echte status toont. De beweging
 * (ademen, draaien, pulseren) stopt als de gebruiker of het systeem minder beweging wil.
 */
export function AgentAvatar({ id, state, size = 40, label }: { id: string; state: AgentState; size?: number; label?: string }) {
  const [a, b] = hueOf(id);
  const gid = `ag-${id.replace(/[^a-z0-9]/gi, "")}`;
  return (
    <span className={`agent-avatar state-${state}`} style={{ width: size, height: size }} role={label ? "img" : undefined} aria-label={label} aria-hidden={label ? undefined : true}>
      <svg viewBox="0 0 100 100" width="100%" height="100%">
        <defs>
          <radialGradient id={gid} cx=".5" cy=".3" r=".9">
            <stop offset="0" stopColor={a} />
            <stop offset="1" stopColor={b} />
          </radialGradient>
        </defs>
        <circle cx="50" cy="50" r="50" fill={`url(#${gid})`} />
        <circle cx="50" cy="40" r="17" fill="#ffffff" opacity=".88" />
        <path d="M18 100 Q20 66 50 64 Q80 66 82 100 Z" fill="#0f172a" />
        <path d="M38 66 L50 78 L62 66" stroke={a} strokeWidth="3" fill="none" />
      </svg>
    </span>
  );
}
