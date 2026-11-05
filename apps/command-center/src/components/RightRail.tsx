import { useCallback, useEffect, useState } from "react";
import { MicOff, PanelRightClose, AudioLines, X } from "lucide-react";
import { useApp } from "../App";
import { usePolled } from "../lib/hooks";
import { AI_PROVIDERS } from "../lib/rules";
import type { Agent, Approval, WorkItem } from "../lib/types";
import { AgentAvatar, agentState, currentWork, workProgress, type AgentState } from "./AgentAvatar";
import { Chat } from "./Chat";
import { KittMeter, VOICE_STATE_TEXT } from "./KittMeter";

const ACTIVE: WorkItem["state"][] = ["QUEUED", "RUNNING", "VERIFYING"];
const READ_KEY = "arnet.rail.gelezen";

/** Wanneer de gebruiker het gesprek met een agent voor het laatst opende (alleen in deze browser). */
function readMarks(): Record<string, string> {
  try {
    return JSON.parse(localStorage.getItem(READ_KEY) ?? "{}") as Record<string, string>;
  } catch {
    return {};
  }
}
function markRead(agentId: string) {
  try {
    localStorage.setItem(READ_KEY, JSON.stringify({ ...readMarks(), [agentId]: new Date().toISOString() }));
  } catch {
    /* geen opslag: dan blijft de teller staan tot de goedkeuring of het werk verandert */
  }
}

/** Nieuw voor de gebruiker: wachtende goedkeuringen en werk dat klaar is sinds hij het gesprek opende. */
export function unreadFor(agentId: string, work: WorkItem[], approvals: Approval[], marks: Record<string, string>): number {
  const since = marks[agentId] ?? "";
  const waiting = approvals.filter((a) => a.agent_id === agentId && a.status === "wacht").length;
  const done = work.filter((w) => w.agent_id === agentId && w.parent_id === null && w.state === "COMPLETED" && w.updated_at > since).length;
  return waiting + (since ? done : 0);
}

function summary(state: AgentState, cur: WorkItem | null): string {
  if (state === "gepauzeerd") return "Gepauzeerd (noodstop)";
  if (state === "wacht") return cur?.state === "APPROVAL_REQUIRED" ? `Wacht op jouw akkoord · ${cur.title}` : "Wacht op jouw akkoord";
  if (state === "letop") return cur?.state === "BLOCKED" ? `Heeft iets van jou nodig · ${cur.title}` : "Let op";
  if (state === "bezig") return cur ? `Bezig · ${cur.title}` : "Bezig";
  if (state === "voltooid") return cur ? `Klaar · ${cur.title}` : "Klaar";
  return cur?.state === "COMPLETED" ? `Klaar · ${cur.title}` : "Rust";
}

/**
 * Vaste rechterbalk (B82): Actieve agents (echte status), ARNET Voice (drie KITT-kolommen) en het
 * gesprek met ARIA of één agent. Blijft staan bij elke pagina; het gesprek per agent is bewaard.
 */
