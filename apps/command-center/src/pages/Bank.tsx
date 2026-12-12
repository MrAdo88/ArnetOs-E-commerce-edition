import { useCallback, useRef, useState } from "react";
import { BookOpen, Link2, ShieldCheck, Unlink, Upload, X } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { formatCents, readBase64 } from "../lib/format";
import { Uitleg } from "../components/Uitleg";
import { usePolled } from "../lib/hooks";
import type { BankTx, Invoice, Purchase, VatCode } from "../lib/types";

type Feedback = { ok: boolean; text: string } | null;

const VAT_OPTIONS: [VatCode, string][] = [
  ["hoog", "21%"],
  ["laag", "9%"],
  ["nul", "0% / vrijgesteld"],
  ["verlegd", "Btw verlegd (EU)"],
  ["verlegd_buiten_eu", "Btw verlegd (buiten de EU)"],
  ["geen", "Geen btw (bijv. bankkosten, huur zonder btw)"],
];

const dayNl = (day: string) => new Date(`${day}T12:00:00`).toLocaleDateString("nl-NL", { day: "numeric", month: "short", year: "numeric" });
const ibanNice = (iban: string) => iban.replace(/(.{4})/g, "$1 ").trim();


function Match({ tx, onDone }: { tx: BankTx; onDone: (text: string | null) => void }) {
  const { backend } = useApp();
  const sugg = usePolled(useCallback(() => backend.bankSuggestions(tx.id), [backend, tx.id]), 60000);
  const [error, setError] = useState<string | null>(null);
  const link = async (inv: Invoice) => {
    try {
      await backend.bankLink(tx.id, inv.id);
      onDone(`Betaling gekoppeld aan factuur ${inv.number}; de factuur staat op betaald`);
    } catch (e) {
      setError(errorText(e));
    }
  };
  return (
    <div className="card">
      <h3>
        Factuur zoeken bij {formatCents(tx.amount_cents)} van {tx.counterparty || "onbekend"}
      </h3>
      {!sugg.data ? (
        <p className="muted">Zoeken…</p>
      ) : !sugg.data.length ? (
        <p className="muted">Geen openstaande factuur met precies dit bedrag. Is het geen factuurbetaling, boek hem dan als inkomst.</p>
      ) : (
        <table className="log-table">
          <tbody>
            {sugg.data.map((inv) => (
              <tr key={inv.id}>
                <td>{inv.number}</td>
                <td>{inv.customer_name}</td>
                <td>{formatCents(inv.totals.total_cents)}</td>
                <td>
                  <button className="btn primary small" aria-label={`Koppelen aan ${inv.number}`} onClick={() => link(inv)}>
                    <Link2 size={14} aria-hidden /> Koppelen
                  </button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
      <button className="btn ghost small" onClick={() => onDone(null)}>
        <X size={14} aria-hidden /> Sluiten
      </button>
      {error && (
        <p className="error-text" role="status">
          {error}
        </p>
      )}
    </div>
  );
}

function MatchPurchase({ tx, onDone }: { tx: BankTx; onDone: (text: string | null) => void }) {
  const { backend } = useApp();
  const sugg = usePolled(useCallback(() => backend.bankPurchaseSuggestions(tx.id), [backend, tx.id]), 60000);
  const [error, setError] = useState<string | null>(null);
  const link = async (p: Purchase) => {
    try {
      await backend.bankLinkPurchase(tx.id, p.id);
      onDone(`Betaling gekoppeld aan inkoopfactuur ${p.number} van ${p.supplier}; die staat op betaald`);
    } catch (e) {
      setError(errorText(e));
    }
  };
  return (
    <div className="card">
      <h3>
        Inkoopfactuur zoeken bij {formatCents(-tx.amount_cents)} aan {tx.counterparty || "onbekend"}
      </h3>
      {!sugg.data ? (
        <p className="muted">Zoeken…</p>
      ) : !sugg.data.length ? (
        <p className="muted">Geen openstaande inkoopfactuur met precies dit bedrag. Voeg hem toe bij Inkoop, of boek de betaling als kosten.</p>
      ) : (
        <table className="log-table">
          <tbody>
            {sugg.data.map((p) => (
              <tr key={p.id}>
                <td>{p.number}</td>
                <td>{p.supplier}</td>
                <td>{formatCents(p.total_cents)}</td>
                <td>
                  <button className="btn primary small" aria-label={`Koppelen aan ${p.number}`} onClick={() => link(p)}>
                    <Link2 size={14} aria-hidden /> Koppelen
                  </button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
      <button className="btn ghost small" onClick={() => onDone(null)}>
        <X size={14} aria-hidden /> Sluiten
      </button>
      {error && (
        <p className="error-text" role="status">
          {error}
        </p>
      )}
    </div>
  );
}

function Book({ tx, onDone }: { tx: BankTx; onDone: (text: string | null) => void }) {
  const { backend } = useApp();
  const meta = usePolled(useCallback(() => backend.bookkeepingMeta(), [backend]), 600000);
  const [vat, setVat] = useState<VatCode>(tx.amount_cents < 0 && /bank|kosten|rente/i.test(tx.description + tx.counterparty) ? "geen" : "hoog");
  const [category, setCategory] = useState("");
  const [description, setDescription] = useState(`${tx.counterparty} ${tx.description}`.trim().slice(0, 200));
  const [error, setError] = useState<string | null>(null);
  // Kasboek (omzet/kosten met btw) of rechtstreeks op een grootboekrekening (btw-betaling, privé, lening)
  const [mode, setMode] = useState<"kasboek" | "grootboek">("kasboek");
  const accounts = usePolled(useCallback(() => backend.ledgerAccounts(), [backend]), 600000);
  const [account, setAccount] = useState("0510");
  const categories = meta.data?.categories ?? [];
  const chosen = category || (tx.amount_cents > 0 ? "Overige inkomsten" : "Overige kosten");
  const save = async () => {
    try {
      if (mode === "grootboek") {
        await backend.bankBookAccount(tx.id, account, description);
        onDone(`Geboekt op grootboekrekening ${account} ${accounts.data?.find((a) => a[0] === account)?.[1] ?? ""}`);
      } else {
        await backend.bankBook(tx.id, vat, chosen, description);
        onDone(`Geboekt in het kasboek als ${tx.amount_cents > 0 ? "inkomst" : "uitgave"} (${chosen})`);
      }
    } catch (e) {
      setError(errorText(e));
    }
  };
  return (
    <div className="card">
      <h3>
        {tx.amount_cents > 0 ? "Inkomst" : "Uitgave"} boeken: {formatCents(Math.abs(tx.amount_cents))} op {dayNl(tx.day)}
      </h3>
      <div className="form-grid">
        <label className="field wide">
          <span>Omschrijving</span>
          <input value={description} onChange={(e) => setDescription(e.target.value)} />
        </label>
        <label className="field">
          <span>Soort</span>
          <select aria-label="Soort boeking" value={mode} onChange={(e) => setMode(e.target.value as "kasboek" | "grootboek")}>
            <option value="kasboek">{tx.amount_cents > 0 ? "Omzet of andere inkomst" : "Kosten of inkoop"}</option>
            <option value="grootboek">Op grootboekrekening (btw-betaling, privé, lening…)</option>
          </select>
        </label>
        {mode === "kasboek" ? (
          <>
            <label className="field">
              <span>Categorie</span>
              <select value={chosen} onChange={(e) => setCategory(e.target.value)}>
                {categories.map((c) => (
                  <option key={c} value={c}>
                    {c}
                  </option>
                ))}
              </select>
            </label>
            <label className="field">
              <span>Btw in dit bedrag</span>
              <select value={vat} onChange={(e) => setVat(e.target.value as VatCode)}>
                {VAT_OPTIONS.filter(([c]) => tx.amount_cents < 0 || c !== "verlegd_buiten_eu").map(([c, l]) => (
                  <option key={c} value={c}>
                    {tx.amount_cents > 0 && c === "verlegd" ? "Btw verlegd naar klant in EU-land (3b)" : l}
                  </option>
                ))}
              </select>
            </label>
          </>
        ) : (
          <label className="field">
            <span>Grootboekrekening</span>
            <select aria-label="Grootboekrekening" value={account} onChange={(e) => setAccount(e.target.value)}>
              {(accounts.data ?? [])
                .filter((a) => a[0] !== "1100")
                .map(([code, name]) => (
                  <option key={code} value={code}>
                    {code} {name}
                  </option>
                ))}
            </select>
          </label>
        )}
      </div>
      <div className="row">
        <button className="btn primary" onClick={save}>
          <BookOpen size={16} aria-hidden /> Boeken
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

export function Bank() {
  const { backend } = useApp();
  const [all, setAll] = useState(false);
  const [direction, setDirection] = useState<"all" | "in" | "out">("all");
  const txs = usePolled(useCallback(() => backend.bankList(all), [backend, all]), 60000);
  const summary = usePolled(useCallback(() => backend.bankSummary(), [backend]), 60000);
  const [feedback, setFeedback] = useState<Feedback>(null);
  const [busy, setBusy] = useState(false);
  const [open, setOpen] = useState<{ tx: BankTx; mode: "match" | "purchase" | "book" } | null>(null);
  const fileRef = useRef<HTMLInputElement>(null);

  const reload = async () => {
    await Promise.all([txs.reload(), summary.reload()]);
  };

  const importFile = async (file: File | undefined) => {
    if (!file) return;
    setBusy(true);
    setFeedback(null);
    try {
      const r = await backend.bankImport(await readBase64(file));
      const fmt = { camt053: "CAMT.053", "ing-csv": "ING (CSV)", "rabo-csv": "Rabobank (CSV)" }[r.format] ?? r.format;
      const parts = [`${fmt}: ${r.read} transacties gelezen, ${r.new} nieuw`];
      if (r.duplicates) parts.push(`${r.duplicates} stonden er al`);
      if (r.matched.length) parts.push(`${r.matched.length} betaling(en) automatisch gekoppeld (${r.matched.map((m) => m[0]).join(", ")})`);
      setFeedback({ ok: true, text: parts.join(" · ") });
      await reload();
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
      if (fileRef.current) fileRef.current.value = "";
    }
  };

  const unlink = async (t: BankTx) => {
    try {
      await backend.bankUnlink(t.id);
      const what = t.purchase_id !== null ? `inkoopfactuur ${t.purchase_label}` : `factuur ${t.invoice_number}`;
      setFeedback({ ok: true, text: `Koppeling met ${what} verwijderd; de factuur staat weer open` });
      await reload();
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    }
  };

  const s = summary.data;
  const rows = txs.data ?? [];
  const openTotal = s ? s.open_in + s.open_out : 0;
  const inCount = rows.filter((t) => t.amount_cents > 0).length;
  const outCount = rows.filter((t) => t.amount_cents < 0).length;
  const effectiveDirection =
    (direction === "in" && inCount === 0) || (direction === "out" && outCount === 0) ? "all" : direction;
  const visibleTxs =
    effectiveDirection === "in"
      ? rows.filter((t) => t.amount_cents > 0)
      : effectiveDirection === "out"
        ? rows.filter((t) => t.amount_cents < 0)
        : rows;
  return (
    <div className="stack">
      <p className="lead">
        <ShieldCheck size={16} aria-hidden className="inline-icon" /> Download een afschrift in je bankapp en lees het hier in:
        <strong> CAMT.053</strong>
        <Uitleg term="CAMT.053">Een standaard bestand met je bankafschrift. In je bankapp heet dit vaak "afschrift downloaden" of "exporteren"; kies dan CAMT.053 of XML.</Uitleg> (ING, Rabobank, ABN AMRO, bunq, Knab, Triodos) of de CSV van ING of Rabobank. ARNET heeft
        <strong> geen verbinding met je bank</strong> en kan dus nooit geld overmaken. Betalingen met het factuurbedrag én
        -nummer worden vanzelf gekoppeld, ook betalingen aan leveranciers (Inkoop).
      </p>

      {s && openTotal > 0 && (
        <div className="card warning stack" role="status" aria-label="Onverwerkte bankmutaties">
          <div className="row between wrap">
            <div>
              <strong>
                {openTotal === 1
                  ? `1 bankmutatie nog niet verwerkt (${s.open_in} bij · ${s.open_out} af)`
                  : `${openTotal} bankmutaties nog niet verwerkt (${s.open_in} bij · ${s.open_out} af)`}
              </strong>
              <p className="muted">
                Koppel binnenkomende betalingen aan facturen of boek uitgaven in het kasboek. ARNET maakt nooit zelf geld over.
              </p>
            </div>
            <div className="row">
              {s.open_in > 0 && (
                <button
                  type="button"
                  className={`btn ghost ${!all && effectiveDirection === "in" ? "primary" : ""}`}
                  onClick={() => {
                    setAll(false);
                    setDirection((d) => (!all && d === "in" ? "all" : "in"));
                  }}
                >
                  {!all && effectiveDirection === "in" ? "Alle openstaande tonen" : `Alleen bij tonen (${s.open_in})`}
                </button>
              )}
              {s.open_out > 0 && (
                <button
                  type="button"
                  className={`btn ghost ${!all && effectiveDirection === "out" ? "primary" : ""}`}
                  onClick={() => {
                    setAll(false);
                    setDirection((d) => (!all && d === "out" ? "all" : "out"));
                  }}
                >
                  {!all && effectiveDirection === "out" ? "Alle openstaande tonen" : `Alleen af tonen (${s.open_out})`}
                </button>
              )}
            </div>
          </div>
        </div>
      )}

      <section className="grid three">
        <div className="card">
          <div className="card-label">Rekening(en)</div>
          {s?.accounts.length ? (
            s.accounts.map((a) => (
              <div key={a.iban}>
                <div className="kpi small">{a.balance_cents !== null ? formatCents(a.balance_cents) : "–"}</div>
                <div className="card-note">
                  {ibanNice(a.iban)}
                  {a.balance_day ? ` · saldo op ${dayNl(a.balance_day)}` : ""}
                </div>
              </div>
            ))
          ) : (
            <div className="card-note">Nog geen afschrift ingelezen.</div>
          )}
        </div>
        <div className="card">
          <div className="card-label">Nog te verwerken</div>
          <div className="kpi">{s ? s.open_in + s.open_out : "–"}</div>
          <div className="card-note">{s ? `${s.open_in} bij · ${s.open_out} af` : ""}</div>
        </div>
        <div className="card">
          <div className="card-label">Afschrift inlezen</div>
          <input ref={fileRef} type="file" accept=".xml,.csv,.txt" aria-label="Bankafschrift kiezen" hidden onChange={(e) => importFile(e.target.files?.[0])} />
          <button className="btn primary" disabled={busy} onClick={() => fileRef.current?.click()}>
            <Upload size={16} aria-hidden /> {busy ? "Bezig…" : "Bestand kiezen"}
          </button>
          <div className="card-note">{s?.last_day ? `Laatste transactie: ${dayNl(s.last_day)}` : "XML of CSV"}</div>
        </div>
      </section>

      {feedback && (
        <p className={feedback.ok ? "ok-text" : "error-text"} role="status">
          {feedback.text}
        </p>
      )}

      {open?.mode === "match" && (
        <Match
          key={open.tx.id}
          tx={open.tx}
          onDone={(text) => {
            setOpen(null);
            if (text) {
              setFeedback({ ok: true, text });
              void reload();
            }
          }}
        />
      )}
      {open?.mode === "purchase" && (
        <MatchPurchase
          key={open.tx.id}
          tx={open.tx}
          onDone={(text) => {
            setOpen(null);
            if (text) {
              setFeedback({ ok: true, text });
              void reload();
            }
          }}
        />
      )}
      {open?.mode === "book" && (
        <Book
          key={open.tx.id}
          tx={open.tx}
          onDone={(text) => {
            setOpen(null);
            if (text) {
              setFeedback({ ok: true, text });
              void reload();
            }
          }}
        />
      )}

      <section className="stack">
        <div className="row between wrap">
          <h2 className="section-title">
            {effectiveDirection === "in"
              ? `Bijschrijvingen (${visibleTxs.length})`
              : effectiveDirection === "out"
                ? `Afschrijvingen (${visibleTxs.length})`
                : all
                  ? "Alle transacties"
                  : "Nog te verwerken"}
          </h2>
          <div className="row">
            <label className="row">
              <input
                type="checkbox"
                checked={all}
                onChange={(e) => {
                  setAll(e.target.checked);
                  setDirection("all");
                }}
              />{" "}
              Alles tonen
            </label>
          </div>
        </div>
        {!rows.length ? (
          <p className="muted">{all ? "Nog geen transacties." : "Alles is verwerkt."}</p>
        ) : (
          <div className="card">
            <table className="log-table">
              <tbody>
                {visibleTxs.map((t) => (
                  <tr key={t.id}>
                    <td className="nowrap">{dayNl(t.day)}</td>
                    <td>
                      {t.counterparty || <span className="muted">onbekend</span>}
                      <div className="muted">{t.description}</div>
                    </td>
                    <td className={`nowrap ${t.amount_cents > 0 ? "ok-text" : ""}`}>
                      {t.amount_cents > 0 ? "+" : "−"}
                      {formatCents(Math.abs(t.amount_cents))}
                    </td>
                    <td className="nowrap">
                      {t.invoice_id !== null ? (
                        <>
                          <span className="badge ok">factuur {t.invoice_number}</span>
                          <button className="btn ghost small" aria-label={`Koppeling ${t.invoice_number} verwijderen`} onClick={() => unlink(t)}>
                            <Unlink size={14} aria-hidden />
                          </button>
                        </>
                      ) : t.purchase_id !== null ? (
                        <>
                          <span className="badge ok">inkoop {t.purchase_label}</span>
                          <button className="btn ghost small" aria-label={`Koppeling ${t.purchase_label} verwijderen`} onClick={() => unlink(t)}>
                            <Unlink size={14} aria-hidden />
                          </button>
                        </>
                      ) : t.booked ? (
                        <span className="badge ok">geboekt</span>
                      ) : (
                        <>
                          {t.amount_cents > 0 && (
                            <button className="btn ghost small" aria-label={`Factuur zoeken voor ${t.counterparty}`} onClick={() => setOpen({ tx: t, mode: "match" })}>
                              <Link2 size={14} aria-hidden /> Factuur
                            </button>
                          )}
                          {t.amount_cents < 0 && (
                            <button className="btn ghost small" aria-label={`Inkoopfactuur zoeken voor ${t.counterparty}`} onClick={() => setOpen({ tx: t, mode: "purchase" })}>
                              <Link2 size={14} aria-hidden /> Inkoopfactuur
                            </button>
                          )}
                          <button className="btn ghost small" aria-label={`Boeken ${t.counterparty}`} onClick={() => setOpen({ tx: t, mode: "book" })}>
                            <BookOpen size={14} aria-hidden /> Boeken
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
