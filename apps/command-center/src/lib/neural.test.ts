import { describe, expect, it } from "vitest";
import {
  coreIntensity,
  deriveNodes,
  EMPTY_SNAPSHOT,
  ERROR_WINDOW_MS,
  EVENT_BUFFER,
  NeuralEngine,
  nodeForTool,
  STALE_MS,
  timelineFor,
  type NeuralSnapshot,
  type NodeId,
} from "./neural";
import type { Agent, Approval, CreativeJob, WorkItem, WorkStep } from "./types";

const NOW = Date.parse("2026-11-18T10:00:00Z");
const iso = (msAgo: number) => new Date(NOW - msAgo).toISOString();

function agent(id: string, name = id): Agent {
  return { id, name, role: "", phase: 1, auto_limit_cents: 0, hard_limit_cents: null, kpi: {} as Agent["kpi"], signal: null, template_id: "", template_version: 1, personal: false, status: "actief", specialism: "", purpose: "", avatar: "", color: "", language: "", style: "", profile_version: 1 };
}

function work(id: number, state: WorkItem["state"], msAgo = 1000, extra: Partial<WorkItem> = {}): WorkItem {
  return {
    id, parent_id: null, root_id: id, agent_id: "content", agent_name: "Content", task_id: null, title: `Taak ${id}`, description: "", required_outputs: "", acceptance_criteria: "", priority: 2, state,
    depends_on: [], permissions: null, attempts: 0, max_attempts: 3, steps_used: 0, result: null, evidence: [], next_action: "", approval_id: null, created_by: "aria", created_at: iso(msAgo + 1000), updated_at: iso(msAgo), ...extra,
  };
}

function step(id: number, tool: string, msAgo = 1000, extra: Partial<WorkStep> = {}): WorkStep {
  return { id, at: iso(msAgo), kind: "gereedschap", tool, input: "{}", output: "ok", ok: true, provider: "", model: "", ...extra };
}

const base = (s: Partial<NeuralSnapshot> = {}): NeuralSnapshot => ({
  ...EMPTY_SNAPSHOT,
  agents: [agent("content", "Content"), agent("marketing", "Marketing")],
  work: [],
  tasks: [],
  approvals: [],
  steps: {},
  log: [],
  tools: [{ id: "web.lezen", category: "web", op: "lezen", description: "" }],
  memory: [],
  creative: [],
  accounts: [],
  secrets: [],
  aiReady: true,
  shopLinked: false,
  ...s,
});

const node = (s: NeuralSnapshot, id: NodeId) => deriveNodes(s, NOW).find((n) => n.id === id)!;

