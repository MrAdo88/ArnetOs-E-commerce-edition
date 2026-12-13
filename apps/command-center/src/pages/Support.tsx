import { useCallback, useEffect, useState } from "react";
import { RefreshCw, Send, ShieldCheck } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { formatDateTime } from "../lib/format";
import { usePolled } from "../lib/hooks";
import type { SupportMessage } from "../lib/types";

type Feedback = { ok: boolean; text: string } | null;

const STATUS: Record<SupportMessage["status"], { label: string; tone: string }> = {
  nieuw: { label: "Nieuw", tone: "planned" },
  concept: { label: "Concept klaar", tone: "planned" },
  wacht: { label: "Wacht op goedkeuring", tone: "planned" },
  beantwoord: { label: "Beantwoord", tone: "ok" },
  genegeerd: { label: "Genegeerd", tone: "off" },
  onzeker: { label: "Onzeker of verstuurd", tone: "warn" },
};

function Detail({ m, onDone }: { m: SupportMessage; onDone: () => void }) {
  const { backend, navigate, onChange } = useApp();
  const [text, setText] = useState(m.draft);
  const [feedback, setFeedback] = useState<Feedback>(null);
  const editable = m.status === "nieuw" || m.status === "concept";
  useEffect(() => setText(m.draft), [m.id, m.draft]);

  const run = async (action: () => Promise<unknown>, ok: string) => {
    try {
      await action();
      setFeedback({ ok: true, text: ok });
      onChange();
      onDone();
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    }
  };

  return (
    <div className="card">
      <div className="row between">
        <div>
          <strong>{m.subject}</strong>
          <span className="muted block">
            {m.from_name ? `${m.from_name} · ` : ""}
            {m.from_addr} · {formatDateTime(m.received_at)} · {m.category}
            {m.order_ref && ` · bestelling ${m.order_ref}`}
          </span>
        </div>
        <span className={`badge ${STATUS[m.status].tone}`}>{STATUS[m.status].label}</span>
      </div>
      <div className="mail-body">{m.body}</div>
      <label className="field">
        <span>
          Antwoord{" "}
          {m.draft_source && (
            <span className="muted">
              ({m.draft_source === "sjabloon" ? "vaste tekst" : m.draft_source === "gebruiker" ? "door jou aangepast" : `geschreven met ${m.draft_source.replace("ai:", "")}`})
            </span>
          )}
        </span>
        <textarea aria-label="Antwoord" rows={8} value={text} disabled={!editable} onChange={(e) => setText(e.target.value)} />
      </label>
      {m.error && <p className="error-text">{m.error}</p>}
      <div className="row">
        {editable && (
          <>
            <button className="btn primary" onClick={() => run(() => backend.supportRequestReply(m.id, text), "Goedkeuring gevraagd — keur het antwoord goed bij Goedkeuringen")}>
              <Send size={16} aria-hidden /> Versturen
            </button>
            <button className="btn ghost" onClick={() => run(() => backend.supportSaveDraft(m.id, text), "Concept opgeslagen")}>
              Concept opslaan
            </button>
            <button className="btn ghost" onClick={() => run(() => backend.supportIgnore(m.id), "Genegeerd")}>
              Negeren
            </button>
          </>
        )}
        {m.status === "onzeker" && (
          <>
            <button className="btn primary" onClick={() => run(() => backend.supportResolveUncertain(m.id, true), "Gemarkeerd als beantwoord")}>
              Wel aangekomen
            </button>
            <button className="btn ghost" onClick={() => run(() => backend.supportResolveUncertain(m.id, false), "Terug naar concept; je kunt opnieuw versturen")}>
              Niet aangekomen
            </button>
          </>
        )}
        {m.status === "wacht" && (
          <button className="link" onClick={() => navigate("approvals")}>
            Naar Goedkeuringen
          </button>
        )}
        {feedback && (
          <span className={feedback.ok ? "ok-text" : "error-text"} role="status">
            {feedback.text}
          </span>
        )}
      </div>
    </div>
  );
}