export function RightRail({ onClose, drawer = false }: { onClose?: () => void; drawer?: boolean }) {
  const { backend, stop, settings, weergave, setWeergave } = useApp();
  const agents = usePolled(useCallback(() => backend.listAgents(), [backend]), 5000);
  const work = usePolled(useCallback(() => backend.workList(), [backend]), 4000);
  const approvals = usePolled(useCallback(() => backend.listApprovals("wacht", 200), [backend]), 4000);
  const tasks = usePolled(useCallback(() => backend.listTasks(200), [backend]), 5000);
  const [selected, setSelected] = useState("aria");
  const [marks, setMarks] = useState(readMarks);
  const aria = weergave.assistant_name;

  const select = (id: string) => {
    setSelected(id);
    markRead(id);
    setMarks(readMarks());
  };
  // Zolang een gesprek openstaat, telt nieuw werk van die agent als gelezen.
  useEffect(() => {
    if (selected === "aria") return;
    markRead(selected);
    setMarks(readMarks());
  }, [selected, work.data]);

  const w = work.data ?? [];
  const ap = approvals.data ?? [];
  const list: Agent[] = agents.data ?? [];
  const rows = list
    .map((a) => {
      const state = agentState(a, w, tasks.data ?? [], ap, stop);
      const cur = currentWork(a.id, w);
      const progress = cur && ACTIVE.includes(cur.state) ? workProgress(cur, w) : null;
      return { a, state, cur, progress, unread: unreadFor(a.id, w, ap, marks) };
    })
    .filter((r) => r.a.id === selected || r.unread > 0 || ["bezig", "wacht", "letop", "voltooid"].includes(r.state))
    .sort((x, y) => y.unread - x.unread || x.a.name.localeCompare(y.a.name));
  const busy = rows.filter((r) => r.state === "bezig").length;
  const chosen = list.find((a) => a.id === selected);
  const provider = AI_PROVIDERS.find((p) => p.id === settings?.ai_provider)?.label ?? settings?.ai_provider ?? "onbekend";

  return (
    <aside className={`rail${drawer ? " drawer" : ""}`} aria-label="Agents, stem en gesprek">
      <section className="rail-box rail-agents" aria-label="Actieve agents">
        <h3>
          Actieve agents
          <span className="rail-pill">{busy} bezig</span>
          {drawer ? (
            <button className="icon-btn small" onClick={onClose} aria-label="Balk sluiten">
              <X size={15} aria-hidden />
            </button>
          ) : (
            <button className="icon-btn small" onClick={() => setWeergave({ rail_collapsed: true })} aria-label="Balk inklappen" title="Balk inklappen">
              <PanelRightClose size={15} aria-hidden />
            </button>
          )}
        </h3>
        <ul className="rail-agent-list">
          <li>
            <button className={`rail-agent${selected === "aria" ? " on" : ""}`} onClick={() => select("aria")} aria-pressed={selected === "aria"}>
              <span className="rail-aria" aria-hidden>
                {aria.slice(0, 1)}
              </span>
              <span className="grow">
                <b>{aria} · alle agents</b>
                <small>Jouw aanspreekpunt</small>
              </span>
            </button>
          </li>
          {rows.map(({ a, state, cur, progress, unread }) => (
            <li key={a.id}>
              <button className={`rail-agent${selected === a.id ? " on" : ""}`} onClick={() => select(a.id)} aria-pressed={selected === a.id} aria-label={`Gesprek met ${a.name}${unread ? `, ${unread} nieuw` : ""}`}>
                <AgentAvatar agentId={a.id} status={state} size={30} />
                <span className="grow">
                  <b>{a.name}</b>
                  <small>{summary(state, cur)}</small>
                  {progress !== null && (
                    <span className="rail-progress" role="progressbar" aria-valuenow={progress} aria-valuemin={0} aria-valuemax={100} aria-label={`Voortgang ${a.name}`}>
                      <i style={{ width: `${progress}%` }} />
                    </span>
                  )}
                </span>
                {unread > 0 && <span className="rail-dot">{unread > 9 ? "9+" : unread}</span>}
              </button>
            </li>
          ))}
          {agents.data && rows.length === 0 && <li className="muted small-text rail-empty">Geen agent aan het werk. Geef ARIA een opdracht.</li>}
        </ul>
      </section>

      <section className="rail-box rail-voice" aria-label="ARNET Voice">
        <h3>ARNET Voice</h3>
        <KittMeter label={`Stemweergave: ${VOICE_STATE_TEXT.niet_ingesteld}`} />
        <div className="rail-voice-state">
          <span>
            <MicOff size={13} aria-hidden /> {VOICE_STATE_TEXT.niet_ingesteld}
          </span>
        </div>
        <dl className="rail-voice-info">
          <dt>Spraak</dt>
          <dd>nog niet beschikbaar</dd>
          <dt>Stem</dt>
          <dd>nog niet beschikbaar</dd>
          <dt>Denkmodel</dt>
          <dd>
            {provider}
            {settings?.ai_model ? ` · ${settings.ai_model}` : ""}
          </dd>
        </dl>
        <div className="rail-voice-btns">
          <button className="btn ghost small" disabled title="Spraak komt in een volgende fase (microfoon en stem)">
            <AudioLines size={14} aria-hidden /> Houd in om te praten
          </button>
          <button className="btn ghost small" disabled title="De Voice Studio komt in een volgende fase">
            Voice Studio
          </button>
        </div>
      </section>

      <section className="rail-box rail-chat" aria-label="Agent-gesprek">
        <h3>
          {selected === "aria" ? (
            <span className="rail-aria small" aria-hidden>
              {aria.slice(0, 1)}
            </span>
          ) : (
            <AgentAvatar agentId={selected} size={22} />
          )}
          {selected === "aria" ? aria : chosen?.name ?? selected}
          <small className="muted">{selected === "aria" ? "alle agents" : chosen?.role}</small>
          {selected !== "aria" && (
            <button className="btn ghost small push" onClick={() => select("aria")}>
              Terug naar {aria}
            </button>
          )}
        </h3>
        <Chat
          key={selected}
          rail
          agent={selected}
          agentName={chosen?.name}
          starters={selected === "aria" ? ["Hoe ging de verkoop deze week?", "Welke facturen zijn te laat?", "Wat moet ik vandaag als eerste doen?"] : []}
        />
      </section>
    </aside>
  );
}
