import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { AlertTriangle, Check, Clock, Hand, ShieldAlert, X } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { formatCents, formatDateTime } from "../lib/format";
import { useT } from "../i18n";
import type { RejectReason } from "../lib/types";
import { ConceptReviewNote } from "./ConceptReview";
import { MemoryProposalNotice, RejectReasonPicker } from "./RejectReasonPicker";

export interface ApprovalPopupProps {
  /** Onderdruk automatische popup wanneer een andere modal (Onboarding of Startscherm) open staat. */
  suppressed?: boolean;
  /** Handmatig gevraagde goedkeuring (bijv. vanuit de rechterkolom van het ARIA-gesprek). */
  requestedId: number | null;
  onClearRequest: () => void;
}

/**
 * B390: Directe scherm-popup zodra een goedkeuring op de gebruiker wacht.
 * - Echte goedkeuringen (demo === false) en nieuw binnengekomen goedkeuringen verschijnen direct op het scherm.
 * - "Later bekijken" (of Escape) verbergt alleen deze popup voor nu; er wordt niets beslist en de goedkeuring blijft
 *   zichtbaar in de rechterkolom van het ARIA-gesprek en bij Goedkeuringen.
 * - Nooit automatisch goedkeuren; elke beslissing loopt via backend.decideApproval (één brein, B208).
 */
