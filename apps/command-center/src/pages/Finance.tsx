import { useCallback, useEffect, useRef, useState } from "react";
import { Gauge, Landmark, ShieldCheck, Store, TrendingDown, TrendingUp } from "lucide-react";
import { useApp } from "../App";
import { CashflowRadar } from "../components/CashflowRadar";
import { CeoScorecardTab } from "../components/CeoScorecardTab";
import { errorText } from "../lib/api";
import { centsToInput, formatCents, formatDateTime, formatMoney, parseEuroInput } from "../lib/format";
import { usePolled } from "../lib/hooks";
import type { ProductProfit } from "../lib/types";

/** Inkoopprijs per stuk invullen of wissen. */
function CostInput({ product, onSaved }: { product: ProductProfit; onSaved: () => void }) {
  const { backend } = useApp();
  const [value, setValue] = useState(centsToInput(product.cost_cents));
  const [error, setError] = useState<string | null>(null);
  const changed = value !== centsToInput(product.cost_cents);
  // Na opslaan (of een nieuwe ronde van de agent) de opgeslagen waarde netjes tonen: "15" → "15,00".
  // Alleen als de opgeslagen prijs echt verandert, niet bij het eerste tonen: anders kan wat de
  // gebruiker al typte weer verdwijnen (op een trage computer).
  const shown = useRef(product.cost_cents);
  useEffect(() => {
    if (shown.current === product.cost_cents) return;
    shown.current = product.cost_cents;
    setValue(centsToInput(product.cost_cents));
  }, [product.cost_cents]);

  const save = async () => {
    const cents = parseEuroInput(value);
    if (cents === undefined) {
      setError("Vul een bedrag in, bijv. 12,50");
      return;
    }
    try {
      await backend.financeSetCost(product.product_id!, cents);
      setValue(centsToInput(cents));
      setError(null);
      onSaved();
    } catch (e) {
      setError(errorText(e));
    }
  };

  return (
    <div className="row nowrap">
      <input
        className="small-input"
        aria-label={`Inkoopprijs ${product.title}`}
        placeholder="bijv. 12,50"
        value={value}
        onChange={(e) => setValue(e.target.value)}
      />
      {changed && (
        <button className="btn ghost small" onClick={save}>
          Opslaan
        </button>
      )}
      {error && <span className="error-text">{error}</span>}
    </div>
  );
}

