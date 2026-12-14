import { useCallback, useEffect, useState } from "react";
import { Plus, ShieldCheck, Trash2 } from "lucide-react";
import { useApp } from "../App";
import { VatReturnCard } from "./VatReturn";
import { errorText } from "../lib/api";
import { formatCents, parseEuroInput, quarterLabel } from "../lib/format";
import { usePolled } from "../lib/hooks";
import type { BookkeepingMeta, TxKind, VatCode } from "../lib/types";

const VAT_LABEL: Record<VatCode, string> = {
  hoog: "21%",
  laag: "9%",
  nul: "0% / vrijgesteld",
  buitenland: "Buitenlands tarief",
  verlegd: "Btw verlegd (EU)",
  verlegd_buiten_eu: "Btw verlegd (buiten de EU)",
  geen: "Geen btw / onbekend",
};

const SOURCE: Record<string, string> = { shopify: "Shopify", agent: "Agent", handmatig: "Zelf", factuur: "Factuur", bank: "Bank", inkoop: "Inkoopfactuur" };

const dateNl = (day: string) =>
  new Date(`${day}T12:00:00`).toLocaleDateString("nl-NL", { day: "numeric", month: "short", year: "numeric" });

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
        btw in (bij "btw verlegd" het bedrag zonder btw, zoals op de factuur). Verkoop je aan een ondernemer in een ander
        EU-land, kies dan "btw verlegd naar klant in EU-land".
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
            {(["hoog", "laag", "nul", "verlegd", "verlegd_buiten_eu", "geen"] as VatCode[])
              .filter((c) => kind === "uitgave" || c !== "verlegd_buiten_eu")
              .map((c) => (
                <option key={c} value={c}>
                  {kind === "inkomst" && c === "verlegd" ? "Btw verlegd naar klant in EU-land (3b)" : VAT_LABEL[c]}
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
  const [filter, setFilter] = useState<"alle" | "controle" | "uitgave" | "inkomst">("alle");

  useEffect(() => {
    backend.bookkeepingMeta().then((m) => {
      setMeta(m);
      setQuarter((q) => q ?? m.quarters[0]);
    });
  }, [backend]);

  const q = quarter ?? "";
  const overview = usePolled(useCallback(() => (q ? backend.bookkeepingOverview(q) : Promise.resolve(null)), [backend, q]), 30000);
  const txs = usePolled(useCallback(() => (q ? backend.bookkeepingTransactions(q) : Promise.resolve([])), [backend, q]), 30000);
  // Teller zodat de btw-aangifte ook direct ververst na een boeking
  const [version, setVersion] = useState(0);
  const reload = () => {
    setVersion((v) => v + 1);
    return Promise.all([overview.reload(), txs.reload()]);
  };

  if (!meta || !quarter) return <p className="muted">Laden…</p>;
  const o = overview.data;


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
            <option key={x} value={x}>
              {quarterLabel(x)}
            </option>
          ))}
        </select>
      </div>

      <VatReturnCard quarter={quarter} refresh={version} onChanged={reload} />

      {o && (
        <div className="stack">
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
          </div>
        </div>
      )}

      <AddForm meta={meta} onAdded={reload} />

      <section className="stack">
        <h2 className="section-title">Boekingen {quarterLabel(quarter)}</h2>
        {txs.data?.length ? (() => {
          const all = txs.data;
          const needsReview = all.filter((t) => t.vat_code === "geen" || t.vat_code === "buitenland" || t.currency !== "EUR");
          const noVat = needsReview.filter((t) => t.vat_code === "geen").length;
          const foreignVat = needsReview.filter((t) => t.vat_code === "buitenland").length;
          const foreignCur = needsReview.filter((t) => t.currency !== "EUR").length;
          const expenses = all.filter((t) => t.kind === "uitgave");
          const income = all.filter((t) => t.kind === "inkomst");
          const activeFilter =
            (filter === "controle" && needsReview.length > 0) ||
            (filter === "uitgave" && expenses.length > 0) ||
            (filter === "inkomst" && income.length > 0)
              ? filter
              : "alle";
          const visible =
            activeFilter === "controle"
              ? needsReview
              : activeFilter === "uitgave"
                ? expenses
                : activeFilter === "inkomst"
                  ? income
                  : all;
          const parts = [
            noVat > 0 ? `${noVat} zonder/onbekende btw` : "",
            foreignVat > 0 ? `${foreignVat} met buitenlandse btw` : "",
            foreignCur > 0 ? `${foreignCur} in vreemde valuta` : "",
          ].filter(Boolean);
          return (
            <>
              {needsReview.length > 0 && (
                <div className="card warning stack" role="note" aria-label="Boekingen met btw- of valuta-aandacht">
                  <div className="row between wrap">
                    <div>
                      <strong>
                        {needsReview.length === 1
                          ? `1 boeking vraagt extra btw-controle (${parts.join(", ")})`
                          : `${needsReview.length} boekingen vragen extra btw-controle (${parts.join(", ")})`}
                      </strong>
                      <p className="muted">
                        Controleer btw-code en categorie vóór je btw-aangifte; ARNET dient nooit zelf een aangifte in.
                      </p>
                    </div>
                    <div className="row wrap">
                      <button
                        type="button"
                        className="btn ghost"
                        onClick={() => setFilter(activeFilter === "controle" ? "alle" : "controle")}
                      >
                        {activeFilter === "controle" ? "Alle boekingen tonen" : `Alleen controle nodig tonen (${needsReview.length})`}
                      </button>
                      {expenses.length > 0 && income.length > 0 && (
                        <>
                          <button
                            type="button"
                            className="btn ghost"
                            onClick={() => setFilter(activeFilter === "uitgave" ? "alle" : "uitgave")}
                          >
                            {activeFilter === "uitgave" ? "Alle boekingen tonen" : `Alleen uitgaven tonen (${expenses.length})`}
                          </button>
                          <button
                            type="button"
                            className="btn ghost"
                            onClick={() => setFilter(activeFilter === "inkomst" ? "alle" : "inkomst")}
                          >
                            {activeFilter === "inkomst" ? "Alle boekingen tonen" : `Alleen inkomsten tonen (${income.length})`}
                          </button>
                        </>
                      )}
                    </div>
                  </div>
                </div>
              )}
              <table className="log-table" aria-label="Lijst boekingen">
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
                  {visible.map((t) => (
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
            </>
          );
        })() : (
          <div className="card empty">
            <p>Nog geen boekingen in dit kwartaal.</p>
          </div>
        )}
      </section>
    </div>
  );
}