export function ApprovalPopup({ suppressed = false, requestedId, onClearRequest }: ApprovalPopupProps) {
  const { backend, page, stop, navigate, onChange, waitingApprovals, pendingApprovals } = useApp();
  const [snoozed, setSnoozed] = useState<Set<number>>(() => new Set());
  const [busyId, setBusyId] = useState<number | null>(null);
  const [feedback, setFeedback] = useState<{ ok: boolean; text: string } | null>(null);
  // ARIA leert van afwijzen: voor welke goedkeuring de keuze van een reden open staat.
  const [rejecting, setRejecting] = useState<number | null>(null);
  // Na de afwijzing die een patroon afmaakte: melding dat ARIA iets voorstelt te onthouden (blijft staan na de popup).
  const [proposal, setProposal] = useState(false);
  const { t } = useT();

  // Welke voorbeeld-goedkeuringen (demo: true) al bij opstarten bestonden, zodat demo-opstart rustig blijft.
  const initialDemoIdsRef = useRef<Set<number> | null>(null);
  if (initialDemoIdsRef.current === null && pendingApprovals !== null) {
    initialDemoIdsRef.current = new Set(waitingApprovals.filter((a) => a.demo).map((a) => a.id));
  }

  const waiting = waitingApprovals;

  // Wanneer de gebruiker expliciet een specifieke goedkeuring opent, haal die uit snoozed.
  useEffect(() => {
    if (requestedId === null) return;
    setSnoozed((prev) => {
      if (!prev.has(requestedId)) return prev;
      const next = new Set(prev);
      next.delete(requestedId);
      return next;
    });
    setFeedback(null);
  }, [requestedId]);

  // Welke goedkeuringen moeten in de popup getoond worden?
  const queue = useMemo(() => {
    if (requestedId !== null) {
      const exact = waiting.find((a) => a.id === requestedId);
      if (exact) {
        const rest = waiting.filter((a) => a.id !== requestedId && !snoozed.has(a.id));
        return [exact, ...rest];
      }
    }
    if (suppressed || page === "approvals") return [];
    if (initialDemoIdsRef.current === null) return [];
    const bootDemo = initialDemoIdsRef.current;
    return waiting.filter((a) => {
      if (snoozed.has(a.id)) return false;
      // Echte goedkeuringen (demo: false) altijd tonen; demo-goedkeuringen alleen als ze nieuw tijdens de sessie aankomen.
      if (a.demo && bootDemo.has(a.id)) return false;
      return true;
    });
  }, [waiting, requestedId, snoozed, suppressed, page]);

  const active = queue[0] ?? null;

  const snoozeOne = useCallback(
    (id: number) => {
      setSnoozed((prev) => {
        const next = new Set(prev);
        next.add(id);
        return next;
      });
      setFeedback(null);
      if (requestedId === id) onClearRequest();
    },
    [requestedId, onClearRequest],
  );

  // Escape = Later bekijken (nooit per ongeluk goedkeuren of afwijzen).
  useEffect(() => {
    if (!active) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.preventDefault();
        snoozeOne(active.id);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [active, snoozeOne]);

  const openMemory = () => {
    setProposal(false);
    navigate("settings", "geheugen");
  };

  if (!active) {
    return proposal ? (
      <div className="approval-popup-toast">
        <MemoryProposalNotice onOpen={openMemory} onClose={() => setProposal(false)} />
      </div>
    ) : null;
  }

  const decide = async (approve: boolean, reason: RejectReason | null = null, note: string | null = null, onlyStep = false) => {
    setBusyId(active.id);
    setFeedback(null);
    try {
      const res = approve ? await (onlyStep ? backend.decideApproval(active.id, true, null, null, true) : backend.decideApproval(active.id, true)) : await backend.decideApproval(active.id, false, reason, note);
      setRejecting(null);
      if (res.memory_proposal) setProposal(true);
      if (res.status === "geblokkeerd") {
        setFeedback({ ok: false, text: `Geblokkeerd: ${res.reason ?? "harde limiet"}` });
      } else if (approve) {
        setFeedback({ ok: true, text: `Goedgekeurd: ${active.title}` });
      } else {
        setFeedback({
          ok: true,
          text: reason ? t("reject.doneReason", { reason: t(`reject.reason.${reason}`), title: active.title }) : t("reject.done", { title: active.title }),
        });
      }
      if (requestedId === active.id) onClearRequest();
      onChange();
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    } finally {
      setBusyId(null);
    }
  };

  const isBusy = busyId === active.id;

  return (
    <div
      className="approval-popup-backdrop"
      onClick={() => snoozeOne(active.id)}
      data-testid="approval-popup-backdrop"
    >
      <div
        className="approval-popup"
        role="dialog"
        aria-modal="true"
        aria-label="Directe goedkeuring gevraagd"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="approval-popup-head">
          <div className="approval-popup-badge">
            <Hand size={15} aria-hidden />
            <span>Goedkeuring gevraagd</span>
            {queue.length > 1 && <span className="approval-popup-count">1 van {queue.length}</span>}
          </div>
          <button
            type="button"
            className="icon-btn small"
            aria-label="Popup sluiten"
            title="Sluiten (blijft openstaan bij Goedkeuringen)"
            onClick={() => snoozeOne(active.id)}
          >
            <X size={16} aria-hidden />
          </button>
        </div>

        <div className="approval-popup-meta">
          <strong>{active.agent_name}</strong>
          <span className="muted">· {formatDateTime(active.created_at)}</span>
          {active.demo && <span className="badge demo">Voorbeeld (demo)</span>}
        </div>

        <h2 className="approval-popup-title">{active.title}</h2>

        {active.amount_cents !== null && (
          <div className="approval-popup-amount">
            <ShieldAlert size={15} aria-hidden />
            <span>
              {active.kind === "uitgave" ? "Uitgave" : "Bedrag"}: <strong>{formatCents(active.amount_cents)}</strong>
              {active.platform_label ? ` · ${active.platform_label}` : ""}
            </span>
          </div>
        )}

        {active.detail && <p className="approval-popup-detail pre-line">{active.detail}</p>}
        <ConceptReviewNote key={active.id} approval={active} />

        {active.demo && (
          <p className="muted small-text">
            Voorbeeld uit de demo-modus: er gebeurt niets echt en het telt niet mee voor echte uitgaven.
          </p>
        )}

        {stop?.active && (
          <div className="approval-popup-warn" role="note">
            <AlertTriangle size={14} aria-hidden />
            <span>De noodstop staat aan: wat je nu goedkeurt, wordt pas uitgevoerd nadat je hervat.</span>
          </div>
        )}

        {feedback && (
          <p className={feedback.ok ? "ok-text small-text" : "error-text small-text"} role="status">
            {feedback.text}
          </p>
        )}

        {proposal && <MemoryProposalNotice onOpen={openMemory} />}

        {rejecting === active.id ? (
          <RejectReasonPicker
            busy={isBusy}
            onReject={(reason, note) => void decide(false, reason, note)}
            onCancel={() => setRejecting(null)}
          />
        ) : (
          <div className="approval-popup-actions">
            <button
              type="button"
              className="btn primary"
              disabled={isBusy}
              onClick={() => void decide(true)}
            >
              <Check size={16} aria-hidden /> {active.hele_opdracht ? t("approval.wholeTask") : "Goedkeuren"}
            </button>
            {active.hele_opdracht && (
              <button type="button" className="btn ghost" disabled={isBusy} onClick={() => void decide(true, null, null, true)}>
                {t("approval.onlyStep")}
              </button>
            )}
            <button
              type="button"
              className="btn ghost danger-soft"
              disabled={isBusy}
              onClick={() => setRejecting(active.id)}
            >
              <X size={16} aria-hidden /> Afwijzen
            </button>
            <button
              type="button"
              className="btn ghost"
              disabled={isBusy}
              onClick={() => snoozeOne(active.id)}
            >
              <Clock size={15} aria-hidden /> Later bekijken
            </button>
          </div>
        )}

        <div className="approval-popup-foot">
          <button
            type="button"
            className="ses-link"
            onClick={() => {
              snoozeOne(active.id);
              navigate("approvals");
            }}
          >
            Alle goedkeuringen bekijken
          </button>
        </div>
      </div>
    </div>
  );
}