describe("neuraal web: toestanden uit echte gegevens", () => {
  it("rust: niets loopt, dus niets licht op en niets is verzonnen", () => {
    const nodes = deriveNodes(base(), NOW);
    expect(nodes).toHaveLength(13);
    expect(node(base(), "agents").state).toBe("rust");
    expect(node(base(), "aria").state).toBe("actief");
    expect(node(base(), "tools").label).toBe("1 tool beschikbaar");
    expect(nodes.every((n) => n.progress === null)).toBe(true);
    expect(coreIntensity(nodes)).toBeLessThan(0.4);
  });

  it("niet gekoppeld blijft niet gekoppeld; onbekend blijft onbekend", () => {
    expect(node(base(), "n8n").state).toBe("uit");
    expect(node(base(), "integraties").state).toBe("uit");
    expect(node(base(), "ecommerce").state).toBe("uit");
    const unknown = base({ agents: null, accounts: null, secrets: null, memory: null, creative: null, tools: null, aiReady: null, shopLinked: null, work: null });
    for (const id of ["agents", "integraties", "n8n", "geheugen", "studio", "tools", "router", "ecommerce", "planning"] as NodeId[]) expect(node(unknown, id).state).toBe("onbekend");
    // Gekoppeld volgens de kern = actief.
    const linked = base({ shopLinked: true, accounts: [{ app: "google", account: "x", detail: "", connected_at: iso(0) }], secrets: [{ name: "n8n_api_key", label: "", stored: true }, { name: "n8n_base_url", label: "", stored: true }] as NeuralSnapshot["secrets"] });
    expect(node(linked, "ecommerce").state).toBe("actief");
    expect(node(linked, "integraties").label).toContain("google");
    expect(node(linked, "n8n").label).toBe("Ingesteld");
  });

  it("lopend werk met een webtool: agents bezig, Webonderzoek zoekt, ARIA geeft door", () => {
    const s = base({ work: [work(1, "RUNNING")], steps: { 1: [step(1, "web.lezen")] } });
    expect(node(s, "agents").state).toBe("bezig");
    expect(node(s, "web").state).toBe("zoekt");
    expect(node(s, "web").tools).toEqual(["web.lezen"]);
    expect(node(s, "web").task).toBe("Taak 1");
    expect(node(s, "aria").state).toBe("bezig");
    expect(node(s, "tools").state).toBe("rust");
    expect(coreIntensity(deriveNodes(s, NOW))).toBeGreaterThan(coreIntensity(deriveNodes(base(), NOW)));
  });

  it("een mislukte toolstap is rood en noemt de fout", () => {
    const s = base({ work: [work(1, "RUNNING")], steps: { 1: [step(1, "studio.beeld", 1000, { ok: false, output: "Model ontbreekt" })] } });
    expect(node(s, "studio").state).toBe("fout");
    expect(node(s, "studio").problems[0]).toContain("Model ontbreekt");
  });

  it("modelstap = Modelrouter denkt; oude stappen tellen niet meer", () => {
    expect(node(base({ work: [work(1, "RUNNING")], steps: { 1: [step(1, "", 1000, { kind: "model", tool: null })] } }), "router").state).toBe("denkt");
    expect(node(base({ work: [work(1, "RUNNING")], steps: { 1: [step(1, "web.lezen", 10 * 60 * 1000)] } }), "web").state).toBe("rust");
  });

  it("werk dat al lang stilstaat, blijft niet eeuwig 'bezig'", () => {
    const s = base({ work: [work(1, "RUNNING", STALE_MS + 60_000)] });
    expect(node(s, "agents").state).not.toBe("bezig");
    expect(node(s, "agents").problems.join(" ")).toMatch(/Staat al lang stil/);
    expect(node(s, "aria").state).toBe("actief");
  });

  it("mislukt werk blijft een tijd rood en verdwijnt daarna", () => {
    expect(node(base({ work: [work(1, "FAILED")] }), "agents").state).toBe("fout");
    // Ook als er tegelijk een akkoord wacht, staat "mislukt" in het label.
    const ap = { id: 1, task_id: 1, agent_id: "marketing", agent_name: "Marketing", kind: "actie", title: "x", detail: "", amount_cents: null, platform: null, platform_label: null, status: "wacht", reason: null, created_at: iso(0), decided_at: null } as Approval;
    const both = node(base({ work: [work(1, "FAILED")], approvals: [ap] }), "agents");
    expect(both.state).toBe("akkoord");
    expect(both.label).toMatch(/1 wacht.*1 mislukt/);
    expect(node(base({ work: [work(1, "FAILED", ERROR_WINDOW_MS + 1000)] }), "agents").state).toBe("rust");
  });

  it("afgerond werk geeft een korte groene puls (planning klaar)", () => {
    expect(node(base({ work: [work(1, "COMPLETED")] }), "planning").state).toBe("klaar");
    expect(node(base({ work: [work(1, "COMPLETED", 10 * 60 * 1000)] }), "planning").state).toBe("rust");
  });

  it("akkoord nodig: agents en e-commerce wachten op de gebruiker", () => {
    const ap: Approval = { id: 1, task_id: 1, agent_id: "content", agent_name: "Content", kind: "uitgave", title: "Budget +€20", detail: "", amount_cents: 2000, platform: null, platform_label: null, status: "wacht", reason: null, created_at: iso(0), decided_at: null } as Approval;
    const s = base({ approvals: [ap] });
    expect(node(s, "agents").state).toBe("akkoord");
    expect(node(s, "ecommerce").state).toBe("akkoord");
  });

  it("Studio: echte voortgang alleen als de kern die kent", () => {
    const job = (progress: number): CreativeJob => ({ id: 1, project_id: null, scene_id: null, kind: "beeld" as CreativeJob["kind"], model_id: "m", params: {}, state: "bezig", progress, message: "", outputs: [], created_by: "", created_at: iso(0), started_at: iso(0), finished_at: null, seconds: null });
    expect(node(base({ creative: [job(42)] }), "studio").progress).toBe(42);
    expect(node(base({ creative: [job(0)] }), "studio").progress).toBeNull();
  });

  it("ARIA volgt de echte stem; noodstop pauzeert alles", () => {
    expect(node(base({ voice: "luistert" }), "aria").state).toBe("luistert");
    expect(node(base({ voice: "spreekt" }), "aria").state).toBe("spreekt");
    expect(node(base({ aiReady: false, aiNote: "Ollama draait niet" }), "aria").problems).toContain("Ollama draait niet");
    const s = base({ stop: { active: true, since: iso(0), reason: "test" }, work: [work(1, "RUNNING")], steps: { 1: [step(1, "web.lezen")] } });
    expect(node(s, "agents").state).toBe("gepauzeerd");
    expect(node(s, "web").state).toBe("gepauzeerd");
  });

  it("tools horen bij het juiste onderdeel", () => {
    expect(nodeForTool("web.lezen")).toBe("web");
    expect(nodeForTool("github.zoeken")).toBe("web");
    expect(nodeForTool("kopie.testen")).toBe("computer");
    expect(nodeForTool("code.zoeken")).toBe("computer");
    expect(nodeForTool("studio.beeld")).toBe("studio");
    expect(nodeForTool("apps.mail")).toBe("integraties");
    expect(nodeForTool("groei.plan")).toBe("ecommerce");
    expect(nodeForTool("project.lezen")).toBe("computer");
    expect(nodeForTool("gegevens.vraag")).toBe("tools");
    expect(nodeForTool(null)).toBe("tools");
  });
});