export function Support() {
  const { backend, navigate } = useApp();
  const list = usePolled(useCallback(() => backend.supportList(), [backend]), 10000);
  const status = usePolled(useCallback(() => backend.supportStatus(), [backend]), 30000);
  const [open, setOpen] = useState<number | null>(null);
  const [onlyAction, setOnlyAction] = useState(false);
  const [feedback, setFeedback] = useState<Feedback>(null);
  const [busy, setBusy] = useState(false);

  const checkNow = async () => {
    setBusy(true);
    setFeedback(null);
    try {
      const n = await backend.supportCheckNow();
      setFeedback({ ok: true, text: n ? `${n} nieuwe klantvraag/vragen` : "Geen nieuwe klantvragen" });
      await list.reload();
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };

  const allMessages = list.data ?? [];
  const uncertain = allMessages.filter((m) => m.status === "onzeker");
  const needsReview = allMessages.filter((m) => m.status === "nieuw" || m.status === "concept");
  const actionMessages = [...uncertain, ...needsReview];
  const visibleMessages = onlyAction && actionMessages.length > 0 ? actionMessages : allMessages;
  const actionDetails = [
    uncertain.length
      ? `${uncertain.length} met onzekere verzending (kijk eerst in je verzonden mail)`
      : null,
    needsReview.length
      ? `${needsReview.length} wachtend op controle`
      : null,
  ].filter(Boolean);
  const selected = allMessages.find((m) => m.id === open) ?? null;

  return (
    <div className="stack">
      <div className="row between">
        <p className="lead">
          <ShieldCheck size={16} aria-hidden className="inline-icon" /> De Klantenservice-agent <strong>leest</strong> je
          inbox (zonder iets te veranderen) en schrijft conceptantwoorden. Een antwoord gaat pas weg nadat jij het hebt{" "}
          <strong>goedgekeurd</strong>. Hij belooft nooit geld, korting of terugbetaling.
        </p>
        <button className="btn ghost" disabled={busy} onClick={checkNow}>
          <RefreshCw size={16} aria-hidden /> Nu ophalen
        </button>
      </div>

      {actionMessages.length > 0 && (
        <div className="card warning stack" role="status" aria-label="Klantvragen die aandacht vragen">
          <div className="row between wrap">
            <div>
              <strong>
                {actionMessages.length === 1
                  ? "1 klantvraag vraagt aandacht"
                  : `${actionMessages.length} klantvragen vragen aandacht`}
              </strong>
              <p className="muted">{actionDetails.join(" · ")}.</p>
            </div>
            <button type="button" className="btn ghost" onClick={() => setOnlyAction((v) => !v)}>
              {onlyAction ? "Alle klantvragen tonen" : "Alleen actie nodig tonen"}
            </button>
          </div>
        </div>
      )}

      {status.data && !status.data.configured && (
        <div className="card warning" role="note">
          <span>
            Klantenservice staat uit of de server voor inkomende e-mail ontbreekt.{" "}
            <button className="link" onClick={() => navigate("settings", "klantenservice")}>
              Instellen bij Instellingen
            </button>
          </span>
        </div>
      )}
      {status.data?.last_error && <div className="card warning">Laatste poging mislukt: {status.data.last_error}</div>}
      {feedback && (
        <p className={feedback.ok ? "ok-text" : "error-text"} role="status">
          {feedback.text}
        </p>
      )}

      {selected && <Detail m={selected} onDone={list.reload} />}

      <section>
        <h2 className="section-title">
          {onlyAction && actionMessages.length > 0 ? `Klantvragen die aandacht vragen (${actionMessages.length})` : "Klantvragen"}
        </h2>
        {allMessages.length ? (
          <table className="log-table">
            <thead>
              <tr>
                <th>Ontvangen</th>
                <th>Van</th>
                <th>Onderwerp</th>
                <th>Soort</th>
                <th>Status</th>
                <th />
              </tr>
            </thead>
            <tbody>
              {visibleMessages.map((m) => (
                <tr key={m.id} className={m.id === open ? "selected-row" : undefined}>
                  <td className="nowrap">{formatDateTime(m.received_at)}</td>
                  <td>{m.from_name || m.from_addr}</td>
                  <td>{m.subject}</td>
                  <td className="muted">{m.category}</td>
                  <td className="nowrap">
                    <span className={`badge ${STATUS[m.status].tone}`}>{STATUS[m.status].label}</span>
                  </td>
                  <td>
                    <button className="btn ghost small" aria-label={`Open ${m.subject}`} onClick={() => setOpen(m.id)}>
                      Openen
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        ) : (
          <div className="card empty">
            <p>Nog geen klantvragen.</p>
          </div>
        )}
      </section>
    </div>
  );
}
