import { useCallback, useRef, useState } from "react";
import { Check, FileText, Plus, RotateCcw, ShieldCheck, Trash2, Upload, X } from "lucide-react";
import { useApp } from "../App";
import { COST_CATEGORIES, errorText, isReverseCharge, vatOn } from "../lib/api";
import { centsToInput, formatCents, parseEuroInput, readBase64 } from "../lib/format";
import { usePolled } from "../lib/hooks";
import type { NewPurchase, Purchase, VatCode } from "../lib/types";

type Feedback = { ok: boolean; text: string } | null;

const VAT_OPTIONS: [VatCode, string][] = [
  ["hoog", "21%"],
  ["laag", "9%"],
  ["nul", "0%"],
  ["verlegd", "Verlegd (EU)"],
  ["verlegd_buiten_eu", "Verlegd (buiten EU)"],
  ["geen", "Geen btw"],
];

const dayNl = (day: string) => new Date(`${day}T12:00:00`).toLocaleDateString("nl-NL", { day: "numeric", month: "short", year: "numeric" });
const todayIso = () => new Date().toISOString().slice(0, 10);

interface DraftLine {
  description: string;
  category: string;
  net: string;
  vat_code: VatCode;
  /** Leeg = ARNET rekent de btw uit */
  vat: string;
}

const emptyLine = (): DraftLine => ({ description: "", category: "Overige kosten", net: "", vat_code: "hoog", vat: "" });

/** Welk tarief past bij netto + btw (voor een voorstel uit een PDF). */
function guessCode(net: number, vat: number): VatCode {
  if (vat === 0) return "nul";
  for (const c of ["hoog", "laag"] as VatCode[]) if (Math.abs(vatOn(net, c) - vat) <= 2) return c;
  return "hoog";
}

