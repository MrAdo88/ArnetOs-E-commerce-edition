import { ConceptReviewNote } from "./ConceptReview";
import { useCallback, useEffect, useMemo, useState } from "react";
import {
  AlertTriangle,
  Bot,
  CalendarClock,
  Check,
  CheckCircle2,
  ClipboardCheck,
  Copy,
  Cpu,
  ExternalLink,
  FileText,
  Hand,
  Image as ImageIcon,
  Layers,
  Link2,
  Maximize2,
  Paperclip,
  Plus,
  Sparkles,
  Store,
  Trash2,
  X,
} from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { formatCents, formatDateTime, formatEuro } from "../lib/format";
import { usePolled } from "../lib/hooks";
import type {
  AiModelUsage,
  Approval,
  AriaCapability,
  AssistantView,
  BoardEntry,
  Memory,
  RejectReason,
  RestockSuggestion,
  ScheduleKind,
  ShopContext,
  StalledWork,
  WorkflowSuggestion,
  WorkItem,
} from "../lib/types";
import { extractReportTitle, ReportReaderModal, reportPreview } from "./ReportCard";
import { WorkProgress } from "./WorkProgress";
import { BrowserDownloads } from "./BrowserDownloads";
import { ChatLink } from "./ChatLink";
import { MemoryProposalNotice, RejectReasonPicker } from "./RejectReasonPicker";
import { isComputerRequest } from "../lib/computerVraag";
import { useT } from "../i18n";

type PanelTab = "live" | "resultaten" | "context";

const DONE_STATES = new Set(["COMPLETED", "FAILED", "CANCELLED"]);
const SECRET_PATTERN = /(?:sk-[a-z0-9_-]{12,}|ghp_[a-z0-9]{12,}|AIza[0-9A-Za-z_-]{16,}|Bearer\s+[A-Za-z0-9._-]{12,}|wachtwoord\s*[:=]|password\s*[:=]|api[_ -]?key\s*[:=]|token\s*[:=])/i;

function formatMillicents(mc: number | null | undefined, provider?: string): string {
  if (provider === "ollama") return "€ 0,00 (gratis lokaal)";
  if (mc === null || mc === undefined) return "prijs onbekend";
  if (mc === 0) return "€ 0,00";
  const euro = mc / 100_000;
  return euro < 0.01 ? `< € 0,01 (${formatEuro(euro)})` : formatEuro(euro);
}

