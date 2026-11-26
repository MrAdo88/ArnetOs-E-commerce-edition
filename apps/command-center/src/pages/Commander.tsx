import { useCallback, useEffect, useState } from "react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { planFields } from "../lib/commander";
import type { Agent, CommanderPlan, CommanderSkill, CommanderStarted, CommanderStep, CommanderWorkflow } from "../lib/types";

/**
 * Task Commander, Skill Engine en Workflow Library (B164). Plannen maak je hier; het werk zelf zie je bij
 * Taken. Niets start vanzelf: de AI stelt alleen voor, jij past aan en klikt op Plan starten.
 */

type Note = { ok: boolean; text: string } | null;

const emptyStep = (key: string, agent: string): CommanderStep => ({ key, agent, title: "", description: "", criteria: "", after: [] });

function NoteLine({ note }: { note: Note }) {
  if (!note) return null;
  return (
    <p className={note.ok ? "cm-ok" : "error-banner"} role={note.ok ? "status" : "alert"}>
      {note.text}
    </p>
  );
}

function startedText(s: CommanderStarted) {
  return `Gestart: hoofdopdracht #${s.root.id} (${s.root.agent_name}) met ${s.steps.length} stap(pen). Je volgt het bij Taken en in de Live Shell.`;
}

/** Velden invullen voor een skill of werkstroom. ARNET vult zelf niets in. */
function Fields({ names, values, setValues, label }: { names: string[]; values: Record<string, string>; setValues: (v: Record<string, string>) => void; label: string }) {
  if (names.length === 0) return null;
  return (
    <div className="cm-fields">
      {names.map((n) => (
        <label key={n}>
          <span>[{n}]</span>
          <input type="text" aria-label={`${label}: ${n}`} value={values[n] ?? ""} onChange={(e) => setValues({ ...values, [n]: e.target.value })} />
        </label>
      ))}
    </div>
  );
}

function PlanEditor({ plan, setPlan, team }: { plan: CommanderPlan; setPlan: (p: CommanderPlan) => void; team: Agent[] }) {
  const setStep = (i: number, s: Partial<CommanderStep>) => setPlan({ ...plan, steps: plan.steps.map((x, j) => (j === i ? { ...x, ...s } : x)) });
  const nextKey = () => String(Math.max(0, ...plan.steps.map((s) => Number(s.key) || 0)) + 1);
  const agentSelect = (value: string, onChange: (v: string) => void, label: string) => (
    <select aria-label={label} value={value} onChange={(e) => onChange(e.target.value)}>
      {team.map((a) => (
        <option key={a.id} value={a.id}>
          {a.name}
        </option>
      ))}
    </select>
  );
  return (
    <div className="stack">
      <label className="cm-row">
        <span>Doel</span>
        <input type="text" aria-label="Doel van het plan" value={plan.goal} onChange={(e) => setPlan({ ...plan, goal: e.target.value })} />
      </label>
      <label className="cm-row">
        <span>Samenvoegen door</span>
        {agentSelect(plan.coordinator, (v) => setPlan({ ...plan, coordinator: v }), "Samenvoegende agent")}
      </label>
      <ol className="cm-steps">
        {plan.steps.map((s, i) => (
          <li key={i} className="cm-step" aria-label={`Stap ${s.key}`}>
            <div className="cm-step-head">
              <b>Stap {s.key}</b>
              {agentSelect(s.agent, (v) => setStep(i, { agent: v }), `Agent voor stap ${s.key}`)}
              <button
                className="btn small ghost"
                aria-label={`Stap ${s.key} verwijderen`}
                onClick={() => setPlan({ ...plan, steps: plan.steps.filter((_, j) => j !== i).map((x) => ({ ...x, after: x.after.filter((a) => a !== s.key) })) })}
              >
                Verwijderen
              </button>
            </div>
            <input type="text" aria-label={`Titel van stap ${s.key}`} placeholder="Titel" value={s.title} onChange={(e) => setStep(i, { title: e.target.value })} />
            <textarea aria-label={`Wat moet stap ${s.key} doen`} placeholder="Wat moet de agent doen?" rows={2} value={s.description} onChange={(e) => setStep(i, { description: e.target.value })} />
            {plan.steps.length > 1 && (
              <div className="cm-after" role="group" aria-label={`Stap ${s.key} wacht op`}>
                <span className="muted small">Wacht op:</span>
                {plan.steps
                  .filter((x) => x.key !== s.key)
                  .map((x) => (
                    <label key={x.key} className="cm-chk">
                      <input
                        type="checkbox"
                        checked={s.after.includes(x.key)}
                        onChange={(e) => setStep(i, { after: e.target.checked ? [...s.after, x.key] : s.after.filter((a) => a !== x.key) })}
                      />
                      stap {x.key}
                    </label>
                  ))}
              </div>
            )}
          </li>
        ))}
      </ol>
      {plan.steps.length < 8 && (
        <button className="btn ghost" onClick={() => setPlan({ ...plan, steps: [...plan.steps, emptyStep(nextKey(), team[0]?.id ?? "")] })}>
          Stap toevoegen
        </button>
      )}
      <p className="muted small">Stappen zonder "wacht op" gebeuren tegelijk. Een stap kan maar voor één andere stap een voorwaarde zijn. Hooguit 8 stappen.</p>
    </div>
  );
}

