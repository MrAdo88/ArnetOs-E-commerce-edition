import { useCallback, useState } from "react";
import { BellRing, CheckCircle2, RefreshCw, Send, ShieldCheck } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { formatCents, formatDateTime } from "../lib/format";
import { usePolled } from "../lib/hooks";

type Feedback = { ok: boolean; text: string } | null;

const STAGE_TITLES: Record<number, string> = {
  1: "Trede 1 · Vriendelijk (7+ dgn)",
  2: "Trede 2 · Zakelijk (14+ dgn)",
  3: "Trede 3 · Laatste aanmaning (21+ dgn)",
};

export function ReminderChainTab() {
  const { backend, navigate, onChange } = useApp();
  const overview = usePolled(useCallback(() => backend.reminderChainOverview(), [backend]), 15000);
  const [busyKey, setBusyKey] = useState<string | null>(null);
  const [feedback, setFeedback] = useState<Feedback>(null);

  const propose = async (invoiceId: number, stage: number, label: string) => {
    const key = `${invoiceId}:${stage}`;
    setBusyKey(key);
    setFeedback(null);
    try {
      const ap = await backend.reminderChainPropose(invoiceId, stage);
      setFeedback({
        ok: true,
        text: `Concept voor ${label} (trede ${stage}) staat klaar bij Goedkeuringen (#${ap.id}). Er is nog niets verstuurd.`,
      });
      onChange();
      await overview.reload();
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    } finally {
      setBusyKey(null);
    }
  };

  const o = overview.data;

  return (
    <div className="stack">
      <p className="lead">
        <ShieldCheck size={16} aria-hidden className="inline-icon" /> De <strong>Betalingsherinneringen-keten</strong> volgt
        vervallen facturen in 3 nette stappen: <strong>7 dagen</strong> (vriendelijk), <strong>14 dagen</strong> (zakelijk) en{" "}
        <strong>21 dagen</strong> (laatste aanmaning). Zodra een factuur op <em>Betaald</em> staat, stopt de keten direct. Elke
        herinnering gaat altijd eerst als concept naar <strong>Goedkeuringen</strong>.
      </p>

      <div className="grid four">
        <div className="card">
          <div className="card-label">Vervallen facturen</div>
          <div className="kpi small">{o ? o.overdue_count : "—"}</div>
          <div className="card-note">Na vervaldatum, nog onbetaald</div>
        </div>
        <div className="card">
          <div className="card-label">Openstaand te laat bedrag</div>
          <div className="kpi small">{o ? formatCents(o.overdue_total_cents) : "—"}</div>
          <div className="card-note">Direct te innen cashflow</div>
        </div>
        <div className="card">
          <div className="card-label">Klaar voor opvolging</div>
          <div className="kpi small">{o ? o.actionable_count : "—"}</div>
          <div className="card-note">Volgende trede bereikt</div>
        </div>
        <div className="card">
          <div className="card-label">Voorgestelde treden</div>
          <div className="kpi small">{o ? o.history.length : "—"}</div>
          <div className="card-note">Nooit dubbel voorgesteld</div>
        </div>
      </div>

      <div className="row between">
        <h2 className="section-title">Openstaande facturen in de keten</h2>
        <div className="row">
          <button type="button" className="btn ghost small" onClick={() => navigate("approvals")}>
            Naar Goedkeuringen
          </button>
          <button type="button" className="btn ghost small" onClick={() => void overview.reload()}>
            <RefreshCw size={14} aria-hidden /> Vernieuwen
          </button>
        </div>
      </div>

      {feedback && (
        <p className={feedback.ok ? "ok-text" : "error-text"} role="status">
          {feedback.text}
        </p>
      )}

      {!o || o.candidates.length === 0 ? (
        <div className="card empty">
          <p>
            <CheckCircle2 size={16} aria-hidden className="inline-icon" /> Geen vervallen onbetaalde facturen — de
            herinneringen-keten is helemaal schoon.
          </p>
        </div>
      ) : (
        <table className="log-table">
          <thead>
            <tr>
              <th>Factuur</th>
              <th>Klant</th>
              <th>Bedrag</th>
              <th>Te laat</th>
              <th>Huidige trede</th>
              <th>Volgende stap</th>
              <th />
            </tr>
          </thead>
          <tbody>
            {o.candidates.map((c) => {
              const stage = c.next_stage;
              const busy = stage !== null && busyKey === `${c.invoice_id}:${stage}`;
              return (
                <tr key={c.invoice_id}>
                  <td className="nowrap">
                    <strong>{c.invoice_number}</strong>
                    <span className="muted block">verviel {c.due_date}</span>
                  </td>
                  <td>
                    {c.customer_name}
                    <span className="muted block">{c.customer_email}</span>
                  </td>
                  <td className="nowrap">{formatCents(c.total_cents)}</td>
                  <td className="nowrap">
                    <span className={`badge ${c.days_overdue >= 21 ? "danger" : c.days_overdue >= 14 ? "warn" : "planned"}`}>
                      {c.days_overdue} dagen
                    </span>
                  </td>
                  <td className="nowrap muted">{c.last_stage === 0 ? "Nog geen" : `Trede ${c.last_stage} voorgesteld`}</td>
                  <td>{c.next_stage_label}</td>
                  <td>
                    {stage !== null ? (
                      <button
                        type="button"
                        className="btn primary small"
                        disabled={busy}
                        onClick={() => propose(c.invoice_id, stage, c.invoice_number)}
                      >
                        <Send size={14} aria-hidden /> Trede {stage} klaarzetten
                      </button>
                    ) : (
                      <span className="muted">Wacht</span>
                    )}
                  </td>
                </tr>
              );
            })}
          </tbody>
        </table>
      )}

      {o && o.history.length > 0 && (
        <section className="stack">
          <h3 className="section-title">
            <BellRing size={15} aria-hidden className="inline-icon" /> Geschiedenis voorgestelde herinneringen
          </h3>
          <table className="log-table compact">
            <thead>
              <tr>
                <th>Datum</th>
                <th>Factuur</th>
                <th>Klant</th>
                <th>Trede</th>
                <th>Status</th>
              </tr>
            </thead>
            <tbody>
              {o.history.map((h) => (
                <tr key={h.id}>
                  <td className="nowrap muted">{formatDateTime(h.created_at)}</td>
                  <td className="nowrap">{h.invoice_number}</td>
                  <td>{h.customer_name}</td>
                  <td>{STAGE_TITLES[h.stage] ?? `Trede ${h.stage}`}</td>
                  <td>
                    <span className="badge planned">
                      {h.status} {h.approval_id ? `(#${h.approval_id})` : ""}
                    </span>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </section>
      )}
    </div>
  );
}
