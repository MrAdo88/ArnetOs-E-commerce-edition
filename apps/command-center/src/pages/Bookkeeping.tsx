import { useCallback, useEffect, useState } from "react";
import { Download, Plus, ShieldCheck, Trash2 } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { formatCents, parseEuroInput } from "../lib/format";
import { usePolled } from "../lib/hooks";
import type { BookkeepingMeta, TxKind, VatCode, VatLine } from "../lib/types";

const VAT_LABEL: Record<VatCode, string> = {
  hoog: "21%",
  laag: "9%",
  nul: "0% / vrijgesteld",
  buitenland: "Buitenlands tarief",
  verlegd: "Btw verlegd (EU)",
  geen: "Geen btw / onbekend",
};

const SOURCE: Record<string, string> = { shopify: "Shopify", agent: "Agent", handmatig: "Zelf", factuur: "Factuur", bank: "Bank", inkoop: "Inkoopfactuur" };

const dateNl = (day: string) =>
  new Date(`${day}T12:00:00`).toLocaleDateString("nl-NL", { day: "numeric", month: "short", year: "numeric" });

function Rubriek({ code, label, line, vatOnly }: { code: string; label: string; line?: VatLine; vatOnly?: number }) {
  return (
    <tr>
      <td className="nowrap">
        <strong>{code}</strong>
      </td>
      <td>{label}</td>
      <td>{line ? formatCents(line.base_cents) : ""}</td>
      <td>{formatCents(line ? line.vat_cents : vatOnly ?? 0)}</td>
    </tr>
  );
}

function AddForm({ meta, onAdded }: { meta: BookkeepingMeta; onAdded: () => void }) {
  const { backend } = useApp();
  const today = new Date().toISOString().slice(0, 10);
  const [day, setDay] = useState(today);
  const [kind, setKind] = useState<TxKind>("uitgave");
  const [description, setDescription] = useState("");
  const [amount, setAmount] = useState("");
  const [vat, setVat] = useState<VatCode>("hoog");
  const [category, setCategory] = useState("Overige kosten");
  const [touched, setTouched] = useState(false);
  const [feedback, setFeedback] = useState<{ ok: boolean; text: string } | null>(null);

  // Categorie voorstellen op basis van de omschrijving, tot de gebruiker zelf kiest.
  useEffect(() => {
    if (touched) return;
    const id = setTimeout(() => backend.bookkeepingSuggest(description, kind).then(setCategory).catch(() => {}), 200);
    return () => clearTimeout(id);
  }, [backend, description, kind, touched]);

  const add = async () => {
    const cents = parseEuroInput(amount);
    if (!cents) {
      setFeedback({ ok: false, text: "Vul een bedrag in, bijv. 12,50" });
      return;
    }
    try {
      await backend.bookkeepingAdd({ day, kind, description, gross_cents: cents, vat_code: vat, category });
      setFeedback({ ok: true, text: "Geboekt" });
      setDescription("");
      setAmount("");
      setTouched(false);
      onAdded();
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    }
  };

  return (
    <div className="card">
      <h2>Zelf boeken</h2>
      <p className="muted">
        Bijvoorbeeld een factuur van een leverancier, verzendkosten of bankkosten. Vul het bedrag <strong>inclusief</strong>{" "}
        btw in (bij "btw verlegd" het bedrag zonder btw, zoals op de factuur).
      </p>
      <div className="form-grid">
        <label className="field">
          <span>Datum</span>
          <input type="date" value={day} onChange={(e) => setDay(e.target.value)} />
        </label>
        <label className="field">
          <span>Soort</span>
          <select value={kind} onChange={(e) => setKind(e.target.value as TxKind)}>
            <option value="uitgave">Uitgave</option>
            <option value="inkomst">Inkomst</option>
          </select>
        </label>
        <label className="field wide">
          <span>Omschrijving</span>
          <input placeholder="bijv. PostNL verzendlabels oktober" value={description} onChange={(e) => setDescription(e.target.value)} />
        </label>
        <label className="field">
          <span>Bedrag (€)</span>
          <input placeholder="bijv. 60,50" value={amount} onChange={(e) => setAmount(e.target.value)} />
        </label>
        <label className="field">
          <span>Btw</span>
          <select value={vat} onChange={(e) => setVat(e.target.value as VatCode)}>
            {(["hoog", "laag", "nul", "verlegd", "geen"] as VatCode[])
              .filter((c) => kind === "uitgave" || c !== "verlegd")
              .map((c) => (
                <option key={c} value={c}>
                  {VAT_LABEL[c]}
                </option>
              ))}
          </select>
        </label>
        <label className="field">
          <span>Categorie</span>
          <select
            value={category}
            onChange={(e) => {
              setTouched(true);
              setCategory(e.target.value);
            }}
          >
            {meta.categories.map((c) => (
              <option key={c}>{c}</option>
            ))}
          </select>
        </label>
      </div>
      <div className="row">
        <button className="btn primary" onClick={add}>
          <Plus size={16} aria-hidden /> Boeken
        </button>
        {feedback && (
          <span className={feedback.ok ? "ok-text" : "error-text"} role="status">
            {feedback.text}
          </span>
        )}
      </div>
    </div>
  );
}

