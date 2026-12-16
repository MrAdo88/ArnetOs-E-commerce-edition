import { useCallback, useState } from "react";
import { Check, X } from "lucide-react";
import { useApp } from "../App";
import { ConceptReviewNote, ConceptReviewSetting } from "../components/ConceptReview";
import { MemoryProposalNotice, RejectReasonPicker } from "../components/RejectReasonPicker";
import { useT } from "../i18n";
import { errorText } from "../lib/api";
import { formatCents, formatDateTime } from "../lib/format";
import { usePolled } from "../lib/hooks";
import { APPROVAL_STATUS } from "../lib/labels";
import { CONCEPT_TITEL, type Approval, type Controle, type RejectReason } from "../lib/types";

function Amount({ a }: { a: Approval }) {
  if (a.amount_cents === null) return null;
  const what = a.kind === "uitgave" ? "Uitgave" : "Bedrag";
  return (
    <div className="card-note">
      {what}: <strong>{formatCents(a.amount_cents)}</strong>
      {a.platform_label && <> · {a.platform_label}</>}
    </div>
  );
}

/** B520: ARNET controleert een mailconcept zelf (vaste regels, geen AI) voordat jij beslist. Blokkeert nooit iets. */
function VasteControle({ n }: { n: Controle }) {
  const letOp = n.punten.filter((p) => !p.ok);
  const goed = n.punten.filter((p) => p.ok);
  return (
    <section className="card-note" aria-label="Vaste controle door ARNET">
      <strong>Vaste controle door ARNET</strong>{" "}
      {n.let_op === 0 ? (
        <span className="badge ok">Alles in orde</span>
      ) : (
        <span className="badge warn">{n.let_op === 1 ? "1 punt om op te letten" : `${n.let_op} punten om op te letten`}</span>
      )}
      {letOp.length > 0 && (
        <ul>
          {letOp.map((p) => (
            <li key={p.tekst} className="warn-text">
              {p.tekst}
            </li>
          ))}
        </ul>
      )}
      {goed.length > 0 && (
        <details>
          <summary>{goed.length === 1 ? "1 punt in orde" : `${goed.length} punten in orde`}</summary>
          <ul>
            {goed.map((p) => (
              <li key={p.tekst}>{p.tekst}</li>
            ))}
          </ul>
        </details>
      )}
      <span className="muted"> Er is niets aangepast; jij beslist.</span>
    </section>
  );
}

