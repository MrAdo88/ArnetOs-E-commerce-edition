import { useCallback, useState } from "react";
import { ArrowRight, Bell, Copy, Gauge, RefreshCw, ShieldCheck } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { usePolled } from "../lib/hooks";
import type { Page } from "../lib/navigatie";

type Feedback = { ok: boolean; text: string } | null;

const TONE_BADGE: Record<string, { label: string; cls: string }> = {
  goed: { label: "Gezond", cls: "ok" },
  let_op: { label: "Let op", cls: "warn" },
  actie: { label: "Actie nodig", cls: "danger" },
  onbekend: { label: "Niet gemeten", cls: "off" },
};

export function CeoScorecardTab() {
  const { backend, navigate, onChange } = useApp();
  const scorecard = usePolled(useCallback(() => backend.ceoScorecardGet(), [backend]), 30000);
  const [busy, setBusy] = useState(false);
  const [feedback, setFeedback] = useState<Feedback>(null);

  const sendNotification = async () => {
    setBusy(true);
    setFeedback(null);
    try {
      await backend.ceoScorecardNotify();
      setFeedback({
        ok: true,
        text: "CEO-Scorecard klaargezet bij Meldingen (en verstuurd zodra je WhatsApp/meldingen actief staan).",
      });
      onChange();
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };

  const copyWhatsapp = async () => {
    if (!scorecard.data) return;
    try {
      await navigator.clipboard.writeText(scorecard.data.whatsapp_text);
      setFeedback({ ok: true, text: "WhatsApp-samenvatting gekopieerd naar klembord" });
    } catch {
      setFeedback({ ok: false, text: "Kopiëren lukte niet — kopieer de tekst handmatig uit het vak hieronder" });
    }
  };

  const sc = scorecard.data;

  return (
    <div className="stack">
      <p className="lead">
        <ShieldCheck size={16} aria-hidden className="inline-icon" /> Je <strong>Wekelijkse CEO-Scorecard</strong> berekent een
        eerlijke bedrijfsgezondheidsscore (0–100) uit <strong>5 echte lokale pijlers</strong>. Ontbreken er gegevens (bijvoorbeeld
        nog geen bankafschrift of webshop), dan blijft die pijler eerlijk op <em>Niet gemeten</em> staan.
      </p>

      <div className="card">
        <div className="row between wrap">
          <div className="stack" style={{ gap: 4 }}>
            <div className="card-label">
              <Gauge size={14} aria-hidden className="inline-icon" /> Bedrijfsgezondheidsscore ({sc?.generated_date ?? "…"})
            </div>
            <div className="kpi">
              {sc ? (sc.overall_score !== null ? `${sc.overall_score} / 100` : "Onbekend") : "Laden…"}
            </div>
            <p className="muted">
              {sc ? `${sc.overall_label} · ${sc.measured_pillars} van ${sc.total_pillars} pijlers gemeten` : ""}
            </p>
          </div>
          <div className="row wrap">
            <button type="button" className="btn primary small" disabled={busy || !sc} onClick={sendNotification}>
              <Bell size={14} aria-hidden /> Klaarzetten als weekmelding
            </button>
            <button type="button" className="btn ghost small" disabled={!sc} onClick={copyWhatsapp}>
              <Copy size={14} aria-hidden /> Kopieer voor WhatsApp
            </button>
            <button type="button" className="btn ghost small" onClick={() => void scorecard.reload()}>
              <RefreshCw size={14} aria-hidden /> Vernieuwen
            </button>
          </div>
        </div>
        {feedback && (
          <p className={feedback.ok ? "ok-text" : "error-text"} role="status" style={{ marginTop: 10 }}>
            {feedback.text}
          </p>
        )}
      </div>

      {sc && (
        <>
          <section className="stack">
            <h2 className="section-title">De 5 pijlers</h2>
            <div className="grid three">
              {sc.pillars.map((p) => {
                const badge = TONE_BADGE[p.tone] ?? TONE_BADGE.onbekend;
                return (
                  <div key={p.id} className="card stack">
                    <div className="row between">
                      <strong>{p.label}</strong>
                      <span className={`badge ${badge.cls}`}>{badge.label}</span>
                    </div>
                    <div className="kpi small">{p.score !== null ? `${p.score} / 100` : "Niet gemeten"}</div>
                    <p className="muted">{p.summary}</p>
                    <div>
                      <button type="button" className="link" onClick={() => navigate(p.target_page as Page)}>
                        Openen <ArrowRight size={13} aria-hidden className="inline-icon" />
                      </button>
                    </div>
                  </div>
                );
              })}
            </div>
          </section>

          <section className="stack">
            <h2 className="section-title">Top 3 acties voor deze week</h2>
            {sc.top_actions.length === 0 ? (
              <div className="card empty">
                <p>Geen urgente verbeterpunten gevonden op de gemeten pijlers.</p>
              </div>
            ) : (
              <div className="stack">
                {sc.top_actions.map((a) => (
                  <div key={a.priority} className="card row between wrap">
                    <div>
                      <strong>
                        {a.priority}. {a.title}
                      </strong>
                      <p className="muted">{a.detail}</p>
                    </div>
                    <button type="button" className="btn ghost small" onClick={() => navigate(a.target_page as Page)}>
                      Direct bekijken <ArrowRight size={14} aria-hidden />
                    </button>
                  </div>
                ))}
              </div>
            )}
          </section>

          <section className="stack">
            <h2 className="section-title">WhatsApp-weeksamenvatting</h2>
            <div className="card">
              <textarea aria-label="WhatsApp-weeksamenvatting" rows={8} readOnly value={sc.whatsapp_text} />
            </div>
          </section>
        </>
      )}
    </div>
  );
}
