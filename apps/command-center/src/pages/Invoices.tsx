import { useCallback, useEffect, useId, useState } from "react";
import { BellRing, FileText, Plus, Repeat, Send, ShieldCheck, Trash2, X } from "lucide-react";
import { useApp } from "../App";
import { ReminderChainTab } from "../components/ReminderChainTab";
import { RetainersTab } from "../components/RetainersTab";
import { errorText, invoiceTotals } from "../lib/api";
import { formatCents, parseEuroInput, pdfMessage, plainMissing } from "../lib/format";
import { Uitleg } from "../components/Uitleg";
import { usePolled } from "../lib/hooks";
import type { Invoice, InvoiceLine } from "../lib/types";

type Feedback = { ok: boolean; text: string } | null;

const STATUS: Record<Invoice["status"], { label: string; tone: string }> = {
  concept: { label: "Concept", tone: "off" },
  wacht: { label: "Wacht op goedkeuring", tone: "planned" },
  verstuurd: { label: "Verstuurd", tone: "ok" },
  betaald: { label: "Betaald", tone: "ok" },
};

const VAT_LABEL = { hoog: "21%", laag: "9%", nul: "0%", verlegd: "verlegd", geen: "vrijgesteld" } as const;

const dateNl = (day: string | null) =>
  day ? new Date(`${day}T12:00:00`).toLocaleDateString("nl-NL", { day: "numeric", month: "short", year: "numeric" }) : "–";

type DraftLine = { description: string; quantity: string; price: string; vat_code: InvoiceLine["vat_code"] };
const emptyLine = (): DraftLine => ({ description: "", quantity: "1", price: "", vat_code: "hoog" });

