import { useCallback, useEffect, useState } from "react";
import { ArrowLeft, CheckCircle2, Circle, Hand, ListChecks, LoaderCircle, MessageSquarePlus, Moon, OctagonPause, Plug, Settings, TriangleAlert, UserCog, XCircle } from "lucide-react";
import { useApp } from "../App";
import { Chat } from "../components/Chat";
import { AgentAvatar, agentState, currentWork, STATE_LABEL, workProgress, type AgentState } from "../components/AgentAvatar";
import { errorText } from "../lib/api";
import { formatCents, formatDateTime } from "../lib/format";
import { usePolled } from "../lib/hooks";
import type { Agent, WorkItem, WorkStep } from "../lib/types";
import { AgentSettings } from "./AgentSettings";

const TONE: Record<AgentState, string> = { bezig: "b", wacht: "w", letop: "e", rust: "g", gepauzeerd: "e", voltooid: "o" };
const STATE_ICON: Record<AgentState, typeof Hand> = { bezig: LoaderCircle, wacht: Hand, letop: TriangleAlert, rust: Moon, gepauzeerd: OctagonPause, voltooid: CheckCircle2 };

/** Status als tekst met pictogram (kleur alleen is niet genoeg). */
export function StatePill({ state }: { state: AgentState }) {
  const Icon = STATE_ICON[state];
  return (
    <span className={`state-pill ${TONE[state]}`}>
      <Icon size={12} aria-hidden /> {STATE_LABEL[state]}
    </span>
  );
}

const WORK_LABEL: Record<WorkItem["state"], string> = {
  QUEUED: "in de wachtrij",
  RUNNING: "bezig",
  VERIFYING: "wordt gecontroleerd",
  BLOCKED: "loopt vast",
  FAILED: "mislukt",
  COMPLETED: "klaar",
  APPROVAL_REQUIRED: "wacht op jouw akkoord",
  CANCELLED: "gestopt",
};

/** Gegevens voor de werkplek: agents, werk, taken en goedkeuringen (allemaal echt, elke 4 s ververst). */
function useWorkspaceData() {
  const { backend } = useApp();
  const agents = usePolled(useCallback(() => backend.listAgents(), [backend]), 4000);
  const work = usePolled(useCallback(() => backend.workList(), [backend]), 4000);
  const tasks = usePolled(useCallback(() => backend.listTasks(200), [backend]), 4000);
  const approvals = usePolled(useCallback(() => backend.listApprovals("wacht", 200), [backend]), 4000);
  return { agents, work, tasks, approvals };
}

export function Progress({ value }: { value: number | null }) {
  return (
    <div className={`meter${value === null ? " unknown" : ""}`} role="progressbar" aria-valuemin={0} aria-valuemax={100} aria-valuenow={value ?? undefined} aria-label={value === null ? "Voortgang onbekend" : `${value}%`}>
      <i style={{ width: value === null ? undefined : `${value}%` }} />
    </div>
  );
}

