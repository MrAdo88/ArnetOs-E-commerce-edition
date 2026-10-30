import { useEffect, useMemo, useState } from "react";
import { Zap } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import type { Agent, QuickResult, QuickTask } from "../lib/types";

// Kant-en-klare taken (B69): één knop met een paar velden; de agent maakt een concept dat niet
// verstuurd of geplaatst wordt. Staat op de Agents-pagina, naast de opdrachtbalk (niets vervangen).

function TaskForm({ task, agentName, onClose }: { task: QuickTask; agentName: string; onClose: () => void }) {
  const { backend, onChange } = useApp();
  const [values, setValues] = useState<Record<string, string>>({});
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [result, setResult] = useState<QuickResult | null>(null);
  const [copied, setCopied] = useState(false);
  const run = async () => {
    setBusy(true);
    setError(null);
    try {
      setResult(await backend.quickRun(task.id, values));
      onChange();
    } catch (e) {
      setError(errorText(e));
    } finally {
      setBusy(false);
    }
  };
  return (
    <div className="card stack" role="region" aria-label={`Taak ${task.title}`}>
      <div className="row between">
        <strong>
          {task.title} · {agentName}
        </strong>
        <button className="btn ghost" onClick={onClose}>
          Sluiten
        </button>
      </div>
      <p className="muted">{task.description}{task.uses_data ? " — met je echte cijfers uit ARNET (als die er zijn)." : ""}</p>
      {task.fields.map((f) => (
        <label key={f.id} className="field">
          <span>
            {f.label}
            {f.required ? "" : " (optioneel)"}
          </span>
          {f.long ? (
            <textarea aria-label={f.label} rows={4} placeholder={f.placeholder} value={values[f.id] ?? ""} onChange={(e) => setValues({ ...values, [f.id]: e.target.value })} />
          ) : (
            <input aria-label={f.label} placeholder={f.placeholder} value={values[f.id] ?? ""} onChange={(e) => setValues({ ...values, [f.id]: e.target.value })} />
          )}
        </label>
      ))}
      <div className="row">
        <button className="btn primary" disabled={busy} onClick={() => void run()}>
          {busy ? "Bezig…" : "Maak concept"}
        </button>
      </div>
      {error && (
        <p className="error-text" role="status">
          {error}
        </p>
      )}
      {result && (
        <div className="stack">
          <p className="ok-text" role="status">
            Concept klaar (taak #{result.task_ref}). Er is niets verstuurd of geplaatst: kijk het na en gebruik het zelf.
          </p>
          <pre className="concept">{result.text}</pre>
          <div className="row">
            <button
              className="btn"
              onClick={() => {
                void navigator.clipboard?.writeText(result.text).then(() => setCopied(true), () => setCopied(false));
              }}
            >
              {copied ? "Gekopieerd" : "Kopiëren"}
            </button>
          </div>
        </div>
      )}
    </div>
  );
}

export function QuickTasks({ agents }: { agents: Agent[] }) {
  const { backend } = useApp();
  const [tasks, setTasks] = useState<QuickTask[]>([]);
  const [agentFilter, setAgentFilter] = useState("alle");
  const [open, setOpen] = useState<string | null>(null);
  const [note, setNote] = useState<{ ok: boolean; text: string } | null>(null);
  useEffect(() => {
    backend.quickTasks().then(setTasks).catch((e) => setNote({ ok: false, text: errorText(e) }));
  }, [backend]);
  // Alleen taken van agents die in deze editie zitten.
  const visible = useMemo(() => tasks.filter((t) => agents.some((a) => a.id === t.agent_id) && (agentFilter === "alle" || t.agent_id === agentFilter)), [tasks, agents, agentFilter]);
  const withTasks = agents.filter((a) => tasks.some((t) => t.agent_id === a.id));
  const name = (id: string) => agents.find((a) => a.id === id)?.name ?? id;
  const openTask = visible.find((t) => t.id === open) ?? null;
  if (!withTasks.length) return null;
  return (
    <section className="card stack">
      <h2 className="section-title">
        <Zap size={18} aria-hidden /> Kant-en-klare taken
      </h2>
      <p className="muted">Kies een taak, vul een paar velden in en de agent maakt een concept. Er wordt nooit iets verstuurd of geplaatst zonder jou.</p>
      <div className="row">
        <select aria-label="Taken van agent" value={agentFilter} onChange={(e) => (setAgentFilter(e.target.value), setOpen(null), setNote(null))}>
          <option value="alle">Alle agents</option>
          {withTasks.map((a) => (
            <option key={a.id} value={a.id}>
              {a.name}
            </option>
          ))}
        </select>
        {agentFilter !== "alle" && (
          <button
            className="btn ghost"
            onClick={() =>
              backend
                .quickBenchmark(agentFilter)
                .then((n) => setNote({ ok: true, text: n ? `${n} testvraag/-vragen toegevoegd aan Evaluaties van ${name(agentFilter)} (Agents → Instellingen → Evaluaties).` : "De testvragen staan er al." }))
                .catch((e) => setNote({ ok: false, text: errorText(e) }))
            }
          >
            Testvragen toevoegen (kwaliteit meten)
          </button>
        )}
      </div>
      {note && (
        <p className={note.ok ? "ok-text" : "error-text"} role="status">
          {note.text}
        </p>
      )}
      <div className="row">
        {visible.map((t) => (
          <button key={t.id} className={`btn ${open === t.id ? "primary" : ""}`} title={t.description} onClick={() => setOpen(open === t.id ? null : t.id)}>
            {t.title}
            {agentFilter === "alle" ? ` · ${name(t.agent_id)}` : ""}
          </button>
        ))}
      </div>
      {openTask && <TaskForm key={openTask.id} task={openTask} agentName={name(openTask.agent_id)} onClose={() => setOpen(null)} />}
    </section>
  );
}