function NewInvoiceForm({ onCreated }: { onCreated: () => void }) {
  const { backend } = useApp();
  const [name, setName] = useState("");
  const [email, setEmail] = useState("");
  const [address, setAddress] = useState("");
  const [vatId, setVatId] = useState("");
  // Het label hoort bij het invoerveld; de "?"-knop staat ernaast, niet in het label (B343).
  const vatField = useId();
  const relations = usePolled(useCallback(() => backend.relationsList(false), [backend]), 60000);
  const customers = relations.data?.filter((r) => r.kind !== "leverancier") ?? [];
  // Klant uit Relaties gekozen → e-mail en adres invullen (alleen lege velden)
  const pickName = (value: string) => {
    setName(value);
    const r = customers.find((c) => c.name.toLowerCase() === value.trim().toLowerCase());
    if (r) {
      if (!email) setEmail(r.email);
      if (!address) setAddress(r.address);
      if (!vatId) setVatId(r.vat_id);
    }
  };
  const [notes, setNotes] = useState("");
  const [lines, setLines] = useState<DraftLine[]>([emptyLine()]);
  const [feedback, setFeedback] = useState<Feedback>(null);

  const parsed = lines.map((l) => ({
    description: l.description,
    quantity: Number.parseInt(l.quantity, 10),
    unit_cents: parseEuroInput(l.price),
    vat_code: l.vat_code,
  }));
  const valid = parsed.every((l) => Number.isInteger(l.quantity) && l.quantity > 0 && typeof l.unit_cents === "number");
  const t = valid ? invoiceTotals(parsed as InvoiceLine[]) : null;

  const setLine = (i: number, patch: Partial<DraftLine>) => setLines(lines.map((l, j) => (j === i ? { ...l, ...patch } : l)));

  const save = async () => {
    if (!valid) {
      setFeedback({ ok: false, text: "Controleer aantal en prijs van elke regel (bijv. 1 en 75,00)" });
      return;
    }
    try {
      await backend.invoiceCreate({
        customer_name: name,
        customer_email: email,
        customer_address: address,
        notes,
        lines: parsed as InvoiceLine[],
        customer_vat_id: vatId,
      });
      setFeedback({ ok: true, text: "Concept opgeslagen. Klik op Versturen om goedkeuring te vragen." });
      setName("");
      setEmail("");
      setAddress("");
      setVatId("");
      setNotes("");
      setLines([emptyLine()]);
      onCreated();
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    }
  };

  return (
    <div className="card">
      <h2>Nieuwe factuur</h2>
      <div className="form-grid">
        <label className="field">
          <span>Klant</span>
          <input list="invoice-customers" placeholder="Naam of bedrijf" value={name} onChange={(e) => pickName(e.target.value)} />
          <datalist id="invoice-customers">
            {customers.map((c) => (
              <option key={c.id} value={c.name} />
            ))}
          </datalist>
        </label>
        <label className="field">
          <span>E-mail klant</span>
          <input placeholder="klant@voorbeeld.nl" value={email} onChange={(e) => setEmail(e.target.value)} />
        </label>
        <label className="field wide">
          <span>Adres klant (optioneel)</span>
          <textarea rows={2} value={address} onChange={(e) => setAddress(e.target.value)} />
        </label>
        <div className="field">
          <span className="field-head">
            <label htmlFor={vatField}>Btw-nummer klant (verplicht bij verlegde btw)</label>
            <Uitleg term="verlegde btw">Verkoop je aan een bedrijf in een ander EU-land, dan rekent de klant zelf de btw af. Op jouw factuur staat dan 0% btw en het btw-nummer van de klant.</Uitleg>
          </span>
          <input id={vatField} placeholder="bijv. DE123456789" value={vatId} onChange={(e) => setVatId(e.target.value)} />
        </div>
      </div>

      <table className="log-table compact line-table">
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
                <input className="small-input" aria-label={`Prijs regel ${i + 1}`} placeholder="75,00" value={l.price} onChange={(e) => setLine(i, { price: e.target.value })} />
              </td>
              <td>
                <select aria-label={`Btw regel ${i + 1}`} value={l.vat_code} onChange={(e) => setLine(i, { vat_code: e.target.value as DraftLine["vat_code"] })}>
                  <option value="hoog">21%</option>
                  <option value="laag">9%</option>
                  <option value="nul">0%</option>
                  <option value="verlegd">Btw verlegd (EU-ondernemer)</option>
                  <option value="geen">Vrijgesteld van btw</option>
                </select>
              </td>
              <td>
                {lines.length > 1 && (
                  <button className="btn ghost small" aria-label={`Regel ${i + 1} verwijderen`} onClick={() => setLines(lines.filter((_, j) => j !== i))}>
                    <X size={14} aria-hidden />
                  </button>
                )}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
      {lines.some((l) => l.vat_code === "verlegd") && (
        <p className="muted">
          Btw verlegd: er komt geen btw op de factuur. ARNET zet het btw-nummer van je klant en de tekst "Btw verlegd" erop; de omzet komt
          in rubriek 3b en op de opgaaf ICP.
        </p>
      )}
      {lines.some((l) => l.vat_code === "geen") && (
        <p className="muted">
          Vrijgesteld van btw (bijv. onderwijs met een CRKBO-registratie): er komt geen btw op die regels en ARNET zet de verplichte
          vermelding op de factuur. Deze omzet komt niet in de btw-aangifte. Twijfel je of je vrijgesteld bent, vraag het je boekhouder.
        </p>
      )}
      <div className="row between">
        <button className="btn ghost small" onClick={() => setLines([...lines, emptyLine()])}>
          <Plus size={14} aria-hidden /> Regel toevoegen
        </button>
        {t && (
          <span>
            Subtotaal {formatCents(t.net_cents)}
            {t.vat.map(([code, , vat]) => (code === "geen" ? " · vrijgesteld van btw" : ` · btw ${VAT_LABEL[code as keyof typeof VAT_LABEL]} ${formatCents(vat)}`))} ·{" "}
            <strong>Totaal {formatCents(t.total_cents)}</strong>
          </span>
        )}
      </div>
      <label className="field">
        <span>Opmerking op de factuur (optioneel)</span>
        <input value={notes} onChange={(e) => setNotes(e.target.value)} />
      </label>
      <div className="row">
        <button className="btn primary" onClick={save}>
          Concept opslaan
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

export function Invoices() {
  const { backend, navigate, onChange, focus } = useApp();
  const [tab, setTab] = useState<"facturen" | "reminders" | "retainers">(
    focus === "reminders" ? "reminders" : focus === "retainers" ? "retainers" : "facturen",
  );
  useEffect(() => {
    if (focus === "reminders") setTab("reminders");
    else if (focus === "retainers") setTab("retainers");
  }, [focus]);
  const list = usePolled(useCallback(() => backend.invoicesList(), [backend]), 10000);
  const missing = usePolled(useCallback(() => backend.invoiceMissingSettings(), [backend]), 30000);
  const [feedback, setFeedback] = useState<Feedback>(null);
  const [onlyOverdue, setOnlyOverdue] = useState(false);
  const today = new Date().toISOString().slice(0, 10);
  const allInvoices = list.data ?? [];
  const overdueInvoices = allInvoices.filter((inv) => inv.status === "verstuurd" && inv.due_date !== null && inv.due_date < today);
  const overdueCents = overdueInvoices.reduce((sum, inv) => sum + inv.totals.total_cents, 0);
  const visibleInvoices = onlyOverdue && overdueInvoices.length > 0 ? overdueInvoices : allInvoices;

  const tabBar = (
    <div className="row" role="tablist" aria-label="Facturen onderdelen" style={{ flexWrap: "wrap", gap: 8 }}>
      <button
        type="button"
        role="tab"
        aria-selected={tab === "facturen"}
        className={tab === "facturen" ? "btn primary small" : "btn ghost small"}
        onClick={() => setTab("facturen")}
      >
        <FileText size={14} aria-hidden /> Facturen
      </button>
      <button
        type="button"
        role="tab"
        aria-selected={tab === "reminders"}
        className={tab === "reminders" ? "btn primary small" : "btn ghost small"}
        onClick={() => setTab("reminders")}
      >
        <BellRing size={14} aria-hidden /> Herinneringen-keten
      </button>
      <button
        type="button"
        role="tab"
        aria-selected={tab === "retainers"}
        className={tab === "retainers" ? "btn primary small" : "btn ghost small"}
        onClick={() => setTab("retainers")}
      >
        <Repeat size={14} aria-hidden /> Abonnementen (Retainers)
      </button>
    </div>
  );

  if (tab === "reminders") {
    return (
      <div className="stack">
        {tabBar}
        <ReminderChainTab />
      </div>
    );
  }
  if (tab === "retainers") {
    return (
      <div className="stack">
        {tabBar}
        <RetainersTab onInvoiceCreated={list.reload} />
      </div>
    );
  }

  const act = async (action: () => Promise<unknown>, ok: string) => {
    setFeedback(null);
    try {
      const r = await action();
      setFeedback({ ok: true, text: typeof r === "string" ? `${ok}: ${r}` : ok });
      onChange();
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    } finally {
      void list.reload();
    }
  };

  return (
    <div className="stack">
      {tabBar}
      <p className="lead">
        <ShieldCheck size={16} aria-hidden className="inline-icon" /> De Facturatie-agent verstuurt een factuur{" "}
        <strong>pas nadat jij hem hebt goedgekeurd</strong>, via je eigen e-mailadres, met de factuur als PDF. Het
        factuurnummer wordt pas toegekend bij het versturen, zodat de nummering doorloopt. Is een factuur te laat betaald,
        dan vraagt de agent of hij een herinnering mag sturen (maximaal twee).
      </p>

      {missing.data && missing.data.length > 0 && (
        <div className="card warning" role="note">
          <span>
            Om te kunnen versturen ontbreekt nog: {missing.data.map(plainMissing).join(", ")}.{" "}
            <button className="link" onClick={() => navigate("settings", "facturen")}>
              Vul dit in bij Instellingen
            </button>
          </span>
        </div>
      )}

      {overdueInvoices.length > 0 && (
        <div className="card warning stack" role="status" aria-label="Te late facturen">
          <div className="row between wrap">
            <div>
              <strong>
                {overdueInvoices.length === 1
                  ? `1 factuur is te laat (${formatCents(overdueCents)})`
                  : `${overdueInvoices.length} facturen zijn te laat (${formatCents(overdueCents)})`}
              </strong>
              <p className="muted">
                Controleer of de betaling al binnen is of stuur een herinnering (ARNET verstuurt nooit iets zonder jouw goedkeuring).
              </p>
            </div>
            <button type="button" className="btn ghost" onClick={() => setOnlyOverdue((v) => !v)}>
              {onlyOverdue ? "Alle facturen tonen" : "Alleen te late facturen tonen"}
            </button>
          </div>
        </div>
      )}

      <NewInvoiceForm onCreated={list.reload} />

      {feedback && (
        <p className={feedback.ok ? "ok-text" : "error-text"} role="status">
          {feedback.text}
        </p>
      )}

      <section>
        <h2 className="section-title">
          {onlyOverdue && overdueInvoices.length > 0 ? `Te late facturen (${overdueInvoices.length})` : "Facturen"}
        </h2>
        {allInvoices.length ? (
          <table className="log-table">
            <thead>
              <tr>
                <th>Nummer</th>
                <th>Klant</th>
                <th>Totaal</th>
                <th>Status</th>
                <th>Vervaldatum</th>
                <th />
              </tr>
            </thead>
            <tbody>
              {visibleInvoices.map((inv) => {
                const late = inv.status === "verstuurd" && inv.due_date !== null && inv.due_date < today;
                return (
                  <tr key={inv.id}>
                    <td className="nowrap">{inv.number ?? <span className="muted">concept</span>}</td>
                    <td>
                      {inv.customer_name}
                      <span className="muted block">{inv.customer_email}</span>
                      {inv.error && <span className="error-text block">{inv.error}</span>}
                    </td>
                    <td>{formatCents(inv.totals.total_cents)}</td>
                    <td className="nowrap">
                      <span className={`badge ${late ? "danger" : STATUS[inv.status].tone}`}>{late ? "Te laat" : STATUS[inv.status].label}</span>
                      {inv.reminders > 0 && <span className="muted block">{inv.reminders} herinnering(en)</span>}
                    </td>
                    <td className="nowrap">{dateNl(inv.due_date)}</td>
                    <td>
                      <div className="row nowrap">
                        {inv.status === "concept" && (
                          <>
                            <button className="btn primary small" onClick={() => act(() => backend.invoiceRequestSend(inv.id), "Goedkeuring gevraagd — keur hem goed bij Goedkeuringen")}>
                              <Send size={14} aria-hidden /> Versturen
                            </button>
                            <button className="btn ghost small" aria-label={`Concept ${inv.customer_name} verwijderen`} onClick={() => act(() => backend.invoiceDelete(inv.id), "Concept verwijderd")}>
                              <Trash2 size={14} aria-hidden />
                            </button>
                          </>
                        )}
                        {inv.status === "wacht" && (
                          <button className="link" onClick={() => navigate("approvals")}>
                            Naar Goedkeuringen
                          </button>
                        )}
                        {inv.status === "verstuurd" && (
                          <button className="btn ghost small" onClick={() => act(() => backend.invoiceMarkPaid(inv.id), "Gemarkeerd als betaald")}>
                            Betaald
                          </button>
                        )}
                        <button className="btn ghost small" aria-label={`PDF ${inv.number ?? inv.customer_name}`} onClick={() => act(async () => pdfMessage(await backend.invoicePreview(inv.id)), "Factuur")}>
                          <FileText size={14} aria-hidden /> PDF
                        </button>
                      </div>
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        ) : (
          <div className="card empty">
            <p>Nog geen facturen.</p>
          </div>
        )}
      </section>
    </div>
  );
}
