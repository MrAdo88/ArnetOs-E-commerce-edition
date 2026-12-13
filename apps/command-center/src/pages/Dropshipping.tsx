import { useCallback, useState } from "react";
import { ExternalLink, ShieldCheck } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { centsToInput, formatCents, formatDateTime, parseEuroInput } from "../lib/format";
import { usePolled } from "../lib/hooks";
import type { DropshipState, OpenOrder, ProductCheck } from "../lib/types";

const STATE: Record<DropshipState, { label: string; tone: string }> = {
  nog_bestellen: { label: "Nog bestellen", tone: "planned" },
  stil: { label: "Ligt stil", tone: "danger" },
  besteld: { label: "Besteld bij leverancier", tone: "ok" },
  te_laat: { label: "Levertijd voorbij", tone: "danger" },
};

function SupplierForm({ product, onDone }: { product: ProductCheck; onDone: () => void }) {
  const { backend } = useApp();
  const s = product.supplier;
  const [name, setName] = useState(s?.supplier ?? "");
  const [url, setUrl] = useState(s?.url ?? "");
  const [shipping, setShipping] = useState(centsToInput(s?.shipping_cents ?? 0));
  const [lead, setLead] = useState(s?.lead_days ? String(s.lead_days) : "");
  const [error, setError] = useState<string | null>(null);

  const save = async (clear = false) => {
    try {
      if (clear) {
        await backend.dropshipSetSupplier(product.product_id, null);
      } else {
        const shippingCents = parseEuroInput(shipping);
        if (shippingCents === undefined) throw "Vul de verzendkosten in als 2,50 (of 0)";
        const leadDays = lead.trim() === "" ? null : Number(lead);
        if (leadDays !== null && !Number.isInteger(leadDays)) throw "Vul de levertijd in als een heel aantal dagen";
        await backend.dropshipSetSupplier(product.product_id, { supplier: name, url, shipping_cents: shippingCents ?? 0, lead_days: leadDays });
      }
      onDone();
    } catch (e) {
      setError(errorText(e));
    }
  };

  return (
    <div className="card">
      <h3>Leverancier voor {product.title}</h3>
      <div className="form-grid">
        <label className="field">
          <span>Leverancier</span>
          <input aria-label="Leverancier" placeholder="bijv. AliExpress, CJ Dropshipping" value={name} onChange={(e) => setName(e.target.value)} />
        </label>
        <label className="field wide">
          <span>Link naar het product</span>
          <input aria-label="Link naar het product" placeholder="https://…" value={url} onChange={(e) => setUrl(e.target.value.trim())} />
        </label>
        <label className="field">
          <span>Verzendkosten per stuk</span>
          <input aria-label="Verzendkosten per stuk" value={shipping} onChange={(e) => setShipping(e.target.value)} />
        </label>
        <label className="field">
          <span>Levertijd tot de klant (dagen)</span>
          <input aria-label="Levertijd (dagen)" type="number" min={1} max={90} value={lead} onChange={(e) => setLead(e.target.value)} />
        </label>
      </div>
      <p className="muted">De inkoopprijs vul je in bij Financiën (die geldt voor beide agents).</p>
      {error && <p className="error-text">{error}</p>}
      <div className="row">
        <button className="btn primary" onClick={() => save()}>
          Opslaan
        </button>
        {s && (
          <button className="btn ghost" onClick={() => save(true)}>
            Wissen
          </button>
        )}
        <button className="btn ghost" onClick={onDone}>
          Annuleren
        </button>
      </div>
    </div>
  );
}

function OrderRow({ o, onChanged }: { o: OpenOrder; onChanged: () => void }) {
  const { backend } = useApp();
  const [note, setNote] = useState("");
  const [error, setError] = useState<string | null>(null);
  const mark = async (ordered: boolean) => {
    try {
      await backend.dropshipMarkOrdered(o.id, ordered, note);
      setError(null);
      onChanged();
    } catch (e) {
      setError(errorText(e));
    }
  };
  return (
    <tr>
      <td className="nowrap">
        <strong>{o.name}</strong>
        <span className="muted block">{formatDateTime(o.created_at)}</span>
      </td>
      <td>
        {o.lines.map((l, i) => (
          <span key={i} className="block">
            {l.quantity}× {l.title}
            {l.sku && <span className="muted"> ({l.sku})</span>}
          </span>
        ))}
        {o.warning && <span className="error-text block">{o.warning}</span>}
        {error && <span className="error-text block">{error}</span>}
      </td>
      <td className="nowrap">
        <span className={`badge ${STATE[o.state].tone}`}>{STATE[o.state].label}</span>
        {o.ordered_at && (
          <span className="muted block">
            {formatDateTime(o.ordered_at)}
            {o.note && ` · ${o.note}`}
          </span>
        )}
      </td>
      <td>
        {o.ordered_at ? (
          <button className="btn ghost small" onClick={() => mark(false)}>
            Terugzetten
          </button>
        ) : (
          <div className="row nowrap">
            <input className="small-input" aria-label={`Bestelnummer leverancier ${o.name}`} placeholder="bestelnr." value={note} onChange={(e) => setNote(e.target.value)} />
            <button className="btn ghost small" onClick={() => mark(true)}>
              Besteld
            </button>
          </div>
        )}
      </td>
    </tr>
  );
}