function extractUrls(view: AssistantView | null): string[] {
  if (!view) return [];
  const seen = new Set<string>();
  for (const m of view.messages) {
    if (m.role !== "assistent") continue;
    const matches = m.content.match(/https:\/\/[^\s<>)"'`]+/g);
    if (!matches) continue;
    for (const raw of matches) {
      const cleaned = raw.replace(/[.,;:!?]+$/, "");
      if (cleaned.length > 10) seen.add(cleaned);
    }
  }
  return Array.from(seen).slice(0, 8);
}

export interface SessionActivityPanelProps {
  view: AssistantView | null;
  agentId: string;
  agentLabel: string;
  onRefreshSession?: () => void;
}

/**
 * B390: Uitgebreide rechterkolom voor het grote ARIA-gesprek (Sessions.tsx).
 * Eén brein (B208): leest en beslist rechtstreeks via de bestaande kern-API's
 * (werk.rs, goedkeuringen, teambord, geheugen, planner, ai-verbruik en winkels).
 */
export function SessionActivityPanel({ view, agentId, agentLabel, onRefreshSession }: SessionActivityPanelProps) {
  const { backend, stop, navigate, onChange, openApprovalPopup, approvalChangeTick, waitingApprovals: rawWaitingApprovals } = useApp();
  const [tab, setTab] = useState<PanelTab>("live");
  const [busyApproval, setBusyApproval] = useState<number | null>(null);
  const [approvalFeedback, setApprovalFeedback] = useState<{ ok: boolean; text: string } | null>(null);
  // ARIA leert van afwijzen (B444, fase C): redenkeuze per goedkeuring en de melding bij een geheugenvoorstel.
  const [rejecting, setRejecting] = useState<number | null>(null);
  const [memoryProposal, setMemoryProposal] = useState(false);
  const { t } = useT();
  const [copiedId, setCopiedId] = useState<number | null>(null);
  const [reader, setReader] = useState<{ title: string; subtitle: string; content: string } | null>(null);

  // Automatisering-voorstel (alleen na klik op "Herhaal dit automatisch" of voorstel + expliciete bevestiging).
  const [autoDraft, setAutoDraft] = useState<{
    key: string;
    title: string;
    instruction: string;
    agentId: string;
    kind: ScheduleKind;
    time: string;
    days?: number[];
  } | null>(null);
  const [autoBusy, setAutoBusy] = useState(false);
  const [autoMsg, setAutoMsg] = useState<{ ok: boolean; text: string } | null>(null);

  // Voorkeur toevoegen zit in SessionContextTab zodat Context-data pas laadt als dat tabblad open is.

  // Live data uit de kern (goedkeuringen komen direct uit AppContext, geen dubbele polling).
  const work = usePolled(useCallback(() => backend.workList(), [backend]), 5000);
  const stalled = usePolled(useCallback(() => backend.workStalled(), [backend]), 20000);
  const restock = usePolled(useCallback(() => backend.restockSuggestions(), [backend]), 30000);

  // Direct verversen wanneer elders (bijv. ApprovalPopup) een goedkeuring wordt afgehandeld.
  useEffect(() => {
    if (approvalChangeTick === 0) return;
    void work.reload();
  }, [approvalChangeTick, work.reload]);

  const team = view?.team ?? [];
  const allWork = work.data ?? [];
  const workById = useMemo(() => new Map(allWork.map((w) => [w.id, w])), [allWork]);

  // Sessie-opdrachten + eventueel ander actief teamwerk (zodat niets gemist wordt).
  const sessionWorkIds = useMemo(() => new Set(team.map((t) => t.work_id)), [team]);
  const sessionWorkItems = useMemo(
    () =>
      team.map((t) => ({
        workId: t.work_id,
        agentId: t.agent_id,
        agentName: t.agent_name,
        title: t.title,
        state: workById.get(t.work_id)?.state ?? t.state,
        item: workById.get(t.work_id) ?? null,
      })),
    [team, workById],
  );
  const otherActiveWork = useMemo(
    () =>
      allWork.filter(
        (w) => w.parent_id === null && !sessionWorkIds.has(w.id) && !DONE_STATES.has(w.state),
      ),
    [allWork, sessionWorkIds],
  );

  const runningInSession = sessionWorkItems.filter((t) => !DONE_STATES.has(t.state));
  const totalRunning = runningInSession.length + otherActiveWork.length;

  // Goedkeuringen: sessie-gerelateerde bovenaan, daarna overige openstaande.
  const sessionApprovalIds = useMemo(() => {
    const ids = new Set<number>();
    for (const t of sessionWorkItems) {
      if (t.item?.approval_id) ids.add(t.item.approval_id);
    }
    return ids;
  }, [sessionWorkItems]);

  const waitingApprovals: Approval[] = useMemo(() => {
    return [...rawWaitingApprovals].sort((a, b) => {
      const aSess = sessionApprovalIds.has(a.id) ? 0 : 1;
      const bSess = sessionApprovalIds.has(b.id) ? 0 : 1;
      if (aSess !== bSess) return aSess - bSess;
      return b.id - a.id;
    });
  }, [rawWaitingApprovals, sessionApprovalIds]);

  // Teambord (samenwerking tussen agents) voor de actieve/recente hoofdopdrachten.
  const boardRootIds = useMemo(() => {
    const roots = new Set<number>();
    for (const t of sessionWorkItems) {
      roots.add(t.item?.root_id ?? t.workId);
    }
    for (const w of otherActiveWork) {
      roots.add(w.root_id || w.id);
    }
    return Array.from(roots).slice(0, 3);
  }, [sessionWorkItems, otherActiveWork]);

  const boardKey = boardRootIds.join(",");
  const [boardEntries, setBoardEntries] = useState<BoardEntry[]>([]);
  useEffect(() => {
    if (!boardRootIds.length) {
      setBoardEntries([]);
      return;
    }
    let alive = true;
    const loadBoards = async () => {
      try {
        const chunks = await Promise.all(
          boardRootIds.map((rid) => backend.workBoard(rid).catch(() => [] as BoardEntry[])),
        );
        if (!alive) return;
        const merged = chunks.flat().sort((a, b) => b.updated_at.localeCompare(a.updated_at));
        setBoardEntries(merged.slice(0, 12));
      } catch {
        if (alive) setBoardEntries([]);
      }
    };
    void loadBoards();
    const timer = totalRunning > 0 ? setInterval(() => void loadBoards(), 5000) : undefined;
    return () => {
      alive = false;
      if (timer) clearInterval(timer);
    };
  }, [backend, boardKey, totalRunning]);

  // Signalen (alleen tonen wanneer er echt iets speelt).
  const stalledList: StalledWork[] = stalled.data ?? [];
  const restockList: RestockSuggestion[] = restock.data ?? [];
  const hasSignals = Boolean(stop?.active) || stalledList.length > 0 || restockList.length > 0;

  // Resultaten & bestanden in dit gesprek.
  const completedSessionItems = useMemo(
    () =>
      sessionWorkItems
        .map((t) => t.item)
        .filter((w): w is WorkItem => w !== null && w.state === "COMPLETED"),
    [sessionWorkItems],
  );
  const images = view?.images ?? [];
  const attachments = view?.attachments ?? [];
  const links = useMemo(() => extractUrls(view), [view]);
  const deliverableCount = completedSessionItems.length + images.length + attachments.length + links.length;

  const sessionCostSummary = useMemo(() => {
    let input = 0;
    let output = 0;
    let knownMc = 0;
    let unknownCount = 0;
    let measured = 0;
    for (const t of sessionWorkItems) {
      const w = t.item;
      if (!w) continue;
      if ((w.input_tokens ?? 0) > 0 || (w.output_tokens ?? 0) > 0) {
        measured += 1;
        input += w.input_tokens ?? 0;
        output += w.output_tokens ?? 0;
        if (w.cost_millicents === null || w.cost_millicents === undefined) unknownCount += 1;
        else knownMc += w.cost_millicents;
      }
    }
    return { measured, input, output, knownMc, unknownCount };
  }, [sessionWorkItems]);

  const decide = async (a: Approval, approve: boolean, reason: RejectReason | null = null, note: string | null = null) => {
    setBusyApproval(a.id);
    setApprovalFeedback(null);
    try {
      const res = approve ? await backend.decideApproval(a.id, true) : await backend.decideApproval(a.id, false, reason, note);
      setRejecting(null);
      if (res.memory_proposal) setMemoryProposal(true);
      setApprovalFeedback(
        res.status === "geblokkeerd"
          ? { ok: false, text: `Geblokkeerd: ${res.reason ?? "harde limiet"}` }
          : {
              ok: true,
              text: approve
                ? `Goedgekeurd: ${a.title}`
                : reason
                  ? t("reject.doneReason", { reason: t(`reject.reason.${reason}`), title: a.title })
                  : t("reject.done", { title: a.title }),
            },
      );
      await work.reload();
      onChange();
      onRefreshSession?.();
    } catch (e) {
      setApprovalFeedback({ ok: false, text: errorText(e) });
    } finally {
      setBusyApproval(null);
    }
  };

  const copyResult = async (w: WorkItem) => {
    if (!w.result) return;
    try {
      await navigator.clipboard?.writeText(w.result);
      setCopiedId(w.id);
      setTimeout(() => setCopiedId((curr) => (curr === w.id ? null : curr)), 1800);
    } catch {
      // Klembord niet beschikbaar in deze omgeving.
    }
  };

  const saveAutomation = async () => {
    if (!autoDraft) return;
    setAutoBusy(true);
    setAutoMsg(null);
    try {
      const tz = await backend.automationTimezone().catch(() => "Europe/Amsterdam");
      const created = await backend.automationCreate(
        {
          title: autoDraft.title.trim() || "Terugkerende opdracht",
          instruction: autoDraft.instruction.trim() || autoDraft.title.trim(),
          agent_id: autoDraft.agentId,
          schedule: {
            kind: autoDraft.kind,
            time: autoDraft.time || "08:30",
            days: autoDraft.kind === "wekelijks" ? (autoDraft.days?.length ? autoDraft.days : [1]) : [],
            day_of_month: 1,
            date: "",
          },
          timezone: tz,
          catch_up: "overslaan",
          max_cost_cents: null,
        },
        `ses-auto-${autoDraft.key}-${autoDraft.kind}-${autoDraft.time}`,
      );
      setAutoMsg({ ok: true, text: `Ingepland: ${created.title} (${created.description})` });
      setAutoDraft(null);
    } catch (e) {
      setAutoMsg({ ok: false, text: errorText(e) });
    } finally {
      setAutoBusy(false);
    }
  };

  const liveBadge = totalRunning + waitingApprovals.length;

  return (
    <aside className="ses-panel" aria-label="Activiteit in deze sessie">
      <div className="ses-panel-top">
        <h3 className="ses-head">Activiteit</h3>
        {waitingApprovals.length > 0 ? (
          <span className="ses-status-pill warn">
            <Hand size={11} aria-hidden /> {waitingApprovals.length} akkoord
          </span>
        ) : totalRunning > 0 ? (
          <span className="ses-status-pill live">
            <Bot size={11} aria-hidden /> {totalRunning} bezig
          </span>
        ) : (
          <span className="ses-status-pill idle">Rustig</span>
        )}
      </div>

      <div className="ses-panel-tabs" role="tablist" aria-label="Onderdelen in deze sessie">
        <button
          type="button"
          role="tab"
          aria-selected={tab === "live"}
          className={tab === "live" ? "on" : ""}
          onClick={() => setTab("live")}
        >
          Live{liveBadge > 0 && <span className="ses-tab-badge">{liveBadge}</span>}
        </button>
        <button
          type="button"
          role="tab"
          aria-selected={tab === "resultaten"}
          className={tab === "resultaten" ? "on" : ""}
          onClick={() => setTab("resultaten")}
        >
          Resultaten{deliverableCount > 0 && <span className="ses-tab-badge">{deliverableCount}</span>}
        </button>
        <button
          type="button"
          role="tab"
          aria-selected={tab === "context"}
          className={tab === "context" ? "on" : ""}
          onClick={() => setTab("context")}
        >
          Context
        </button>
      </div>

      {tab === "live" && (
        <div className="ses-panel-body" role="tabpanel" aria-label="Live activiteit">
          {/* Na de afwijzing die een patroon afmaakte: ARIA stelt een herinnering voor (blijft staan als de lijst leeg is). */}
          {memoryProposal && (
            <MemoryProposalNotice
              onOpen={() => {
                setMemoryProposal(false);
                navigate("settings", "geheugen");
              }}
              onClose={() => setMemoryProposal(false)}
            />
          )}
          {/* 1. Direct goedkeuren of afwijzen (1-klik) */}
          {waitingApprovals.length > 0 && (
            <section className="ses-section" aria-label="Direct goedkeuren">
              <div className="ses-section-head">
                <span className="ses-section-title">
                  <Hand size={13} aria-hidden /> Wacht op jouw akkoord ({waitingApprovals.length})
                </span>
                <button type="button" className="ses-link" onClick={() => navigate("approvals")}>
                  Alles
                </button>
              </div>
              {stop?.active && (
                <p className="ses-note warn">
                  Noodstop actief: wat je goedkeurt wordt pas uitgevoerd na hervatten.
                </p>
              )}
              {approvalFeedback && (
                <p className={approvalFeedback.ok ? "ok-text small-text" : "error-text small-text"} role="status">
                  {approvalFeedback.text}
                </p>
              )}
              <ul className="ses-approval-list">
                {waitingApprovals.map((a) => (
                  <li key={a.id} className="ses-approval-card">
                    <div className="ses-approval-meta">
                      <span className="ses-work-who">{a.agent_name}</span>
                      {a.demo && <span className="badge demo">Demo</span>}
                      {a.amount_cents !== null && (
                        <strong className="ses-amount">
                          {formatCents(a.amount_cents)}
                          {a.platform_label ? ` · ${a.platform_label}` : ""}
                        </strong>
                      )}
                    </div>
                    <div className="ses-approval-title">{a.title}</div>
                    {a.detail && <p className="muted small-text ses-approval-detail">{a.detail}</p>}
                    <ConceptReviewNote approval={a} />
                    {rejecting === a.id ? (
                      <RejectReasonPicker busy={busyApproval === a.id} onReject={(reason, note) => void decide(a, false, reason, note)} onCancel={() => setRejecting(null)} />
                    ) : (
                    <div className="ses-approval-actions">
                      <button
                        type="button"
                        className="btn primary small"
                        disabled={busyApproval === a.id}
                        aria-label={`Direct goedkeuren: ${a.title}`}
                        onClick={() => void decide(a, true)}
                      >
                        <Check size={13} aria-hidden /> Goedkeuren
                      </button>
                      <button
                        type="button"
                        className="btn ghost small"
                        disabled={busyApproval === a.id}
                        aria-label={`Direct afwijzen: ${a.title}`}
                        // Toegang tot de computer: geen redenkeuze (toon of lengte passen daar niet), direct afwijzen.
                        onClick={() => (isComputerRequest(a) ? void decide(a, false) : setRejecting(a.id))}
                      >
                        <X size={13} aria-hidden /> Afwijzen
                      </button>
                      <button
                        type="button"
                        className="btn ghost small"
                        title="Open deze goedkeuring groot als popup"
                        aria-label={`Open popup voor ${a.title}`}
                        onClick={() => openApprovalPopup(a.id)}
                      >
                        <Maximize2 size={12} aria-hidden />
                      </button>
                    </div>
                    )}
                  </li>
                ))}
              </ul>
            </section>
          )}

          {/* Downloads uit de ARNET Browser, met voortgang */}
          <BrowserDownloads backend={backend} />

          {/* 2. Live agents aan het werk + stap-voor-stap proces */}
          <section className="ses-section" aria-label="Agents aan het werk">
            <div className="ses-section-head">
              <span className="ses-section-title">
                <Bot size={13} aria-hidden /> Agents aan het werk
              </span>
              {(sessionWorkItems.length > 0 || otherActiveWork.length > 0) && (
                <button type="button" className="ses-link" onClick={() => navigate("tasks")}>
                  Opdrachten
                </button>
              )}
            </div>
            {sessionWorkItems.length === 0 && otherActiveWork.length === 0 ? (
              <p className="muted small-text">
                In deze sessie is nog geen werk uitgezet. Vraag je iets te maken, schrijven of onderzoeken, dan zie je hier live wie wat doet.
              </p>
            ) : (
              <>
                {sessionWorkItems.length > 0 && (
                  <p className="muted small-text">
                    {runningInSession.length > 0
                      ? `${runningInSession.length} van ${sessionWorkItems.length} opdrachten lopen nog`
                      : `Alle ${sessionWorkItems.length} opdrachten zijn afgerond`}
                  </p>
                )}
                {sessionWorkItems.length > 0 && (
                  <ul className="ses-work">
                    {sessionWorkItems.map((t) => (
                      <li key={t.workId} className="ses-work-card">
                        <div className="ses-work-head">
                          <span className="ses-work-who">{t.agentName}</span>
                          {t.title && <span className="ses-work-title">{t.title}</span>}
                        </div>
                        <WorkProgress backend={backend} id={t.workId} />
                      </li>
                    ))}
                  </ul>
                )}
                {otherActiveWork.length > 0 && (
                  <>
                    <div className="ses-subhead">Ook actief in je team</div>
                    <ul className="ses-work">
                      {otherActiveWork.slice(0, 4).map((w) => (
                        <li key={w.id} className="ses-work-card">
                          <div className="ses-work-head">
                            <span className="ses-work-who">{w.agent_name}</span>
                            <span className="ses-work-title">{w.title}</span>
                          </div>
                          <WorkProgress backend={backend} id={w.id} />
                        </li>
                      ))}
                    </ul>
                  </>
                )}
              </>
            )}
          </section>

          {/* 3. Samenwerking tussen agents (Teambord) */}
          {boardEntries.length > 0 && (
            <section className="ses-section" aria-label="Samenwerking tussen agents">
              <div className="ses-section-head">
                <span className="ses-section-title">
                  <Layers size={13} aria-hidden /> Samenwerking (Teambord)
                </span>
              </div>
              <ul className="ses-board-list">
                {boardEntries.map((entry) => (
                  <li key={entry.id} className="ses-board-item">
                    <div className="ses-board-meta">
                      <strong>{entry.author}</strong>
                      <span className={`badge ${entry.kind === "resultaat" ? "ok" : "muted"}`}>
                        {entry.kind}
                      </span>
                      {entry.verified && (
                        <span className="ses-verified" title="Gecontroleerd">
                          <CheckCircle2 size={12} aria-hidden />
                        </span>
                      )}
                      <span className="muted ses-time">{formatDateTime(entry.updated_at)}</span>
                    </div>
                    <div className="ses-board-key">{entry.key}</div>
                    <p className="muted small-text ses-board-text">
                      {entry.content.length > 160 ? `${entry.content.slice(0, 160)}…` : entry.content}
                    </p>
                  </li>
                ))}
              </ul>
            </section>
          )}

          {/* 4. Belangrijke signalen (alleen zichtbaar als er echt iets speelt) */}
          {hasSignals && (
            <section className="ses-section" aria-label="Belangrijke signalen">
              <div className="ses-section-head">
                <span className="ses-section-title">
                  <AlertTriangle size={13} aria-hidden /> Belangrijke signalen
                </span>
              </div>
              <div className="ses-signals">
                {stop?.active && (
                  <div className="ses-signal danger">
                    <strong>Noodstop staat aan</strong>
                    <span className="small-text">
                      {stop.reason ? `Reden: ${stop.reason}` : "Alle agents zijn gepauzeerd."}
                    </span>
                  </div>
                )}
                {stalledList.slice(0, 3).map((s) => (
                  <div key={s.item_id} className="ses-signal warn">
                    <strong>
                      {s.agent_name} loopt vast ({s.minutes} min)
                    </strong>
                    <span className="small-text">
                      {s.title} — {s.reason}
                    </span>
                    <button type="button" className="ses-link" onClick={() => navigate("tasks")}>
                      Bekijk bij Opdrachten
                    </button>
                  </div>
                ))}
                {restockList.length > 0 && (
                  <div className="ses-signal info">
                    <strong>
                      {restockList.length === 1
                        ? "1 product bijna op"
                        : `${restockList.length} producten bijna op`}
                    </strong>
                    <span className="small-text">
                      {restockList
                        .slice(0, 2)
                        .map((r) => `${r.name} (${r.stock} op voorraad)`)
                        .join(" · ")}
                    </span>
                    <button type="button" className="ses-link" onClick={() => navigate("webshop")}>
                      Open Webshop
                    </button>
                  </div>
                )}
              </div>
            </section>
          )}
        </div>
      )}

      {tab === "resultaten" && (
        <div className="ses-panel-body" role="tabpanel" aria-label="Resultaten en automatisering">
          {autoMsg && (
            <div className={`ses-banner ${autoMsg.ok ? "ok" : "error"}`} role="status">
              <span>{autoMsg.text}</span>
              {autoMsg.ok && (
                <button type="button" className="ses-link" onClick={() => navigate("automations")}>
                  Open Automatiseringen
                </button>
              )}
            </div>
          )}

          {/* 5 & 6. Concrete resultaten + 1-klik omzetten naar automatisering */}
          <section className="ses-section" aria-label="Opgeleverde resultaten">
            <div className="ses-section-head">
              <span className="ses-section-title">
                <FileText size={13} aria-hidden /> Opgeleverd in dit gesprek
              </span>
            </div>
            {completedSessionItems.length === 0 ? (
              <p className="muted small-text">
                Zodra een agent een opdracht in dit gesprek afrondt, verschijnt het resultaat hier — met een knop om het automatisch te laten herhalen.
              </p>
            ) : (
              <ul className="ses-result-list">
                {completedSessionItems.map((w) => (
                  <li key={w.id} className="ses-result-card">
                    <div className="ses-result-head">
                      <span className="ses-work-who">{w.agent_name}</span>
                      <span className="muted ses-time">{formatDateTime(w.updated_at)}</span>
                    </div>
                    <div className="ses-result-title">{w.title}</div>
                    {w.result && (
                      <p className="muted small-text ses-result-preview">{reportPreview(w.result, 160)}</p>
                    )}
                    <div className="ses-result-actions">
                      {w.result && (
                        <>
                          <button
                            type="button"
                            className="btn ghost small"
                            onClick={() =>
                              setReader({
                                title: w.title || extractReportTitle(w.result!),
                                subtitle: `Gemaakt door ${w.agent_name}`,
                                content: w.result!,
                              })
                            }
                          >
                            <Maximize2 size={12} aria-hidden /> Lezen
                          </button>
                          <button type="button" className="btn ghost small" onClick={() => void copyResult(w)}>
                            {copiedId === w.id ? (
                              <>
                                <ClipboardCheck size={12} aria-hidden /> Gekopieerd
                              </>
                            ) : (
                              <>
                                <Copy size={12} aria-hidden /> Kopiëren
                              </>
                            )}
                          </button>
                        </>
                      )}
                      <button
                        type="button"
                        className="btn small"
                        onClick={() => {
                          setAutoMsg(null);
                          setAutoDraft({
                            key: `work-${w.id}`,
                            title: w.title,
                            instruction: w.description || w.title,
                            agentId: w.agent_id,
                            kind: "werkdagen",
                            time: "08:30",
                          });
                        }}
                      >
                        <CalendarClock size={12} aria-hidden /> Herhaal dit automatisch
                      </button>
                    </div>
                  </li>
                ))}
              </ul>
            )}

            {/* Inline bevestiging voor 1-klik automatisering */}
            {autoDraft && (
              <div className="ses-auto-box" role="region" aria-label="Automatisering inplannen">
                <div className="ses-auto-head">
                  <strong>
                    <Sparkles size={13} aria-hidden /> Terugkerende automatisering
                  </strong>
                  <button
                    type="button"
                    className="icon-btn small"
                    aria-label="Sluiten"
                    onClick={() => setAutoDraft(null)}
                  >
                    <X size={13} aria-hidden />
                  </button>
                </div>
                <label className="ses-field">
                  <span>Naam</span>
                  <input
                    value={autoDraft.title}
                    onChange={(e) => setAutoDraft({ ...autoDraft, title: e.target.value })}
                  />
                </label>
                <div className="ses-field-row">
                  <label className="ses-field">
                    <span>Wanneer</span>
                    <select
                      aria-label="Frequentie"
                      value={autoDraft.kind}
                      onChange={(e) => setAutoDraft({ ...autoDraft, kind: e.target.value as ScheduleKind })}
                    >
                      <option value="werkdagen">Elke werkdag</option>
                      <option value="dagelijks">Elke dag</option>
                      <option value="wekelijks">Wekelijks (maandag)</option>
                    </select>
                  </label>
                  <label className="ses-field">
                    <span>Tijd</span>
                    <input
                      type="time"
                      aria-label="Tijdstip"
                      value={autoDraft.time}
                      onChange={(e) => setAutoDraft({ ...autoDraft, time: e.target.value })}
                    />
                  </label>
                </div>
                <p className="muted small-text">
                  Wordt pas actief nadat je op Inplannen klikt. Acties met geld of externe wijzigingen vragen altijd eerst goedkeuring.
                </p>
                <div className="ses-approval-actions">
                  <button
                    type="button"
                    className="btn primary small"
                    disabled={autoBusy}
                    onClick={() => void saveAutomation()}
                  >
                    <Check size={13} aria-hidden /> {autoBusy ? "Bezig…" : "Inplannen"}
                  </button>
                  <button type="button" className="btn ghost small" onClick={() => setAutoDraft(null)}>
                    Annuleren
                  </button>
                </div>
              </div>
            )}
          </section>

          {/* B393: Proactieve voorstellen voor terugkerende taken uit planner.rs (B391), pas geladen als Resultaten open is */}
          <SessionAutomationSuggestions
            onPlan={(s) => {
              setAutoMsg(null);
              setAutoDraft({
                key: `sug-${s.key}`,
                title: s.title,
                instruction: s.instruction,
                agentId: s.agent_id,
                kind: s.schedule.kind === "dagelijks" || s.schedule.kind === "wekelijks" || s.schedule.kind === "werkdagen" ? s.schedule.kind : "werkdagen",
                time: s.schedule.time || "08:30",
                days: s.schedule.days,
              });
            }}
          />

          {/* Gemaakte beelden */}
          {images.length > 0 && (
            <section className="ses-section" aria-label="Gemaakte beelden">
              <div className="ses-section-head">
                <span className="ses-section-title">
                  <ImageIcon size={13} aria-hidden /> Beelden ({images.length})
                </span>
              </div>
              <ul className="ses-simple-list">
                {images.map((img) => (
                  <li key={img.job_id} className="ses-simple-item">
                    <strong>{img.prompt.slice(0, 70)}</strong>
                    <span className="muted small-text">
                      {img.state}
                      {img.outputs.length > 0 ? ` · ${img.outputs.length} bestand(en)` : ""}
                    </span>
                  </li>
                ))}
              </ul>
            </section>
          )}

          {/* Bijlagen */}
          {attachments.length > 0 && (
            <section className="ses-section" aria-label="Bestanden in dit gesprek">
              <div className="ses-section-head">
                <span className="ses-section-title">
                  <Paperclip size={13} aria-hidden /> Bestanden ({attachments.length})
                </span>
              </div>
              <ul className="ses-simple-list">
                {attachments.map((att) => (
                  <li key={att.id} className="ses-simple-item">
                    <strong>{att.name}</strong>
                    <span className="muted small-text">
                      {att.kind} · {att.chars.toLocaleString("nl-NL")} tekens
                      {att.truncated ? " (ingekort)" : ""}
                    </span>
                  </li>
                ))}
              </ul>
            </section>
          )}

          {/* Links uit antwoorden */}
          {links.length > 0 && (
            <section className="ses-section" aria-label="Links uit dit gesprek">
              <div className="ses-section-head">
                <span className="ses-section-title">
                  <Link2 size={13} aria-hidden /> Links ({links.length})
                </span>
              </div>
              <ul className="ses-simple-list">
                {links.map((url) => (
                  <li key={url} className="ses-simple-item">
                    <span className="ses-ext-link">
                      <ExternalLink size={12} aria-hidden />
                      <ChatLink url={url}>{url.replace(/^https:\/\//, "")}</ChatLink>
                    </span>
                  </li>
                ))}
              </ul>
            </section>
          )}
        </div>
      )}

      {tab === "context" && (
        <SessionContextTab
          view={view}
          agentId={agentId}
          agentLabel={agentLabel}
          attachments={attachments}
          sessionCostSummary={sessionCostSummary}
        />
      )}

      {reader && (
        <ReportReaderModal
          title={reader.title}
          subtitle={reader.subtitle}
          content={reader.content}
          backend={backend}
          onClose={() => setReader(null)}
        />
      )}
    </aside>
  );
}

/** B393: Laadt proactieve voorstellen voor terugkerende taken (B391) pas zodra het tabblad Resultaten open is. */
function SessionAutomationSuggestions({ onPlan }: { onPlan: (s: WorkflowSuggestion) => void }) {
  const { backend, navigate } = useApp();
  const suggestions = usePolled(useCallback(() => backend.automationSuggestions(), [backend]), 30000);
  const [busyKey, setBusyKey] = useState<string | null>(null);
  const list = suggestions.data ?? [];
  if (list.length === 0) return null;

  const dismiss = async (key: string) => {
    setBusyKey(key);
    try {
      await backend.automationSuggestionDismiss(key);
      await suggestions.reload();
    } finally {
      setBusyKey(null);
    }
  };

  return (
    <section className="ses-section" aria-label="Voorstellen om te automatiseren">
      <div className="ses-section-head">
        <span className="ses-section-title">
          <Sparkles size={13} aria-hidden /> Voorstel om te automatiseren ({list.length})
        </span>
        <button type="button" className="ses-link" onClick={() => navigate("automations")}>
          Alles
        </button>
      </div>
      <ul className="ses-result-list">
        {list.slice(0, 4).map((s) => (
          <li key={s.key} className="ses-result-card">
            <div className="ses-result-head">
              <span className="ses-work-who">{s.agent_name}</span>
              <span className="muted ses-time">{s.count}× / {s.window_days}d</span>
            </div>
            <div className="ses-result-title">{s.title}</div>
            <p className="muted small-text ses-result-preview">
              {s.reason} · {s.schedule_label}
            </p>
            <div className="ses-result-actions">
              <button
                type="button"
                className="btn small"
                aria-label={`Voorstel inplannen: ${s.title}`}
                onClick={() => onPlan(s)}
              >
                <CalendarClock size={12} aria-hidden /> Inplannen
              </button>
              <button
                type="button"
                className="btn ghost small"
                disabled={busyKey === s.key}
                aria-label={`Voorstel negeren: ${s.title}`}
                onClick={() => void dismiss(s.key)}
              >
                <X size={12} aria-hidden /> Negeren
              </button>
            </div>
          </li>
        ))}
      </ul>
    </section>
  );
}

/** Laadt Context-data (voorkeuren, winkels, koppelingen, AI-verbruik) pas wanneer het tabblad Context open is. */
function SessionContextTab({
  view,
  agentId,
  agentLabel,
  attachments,
  sessionCostSummary,
}: {
  view: AssistantView | null;
  agentId: string;
  agentLabel: string;
  attachments: NonNullable<AssistantView["attachments"]>;
  sessionCostSummary: { measured: number; input: number; output: number; knownMc: number; unknownCount: number };
}) {
  const { backend, settings, navigate } = useApp();
  const [prefOpen, setPrefOpen] = useState(false);
  const [prefProject, setPrefProject] = useState("Algemeen");
  const [prefTitle, setPrefTitle] = useState("");
  const [prefContent, setPrefContent] = useState("");
  const [prefBusy, setPrefBusy] = useState(false);
  const [prefMsg, setPrefMsg] = useState<{ ok: boolean; text: string } | null>(null);

  const memories = usePolled(useCallback(() => backend.memoryList(null), [backend]), 15000);
  const shopCtx = usePolled(useCallback(() => backend.shopContext(), [backend]), 30000);
  const capabilities = usePolled(useCallback(() => backend.ariaCapabilities(), [backend]), 30000);
  const usageToday = usePolled(useCallback(() => backend.aiUsageByModel("vandaag"), [backend]), 20000);

  const preferences: Memory[] = useMemo(
    () => (memories.data ?? []).filter((m) => m.kind === "voorkeur"),
    [memories.data],
  );
  const connectedShops = useMemo(
    () => ((shopCtx.data as ShopContext | undefined)?.shops ?? []).filter((s) => s.connected),
    [shopCtx.data],
  );
  const connectedApps: AriaCapability[] = useMemo(
    () =>
      (capabilities.data ?? []).filter(
        (c) => c.status === "verbonden" || c.status === "sleutel_aanwezig",
      ),
    [capabilities.data],
  );

  const activeProvider = view?.conversation.model_provider || settings?.ai_provider || "ollama";
  const activeModel = view?.conversation.model_name || settings?.ai_model || "standaardmodel";
  const isLocalFree = activeProvider === "ollama";
  const todayUsage: AiModelUsage[] = usageToday.data ?? [];

  const savePreference = async (e: React.FormEvent) => {
    e.preventDefault();
    const title = prefTitle.trim();
    const content = prefContent.trim();
    if (!title || !content) return;
    if (SECRET_PATTERN.test(title) || SECRET_PATTERN.test(content)) {
      setPrefMsg({ ok: false, text: "Geen wachtwoorden, tokens of API-sleutels in voorkeuren zetten. Bewaar die veilig bij Koppelingen." });
      return;
    }
    setPrefBusy(true);
    setPrefMsg(null);
    try {
      const saved = await backend.connectorPreferenceSave(prefProject.trim() || "Algemeen", title, content);
      setPrefTitle("");
      setPrefContent("");
      setPrefOpen(false);
      setPrefMsg({ ok: true, text: `Voorkeur opgeslagen (${saved.project}): ${saved.title}` });
      await memories.reload();
    } catch (err) {
      setPrefMsg({ ok: false, text: errorText(err) });
    } finally {
      setPrefBusy(false);
    }
  };

  const removePreference = async (id: number) => {
    try {
      await backend.memoryDelete(id);
      await memories.reload();
    } catch (err) {
      setPrefMsg({ ok: false, text: errorText(err) });
    }
  };

  const approvePreference = async (id: number) => {
    try {
      await backend.memoryApprove(id);
      await memories.reload();
    } catch (err) {
      setPrefMsg({ ok: false, text: errorText(err) });
    }
  };

  return (
    <div className="ses-panel-body" role="tabpanel" aria-label="Actieve context en kosten">
      {/* 7a. Bijlagen & actieve koppelingen */}
      <section className="ses-section" aria-label="Wat ARIA nu meeneemt">
        <div className="ses-section-head">
          <span className="ses-section-title">
            <Store size={13} aria-hidden /> Wat {agentLabel} meeneemt
          </span>
          <button type="button" className="ses-link" onClick={() => navigate("apps")}>
            Koppelingen
          </button>
        </div>

        {attachments.length > 0 && (
          <div className="ses-ctx-group">
            <div className="ses-subhead">Bijlagen in dit gesprek</div>
            <div className="ses-chips">
              {attachments.map((a) => (
                <span key={a.id} className="ses-chip">
                  <Paperclip size={11} aria-hidden /> {a.name}
                </span>
              ))}
            </div>
          </div>
        )}

        <div className="ses-ctx-group">
          <div className="ses-subhead">Gekoppelde winkels & apps</div>
          {connectedShops.length === 0 && connectedApps.length === 0 ? (
            <p className="muted small-text">
              Nog geen actieve koppelingen gevonden. Koppel je winkel of e-mail bij Koppelingen om bredere context mee te geven.
            </p>
          ) : (
            <div className="ses-chips">
              {connectedShops.map((s) => (
                <span key={`shop-${s.platform}`} className="ses-chip ok">
                  {s.name}
                  {s.products !== null ? ` (${s.products})` : ""}
                </span>
              ))}
              {connectedApps.slice(0, 6).map((c) => (
                <span key={`cap-${c.id}`} className="ses-chip">
                  {c.name}
                </span>
              ))}
            </div>
          )}
        </div>
      </section>

      {/* 7b. Opgeslagen voorkeuren per koppeling */}
      <section className="ses-section" aria-label="Voorkeuren en afspraken">
        <div className="ses-section-head">
          <span className="ses-section-title">
            <Sparkles size={13} aria-hidden /> Voorkeuren ({preferences.length})
          </span>
          <button
            type="button"
            className="ses-link"
            onClick={() => {
              setPrefOpen((o) => !o);
              setPrefMsg(null);
            }}
          >
            <Plus size={12} aria-hidden /> Toevoegen
          </button>
        </div>
        {prefMsg && (
          <p className={prefMsg.ok ? "ok-text small-text" : "error-text small-text"} role="status">
            {prefMsg.text}
          </p>
        )}
        {prefOpen && (
          <form className="ses-auto-box" onSubmit={savePreference}>
            <label className="ses-field">
              <span>Koppeling of onderwerp</span>
              <input
                aria-label="Koppeling of onderwerp"
                placeholder="Bijv. Shopify, E-mail, Facturen"
                value={prefProject}
                onChange={(e) => setPrefProject(e.target.value)}
              />
            </label>
            <label className="ses-field">
              <span>Korte titel</span>
              <input
                aria-label="Titel van voorkeur"
                placeholder="Bijv. Toon voor klantmails"
                value={prefTitle}
                onChange={(e) => setPrefTitle(e.target.value)}
                required
              />
            </label>
            <label className="ses-field">
              <span>Voorkeur</span>
              <textarea
                aria-label="Inhoud van voorkeur"
                rows={2}
                placeholder="Bijv. Altijd Nederlands, kort en vriendelijk"
                value={prefContent}
                onChange={(e) => setPrefContent(e.target.value)}
                required
              />
            </label>
            <div className="ses-approval-actions">
              <button type="submit" className="btn primary small" disabled={prefBusy}>
                <Check size={13} aria-hidden /> Opslaan
              </button>
              <button type="button" className="btn ghost small" onClick={() => setPrefOpen(false)}>
                Annuleren
              </button>
            </div>
          </form>
        )}
        {preferences.length === 0 ? (
          <p className="muted small-text">
            Nog geen voorkeuren opgeslagen. Voeg voorkeuren per koppeling toe (nooit wachtwoorden of sleutels) zodat ARIA en je agents ze automatisch meenemen.
          </p>
        ) : (
          <ul className="ses-pref-list">
            {preferences.map((m) => (
              <li key={m.id} className="ses-pref-item">
                <div className="ses-pref-head">
                  <strong>{m.title}</strong>
                  {m.project && <span className="ses-chip small">{m.project}</span>}
                </div>
                {m.content && m.content.trim() !== m.title.trim() && (
                  <p className="muted small-text">{m.content}</p>
                )}
                <div className="ses-pref-actions">
                  {!m.approved && (
                    <button
                      type="button"
                      className="btn primary small"
                      onClick={() => void approvePreference(m.id)}
                    >
                      <Check size={12} aria-hidden /> Goedkeuren
                    </button>
                  )}
                  <button
                    type="button"
                    className="btn ghost small"
                    aria-label={`Voorkeur verwijderen: ${m.title}`}
                    onClick={() => void removePreference(m.id)}
                  >
                    <Trash2 size={12} aria-hidden /> Verwijderen
                  </button>
                </div>
              </li>
            ))}
          </ul>
        )}
      </section>

      {/* 8. AI-model & echte kosten van deze sessie */}
      <section className="ses-section" aria-label="AI-model en kosten">
        <div className="ses-section-head">
          <span className="ses-section-title">
            <Cpu size={13} aria-hidden /> AI-model & kosten
          </span>
          <button type="button" className="ses-link" onClick={() => navigate("aiconnect")}>
            AI kiezen
          </button>
        </div>
        <div className="ses-cost-card">
          <div className="ses-cost-row">
            <span className="muted small-text">Actief model ({agentId})</span>
            <strong>
              {activeProvider} · {activeModel}
            </strong>
          </div>
          <div className="ses-cost-row">
            <span className="muted small-text">Tarief</span>
            <span className={`badge ${isLocalFree ? "ok" : "warn"}`}>
              {isLocalFree ? "Gratis lokaal" : "Betaalde AI"}
            </span>
          </div>
          <div className="ses-cost-row">
            <span className="muted small-text">Gemeten in deze sessie</span>
            <strong>
              {sessionCostSummary.measured === 0
                ? isLocalFree
                  ? "€ 0,00 (lokaal)"
                  : "Nog geen gemeten aanroepen"
                : sessionCostSummary.unknownCount > 0 && !isLocalFree
                  ? `${(sessionCostSummary.input + sessionCostSummary.output).toLocaleString("nl-NL")} tokens · prijs onbekend`
                  : `${(sessionCostSummary.input + sessionCostSummary.output).toLocaleString("nl-NL")} tokens · ${formatMillicents(sessionCostSummary.knownMc, activeProvider)}`}
            </strong>
          </div>
          {todayUsage.length > 0 && (
            <div className="ses-cost-today">
              <div className="ses-subhead">Vandaag gemeten (alle agents)</div>
              <ul className="ses-simple-list">
                {todayUsage.slice(0, 4).map((u) => (
                  <li key={`${u.provider}-${u.model}`} className="ses-cost-usage-row">
                    <span>
                      {u.provider} · {u.model} ({u.aanroepen}×)
                    </span>
                    <strong>
                      {u.onbekende_kosten > 0 && u.provider !== "ollama"
                        ? "prijs onbekend"
                        : formatMillicents(u.kosten_millicents, u.provider)}
                    </strong>
                  </li>
                ))}
              </ul>
            </div>
          )}
        </div>
      </section>
    </div>
  );
}