function PurchaseForm({ onDone }: { onDone: (text: string | null) => void }) {
  const { backend } = useApp();
  const relations = usePolled(useCallback(() => backend.relationsList(false), [backend]), 60000);
  const suppliers = relations.data?.filter((r) => r.kind !== "klant") ?? [];
  const [relationId, setRelationId] = useState(0);
  const [number, setNumber] = useState("");
  const [invoiceDate, setInvoiceDate] = useState(todayIso());
  const [dueDate, setDueDate] = useState("");
  const [lines, setLines] = useState<DraftLine[]>([emptyLine()]);
  const [pdf, setPdf] = useState<{ name: string; data: string } | null>(null);
  const [note, setNote] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [reading, setReading] = useState(false);
  const fileRef = useRef<HTMLInputElement>(null);
  const chosen = relationId || suppliers[0]?.id || 0;
  // Zolang je hem niet zelf wijzigt: factuurdatum + betaaltermijn van de leverancier
  const paymentDays = suppliers.find((r) => r.id === chosen)?.payment_days ?? 30;
  const autoDue = (() => {
    const d = new Date(`${invoiceDate}T12:00:00`);
    if (Number.isNaN(d.getTime())) return "";
    d.setDate(d.getDate() + paymentDays);
    return d.toISOString().slice(0, 10);
  })();

  const parsed = lines.map((l) => {
    const net = parseEuroInput(l.net);
    const vatInput = parseEuroInput(l.vat);
    const vat = typeof net === "number" ? (typeof vatInput === "number" ? vatInput : vatOn(net, l.vat_code)) : null;
    return { ...l, netCents: net, vatCents: vat, vatTyped: typeof vatInput === "number" };
  });
  // Een leeg bedrag telt in het voorlopige totaal als 0; opslaan zonder bedrag geeft een duidelijke melding
  const valid = parsed.every((l) => l.netCents !== undefined && parseEuroInput(l.vat) !== undefined);
  const total = parsed.reduce((s, l) => s + (l.netCents ?? 0) + (isReverseCharge(l.vat_code) ? 0 : (l.vatCents ?? 0)), 0);
  const setLine = (i: number, patch: Partial<DraftLine>) => setLines(lines.map((l, j) => (j === i ? { ...l, ...patch } : l)));

  const readPdf = async (file: File | undefined) => {
    if (!file) return;
    setError(null);
    setNote(null);
    setReading(true);
    try {
      const data = await readBase64(file);
      setPdf({ name: file.name, data });
      const s = await backend.purchaseReadPdf(data);
      const found: string[] = [];
      if (s.relation_id) {
        setRelationId(s.relation_id);
        found.push("leverancier");
      }
      if (s.number) {
        setNumber(s.number);
        found.push("factuurnummer");
      }
      if (s.invoice_date) {
        setInvoiceDate(s.invoice_date);
        found.push("factuurdatum");
      }
      if (s.due_date) {
        setDueDate(s.due_date);
        found.push("vervaldatum");
      }
      if (s.total_cents) {
        const vat = s.vat_cents ?? 0;
        const net = s.total_cents - vat;
        if (net > 0) {
          setLines([{ ...lines[0], net: centsToInput(net), vat: vat ? centsToInput(vat) : "", vat_code: guessCode(net, vat) }]);
          found.push("bedrag");
        }
      }
      setNote(
        found.length
          ? `ARNET las uit de PDF: ${found.join(", ")}. Controleer alles; de PDF wordt bij de factuur bewaard.`
          : "ARNET kon niets herkennen in deze PDF; vul de gegevens zelf in. De PDF wordt wel bewaard.",
      );
      if (!s.relation_id && s.iban) setNote((n) => `${n} IBAN op de factuur: ${s.iban} (nog geen leverancier met dit IBAN).`);
    } catch (e) {
      setNote(errorText(e));
    } finally {
      setReading(false);
      if (fileRef.current) fileRef.current.value = "";
    }
  };

  const save = async () => {
    setError(null);
    try {
      if (!valid || parsed.some((l) => typeof l.netCents !== "number")) throw "Vul bij elke regel een geldig bedrag in (bijv. 100 of 85,50)";
      const p: NewPurchase = {
        relation_id: chosen,
        number,
        invoice_date: invoiceDate,
        due_date: dueDate || null,
        description: "",
        lines: parsed.map((l) => ({ description: l.description, category: l.category, net_cents: l.netCents as number, vat_code: l.vat_code, vat_cents: l.vatTyped ? l.vatCents : null })),
        attachment: pdf?.data ?? null,
      };
      const saved = await backend.purchaseCreate(p);
      onDone(`Inkoopfactuur ${saved.number} van ${saved.supplier} geboekt (${formatCents(saved.total_cents)}, te betalen vóór ${dayNl(saved.due_date)})`);
    } catch (e) {
      setError(errorText(e));
    }
  };

  if (relations.data && !suppliers.length) {
    return (
      <div className="card">
        <p>Voeg eerst een leverancier toe bij Relaties (soort: leverancier of beide). Met zijn IBAN herkent ARNET later de betaling.</p>
        <button className="btn ghost" onClick={() => onDone(null)}>
          Sluiten
        </button>
      </div>
    );
  }

  return (
    <div className="card">
      <h3>Inkoopfactuur toevoegen</h3>
      <div className="row">
        <input ref={fileRef} type="file" accept=".pdf,application/pdf" aria-label="PDF van de factuur kiezen" hidden onChange={(e) => readPdf(e.target.files?.[0])} />
        <button className="btn ghost" disabled={reading} onClick={() => fileRef.current?.click()}>
          <Upload size={16} aria-hidden /> {reading ? "Lezen…" : pdf ? "Andere PDF" : "PDF van de leverancier (optioneel)"}
        </button>
        {pdf && (
          <span className="muted">
            <FileText size={14} aria-hidden className="inline-icon" /> {pdf.name}
          </span>
        )}
      </div>
      {note && (
        <p className="muted" role="status">
          {note}
        </p>
      )}
      <div className="form-grid">
        <label className="field">
          <span>Leverancier</span>
          <select value={chosen} onChange={(e) => setRelationId(Number(e.target.value))}>
            {suppliers.map((r) => (
              <option key={r.id} value={r.id}>
                {r.name}
              </option>
            ))}
          </select>
        </label>
        <label className="field">
          <span>Factuurnummer van de leverancier</span>
          <input value={number} onChange={(e) => setNumber(e.target.value)} placeholder="bijv. F-2026-118" />
        </label>
        <label className="field">
          <span>Factuurdatum</span>
          <input type="date" value={invoiceDate} onChange={(e) => setInvoiceDate(e.target.value)} />
        </label>
        <label className="field">
          <span>Vervaldatum ({dueDate ? "zelf ingevuld" : `${paymentDays} dagen betaaltermijn`})</span>
          <input type="date" value={dueDate || autoDue} onChange={(e) => setDueDate(e.target.value)} />
        </label>
      </div>
      <table className="log-table line-table">
        <thead>
          <tr>
            <th>Omschrijving</th>
            <th>Categorie</th>
            <th>Bedrag excl. btw (€)</th>
            <th>Btw</th>
            <th>Btw-bedrag (€)</th>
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
                <select aria-label={`Categorie regel ${i + 1}`} value={l.category} onChange={(e) => setLine(i, { category: e.target.value })}>
                  {COST_CATEGORIES.map((c) => (
                    <option key={c} value={c}>
                      {c}
                    </option>
                  ))}
                </select>
              </td>
              <td>
                <input className="small-input" aria-label={`Bedrag regel ${i + 1}`} value={l.net} onChange={(e) => setLine(i, { net: e.target.value })} placeholder="100,00" />
              </td>
              <td>
                <select aria-label={`Btw regel ${i + 1}`} value={l.vat_code} onChange={(e) => setLine(i, { vat_code: e.target.value as VatCode, vat: "" })}>
                  {VAT_OPTIONS.map(([c, label]) => (
                    <option key={c} value={c}>
                      {label}
                    </option>
                  ))}
                </select>
              </td>
              <td>
                <input
                  className="small-input"
                  aria-label={`Btw-bedrag regel ${i + 1}`}
                  value={l.vat}
                  onChange={(e) => setLine(i, { vat: e.target.value })}
                  placeholder={parsed[i].vatCents !== null ? centsToInput(parsed[i].vatCents) : ""}
                />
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
        <span>{valid ? `Te betalen ${formatCents(total)}` : "Controleer de bedragen"}</span>
      </div>
      {parsed.some((l) => isReverseCharge(l.vat_code)) && (
        <p className="muted">Bij verlegde btw betaal je de leverancier zonder btw; je geeft de btw zelf aan én trekt hem weer af.</p>
      )}
      <div className="row">
        <button className="btn primary" onClick={save}>
          Inkoopfactuur boeken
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

function PayForm({ purchase, onDone }: { purchase: Purchase; onDone: (text: string | null) => void }) {
  const { backend } = useApp();
  const [day, setDay] = useState(todayIso());
  const [error, setError] = useState<string | null>(null);
  const save = async () => {
    try {
      await backend.purchasePaid(purchase.id, day);
      onDone(`Inkoopfactuur ${purchase.number} van ${purchase.supplier} staat op betaald (${dayNl(day)})`);
    } catch (e) {
      setError(errorText(e));
    }
  };
  return (
    <div className="card">
      <h3>
        {purchase.supplier} {purchase.number} op betaald zetten ({formatCents(purchase.total_cents)})
      </h3>
      <p className="muted">
        Tip: lees liever je bankafschrift in; dan koppelt ARNET de betaling zelf met de juiste datum. ARNET maakt nooit zelf geld over.
      </p>
      <div className="row">
        <label className="field">
          <span>Betaald op</span>
          <input type="date" value={day} onChange={(e) => setDay(e.target.value)} />
        </label>
      </div>
      <div className="row">
        <button className="btn primary" onClick={save}>
          <Check size={16} aria-hidden /> Op betaald zetten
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

export function Purchases() {
  const { backend } = useApp();
  const [all, setAll] = useState(false);
  const list = usePolled(useCallback(() => backend.purchasesList(!all), [backend, all]), 60000);
  const summary = usePolled(useCallback(() => backend.purchasesSummary(), [backend]), 60000);
  const [feedback, setFeedback] = useState<Feedback>(null);
  const [onlyOverdue, setOnlyOverdue] = useState(false);
  const [form, setForm] = useState<{ kind: "new" } | { kind: "pay"; purchase: Purchase } | null>(null);

  const reload = async () => {
    await Promise.all([list.reload(), summary.reload()]);
  };
  const done = (text: string | null) => {
    setForm(null);
    if (text) {
      setFeedback({ ok: true, text });
      void reload();
    }
  };
  const act = async (fn: () => Promise<void>, text: string) => {
    try {
      await fn();
      setFeedback({ ok: true, text });
      await reload();
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    }
  };

  const s = summary.data;
  const rows = list.data ?? [];
  const overdueRows = rows.filter((p) => !p.paid_at && p.overdue);
  const overdueTotal = overdueRows.reduce((sum, p) => sum + p.total_cents, 0);
  const visibleRows = onlyOverdue && overdueRows.length > 0 ? overdueRows : rows;
  return (
    <div className="stack">
      <p className="lead">
        <ShieldCheck size={16} aria-hidden className="inline-icon" /> Facturen van je leveranciers. ARNET boekt ze in het kasboek (de btw telt
        mee als voorbelasting) en houdt bij wat je nog moet betalen. Betalen doe je zelf in je bankapp; ARNET maakt <strong>nooit</strong> geld over.
      </p>

      {overdueRows.length > 0 && (
        <div className="card warning stack" role="status" aria-label="Te late inkoopfacturen">
          <div className="row between wrap">
            <div>
              <strong>
                {overdueRows.length === 1
                  ? `1 inkoopfactuur is te laat (${formatCents(overdueTotal)})`
                  : `${overdueRows.length} inkoopfacturen zijn te laat (${formatCents(overdueTotal)})`}
              </strong>
              <p className="muted">
                Controleer en betaal ze zelf via je bank en markeer ze daarna als betaald (of lees je bankafschrift in). ARNET betaalt nooit zelf.
              </p>
            </div>
            <button type="button" className="btn ghost" onClick={() => setOnlyOverdue((v) => !v)}>
              {onlyOverdue ? (all ? "Alle inkoopfacturen tonen" : "Alle openstaande tonen") : "Alleen te late tonen"}
            </button>
          </div>
        </div>
      )}

      <section className="grid three">
        <div className="card">
          <div className="card-label">Nog te betalen</div>
          <div className="kpi">{s ? formatCents(s.open_cents) : "–"}</div>
          <div className="card-note">{s ? `${s.open_count} factu${s.open_count === 1 ? "ur" : "ren"}` : ""}</div>
        </div>
        <div className="card">
          <div className="card-label">Te laat</div>
          <div className={`kpi ${s?.overdue_count ? "error-text" : ""}`}>{s ? formatCents(s.overdue_cents) : "–"}</div>
          <div className="card-note">
            {s ? `${s.overdue_count} te laat · ${s.due_soon_count} binnen 7 dagen (${formatCents(s.due_soon_cents)})` : ""}
          </div>
        </div>
        <div className="card">
          <div className="card-label">Hoe lang staan ze open (dagen sinds factuurdatum)</div>
          {s && (
            <table className="log-table compact">
              <tbody>
                {["0–30", "31–60", "61–90", "ouder"].map((label, i) => (
                  <tr key={label}>
                    <td>{label}</td>
                    <td className="nowrap">{formatCents(s.aging_cents[i])}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
        </div>
      </section>

      {feedback && (
        <p className={feedback.ok ? "ok-text" : "error-text"} role="status">
          {feedback.text}
        </p>
      )}

      {form?.kind === "new" && <PurchaseForm onDone={done} />}
      {form?.kind === "pay" && <PayForm key={form.purchase.id} purchase={form.purchase} onDone={done} />}

      <section className="stack">
        <div className="row between">
          <h2 className="section-title">
            {onlyOverdue && overdueRows.length > 0
              ? `Te late inkoopfacturen (${overdueRows.length})`
              : all
                ? "Alle inkoopfacturen"
                : "Openstaand"}
          </h2>
          <div className="row">
            <label className="row">
              <input
                type="checkbox"
                checked={all}
                onChange={(e) => {
                  setAll(e.target.checked);
                  setOnlyOverdue(false);
                }}
              />{" "}
              Ook betaalde
            </label>
            {form?.kind !== "new" && (
              <button className="btn primary" onClick={() => setForm({ kind: "new" })}>
                <Plus size={16} aria-hidden /> Inkoopfactuur toevoegen
              </button>
            )}
          </div>
        </div>
        {!rows.length ? (
          <p className="muted">{all ? "Nog geen inkoopfacturen." : "Je hebt geen openstaande inkoopfacturen."}</p>
        ) : (
          <div className="card">
            <table className="log-table">
              <thead>
                <tr>
                  <th>Vervalt</th>
                  <th>Leverancier</th>
                  <th>Bedrag</th>
                  <th>Status</th>
                  <th />
                </tr>
              </thead>
              <tbody>
                {visibleRows.map((p) => (
                  <tr key={p.id}>
                    <td className="nowrap">{dayNl(p.due_date)}</td>
                    <td>
                      {p.supplier}
                      <div className="muted">
                        {p.number} · {dayNl(p.invoice_date)} · {p.lines.map((l) => l.category).filter((c, i, a) => a.indexOf(c) === i).join(", ")}
                      </div>
                    </td>
                    <td className="nowrap">
                      {formatCents(p.total_cents)}
                      <div className="muted">btw {formatCents(p.vat_cents)}</div>
                    </td>
                    <td className="nowrap">
                      {p.paid_at ? (
                        <span className="badge ok">betaald {dayNl(p.paid_at.slice(0, 10))}</span>
                      ) : p.overdue ? (
                        <span className="badge danger">te laat</span>
                      ) : (
                        <span className="badge">open</span>
                      )}
                    </td>
                    <td className="nowrap">
                      {p.has_attachment && (
                        <button className="btn ghost small" aria-label={`PDF ${p.number} openen`} onClick={() => act(() => backend.purchaseOpenAttachment(p.id), `PDF van ${p.number} geopend`)}>
                          <FileText size={14} aria-hidden />
                        </button>
                      )}
                      {p.paid_at ? (
                        <button className="btn ghost small" aria-label={`${p.number} weer open zetten`} onClick={() => act(() => backend.purchaseUnpaid(p.id), `${p.number} staat weer open`)}>
                          <RotateCcw size={14} aria-hidden /> Weer open
                        </button>
                      ) : (
                        <>
                          <button className="btn ghost small" aria-label={`${p.number} betaald`} onClick={() => setForm({ kind: "pay", purchase: p })}>
                            <Check size={14} aria-hidden /> Betaald
                          </button>
                          <button
                            className="btn ghost small"
                            aria-label={`${p.number} verwijderen`}
                            onClick={() => act(() => backend.purchaseDelete(p.id), `Inkoopfactuur ${p.number} verwijderd (ook uit het kasboek)`)}
                          >
                            <Trash2 size={14} aria-hidden />
                          </button>
                        </>
                      )}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </section>
    </div>
  );
}