/** AI Workspace (B73): alle agents met hun echte status; klik voor de agentpagina. */
export function Workspace() {
  const { focus, navigate, stop } = useApp();
  const { agents, work, tasks, approvals } = useWorkspaceData();
  const list = agents.data ?? [];
  const w = work.data ?? [];
  const states = new Map(list.map((a) => [a.id, agentState(a, w, tasks.data ?? [], approvals.data ?? [], stop)]));
  const selected = focus ? list.find((a) => a.id === focus) : undefined;

  if (selected) return <AgentDetail agent={selected} state={states.get(selected.id) ?? "rust"} work={w} onBack={() => navigate("workspace")} />;

  const order: AgentState[] = ["wacht", "letop", "bezig", "voltooid", "gepauzeerd", "rust"];
  const sorted = [...list].sort((a, b) => order.indexOf(states.get(a.id)!) - order.indexOf(states.get(b.id)!));
  const recent = w.filter((x) => x.parent_id === null).sort((a, b) => b.updated_at.localeCompare(a.updated_at)).slice(0, 6);
  const busy = list.filter((a) => states.get(a.id) === "bezig").length;
  const waiting = list.filter((a) => states.get(a.id) === "wacht").length;

  return (
    <div className="stack">
      <section className="card stack" aria-label="Gesprek">
        <h2>Gesprek</h2>
        <p className="muted">Eén aanspreekpunt voor het hele team: vraag het hier, de assistent zet zo nodig specialisten aan het werk en vat hun uitkomst samen.</p>
        <Chat />
      </section>
      <p className="lead">
        {list.length} agents · {busy} aan het werk · {waiting} wacht{waiting === 1 ? "" : "en"} op jou. De status is altijd de echte status; geld uitgeven of iets
        versturen vraagt jouw akkoord.
      </p>
      {agents.error && <div className="error-banner">{agents.error}</div>}
      {!agents.data && <p className="muted">Laden…</p>}
      <div className="agent-grid">
        {sorted.map((a) => {
          const st = states.get(a.id)!;
          const cur = currentWork(a.id, w);
          const pct = cur && st === "bezig" ? workProgress(cur, w) : null;
          return (
            <button key={a.id} className="card agent-tile" onClick={() => navigate("workspace", a.id)} aria-label={`${a.name}: ${STATE_LABEL[st]}`}>
              <AgentAvatar agentId={a.id} status={st} size={52} />
              <b>{a.name}</b>
              <span className="card-note clamp">{a.role}</span>
              <span className="agent-now">{cur && st !== "rust" ? cur.title : a.kpi.done > 0 ? `${a.kpi.done} taken afgerond` : "Nog geen taken"}</span>
              {st === "bezig" && <Progress value={pct} />}
              <StatePill state={st} />
            </button>
          );
        })}
      </div>
      <div className="grid two">
        <section className="card">
          <h2>Recent werk</h2>
          {recent.length === 0 ? (
            <p className="muted">Nog geen werkstromen. Geef een opdracht bij Agents of kies een kant-en-klare taak.</p>
          ) : (
            recent.map((r) => (
              <button key={r.id} className="row-button" onClick={() => navigate("workspace", r.agent_id)}>
                <AgentAvatar agentId={r.agent_id} status={states.get(r.agent_id) ?? "rust"} size={32} />
                <span className="grow">
                  {r.title}
                  <small>
                    {r.agent_name} · {WORK_LABEL[r.state]}
                  </small>
                </span>
                <small className="muted nowrap">{formatDateTime(r.updated_at)}</small>
              </button>
            ))
          )}
        </section>
        <section className="card">
          <h2>Snelle acties</h2>
          <button className="row-button" onClick={() => navigate("agents")}>
            <MessageSquarePlus size={18} aria-hidden /> <span className="grow">Opdracht geven</span>
          </button>
          <button className="row-button" onClick={() => navigate("tasks")}>
            <ListChecks size={18} aria-hidden /> <span className="grow">Werkstromen en taken</span>
          </button>
          <button className="row-button" onClick={() => navigate("apps")}>
            <Plug size={18} aria-hidden /> <span className="grow">Koppelingen (mail, agenda, Zapier)</span>
          </button>
          <button className="row-button" onClick={() => navigate("agents")}>
            <UserCog size={18} aria-hidden /> <span className="grow">Agents instellen en limieten</span>
          </button>
        </section>
      </div>
    </div>
  );
}

type DetailTab = "overzicht" | "taken" | "logboek";