export function Finance() {
  const { backend, settings, navigate, focus } = useApp();
  const [tab, setTab] = useState<"winst" | "cashflow" | "scorecard">(
    focus === "cashflow" ? "cashflow" : focus === "scorecard" ? "scorecard" : "winst",
  );
  const overview = usePolled(useCallback(() => backend.financeOverview(), [backend]), 30000);
  const report = usePolled(useCallback(() => backend.financeLatestReport(), [backend]), 60000);
  const o = overview.data;

  useEffect(() => {
    if (focus === "cashflow") setTab("cashflow");
    else if (focus === "scorecard") setTab("scorecard");
  }, [focus]);

  const tabBar = (
    <div className="row" role="tablist" aria-label="Financiën onderdelen" style={{ flexWrap: "wrap", gap: 8 }}>
      <button
        type="button"
        role="tab"
        aria-selected={tab === "winst"}
        className={tab === "winst" ? "btn primary small" : "btn ghost small"}
        onClick={() => setTab("winst")}
      >
        <Store size={14} aria-hidden /> Winst &amp; Webshop
      </button>
      <button
        type="button"
        role="tab"
        aria-selected={tab === "cashflow"}
        className={tab === "cashflow" ? "btn primary small" : "btn ghost small"}
        onClick={() => setTab("cashflow")}
      >
        <Landmark size={14} aria-hidden /> Cashflow &amp; Liquiditeit
      </button>
      <button
        type="button"
        role="tab"
        aria-selected={tab === "scorecard"}
        className={tab === "scorecard" ? "btn primary small" : "btn ghost small"}
        onClick={() => setTab("scorecard")}
      >
        <Gauge size={14} aria-hidden /> CEO-Scorecard
      </button>
    </div>
  );

  if (tab === "cashflow") {
    return (
      <div className="stack">
        {tabBar}
        <CashflowRadar />
      </div>
    );
  }
  if (tab === "scorecard") {
    return (
      <div className="stack">
        {tabBar}
        <CeoScorecardTab />
      </div>
    );
  }

  if (!settings?.shopify_shop || (o && !o.last_sync)) {
    return (
      <div className="stack">
        {tabBar}
        <div className="card empty">
          <p>
            Het financiën-hulpje rekent met je winkelgegevens. {settings?.shopify_shop ? "Die zijn nog niet gelezen." : "Er is nog geen winkel gekoppeld."}{" "}
            <button className="link" onClick={() => navigate(settings?.shopify_shop ? "webshop" : "settings")}>
              {settings?.shopify_shop ? "Ga naar Webshop" : "Koppel je winkel bij Instellingen"}
            </button>
          </p>
          <p className="card-note" style={{ marginTop: 8 }}>
            Ook zonder webshop kun je direct je{" "}
            <button type="button" className="link" onClick={() => setTab("cashflow")}>
              Cashflow &amp; Liquiditeitsradar openen →
            </button>
          </p>
        </div>
      </div>
    );
  }
  if (!o) return <p className="muted">Laden…</p>;

  const money = (c: number) => formatMoney(c, o.currency);
  const covered = o.products.filter((p) => p.profit_cents !== null).reduce((sum, p) => sum + p.revenue_cents, 0);
  const marginPct = o.gross_profit_cents !== null && covered > 0 ? Math.trunc((o.gross_profit_cents * 100) / covered) : null;
  const trend = o.forecast.trend_pct;
  const recent = o.days.slice(-14).reverse();

  return (
    <div className="stack">
      {tabBar}
      <p className="lead">
        <ShieldCheck size={16} aria-hidden className="inline-icon" /> Het financiën-hulpje <strong>rekent alleen</strong>: het
        gebruikt je winkelgegevens van de laatste 30 dagen en de inkoopprijzen die je hieronder invult. Het doet geen
        betalingen. Bijgewerkt {o.last_sync ? formatDateTime(o.last_sync) : "–"}.
      </p>

      <div className="grid four">
        <div className="card">
          <div className="card-label">Omzet 30 dagen</div>
          <div className="kpi small">{money(o.revenue_cents)}</div>
          <div className="card-note">{o.orders} bestelling(en)</div>
        </div>
        <div className="card">
          <div className="card-label">Brutowinst (schatting)</div>
          <div className="kpi small">{o.gross_profit_cents !== null ? money(o.gross_profit_cents) : "–"}</div>
          <div className="card-note">
            {marginPct !== null ? `Marge ${marginPct}%` : "Vul inkoopprijzen in"}
            {o.products_without_cost > 0 && o.gross_profit_cents !== null && ` · ${o.products_without_cost} zonder inkoopprijs`}
          </div>
        </div>
        <div className="card">
          <div className="card-label">Uitgaven agents (30 dagen)</div>
          <div className="kpi small">{formatCents(o.spend_cents)}</div>
          <div className="card-note">Goedgekeurd, zonder demo</div>
        </div>
        <div className="card">
          <div className="card-label">Prognose 30 dagen</div>
          <div className="kpi small">{money(o.forecast.next_30_cents)}</div>
          <div className="card-note">
            {trend === null ? (
              `Gemiddeld ${money(o.forecast.avg_daily_cents)} per dag`
            ) : (
              <span className={trend >= 0 ? "ok-text" : "error-text"}>
                {trend >= 0 ? <TrendingUp size={14} aria-hidden /> : <TrendingDown size={14} aria-hidden />}{" "}
                {trend >= 0 ? "+" : ""}
                {trend}% t.o.v. de week ervoor
              </span>
            )}
          </div>
        </div>
      </div>

      {report.data && (
        <div className="card">
          <div className="card-label">Dagoverzicht van het financiën-hulpje · {formatDateTime(report.data.created_at)}</div>
          <p className="briefing-text">{report.data.text}</p>
        </div>
      )}

      <section>
        <h2 className="section-title">Winst per product (laatste 30 dagen)</h2>
        {o.products.length ? (
          <table className="log-table">
            <thead>
              <tr>
                <th>Product</th>
                <th>Verkocht</th>
                <th>Omzet</th>
                <th>Inkoopprijs per stuk (€)</th>
                <th>Winst</th>
                <th>Marge</th>
              </tr>
            </thead>
            <tbody>
              {o.products.map((p) => (
                <tr key={p.product_id ?? p.title}>
                  <td>{p.title}</td>
                  <td>{p.units}</td>
                  <td>{money(p.revenue_cents)}</td>
                  <td>
                    {p.product_id ? (
                      <CostInput product={p} onSaved={overview.reload} />
                    ) : (
                      <span className="muted">geen product</span>
                    )}
                  </td>
                  <td>{p.profit_cents !== null ? money(p.profit_cents) : "–"}</td>
                  <td>
                    {p.margin_pct !== null ? (
                      <span className={`badge ${p.margin_pct < 20 ? "danger" : "ok"}`}>{p.margin_pct}%</span>
                    ) : (
                      "–"
                    )}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        ) : (
          <div className="card empty">
            <p>Nog geen verkopen in de laatste 30 dagen.</p>
          </div>
        )}
      </section>

      <section>
        <h2 className="section-title">Per dag (laatste 14 dagen)</h2>
        <table className="log-table">
          <thead>
            <tr>
              <th>Dag</th>
              <th>Bestellingen</th>
              <th>Omzet</th>
              <th>Uitgaven agents</th>
            </tr>
          </thead>
          <tbody>
            {recent.map((d) => (
              <tr key={d.day}>
                <td className="nowrap">{new Date(`${d.day}T12:00:00`).toLocaleDateString("nl-NL", { weekday: "short", day: "numeric", month: "short" })}</td>
                <td>{d.orders}</td>
                <td>{money(d.revenue_cents)}</td>
                <td>{d.spend_cents ? formatCents(d.spend_cents) : "–"}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </section>
    </div>
  );
}
