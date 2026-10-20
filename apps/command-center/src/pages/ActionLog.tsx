import { useCallback, useEffect, useState } from "react";
import { RefreshCw } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { formatDateTime } from "../lib/format";
import type { LogEntry } from "../lib/types";

export function ActionLog() {
  const { backend, stop } = useApp();
  const [entries, setEntries] = useState<LogEntry[] | null>(null);
  const [error, setError] = useState<string | null>(null);

  const load = useCallback(() => {
    backend
      .readLog(200)
      .then(setEntries)
      .catch((e) => setError(errorText(e)));
  }, [backend]);

  // Opnieuw laden als de noodstop verandert, zodat die actie meteen zichtbaar is.
  useEffect(load, [load, stop]);

  return (
    <div className="stack">
      <div className="row between">
        <p className="lead">
          Alles wat er gebeurt — door jou of door een agent — wordt hier vastgelegd: wat, wanneer en waarom.
          Sleutels zelf worden nooit gelogd.
        </p>
        <button className="btn ghost" onClick={load}>
          <RefreshCw size={16} aria-hidden /> Vernieuwen
        </button>
      </div>
      {error && <div className="error-banner">{error}</div>}
      {entries && entries.length === 0 && <div className="card empty">Er zijn nog geen acties vastgelegd.</div>}
      {entries && entries.length > 0 && (
        <table className="log-table">
          <thead>
            <tr>
              <th>Tijd</th>
              <th>Wie</th>
              <th>Actie</th>
              <th>Details</th>
            </tr>
          </thead>
          <tbody>
            {entries.map((e, i) => (
              <tr key={`${e.time}-${i}`}>
                <td className="nowrap">{formatDateTime(e.time)}</td>
                <td>{e.actor}</td>
                <td>{e.action}</td>
                <td className="muted">{e.detail}</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </div>
  );
}
