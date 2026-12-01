import { useCallback, useState } from "react";
import { CheckCircle2, Download, RotateCcw } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { formatCents, quarterLabel } from "../lib/format";
import { usePolled } from "../lib/hooks";

const dateNl = (day: string) => new Date(`${day.slice(0, 10)}T12:00:00`).toLocaleDateString("nl-NL", { day: "numeric", month: "long", year: "numeric" });
/** Hele euro's zoals op het aangifteformulier: "€ 1.234" */
const euros = (n: number) => `€ ${n.toLocaleString("nl-NL")}`;

/** De btw-aangifte van een kwartaal, rubriek voor rubriek zoals in Mijn Belastingdienst Zakelijk. */
export function VatReturnCard({ quarter, refresh, onChanged }: { quarter: string; refresh: number; onChanged: () => void }) {
  const { backend } = useApp();
  // `refresh` verandert na een boeking op de pagina: dan meteen opnieuw laden
  const r = usePolled(useCallback(() => backend.vatReturn(quarter), [backend, quarter, refresh]), 30000);
  const [feedback, setFeedback] = useState<{ ok: boolean; text: string } | null>(null);
  const [confirming, setConfirming] = useState(false);

  const act = async (fn: () => Promise<unknown>, text: string) => {
    setFeedback(null);
    try {
      await fn();
      setFeedback({ ok: true, text });
      setConfirming(false);
      onChanged();
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    }
  };
  const exportCsv = async () => {
    try {
      setFeedback({ ok: true, text: `Opgeslagen: ${await backend.bookkeepingExport(quarter)}` });
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    }
  };

  const v = r.data;
  if (!v) return <div className="card muted">Laden…</div>;
  const total = v.r5c;
  return (
    <div className="card">
      <div className="card-label">
        Btw-aangifte {quarterLabel(v.quarter)} · uiterlijk {dateNl(v.deadline)}
      </div>
      <table className="log-table compact" aria-label={`Btw-aangifte ${v.quarter}`}>
        <thead>
          <tr>
            <th>Rubriek</th>
            <th />
            <th>Omzet</th>
            <th>Btw</th>
          </tr>
        </thead>
        <tbody>
          {v.rubrieken.map((b) => (
            <tr key={b.code} className={b.tracked ? undefined : "muted"} title={b.tracked ? undefined : "Boekt ARNET (nog) niet; vul zelf in als dit voor jou geldt"}>
              <td className="nowrap">
                <strong>{b.code}</strong>
              </td>
              <td>{b.label}</td>
              <td className="nowrap" aria-label={`${b.code} omzet`}>
                {b.base !== null ? euros(b.base) : ""}
              </td>
              <td className="nowrap" aria-label={`${b.code} btw`}>
                {b.vat !== null ? euros(b.vat) : ""}
              </td>
            </tr>
          ))}
          <tr>
            <td>
              <strong>5a</strong>
            </td>
            <td>Verschuldigde btw</td>
            <td />
            <td className="nowrap">{euros(v.r5a)}</td>
          </tr>
          <tr>
            <td>
              <strong>5b</strong>
            </td>
            <td>Voorbelasting</td>
            <td />
            <td className="nowrap" aria-label="5b btw">
              {euros(v.r5b)}
            </td>
          </tr>
        </tbody>
      </table>
      <div className="kpi small" aria-label="Totaal aangifte">
        {total >= 0 ? `Te betalen: ${euros(total)}` : `Terug te krijgen: ${euros(-total)}`}
      </div>
      <p className="muted">
        Hele euro's, afgerond in jouw voordeel (zo mag het van de Belastingdienst). Exact: {formatCents(Math.abs(v.payable_cents))}. Grijze
        rubrieken boekt ARNET niet; vul ze zelf in als ze voor jou gelden.
      </p>
      {v.icp.length > 0 && (
        <div className="stack">
          <h3>Opgaaf ICP (apart indienen bij de Belastingdienst)</h3>
          <table className="log-table compact" aria-label="Opgaaf ICP">
            <thead>
              <tr>
                <th>Btw-nummer klant</th>
                <th>Klant</th>
                <th>Bedrag</th>
              </tr>
            </thead>
            <tbody>
              {v.icp.map((l) => (
                <tr key={l.vat_id}>
                  <td className="nowrap">{l.vat_id}</td>
                  <td>{l.name}</td>
                  <td className="nowrap">{euros(l.amount)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
      {v.warnings.map((w) => (
        <p key={w} className="signal" role="note">
          {w}
        </p>
      ))}

      {v.filed ? (
        <div className="stack">
          <p className="ok-text">
            <CheckCircle2 size={16} aria-hidden className="inline-icon" /> Ingediend (door jou) op {dateNl(v.filed.filed_at)}:{" "}
            {v.filed.payable >= 0 ? `te betalen ${euros(v.filed.payable)}` : `terug ${euros(-v.filed.payable)}`}. De btw staat in het grootboek op 1540
            Af te dragen btw; boek je betaling (of teruggave) bij Bank op die rekening.
          </p>
          {v.changes.length > 0 && (
            <div className="signal" role="alert">
              <span>
                <span className="block">
                  <strong>Na het indienen is er nog iets geboekt in dit kwartaal.</strong>{" "}
                  {v.changes.map((c) => `${c.code} ${c.what}: ${euros(c.filed)} → ${euros(c.now)}`).join(" · ")}
                </span>
                <span className="block">
                  {v.correction === 0
                    ? "Het totaal is gelijk gebleven."
                    : `Verschil: ${v.correction > 0 ? `${euros(v.correction)} meer te betalen` : `${euros(-v.correction)} minder te betalen`}. `}
                  {v.correction !== 0 &&
                    (v.suppletie_required
                      ? "Dit is meer dan €1.000: doe een suppletie (correctie) bij de Belastingdienst."
                      : "Je mag dit meenemen in je volgende aangifte, of een suppletie doen.")}
                </span>
              </span>
            </div>
          )}
          <div className="row">
            <button className="btn ghost small" onClick={() => act(() => backend.vatReturnUnfile(quarter), `Aangifte ${quarter} teruggezet; de overboeking in het grootboek is weg`)}>
              <RotateCcw size={14} aria-hidden /> Toch niet ingediend
            </button>
          </div>
        </div>
      ) : !v.ended ? (
        <p className="muted">Het kwartaal loopt nog tot {dateNl(v.until)}. Daarna kun je aangifte doen.</p>
      ) : confirming ? (
        <div className="stack">
          <p>
            Heb je deze bedragen ingevuld in <strong>Mijn Belastingdienst Zakelijk</strong> en de aangifte verstuurd? ARNET bewaart dan wat je
            hebt aangegeven en boekt de btw over naar 1540 Af te dragen btw.
          </p>
          <div className="row">
            <button className="btn primary" onClick={() => act(() => backend.vatReturnFiled(quarter), `Aangifte ${quarter} staat op ingediend`)}>
              <CheckCircle2 size={16} aria-hidden /> Ja, ingediend
            </button>
            <button className="btn ghost" onClick={() => setConfirming(false)}>
              Nog niet
            </button>
          </div>
        </div>
      ) : (
        <div className="stack">
          <p className="muted">
            ARNET dient <strong>nooit</strong> zelf aangifte in. Neem de bedragen over in Mijn Belastingdienst Zakelijk (of geef ze aan je
            boekhouder) en zet hem daarna hier op ingediend.
          </p>
          <div className="row">
            <button className="btn primary" onClick={() => setConfirming(true)}>
              <CheckCircle2 size={16} aria-hidden /> Ik heb de aangifte ingediend
            </button>
          </div>
        </div>
      )}
      <div className="row">
        <button className="btn ghost" onClick={exportCsv}>
          <Download size={16} aria-hidden /> Exporteer voor je boekhouder (CSV)
        </button>
      </div>
      {feedback && (
        <p className={feedback.ok ? "ok-text" : "error-text"} role="status">
          {feedback.text}
        </p>
      )}
    </div>
  );
}
