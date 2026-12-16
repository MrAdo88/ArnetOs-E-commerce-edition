import { useCallback, useEffect, useState } from "react";
import { RotateCcw, Sparkles } from "lucide-react";
import { useApp } from "../App";
import { useT } from "../i18n";
import { errorText } from "../lib/api";
import type { Approval, Settings } from "../lib/types";

export interface ConceptReviewNoteProps {
  approval: Approval;
  /** Na vervangen of terugzetten: lijst opnieuw laden. */
  onChanged?: (a: Approval) => void;
}

/**
 * ARIA kijkt concepten na (ronde 3, optie B): de uitkomst van de nakijkronde op een goedkeuringskaart. "Verbeterde
 * versie gebruiken" vervangt alleen het concept (keurt niet goed, verstuurt niets) en kan worden teruggezet. De
 * kern (`nakijken.rs`) bepaalt alles; deze kaart toont alleen wat er is.
 */
export function ConceptReviewNote({ approval, onChanged }: ConceptReviewNoteProps) {
  const { backend, onChange } = useApp();
  const { t } = useT();
  const [busy, setBusy] = useState(false);
  const [feedback, setFeedback] = useState<{ ok: boolean; text: string } | null>(null);
  const n = approval.nakijk;
  if (!n) return null;

  const act = async (use: boolean) => {
    setBusy(true);
    setFeedback(null);
    try {
      const a = use ? await backend.conceptUseImproved(approval.id) : await backend.conceptRestoreOriginal(approval.id);
      setFeedback({ ok: true, text: t(use ? "review.used" : "review.restored", { title: approval.title }) });
      onChanged?.(a);
      onChange();
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };

  const waiting = approval.status === "wacht";
  // "In orde" en een verbeterde versie horen niet samen (de kern stuurt dat ook niet): alleen bij punten.
  const improved = n.status === "punten" ? n.verbeterd : null;
  return (
    <div className={`concept-review ${n.status}`} role="group" aria-label={t("review.title")}>
      {n.status === "bezig" || n.status === "loopt" ? (
        <p className="concept-review-head muted">
          <Sparkles size={14} aria-hidden /> {t("review.checking")}
        </p>
      ) : n.status === "niet" ? (
        <p className="concept-review-head muted">
          <Sparkles size={14} aria-hidden /> {t("review.notChecked", { reason: n.reden ?? "" })}
        </p>
      ) : (
        <>
          <p className="concept-review-head">
            <Sparkles size={14} aria-hidden /> <strong>{t("review.title")}</strong>
          </p>
          {n.status === "ok" && <p className="small-text">{t("review.ok")}</p>}
          {n.punten.length > 0 && (
            <ul className="concept-review-points">
              {n.punten.map((p, i) => (
                <li key={i}>
                  {p.punt} <span className="muted">({p.regel})</span>
                </li>
              ))}
            </ul>
          )}
          {n.reden && <p className="muted small-text">{n.reden}</p>}
          {improved && !n.vervangen && (
            <details className="concept-review-improved">
              <summary>{t("review.improved")}</summary>
              <p className="pre-line small-text">{improved}</p>
            </details>
          )}
          {waiting && improved && !n.vervangen && (
            <div className="concept-review-actions">
              <button type="button" className="btn ghost small" disabled={busy} onClick={() => void act(true)}>
                <Sparkles size={13} aria-hidden /> {t("review.use")}
              </button>
              <span className="muted small-text">{t("review.useHint")}</span>
            </div>
          )}
          {n.vervangen && (
            <div className="concept-review-actions">
              <span className="small-text">{t("review.inUse")}</span>
              {waiting && (
                <button type="button" className="btn ghost small" disabled={busy} onClick={() => void act(false)}>
                  <RotateCcw size={13} aria-hidden /> {t("review.restore")}
                </button>
              )}
            </div>
          )}
        </>
      )}
      {feedback && (
        <p className={feedback.ok ? "ok-text small-text" : "error-text small-text"} role="status" aria-label={t("review.title")}>
          {feedback.text}
        </p>
      )}
    </div>
  );
}

/** De instelling "ARIA kijkt concepten na" (standaard uit) met de daglimiet, bovenaan Goedkeuringen. */
export function ConceptReviewSetting() {
  const { backend } = useApp();
  const { t } = useT();
  const [settings, setSettings] = useState<Settings | null>(null);
  const [limit, setLimit] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const load = useCallback(async () => {
    try {
      const s = await backend.getSettings();
      setSettings(s);
      setLimit(String(s.aria_nakijken_daglimiet ?? 20));
    } catch (e) {
      setError(errorText(e));
    }
  }, [backend]);
  useEffect(() => {
    void load();
  }, [load]);

  const save = async (patch: Partial<Settings>) => {
    setBusy(true);
    setError(null);
    try {
      const fresh = await backend.getSettings();
      await backend.patchSettings({ revision: fresh.revision ?? "", ...patch });
      await load();
    } catch (e) {
      setError(errorText(e));
    } finally {
      setBusy(false);
    }
  };

  if (!settings) return error ? <div className="error-banner">{error}</div> : null;
  const on = !!settings.aria_nakijken;
  const current = settings.aria_nakijken_daglimiet ?? 20;
  return (
    <div className="card stack concept-review-setting">
      <label className="toggle">
        <input type="checkbox" disabled={busy} checked={on} onChange={(e) => void save({ aria_nakijken: e.target.checked })} />
        <span>
          <strong>{t("review.setting.title")}</strong>
          <span className="muted block">{t("review.setting.help")}</span>
        </span>
      </label>
      {on && (
        <form
          className="row wrap"
          onSubmit={(e) => {
            e.preventDefault();
            void save({ aria_nakijken_daglimiet: Number(limit) });
          }}
        >
          <label className="field">
            <span>{t("review.setting.limit")}</span>
            <input type="number" min={1} max={500} value={limit} onChange={(e) => setLimit(e.target.value)} />
          </label>
          <button type="submit" className="btn ghost small" disabled={busy || limit === String(current)}>
            {t("review.setting.save")}
          </button>
        </form>
      )}
      <p className="muted small-text" role="note">
        {on ? t("review.setting.on", { limit: String(current) }) : t("review.setting.off")}
      </p>
      {error && <p className="error-text small-text">{error}</p>}
    </div>
  );
}
