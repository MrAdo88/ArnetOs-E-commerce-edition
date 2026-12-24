import { useCallback, useEffect, useState } from "react";
import {
  AlertTriangle,
  ArrowDownRight,
  ArrowUpRight,
  Calculator,
  Landmark,
  Pause,
  PiggyBank,
  Play,
  Plus,
  RefreshCw,
  ShieldCheck,
  Sparkles,
  Trash2,
} from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { formatCents, parseEuroInput } from "../lib/format";
import { usePolled } from "../lib/hooks";
import type { BankSuggestion, RecurringFrequency, RecurringKind, WhatIfResult } from "../lib/types";

const CATEGORIES = [
  "Software & abonnementen",
  "Inkoop",
  "Advertenties",
  "Verzendkosten",
  "Bank- en betaalkosten",
  "Overige kosten",
  "Retainer / abonnement",
];

const FREQ_LABEL: Record<RecurringFrequency, string> = {
  maandelijks: "Maandelijks",
  kwartaal: "Per kwartaal",
  jaarlijks: "Jaarlijks",
};

const SOURCE_LABEL: Record<string, string> = {
  factuur: "Factuur",
  inkoop: "Inkoop",
  btw: "BTW",
  vast: "Vast",
};

export function CashflowRadar() {
  const { backend, navigate, onChange } = useApp();
  const [horizon, setHorizon] = useState<number>(60);
  const overview = usePolled(useCallback(() => backend.cashflowOverview(horizon), [backend, horizon]), 30000);
  const o = overview.data;

  // Formulier voor nieuwe terugkerende post
  const [title, setTitle] = useState("");
  const [kind, setKind] = useState<RecurringKind>("uitgave");
  const [category, setCategory] = useState("Software & abonnementen");
  const [amountInput, setAmountInput] = useState("");
  const [frequency, setFrequency] = useState<RecurringFrequency>("maandelijks");
  const [dayOfMonth, setDayOfMonth] = useState("1");
  const [notes, setNotes] = useState("");
  const [busy, setBusy] = useState(false);
  const [feedback, setFeedback] = useState<{ ok: boolean; text: string } | null>(null);

  // Wat-als Scenario Simulator
  const [extraCostInput, setExtraCostInput] = useState("0");
  const [extraIncomeInput, setExtraIncomeInput] = useState("0");
  const [oneTimeInput, setOneTimeInput] = useState("0");
  const [receivablesDelta, setReceivablesDelta] = useState<number>(0);
  const [simResult, setSimResult] = useState<WhatIfResult | null>(null);
  const [simError, setSimError] = useState<string | null>(null);
  const [simBusy, setSimBusy] = useState(false);

  // Simulator automatisch herberekenen bij horizonwissel als er al een resultaat stond
  useEffect(() => {
    setSimResult(null);
  }, [horizon]);

  const handleAddRecurring = async (e: React.FormEvent) => {
    e.preventDefault();
    const parsed = parseEuroInput(amountInput);
    if (!parsed || parsed <= 0) {
      setFeedback({ ok: false, text: "Vul een geldig bedrag boven €0,00 in (bijv. 49,00)." });
      return;
    }
    const day = Math.max(1, Math.min(31, Number.parseInt(dayOfMonth, 10) || 1));
    setBusy(true);
    setFeedback(null);
    try {
      await backend.cashflowCreateRecurring({
        title: title.trim(),
        kind,
        category,
        amount_cents: parsed,
        frequency,
        day_of_month: day,
        notes: notes.trim(),
      });
      setTitle("");
      setAmountInput("");
      setNotes("");
      setFeedback({ ok: true, text: "Terugkerende post toegevoegd aan je cashflow-prognose." });
      overview.reload();
      onChange();
    } catch (err) {
      setFeedback({ ok: false, text: errorText(err) });
    } finally {
      setBusy(false);
    }
  };

  const handleAdoptSuggestion = async (s: BankSuggestion) => {
    setBusy(true);
    setFeedback(null);
    try {
      await backend.cashflowCreateRecurring({
        title: s.counterparty,
        kind: s.kind,
        category: s.kind === "inkomst" ? "Retainer / abonnement" : "Software & abonnementen",
        amount_cents: s.avg_amount_cents,
        frequency: "maandelijks",
        day_of_month: s.typical_day,
        notes: `Herkend uit bankafschriften (${s.months_seen} maanden)`,
      });
      setFeedback({ ok: true, text: `${s.counterparty} toegevoegd als vaste ${s.kind}.` });
      overview.reload();
      onChange();
    } catch (err) {
      setFeedback({ ok: false, text: errorText(err) });
    } finally {
      setBusy(false);
    }
  };

  const handleToggle = async (id: number, active: boolean) => {
    setBusy(true);
    setFeedback(null);
    try {
      await backend.cashflowToggleRecurring(id, active);
      overview.reload();
      onChange();
    } catch (err) {
      setFeedback({ ok: false, text: errorText(err) });
    } finally {
      setBusy(false);
    }
  };

  const handleDelete = async (id: number) => {
    setBusy(true);
    setFeedback(null);
    try {
      await backend.cashflowDeleteRecurring(id);
      setFeedback({ ok: true, text: "Terugkerende post verwijderd." });
      overview.reload();
      onChange();
    } catch (err) {
      setFeedback({ ok: false, text: errorText(err) });
    } finally {
      setBusy(false);
    }
  };

  const handleSimulate = async (e: React.FormEvent) => {
    e.preventDefault();
    const extraCost = extraCostInput.trim() ? parseEuroInput(extraCostInput) : 0;
    const extraInc = extraIncomeInput.trim() ? parseEuroInput(extraIncomeInput) : 0;
    const oneTime = oneTimeInput.trim() ? parseEuroInput(oneTimeInput) : 0;
    if (extraCost === undefined || extraInc === undefined || oneTime === undefined) {
      setSimError("Vul geldige bedragen in (bijv. 250 of 49,50).");
      return;
    }
    setSimBusy(true);
    setSimError(null);
    try {
      const res = await backend.cashflowSimulate({
        horizon_days: horizon,
        extra_monthly_cost_cents: extraCost ?? 0,
        extra_monthly_income_cents: extraInc ?? 0,
        one_time_cost_cents: oneTime ?? 0,
        receivables_pct_delta: receivablesDelta,
      });
      setSimResult(res);
    } catch (err) {
      setSimError(errorText(err));
    } finally {
      setSimBusy(false);
    }
  };

  if (overview.error) {
    return (
      <div className="card">
        <p className="error-text">{overview.error}</p>
      </div>
    );
  }
  if (!o) return <p className="muted">Cashflow-radar laden…</p>;

  const maxWeekFlow = Math.max(1, ...o.periods.map((p) => Math.max(p.in_cents, p.out_cents)));

  return (
    <div className="stack" role="region" aria-label="Cashflow en Liquiditeitsradar">
      <div className="row" style={{ justifyContent: "space-between", alignItems: "center", flexWrap: "wrap", gap: 8 }}>
        <p className="lead" style={{ margin: 0 }}>
          <ShieldCheck size={16} aria-hidden className="inline-icon" /> De Cashflow-radar combineert je lokale{" "}
          <strong>Bank</strong>, <strong>Facturen</strong>, <strong>Inkoop</strong>, <strong>BTW-aangifte</strong> en{" "}
          <strong>vaste lasten</strong>. Er wordt nooit betaald of geld verzonden.
        </p>
        <div className="row" role="group" aria-label="Prognoseperiode" style={{ gap: 6 }}>
          {[30, 60, 90].map((d) => (
            <button
              key={d}
              type="button"
              className={horizon === d ? "btn primary small" : "btn ghost small"}
              aria-pressed={horizon === d}
              onClick={() => setHorizon(d)}
            >
              {d} dagen
            </button>
          ))}
          <button type="button" className="btn ghost small" onClick={overview.reload} aria-label="Vernieuwen">
            <RefreshCw size={14} aria-hidden />
          </button>
        </div>
      </div>

      {feedback && (
        <p className={feedback.ok ? "cm-ok" : "error-banner"} role={feedback.ok ? "status" : "alert"}>
          {feedback.text}
        </p>
      )}

      {/* Belangrijkste liquiditeitscijfers */}
      <div className="grid four">
        <div className="card">
          <div className="card-label">
            <Landmark size={14} aria-hidden className="inline-icon" /> Vrij besteedbaar
          </div>
          <div className="kpi small">
            {o.free_cash_cents !== null ? formatCents(o.free_cash_cents) : "Onbekend"}
          </div>
          <div className="card-note">
            {o.bank_balance_cents !== null ? (
              <>
                Banksaldo {formatCents(o.bank_balance_cents)} ({o.bank_balance_day ?? "–"}) min open inkoop &amp; BTW
              </>
            ) : (
              <>
                Geen bankafschrift ingelezen.{" "}
                <button type="button" className="link" onClick={() => navigate("bank")}>
                  Naar Bank →
                </button>
              </>
            )}
          </div>
        </div>

        <div className="card">
          <div className="card-label">
            <PiggyBank size={14} aria-hidden className="inline-icon" /> BTW-spaarpot ({o.vat_reserve.quarter})
          </div>
          <div className="kpi small">{formatCents(o.vat_reserve.payable_cents)}</div>
          <div className="card-note">
            {o.vat_reserve.filed ? "Ingediend" : `Uiterlijk ${o.vat_reserve.deadline}`} ·{" "}
            <button type="button" className="link" onClick={() => navigate("bookkeeping")}>
              Boekhouding →
            </button>
          </div>
        </div>

        <div className="card">
          <div className="card-label">Vaste lasten (netto/mnd)</div>
          <div className="kpi small">{formatCents(o.monthly_net_fixed_cents)}</div>
          <div className="card-note">
            +{formatCents(o.monthly_fixed_in_cents)} in · −{formatCents(o.monthly_fixed_out_cents)} uit
            {o.runway_months !== null ? ` · Runway ±${o.runway_months.toLocaleString("nl-NL")} mnd` : ""}
          </div>
        </div>

        <div className="card">
          <div className="card-label">Prognose ({o.horizon_days} dagen)</div>
          <div className="kpi small">
            {o.projected_end_balance_cents !== null
              ? formatCents(o.projected_end_balance_cents)
              : formatCents(o.projected_net_cents)}
          </div>
          <div className="card-note">
            {o.lowest_balance_cents !== null
              ? `Laagste punt: ${formatCents(o.lowest_balance_cents)} (${o.lowest_balance_date ?? "–"})`
              : `Netto +${formatCents(o.projected_in_cents)} / −${formatCents(o.projected_out_cents)}`}
          </div>
        </div>
      </div>

      {/* Openstaande posten & CRM-pijplijn */}
      <div className="grid three">
        <div className="card">
          <div className="card-label">Te ontvangen (Facturen)</div>
          <div className="kpi small">{formatCents(o.open_receivables_cents)}</div>
          <div className="card-note">
            {o.open_receivables_count} open
            {o.overdue_receivables_count > 0 && (
              <span className="error-text"> · {o.overdue_receivables_count} vervallen ({formatCents(o.overdue_receivables_cents)})</span>
            )}
          </div>
        </div>
        <div className="card">
          <div className="card-label">Te betalen (Inkoop)</div>
          <div className="kpi small">{formatCents(o.open_payables_cents)}</div>
          <div className="card-note">
            {o.open_payables_count} open
            {o.overdue_payables_count > 0 && (
              <span className="error-text"> · {o.overdue_payables_count} vervallen ({formatCents(o.overdue_payables_cents)})</span>
            )}
          </div>
        </div>
        <div className="card">
          <div className="card-label">Offerte-pijplijn (mogelijk extra)</div>
          <div className="kpi small">{formatCents(o.crm_pipeline.weighted_cents)}</div>
          <div className="card-note">
            {o.crm_pipeline.open_deals} open offerte(s) · totaal {formatCents(o.crm_pipeline.total_cents)} (niet meegeteld als zeker geld)
          </div>
        </div>
      </div>

      {/* Signalen / waarschuwingen */}
      {o.alerts.length > 0 && (
        <section>
          <h2 className="section-title">Aandachtspunten</h2>
          <div className="stack">
            {o.alerts.map((a, idx) => (
              <div key={idx} className="card row" style={{ alignItems: "flex-start", gap: 10 }}>
                <AlertTriangle
                  size={18}
                  aria-hidden
                  className={a.severity === "gevaar" ? "error-text" : "muted"}
                  style={{ flexShrink: 0, marginTop: 2 }}
                />
                <div>
                  <div>
                    <span className={`badge ${a.severity === "gevaar" ? "danger" : a.severity === "waarschuwing" ? "demo" : "off"}`}>
                      {a.severity === "gevaar" ? "Risico" : a.severity === "waarschuwing" ? "Let op" : "Tip"}
                    </span>{" "}
                    <strong>{a.title}</strong>
                  </div>
                  <div className="card-note">{a.detail}</div>
                </div>
              </div>
            ))}
          </div>
        </section>
      )}

      {/* Week-voor-week tijdlijn */}
      <section>
        <h2 className="section-title">Cashflow per week (komende {o.horizon_days} dagen)</h2>
        <table className="log-table">
          <thead>
            <tr>
              <th>Periode</th>
              <th>Instroom</th>
              <th>Uitstroom</th>
              <th>Netto</th>
              <th>Verwacht saldo</th>
              <th>Posten</th>
            </tr>
          </thead>
          <tbody>
            {o.periods.map((p) => (
              <tr key={p.from_date}>
                <td className="nowrap">
                  <strong>{p.label}</strong>
                  <div className="card-note">
                    {p.from_date.slice(5)} t/m {p.to_date.slice(5)}
                  </div>
                </td>
                <td>
                  <div className="row" style={{ gap: 6, alignItems: "center" }}>
                    <ArrowUpRight size={14} className="ok-text" aria-hidden />
                    <span>{p.in_cents ? formatCents(p.in_cents) : "–"}</span>
                  </div>
                  {p.in_cents > 0 && (
                    <div
                      style={{
                        height: 4,
                        borderRadius: 2,
                        background: "#16a34a",
                        width: `${Math.max(8, Math.round((p.in_cents / maxWeekFlow) * 100))}%`,
                        marginTop: 4,
                      }}
                    />
                  )}
                </td>
                <td>
                  <div className="row" style={{ gap: 6, alignItems: "center" }}>
                    <ArrowDownRight size={14} className="error-text" aria-hidden />
                    <span>{p.out_cents ? formatCents(p.out_cents) : "–"}</span>
                  </div>
                  {p.out_cents > 0 && (
                    <div
                      style={{
                        height: 4,
                        borderRadius: 2,
                        background: "#dc2626",
                        width: `${Math.max(8, Math.round((p.out_cents / maxWeekFlow) * 100))}%`,
                        marginTop: 4,
                      }}
                    />
                  )}
                </td>
                <td className={p.net_cents >= 0 ? "ok-text nowrap" : "error-text nowrap"}>
                  {p.net_cents >= 0 ? "+" : ""}
                  {formatCents(p.net_cents)}
                </td>
                <td className="nowrap">
                  {p.closing_balance_cents !== null ? (
                    <span className={p.closing_balance_cents < 0 ? "badge danger" : "badge ok"}>
                      {formatCents(p.closing_balance_cents)}
                    </span>
                  ) : (
                    <span className="muted">–</span>
                  )}
                </td>
                <td>
                  {p.events.length ? (
                    <ul style={{ margin: 0, paddingLeft: 16 }}>
                      {p.events.slice(0, 4).map((ev, i) => (
                        <li key={i} className="card-note">
                          <span className="badge off">{SOURCE_LABEL[ev.source] ?? ev.source}</span>{" "}
                          {ev.label}: {ev.kind === "inkomst" ? "+" : "−"}
                          {formatCents(ev.amount_cents)}
                          {ev.overdue ? " (vervallen)" : ""}
                        </li>
                      ))}
                      {p.events.length > 4 && <li className="muted">+{p.events.length - 4} meer…</li>}
                    </ul>
                  ) : (
                    <span className="muted">Geen geplande posten</span>
                  )}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </section>

      {/* Wat-als Scenario Simulator */}
      <section className="card">
        <h2 className="section-title" style={{ marginTop: 0 }}>
          <Calculator size={16} aria-hidden className="inline-icon" /> Wat-als Scenario Simulator
        </h2>
        <p className="card-note">
          Test veilig wat er gebeurt met je cashflow en runway bij extra kosten, nieuwe klanten of een eenmalige investering.
          Dit wijzigt niets in je administratie.
        </p>
        <form onSubmit={handleSimulate} className="stack">
          <div className="grid four">
            <label className="stack" style={{ gap: 4 }}>
              <span className="card-label">Extra kosten / mnd (€)</span>
              <input
                aria-label="Extra maandelijkse kosten"
                value={extraCostInput}
                onChange={(e) => setExtraCostInput(e.target.value)}
                placeholder="bijv. 500"
              />
            </label>
            <label className="stack" style={{ gap: 4 }}>
              <span className="card-label">Extra inkomsten / mnd (€)</span>
              <input
                aria-label="Extra maandelijkse inkomsten"
                value={extraIncomeInput}
                onChange={(e) => setExtraIncomeInput(e.target.value)}
                placeholder="bijv. 1200"
              />
            </label>
            <label className="stack" style={{ gap: 4 }}>
              <span className="card-label">Eenmalige investering (€)</span>
              <input
                aria-label="Eenmalige investering"
                value={oneTimeInput}
                onChange={(e) => setOneTimeInput(e.target.value)}
                placeholder="bijv. 1500"
              />
            </label>
            <label className="stack" style={{ gap: 4 }}>
              <span className="card-label">Factuurinstroom ({receivablesDelta >= 0 ? "+" : ""}{receivablesDelta}%)</span>
              <input
                type="range"
                aria-label="Wijziging factuurinstroom in procenten"
                min={-50}
                max={100}
                step={5}
                value={receivablesDelta}
                onChange={(e) => setReceivablesDelta(Number(e.target.value))}
              />
            </label>
          </div>
          <div className="row" style={{ gap: 8 }}>
            <button type="submit" className="btn primary" disabled={simBusy}>
              {simBusy ? "Rekenen…" : "Scenario doorrekenen"}
            </button>
            <button
              type="button"
              className="btn ghost"
              onClick={() => {
                setExtraCostInput("0");
                setExtraIncomeInput("0");
                setOneTimeInput("0");
                setReceivablesDelta(0);
                setSimResult(null);
                setSimError(null);
              }}
            >
              Reset
            </button>
          </div>
          {simError && <p className="error-text">{simError}</p>}
          {simResult && (
            <div className="card" role="status" style={{ background: "var(--surface-2, rgba(255,255,255,0.03))" }}>
              <p style={{ marginTop: 0 }}>
                <span className={`badge ${simResult.goes_negative ? "danger" : "ok"}`}>
                  {simResult.goes_negative ? "Tekort-risico" : "Haalbaar"}
                </span>{" "}
                <strong>{simResult.summary}</strong>
              </p>
              <div className="row" style={{ gap: 16, flexWrap: "wrap" }}>
                <span className="card-note">
                  Netto verschil: <strong>{formatCents(simResult.delta_net_cents)}</strong>
                </span>
                {simResult.simulated_lowest_cents !== null && (
                  <span className="card-note">
                    Nieuw laagste saldo: <strong>{formatCents(simResult.simulated_lowest_cents)}</strong>
                  </span>
                )}
                {simResult.simulated_runway_months !== null && (
                  <span className="card-note">
                    Nieuwe runway: <strong>{simResult.simulated_runway_months.toLocaleString("nl-NL")} maanden</strong>
                  </span>
                )}
              </div>
            </div>
          )}
        </form>
      </section>

      {/* Herkende vaste lasten uit bankafschriften */}
      {o.bank_suggestions.length > 0 && (
        <section className="card">
          <h2 className="section-title" style={{ marginTop: 0 }}>
            <Sparkles size={16} aria-hidden className="inline-icon" /> Herkend uit je bankafschriften
          </h2>
          <p className="card-note">
            Deze tegenpartijen kwamen in minstens 2 maanden met een vergelijkbaar bedrag terug. Voeg ze met één klik toe als vaste post.
          </p>
          <table className="log-table">
            <thead>
              <tr>
                <th>Tegenpartij</th>
                <th>Soort</th>
                <th>Gem. bedrag</th>
                <th>Gezien</th>
                <th>Dag</th>
                <th />
              </tr>
            </thead>
            <tbody>
              {o.bank_suggestions.map((s) => (
                <tr key={`${s.counterparty}-${s.kind}`}>
                  <td>{s.counterparty}</td>
                  <td>{s.kind === "inkomst" ? "Inkomst" : "Uitgave"}</td>
                  <td>{formatCents(s.avg_amount_cents)}</td>
                  <td>
                    {s.occurrences}× ({s.months_seen} mnd)
                  </td>
                  <td>dag {s.typical_day}</td>
                  <td>
                    <button
                      type="button"
                      className="btn ghost small"
                      disabled={busy}
                      onClick={() => handleAdoptSuggestion(s)}
                    >
                      <Plus size={14} aria-hidden /> Toevoegen
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </section>
      )}

      {/* Terugkerende vaste lasten & inkomsten beheren */}
      <section className="card">
        <h2 className="section-title" style={{ marginTop: 0 }}>
          Vaste lasten &amp; terugkerende inkomsten
        </h2>
        <form onSubmit={handleAddRecurring} className="stack" style={{ marginBottom: 16 }}>
          <div className="grid four">
            <label className="stack" style={{ gap: 4 }}>
              <span className="card-label">Omschrijving</span>
              <input
                aria-label="Omschrijving vaste post"
                placeholder="bijv. Shopify, Kantoorhuur, Retainer"
                value={title}
                onChange={(e) => setTitle(e.target.value)}
                required
              />
            </label>
            <label className="stack" style={{ gap: 4 }}>
              <span className="card-label">Soort</span>
              <select aria-label="Soort vaste post" value={kind} onChange={(e) => setKind(e.target.value as RecurringKind)}>
                <option value="uitgave">Uitgave (vaste last)</option>
                <option value="inkomst">Inkomst (retainer / abonnement)</option>
              </select>
            </label>
            <label className="stack" style={{ gap: 4 }}>
              <span className="card-label">Bedrag (€)</span>
              <input
                aria-label="Bedrag vaste post"
                placeholder="bijv. 49,00"
                value={amountInput}
                onChange={(e) => setAmountInput(e.target.value)}
                required
              />
            </label>
            <label className="stack" style={{ gap: 4 }}>
              <span className="card-label">Frequentie</span>
              <select
                aria-label="Frequentie vaste post"
                value={frequency}
                onChange={(e) => setFrequency(e.target.value as RecurringFrequency)}
              >
                <option value="maandelijks">Maandelijks</option>
                <option value="kwartaal">Per kwartaal</option>
                <option value="jaarlijks">Jaarlijks</option>
              </select>
            </label>
          </div>
          <div className="grid three">
            <label className="stack" style={{ gap: 4 }}>
              <span className="card-label">Categorie</span>
              <select aria-label="Categorie vaste post" value={category} onChange={(e) => setCategory(e.target.value)}>
                {CATEGORIES.map((c) => (
                  <option key={c} value={c}>
                    {c}
                  </option>
                ))}
              </select>
            </label>
            <label className="stack" style={{ gap: 4 }}>
              <span className="card-label">Dag van de maand (1–31)</span>
              <input
                type="number"
                min={1}
                max={31}
                aria-label="Dag van de maand"
                value={dayOfMonth}
                onChange={(e) => setDayOfMonth(e.target.value)}
              />
            </label>
            <label className="stack" style={{ gap: 4 }}>
              <span className="card-label">Notitie (optioneel)</span>
              <input
                aria-label="Notitie vaste post"
                placeholder="bijv. contract tot dec"
                value={notes}
                onChange={(e) => setNotes(e.target.value)}
              />
            </label>
          </div>
          <div>
            <button type="submit" className="btn primary" disabled={busy}>
              <Plus size={14} aria-hidden /> Vaste post toevoegen
            </button>
          </div>
        </form>

        {o.recurring.length > 0 ? (
          <table className="log-table">
            <thead>
              <tr>
                <th>Omschrijving</th>
                <th>Soort</th>
                <th>Bedrag</th>
                <th>Per maand</th>
                <th>Schema</th>
                <th>Status</th>
                <th />
              </tr>
            </thead>
            <tbody>
              {o.recurring.map((item) => (
                <tr key={item.id}>
                  <td>
                    <strong>{item.title}</strong>
                    {item.notes && <div className="card-note">{item.notes}</div>}
                  </td>
                  <td>
                    <span className={`badge ${item.kind === "inkomst" ? "ok" : "off"}`}>
                      {item.kind === "inkomst" ? "Inkomst" : "Uitgave"}
                    </span>
                  </td>
                  <td>{formatCents(item.amount_cents)}</td>
                  <td>{formatCents(item.monthly_cents)}/mnd</td>
                  <td>
                    {FREQ_LABEL[item.frequency]} · dag {item.day_of_month}
                  </td>
                  <td>
                    <span className={`badge ${item.active ? "ok" : "off"}`}>{item.active ? "Actief" : "Gepauzeerd"}</span>
                  </td>
                  <td className="row nowrap" style={{ gap: 4 }}>
                    <button
                      type="button"
                      className="btn ghost small"
                      disabled={busy}
                      aria-label={item.active ? `Pauzeer ${item.title}` : `Hervat ${item.title}`}
                      onClick={() => handleToggle(item.id, !item.active)}
                    >
                      {item.active ? <Pause size={14} aria-hidden /> : <Play size={14} aria-hidden />}
                    </button>
                    <button
                      type="button"
                      className="btn ghost small"
                      disabled={busy}
                      aria-label={`Verwijder ${item.title}`}
                      onClick={() => handleDelete(item.id)}
                    >
                      <Trash2 size={14} aria-hidden />
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        ) : (
          <p className="muted">Nog geen vaste lasten of terugkerende inkomsten ingevoerd.</p>
        )}
      </section>
    </div>
  );
}