function AgentDetail({ agent, state, work, onBack }: { agent: Agent; state: AgentState; work: WorkItem[]; onBack: () => void }) {
  const { backend, navigate } = useApp();
  const [tab, setTab] = useState<DetailTab>("overzicht");
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [steps, setSteps] = useState<WorkStep[] | null>(null);
  const cur = currentWork(agent.id, work);
  const children = cur ? work.filter((x) => x.parent_id === cur.id) : [];
  const pct = cur ? workProgress(cur, work) : null;
  const tasks = usePolled(useCallback(() => backend.listTasks(200), [backend]), 5000);
  const log = usePolled(useCallback(() => backend.readLog(300), [backend]), 10000);
  const approvals = usePolled(useCallback(() => backend.listApprovals("wacht", 100), [backend]), 4000);
  const mine = (tasks.data ?? []).filter((t) => t.agent_id === agent.id);
  const waiting = (approvals.data ?? []).filter((a) => a.agent_id === agent.id);
  const myLog = (log.data ?? []).filter((l) => l.actor === agent.id || l.actor === agent.name).slice(0, 30);
  const [hint, setHint] = useState("");
  const [sent, setSent] = useState<{ ok: boolean; text: string } | null>(null);
  const [sending, setSending] = useState(false);
  // Opdracht voor precies deze agent: een werkstroom in de wachtrij (B61). Hij plant zelf de stappen
  // en vraagt jouw akkoord voor alles met geld of naar buiten.
  const give = async () => {
    const text = hint.trim();
    setSending(true);
    setSent(null);
    try {
      const w = await backend.workCreate({ agent_id: agent.id, title: text.length > 80 ? `${text.slice(0, 77)}…` : text, description: text, required_outputs: "", acceptance_criteria: "", priority: 2 });
      setHint("");
      setSent({ ok: true, text: `Werkstroom #${w.id} staat in de wachtrij bij ${w.agent_name}.` });
    } catch (e) {
      setSent({ ok: false, text: errorText(e) });
    } finally {
      setSending(false);
    }
  };

  useEffect(() => {
    if (!cur) return setSteps(null);
    backend
      .workSteps(cur.id)
      .then(setSteps)
      .catch(() => setSteps(null));
  }, [backend, cur?.id, cur?.updated_at]); // eslint-disable-line react-hooks/exhaustive-deps

  return (
    <div className="stack">
      <div className="agent-head-bar">
        <button className="btn ghost small" onClick={onBack}>
          <ArrowLeft size={15} aria-hidden /> Alle agents
        </button>
        <AgentAvatar agentId={agent.id} status={state} size={44} />
        <div className="grow">
          <h2 className="agent-title">
            {agent.name} <StatePill state={state} />
          </h2>
          <div className="muted">{agent.role}</div>
        </div>
        <button className="btn ghost" onClick={() => setSettingsOpen(true)}>
          <Settings size={15} aria-hidden /> Instellingen
        </button>
      </div>
      <div className="tabs" role="tablist" aria-label="Agentpagina">
        {(["overzicht", "taken", "logboek"] as DetailTab[]).map((t) => (
          <button key={t} role="tab" aria-selected={tab === t} className={tab === t ? "on" : ""} onClick={() => setTab(t)}>
            {t === "overzicht" ? "Overzicht" : t === "taken" ? `Taken (${mine.length})` : "Logboek"}
          </button>
        ))}
      </div>

      {tab === "overzicht" && (
        <div className="agent-detail">
          <section className="card agent-portrait">
            <div className="portrait">
              <AgentAvatar agentId={agent.id} status={state} size={150} />
            </div>
            <b className="agent-big-name">{agent.name}</b>
            <span className="muted">{agent.role}</span>
            <div className="chips">
              <span className="chip">Automatisch tot {formatCents(agent.auto_limit_cents)}</span>
              <span className="chip">{agent.hard_limit_cents === null ? "Geen harde limiet" : `Harde limiet ${formatCents(agent.hard_limit_cents)}`}</span>
              <span className="chip">Vandaag uitgegeven {formatCents(agent.kpi.spent_today_cents)}</span>
            </div>
            {agent.signal && <div className="signal">{agent.signal}</div>}
          </section>

          <section className="card">
            <h2>Huidige taak</h2>
            {!cur ? (
              <p className="muted">Geen lopend werk. Geef deze agent een opdracht hieronder of bij Agents.</p>
            ) : (
              <>
                <div>
                  {cur.title} <span className="muted">· {WORK_LABEL[cur.state]}</span>
                </div>
                {(cur.state === "RUNNING" || cur.state === "VERIFYING" || cur.state === "QUEUED") && (
                  <div className="row">
                    <Progress value={pct} />
                    <span className="muted small-text">{pct === null ? `stap ${cur.steps_used}` : `${pct}%`}</span>
                  </div>
                )}
                {children.length > 0 && (
                  <ul className="step-list">
                    {children.map((c) => (
                      <li key={c.id}>
                        {c.state === "COMPLETED" ? (
                          <CheckCircle2 size={17} className="ok-text" aria-hidden />
                        ) : c.state === "FAILED" ? (
                          <XCircle size={17} className="error-text" aria-hidden />
                        ) : c.state === "RUNNING" || c.state === "VERIFYING" ? (
                          <LoaderCircle size={17} className="spin accent-text" aria-hidden />
                        ) : (
                          <Circle size={17} className="muted" aria-hidden />
                        )}
                        <span className={c.state === "RUNNING" ? "strong" : ""}>{c.title}</span>
                      </li>
                    ))}
                  </ul>
                )}
                {cur.next_action && <p className="card-note">Volgende stap: {cur.next_action}</p>}
              </>
            )}
            <h2 className="spaced-top">Wat de agent deed</h2>
            {steps && steps.length > 0 ? (
              <ul className="activity-list">
                {steps.slice(-6).map((s) => (
                  <li key={s.id}>
                    <span className={s.ok ? "ok-text" : "error-text"}>{s.ok ? "✓" : "!"}</span>
                    <span className="grow">
                      {s.tool ? `${s.tool}: ` : ""}
                      {s.output.length > 140 ? `${s.output.slice(0, 140)}…` : s.output}
                      <small>{formatDateTime(s.at)}</small>
                    </span>
                  </li>
                ))}
              </ul>
            ) : (
              <p className="muted">Nog geen stappen.</p>
            )}
            <div className="spacer" />
            <label className="field">
              <span>Opdracht voor {agent.name}</span>
              <div className="row">
                <input value={hint} onChange={(e) => setHint(e.target.value)} placeholder="Bijv. maak een concept voor…" aria-label={`Opdracht voor ${agent.name}`} />
                <button className="btn primary" disabled={sending || !hint.trim()} onClick={() => void give()}>
                  {sending ? "Bezig…" : "Opdracht geven"}
                </button>
              </div>
            </label>
            {sent && (
              <p className={sent.ok ? "ok-text" : "error-text"} role="status">
                {sent.text}
              </p>
            )}
          </section>

          <div className="stack">
            <section className={`card${waiting.length ? " attention" : ""}`}>
              <h2>
                <Hand size={16} aria-hidden /> Wacht op jou
              </h2>
              {waiting.length === 0 ? (
                <p className="muted">Niets. Deze agent wacht niet op jouw akkoord.</p>
              ) : (
                <>
                  {waiting.slice(0, 3).map((a) => (
                    <div key={a.id}>
                      {a.title}
                      {a.amount_cents !== null && <span className="muted"> · {formatCents(a.amount_cents)}</span>}
                    </div>
                  ))}
                  <button className="btn primary small" onClick={() => navigate("approvals")}>
                    Bekijken en beslissen
                  </button>
                </>
              )}
            </section>
            <section className="card">
              <h2>Resultaten</h2>
              <div className="result-grid">
                <div>
                  <b>{agent.kpi.done}</b>
                  <small>Afgerond</small>
                </div>
                <div>
                  <b>{agent.kpi.open}</b>
                  <small>Open</small>
                </div>
                <div>
                  <b>{agent.kpi.failed}</b>
                  <small>Mislukt</small>
                </div>
                <div>
                  <b>{agent.kpi.done + agent.kpi.failed > 0 ? `${Math.round(agent.kpi.failure_rate * 100)}%` : "–"}</b>
                  <small>Faalpercentage</small>
                </div>
              </div>
              {agent.kpi.demo_tasks > 0 && <p className="card-note">{agent.kpi.demo_tasks} voorbeeldtaken uit de demo-modus tellen niet mee.</p>}
            </section>
          </div>
        </div>
      )}

      {tab === "taken" && (
        <section className="card">
          {mine.length === 0 ? (
            <p className="muted">Nog geen taken voor deze agent.</p>
          ) : (
            <table className="log-table">
              <thead>
                <tr>
                  <th>Taak</th>
                  <th>Status</th>
                  <th>Laatst bijgewerkt</th>
                </tr>
              </thead>
              <tbody>
                {mine.map((t) => (
                  <tr key={t.id}>
                    <td>
                      {t.title} {t.demo && <span className="badge demo">voorbeeld</span>}
                      {t.result && <div className="muted">{t.result}</div>}
                    </td>
                    <td>{t.status.replace(/_/g, " ")}</td>
                    <td className="nowrap">{formatDateTime(t.updated_at)}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
        </section>
      )}

      {tab === "logboek" && (
        <section className="card">
          {myLog.length === 0 ? (
            <p className="muted">Nog niets in het logboek van deze agent.</p>
          ) : (
            <table className="log-table">
              <tbody>
                {myLog.map((l, i) => (
                  <tr key={i}>
                    <td className="nowrap">{formatDateTime(l.time)}</td>
                    <td>{l.action}</td>
                    <td className="muted">{l.detail}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
        </section>
      )}

      {settingsOpen && <AgentSettings agent={agent} onClose={() => setSettingsOpen(false)} />}
    </div>
  );
}
