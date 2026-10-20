import { useState } from "react";
import { OctagonX, Play } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";

/** Noodstop: pauzeert alle agents. Activeren vraagt om bevestiging en een reden. */
export function EmergencyButton() {
  const { backend, stop, setStop } = useApp();
  const [open, setOpen] = useState(false);
  const [reason, setReason] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const apply = async (active: boolean) => {
    setBusy(true);
    setError(null);
    try {
      setStop(await backend.setEmergencyStop(active, active ? reason : ""));
      setOpen(false);
      setReason("");
    } catch (e) {
      setError(errorText(e));
    } finally {
      setBusy(false);
    }
  };

  if (stop?.active) {
    return (
      <button className="btn resume" onClick={() => apply(false)} disabled={busy}>
        <Play size={16} aria-hidden /> Agents hervatten
      </button>
    );
  }

  return (
    <>
      <button className="btn stop" onClick={() => setOpen(true)}>
        <OctagonX size={16} aria-hidden /> Noodstop
      </button>
      {open && (
        <div className="dialog-backdrop" onClick={() => setOpen(false)}>
          <div
            className="dialog"
            role="dialog"
            aria-modal="true"
            aria-labelledby="stop-title"
            onClick={(e) => e.stopPropagation()}
          >
            <h2 id="stop-title">Alle agents direct pauzeren?</h2>
            <p>
              Agents voeren daarna geen taken meer uit tot je ze hervat. Dit wordt vastgelegd in het actielogboek.
            </p>
            <label className="field">
              <span>Reden (optioneel)</span>
              <input
                autoFocus
                value={reason}
                onChange={(e) => setReason(e.target.value)}
                placeholder="Bijv. advertentie-uitgaven lijken niet te kloppen"
              />
            </label>
            {error && <p className="error-text">{error}</p>}
            <div className="dialog-actions">
              <button className="btn ghost" onClick={() => setOpen(false)}>
                Annuleren
              </button>
              <button className="btn stop" onClick={() => apply(true)} disabled={busy}>
                <OctagonX size={16} aria-hidden /> Noodstop activeren
              </button>
            </div>
          </div>
        </div>
      )}
    </>
  );
}
