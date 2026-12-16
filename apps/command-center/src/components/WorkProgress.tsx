import { useCallback, useEffect, useState } from "react";
import { Maximize2 } from "lucide-react";
import type { Backend } from "../lib/api";
import type { WorkItem, WorkStep } from "../lib/types";
import { useT } from "../i18n";
import { extractReportTitle, ReportReaderModal, reportPreview, RichText } from "./ReportCard";

const DONE = ["COMPLETED", "FAILED", "CANCELLED"];

/** B145 (AUIC fase 8): live voortgang van een opdracht die ARIA aan een agent gaf. Leest alleen de takenmotor;
 * stoppen en opnieuw proberen gebruiken dezelfde acties als het Werk-scherm (met logboek). */
export function WorkProgress({ backend, id, interval = 3000 }: { backend: Backend; id: number; interval?: number }) {
  const { t } = useT();
  const [item, setItem] = useState<WorkItem | null>(null);
  const [kids, setKids] = useState<WorkItem[]>([]);
  const [last, setLast] = useState<WorkStep | null>(null);
  const [gone, setGone] = useState(false);
  const [note, setNote] = useState("");
  const [readerOpen, setReaderOpen] = useState(false);

  const load = useCallback(async () => {
    const list = await backend.workList();
    const w = list.find((x) => x.id === id) ?? null;
    setGone(!w);
    setItem(w);
    setKids(list.filter((x) => x.parent_id === id));
    const steps = w ? await backend.workSteps(id) : [];
    setLast(steps.length ? steps[steps.length - 1] : null);
    return w;
  }, [backend, id]);

  useEffect(() => {
    let alive = true;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const tick = async () => {
      const w = await load().catch(() => null);
      // Stoppen met verversen zodra de opdracht af is; anders blijven kijken.
      if (alive && !(w && DONE.includes(w.state))) timer = setTimeout(tick, interval);
    };
    void tick();
    return () => {
      alive = false;
      if (timer) clearTimeout(timer);
    };
  }, [load, interval]);

  if (gone) return <div className="aria-work muted small">{t("aria.workGone", { id })}</div>;
  if (!item) return null;
  const finished = DONE.includes(item.state);
  // B507: na de goedkeuring loopt het werk al (bijv. downloaden en installeren), terwijl de status nog op goedkeuring staat.
  const bezig = item.state === "APPROVAL_REQUIRED" && !!last && !last.tool && last.kind === "notitie" && /^Bezig/.test(last.output);
  const state = bezig ? "RUNNING" : item.state;
  // B508: wacht op inloggen: de gebruiker logt zelf in en zegt dan dat het klaar is.
  const inloggen = item.state === "BLOCKED" && item.next_action.startsWith("Inloggen nodig bij");
  const kidsDone = kids.filter((k) => k.state === "COMPLETED").length;
  const badge = item.state === "COMPLETED" ? "ok" : item.state === "FAILED" ? "danger" : item.state === "CANCELLED" ? "muted" : "planned";
  const act = async (fn: () => Promise<WorkItem>) => {
    try {
      await fn();
      setNote("");
    } catch (e) {
      setNote(String(e));
    }
    await load().catch(() => null);
  };
  return (
    <div className="aria-work stack" role="group" aria-label={t("aria.wp.title", { id })}>
      <div>
        <b>{t("aria.wp.title", { id })}</b> <span className={`badge ${badge}`}>{t(`aria.ws.${state}`)}</span>
        {!finished && <span className="muted small"> · {t("aria.wp.live")}</span>}
      </div>
      <div className="muted small">
        {t("aria.wp.steps", { n: item.steps_used })}
        {kids.length > 0 && ` · ${t("aria.wp.sub", { done: kidsDone, n: kids.length })}`}
      </div>
      {last && !finished && (
        <div className="small">{t("aria.wp.last", { what: last.tool ? `${last.tool}${last.ok ? "" : " ✗"}` : last.output.slice(0, 120) })}</div>
      )}
      {item.state === "APPROVAL_REQUIRED" && !bezig && <div className="small">{t("aria.wp.approval")}</div>}
      {(item.state === "BLOCKED" || item.state === "FAILED") && item.next_action && <div className="small">{item.next_action}</div>}
      {item.state === "COMPLETED" && item.result && (
        <div className="small aria-work-result">
          {item.result.length > 260 || item.result.includes("\n") ? (
            <>
              <p className="report-card-preview">{reportPreview(item.result, 240)}</p>
              <div className="row wrap">
                <button type="button" className="btn primary small" onClick={() => setReaderOpen(true)}>
                  <Maximize2 size={13} aria-hidden /> Volledig resultaat lezen
                </button>
              </div>
            </>
          ) : (
            <RichText text={item.result} />
          )}
          {item.evidence.length > 0 && <span className="muted"> ({t("aria.wp.evidence", { n: item.evidence.length })})</span>}
          {readerOpen && (
            <ReportReaderModal
              title={item.title || extractReportTitle(item.result)}
              subtitle={`Gemaakt door ${item.agent_name}`}
              content={item.result}
              backend={backend}
              onClose={() => setReaderOpen(false)}
            />
          )}
        </div>
      )}
      <div className="row wrap">
        {!finished && (
          <button className="btn small ghost" onClick={() => act(() => backend.workCancel(id))}>
            {t("aria.wp.stop")}
          </button>
        )}
        {inloggen && (
          <button className="btn small" onClick={() => void backend.workInlogvensterTonen(id).then(setNote, (e) => setNote(String(e)))}>
            Toon het inlogvenster
          </button>
        )}
        {(item.state === "FAILED" || item.state === "BLOCKED") && (
          <button className={inloggen ? "btn small primary" : "btn small"} onClick={() => act(() => backend.workRetry(id))}>
            {inloggen ? "Ik ben ingelogd, ga verder" : t("aria.wp.retry")}
          </button>
        )}
      </div>
      {note && <span className="aria-file-note" role="status">{note}</span>}
    </div>
  );
}
