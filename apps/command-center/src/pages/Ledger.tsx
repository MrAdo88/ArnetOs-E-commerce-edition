import { useCallback, useState } from "react";
import { FileDown, Plus, Scale, Trash2, X } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { formatCents, parseEuroInput } from "../lib/format";
import { usePolled } from "../lib/hooks";
import type { AccountKind, AccountTotal, LedgerLine } from "../lib/types";

type Tab = "wv" | "balans" | "kaart" | "memoriaal";
type Feedback = { ok: boolean; text: string } | null;

const year = new Date().getFullYear();
const todayIso = () => new Date().toISOString().slice(0, 10);

/** Periodes: dit jaar, vorig jaar en de kwartalen van dit jaar. */
const PERIODS: { label: string; from: string; until: string }[] = [
  { label: `Heel ${year}`, from: `${year}-01-01`, until: `${year}-12-31` },
  ...[1, 2, 3, 4].map((q) => ({
    label: `${year} kwartaal ${q}`,
    from: `${year}-${String(q * 3 - 2).padStart(2, "0")}-01`,
    until: `${year}-${String(q * 3).padStart(2, "0")}-${q === 1 || q === 4 ? "31" : "30"}`,
  })),
  { label: `Heel ${year - 1}`, from: `${year - 1}-01-01`, until: `${year - 1}-12-31` },
];

const SOURCE: Record<string, string> = {
  kasboek: "Kasboek",
  "factuur-betaald": "Betaling factuur",
  memoriaal: "Memoriaal",
  beginbalans: "Beginbalans",
  bank: "Bank",
  "btw-aangifte": "Btw-aangifte",
  "inkoop-betaald": "Betaling inkoopfactuur",
};

const dayNl = (day: string) => new Date(`${day}T12:00:00`).toLocaleDateString("nl-NL", { day: "numeric", month: "short", year: "numeric" });

function Rows({ items }: { items: AccountTotal[] }) {
  return (
    <>
      {items.map((a) => (
        <tr key={a.account}>
          <td className="muted nowrap">{a.account}</td>
          <td>{a.name}</td>
          <td className="nowrap">{formatCents(a.balance_cents)}</td>
        </tr>
      ))}
    </>
  );
}

function ProfitLossView({ from, until }: { from: string; until: string }) {
  const { backend } = useApp();
  const pl = usePolled(useCallback(() => backend.ledgerProfitLoss(from, until), [backend, from, until]), 60000);
  const p = pl.data;
  if (!p) return <p className="muted">Laden…</p>;
  return (
    <div className="card">
      <table className="log-table">
        <tbody>
          <tr>
            <th colSpan={3}>Opbrengsten</th>
          </tr>
          <Rows items={p.revenue} />
          <tr>
            <td />
            <td>
              <strong>Totaal opbrengsten</strong>
            </td>
            <td className="nowrap">
              <strong>{formatCents(p.revenue_cents)}</strong>
            </td>
          </tr>
          <tr>
            <th colSpan={3}>Kosten</th>
          </tr>
          <Rows items={p.costs} />
          <tr>
            <td />
            <td>
              <strong>Totaal kosten</strong>
            </td>
            <td className="nowrap">
              <strong>{formatCents(p.costs_cents)}</strong>
            </td>
          </tr>
          <tr>
            <td />
            <td>
              <strong>{p.result_cents >= 0 ? "Winst" : "Verlies"}</strong>
            </td>
            <td className={`nowrap ${p.result_cents >= 0 ? "ok-text" : "error-text"}`} aria-label="Resultaat">
              <strong>{formatCents(p.result_cents)}</strong>
            </td>
          </tr>
        </tbody>
      </table>
      <p className="card-note">Bedragen zonder btw. Winst vóór belasting (inkomstenbelasting of vennootschapsbelasting).</p>
    </div>
  );
}