export function Bookkeeping() {
  const { backend } = useApp();
  const [meta, setMeta] = useState<BookkeepingMeta | null>(null);
  const [quarter, setQuarter] = useState<string | null>(null);
  const [exported, setExported] = useState<{ ok: boolean; text: string } | null>(null);

  useEffect(() => {
    backend.bookkeepingMeta().then((m) => {
      setMeta(m);
      setQuarter((q) => q ?? m.quarters[0]);
    });
  }, [backend]);

  const q = quarter ?? "";
  const overview = usePolled(useCallback(() => (q ? backend.bookkeepingOverview(q) : Promise.resolve(null)), [backend, q]), 30000);
  const txs = usePolled(useCallback(() => (q ? backend.bookkeepingTransactions(q) : Promise.resolve([])), [backend, q]), 30000);
  const reload = () => Promise.all([overview.reload(), txs.reload()]);

  if (!meta || !quarter) return <p className="muted">Laden…</p>;
  const o = overview.data;

  const exportCsv = async () => {
    try {
      setExported({ ok: true, text: `Opgeslagen: ${await backend.bookkeepingExport(quarter)}` });
    } catch (e) {
      setExported({ ok: false, text: errorText(e) });
    }
  };

  return (
    <div className="stack">
      <div className="row between">
        <p className="lead">
          <ShieldCheck size={16} aria-hidden className="inline-icon" /> De Boekhouding-agent <strong>boekt alleen</strong>:
          verkopen uit je winkel en goedgekeurde uitgaven komen vanzelf in je kasboek. Hij dient <strong>nooit</strong> zelf
          een aangifte in. Dit overzicht is een hulpmiddel — laat het bij twijfel controleren door je boekhouder.
        </p>
        <select aria-label="Kwartaal" value={quarter} onChange={(e) => setQuarter(e.target.value)}>
          {meta.quarters.map((x) => (
            <option key={x}>{x}</option>
          ))}
        </select>
      </div>

      {o && (
        <div className="grid two">
          <div className="card">
            <div className="card-label">
              Btw-overzicht {o.quarter} · aangifte uiterlijk {dateNl(o.deadline)}
            </div>
            <table className="log-table compact">
              <thead>
                <tr>
                  <th>Rubriek</th>
                  <th />
                  <th>Omzet / bedrag</th>
                  <th>Btw</th>
                </tr>
              </thead>
              <tbody>
                <Rubriek code="1a" label="Leveringen/diensten belast met hoog tarief" line={o.r1a} />
                <Rubriek code="1b" label="Leveringen/diensten belast met laag tarief" line={o.r1b} />
                <Rubriek code="1e" label="Leveringen/diensten belast met 0% of niet bij u belast" line={o.r1e} />
                <Rubriek code="4b" label="Leveringen/diensten uit landen binnen de EU" line={o.r4b} />
                <Rubriek code="5b" label="Voorbelasting" vatOnly={o.r5b} />
              </tbody>
            </table>
            <div className="kpi small">
              {o.payable_cents >= 0 ? "Te betalen: " : "Terug te krijgen: "}
              {formatCents(Math.abs(o.payable_cents))}
            </div>
            <div className="row">
              <button className="btn ghost" onClick={exportCsv}>
                <Download size={16} aria-hidden /> Exporteer voor je boekhouder (CSV)
              </button>
            </div>
            {exported && <p className={exported.ok ? "ok-text" : "error-text"}>{exported.text}</p>}
          </div>
          <div className="card">
            <div className="card-label">Per categorie</div>
            {o.categories.length ? (
              <table className="log-table compact">
                <tbody>
                  {o.categories.map((c) => (
                    <tr key={`${c.kind}-${c.category}`}>
                      <td>{c.category}</td>
                      <td className="muted">{c.kind === "inkomst" ? "inkomsten" : "uitgaven"}</td>
                      <td>{formatCents(c.gross_cents)}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            ) : (
              <p className="muted">Nog niets geboekt in dit kwartaal.</p>
            )}
            {(o.foreign.base_cents > 0 || o.unchecked_expenses > 0 || o.other_currency > 0) && (
              <div className="signal" role="note">
                <span>
                  {o.foreign.base_cents > 0 && (
                    <span className="block">
                      Verkopen met een buitenlands btw-tarief: {formatCents(o.foreign.base_cents)} (btw{" "}
                      {formatCents(o.foreign.vat_cents)}). Die horen niet in 1a/1b — mogelijk via de OSS-regeling.
                    </span>
                  )}
                  {o.unchecked_expenses > 0 && (
                    <span className="block">
                      {o.unchecked_expenses} uitgave(n) zonder btw-gegevens: controleer de factuur, misschien kun je btw
                      terugvragen.
                    </span>
                  )}
                  {o.other_currency > 0 && (
                    <span className="block">
                      {o.other_currency} boeking(en) in {o.other_currency_code} tellen niet mee: het overzicht rekent in
                      euro's.
                    </span>
                  )}
                </span>
              </div>
            )}
          </div>
        </div>
      )}

      <AddForm meta={meta} onAdded={reload} />

      <section>
        <h2 className="section-title">Boekingen {quarter}</h2>
        {txs.data?.length ? (
          <table className="log-table">
            <thead>
              <tr>
                <th>Datum</th>
                <th>Omschrijving</th>
                <th>Categorie</th>
                <th>Bedrag</th>
                <th>Btw</th>
                <th>Bron</th>
                <th />
              </tr>
            </thead>
            <tbody>
              {txs.data.map((t) => (
                <tr key={t.id}>
                  <td className="nowrap">{dateNl(t.day)}</td>
                  <td>{t.description}</td>
                  <td>
                    <select
                      aria-label={`Categorie ${t.description}`}
                      value={t.category}
                      onChange={(e) => backend.bookkeepingSetCategory(t.id, e.target.value).then(reload)}
                    >
                      {meta.categories.map((c) => (
                        <option key={c}>{c}</option>
                      ))}
                    </select>
                  </td>
                  <td className={t.kind === "inkomst" ? "ok-text" : undefined}>
                    {t.kind === "uitgave" ? "−" : "+"}
                    {t.currency === "EUR" ? formatCents(t.gross_cents) : `${t.currency} ${(t.gross_cents / 100).toFixed(2)}`}
                  </td>
                  <td className="muted nowrap">
                    {formatCents(t.vat_cents)} · {VAT_LABEL[t.vat_code]}
                  </td>
                  <td className="muted">{SOURCE[t.source] ?? t.source}</td>
                  <td>
                    {t.source === "handmatig" && (
                      <button
                        className="btn ghost small"
                        aria-label={`${t.description} verwijderen`}
                        onClick={() => backend.bookkeepingDelete(t.id).then(reload)}
                      >
                        <Trash2 size={14} aria-hidden />
                      </button>
                    )}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        ) : (
          <div className="card empty">
            <p>Nog geen boekingen in dit kwartaal.</p>
          </div>
        )}
      </section>
    </div>
  );
}
