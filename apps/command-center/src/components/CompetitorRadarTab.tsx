import { useCallback, useState } from "react";
import { ExternalLink, History, Plus, RefreshCw, Send, ShieldCheck, Trash2 } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { formatCents, formatDateTime, parseEuroInput } from "../lib/format";
import { usePolled } from "../lib/hooks";
import type { CompetitorSnapshot, CompetitorWatch } from "../lib/types";

type Feedback = { ok: boolean; text: string } | null;

const STOCK_BADGE: Record<string, { label: string; tone: string }> = {
  op_voorraad: { label: "Op voorraad", tone: "ok" },
  uitverkocht: { label: "Uitverkocht", tone: "danger" },
  onbekend: { label: "Onbekend", tone: "off" },
};

export function CompetitorRadarTab() {
  const { backend, onChange } = useApp();
  const watches = usePolled(useCallback(() => backend.competitorList(), [backend]), 30000);
  const [name, setName] = useState("");
  const [url, setUrl] = useState("");
  const [ourPrice, setOurPrice] = useState("");
  const [notes, setNotes] = useState("");
  const [busyId, setBusyId] = useState<number | null>(null);
  const [saving, setSaving] = useState(false);
  const [feedback, setFeedback] = useState<Feedback>(null);
  const [selectedHistory, setSelectedHistory] = useState<{ watch: CompetitorWatch; rows: CompetitorSnapshot[] } | null>(null);

  const addWatch = async () => {
    const trimmedPrice = ourPrice.trim();
    const parsedPrice = trimmedPrice ? parseEuroInput(trimmedPrice) : null;
    if (trimmedPrice && parsedPrice === undefined) {
      setFeedback({ ok: false, text: "Vul bij eigen prijs een geldig bedrag in (bijv. 29,95) of laat leeg" });
      return;
    }
    setSaving(true);
    setFeedback(null);
    try {
      await backend.competitorCreate({
        name,
        url,
        our_price_cents: parsedPrice ?? null,
        notes,
      });
      setName("");
      setUrl("");
      setOurPrice("");
      setNotes("");
      setFeedback({ ok: true, text: "Concurrent toegevoegd. Klik op 'Nu checken' om de actuele prijs te lezen." });
      await watches.reload();
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    } finally {
      setSaving(false);
    }
  };

  const checkNow = async (w: CompetitorWatch) => {
    setBusyId(w.id);
    setFeedback(null);
    try {
      const updated = await backend.competitorCheck(w.id);
      setFeedback({
        ok: !updated.last_error,
        text: updated.last_error
          ? `${w.name}: ${updated.last_error}`
          : `${w.name} gecontroleerd: ${updated.last_price_cents !== null ? formatCents(updated.last_price_cents) : "geen prijs herkend"}`,
      });
      await watches.reload();
      if (selectedHistory?.watch.id === w.id) {
        const rows = await backend.competitorSnapshots(w.id, 15);
        setSelectedHistory({ watch: updated, rows });
      }
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    } finally {
      setBusyId(null);
    }
  };

  const showHistory = async (w: CompetitorWatch) => {
    try {
      const rows = await backend.competitorSnapshots(w.id, 15);
      setSelectedHistory({ watch: w, rows });
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    }
  };

  const proposeCounter = async (w: CompetitorWatch) => {
    setBusyId(w.id);
    setFeedback(null);
    try {
      const ap = await backend.competitorPropose(w.id);
      setFeedback({ ok: true, text: `Tegenvoorstel #${ap.id} klaargezet bij Goedkeuringen. Er is nog niets aan je winkel veranderd.` });
      onChange();
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    } finally {
      setBusyId(null);
    }
  };

  const removeWatch = async (w: CompetitorWatch) => {
    setBusyId(w.id);
    try {
      await backend.competitorDelete(w.id);
      if (selectedHistory?.watch.id === w.id) setSelectedHistory(null);
      setFeedback({ ok: true, text: `${w.name} verwijderd` });
      await watches.reload();
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    } finally {
      setBusyId(null);
    }
  };

  const items = watches.data ?? [];
  const cheaperCount = items.filter((w) => w.gap_vs_us_cents !== null && w.gap_vs_us_cents > 0).length;
  const outOfStockCount = items.filter((w) => w.last_stock_status === "uitverkocht").length;

  return (
    <div className="stack">
      <p className="lead">
        <ShieldCheck size={16} aria-hidden className="inline-icon" /> De <strong>Concurrentie- &amp; Prijsbewaker</strong> leest alleen
        openbare productpagina&apos;s die jij toevoegt (interne netwerkadressen zijn geblokkeerd). Prijzen van je eigen winkel worden{" "}
        <strong>nooit automatisch aangepast</strong>: een tegenvoorstel gaat altijd eerst naar Goedkeuringen.
      </p>

      <div className="grid four">
        <div className="card">
          <div className="card-label">Gevolgde pagina&apos;s</div>
          <div className="kpi small">{items.length}</div>
          <div className="card-note">Maximaal 50 product-URL&apos;s</div>
        </div>
        <div className="card">
          <div className="card-label">Concurrent goedkoper</div>
          <div className="kpi small">{cheaperCount}</div>
          <div className="card-note">Waar onze prijs hoger ligt</div>
        </div>
        <div className="card">
          <div className="card-label">Concurrent uitverkocht</div>
          <div className="kpi small">{outOfStockCount}</div>
          <div className="card-note">Kans om extra zichtbaar te zijn</div>
        </div>
        <div className="card">
          <div className="card-label">Veiligheid</div>
          <div className="kpi small">Alleen lezen</div>
          <div className="card-note">Voorstellen via Goedkeuringen</div>
        </div>
      </div>

      <div className="card stack">
        <h3>Nieuwe concurrent-pagina volgen</h3>
        <div className="form-grid">
          <label className="field">
            <span>Naam concurrent / product</span>
            <input placeholder="bijv. Bol.com — Yogamat Pro" value={name} onChange={(e) => setName(e.target.value)} />
          </label>
          <label className="field">
            <span>Openbare product-URL (https://...)</span>
            <input placeholder="https://concurrent.nl/product/yogamat" value={url} onChange={(e) => setUrl(e.target.value)} />
          </label>
          <label className="field">
            <span>Onze eigen prijs (€, optioneel)</span>
            <input placeholder="bijv. 34,95" value={ourPrice} onChange={(e) => setOurPrice(e.target.value)} />
          </label>
          <label className="field">
            <span>Notitie (optioneel)</span>
            <input placeholder="bijv. Let op verzendkosten" value={notes} onChange={(e) => setNotes(e.target.value)} />
          </label>
        </div>
        <div className="row">
          <button type="button" className="btn primary small" disabled={saving} onClick={addWatch}>
            <Plus size={14} aria-hidden /> Concurrent toevoegen
          </button>
          {feedback && (
            <span className={feedback.ok ? "ok-text" : "error-text"} role="status">
              {feedback.text}
            </span>
          )}
        </div>
      </div>

      {items.length === 0 ? (
        <div className="card empty">
          <p>Nog geen concurrent-pagina&apos;s toegevoegd. Plak hierboven een openbare productlink om prijzen en voorraad te bewaken.</p>
        </div>
      ) : (
        <table className="log-table">
          <thead>
            <tr>
              <th>Concurrent</th>
              <th>Prijs concurrent</th>
              <th>Onze prijs</th>
              <th>Verschil</th>
              <th>Voorraad</th>
              <th>Laatst gecheckt</th>
              <th />
            </tr>
          </thead>
          <tbody>
            {items.map((w) => {
              const stock = STOCK_BADGE[w.last_stock_status] ?? { label: "Nog niet gecheckt", tone: "off" };
              const busy = busyId === w.id;
              return (
                <tr key={w.id}>
                  <td>
                    <strong>{w.name}</strong>
                    <span className="muted block">{w.url}</span>
                    {w.last_error && <span className="error-text block">{w.last_error}</span>}
                  </td>
                  <td className="nowrap">
                    {w.last_price_cents !== null ? formatCents(w.last_price_cents) : <span className="muted">Onbekend</span>}
                    {w.price_delta_cents !== null && w.price_delta_cents !== 0 && (
                      <span className={`block ${w.price_delta_cents < 0 ? "error-text" : "ok-text"}`}>
                        {w.price_delta_cents > 0 ? "+" : ""}
                        {formatCents(w.price_delta_cents)} t.o.v. vorige
                      </span>
                    )}
                  </td>
                  <td className="nowrap">{w.our_price_cents !== null ? formatCents(w.our_price_cents) : <span className="muted">—</span>}</td>
                  <td className="nowrap">
                    {w.gap_vs_us_cents === null ? (
                      <span className="muted">—</span>
                    ) : w.gap_vs_us_cents > 0 ? (
                      <span className="badge danger">Wij {formatCents(w.gap_vs_us_cents)} duurder</span>
                    ) : w.gap_vs_us_cents < 0 ? (
                      <span className="badge ok">Wij {formatCents(-w.gap_vs_us_cents)} goedkoper</span>
                    ) : (
                      <span className="badge off">Gelijk</span>
                    )}
                  </td>
                  <td className="nowrap">
                    <span className={`badge ${stock.tone}`}>{stock.label}</span>
                  </td>
                  <td className="muted nowrap">{w.last_checked_at ? formatDateTime(w.last_checked_at) : "Nog niet"}</td>
                  <td>
                    <div className="row nowrap">
                      <button type="button" className="btn primary small" disabled={busy} onClick={() => checkNow(w)}>
                        <RefreshCw size={14} aria-hidden /> Nu checken
                      </button>
                      <button type="button" className="btn ghost small" disabled={busy} onClick={() => proposeCounter(w)}>
                        <Send size={14} aria-hidden /> Voorstel
                      </button>
                      <button type="button" className="btn ghost small" aria-label={`Historie ${w.name}`} onClick={() => showHistory(w)}>
                        <History size={14} aria-hidden />
                      </button>
                      <button type="button" className="btn ghost small" aria-label={`Open ${w.name}`} onClick={() => backend.openLink(w.url)}>
                        <ExternalLink size={14} aria-hidden />
                      </button>
                      <button type="button" className="btn ghost small" aria-label={`Verwijder ${w.name}`} disabled={busy} onClick={() => removeWatch(w)}>
                        <Trash2 size={14} aria-hidden />
                      </button>
                    </div>
                  </td>
                </tr>
              );
            })}
          </tbody>
        </table>
      )}

      {selectedHistory && (
        <div className="card stack">
          <div className="row between">
            <h3>Prijshistorie: {selectedHistory.watch.name}</h3>
            <button type="button" className="btn ghost small" onClick={() => setSelectedHistory(null)}>
              Sluiten
            </button>
          </div>
          {selectedHistory.rows.length === 0 ? (
            <p className="muted">Nog geen metingen opgeslagen. Klik op &lsquo;Nu checken&rsquo; om de eerste meting te doen.</p>
          ) : (
            <table className="log-table compact">
              <thead>
                <tr>
                  <th>Moment</th>
                  <th>Prijs</th>
                  <th>Voorraad</th>
                  <th>Paginatitel</th>
                </tr>
              </thead>
              <tbody>
                {selectedHistory.rows.map((s) => (
                  <tr key={s.id}>
                    <td className="nowrap muted">{formatDateTime(s.checked_at)}</td>
                    <td className="nowrap">{s.price_cents !== null ? formatCents(s.price_cents) : "Niet gevonden"}</td>
                    <td>{STOCK_BADGE[s.stock_status]?.label ?? s.stock_status}</td>
                    <td className="muted">{s.title_snippet || "—"}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
        </div>
      )}
    </div>
  );
}
