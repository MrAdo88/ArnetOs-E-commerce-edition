import { useCallback, useState } from "react";
import { useApp } from "../App";
import { formatDateTime } from "../lib/format";
import { errorText } from "../lib/api";
import { usePolled } from "../lib/hooks";
import { TASK_STATUS } from "../lib/labels";
import { BrainAdviceReport } from "../components/BrainAdviceReport";
import { Automations } from "./Automations";

export function Tasks() {
  const { backend, settings } = useApp();
  const [busyTaskId, setBusyTaskId] = useState<number | null>(null);
  const [adviceError, setAdviceError] = useState<string | null>(null);
  const load = useCallback(() => backend.listTasks(200), [backend]);
  const { data, error, reload } = usePolled(load);
  const advise = async (id: number) => {
    setBusyTaskId(id);
    setAdviceError(null);
    try {
      await backend.localReasoning(id);
      await reload();
    } catch (e) {
      setAdviceError(errorText(e));
    } finally {
      setBusyTaskId(null);
    }
  };

  return (
    <div className="stack">
      <p className="lead">
        De CEO-agent verdeelt het werk over de agents. Hier zie je elke taak, wie hem uitvoert en hoe het afliep. Taken
        met het label "Demo" zijn voorbeelden: er is niets echt gebeurd.
      </p>
      <Automations />
      {error && <div className="error-banner">{error}</div>}
      {adviceError && <div role="alert" className="error-banner">{adviceError}</div>}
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
                  {t.result && <BrainAdviceReport result={t.result} />}
                  {settings?.autonomous_reasoning_local && !t.demo && t.agent_id === "ceo" && t.status === "klaar"
                    && t.result?.startsWith("ARNET INTERNE GEDELEGEERDE BEVINDINGEN")
                    && !t.result?.includes("ARNET LOCAL AI ADVIES") && (
                      <button className="btn ghost" type="button" disabled={busyTaskId !== null}
                        onClick={() => void advise(t.id)}>
                        {busyTaskId === t.id ? "Lokaal onderzoek (2 stappen; dit kan enkele minuten duren)..." : "Lokaal AI-advies in 2 stappen"}
                      </button>
                    )}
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
