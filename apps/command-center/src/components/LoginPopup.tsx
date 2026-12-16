import { useCallback, useEffect, useState } from "react";
import { KeyRound, X } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import type { WorkItem } from "../lib/types";

const PREFIX = "Inloggen nodig bij";

/** B508: een opdracht wacht tot de gebruiker zelf inlogt in een programma of website. ARNET toont dat meteen, kan het
 * inlogvenster naar voren halen en gaat verder na "Ik ben ingelogd". ARIA typt nooit een wachtwoord. */
export function LoginPopup({ suppressed, interval = 4000 }: { suppressed?: boolean; interval?: number }) {
  const { backend } = useApp();
  const [items, setItems] = useState<WorkItem[]>([]);
  const [later, setLater] = useState<number[]>([]);
  const [note, setNote] = useState("");

  const load = useCallback(async () => {
    const list = await backend.workList();
    setItems(list.filter((w) => w.state === "BLOCKED" && w.next_action.startsWith(PREFIX)));
  }, [backend]);

  useEffect(() => {
    void load().catch(() => undefined);
    const id = setInterval(() => void load().catch(() => undefined), interval);
    return () => clearInterval(id);
  }, [load, interval]);

  const active = items.find((w) => !later.includes(w.id));
  if (suppressed || !active) return null;
  const sluit = () => {
    setLater((l) => [...l, active.id]);
    setNote("");
  };
  return (
    <div className="approval-popup-backdrop" onClick={sluit}>
      <div className="approval-popup" role="dialog" aria-modal="true" aria-label="Inloggen nodig" onClick={(e) => e.stopPropagation()}>
        <div className="approval-popup-head">
          <div className="approval-popup-badge">
            <KeyRound size={15} aria-hidden />
            <span>Inloggen nodig</span>
          </div>
          <button type="button" className="icon-btn small" aria-label="Sluiten" title="Sluiten (de opdracht blijft wachten)" onClick={sluit}>
            <X size={16} aria-hidden />
          </button>
        </div>
        <div className="approval-popup-meta">
          <strong>{active.agent_name}</strong>
          <span className="muted">· opdracht #{active.id}</span>
        </div>
        <h2 className="approval-popup-title">{active.title}</h2>
        <p className="approval-popup-detail pre-line">{active.next_action}</p>
        <div className="approval-popup-actions">
          <button
            type="button"
            className="btn"
            onClick={() => void backend.workInlogvensterTonen(active.id).then(setNote, (e) => setNote(errorText(e)))}
          >
            Toon het inlogvenster
          </button>
          <button
            type="button"
            className="btn primary"
            onClick={() =>
              void backend.workRetry(active.id).then(
                () => {
                  setNote("");
                  void load();
                },
                (e) => setNote(errorText(e)),
              )
            }
          >
            Ik ben ingelogd, ga verder
          </button>
          <button type="button" className="btn ghost" onClick={sluit}>
            Later
          </button>
        </div>
        {note && <p className="muted small-text" role="status">{note}</p>}
      </div>
    </div>
  );
}
