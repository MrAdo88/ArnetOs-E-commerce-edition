// Ontwikkelactiviteit (B172): dezelfde regels als arnet-core/src/ontwikkeling.rs, voor de demo-backend.
// Alleen echte stappen uit de takenmotor; niets bedacht.
import type { DevActivity, DevSoort, DevStap, WorkItem, WorkStep } from "./types";

const SECRET = /sk-|sk_live|ghp_|github_pat_|xoxb-|akia|-----begin|shpat_|shpss_|wachtwoord:|password:|api key:|api-sleutel:/i;
const ACTIVE = ["QUEUED", "RUNNING", "VERIFYING", "APPROVAL_REQUIRED", "BLOCKED"];

export function isDevTool(tool: string | null | undefined): boolean {
  const t = tool ?? "";
  return ["github.", "kopie.", "code.", "vaardigheid.", "project."].some((p) => t.startsWith(p)) || t === "web.zoeken";
}

export function devSoort(kind: string, tool: string, ok: boolean): DevSoort {
  if (kind === "goedkeuring") return "akkoord";
  if (!ok) return "fout";
  if (["github.zoeken", "web.zoeken", "vaardigheid.zoeken"].includes(tool)) return "onderzoek";
  if (tool === "github.downloaden") return "download";
  if (["kopie.maken", "kopie.vervangen", "kopie.schrijven"].includes(tool)) return "wijziging";
  if (["kopie.verschil", "kopie.voorstel", "project.voorstel"].includes(tool)) return "voorstel";
  if (["kopie.testen", "project.testen"].includes(tool)) return "test";
  if (tool.startsWith("github.")) return "repository";
  if (tool.startsWith("vaardigheid.")) return "vaardigheid";
  return "analyse";
}

const clip = (s: string, n: number) => {
  const t = s.split(/\s+/).filter(Boolean).join(" ");
  return [...t].length <= n ? t : `${[...t].slice(0, n).join("")}…`;
};

export function devWat(input: string | null): string {
  let v: Record<string, unknown> = {};
  try {
    v = JSON.parse(input ?? "{}") ?? {};
  } catch {
    v = {};
  }
  const s = (k: string) => (typeof v[k] === "string" ? (v[k] as string).trim() : "");
  const out = s("repo") || (s("project") ? (s("pad") ? `${s("project")}: ${s("pad")}` : s("project")) : s("naam") || (s("tekst") ? `"${s("tekst")}"` : s("wens")));
  return SECRET.test(out) ? "" : clip(out, 80);
}

export function devUitkomst(output: string): string {
  const line = output.split("\n").map((l) => l.trim()).find((l) => l && !l.startsWith("[")) ?? "";
  return SECRET.test(line) ? "(niet getoond)" : clip(line, 160);
}

/** Zelfde opbouw als `ontwikkeling::overzicht` (zonder schijf: werkkopieën en downloads komen van buiten). */
export function buildDevActivity(items: WorkItem[], steps: Map<number, WorkStep[]>, extra: Partial<Pick<DevActivity, "werkkopieen" | "downloads" | "vaardigheden">> = {}): DevActivity {
  const all: { item: WorkItem; s: WorkStep }[] = [];
  for (const item of items) for (const s of steps.get(item.id) ?? []) if (s.tool && isDevTool(s.tool)) all.push({ item, s });
  all.sort((a, b) => b.s.id - a.s.id || b.item.id - a.item.id);
  const rows = all.slice(0, 40);
  const stappen: DevStap[] = rows.map(({ item, s }, i) => ({
    item_id: item.id,
    titel: clip(item.title, 80),
    agent: item.agent_name,
    tool: s.tool ?? "",
    soort: devSoort(s.kind, s.tool ?? "", s.ok),
    wat: devWat(s.input),
    ok: s.ok,
    herstel: s.ok && s.kind !== "goedkeuring" && rows.slice(i + 1).find((r) => r.item.id === item.id && r.s.tool === s.tool)?.s.ok === false,
    uitkomst: devUitkomst(s.output),
    at: s.at,
  }));
  const actief = items
    .filter((w) => ACTIVE.includes(w.state))
    .map((w) => {
      const last = [...(steps.get(w.id) ?? [])].reverse().find((s) => s.tool);
      return { id: w.id, titel: w.title, agent: w.agent_name, state: w.state, laatste: last?.tool ?? "" };
    })
    .filter((t) => isDevTool(t.laatste));
  return {
    stappen,
    actief,
    werkkopieen: extra.werkkopieen ?? [],
    downloads: extra.downloads ?? [],
    vaardigheden: extra.vaardigheden ?? [],
    wacht_op_akkoord: actief.filter((t) => t.state === "APPROVAL_REQUIRED").length,
    downloads_bezig: [],
  };
}
