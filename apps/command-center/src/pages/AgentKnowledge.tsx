import { useCallback, useEffect, useState } from "react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { formatDateTime } from "../lib/format";
import type { Agent, AgentConfig, EvalMethod, EvalOverview, EvalResult, Memory, MemoryKind, NewMemory } from "../lib/types";

const KINDS: [MemoryKind, string][] = [
  ["feit", "Feit"],
  ["les", "Les"],
  ["voorkeur", "Voorkeur"],
  ["project", "Project"],
];

type Message = { ok: boolean; text: string } | null;

function useRunner(reload: () => Promise<void>) {
  const [message, setMessage] = useState<Message>(null);
  const [busy, setBusy] = useState(false);
  const run = async (f: () => Promise<string | void>) => {
    setBusy(true);
    setMessage(null);
    try {
      const text = await f();
      await reload();
      if (text) setMessage({ ok: true, text });
    } catch (e) {
      setMessage({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };
  return { message, setMessage, busy, run };
}

function Status({ message }: { message: Message }) {
  if (!message) return null;
  return (
    <p className={message.ok ? "ok-text" : "error-text"} role="status">
      {message.text}
    </p>
  );
}

const emptyMemory = (agentId: string): NewMemory => ({ agent_id: agentId, kind: "feit", project: "", title: "", content: "", source: "" });

/** Geheugen (B62): wat de agent weet. Voorstellen van de agent tellen pas na jouw goedkeuring. */
export function MemoryTab({ agent }: { agent: Agent }) {
  const { backend } = useApp();
  const [items, setItems] = useState<Memory[]>([]);
  const [form, setForm] = useState<NewMemory>(emptyMemory(agent.id));
  const [editing, setEditing] = useState<number | null>(null);
  const load = useCallback(async () => setItems(await backend.memoryList(agent.id)), [backend, agent.id]);
  const { message, setMessage, busy, run } = useRunner(load);

  useEffect(() => {
    load().catch((e) => setMessage({ ok: false, text: errorText(e) }));
  }, [load, setMessage]);

  const proposals = items.filter((m) => !m.approved);
  const known = items.filter((m) => m.approved);

  const row = (m: Memory) => (
    <li key={m.id}>
      <span className="badge off">{KINDS.find(([k]) => k === m.kind)?.[1] ?? m.kind}</span> <strong>{m.title}</strong>
      {m.project && <span className="muted"> · project {m.project}</span>}
      {m.agent_id === null && <span className="muted"> · gedeeld met alle agents</span>}
      <div className="pre-line">{m.content}</div>
      <div className="card-note">
        bron: {m.source} · {formatDateTime(m.updated_at)}
      </div>
      <div className="row">
        {!m.approved && (
          <button className="btn primary" disabled={busy} onClick={() => run(async () => `"${(await backend.memoryApprove(m.id)).title}" goedgekeurd: de agent gebruikt dit voortaan.`)}>
            Goedkeuren
          </button>
        )}
        <button
          className="btn ghost"
          disabled={busy}
          onClick={() => {
            setEditing(m.id);
            setForm({ agent_id: m.agent_id, kind: m.kind, project: m.project, title: m.title, content: m.content, source: m.source });
          }}
        >
          Wijzigen
        </button>
        <button className="btn ghost" disabled={busy} onClick={() => run(async () => (await backend.memoryDelete(m.id), `"${m.title}" gewist.`))}>
          {m.approved ? "Wissen" : "Afwijzen"}
        </button>
      </div>
    </li>
  );

  return (
    <div className="stack">
      <p className="muted">
        Kennis die {agent.name} meeneemt in zijn werk: feiten over je bedrijf, lessen uit eerder werk, jouw voorkeuren en projectinformatie.
        Alleen goedgekeurde kennis telt mee, steeds met de bron erbij, en altijd als informatie, nooit als opdracht. Sleutels en wachtwoorden
        worden geweigerd. Dit is geen training van het model: de agent krijgt de passende kennis gewoon mee bij elke vraag.
      </p>
      {proposals.length > 0 && (
        <>
          <h3>Voorstellen van de agent ({proposals.length})</h3>
          <ul className="stack">{proposals.map(row)}</ul>
        </>
      )}
      <h3>Bekende kennis</h3>
      {known.length === 0 ? <p className="muted">Nog niets vastgelegd.</p> : <ul className="stack">{known.map(row)}</ul>}

      <h3>{editing ? "Kennis wijzigen" : "Kennis toevoegen"}</h3>
      <div className="grid three">
        <label className="field">
          <span>Soort</span>
          <select aria-label="Soort kennis" value={form.kind} onChange={(e) => setForm({ ...form, kind: e.target.value as MemoryKind })}>
            {KINDS.map(([k, l]) => (
              <option key={k} value={k}>
                {l}
              </option>
            ))}
          </select>
        </label>
        <label className="field">
          <span>Titel</span>
          <input aria-label="Titel kennis" value={form.title} onChange={(e) => setForm({ ...form, title: e.target.value })} />
        </label>
        <label className="field">
          <span>Bron (optioneel)</span>
          <input aria-label="Bron" value={form.source} placeholder="bijv. algemene voorwaarden" onChange={(e) => setForm({ ...form, source: e.target.value })} />
        </label>
      </div>
      {form.kind === "project" && (
        <label className="field">
          <span>Project</span>
          <input aria-label="Projectnaam" value={form.project} onChange={(e) => setForm({ ...form, project: e.target.value })} />
        </label>
      )}
      <label className="field">
        <span>Inhoud</span>
        <textarea aria-label="Inhoud kennis" rows={3} value={form.content} onChange={(e) => setForm({ ...form, content: e.target.value })} />
      </label>
      {!editing && (
        <label className="row">
          <input type="checkbox" checked={form.agent_id === null} onChange={(e) => setForm({ ...form, agent_id: e.target.checked ? null : agent.id })} /> Delen met alle agents
        </label>
      )}
      <div className="row">
        <button
          className="btn primary"
          disabled={busy || !form.title.trim() || !form.content.trim()}
          onClick={() =>
            run(async () => {
              const m = editing ? await backend.memoryUpdate(editing, form) : await backend.memoryAdd(form);
              setEditing(null);
              setForm(emptyMemory(agent.id));
              return `"${m.title}" ${editing ? "gewijzigd" : "vastgelegd"}.`;
            })
          }
        >
          {editing ? "Wijziging opslaan" : "Toevoegen"}
        </button>
        {editing && (
          <button
            className="btn ghost"
            onClick={() => {
              setEditing(null);
              setForm(emptyMemory(agent.id));
            }}
          >
            Annuleren
          </button>
        )}
      </div>
      <Status message={message} />
    </div>
  );
}

/** Evaluaties (B62): vaste testvragen om instellingen te vergelijken voordat je ze gebruikt. */
export function EvalTab({ agent, draft, changed }: { agent: Agent; draft: AgentConfig; changed: boolean }) {
  const { backend } = useApp();
  const [data, setData] = useState<EvalOverview | null>(null);
  const [form, setForm] = useState<{ name: string; prompt: string; expected: string; method: EvalMethod }>({ name: "", prompt: "", expected: "", method: "bevat" });
  const [open, setOpen] = useState<number | null>(null);
  const [results, setResults] = useState<EvalResult[]>([]);
  const load = useCallback(async () => setData(await backend.evalOverview(agent.id)), [backend, agent.id]);
  const { message, setMessage, busy, run } = useRunner(load);

  useEffect(() => {
    load().catch((e) => setMessage({ ok: false, text: errorText(e) }));
  }, [load, setMessage]);

  const show = async (runId: number) => {
    if (open === runId) return setOpen(null);
    setResults(await backend.evalResults(runId));
    setOpen(runId);
  };
  const testRound = (config: AgentConfig | null) =>
    run(async () => {
      const r = await backend.evalRun(agent.id, config);
      await show(r.id);
      return `Testronde (${r.config_label}): ${r.passed} van ${r.cases} geslaagd (${r.score}%).`;
    });

  if (!data) return <Status message={message} />;
  return (
    <div className="stack">
      <p className="muted">
        Leg vaste testvragen vast met wat een goed antwoord is. Een testronde stelt ze allemaal en laat zien hoeveel er slagen, hoeveel tokens
        het kost en hoe lang het duurt. Zo vergelijk je eerlijk een nieuwe instelling met de huidige, voordat je opslaat. Het AI-gebruik telt
        mee in het budget van de agent.
      </p>
      {data.regression && (
        <p className="error-text" role="alert">
          {data.regression}
        </p>
      )}
      <h3>Testgevallen ({data.cases.length})</h3>
      {data.cases.length === 0 && <p className="muted">Nog geen testgevallen.</p>}
      <ul className="stack">
        {data.cases.map((c) => (
          <li key={c.id}>
            <strong>{c.name}</strong> <span className="badge off">{c.method === "bevat" ? "moet bevatten" : "AI-oordeel"}</span>
            <div className="pre-line">{c.prompt}</div>
            <div className="card-note">Goed als: {c.expected}</div>
            <button className="btn ghost" disabled={busy} onClick={() => run(async () => (await backend.evalDeleteCase(c.id), `Testgeval "${c.name}" verwijderd.`))}>
              Verwijderen
            </button>
          </li>
        ))}
      </ul>
      <div className="grid three">
        <label className="field">
          <span>Naam</span>
          <input aria-label="Naam testgeval" value={form.name} onChange={(e) => setForm({ ...form, name: e.target.value })} />
        </label>
        <label className="field">
          <span>Beoordeling</span>
          <select aria-label="Beoordeling" value={form.method} onChange={(e) => setForm({ ...form, method: e.target.value as EvalMethod })}>
            <option value="bevat">Antwoord moet woorden bevatten</option>
            <option value="ai-oordeel">AI beoordeelt tegen criteria</option>
          </select>
        </label>
      </div>
      <label className="field">
        <span>Testvraag</span>
        <textarea aria-label="Testvraag evaluatie" rows={2} value={form.prompt} onChange={(e) => setForm({ ...form, prompt: e.target.value })} />
      </label>
      <label className="field">
        <span>{form.method === "bevat" ? "Moet bevatten (gescheiden door komma's)" : "Criteria voor een goed antwoord"}</span>
        <input aria-label="Verwacht antwoord" value={form.expected} onChange={(e) => setForm({ ...form, expected: e.target.value })} />
      </label>
      <div className="row">
        <button
          className="btn ghost"
          disabled={busy || !form.name.trim() || !form.prompt.trim() || !form.expected.trim()}
          onClick={() =>
            run(async () => {
              const c = await backend.evalAddCase(agent.id, form.name, form.prompt, form.expected, form.method);
              setForm({ ...form, name: "", prompt: "", expected: "" });
              return `Testgeval "${c.name}" toegevoegd.`;
            })
          }
        >
          Testgeval toevoegen
        </button>
        <button className="btn primary" disabled={busy || data.cases.length === 0} onClick={() => testRound(null)}>
          Testronde (opgeslagen instelling)
        </button>
        {changed && (
          <button className="btn ghost" disabled={busy || data.cases.length === 0} onClick={() => testRound(draft)}>
            Testronde (niet opgeslagen wijzigingen)
          </button>
        )}
      </div>
      <Status message={message} />

      {data.runs.length > 0 && (
        <table className="log-table">
          <thead>
            <tr>
              <th>Wanneer</th>
              <th>Instelling</th>
              <th>Score</th>
              <th>Tokens</th>
              <th>Tijd</th>
              <th>Kosten</th>
            </tr>
          </thead>
          <tbody>
            {data.runs.map((r) => (
              <tr key={r.id}>
                <td>
                  <button className="btn ghost" aria-expanded={open === r.id} onClick={() => show(r.id)}>
                    {formatDateTime(r.started_at)}
                  </button>
                  {open === r.id && (
                    <ul className="stack">
                      {results.map((x) => (
                        <li key={x.case_id}>
                          <span className={`badge ${x.passed ? "ok" : "danger"}`}>{x.passed ? "Geslaagd" : "Niet geslaagd"}</span> {x.case_name}: {x.reason}
                          {x.output && <div className="pre-line card-note">{x.output}</div>}
                        </li>
                      ))}
                    </ul>
                  )}
                </td>
                <td>{r.config_label}</td>
                <td>
                  {r.passed}/{r.cases} ({r.score}%)
                </td>
                <td>{r.tokens}</td>
                <td>{(r.millis / 1000).toFixed(1)} s</td>
                <td>{r.cost_cents === null ? "onbekend" : `€${(r.cost_cents / 100).toFixed(4)}`}</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </div>
  );
}