function MakePlan({ team, plan, setPlan, reloadFlows }: { team: Agent[]; plan: CommanderPlan | null; setPlan: (p: CommanderPlan | null) => void; reloadFlows: () => void }) {
  const { backend, navigate } = useApp();
  const [text, setText] = useState("");
  const [busy, setBusy] = useState(false);
  const [note, setNote] = useState<Note>(null);
  const [saveName, setSaveName] = useState("");
  const coord = team.find((a) => a.id === "ceo")?.id ?? team[0]?.id ?? "";
  const propose = async () => {
    setBusy(true);
    setNote(null);
    try {
      const res = await backend.commanderPropose(text);
      if (res.answer) {
        setPlan(null);
        setNote({ ok: true, text: res.answer });
      } else if (res.plan) {
        setPlan(res.plan);
        setNote({ ok: true, text: "Voorstel van de AI. Controleer en pas het aan; er is nog niets gestart." });
      }
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };
  const start = async () => {
    if (!plan) return;
    setBusy(true);
    try {
      const s = await backend.commanderStart(plan);
      setNote({ ok: true, text: startedText(s) });
      setPlan(null);
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };
  const save = async () => {
    if (!plan) return;
    try {
      await backend.workflowSave(saveName, "", plan);
      setNote({ ok: true, text: `Bewaard als werkstroom "${saveName.trim()}".` });
      setSaveName("");
      reloadFlows();
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    }
  };
  return (
    <section className="card stack" role="region" aria-label="Plan maken">
      <label className="stack">
        <span>Wat moet er gebeuren? Beschrijf het in gewone taal.</span>
        <textarea aria-label="Opdracht in gewone taal" rows={3} value={text} onChange={(e) => setText(e.target.value)} placeholder="Bijv. Lanceer onze nieuwe theepot: productinfo, beelden en drie social posts" />
      </label>
      <div className="row">
        <button className="btn" disabled={busy || !text.trim()} onClick={propose}>
          Plan voorstellen (AI)
        </button>
        <button className="btn ghost" disabled={busy} onClick={() => setPlan({ goal: text.trim(), coordinator: coord, steps: [emptyStep("1", team[0]?.id ?? "")] })}>
          Zelf samenstellen
        </button>
      </div>
      <NoteLine note={note} />
      {plan && (
        <>
          <PlanEditor plan={plan} setPlan={setPlan} team={team} />
          <div className="row">
            <button className="btn" disabled={busy} onClick={start}>
              Plan starten
            </button>
            <button className="btn ghost" onClick={() => setPlan(null)}>
              Weggooien
            </button>
            <input type="text" aria-label="Naam voor de werkstroom" placeholder="Naam om te bewaren" value={saveName} onChange={(e) => setSaveName(e.target.value)} />
            <button className="btn ghost" disabled={!saveName.trim()} onClick={save}>
              Bewaren als werkstroom
            </button>
          </div>
        </>
      )}
      <p className="muted small">
        Elke agent werkt met zijn eigen rechten. Geld, publiceren en versturen vragen altijd jouw akkoord. Het werk volg je bij{" "}
        <button className="linklike" onClick={() => navigate("tasks")}>
          Taken
        </button>
        .
      </p>
    </section>
  );
}

function Skills({ team }: { team: Agent[] }) {
  const { backend } = useApp();
  const [list, setList] = useState<CommanderSkill[] | null>(null);
  const [edit, setEdit] = useState<CommanderSkill | null>(null);
  const [run, setRun] = useState<{ id: number; values: Record<string, string> } | null>(null);
  const [note, setNote] = useState<Note>(null);
  const reload = useCallback(() => void backend.skillsList().then(setList).catch((e) => setNote({ ok: false, text: errorText(e) })), [backend]);
  useEffect(reload, [reload]);
  const name = (id: string) => team.find((a) => a.id === id)?.name ?? id;
  const save = async () => {
    if (!edit) return;
    try {
      await backend.skillSave(edit);
      setEdit(null);
      setNote({ ok: true, text: "Skill opgeslagen." });
      reload();
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    }
  };
  const start = async (s: CommanderSkill) => {
    try {
      const w = await backend.skillRun(s.id, run?.id === s.id ? run.values : {});
      setRun(null);
      setNote({ ok: true, text: `Gestart: #${w.id} ${w.title} (${w.agent_name}). Je volgt het bij Taken.` });
      reload();
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    }
  };
  return (
    <section className="card stack" role="region" aria-label="Skills">
      <p className="muted">Een skill is een opdracht die je vaak geeft, voor één agent. Woorden tussen [haken] vul je bij het starten in.</p>
      <NoteLine note={note} />
      {list === null && <p className="muted">Laden…</p>}
      {list?.length === 0 && !edit && <p className="muted">Nog geen eigen skills.</p>}
      <ul className="cm-list">
        {list?.map((s) => (
          <li key={s.id} className="cm-item" aria-label={`Skill ${s.name}`}>
            <div className="cm-item-head">
              <b>{s.name}</b>
              <span className="muted small">
                {name(s.agent_id)} · {s.uses}× gebruikt
              </span>
            </div>
            <p className="small">{s.instruction}</p>
            <Fields names={s.fields} values={run?.id === s.id ? run.values : {}} setValues={(v) => setRun({ id: s.id, values: v })} label={s.name} />
            <div className="row">
              <button className="btn small" onClick={() => start(s)}>
                Starten
              </button>
              <button className="btn small ghost" onClick={() => setEdit({ ...s })}>
                Bewerken
              </button>
              <button
                className="btn small ghost"
                onClick={async () => {
                  try {
                    await backend.skillDelete(s.id);
                    reload();
                  } catch (e) {
                    setNote({ ok: false, text: errorText(e) });
                  }
                }}
              >
                Verwijderen
              </button>
            </div>
          </li>
        ))}
      </ul>
      {edit ? (
        <div className="stack cm-form" role="group" aria-label="Skill bewerken">
          <input type="text" aria-label="Naam van de skill" placeholder="Naam" value={edit.name} onChange={(e) => setEdit({ ...edit, name: e.target.value })} />
          <select aria-label="Agent van de skill" value={edit.agent_id} onChange={(e) => setEdit({ ...edit, agent_id: e.target.value })}>
            {team.map((a) => (
              <option key={a.id} value={a.id}>
                {a.name}
              </option>
            ))}
          </select>
          <textarea aria-label="Opdracht van de skill" rows={3} placeholder="Bijv. Schrijf een productbeschrijving voor [product] in een [toon] toon." value={edit.instruction} onChange={(e) => setEdit({ ...edit, instruction: e.target.value })} />
          <p className="muted small">Velden: {planFields(edit.instruction).map((f) => `[${f}]`).join(", ") || "geen"}</p>
          <div className="row">
            <button className="btn" onClick={save}>
              Skill opslaan
            </button>
            <button className="btn ghost" onClick={() => setEdit(null)}>
              Annuleren
            </button>
          </div>
        </div>
      ) : (
        <button className="btn ghost" onClick={() => setEdit({ id: 0, name: "", agent_id: team[0]?.id ?? "", instruction: "", criteria: "", uses: 0, last_used_at: null, fields: [] })}>
          Nieuwe skill
        </button>
      )}
    </section>
  );
}

function Workflows({ flows, reload, team, openInEditor }: { flows: CommanderWorkflow[] | null; reload: () => void; team: Agent[]; openInEditor: (p: CommanderPlan) => void }) {
  const { backend } = useApp();
  const [values, setValues] = useState<Record<string, Record<string, string>>>({});
  const [note, setNote] = useState<Note>(null);
  const name = (id: string) => team.find((a) => a.id === id)?.name ?? id;
  return (
    <section className="card stack" role="region" aria-label="Werkstromen">
      <p className="muted">Kant-en-klare plannen voor meerdere agents. Ingebouwde werkstromen kun je alleen gebruiken als de agents ervan in jouw team zitten.</p>
      <NoteLine note={note} />
      {flows === null && <p className="muted">Laden…</p>}
      <ul className="cm-list">
        {flows?.map((w) => (
          <li key={w.id} className="cm-item" aria-label={`Werkstroom ${w.name}`}>
            <div className="cm-item-head">
              <b>{w.name}</b>
              <span className="muted small">
                {w.builtin ? "Ingebouwd" : `Eigen · ${w.uses}× gebruikt`}
              </span>
            </div>
            {w.description && <p className="small">{w.description}</p>}
            <ol className="small cm-mini">
              {w.plan.steps.map((s) => (
                <li key={s.key}>
                  {name(s.agent)}: {s.title}
                  {s.after.length > 0 && <span className="muted"> (na stap {s.after.join(", ")})</span>}
                </li>
              ))}
            </ol>
            {!w.available ? (
              <p className="muted small">Niet beschikbaar: deze agents zitten niet in jouw editie of team: {w.missing.map(name).join(", ")}.</p>
            ) : (
              <>
                <Fields names={w.fields} values={values[w.id] ?? {}} setValues={(v) => setValues({ ...values, [w.id]: v })} label={w.name} />
                <div className="row">
                  <button
                    className="btn small"
                    onClick={async () => {
                      try {
                        setNote({ ok: true, text: startedText(await backend.workflowStart(w.id, values[w.id] ?? {})) });
                        reload();
                      } catch (e) {
                        setNote({ ok: false, text: errorText(e) });
                      }
                    }}
                  >
                    Starten
                  </button>
                  <button className="btn small ghost" onClick={() => openInEditor(w.plan)}>
                    Aanpassen in plan
                  </button>
                  {!w.builtin && (
                    <button
                      className="btn small ghost"
                      onClick={async () => {
                        try {
                          await backend.workflowDelete(w.id);
                          reload();
                        } catch (e) {
                          setNote({ ok: false, text: errorText(e) });
                        }
                      }}
                    >
                      Verwijderen
                    </button>
                  )}
                </div>
              </>
            )}
          </li>
        ))}
      </ul>
    </section>
  );
}

export function Commander() {
  const { backend } = useApp();
  const [tab, setTab] = useState<"plan" | "skills" | "flows">("plan");
  const [team, setTeam] = useState<Agent[]>([]);
  const [plan, setPlan] = useState<CommanderPlan | null>(null);
  const [flows, setFlows] = useState<CommanderWorkflow[] | null>(null);
  useEffect(() => void backend.listAgents().then(setTeam).catch(() => setTeam([])), [backend]);
  const reloadFlows = useCallback(() => void backend.workflowsList().then(setFlows).catch(() => setFlows([])), [backend]);
  useEffect(reloadFlows, [reloadFlows]);
  return (
    <div className="stack" role="region" aria-label="Task Commander">
      <p className="lead">
        Beschrijf in gewone taal wat er moet gebeuren. De AI stelt een plan voor meerdere agents voor; jij past het aan en start het. Vaste opdrachten bewaar je als skill
        (één agent) of werkstroom (meerdere agents).
      </p>
      <div className="tabs" role="tablist" aria-label="Onderdeel">
        {(
          [
            ["plan", "Plan maken"],
            ["skills", "Skills"],
            ["flows", "Werkstromen"],
          ] as const
        ).map(([id, l]) => (
          <button key={id} role="tab" aria-selected={tab === id} className={tab === id ? "on" : undefined} onClick={() => setTab(id)}>
            {l}
          </button>
        ))}
      </div>
      {tab === "plan" && <MakePlan team={team} plan={plan} setPlan={setPlan} reloadFlows={reloadFlows} />}
      {tab === "skills" && <Skills team={team} />}
      {tab === "flows" && (
        <Workflows
          flows={flows}
          reload={reloadFlows}
          team={team}
          openInEditor={(p) => {
            setPlan(structuredClone(p));
            setTab("plan");
          }}
        />
      )}
    </div>
  );
}
