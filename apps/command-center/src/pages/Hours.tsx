import { useCallback, useEffect, useState } from "react";
import { FileText, Play, Plus, ShieldCheck, Square, Trash2, X } from "lucide-react";
import { useApp } from "../App";
import { errorText, formatMinutes, hoursAmount, mondayOf, parseDuration } from "../lib/api";
import { centsToInput, formatCents, parseEuroInput } from "../lib/format";
import { usePolled } from "../lib/hooks";
import type { InvoiceHoursRequest, RunningTimer } from "../lib/types";

type Feedback = { ok: boolean; text: string } | null;

const todayIso = () => {
  const d = new Date();
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
};

const dayNl = (day: string) => new Date(`${day}T12:00:00`).toLocaleDateString("nl-NL", { weekday: "short", day: "numeric", month: "short" });

/** Tarief uit het invoerveld: leeg = 0 (niet declarabel), ongeldig = fout. */
function rateFrom(text: string): number {
  const r = parseEuroInput(text);
  if (r === undefined) throw "Ongeldig uurtarief. Schrijf bijv. 85 of 85,50";
  return r ?? 0;
}

function Elapsed({ timer }: { timer: RunningTimer }) {
  const [now, setNow] = useState(Date.now());
  useEffect(() => {
    const t = setInterval(() => setNow(Date.now()), 1000);
    return () => clearInterval(t);
  }, []);
  const secs = Math.max(0, Math.floor((now - Date.parse(timer.started_at)) / 1000));
  const h = Math.floor(secs / 3600);
  const m = Math.floor((secs % 3600) / 60);
  const s = secs % 60;
  return (
    <span className="kpi small" aria-label="Lopende tijd">
      {h}:{String(m).padStart(2, "0")}:{String(s).padStart(2, "0")}
    </span>
  );
}

function InvoiceForm({ client, onDone }: { client: string; onDone: (text: string) => void }) {
  const { backend } = useApp();
  const [req, setReq] = useState<InvoiceHoursRequest>({ client, customer_email: "", customer_address: "", vat_code: "hoog" });
  const [error, setError] = useState<string | null>(null);
  // Gegevens uit Relaties overnemen als de klant daar staat
  useEffect(() => {
    backend
      .relationsList(false)
      .then((rs) => {
        const r = rs.find((x) => x.name.toLowerCase() === client.toLowerCase());
        if (r) setReq((cur) => ({ ...cur, customer_email: cur.customer_email || r.email, customer_address: cur.customer_address || r.address }));
      })
      .catch(() => undefined);
  }, [backend, client]);
  const make = async () => {
    try {
      const inv = await backend.hoursInvoice(req);
      onDone(`Conceptfactuur voor ${inv.customer_name} gemaakt (${formatCents(inv.totals.total_cents)} incl. btw). Controleer en verstuur hem bij Facturen.`);
    } catch (e) {
      setError(errorText(e));
    }
  };
  return (
    <div className="card">
      <h3>Factuur maken voor {client}</h3>
      <div className="form-grid">
        <label className="field">
          <span>E-mail van de klant</span>
          <input inputMode="email" autoComplete="email" value={req.customer_email} onChange={(e) => setReq({ ...req, customer_email: e.target.value })} />
        </label>
        <label className="field wide">
          <span>Adres (optioneel)</span>
          <input value={req.customer_address} onChange={(e) => setReq({ ...req, customer_address: e.target.value })} />
        </label>
        <label className="field">
          <span>Btw</span>
          <select value={req.vat_code} onChange={(e) => setReq({ ...req, vat_code: e.target.value as InvoiceHoursRequest["vat_code"] })}>
            <option value="hoog">21%</option>
            <option value="laag">9%</option>
            <option value="nul">0%</option>
            <option value="geen">Vrijgesteld van btw</option>
          </select>
        </label>
      </div>
      <div className="row">
        <button className="btn primary" onClick={make}>
          <FileText size={16} aria-hidden /> Conceptfactuur maken
        </button>
        <button className="btn ghost" onClick={() => onDone("")}>
          <X size={16} aria-hidden /> Annuleren
        </button>
      </div>
      {error && (
        <p className="error-text" role="status">
          {error}
        </p>
      )}
    </div>
  );
}

