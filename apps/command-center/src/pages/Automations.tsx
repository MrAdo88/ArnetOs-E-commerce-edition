import { useCallback, useEffect, useState } from "react";
import { CalendarClock } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { formatCents, formatDateTime } from "../lib/format";
import { usePolled } from "../lib/hooks";
import type { Automation, AutomationRun, CatchUp, NewAutomation, RunState, ScheduleKind, WorkflowSuggestion } from "../lib/types";

// Planner (B89): terugkerende en geplande taken. Elke uitvoering is een gewone werkstroom met
// dezelfde rechten, goedkeuringen en budgetten; een planning geeft nooit extra rechten.

export const RUN_STATE: Record<RunState, { label: string; tone: string }> = {
  gepland: { label: "Gepland", tone: "planned" },
  bezig: { label: "Bezig", tone: "planned" },
  wacht_op_goedkeuring: { label: "Wacht op goedkeuring", tone: "demo" },
  geblokkeerd: { label: "Geblokkeerd", tone: "demo" },
  geslaagd: { label: "Geslaagd", tone: "ok" },
  mislukt: { label: "Niet gelukt", tone: "danger" },
  onzeker: { label: "Onzeker", tone: "demo" },
  overgeslagen: { label: "Overgeslagen", tone: "off" },
  geannuleerd: { label: "Geannuleerd", tone: "off" },
};

const KINDS: [ScheduleKind, string][] = [
  ["dagelijks", "Iedere dag"],
  ["werkdagen", "Iedere werkdag"],
  ["wekelijks", "Wekelijks"],
  ["maandelijks", "Maandelijks"],
  ["eenmalig", "Eenmalig"],
];
const DAYS = ["ma", "di", "wo", "do", "vr", "za", "zo"];
const CATCH_UP: [CatchUp, string][] = [
  ["een_keer", "Eén keer inhalen"],
  ["overslaan", "Overslaan"],
  ["beperkt", "Beperkt inhalen (max. 3, één tegelijk)"],
];

/** Kosten eerlijk: onbekend is geen €0. */
export function runCost(r: AutomationRun): string {
  return r.cost_cents === null ? "kosten onbekend" : formatCents(r.cost_cents);
}

/** Standaard de eerste actieve agent uit het eigen team (B100: geen vaste agentnaam). */
function emptyForm(timezone: string, agentId = ""): NewAutomation {
  return {
    title: "",
    instruction: "",
    agent_id: agentId,
    schedule: { kind: "werkdagen", time: "08:00", days: [1], day_of_month: 1, date: "" },
    timezone,
    catch_up: "een_keer",
    max_cost_cents: null,
  };
}

function Runs({ id }: { id: number }) {
  const { backend } = useApp();
  const runs = usePolled(useCallback(() => backend.automationRuns(id), [backend, id]), 5000);
  if (!runs.data?.length) return <p className="muted">Nog geen uitvoeringen.</p>;
  return (
    <ul className="stack" aria-label="Geschiedenis">
      {runs.data.map((r) => (
        <li key={r.id}>
          <span className={`badge ${RUN_STATE[r.state].tone}`}>{RUN_STATE[r.state].label}</span>{" "}
          {r.scheduled_for.endsWith("#nu") ? `Handmatig, ${formatDateTime(r.started_at ?? "")}` : formatDateTime(r.scheduled_for)} · {runCost(r)}
          {r.error && <div className="muted">{r.error}</div>}
          {r.result && (
            <details>
              <summary>Resultaat</summary>
              <div style={{ whiteSpace: "pre-wrap" }}>{r.result}</div>
            </details>
          )}
        </li>
      ))}
    </ul>
  );
}