export function Approvals() {
  const { backend, stop, onChange, navigate } = useApp();
  const load = useCallback(() => backend.listApprovals(null, 100), [backend]);
  const { data, error, reload } = usePolled(load);
  const [busy, setBusy] = useState<number | null>(null);
  const [feedback, setFeedback] = useState<{ ok: boolean; text: string } | null>(null);
  // ARIA leert van afwijzen: bij welke goedkeuring de keuze van een reden open staat.
  const [rejecting, setRejecting] = useState<number | null>(null);
  const [proposal, setProposal] = useState(false);
  const [onlyMoney, setOnlyMoney] = useState(false);
  const [onlyBlockedHistory, setOnlyBlockedHistory] = useState(false);
  const { t } = useT();

  const decide = async (a: Approval, approve: boolean, reason: RejectReason | null = null, note: string | null = null) => {
    setBusy(a.id);
    setFeedback(null);
    setProposal(false);
    try {
      const result = approve ? await backend.decideApproval(a.id, true) : await backend.decideApproval(a.id, false, reason, note);
      setRejecting(null);
      setProposal(!!result.memory_proposal);
      setFeedback(
        result.status === "geblokkeerd"
          ? { ok: false, text: `Geblokkeerd: ${result.reason}` }
          : approve
            ? { ok: true, text: `Goedgekeurd: ${a.title}` }
            : reason
              ? { ok: true, text: t("reject.doneReason", { reason: t(`reject.reason.${reason}`), title: a.title }) }
              : { ok: true, text: t("reject.done", { title: a.title }) },
      );
      await reload();
      onChange();
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    } finally {
      setBusy(null);
    }
  };

  const waiting = data?.filter((a) => a.status === "wacht") ?? [];
  const history = data?.filter((a) => a.status !== "wacht") ?? [];
  const waitingMoney = waiting.filter((a) => a.amount_cents !== null);
  const waitingMoneyCents = waitingMoney.reduce((sum, a) => sum + (a.amount_cents ?? 0), 0);
  const filteringMoney = onlyMoney && waitingMoney.length > 0;
  const visibleWaiting = filteringMoney ? waitingMoney : waiting;
  const blockedHistory = history.filter((a) => a.status === "geblokkeerd");
  const filteringBlocked = onlyBlockedHistory && blockedHistory.length > 0;
  const visibleHistory = filteringBlocked ? blockedHistory : history;
  // B409: concepten die routines (automatiseringen) zelf klaarzetten, gebundeld onder een eigen kop.
  const routineConcepts = visibleWaiting.filter((a) => a.title.startsWith(CONCEPT_TITEL));
  const others = visibleWaiting.filter((a) => !a.title.startsWith(CONCEPT_TITEL));

  const card = (a: Approval) => (
    <div key={a.id} className="card approval">
      <div>
        <div className="approval-head">
          <span className="muted">{a.agent_name}-agent</span>
          <span className="muted">{formatDateTime(a.created_at)}</span>
        </div>
        <h3>
          {a.title} {a.demo && <span className="badge demo">Voorbeeld (demo)</span>}
        </h3>
        {a.demo && <p className="card-note">Voorbeeld uit de demo-modus: er gebeurt niets echt en het telt niet mee voor je echte uitgaven.</p>}
        <p className="muted pre-line">{a.detail}</p>
        <Amount a={a} />
        <ConceptReviewNote approval={a} onChanged={() => void reload()} />
        {a.controle && <VasteControle n={a.controle} />}
      </div>
      {rejecting === a.id ? (
        <RejectReasonPicker busy={busy === a.id} onReject={(reason, note) => void decide(a, false, reason, note)} onCancel={() => setRejecting(null)} />
      ) : (
        <div className="approval-actions">
          <button className="btn ghost" disabled={busy === a.id} onClick={() => setRejecting(a.id)}>
            <X size={16} aria-hidden /> Afwijzen
          </button>
          <button className="btn primary" disabled={busy === a.id} onClick={() => decide(a, true)}>
            <Check size={16} aria-hidden /> Goedkeuren
          </button>
        </div>
      )}
    </div>
  );

  return (
    <div className="stack">
      <p className="lead">
        Agents vragen hier toestemming voor acties met geld. Uitgaven binnen de automatische limiet van een agent gaan
        vanzelf door; harde limieten worden nooit overschreden, ook niet als je goedkeurt. In demo-modus wordt niets echt
        uitgevoerd.
      </p>
      {stop?.active && (
        <div className="card warning">
          De noodstop staat aan: wat je nu goedkeurt, wordt pas uitgevoerd als je de agents hervat.
        </div>
      )}
      {error && <div className="error-banner">{error}</div>}
      {feedback && (
        <p className={feedback.ok ? "ok-text" : "error-text"} role="status">
          {feedback.text}
        </p>
      )}
      {proposal && <MemoryProposalNotice onOpen={() => navigate("settings", "geheugen")} />}
      <ConceptReviewSetting />

      <h2 className="section-title">Wacht op jou ({waiting.length})</h2>
      {waitingMoney.length > 0 && (
        <div className="card warning stack" role="status" aria-label="Wachtende goedkeuringen met geldbedrag">
          <div className="row between wrap">
            <div>
              <strong>
                {waitingMoney.length === 1
                  ? `1 wachtende goedkeuring met geldbedrag (${formatCents(waitingMoneyCents)})`
                  : `${waitingMoney.length} wachtende goedkeuringen met geldbedrag (totaal ${formatCents(waitingMoneyCents)})`}
              </strong>
              <p className="muted">Controleer uitgaven en betalingen eerst; zonder jouw klik gebeurt er niets met geld.</p>
            </div>
            <button type="button" className="btn ghost" onClick={() => setOnlyMoney((v) => !v)}>
              {filteringMoney ? "Alle wachtende tonen" : `Alleen met geldbedrag tonen (${waitingMoney.length})`}
            </button>
          </div>
        </div>
      )}
      {data && waiting.length === 0 && <div className="card empty">Er wachten geen acties op je goedkeuring.</div>}
      {others.map(card)}

      {routineConcepts.length > 0 && (
        <section className="stack" aria-label="Concepten van routines">
          <h3 className="section-title">Concepten van routines ({routineConcepts.length})</h3>
          <p className="muted small">
            Deze mails zijn door je automatiseringen klaargezet. Er is nog niets verstuurd: keur elke mail apart goed, of wijs hem af. Wil je dit niet
            meer, zet het dan bij Automatiseringen terug op "Bewaren bij Taken".
          </p>
          {routineConcepts.map(card)}
        </section>
      )}

      {history.length > 0 && (
        <>
          <h2 className="section-title">Eerder afgehandeld</h2>
          {blockedHistory.length > 0 && (
            <div className="card warning stack" role="status" aria-label="Geblokkeerde goedkeuringen">
              <div className="row between wrap">
                <div>
                  <strong>
                    {blockedHistory.length === 1
                      ? "1 actie werd geblokkeerd door een limiet"
                      : `${blockedHistory.length} acties werden geblokkeerd door een limiet`}
                  </strong>
                  <p className="muted">Harde limieten worden nooit overschreden, ook niet na goedkeuring.</p>
                </div>
                <button type="button" className="btn ghost" onClick={() => setOnlyBlockedHistory((v) => !v)}>
                  {filteringBlocked ? "Alle geschiedenis tonen" : `Alleen geblokkeerde tonen (${blockedHistory.length})`}
                </button>
              </div>
            </div>
          )}
          <table className="log-table">
            <thead>
              <tr>
                <th>Tijd</th>
                <th>Agent</th>
                <th>Actie</th>
                <th>Status</th>
              </tr>
            </thead>
            <tbody>
              {visibleHistory.map((a) => (
                <tr key={a.id}>
                  <td className="nowrap">{formatDateTime(a.decided_at ?? a.created_at)}</td>
                  <td>{a.agent_name}</td>
                  <td>
                    {a.title} {a.demo && <span className="badge demo">Demo</span>}
                    {a.amount_cents !== null && <span className="muted"> · {formatCents(a.amount_cents)}</span>}
                    {a.reason && <div className="card-note">{a.reason}</div>}
                    {a.reject_reason && (
                      <div className="card-note">
                        {t("reject.reasonLabel")}: {t(`reject.reason.${a.reject_reason}`)}
                        {a.reject_note ? ` — ${a.reject_note}` : ""}
                      </div>
                    )}
                  </td>
                  <td>
                    <span className={`badge ${APPROVAL_STATUS[a.status].tone}`}>{APPROVAL_STATUS[a.status].label}</span>
                    {a.executed_at && <div className="card-note">Opgepakt door de agent · uitkomst bij Taken</div>}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </>
      )}
    </div>
  );
}
