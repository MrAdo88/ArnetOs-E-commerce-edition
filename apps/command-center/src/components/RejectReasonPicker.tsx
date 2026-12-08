import { useState } from "react";
import { useT } from "../i18n";
import { REJECT_NOTE_MAX, REJECT_REASONS, type RejectReason } from "../lib/types";

export interface RejectReasonPickerProps {
  /** Afwijzen met (of zonder) reden. `note` alleen bij "anders". */
  onReject: (reason: RejectReason | null, note: string | null) => void;
  /** Toch niet afwijzen: terug naar de knoppen. */
  onCancel: () => void;
  busy?: boolean;
}

/**
 * ARIA leert van afwijzen: na "Afwijzen" kiest de gebruiker met één tik een reden, of slaat over. Eén keuze wijst
 * meteen af; alleen "Anders…" vraagt eerst een korte toelichting (max. 120 tekens; de kern weigert sleutels en
 * wachtwoorden). Bij herhaling van dezelfde reden stelt ARNET één herinnering voor die agent voor.
 */
export function RejectReasonPicker({ onReject, onCancel, busy = false }: RejectReasonPickerProps) {
  const { t } = useT();
  const [other, setOther] = useState(false);
  const [note, setNote] = useState("");
  return (
    <div className="reject-picker" role="group" aria-label={t("reject.question")}>
      <p className="reject-picker-q">{t("reject.question")}</p>
      {!other ? (
        <div className="reject-picker-chips">
          {REJECT_REASONS.filter((r) => r !== "anders").map((r) => (
            <button key={r} type="button" className="btn ghost small" disabled={busy} onClick={() => onReject(r, null)}>
              {t(`reject.reason.${r}`)}
            </button>
          ))}
          <button type="button" className="btn ghost small" disabled={busy} onClick={() => setOther(true)}>
            {t("reject.reason.anders")}
          </button>
        </div>
      ) : (
        <form
          className="reject-picker-other"
          onSubmit={(e) => {
            e.preventDefault();
            onReject("anders", note.trim() || null);
          }}
        >
          <input
            type="text"
            value={note}
            maxLength={REJECT_NOTE_MAX}
            placeholder={t("reject.notePlaceholder")}
            aria-label={t("reject.noteLabel")}
            autoFocus
            onChange={(e) => setNote(e.target.value)}
          />
          <button type="submit" className="btn ghost danger-soft small" disabled={busy}>
            {t("reject.confirm")}
          </button>
        </form>
      )}
      <div className="reject-picker-foot">
        <button type="button" className="ses-link" disabled={busy} onClick={() => onReject(null, null)}>
          {t("reject.skip")}
        </button>
        <button type="button" className="ses-link" disabled={busy} onClick={onCancel}>
          {t("reject.cancel")}
        </button>
      </div>
      <p className="muted small-text">{t("reject.hint")}</p>
    </div>
  );
}

/**
 * Na de afwijzing die een patroon afmaakte: ARIA stelt een herinnering voor (kern-uitkomst `memory_proposal`).
 * Er wordt niets gebruikt voordat de gebruiker het voorstel bij Geheugen goedkeurt.
 */
export function MemoryProposalNotice({ onOpen, onClose }: { onOpen: () => void; onClose?: () => void }) {
  const { t } = useT();
  return (
    <div className="reject-proposal" role="status">
      <span>{t("reject.proposed")}</span>
      <button type="button" className="btn ghost small" onClick={onOpen}>
        {t("reject.openMemory")}
      </button>
      {onClose && (
        <button type="button" className="ses-link" onClick={onClose}>
          {t("common.close")}
        </button>
      )}
    </div>
  );
}