export function Automations() {
  const { backend } = useApp();
  const list = usePolled(useCallback(() => backend.automationsList(), [backend]), 10000);
  const suggestions = usePolled(useCallback(() => backend.automationSuggestions(), [backend]), 15000);
  const agents = usePolled(useCallback(() => backend.listAgents(), [backend]));
  const firstAgent = (agents.data ?? []).find((a) => a.status === "actief")?.id ?? "";
  useEffect(() => {
    if (firstAgent) setForm((f) => (f.agent_id ? f : { ...f, agent_id: firstAgent }));
  }, [firstAgent]);
  // Eerlijk (B91): draait er nu iets dat automatiseringen kan uitvoeren?
  const background = usePolled(useCallback(() => backend.backgroundStatus(), [backend]), 30000);
  const [timezone, setTimezone] = useState("Europe/Amsterdam");
  const [form, setForm] = useState<NewAutomation>(() => emptyForm("Europe/Amsterdam"));
  const [editing, setEditing] = useState<number | null>(null);
  const [showForm, setShowForm] = useState(false);
  const [open, setOpen] = useState<number | null>(null);
  const [message, setMessage] = useState<{ ok: boolean; text: string } | null>(null);
  const [busy, setBusy] = useState(false);
  const [requestKey, setRequestKey] = useState(() => crypto.randomUUID?.() ?? String(Date.now()));

  useEffect(() => {
    void backend.automationTimezone().then((z) => {
      setTimezone(z);
      setForm((f) => ({ ...f, timezone: z }));
    });
  }, [backend]);

  const run = async (f: () => Promise<string>) => {
    setBusy(true);
    setMessage(null);
    try {
      setMessage({ ok: true, text: await f() });
      list.reload();
      suggestions.reload();
    } catch (e) {
      setMessage({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };
  const adoptSuggestion = (sug: WorkflowSuggestion) => {
    setEditing(null);
    setForm({
      title: sug.title,
      instruction: sug.instruction,
      agent_id: sug.agent_id,
      schedule: sug.schedule,
      timezone,
      catch_up: "een_keer",
      max_cost_cents: null,
    });
    setShowForm(true);
    setMessage({ ok: true, text: `Voorstel "${sug.title}" ingevuld. Controleer het ritme en klik op "Automatisering maken" om het vast te leggen.` });
  };
  const s = form.schedule;
  const setSchedule = (patch: Partial<NewAutomation["schedule"]>) => setForm({ ...form, schedule: { ...s, ...patch } });
  const edit = (a: Automation) => {
    setEditing(a.id);
    setShowForm(true);
    setForm({ title: a.title, instruction: a.instruction, agent_id: a.agent_id, schedule: a.schedule, timezone: a.timezone, catch_up: a.catch_up, max_cost_cents: a.max_cost_cents });
  };
  const save = () =>
    run(async () => {
      const a = editing === null ? await backend.automationCreate(form, requestKey) : await backend.automationUpdate(editing, form);
      setForm(emptyForm(timezone, firstAgent));
      setEditing(null);
      setShowForm(false);
      setRequestKey(crypto.randomUUID?.() ?? String(Date.now()));
      return `${editing === null ? "Automatisering gemaakt" : "Opgeslagen"}: ${a.title} — ${a.description}.`;
    });

  return (
    <section className="card stack" aria-label="Automatiseringen">
      <div className="row between">
        <h2 className="section-title">
          <CalendarClock size={16} aria-hidden /> Automatiseringen
        </h2>
        {!showForm && (
          <button className="btn primary" onClick={() => setShowForm(true)}>
            Nieuwe automatisering
          </button>
        )}
      </div>
      <p className="muted">
        Laat een agent iets op vaste momenten doen, bijvoorbeeld iedere werkdag om 08:00 een briefing. Elke uitvoering gebruikt dezelfde rechten en
        goedkeuringen als altijd: betalen en dingen naar buiten sturen gaan nooit vanzelf. Een automatisering draait alleen zolang ARNET aanstaat (de
        app of de achtergrondservice); gemiste momenten worden volgens jouw keuze ingehaald of overgeslagen, en eerlijk vastgelegd.
      </p>

      {background.data && (
        <p className={background.data.runtime === "geen" || background.data.noodstop ? "error-text" : "muted"} role="note" aria-label="Wanneer automatiseringen draaien">
          {background.data.uitleg}
          {background.data.last_gap_to && background.data.last_gap_from && (
            <> Laatst draaide ARNET niet van {formatDateTime(background.data.last_gap_from)} tot {formatDateTime(background.data.last_gap_to)}.</>
          )}
        </p>
      )}

      {suggestions.data && suggestions.data.length > 0 && (
        <section className="card stack" aria-label="Voorstellen van ARIA">
          <h3 className="section-title">Voorstellen van ARIA (terugkerende taken)</h3>
          <p className="muted small">
            Gebaseerd op jouw echte afgeronde opdrachten uit de afgelopen 30 dagen. Niets gaat vanzelf aan: jij beslist per voorstel.
          </p>
          <ul className="stack">
            {suggestions.data.map((sug) => (
              <li key={sug.key} className="row between" style={{ gap: 12, flexWrap: "wrap" }}>
                <div>
                  <strong>{sug.title}</strong> <span className="muted">({sug.agent_name})</span>
                  <div className="muted small">
                    {sug.reason} · Voorgesteld ritme: {sug.schedule_label}
                  </div>
                </div>
                <div className="row">
                  <button className="btn primary small" disabled={busy} onClick={() => adoptSuggestion(sug)}>
                    Inplannen
                  </button>
                  <button
                    className="btn ghost small"
                    disabled={busy}
                    onClick={() => void run(async () => (await backend.automationSuggestionDismiss(sug.key), `Voorstel "${sug.title}" genegeerd.`))}
                  >
                    Negeren
                  </button>
                </div>
              </li>
            ))}
          </ul>
        </section>
      )}

      {showForm && (
        <div className="card stack" role="form" aria-label={editing === null ? "Nieuwe automatisering" : "Automatisering wijzigen"}>
          <div className="grid three">
            <label className="field">
              <span>Naam</span>
              <input aria-label="Naam automatisering" maxLength={80} value={form.title} onChange={(e) => setForm({ ...form, title: e.target.value })} />
            </label>
            <label className="field">
              <span>Agent</span>
              <select aria-label="Agent voor automatisering" value={form.agent_id} onChange={(e) => setForm({ ...form, agent_id: e.target.value })}>
                {(agents.data ?? []).map((a) => (
                  <option key={a.id} value={a.id}>
                    {a.name}
                  </option>
                ))}
              </select>
            </label>
            <label className="field">
              <span>Hoe vaak</span>
              <select aria-label="Hoe vaak" value={s.kind} onChange={(e) => setSchedule({ kind: e.target.value as ScheduleKind })}>
                {KINDS.map(([k, l]) => (
                  <option key={k} value={k}>
                    {l}
                  </option>
                ))}
              </select>
            </label>
          </div>
          <label className="field">
            <span>Wat moet er gebeuren?</span>
            <textarea aria-label="Opdracht automatisering" rows={3} value={form.instruction} onChange={(e) => setForm({ ...form, instruction: e.target.value })} />
          </label>
          <div className="grid three">
            <label className="field">
              <span>Tijd ({form.timezone})</span>
              <input aria-label="Tijd" type="time" value={s.time} onChange={(e) => setSchedule({ time: e.target.value })} />
            </label>
            {s.kind === "wekelijks" && (
              <fieldset className="field">
                <legend>Dagen</legend>
                <div className="row">
                  {DAYS.map((d, i) => (
                    <label key={d}>
                      <input
                        type="checkbox"
                        aria-label={`Dag ${d}`}
                        checked={s.days.includes(i + 1)}
                        onChange={(e) => setSchedule({ days: e.target.checked ? [...s.days, i + 1].sort() : s.days.filter((x) => x !== i + 1) })}
                      />{" "}
                      {d}
                    </label>
                  ))}
                </div>
              </fieldset>
            )}
            {s.kind === "maandelijks" && (
              <label className="field">
                <span>Dag van de maand</span>
                <input aria-label="Dag van de maand" type="number" min={1} max={31} value={s.day_of_month} onChange={(e) => setSchedule({ day_of_month: Number(e.target.value) })} />
              </label>
            )}
            {s.kind === "eenmalig" && (
              <label className="field">
                <span>Datum</span>
                <input aria-label="Datum" type="date" value={s.date} onChange={(e) => setSchedule({ date: e.target.value })} />
              </label>
            )}
            <label className="field">
              <span>Gemist (computer uit of slaapstand)</span>
              <select aria-label="Gemiste momenten" value={form.catch_up} onChange={(e) => setForm({ ...form, catch_up: e.target.value as CatchUp })}>
                {CATCH_UP.map(([k, l]) => (
                  <option key={k} value={k}>
                    {l}
                  </option>
                ))}
              </select>
            </label>
            <label className="field">
              <span>Kostenlimiet per keer in € (optioneel)</span>
              <input
                aria-label="Kostenlimiet per keer"
                inputMode="decimal"
                value={form.max_cost_cents === null ? "" : String(form.max_cost_cents / 100).replace(".", ",")}
                onChange={(e) => {
                  const v = e.target.value.trim().replace(",", ".");
                  setForm({ ...form, max_cost_cents: v === "" || Number.isNaN(Number(v)) ? null : Math.round(Number(v) * 100) });
                }}
              />
            </label>
          </div>
          {form.max_cost_cents !== null && (
            <p className="muted">Met een kostenlimiet stopt een uitvoering als de kosten hoger worden, of als ze onbekend zijn (betaalde AI zonder bekende prijs).</p>
          )}
          <div className="row">
            <button className="btn primary" disabled={busy || !form.title.trim() || !form.instruction.trim()} onClick={() => void save()}>
              {editing === null ? "Automatisering maken" : "Opslaan"}
            </button>
            <button
              className="btn ghost"
              onClick={() => {
                setShowForm(false);
                setEditing(null);
                setForm(emptyForm(timezone, firstAgent));
              }}
            >
              Annuleren
            </button>
          </div>
        </div>
      )}

      {message && (
        <p className={message.ok ? "ok-text" : "error-text"} role="status">
          {message.text}
        </p>
      )}
      {list.error && <div className="error-banner">{list.error}</div>}
      {list.data && list.data.length === 0 && !showForm && (
        <p className="muted">Nog geen automatiseringen. Je kunt er ook een maken door ARIA te vragen, bijvoorbeeld: "Maak iedere maandag om 9 uur een salesrapport".</p>
      )}
      {list.data && list.data.length > 0 && (
        <ul className="stack" aria-label="Lijst automatiseringen">
          {list.data.map((a) => (
            <li key={a.id} className="card stack">
              <div className="row between">
                <button className="btn ghost" aria-expanded={open === a.id} onClick={() => setOpen(open === a.id ? null : a.id)}>
                  <strong>{a.title}</strong>
                </button>
                <span className={`badge ${a.status === "actief" ? "ok" : "demo"}`}>{a.status === "actief" ? "Actief" : a.status === "gepauzeerd" ? "Gepauzeerd" : "Geblokkeerd"}</span>
              </div>
              <div className="muted">
                {a.agent_name} · {a.description}
              </div>
              <div>
                Volgende keer: {a.status === "gepauzeerd" ? "gepauzeerd" : a.next_run_at ? formatDateTime(a.next_run_at) : "geen (eenmalig, al gedaan)"}
                {a.last_run && (
                  <>
                    {" "}
                    · Laatst: <span className={`badge ${RUN_STATE[a.last_run.state].tone}`}>{RUN_STATE[a.last_run.state].label}</span>
                  </>
                )}
              </div>
              {a.status === "geblokkeerd" && <p className="error-text">Geblokkeerd: {a.blocked_reason}</p>}
              <div className="row">
                <button
                  className="btn ghost"
                  disabled={busy || a.status === "geblokkeerd"}
                  onClick={() => void run(async () => `${a.title}: uitvoering gestart (${RUN_STATE[(await backend.automationRunNow(a.id)).state].label.toLowerCase()}).`)}
                >
                  Nu uitvoeren
                </button>
                <button className="btn ghost" disabled={busy} onClick={() => edit(a)}>
                  Wijzigen
                </button>
                {a.status === "gepauzeerd" ? (
                  <button className="btn ghost" disabled={busy} onClick={() => void run(async () => (await backend.automationSetStatus(a.id, "actief"), `${a.title} hervat.`))}>
                    Hervatten
                  </button>
                ) : (
                  <button className="btn ghost" disabled={busy} onClick={() => void run(async () => (await backend.automationSetStatus(a.id, "gepauzeerd"), `${a.title} gepauzeerd.`))}>
                    Pauzeren
                  </button>
                )}
                <button
                  className="btn ghost"
                  disabled={busy}
                  onClick={() => {
                    if (window.confirm(`Automatisering "${a.title}" verwijderen? Een lopende uitvoering wordt geannuleerd.`))
                      void run(async () => (await backend.automationSetStatus(a.id, "verwijderd"), `${a.title} verwijderd.`));
                  }}
                >
                  Verwijderen
                </button>
              </div>
              {open === a.id && <Runs id={a.id} />}
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