export function Dropshipping() {
  const { backend, settings, navigate } = useApp();
  const products = usePolled(useCallback(() => backend.dropshipProducts(), [backend]), 30000);
  const orders = usePolled(useCallback(() => backend.dropshipOrders(), [backend]), 30000);
  const [editing, setEditing] = useState<string | null>(null);
  const [onlyUrgentOrders, setOnlyUrgentOrders] = useState(false);
  const [onlyIssueProducts, setOnlyIssueProducts] = useState(false);
  const reload = () => {
    void products.reload();
    void orders.reload();
  };
  const allProducts = products.data ?? [];
  const allOrders = orders.data?.orders ?? [];
  const editProduct = allProducts.find((p) => p.product_id === editing) ?? null;
  const urgentOrders = allOrders.filter((o) => o.state === "stil" || o.state === "te_laat" || Boolean(o.warning));
  const issueProducts = allProducts.filter((p) => p.issues.length > 0);
  const visibleOrders = onlyUrgentOrders && urgentOrders.length > 0 ? urgentOrders : allOrders;
  const visibleProducts = onlyIssueProducts && issueProducts.length > 0 ? issueProducts : allProducts;
  const attentionParts = [
    urgentOrders.length
      ? `${urgentOrders.length} bestelling${urgentOrders.length === 1 ? "" : "en"} te laat of stil`
      : null,
    issueProducts.length
      ? `${issueProducts.length} product${issueProducts.length === 1 ? "" : "en"} met aandachtspunt (marge, levertijd of leverancier)`
      : null,
  ].filter(Boolean);

  if (!settings?.shopify_shop || (products.data && products.data.length === 0 && orders.data?.orders.length === 0)) {
    return (
      <div className="stack">
        <div className="card warning" role="note">
          <span>
            Er zijn nog geen winkelgegevens. Koppel je winkel bij Instellingen en haal de gegevens op bij{" "}
            <button className="link" onClick={() => navigate("webshop")}>
              Webshop
            </button>
            .
          </span>
        </div>
      </div>
    );
  }

  return (
    <div className="stack">
      <p className="lead">
        <ShieldCheck size={16} aria-hidden className="inline-icon" /> De Dropshipping-agent <strong>bewaakt</strong> je
        bestellingen, marges en levertijden. Hij <strong>bestelt niets</strong> bij leveranciers en verandert niets in je
        winkel: jij bestelt zelf en vinkt het hier aan.
      </p>

      {attentionParts.length > 0 && (
        <div className="card warning stack" role="status" aria-label="Dropshipping vraagt aandacht">
          <div className="row between wrap">
            <div>
              <strong>Dropshipping vraagt aandacht</strong>
              <p className="muted">{attentionParts.join(" · ")}.</p>
            </div>
            <div className="row wrap">
              {urgentOrders.length > 0 && (
                <button type="button" className="btn ghost" onClick={() => setOnlyUrgentOrders((v) => !v)}>
                  {onlyUrgentOrders ? "Alle bestellingen tonen" : `Alleen urgente bestellingen tonen (${urgentOrders.length})`}
                </button>
              )}
              {issueProducts.length > 0 && (
                <button type="button" className="btn ghost" onClick={() => setOnlyIssueProducts((v) => !v)}>
                  {onlyIssueProducts ? "Alle producten tonen" : `Alleen producten met aandachtspunt tonen (${issueProducts.length})`}
                </button>
              )}
            </div>
          </div>
        </div>
      )}

      <section className="stack">
        <h2 className="section-title">Nog te bestellen bij leveranciers</h2>
        {!orders.data?.purchase_lists.length ? (
          <p className="muted">Niets te bestellen.</p>
        ) : (
          <div className="grid two">
            {orders.data.purchase_lists.map((list) => (
              <div className="card" key={list.supplier ?? "-"}>
                <h3>{list.supplier ?? "Zonder leverancier"}</h3>
                <ul className="steps">
                  {list.lines.map((l) => (
                    <li key={`${l.title}-${l.sku}`}>
                      <strong>{l.quantity}×</strong> {l.title}
                      {l.sku && <span className="muted"> ({l.sku})</span>}
                      {l.cost_cents !== null && <span className="muted"> · {formatCents(l.cost_cents)} p/st</span>}
                      <span className="muted"> · voor {l.orders.join(", ")}</span>
                      {l.url && (
                        <>
                          {" "}
                          <button className="link" onClick={() => void backend.openLink(l.url!)}>
                            <ExternalLink size={14} aria-hidden className="inline-icon" /> Openen
                          </button>
                        </>
                      )}
                    </li>
                  ))}
                </ul>
                {list.total_cents > 0 && <p className="muted">Geschatte inkoop: {formatCents(list.total_cents)}</p>}
              </div>
            ))}
          </div>
        )}
      </section>

      <section className="stack">
        <h2 className="section-title">
          {onlyUrgentOrders && urgentOrders.length > 0
            ? `Urgente bestellingen (${urgentOrders.length})`
            : "Bestellingen die nog verzonden moeten worden"}
        </h2>
        {!allOrders.length ? (
          <p className="muted">Alle betaalde bestellingen zijn verzonden.</p>
        ) : (
          <table className="log-table">
            <thead>
              <tr>
                <th>Bestelling</th>
                <th>Producten</th>
                <th>Status</th>
                <th />
              </tr>
            </thead>
            <tbody>
              {visibleOrders.map((o) => (
                <OrderRow key={o.id} o={o} onChanged={reload} />
              ))}
            </tbody>
          </table>
        )}
        <p className="muted">
          Melding als een betaalde bestelling na {settings.dropship_stale_days} dag(en) nog niet besteld is, of als de levertijd van
          de leverancier voorbij is. Verzonden markeer je zoals altijd in Shopify.
        </p>
      </section>

      {editProduct && <SupplierForm key={editProduct.product_id} product={editProduct} onDone={() => { setEditing(null); reload(); }} />}

      <section className="stack">
        <h2 className="section-title">
          {onlyIssueProducts && issueProducts.length > 0
            ? `Producten met aandachtspunt (${issueProducts.length})`
            : "Producten: leverancier, marge en levertijd"}
        </h2>
        <table className="log-table">
          <thead>
            <tr>
              <th>Product</th>
              <th>Prijs</th>
              <th>Inkoop + verzending</th>
              <th>Marge</th>
              <th>Leverancier</th>
              <th />
            </tr>
          </thead>
          <tbody>
            {visibleProducts.map((p) => (
              <tr key={p.product_id} className={p.product_id === editing ? "selected-row" : undefined}>
                <td>
                  {p.title}
                  {p.issues.map((i) => (
                    <span key={i} className={`block ${i.startsWith("Geen") ? "muted" : "error-text"}`}>
                      {i}
                    </span>
                  ))}
                </td>
                <td className="nowrap">{p.price_cents === null ? "—" : formatCents(p.price_cents)}</td>
                <td className="nowrap">
                  {p.cost_cents === null ? "—" : formatCents(p.cost_cents)}
                  {p.supplier && ` + ${formatCents(p.supplier.shipping_cents)}`}
                </td>
                <td className="nowrap">{p.margin_cents === null ? "—" : `${formatCents(p.margin_cents)} (${p.margin_pct}%)`}</td>
                <td>
                  {p.supplier ? (
                    <>
                      {p.supplier.supplier}
                      {p.supplier.lead_days && <span className="muted block">{p.supplier.lead_days} dagen</span>}
                    </>
                  ) : (
                    <span className="muted">—</span>
                  )}
                </td>
                <td>
                  <button className="btn ghost small" aria-label={`Leverancier ${p.title}`} onClick={() => setEditing(p.product_id)}>
                    {p.supplier ? "Wijzigen" : "Invullen"}
                  </button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
        <p className="muted">
          Marge = prijs zonder 21% btw − inkoop − verzending
          {products.data?.[0]?.ad_cost_cents ? ` − ${formatCents(products.data[0].ad_cost_cents)} advertentiekosten per bestelling (gemiddeld, 7 dagen)` : ""}.
          Waarschuwing onder {settings.dropship_min_margin_pct}%. Je belooft klanten levering binnen {settings.promised_delivery_days} dagen
          (aan te passen bij Instellingen).
        </p>
      </section>
    </div>
  );
}
