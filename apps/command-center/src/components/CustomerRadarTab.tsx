import { useCallback, useState } from "react";
import { Award, RefreshCw, Send, ShieldCheck, Users } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { formatCents } from "../lib/format";
import { usePolled } from "../lib/hooks";
import type { RfmSegment } from "../lib/types";

const SEGMENT_TONE: Record<RfmSegment, string> = {
  kampioen: "ok",
  loyaal: "ok",
  groeier: "planned",
  nieuw: "planned",
  risico: "demo",
  slapend: "danger",
};

export function CustomerRadarTab() {
  const { backend, navigate, onChange } = useApp();
  const data = usePolled(useCallback(() => backend.customerRfmOverview(), [backend]), 30000);
  const [segmentFilter, setSegmentFilter] = useState<string>("");
  const [busyKey, setBusyKey] = useState<string | null>(null);
  const [feedback, setFeedback] = useState<{ ok: boolean; text: string } | null>(null);

  const o = data.data;
  if (data.error) return <p className="error-text">{data.error}</p>;
  if (!o) return <p className="muted">Klant-RFM radar laden…</p>;

  const shown = segmentFilter ? o.customers.filter((c) => c.segment === segmentFilter) : o.customers;

  const handlePropose = async (name: string, segment: string, key: string) => {
    setBusyKey(key);
    setFeedback(null);
    try {
      const ap = await backend.customerRfmPropose(name, segment);
      setFeedback({
        ok: true,
        text: `Voorstel '${ap.title}' staat klaar bij Goedkeuringen (#${ap.id}). Er is nog niets verstuurd.`,
      });
      onChange();
    } catch (err) {
      setFeedback({ ok: false, text: errorText(err) });
    } finally {
      setBusyKey(null);
    }
  };

  return (
    <div className="stack" role="region" aria-label="Klant-RFM en Win-Back Radar">
      <div className="row between" style={{ flexWrap: "wrap", gap: 8 }}>
        <p className="lead" style={{ margin: 0 }}>
          <ShieldCheck size={16} aria-hidden className="inline-icon" /> Ziet direct wie je beste VIP-klanten zijn en welke
          klanten dreigen weg te vallen op basis van je echte verstuurde &amp; betaalde facturen. Acties gaan altijd via{" "}
          <strong>Goedkeuringen</strong>.
        </p>
        <button type="button" className="btn ghost small" onClick={data.reload} aria-label="RFM vernieuwen">
          <RefreshCw size={14} aria-hidden /> Vernieuwen
        </button>
      </div>

      {feedback && (
        <p className={feedback.ok ? "cm-ok" : "error-banner"} role={feedback.ok ? "status" : "alert"}>
          {feedback.text}{" "}
          {feedback.ok && (
            <button type="button" className="link" onClick={() => navigate("approvals")}>
              Bekijk Goedkeuringen →
            </button>
          )}
        </p>
      )}

      {/* Kerncijfers */}
      <div className="grid four">
        <div className="card">
          <div className="card-label">
            <Users size={14} aria-hidden className="inline-icon" /> Geanalyseerde klanten
          </div>
          <div className="kpi small">{o.total_customers}</div>
          <div className="card-note">
            {o.repeat_rate_pct !== null
              ? `${o.repeat_customers} terugkerend (${o.repeat_rate_pct}%)`
              : "Nog geen facturen verstuurd"}
          </div>
        </div>
        <div className="card">
          <div className="card-label">Totale klantwaarde</div>
          <div className="kpi small">{formatCents(o.total_revenue_cents)}</div>
          <div className="card-note">Echte factuuromzet (incl. btw)</div>
        </div>
        <div className="card">
          <div className="card-label">
            <Award size={14} aria-hidden className="inline-icon" /> Concentratierisico
          </div>
          <div className="kpi small">{o.top_customer_share_pct !== null ? `${o.top_customer_share_pct}%` : "–"}</div>
          <div className="card-note">
            {o.top_customer_share_pct !== null && o.top_customer_share_pct >= 40
              ? "Let op: hoge afhankelijkheid van 1 klant"
              : "Aandeel van je grootste klant"}
          </div>
        </div>
        <div className="card">
          <div className="card-label">Win-Back kansen</div>
          <div className="kpi small">{o.at_risk_count}</div>
          <div className="card-note">
            {o.at_risk_count > 0
              ? `Historische omzet: ${formatCents(o.at_risk_revenue_cents)}`
              : "Geen risicoklanten gedetecteerd"}
          </div>
        </div>
      </div>

      {/* Segment-filter */}
      <div className="row" style={{ flexWrap: "wrap", gap: 6 }} role="group" aria-label="Filter op klantsegment">
        <button
          type="button"
          className={!segmentFilter ? "btn primary small" : "btn ghost small"}
          onClick={() => setSegmentFilter("")}
        >
          Alle ({o.total_customers})
        </button>
        {o.segments.map((s) => (
          <button
            key={s.segment}
            type="button"
            className={segmentFilter === s.segment ? "btn primary small" : "btn ghost small"}
            onClick={() => setSegmentFilter(s.segment)}
          >
            {s.label} ({s.count})
          </button>
        ))}
      </div>

      {/* Klantentabel */}
      {shown.length > 0 ? (
        <div className="card">
          <table className="log-table">
            <thead>
              <tr>
                <th>Klant</th>
                <th>Segment</th>
                <th>RFM</th>
                <th>Omzet</th>
                <th>Facturen</th>
                <th>Laatste koop</th>
                <th>Advies &amp; actie</th>
              </tr>
            </thead>
            <tbody>
              {shown.map((c) => (
                <tr key={c.key}>
                  <td>
                    <strong>{c.name}</strong>
                    {c.email && <div className="card-note">{c.email}</div>}
                  </td>
                  <td>
                    <span className={`badge ${SEGMENT_TONE[c.segment]}`}>{c.segment_label}</span>
                  </td>
                  <td className="nowrap">
                    {c.r_score}/{c.f_score}/{c.m_score}
                  </td>
                  <td className="nowrap">
                    <strong>{formatCents(c.total_revenue_cents)}</strong>
                    <div className="card-note">gem. {formatCents(c.avg_order_cents)}</div>
                  </td>
                  <td>
                    {c.orders_count}
                    {c.open_invoices_count > 0 && <div className="card-note">{c.open_invoices_count} open</div>}
                  </td>
                  <td className="nowrap">
                    {c.last_order_date}
                    <div className="card-note">{c.days_since_last} dgn geleden</div>
                  </td>
                  <td>
                    <div className="card-note" style={{ marginBottom: 4 }}>
                      {c.recommended_action}
                    </div>
                    <button
                      type="button"
                      className="btn ghost small"
                      disabled={busyKey === c.key}
                      onClick={() => handlePropose(c.name, c.segment, c.key)}
                    >
                      <Send size={13} aria-hidden />{" "}
                      {c.segment === "risico" || c.segment === "slapend"
                        ? "Win-Back voorstel"
                        : c.segment === "kampioen"
                          ? "VIP-actie voorstellen"
                          : "Opvolging voorstellen"}
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      ) : (
        <div className="card empty">
          <p>
            {o.total_customers === 0
              ? "Nog geen verstuurde of betaalde facturen om klant-RFM mee te berekenen. Maak en verstuur eerst facturen bij Facturen."
              : "Geen klanten in dit segment."}
          </p>
        </div>
      )}
    </div>
  );
}
