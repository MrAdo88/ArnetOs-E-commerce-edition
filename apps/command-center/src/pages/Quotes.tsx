import { useCallback, useState } from "react";
import { Check, FileText, Pencil, Plus, Receipt, Send, Trash2, X } from "lucide-react";
import { useApp } from "../App";
import { errorText, invoiceTotals } from "../lib/api";
import { centsToInput, formatCents, parseEuroInput, pdfMessage } from "../lib/format";
import { usePolled } from "../lib/hooks";
import type { InvoiceLine, NewQuote, Quote, QuoteStatus } from "../lib/types";

type Feedback = { ok: boolean; text: string } | null;

const STATUS: Record<QuoteStatus, { label: string; tone: string }> = {
  concept: { label: "Concept", tone: "off" },
  verstuurd: { label: "Verstuurd", tone: "planned" },
  geaccepteerd: { label: "Geaccepteerd", tone: "ok" },
  afgewezen: { label: "Afgewezen", tone: "off" },
  gefactureerd: { label: "Gefactureerd", tone: "ok" },
};

const dateNl = (day: string) => new Date(`${day}T12:00:00`).toLocaleDateString("nl-NL", { day: "numeric", month: "short", year: "numeric" });
const daysBetween = (a: string, b: string) => Math.round((Date.parse(`${b}T12:00:00`) - Date.parse(`${a}T12:00:00`)) / 86_400_000);

type DraftLine = { description: string; quantity: string; price: string; vat_code: InvoiceLine["vat_code"] };
const emptyLine = (): DraftLine => ({ description: "", quantity: "1", price: "", vat_code: "hoog" });

