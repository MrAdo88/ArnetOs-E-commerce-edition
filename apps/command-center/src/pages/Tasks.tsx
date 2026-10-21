import { useCallback } from "react";
import { useApp } from "../App";
import { formatDateTime } from "../lib/format";
import { usePolled } from "../lib/hooks";
import { TASK_STATUS } from "../lib/labels";

export function Tasks() {
  const { backend } = useApp();
  const load = useCallback(() => backend.listTasks(200), [backend]);
  const { data, error } = usePolled(load);

  return (
    <div className="stack">
      <p className="lead">
        De CEO-agent verdeelt het werk over de agents. Hier zie je elke taak, wie hem uitvoert en hoe het afliep. Taken
        met het label "Demo" zijn voorbeelden: er is niets echt gebeurd.
      </p>
      {error && <div className="error-banner">{error}</div>}
      {data && data.length === 0 && (
        <div className="card empty">
          Nog geen taken. Zodra de agent-runtime draait en de demo-modus aan staat, deelt de CEO-agent taken uit.
        </div>
      )}
      {data && data.length > 0 && (
        <table className="log-table">
          <thead>
            <tr>
              <th>Tijd</th>
              <th>Agent</th>
              <th>Taak</th>
              <th>Status</th>
            </tr>
          </thead>
          <tbody>
            {data.map((t) => (
              <tr key={t.id}>
                <td className="nowrap">{formatDateTime(t.created_at)}</td>
                <td>{t.agent_name}</td>
                <td>
                  {t.title} {t.demo && <span className="badge demo">Demo</span>}
                  {t.result && <div className="card-note">{t.result}</div>}
                </td>
                <td>
                  <span className={`badge ${TASK_STATUS[t.status].tone}`}>{TASK_STATUS[t.status].label}</span>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </div>
  );
}