export function Hours() {
  const { backend, navigate } = useApp();
  const summary = usePolled(useCallback(() => backend.hoursSummary(), [backend]), 30000);
  // Deze week en de drie weken ervoor
  const from = mondayOf(new Date(Date.now() - 21 * 86_400_000));
  const entries = usePolled(useCallback(() => backend.hoursList(from), [backend, from]), 30000);
  const [client, setClient] = useState("");
  const [project, setProject] = useState("");
  const [description, setDescription] = useState("");
  const [rate, setRate] = useState("");
  const [day, setDay] = useState(todayIso());
  const [duration, setDuration] = useState("");
  const [feedback, setFeedback] = useState<Feedback>(null);
  const [invoiceFor, setInvoiceFor] = useState<string | null>(null);
  const [onlyUnbilled, setOnlyUnbilled] = useState(false);
  const timer = summary.data?.timer ?? null;

  const reload = async () => {
    await Promise.all([summary.reload(), entries.reload()]);
  };

  /** Voert een actie uit; geeft de actie zelf een tekst terug, dan wordt die getoond. */
  const act = async (f: () => Promise<unknown>, ok: string) => {
    setFeedback(null);
    try {
      const r = await f();
      setFeedback({ ok: true, text: typeof r === "string" ? r : ok });
      await reload();
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    }
  };

  const startTimer = () => act(() => backend.hoursTimerStart({ client, project, description, rate_cents: rateFrom(rate) }), "Timer gestart");
  const stopTimer = () =>
    act(async () => {
      const e = await backend.hoursTimerStop();
      return `${formatMinutes(e.minutes)} uur bewaard voor ${e.client}`;
    }, "Timer gestopt");
  const addManual = () =>
    act(async () => {
      await backend.hoursAdd({ day, client, project, description, minutes: parseDuration(duration), rate_cents: rateFrom(rate) });
      setDuration("");
      setDescription("");
    }, "Uren bewaard");

  // Laatst gebruikte tarief van een klant overnemen
  const pickClient = (name: string) => {
    setClient(name);
    const last = entries.data?.find((e) => e.client === name);
    if (last && !rate) setRate(centsToInput(last.rate_cents || null));
    if (last && !project) setProject(last.project);
  };
  const clients = Array.from(new Set(entries.data?.map((e) => e.client) ?? []));
  const allEntries = entries.data ?? [];
  const unbilledEntries = allEntries.filter((e) => e.rate_cents > 0 && e.invoice_id === null);
  const visibleEntries = onlyUnbilled && unbilledEntries.length > 0 ? unbilledEntries : allEntries;
  const s = summary.data;

  return (
    <div className="stack">
      <p className="lead">
        <ShieldCheck size={16} aria-hidden className="inline-icon" /> Houd je uren bij met de timer of met de hand. Open
        uren worden met één klik een <strong>conceptfactuur</strong>; versturen gaat altijd via Facturen en wacht op jouw
        goedkeuring.
      </p>

      <section className="grid three">
        <div className="card">
          <div className="card-label">Deze week</div>
          <div className="kpi">{s ? formatMinutes(s.week_minutes) : "–"}</div>
          <div className="card-note">{s ? `${formatMinutes(s.week_billable_minutes)} te factureren` : ""}</div>
        </div>
        <div className="card">
          <div className="card-label">Nog te factureren</div>
          <div className="kpi">{s ? formatCents(s.unbilled_cents) : "–"}</div>
          <div className="card-note">excl. btw</div>
        </div>
        <div className="card">
          <div className="card-label">Timer</div>
          {timer ? (
            <>
              <Elapsed timer={timer} />
              <div className="card-note">
                {timer.client}
                {timer.project ? ` · ${timer.project}` : ""}
              </div>
              <div className="row">
                <button className="btn primary" onClick={stopTimer}>
                  <Square size={16} aria-hidden /> Stoppen en bewaren
                </button>
                <button className="btn ghost small" onClick={() => act(() => backend.hoursTimerCancel(), "Timer weggegooid")}>
                  Weggooien
                </button>
              </div>
            </>
          ) : (
            <div className="card-note">Er loopt geen timer.</div>
          )}
        </div>
      </section>

      <section className="card">
        <h2 className="section-title">Uren bijhouden</h2>
        <div className="form-grid">
          <label className="field">
            <span>Klant</span>
            <input list="hours-clients" value={client} onChange={(e) => pickClient(e.target.value)} placeholder="bijv. Bakkerij De Molen" />
            <datalist id="hours-clients">
              {clients.map((c) => (
                <option key={c} value={c} />
              ))}
            </datalist>
          </label>
          <label className="field">
            <span>Project (optioneel)</span>
            <input value={project} onChange={(e) => setProject(e.target.value)} placeholder="bijv. Website" />
          </label>
          <label className="field">
            <span>Uurtarief (€, leeg = niet factureren)</span>
            <input value={rate} onChange={(e) => setRate(e.target.value)} placeholder="bijv. 85" />
          </label>
          <label className="field wide">
            <span>Omschrijving (optioneel)</span>
            <input value={description} onChange={(e) => setDescription(e.target.value)} />
          </label>
        </div>
        <div className="row">
          <button className="btn primary" disabled={!!timer} onClick={startTimer}>
            <Play size={16} aria-hidden /> Timer starten
          </button>
          <span className="muted">of vul de tijd zelf in:</span>
          <label className="field">
            <span>Datum</span>
            <input type="date" value={day} onChange={(e) => setDay(e.target.value)} />
          </label>
          <label className="field">
            <span>Tijd</span>
            <input value={duration} onChange={(e) => setDuration(e.target.value)} placeholder="bijv. 2:30 of 1,5" />
          </label>
          <button className="btn ghost" onClick={addManual}>
            <Plus size={16} aria-hidden /> Bewaren
          </button>
        </div>
        {feedback && (
          <p className={feedback.ok ? "ok-text" : "error-text"} role="status">
            {feedback.text}{" "}
            {feedback.ok && feedback.text.startsWith("Conceptfactuur") && (
              <button className="link" onClick={() => navigate("invoices")}>
                Naar Facturen →
              </button>
            )}
          </p>
        )}
      </section>

      {!!s?.unbilled.length && (
        <section className="stack">
          <h2 className="section-title">Nog te factureren</h2>
          <div className="card">
            <table className="log-table">
              <tbody>
                {s.unbilled.map((u) => (
                  <tr key={u.client}>
                    <td>{u.client}</td>
                    <td className="muted">{formatMinutes(u.minutes)} uur</td>
                    <td>{formatCents(u.amount_cents)}</td>
                    <td>
                      <button className="btn ghost small" onClick={() => setInvoiceFor(u.client)}>
                        <FileText size={14} aria-hidden /> Factuur maken
                      </button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
          {invoiceFor && (
            <InvoiceForm
              key={invoiceFor}
              client={invoiceFor}
              onDone={(text) => {
                setInvoiceFor(null);
                if (text) {
                  setFeedback({ ok: true, text });
                  void reload();
                }
              }}
            />
          )}
        </section>
      )}

      <section className="stack">
        <div className="row between wrap">
          <h2 className="section-title">
            {onlyUnbilled && unbilledEntries.length > 0 ? `Nog te factureren uren (${unbilledEntries.length})` : "Laatste vier weken"}
          </h2>
          {unbilledEntries.length > 0 && (
            <button type="button" className="btn ghost" onClick={() => setOnlyUnbilled((v) => !v)}>
              {onlyUnbilled ? "Alle uren tonen" : `Alleen nog te factureren tonen (${unbilledEntries.length})`}
            </button>
          )}
        </div>
        {!allEntries.length ? (
          <p className="muted">Nog geen uren in deze periode.</p>
        ) : (
          <div className="card">
            <table className="log-table">
              <tbody>
                {visibleEntries.map((e) => (
                  <tr key={e.id}>
                    <td className="nowrap">{dayNl(e.day)}</td>
                    <td>
                      {e.client}
                      {e.project ? <span className="muted"> · {e.project}</span> : null}
                      {e.description ? <div className="muted">{e.description}</div> : null}
                    </td>
                    <td className="nowrap">{formatMinutes(e.minutes)}</td>
                    <td className="nowrap">{e.rate_cents ? formatCents(hoursAmount(e.minutes, e.rate_cents)) : <span className="muted">niet factureren</span>}</td>
                    <td>
                      {e.invoice_id !== null ? (
                        <span className="badge ok">op factuur</span>
                      ) : (
                        <button
                          className="btn ghost small"
                          aria-label={`Uren ${e.client} ${dayNl(e.day)} verwijderen`}
                          onClick={() => act(() => backend.hoursDelete(e.id), "Registratie verwijderd")}
                        >
                          <Trash2 size={14} aria-hidden />
                        </button>
                      )}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </section>
    </div>
  );
}