function BalanceView({ at }: { at: string }) {
  const { backend } = useApp();
  const bs = usePolled(useCallback(() => backend.ledgerBalance(at), [backend, at]), 60000);
  const b = bs.data;
  if (!b) return <p className="muted">Laden…</p>;
  return (
    <div className="grid two">
      <div className="card">
        <div className="card-label">Activa (wat je hebt en tegoed hebt)</div>
        <table className="log-table">
          <tbody>
            <Rows items={b.activa} />
            <tr>
              <td />
              <td>
                <strong>Totaal</strong>
              </td>
              <td className="nowrap" aria-label="Totaal activa">
                <strong>{formatCents(b.activa_cents)}</strong>
              </td>
            </tr>
          </tbody>
        </table>
      </div>
      <div className="card">
        <div className="card-label">Passiva (eigen vermogen en wat je nog moet betalen)</div>
        <table className="log-table">
          <tbody>
            <Rows items={b.passiva} />
            <tr>
              <td />
              <td>Resultaat (winst of verlies tot nu toe)</td>
              <td className="nowrap">{formatCents(b.result_cents)}</td>
            </tr>
            <tr>
              <td />
              <td>
                <strong>Totaal</strong>
              </td>
              <td className="nowrap" aria-label="Totaal passiva">
                <strong>{formatCents(b.passiva_cents)}</strong>
              </td>
            </tr>
          </tbody>
        </table>
      </div>
      <p className={b.activa_cents === b.passiva_cents ? "ok-text" : "error-text"} role="note">
        <Scale size={14} aria-hidden className="inline-icon" />{" "}
        {b.activa_cents === b.passiva_cents ? "De balans sluit: activa en passiva zijn gelijk." : "Let op: de balans sluit niet. Neem contact op met je boekhouder."}
      </p>
    </div>
  );
}

function CardView({ from, until, accounts }: { from: string; until: string; accounts: [string, string, AccountKind][] }) {
  const { backend } = useApp();
  const [account, setAccount] = useState("1100");
  const card = usePolled(useCallback(() => backend.ledgerCard(account, from, until), [backend, account, from, until]), 60000);
  const c = card.data;
  return (
    <div className="card">
      <label className="field">
        <span>Rekening</span>
        <select aria-label="Grootboekrekening" value={account} onChange={(e) => setAccount(e.target.value)}>
          {accounts.map(([code, name]) => (
            <option key={code} value={code}>
              {code} {name}
            </option>
          ))}
        </select>
      </label>
      {c && (
        <table className="log-table">
          <thead>
            <tr>
              <th>Datum</th>
              <th>Omschrijving</th>
              <th>Debet</th>
              <th>Credit</th>
              <th>Saldo</th>
            </tr>
          </thead>
          <tbody>
            <tr>
              <td />
              <td className="muted">Beginsaldo</td>
              <td />
              <td />
              <td className="nowrap">{formatCents(c.opening_cents)}</td>
            </tr>
            {c.lines.map((l, i) => (
              <tr key={i}>
                <td className="nowrap">{dayNl(l.day)}</td>
                <td>
                  {l.description}
                  <div className="muted">{SOURCE[l.source] ?? l.source}</div>
                </td>
                <td className="nowrap">{l.debit_cents ? formatCents(l.debit_cents) : ""}</td>
                <td className="nowrap">{l.credit_cents ? formatCents(l.credit_cents) : ""}</td>
                <td className="nowrap">{formatCents(l.balance_cents)}</td>
              </tr>
            ))}
            <tr>
              <td />
              <td>
                <strong>Eindsaldo</strong>
              </td>
              <td />
              <td />
              <td className="nowrap">
                <strong>{formatCents(c.closing_cents)}</strong>
              </td>
            </tr>
          </tbody>
        </table>
      )}
    </div>
  );
}

type DraftLine = { account: string; debit: string; credit: string };

