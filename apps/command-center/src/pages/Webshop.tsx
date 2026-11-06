import { useCallback, useState } from "react";
import { RefreshCw, ShieldCheck } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { formatDateTime, formatMoney } from "../lib/format";
import { usePolled } from "../lib/hooks";
import { BrandIcon } from "../components/BrandIcon";

const STATUS: Record<string, string> = {
  PAID: "Betaald",
  PENDING: "In afwachting",
  PARTIALLY_PAID: "Deels betaald",
  REFUNDED: "Terugbetaald",
  PARTIALLY_REFUNDED: "Deels terugbetaald",
  AUTHORIZED: "Geautoriseerd",
  VOIDED: "Vervallen",
  EXPIRED: "Verlopen",
};

export function Webshop() {
  const { backend, settings, navigate } = useApp();
  const summary = usePolled(useCallback(() => backend.shopifySummary(), [backend]), 15000);
  const products = usePolled(useCallback(() => backend.shopifyProducts(), [backend]), 30000);
  const orders = usePolled(useCallback(() => backend.shopifyOrders(50), [backend]), 30000);
  const [busy, setBusy] = useState(false);
  const [feedback, setFeedback] = useState<{ ok: boolean; text: string } | null>(null);

  if (!settings?.shopify_shop) {
    return (
      <div className="stack">
        <div className="card empty">
          <BrandIcon name="shopify" size={28} />
          <p>
            Er is nog geen Shopify-winkel gekoppeld.{" "}
            <button className="link" onClick={() => navigate("settings", "webshop")}>
              Koppel je winkel bij Instellingen
            </button>
          </p>
        </div>
      </div>
    );
  }

  const syncNow = async () => {
    setBusy(true);
    setFeedback(null);
    try {
      await backend.shopifySyncNow();
      setFeedback({ ok: true, text: "Winkelgegevens opnieuw gelezen" });
      await Promise.all([summary.reload(), products.reload(), orders.reload()]);
    } catch (e) {
      // De fout staat ook als "Laatste poging mislukt" op de pagina; alleen tonen als dat niet zo is.
      const fresh = await summary.reload();
      if (!fresh?.last_error) setFeedback({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };

  const s = summary.data;
  const money = (c: number) => formatMoney(c, s?.currency);
  const lowStock = new Set(s?.low_stock ?? []);

  return (
    <div className="stack">
      <div className="row between">
        <BrandIcon name="shopify" size={28} />
        <p className="lead">
          <ShieldCheck size={16} aria-hidden className="inline-icon" /> De Shopify-agent <strong>leest alleen</strong>: hij
          kan niets in je winkel veranderen. Elk kwartier haalt hij producten, voorraad en de bestellingen van de laatste
          30 dagen op.
        </p>
        <button className="btn ghost" disabled={busy} onClick={syncNow}>
          <RefreshCw size={16} aria-hidden /> Nu ophalen
        </button>
      </div>
      {feedback && (
        <p className={feedback.ok ? "ok-text" : "error-text"} role="status">
          {feedback.text}
        </p>
      )}
      {s?.last_error && <div className="card warning">Laatste poging mislukt: {s.last_error}</div>}

      <div className="grid four">
        <div className="card">
          <div className="card-label">Winkel</div>
          <div className="status-value">{s?.shop_name ?? settings.shopify_shop}</div>
          <div className="card-note">{s?.last_sync ? `Bijgewerkt ${formatDateTime(s.last_sync)}` : "Nog niet gelezen"}</div>
        </div>
        <div className="card">
          <div className="card-label">Omzet vandaag</div>
          <div className="kpi small">{money(s?.revenue_today_cents ?? 0)}</div>
        </div>
        <div className="card">
          <div className="card-label">Bestellingen vandaag</div>
          <div className="kpi small">{s?.orders_today ?? 0}</div>
        </div>
        <div className="card">
          <div className="card-label">Bijna uitverkocht</div>
          <div className="kpi small">{s?.low_stock.length ?? 0}</div>
          <div className="card-note">van {s?.product_count ?? 0} producten</div>
        </div>
      </div>

      <section>
        <h2 className="section-title">Producten</h2>
        {products.data?.length ? (
          <table className="log-table">
            <thead>
              <tr>
                <th>Product</th>
                <th>Status</th>
                <th>Prijs vanaf</th>
                <th>Voorraad</th>
              </tr>
            </thead>
            <tbody>
              {products.data.map((p) => (
                <tr key={p.id}>
                  <td>{p.title}</td>
                  <td className="muted">{p.status === "ACTIVE" ? "Actief" : p.status === "DRAFT" ? "Concept" : "Gearchiveerd"}</td>
                  <td>{p.price_cents !== null ? money(p.price_cents) : "–"}</td>
                  <td>
                    {p.tracks_inventory ? p.inventory ?? "–" : "niet bijgehouden"}{" "}
                    {lowStock.has(p.title) && <span className="badge danger">Bijna op</span>}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        ) : (
          <div className="card empty">Nog geen producten gelezen.</div>
        )}
      </section>

      <section>
        <h2 className="section-title">Bestellingen (laatste 30 dagen)</h2>
        {orders.data?.length ? (
          <table className="log-table">
            <thead>
              <tr>
                <th>Bestelling</th>
                <th>Datum</th>
                <th>Betaling</th>
                <th>Totaal</th>
              </tr>
            </thead>
            <tbody>
              {orders.data.map((o) => (
                <tr key={o.id}>
                  <td>
                    {o.name} {o.cancelled && <span className="badge off">Geannuleerd</span>}
                  </td>
                  <td className="nowrap">{formatDateTime(o.created_at)}</td>
                  <td className="muted">{STATUS[o.financial_status] ?? o.financial_status}</td>
                  <td>{money(o.total_cents)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        ) : (
          <div className="card empty">Nog geen bestellingen gelezen.</div>
        )}
      </section>
    </div>
  );
}
