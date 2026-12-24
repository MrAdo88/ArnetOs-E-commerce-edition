import { useCallback, useState } from "react";
import { FilePlus2, Pause, Play, Plus, RefreshCw, ShieldCheck, Trash2 } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { formatCents, formatDateTime, parseEuroInput } from "../lib/format";
import { usePolled } from "../lib/hooks";
import type { NewRetainer, Retainer } from "../lib/types";

type Feedback = { ok: boolean; text: string } | null;

const FREQ_LABEL: Record<string, string> = {
  maandelijks: "Maandelijks",
  kwartaal: "Per kwartaal",
  jaarlijks: "Jaarlijks",
};

export function RetainersTab({ onInvoiceCreated }: { onInvoiceCreated: () => void }) {
  const { backend, navigate, onChange } = useApp();
  const retainers = usePolled(useCallback(() => backend.retainersList(), [backend]), 20000);
  const relations = usePolled(useCallback(() => backend.relationsList(false), [backend]), 60000);
  const customers = (relations.data ?? []).filter((r) => r.kind !== "leverancier");

  const [relationId, setRelationId] = useState<string>("");
  const [title, setTitle] = useState("");
  const [description, setDescription] = useState("");
  const [amount, setAmount] = useState("");
  const [vatCode, setVatCode] = useState<NewRetainer["vat_code"]>("hoog");
  const [frequency, setFrequency] = useState<NewRetainer["frequency"]>("maandelijks");
  const [dayOfMonth, setDayOfMonth] = useState("1");
  const [nextRunDate, setNextRunDate] = useState("");
  const [notes, setNotes] = useState("");
  const [busy, setBusy] = useState(false);
  const [feedback, setFeedback] = useState<Feedback>(null);

  const selectedRelationId = relationId || (customers[0] ? String(customers[0].id) : "");

  const createRetainer = async () => {
    const relNum = Number.parseInt(selectedRelationId, 10);
    if (!Number.isInteger(relNum) || relNum <= 0) {
      setFeedback({ ok: false, text: "Kies eerst een klant uit Relaties" });
      return;
    }
    const cents = parseEuroInput(amount);
    if (!cents || cents <= 0) {
      setFeedback({ ok: false, text: "Vul een geldig bedrag excl. btw in (bijv. 500,00)" });
      return;
    }
    const day = Number.parseInt(dayOfMonth, 10);
    setBusy(true);
    setFeedback(null);
    try {
      await backend.retainerCreate({
        relation_id: relNum,
        title,
        description: description || title,
        amount_cents: cents,
        vat_code: vatCode,
        frequency,
        day_of_month: Number.isInteger(day) ? Math.min(28, Math.max(1, day)) : 1,
        next_run_date: nextRunDate.trim() || undefined,
        notes,
      });
      setTitle("");
      setDescription("");
      setAmount("");
      setNextRunDate("");
      setNotes("");
      setFeedback({ ok: true, text: "Abonnement opgeslagen. Op de factuurdatum zet ARNET automatisch een conceptfactuur klaar." });
      await retainers.reload();
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };

  const generateNow = async (r: Retainer) => {
    setBusy(true);
    setFeedback(null);
    try {
      const [updated, inv] = await backend.retainerGenerateNow(r.id);
      setFeedback({
        ok: true,
        text: `Conceptfactuur #${inv.id} aangemaakt voor ${r.relation_name} (nog niet verstuurd). Volgende datum: ${updated.next_run_date}.`,
      });
      onInvoiceCreated();
      onChange();
      await retainers.reload();
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };

  const generateDue = async () => {
    setBusy(true);
    setFeedback(null);
    try {
      const made = await backend.retainersGenerateDue();
      setFeedback({
        ok: true,
        text: made === 0 ? "Er staan vandaag geen abonnementen op de planning." : `${made} conceptfactu(u)r(en) aangemaakt bij Facturen.`,
      });
      if (made > 0) {
        onInvoiceCreated();
        onChange();
      }
      await retainers.reload();
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };

  const toggle = async (r: Retainer) => {
    setBusy(true);
    try {
      await backend.retainerToggle(r.id, !r.active);
      await retainers.reload();
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };

  const remove = async (r: Retainer) => {
    setBusy(true);
    try {
      await backend.retainerDelete(r.id);
      setFeedback({ ok: true, text: `Abonnement '${r.title}' verwijderd` });
      await retainers.reload();
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };

  const items = retainers.data ?? [];
  const activeItems = items.filter((r) => r.active);
  const mrrCents = activeItems.reduce((sum, r) => sum + r.monthly_cents, 0);
  const arrCents = mrrCents * 12;

  return (
    <div className="stack">
      <p className="lead">
        <ShieldCheck size={16} aria-hidden className="inline-icon" /> Met <strong>Terugkerende Facturen (Abonnementen)</strong> zet
        ARNET voor vaste klanten op de juiste datum automatisch een <strong>conceptfactuur</strong> klaar. Facturen worden{" "}
        <strong>nooit zonder jouw goedkeuring verstuurd</strong>.
      </p>

      <div className="grid four">
        <div className="card">
          <div className="card-label">Actieve abonnementen</div>
          <div className="kpi small">{activeItems.length}</div>
          <div className="card-note">{items.length} totaal ingesteld</div>
        </div>
        <div className="card">
          <div className="card-label">Vaste maandomzet (MRR)</div>
          <div className="kpi small">{formatCents(mrrCents)}</div>
          <div className="card-note">Excl. btw, teruggerekend per maand</div>
        </div>
        <div className="card">
          <div className="card-label">Jaarwaarde (ARR)</div>
          <div className="kpi small">{formatCents(arrCents)}</div>
          <div className="card-note">Op basis van actieve retainers</div>
        </div>
        <div className="card">
          <div className="card-label">Verzendregel</div>
          <div className="kpi small">Alleen concept</div>
          <div className="card-note">Jij keurt elke verzending goed</div>
        </div>
      </div>

      <div className="card stack">
        <div className="row between">
          <h3>Nieuw terugkerend abonnement</h3>
          <button type="button" className="btn ghost small" disabled={busy} onClick={generateDue}>
            <RefreshCw size={14} aria-hidden /> Vervallen concepten nu aanmaken
          </button>
        </div>

        {customers.length === 0 ? (
          <p className="muted">
            Voeg eerst een klant toe bij{" "}
            <button type="button" className="link" onClick={() => navigate("relations")}>
              Relaties
            </button>{" "}
            om een terugkerend abonnement in te stellen.
          </p>
        ) : (
          <>
            <div className="form-grid">
              <label className="field">
                <span>Klant</span>
                <select aria-label="Klant voor abonnement" value={selectedRelationId} onChange={(e) => setRelationId(e.target.value)}>
                  {customers.map((c) => (
                    <option key={c.id} value={c.id}>
                      {c.name}
                    </option>
                  ))}
                </select>
              </label>
              <label className="field">
                <span>Titel abonnement</span>
                <input placeholder="bijv. Maandelijks onderhoud" value={title} onChange={(e) => setTitle(e.target.value)} />
              </label>
              <label className="field">
                <span>Bedrag excl. btw (€)</span>
                <input placeholder="bijv. 500,00" value={amount} onChange={(e) => setAmount(e.target.value)} />
              </label>
              <label className="field">
                <span>Frequentie</span>
                <select aria-label="Frequentie abonnement" value={frequency} onChange={(e) => setFrequency(e.target.value as NewRetainer["frequency"])}>
                  <option value="maandelijks">Maandelijks</option>
                  <option value="kwartaal">Per kwartaal</option>
                  <option value="jaarlijks">Jaarlijks</option>
                </select>
              </label>
              <label className="field">
                <span>Btw-tarief</span>
                <select aria-label="Btw-tarief abonnement" value={vatCode} onChange={(e) => setVatCode(e.target.value as NewRetainer["vat_code"])}>
                  <option value="hoog">21% (hoog)</option>
                  <option value="laag">9% (laag)</option>
                  <option value="nul">0%</option>
                  <option value="verlegd">Btw verlegd</option>
                  <option value="geen">Vrijgesteld</option>
                </select>
              </label>
              <label className="field">
                <span>Dag van de maand (1–28)</span>
                <input type="number" min={1} max={28} value={dayOfMonth} onChange={(e) => setDayOfMonth(e.target.value)} />
              </label>
              <label className="field">
                <span>Eerste factuurdatum (optioneel)</span>
                <input type="date" value={nextRunDate} onChange={(e) => setNextRunDate(e.target.value)} />
              </label>
              <label className="field">
                <span>Factuurregel-omschrijving (optioneel)</span>
                <input placeholder="bijv. Hosting, updates en support" value={description} onChange={(e) => setDescription(e.target.value)} />
              </label>
            </div>
            <div className="row">
              <button type="button" className="btn primary small" disabled={busy} onClick={createRetainer}>
                <Plus size={14} aria-hidden /> Abonnement opslaan
              </button>
              {feedback && (
                <span className={feedback.ok ? "ok-text" : "error-text"} role="status">
                  {feedback.text}
                </span>
              )}
            </div>
          </>
        )}
      </div>

      {items.length === 0 ? (
        <div className="card empty">
          <p>Nog geen terugkerende facturen ingesteld.</p>
        </div>
      ) : (
        <table className="log-table">
          <thead>
            <tr>
              <th>Klant &amp; abonnement</th>
              <th>Bedrag excl. btw</th>
              <th>Frequentie</th>
              <th>Volgende conceptfactuur</th>
              <th>Status</th>
              <th />
            </tr>
          </thead>
          <tbody>
            {items.map((r) => (
              <tr key={r.id}>
                <td>
                  <strong>{r.relation_name}</strong>
                  <span className="muted block">{r.title}</span>
                  {r.last_generated_at && <span className="muted block">Laatst gemaakt: {formatDateTime(r.last_generated_at)}</span>}
                </td>
                <td className="nowrap">
                  {formatCents(r.amount_cents)}
                  <span className="muted block">{formatCents(r.monthly_cents)} / mnd</span>
                </td>
                <td className="nowrap">
                  {FREQ_LABEL[r.frequency] ?? r.frequency} (dag {r.day_of_month})
                </td>
                <td className="nowrap">{r.next_run_date}</td>
                <td>
                  <span className={`badge ${r.active ? "ok" : "off"}`}>{r.active ? "Actief" : "Gepauzeerd"}</span>
                </td>
                <td>
                  <div className="row nowrap">
                    <button type="button" className="btn primary small" disabled={busy} onClick={() => generateNow(r)}>
                      <FilePlus2 size={14} aria-hidden /> Nu concept maken
                    </button>
                    <button type="button" className="btn ghost small" aria-label={r.active ? `Pauzeer ${r.title}` : `Hervat ${r.title}`} disabled={busy} onClick={() => toggle(r)}>
                      {r.active ? <Pause size={14} aria-hidden /> : <Play size={14} aria-hidden />}
                    </button>
                    <button type="button" className="btn ghost small" aria-label={`Verwijder ${r.title}`} disabled={busy} onClick={() => remove(r)}>
                      <Trash2 size={14} aria-hidden />
                    </button>
                  </div>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </div>
  );
}