function JournalForm({ accounts, onDone }: { accounts: [string, string, AccountKind][]; onDone: (text: string | null) => void }) {
  const { backend } = useApp();
  const [day, setDay] = useState(todayIso());
  const [description, setDescription] = useState("");
  const [opening, setOpening] = useState(false);
  const [lines, setLines] = useState<DraftLine[]>([
    { account: "1100", debit: "", credit: "" },
    { account: "0500", debit: "", credit: "" },
  ]);
  const [error, setError] = useState<string | null>(null);
  const set = (i: number, patch: Partial<DraftLine>) => setLines(lines.map((l, j) => (j === i ? { ...l, ...patch } : l)));
  const cents = (t: string) => parseEuroInput(t) ?? 0;
  const debit = lines.reduce((s, l) => s + (cents(l.debit) || 0), 0);
  const credit = lines.reduce((s, l) => s + (cents(l.credit) || 0), 0);

  const useOpening = () => {
    setOpening(true);
    setDay(`${year}-01-01`);
    setDescription(`Beginbalans ${year}`);
    setLines([
      { account: "1100", debit: "", credit: "" },
      { account: "0500", debit: "", credit: "" },
    ]);
  };

  const save = async () => {
    setError(null);
    try {
      if (lines.some((l) => parseEuroInput(l.debit) === undefined || parseEuroInput(l.credit) === undefined)) throw "Controleer de bedragen (bijv. 1250 of 12,50)";
      const parsed: LedgerLine[] = lines
        .map((l) => ({ account: l.account, debit_cents: cents(l.debit), credit_cents: cents(l.credit) }))
        .filter((l) => l.debit_cents || l.credit_cents);
      await backend.ledgerAddJournal({ day, description, lines: parsed }, opening);
      onDone(`${opening ? "Beginbalans" : "Memoriaalboeking"} opgeslagen (${formatCents(debit)})`);
    } catch (e) {
      setError(errorText(e));
    }
  };

  return (
    <div className="card">
      <div className="row between">
        <h3>{opening ? "Beginbalans" : "Memoriaalboeking"}</h3>
        {!opening && (
          <button className="btn ghost small" onClick={useOpening}>
            Beginbalans invullen
          </button>
        )}
      </div>
      <p className="muted">
        {opening
          ? "Vul het saldo van je bankrekening(en) op de startdatum in als debet bij Bank, en hetzelfde bedrag als credit bij Eigen vermogen. Heb je ook openstaande facturen of schulden, voeg dan regels toe."
          : "Voor wat niet via kasboek, facturen of bank gaat: bijv. een privé-opname, de btw-betaling, een lening of afschrijving. Debet en credit moeten gelijk zijn."}
      </p>
      <div className="form-grid">
        <label className="field">
          <span>Datum</span>
          <input type="date" value={day} onChange={(e) => setDay(e.target.value)} />
        </label>
        <label className="field wide">
          <span>Omschrijving</span>
          <input value={description} onChange={(e) => setDescription(e.target.value)} />
        </label>
      </div>
      <table className="log-table">
        <thead>
          <tr>
            <th>Rekening</th>
            <th>Debet (€)</th>
            <th>Credit (€)</th>
            <th />
          </tr>
        </thead>
        <tbody>
          {lines.map((l, i) => (
            <tr key={i}>
              <td>
                <select aria-label={`Rekening regel ${i + 1}`} value={l.account} onChange={(e) => set(i, { account: e.target.value })}>
                  {accounts.map(([code, name]) => (
                    <option key={code} value={code}>
                      {code} {name}
                    </option>
                  ))}
                </select>
              </td>
              <td>
                <input className="small-input" aria-label={`Debet regel ${i + 1}`} value={l.debit} onChange={(e) => set(i, { debit: e.target.value, credit: e.target.value ? "" : l.credit })} />
              </td>
              <td>
                <input className="small-input" aria-label={`Credit regel ${i + 1}`} value={l.credit} onChange={(e) => set(i, { credit: e.target.value, debit: e.target.value ? "" : l.debit })} />
              </td>
              <td>
                {lines.length > 2 && (
                  <button className="btn ghost small" aria-label={`Regel ${i + 1} weghalen`} onClick={() => setLines(lines.filter((_, j) => j !== i))}>
                    <X size={14} aria-hidden />
                  </button>
                )}
              </td>
            </tr>
          ))}
          <tr>
            <td>
              <button className="btn ghost small" onClick={() => setLines([...lines, { account: "4990", debit: "", credit: "" }])}>
                <Plus size={14} aria-hidden /> Regel
              </button>
            </td>
            <td className="nowrap">{formatCents(debit)}</td>
            <td className="nowrap">{formatCents(credit)}</td>
            <td className={debit === credit && debit > 0 ? "ok-text" : "muted"}>{debit === credit && debit > 0 ? "in balans" : `verschil ${formatCents(Math.abs(debit - credit))}`}</td>
          </tr>
        </tbody>
      </table>
      <div className="row">
        <button className="btn primary" onClick={save}>
          Boeken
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

function JournalsView({ accounts, onChanged }: { accounts: [string, string, AccountKind][]; onChanged: () => void }) {
  const { backend } = useApp();
  const list = usePolled(useCallback(() => backend.ledgerJournals(), [backend]), 60000);
  const [form, setForm] = useState(false);
  const [feedback, setFeedback] = useState<Feedback>(null);
  const name = (code: string) => accounts.find((a) => a[0] === code)?.[1] ?? code;
  return (
    <div className="stack">
      {feedback && (
        <p className={feedback.ok ? "ok-text" : "error-text"} role="status">
          {feedback.text}
        </p>
      )}
      {form ? (
        <JournalForm
          accounts={accounts}
          onDone={(text) => {
            setForm(false);
            if (text) {
              setFeedback({ ok: true, text });
              void list.reload();
              onChanged();
            }
          }}
        />
      ) : (
        <div className="row">
          <button className="btn primary" onClick={() => setForm(true)}>
            <Plus size={16} aria-hidden /> Nieuwe boeking
          </button>
        </div>
      )}
      {!list.data?.length ? (
        <p className="muted">Nog geen memoriaalboekingen. Begin met de beginbalans: het saldo van je bank op de startdatum.</p>
      ) : (
        <div className="card">
          <table className="log-table">
            <tbody>
              {list.data.map((j) => (
                <tr key={j.journal_id}>
                  <td className="nowrap">{dayNl(j.day)}</td>
                  <td>
                    {j.description}
                    <div className="muted">
                      {SOURCE[j.source] ?? j.source} ·{" "}
                      {j.lines.map((l) => `${l.account} ${name(l.account)} ${l.debit_cents ? "D " + formatCents(l.debit_cents) : "C " + formatCents(l.credit_cents)}`).join(" · ")}
                    </div>
                  </td>
                  <td>
                    {j.source !== "btw-aangifte" && (
                    <button
                      className="btn ghost small"
                      aria-label={`Boeking ${j.description} verwijderen`}
                      onClick={async () => {
                        try {
                          await backend.ledgerDeleteJournal(j.journal_id!);
                          setFeedback({ ok: true, text: "Boeking verwijderd" });
                          await list.reload();
                          onChanged();
                        } catch (e) {
                          setFeedback({ ok: false, text: errorText(e) });
                        }
                      }}
                    >
                      <Trash2 size={14} aria-hidden />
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

/** Auditfile (XAF 3.2) voor de accountant of de Belastingdienst. */
function Auditfile() {
  const { backend } = useApp();
  const [auditYear, setAuditYear] = useState(year);
  const [busy, setBusy] = useState(false);
  const [feedback, setFeedback] = useState<Feedback>(null);
  const make = async () => {
    setBusy(true);
    setFeedback(null);
    try {
      setFeedback({ ok: true, text: `Opgeslagen: ${await backend.auditfileExport(auditYear)}` });
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };
  return (
    <section className="card">
      <h3>Bestand voor je accountant (auditfile)</h3>
      <p className="muted">
        Een auditfile (XAF 3.2) is de standaard waarmee je accountant of de Belastingdienst je hele administratie van een jaar in één
        bestand inleest: relaties, rekeningschema, beginbalans en alle boekingen per dagboek. Je bestand blijft op je eigen pc; jij
        bepaalt aan wie je het geeft.
      </p>
      <div className="row">
        <label className="field">
          <span>Boekjaar</span>
          <select aria-label="Boekjaar" value={auditYear} onChange={(e) => setAuditYear(Number(e.target.value))}>
            {[year, year - 1, year - 2].map((y) => (
              <option key={y} value={y}>
                {y}
              </option>
            ))}
          </select>
        </label>
        <button className="btn primary" disabled={busy} onClick={make}>
          <FileDown size={16} aria-hidden /> {busy ? "Bezig…" : "Auditfile maken"}
        </button>
      </div>
      {feedback && (
        <p className={feedback.ok ? "ok-text" : "error-text"} role="status">
          {feedback.text}
        </p>
      )}
    </section>
  );
}

export function Ledger() {
  const { backend } = useApp();
  const accounts = usePolled(useCallback(() => backend.ledgerAccounts(), [backend]), 600000);
  const check = usePolled(useCallback(() => backend.ledgerBankCheck(), [backend]), 60000);
  const [tab, setTab] = useState<Tab>("wv");
  const [period, setPeriod] = useState(0);
  const p = PERIODS[period];
  const c = check.data;

  return (
    <div className="stack">
      <p className="lead">
        Je administratie in dubbel boekhouden, zoals een boekhouder het ziet. ARNET maakt de boekingen zelf uit je kasboek,
        facturen en bank; je hoeft niets over te typen. Alleen bijzondere boekingen (beginbalans, privé, lening) voer je
        zelf in bij Memoriaal. De btw gaat vanzelf naar 1540 Af te dragen btw zodra je een aangifte op ingediend zet.
      </p>

      {c && c.difference_cents !== null && (
        <div className={`card ${c.difference_cents === 0 ? "" : "warning"}`} role="note">
          {c.difference_cents === 0
            ? `Aansluiting bank: het grootboek klopt met je afschrift (${formatCents(c.ledger_cents)} op ${dayNl(c.statement_day!)}).`
            : `Aansluiting bank: volgens je afschrift staat er ${formatCents(c.statement_cents!)} op ${dayNl(c.statement_day!)}, in het grootboek ${formatCents(c.ledger_cents)} (verschil ${formatCents(c.difference_cents)}). Staat de beginbalans erin, en zijn alle transacties bij Bank verwerkt?`}
        </div>
      )}

      <div className="row between">
        <div className="row" role="tablist">
          {(
            [
              ["wv", "Winst en verlies"],
              ["balans", "Balans"],
              ["kaart", "Grootboekkaart"],
              ["memoriaal", "Memoriaal"],
            ] as [Tab, string][]
          ).map(([id, label]) => (
            <button key={id} role="tab" aria-selected={tab === id} className={`btn ${tab === id ? "primary" : "ghost"}`} onClick={() => setTab(id)}>
              {label}
            </button>
          ))}
        </div>
        {tab !== "memoriaal" && (
          <label className="field">
            <span>{tab === "balans" ? "Stand op" : "Periode"}</span>
            <select aria-label="Periode" value={period} onChange={(e) => setPeriod(Number(e.target.value))}>
              {PERIODS.map((x, i) => (
                <option key={x.label} value={i}>
                  {tab === "balans" ? dayNl(x.until) : x.label}
                </option>
              ))}
            </select>
          </label>
        )}
      </div>

      {tab === "wv" && <ProfitLossView from={p.from} until={p.until} />}
      {tab === "balans" && <BalanceView at={p.until} />}
      {tab === "kaart" && accounts.data && <CardView from={p.from} until={p.until} accounts={accounts.data} />}
      {tab === "memoriaal" && accounts.data && <JournalsView accounts={accounts.data} onChanged={() => void check.reload()} />}

      <Auditfile />
    </div>
  );
}
