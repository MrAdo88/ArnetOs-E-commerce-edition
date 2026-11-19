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

      <NewProduct />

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

/**
 * B202: nieuw product als CONCEPT in Shopify. Er gebeurt niets tot jij het voorstel goedkeurt; daarna komt het
 * product als concept in Shopify (niet zichtbaar voor klanten). Publiceren doe je zelf in Shopify.
 */
function NewProduct() {
  const { backend, navigate, onChange } = useApp();
  const [title, setTitle] = useState("");
  const [description, setDescription] = useState("");
  const [price, setPrice] = useState("");
  const [images, setImages] = useState("");
  const [tags, setTags] = useState("");
  const [busy, setBusy] = useState(false);
  const [note, setNote] = useState<{ ok: boolean; text: string } | null>(null);
  const submit = async () => {
    setBusy(true);
    setNote(null);
    try {
      await backend.shopifyProductPropose(title, description, price, images.split(/\n+/), tags.split(","));
      setNote({ ok: true, text: "Voorgelegd. Er is nog niets naar Shopify gegaan: keur het voorstel goed bij Goedkeuringen." });
      setTitle("");
      setDescription("");
      setPrice("");
      setImages("");
      setTags("");
      onChange();
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };
  return (
    <section className="card stack" role="region" aria-label="Nieuw product in Shopify">
      <h2 className="section-title">Nieuw product (als concept in Shopify)</h2>
      <p className="muted">
        Na jouw goedkeuring zet ARNET het product als <strong>concept</strong> in Shopify: klanten zien het nog niet. Publiceren doe je zelf
        in Shopify. Hiervoor heeft je Shopify-app het recht <code>write_products</code> nodig.
      </p>
      <label className="field">
        <span>Productnaam</span>
        <input value={title} onChange={(e) => setTitle(e.target.value)} placeholder="bijv. Zomershirt katoen" />
      </label>
      <label className="field">
        <span>Beschrijving</span>
        <textarea rows={3} value={description} onChange={(e) => setDescription(e.target.value)} />
      </label>
      <div className="row">
        <label className="field">
          <span>Prijs (€)</span>
          <input inputMode="decimal" value={price} onChange={(e) => setPrice(e.target.value)} placeholder="19,95" />
        </label>
        <label className="field">
          <span>Labels (met komma's)</span>
          <input value={tags} onChange={(e) => setTags(e.target.value)} placeholder="zomer, katoen" />
        </label>
      </div>
      <label className="field">
        <span>Foto's (één https-adres per regel)</span>
        <textarea rows={2} value={images} onChange={(e) => setImages(e.target.value)} placeholder="https://..." />
      </label>
      <div className="row">
        <button className="btn primary" disabled={busy || !title.trim()} onClick={() => void submit()}>
          Ter goedkeuring voorleggen
        </button>
        <button className="btn ghost" onClick={() => navigate("approvals")}>
          Naar Goedkeuringen
        </button>
      </div>
      {note && (
        <p className={note.ok ? "ok-text" : "error-text"} role="status">
          {note.text}
        </p>
      )}
    </section>
  );
}