function QuoteForm({ initial, onDone }: { initial: Quote | null; onDone: (text: string | null) => void }) {
  const { backend } = useApp();
  const relations = usePolled(useCallback(() => backend.relationsList(false), [backend]), 60000);
  const customers = relations.data?.filter((r) => r.kind !== "leverancier") ?? [];
  const [relationId, setRelationId] = useState<number>(initial?.relation_id ?? 0);
  const [title, setTitle] = useState(initial?.title ?? "");
  const [intro, setIntro] = useState(initial?.intro ?? "");
  const [validDays, setValidDays] = useState(initial ? String(daysBetween(initial.created_on, initial.valid_until)) : "30");
  const [lines, setLines] = useState<DraftLine[]>(
    initial ? initial.lines.map((l) => ({ description: l.description, quantity: String(l.quantity), price: centsToInput(l.unit_cents), vat_code: l.vat_code })) : [emptyLine()],
  );
  const [error, setError] = useState<string | null>(null);
  const chosen = relationId || customers[0]?.id || 0;

  const parsed = lines.map((l) => ({ description: l.description, quantity: Number.parseInt(l.quantity, 10), unit_cents: parseEuroInput(l.price), vat_code: l.vat_code }));
  // Lege prijs telt als 0 in het voorlopige totaal; opslaan zonder prijs geeft een duidelijke melding
  const valid = parsed.every((l) => l.unit_cents !== undefined);
  const forTotal = parsed.map((l) => ({ ...l, quantity: Number.isFinite(l.quantity) ? l.quantity : 0, unit_cents: l.unit_cents ?? 0 }));
  const totals = valid ? invoiceTotals(forTotal as InvoiceLine[]) : null;
  const setLine = (i: number, patch: Partial<DraftLine>) => setLines(lines.map((l, j) => (j === i ? { ...l, ...patch } : l)));

  const save = async () => {
    setError(null);
    try {
      if (!valid || parsed.some((l) => l.unit_cents === null)) throw "Vul bij elke regel een geldige prijs in (bijv. 1200 of 85,50)";
      const q: NewQuote = { relation_id: chosen, title, intro, valid_days: Number.parseInt(validDays, 10) || 0, lines: parsed as InvoiceLine[] };
      const saved = initial ? await backend.quoteUpdate(initial.id, q) : await backend.quoteCreate(q);
      onDone(`Offerte ${saved.number} opgeslagen (${formatCents(saved.totals.total_cents)} incl. btw)`);
    } catch (e) {
      setError(errorText(e));
    }
  };

  if (relations.data && !customers.length) {
    return (
      <div className="card">
        <p>Voeg eerst een klant toe bij Relaties; een offerte hoort altijd bij een klant.</p>
        <button className="btn ghost" onClick={() => onDone(null)}>
          Sluiten
        </button>
      </div>
    );
  }

  return (
    <div className="card">
      <h3>{initial ? `Offerte ${initial.number} aanpassen` : "Nieuwe offerte"}</h3>
      <div className="form-grid">
        <label className="field">
          <span>Klant</span>
          <select value={chosen} onChange={(e) => setRelationId(Number(e.target.value))}>
            {customers.map((r) => (
              <option key={r.id} value={r.id}>
                {r.name}
              </option>
            ))}
          </select>
        </label>
        <label className="field wide">
          <span>Titel</span>
          <input value={title} onChange={(e) => setTitle(e.target.value)} placeholder="bijv. Nieuwe website" />
        </label>
        <label className="field">
          <span>Geldig (dagen)</span>
          <input type="number" min={1} max={365} value={validDays} onChange={(e) => setValidDays(e.target.value)} />
        </label>
        <label className="field wide">
          <span>Omschrijving (optioneel)</span>
          <textarea rows={3} value={intro} onChange={(e) => setIntro(e.target.value)} placeholder="Wat ga je doen, wat levert het op?" />
        </label>
      </div>
      <table className="log-table line-table">
        <thead>
          <tr>
            <th>Omschrijving</th>
            <th>Aantal</th>
            <th>Prijs per stuk excl. btw (€)</th>
            <th>Btw</th>
            <th />
          </tr>
        </thead>
        <tbody>
          {lines.map((l, i) => (
            <tr key={i}>
              <td>
                <input aria-label={`Omschrijving regel ${i + 1}`} value={l.description} onChange={(e) => setLine(i, { description: e.target.value })} />
              </td>
              <td>
                <input className="small-input" aria-label={`Aantal regel ${i + 1}`} value={l.quantity} onChange={(e) => setLine(i, { quantity: e.target.value })} />
              </td>
              <td>
                <input className="small-input" aria-label={`Prijs regel ${i + 1}`} value={l.price} onChange={(e) => setLine(i, { price: e.target.value })} placeholder="1200,00" />
              </td>
              <td>
                <select aria-label={`Btw regel ${i + 1}`} value={l.vat_code} onChange={(e) => setLine(i, { vat_code: e.target.value as InvoiceLine["vat_code"] })}>
                  <option value="hoog">21%</option>
                  <option value="laag">9%</option>
                  <option value="nul">0%</option>
                  <option value="verlegd">Btw verlegd (EU)</option>
                  <option value="geen">Vrijgesteld van btw</option>
                </select>
              </td>
              <td>
                {lines.length > 1 && (
                  <button className="btn ghost small" aria-label={`Regel ${i + 1} weghalen`} onClick={() => setLines(lines.filter((_, j) => j !== i))}>
                    <X size={14} aria-hidden />
                  </button>
                )}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
      <div className="row between">
        <button className="btn ghost small" onClick={() => setLines([...lines, emptyLine()])}>
          <Plus size={14} aria-hidden /> Regel toevoegen
        </button>
        <span>{totals ? `Totaal ${formatCents(totals.total_cents)} incl. btw` : "Controleer de prijzen"}</span>
      </div>
      <div className="row">
        <button className="btn primary" onClick={save}>
          {initial ? "Wijzigingen opslaan" : "Offerte opslaan"}
        </button>
        <button className="btn ghost" onClick={() => onDone(null)}>
          <X size={16} aria-hidden /> Annuleren
        </button>
      </div>
      {error && (
        <p className="error-text" role="status">
          {error}
        </p>
      )}
    </div>
  );
}

export function Quotes() {
  const { backend, navigate } = useApp();
  const quotes = usePolled(useCallback(() => backend.quotesList(), [backend]), 60000);
  const [form, setForm] = useState<Quote | "new" | null>(null);
  const [feedback, setFeedback] = useState<Feedback>(null);
  const [toInvoices, setToInvoices] = useState(false);

  const act = async (f: () => Promise<unknown>, ok: string) => {
    setFeedback(null);
    setToInvoices(false);
    try {
      const r = await f();
      setFeedback({ ok: true, text: typeof r === "string" ? r : ok });
      await quotes.reload();
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    }
  };
  const status = (q: Quote, s: QuoteStatus, text: string) => act(() => backend.quoteStatus(q.id, s), text);

  const [onlyAction, setOnlyAction] = useState(false);
  const allQuotes = quotes.data ?? [];
  const open = allQuotes.filter((q) => q.status === "verstuurd" && !q.expired);
  const expiredQuotes = allQuotes.filter((q) => q.status === "verstuurd" && q.expired);
  const acceptedReady = allQuotes.filter((q) => q.status === "geaccepteerd" && q.invoice_id === null);
  const actionQuotes = allQuotes.filter(
    (q) => (q.status === "verstuurd" && q.expired) || (q.status === "geaccepteerd" && q.invoice_id === null),
  );
  const visibleQuotes = onlyAction && actionQuotes.length > 0 ? actionQuotes : allQuotes;
  const actionDetails = [
    expiredQuotes.length
      ? `${expiredQuotes.length} verlopen (${formatCents(expiredQuotes.reduce((t, q) => t + q.totals.total_cents, 0))})`
      : null,
    acceptedReady.length
      ? `${acceptedReady.length} geaccepteerd en klaar om te factureren (${formatCents(acceptedReady.reduce((t, q) => t + q.totals.total_cents, 0))})`
      : null,
  ].filter(Boolean);

  return (
    <div className="stack">
      <p className="lead">
        Maak een offerte, bewaar hem als PDF en stuur hem naar je klant. Is de klant akkoord, dan wordt de offerte met één
        klik een <strong>conceptfactuur</strong>; versturen gaat via Facturen en wacht op jouw goedkeuring.
      </p>
      {actionQuotes.length > 0 && (
        <div className="card warning stack" role="status" aria-label="Offertes die aandacht vragen">
          <div className="row between wrap">
            <div>
              <strong>
                {actionQuotes.length === 1 ? "1 offerte vraagt actie" : `${actionQuotes.length} offertes vragen actie`}
              </strong>
              <p className="muted">{actionDetails.join(" · ")}.</p>
            </div>
            <button type="button" className="btn ghost" onClick={() => setOnlyAction((v) => !v)}>
              {onlyAction ? "Alle offertes tonen" : "Alleen actie nodig tonen"}
            </button>
          </div>
        </div>
      )}
      <div className="row between">
        <span className="muted">
          {open.length ? `${open.length} offerte(s) wachten op antwoord · ${formatCents(open.reduce((t, q) => t + q.totals.total_cents, 0))}` : ""}
        </span>
        <button className="btn primary" onClick={() => setForm("new")}>
          <Plus size={16} aria-hidden /> Nieuwe offerte
        </button>
      </div>

      {feedback && (
        <p className={feedback.ok ? "ok-text" : "error-text"} role="status">
          {feedback.text}{" "}
          {toInvoices && (
            <button className="link" onClick={() => navigate("invoices")}>
              Naar Facturen →
            </button>
          )}
        </p>
      )}

      {form && (
        <QuoteForm
          key={form === "new" ? "new" : form.id}
          initial={form === "new" ? null : form}
          onDone={(text) => {
            setForm(null);
            if (text) {
              setFeedback({ ok: true, text });
              void quotes.reload();
            }
          }}
        />
      )}

      {!allQuotes.length ? (
        <p className="muted">Nog geen offertes.</p>
      ) : (
        <div className="card">
          <table className="log-table">
            <thead>
              <tr>
                <th>Nummer</th>
                <th>Klant en titel</th>
                <th>Totaal</th>
                <th>Status</th>
                <th>Geldig tot</th>
                <th />
              </tr>
            </thead>
            <tbody>
              {visibleQuotes.map((q) => (
                <tr key={q.id}>
                  <td className="nowrap">{q.number}</td>
                  <td>
                    {q.relation_name}
                    <div className="muted">{q.title}</div>
                  </td>
                  <td className="nowrap">{formatCents(q.totals.total_cents)}</td>
                  <td>
                    <span className={`badge ${STATUS[q.status].tone}`}>{STATUS[q.status].label}</span>
                    {q.expired && <span className="badge demo"> verlopen</span>}
                  </td>
                  <td className="nowrap">{dateNl(q.valid_until)}</td>
                  <td className="row">
                    <button
                      className="btn ghost small"
                      aria-label={`PDF ${q.number}`}
                      onClick={() => act(async () => pdfMessage(await backend.quotePdf(q.id)), "")}
                    >
                      <FileText size={14} aria-hidden /> PDF
                    </button>
                    {q.status === "concept" && (
                      <>
                        <button className="btn ghost small" aria-label={`${q.number} aanpassen`} onClick={() => setForm(q)}>
                          <Pencil size={14} aria-hidden />
                        </button>
                        <button className="btn ghost small" onClick={() => status(q, "verstuurd", `${q.number} staat op verstuurd`)}>
                          <Send size={14} aria-hidden /> Verstuurd
                        </button>
                        <button className="btn ghost small" aria-label={`${q.number} verwijderen`} onClick={() => act(() => backend.quoteDelete(q.id), `${q.number} verwijderd`)}>
                          <Trash2 size={14} aria-hidden />
                        </button>
                      </>
                    )}
                    {(q.status === "concept" || q.status === "verstuurd") && (
                      <>
                        <button className="btn ghost small" aria-label={`${q.number} geaccepteerd`} onClick={() => status(q, "geaccepteerd", `${q.number} geaccepteerd`)}>
                          <Check size={14} aria-hidden /> Akkoord
                        </button>
                        <button className="btn ghost small" aria-label={`${q.number} afgewezen`} onClick={() => status(q, "afgewezen", `${q.number} afgewezen`)}>
                          <X size={14} aria-hidden /> Afgewezen
                        </button>
                      </>
                    )}
                    {q.status === "geaccepteerd" && (
                      <button
                        className="btn primary small"
                        aria-label={`Factuur maken van ${q.number}`}
                        onClick={() =>
                          act(async () => {
                            const inv = await backend.quoteInvoice(q.id);
                            setToInvoices(true);
                            return `Conceptfactuur voor ${inv.customer_name} gemaakt (${formatCents(inv.totals.total_cents)}). Controleer en verstuur hem bij Facturen.`;
                          }, "")
                        }
                      >
                        <Receipt size={14} aria-hidden /> Factuur maken
                      </button>
                    )}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
}
