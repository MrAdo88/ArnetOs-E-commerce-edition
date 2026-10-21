import type { ApprovalStatus, TaskStatus } from "./types";

type Tone = "ok" | "off" | "demo" | "danger" | "planned";

export const TASK_STATUS: Record<TaskStatus, { label: string; tone: Tone }> = {
  nieuw: { label: "Nieuw", tone: "off" },
  bezig: { label: "Bezig", tone: "planned" },
  wacht_op_goedkeuring: { label: "Wacht op jou", tone: "demo" },
  klaar: { label: "Klaar", tone: "ok" },
  mislukt: { label: "Mislukt", tone: "danger" },
  afgewezen: { label: "Afgewezen", tone: "off" },
  geblokkeerd: { label: "Geblokkeerd", tone: "danger" },
};

export const APPROVAL_STATUS: Record<ApprovalStatus, { label: string; tone: Tone }> = {
  wacht: { label: "Wacht op jou", tone: "demo" },
  goedgekeurd: { label: "Goedgekeurd", tone: "ok" },
  automatisch: { label: "Automatisch goedgekeurd", tone: "ok" },
  afgewezen: { label: "Afgewezen", tone: "off" },
  geblokkeerd: { label: "Geblokkeerd door limiet", tone: "danger" },
};