describe("neuraal web: gebeurtenissen", () => {
  it("de eerste opname (ook na een herstart) maakt geen gebeurtenissen", () => {
    const e = new NeuralEngine();
    expect(e.ingest(base({ work: [work(1, "RUNNING"), work(2, "COMPLETED")] }))).toEqual([]);
  });

  it("nieuwe taak, toolstap en afronding worden elk één keer gemeld, met echte tijden", () => {
    const e = new NeuralEngine();
    e.ingest(base({ work: [] }));
    const started = e.ingest(base({ work: [work(1, "QUEUED")] }));
    expect(started).toHaveLength(1);
    expect(started[0]).toMatchObject({ sourceId: "aria", targetId: "agents", category: "agent", state: "active", taskId: 1 });
    expect(started[0].timestamp).toBe(Date.parse(iso(1000)));
    // Zelfde opname nog eens: niets dubbel.
    expect(e.ingest(base({ work: [work(1, "QUEUED")] }))).toEqual([]);
    // Eerste stappenlijst is de basis; daarna is een nieuwe stap een gebeurtenis.
    expect(e.ingest(base({ work: [work(1, "RUNNING", 900)], steps: { 1: [step(1, "agents.lijst")] } })).map((x) => x.category)).toEqual(["agent"]);
    const tool = e.ingest(base({ work: [work(1, "RUNNING", 900)], steps: { 1: [step(1, "agents.lijst"), step(2, "web.lezen", 500)] } }));
    expect(tool).toHaveLength(1);
    expect(tool[0]).toMatchObject({ category: "tool", targetId: "web", state: "processing" });
    const done = e.ingest(base({ work: [work(1, "COMPLETED", 100)] }));
    expect(done[0]).toMatchObject({ state: "completed", sourceId: "agents", targetId: "aria" });
    const failed = e.ingest(base({ work: [work(1, "COMPLETED", 100), work(2, "FAILED", 50, { created_by: "gebruiker" })] }));
    expect(failed[0]).toMatchObject({ state: "error", targetId: "planning" });
  });

  it("nieuw akkoord verzoek = wachtend signaal; de buffer blijft begrensd", () => {
    const e = new NeuralEngine();
    e.ingest(base({ approvals: [] }));
    const ap = { id: 9, task_id: 1, agent_id: "content", agent_name: "Content", kind: "actie", title: "Mail versturen", detail: "", amount_cents: null, platform: null, platform_label: null, status: "wacht", reason: null, created_at: iso(0), decided_at: null } as Approval;
    expect(e.ingest(base({ approvals: [ap] }))[0]).toMatchObject({ state: "waiting", targetId: "aria" });
    for (let i = 1; i <= EVENT_BUFFER + 30; i++) e.ingest(base({ work: Array.from({ length: i }, (_, k) => work(k + 1, "QUEUED")) }));
    expect(e.events.length).toBeLessThanOrEqual(EVENT_BUFFER);
  });
});

describe("neuraal web: verloop", () => {
  it("geen werk = geen verloop; lopend werk toont invoer → ARIA → agent → tool → nog geen resultaat", () => {
    expect(timelineFor([], {}, NOW)).toBeNull();
    const tl = timelineFor([work(1, "RUNNING")], { 1: [step(1, "web.lezen")] }, NOW)!;
    expect(tl.map((s) => s.kind)).toEqual(["invoer", "aria", "agent", "tool", "resultaat"]);
    expect(tl[3]).toMatchObject({ label: "web.lezen", state: "bezig" });
    expect(tl[4]).toMatchObject({ label: "Resultaat (nog niet)", state: "open" });
    const done = timelineFor([work(1, "COMPLETED")], {}, NOW)!;
    expect(done.at(-1)).toMatchObject({ label: "Klaar", state: "klaar" });
    const bad = timelineFor([work(1, "FAILED", 1000, { created_by: "gebruiker" })], {}, NOW)!;
    expect(bad.map((s) => s.kind)).toEqual(["invoer", "agent", "resultaat"]);
    expect(bad.at(-1)!.state).toBe("fout");
  });
});
