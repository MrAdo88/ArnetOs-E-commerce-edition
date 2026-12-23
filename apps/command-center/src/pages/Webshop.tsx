import { useCallback, useEffect, useState } from "react";
import { ChevronDown, Image as ImageIcon, RefreshCw, ShieldCheck, Upload, X } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import type { EventConfig, EventRun, Proof, ShopContext as ShopContextT, ShopRights as ShopRightsT, AmazonItem, AmazonStatus, RestockSuggestion, BolOffer, BolStatus, BusinessOverview, BusinessRule, ShopVariant, StockDeductConfig, StockSyncConfig, StockSyncPlan, WooItem, WooStatus } from "../lib/types";
import { formatDateTime, formatMoney } from "../lib/format";
import { usePolled } from "../lib/hooks";
import { readOrDash } from "../lib/rules";
import { BrandIcon } from "../components/BrandIcon";
import { MoreInfo } from "../components/MoreInfo";

const productImgCache = new Map<string, string | null>();

function ProductThumb({
  productKey,
  remoteUrl,
  title,
  hasLocal,
  onChanged,
}: {
  productKey: string;
  remoteUrl?: string | null;
  title: string;
  hasLocal: boolean;
  onChanged: () => void;
}) {
  const { backend } = useApp();
  const [rev, setRev] = useState(0);
  const cacheKey = `${productKey}|${remoteUrl ?? ""}|${hasLocal ? 1 : 0}|${rev}`;
  const [src, setSrc] = useState<string | null>(() => (productImgCache.has(cacheKey) ? productImgCache.get(cacheKey)! : null));
  const [busy, setBusy] = useState(false);
  const [preview, setPreview] = useState(false);

  useEffect(() => {
    let alive = true;
    if (productImgCache.has(cacheKey)) {
      setSrc(productImgCache.get(cacheKey)!);
      return;
    }
    void backend
      .shopProductImage(productKey, remoteUrl ?? null)
      .then((url) => {
        if (!alive) return;
        productImgCache.set(cacheKey, url);
        setSrc(url);
      })
      .catch(() => {
        if (alive) setSrc(null);
      });
    return () => {
      alive = false;
    };
  }, [backend, productKey, remoteUrl, cacheKey]);

  const pick = async () => {
    setBusy(true);
    try {
      const next = await backend.shopProductImagePick(productKey);
      if (next) {
        for (const k of [...productImgCache.keys()]) {
          if (k.startsWith(`${productKey}|`)) productImgCache.delete(k);
        }
        setSrc(next);
        setRev((n) => n + 1);
        onChanged();
      }
    } finally {
      setBusy(false);
    }
  };

  const remove = async () => {
    setBusy(true);
    try {
      await backend.shopProductImageRemove(productKey);
      for (const k of [...productImgCache.keys()]) {
        if (k.startsWith(`${productKey}|`)) productImgCache.delete(k);
      }
      setRev((n) => n + 1);
      onChanged();
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="shop-prod-thumb-wrap">
      <button
        type="button"
        className="shop-prod-thumb-btn"
        aria-label={src ? `Afbeelding van ${title} vergroten` : `Geen afbeelding voor ${title}; klik om te kiezen`}
        title={src ? "Klik om te vergroten" : "Klik om eigen productfoto te kiezen"}
        onClick={() => (src ? setPreview(true) : void pick())}
      >
        {src ? (
          <img src={src} alt={`Afbeelding van ${title}`} className="shop-prod-thumb" />
        ) : (
          <ImageIcon size={20} aria-hidden className="shop-prod-placeholder" />
        )}
      </button>
      <button
        type="button"
        className="btn ghost small"
        disabled={busy}
        aria-label={`Foto kiezen voor ${title}`}
        title={hasLocal ? "Eigen productfoto wijzigen" : "Eigen productfoto kiezen"}
        onClick={() => void pick()}
      >
        <Upload size={13} aria-hidden /> {src ? "Wijzig" : "Foto"}
      </button>
      {hasLocal && (
        <button
          type="button"
          className="btn ghost small"
          disabled={busy}
          aria-label={`Eigen foto verwijderen voor ${title}`}
          title="Eigen foto verwijderen"
          onClick={() => void remove()}
        >
          <X size={13} aria-hidden />
        </button>
      )}
      {preview && src && (
        <div className="shop-img-backdrop" role="dialog" aria-label={`Afbeelding van ${title}`} onClick={() => setPreview(false)}>
          <div className="shop-img-modal" onClick={(e) => e.stopPropagation()}>
            <div className="row between">
              <strong>{title}</strong>
              <button type="button" className="btn ghost small" onClick={() => setPreview(false)}>
                Sluiten
              </button>
            </div>
            <img src={src} alt={`Afbeelding van ${title}`} className="shop-img-full" />
            <div className="row">
              <button type="button" className="btn small" disabled={busy} onClick={() => void pick()}>
                <Upload size={14} aria-hidden /> Andere foto kiezen
              </button>
              {hasLocal && (
                <button
                  type="button"
                  className="btn ghost small"
                  disabled={busy}
                  onClick={() => {
                    setPreview(false);
                    void remove();
                  }}
                >
                  Eigen foto verwijderen
                </button>
              )}
            </div>
          </div>
        </div>
      )}
    </div>
  );
}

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
  const [onlyLowStock, setOnlyLowStock] = useState(false);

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
        <BolActions />

        <WooActions />
        <AmazonActions />

        <StockSync />
        <ShopContextCard />
        <ShopRightsCard />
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
  const read = !!s?.last_sync;
  const lowStock = new Set(s?.low_stock ?? []);
  const allProducts = products.data ?? [];
  const lowStockProducts = allProducts.filter((p) => lowStock.has(p.title));
  const visibleProducts = onlyLowStock && lowStockProducts.length > 0 ? lowStockProducts : allProducts;

  return (
    <div className="stack">
      <div className="row between">
        <BrandIcon name="shopify" size={28} />
        <p className="lead">
          <ShieldCheck size={16} aria-hidden className="inline-icon" /> Elk kwartier haalt de Shopify-agent producten,
          voorraad en de bestellingen van de laatste 30 dagen op. Iets <strong>veranderen</strong> in je winkel gebeurt
          alleen na jouw goedkeuring, of als routine die jij hieronder zelf aanzet.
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
      {lowStockProducts.length > 0 && (
        <div className="card warning stack" role="status" aria-label="Producten bijna uitverkocht">
          <div className="row between wrap">
            <div>
              <strong>
                {lowStockProducts.length === 1
                  ? "1 product is bijna uitverkocht"
                  : `${lowStockProducts.length} producten zijn bijna uitverkocht`}
              </strong>
              <p className="muted">
                {lowStockProducts
                  .slice(0, 3)
                  .map((p) => p.title)
                  .join(", ")}
                {lowStockProducts.length > 3 ? ` (+${lowStockProducts.length - 3} meer)` : ""}. Controleer je voorraad of plan aanvulling.
              </p>
            </div>
            <button type="button" className="btn ghost" onClick={() => setOnlyLowStock((v) => !v)}>
              {onlyLowStock ? "Alle producten tonen" : `Alleen bijna uitverkocht tonen (${lowStockProducts.length})`}
            </button>
          </div>
        </div>
      )}

      <div className="grid four">
        <div className="card">
          <div className="card-label">Winkel</div>
          <div className="status-value">{s?.shop_name ?? settings.shopify_shop}</div>
          <div className="card-note">{s?.last_sync ? `Bijgewerkt ${formatDateTime(s.last_sync)}` : "Nog niet gelezen"}</div>
        </div>
        <div className="card">
          <div className="card-label">Omzet vandaag</div>
          {/* Nog nooit gelezen (bijv. winkel niet gevonden): onbekend, dus een streepje en geen € 0,00. */}
          <div className="kpi small">{readOrDash(read, () => money(s?.revenue_today_cents ?? 0))}</div>
          {!read && <div className="card-note">Nog geen gegevens</div>}
        </div>
        <div className="card">
          <div className="card-label">Bestellingen vandaag</div>
          <div className="kpi small">{readOrDash(read, () => String(s?.orders_today ?? 0))}</div>
          {!read && <div className="card-note">Nog geen gegevens</div>}
        </div>
        <div className="card">
          <div className="card-label">Bijna uitverkocht</div>
          <div className="kpi small">{readOrDash(read, () => String(s?.low_stock.length ?? 0))}</div>
          <div className="card-note">{read ? `van ${s?.product_count ?? 0} producten` : "Nog geen gegevens"}</div>
        </div>
      </div>

      <Restock />

      <EventCard />

      <ProofCard />

      <ShopContextCard />
      <ShopRightsCard />

      <StoreActions />

      <BolActions />

      <WooActions />
      <AmazonActions />

      <StockSync />

      <NewProduct />

      <section>
        <details className="fold" open>
          <summary className="fold-sum">
          <h2 className="section-title">
            {onlyLowStock && lowStockProducts.length > 0 ? `Bijna uitverkocht (${lowStockProducts.length})` : "Producten"}
          </h2>
            <ChevronDown size={18} aria-hidden className="fold-chev" />
          </summary>
        {allProducts.length ? (
          <table className="log-table">
            <thead>
              <tr>
                <th>Afbeelding</th>
                <th>Product</th>
                <th>Status</th>
                <th>Prijs vanaf</th>
                <th>Voorraad</th>
              </tr>
            </thead>
            <tbody>
              {visibleProducts.map((p) => (
                <tr key={p.id}>
                  <td>
                    <ProductThumb
                      productKey={`shopify:${p.id}`}
                      remoteUrl={p.image_url}
                      title={p.title}
                      hasLocal={!!p.has_local_image}
                      onChanged={() => void products.reload()}
                    />
                  </td>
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
        </details>
      </section>

      <section>
        <details className="fold">
          <summary className="fold-sum">
          <h2 className="section-title">Bestellingen (laatste 30 dagen)</h2>
            <ChevronDown size={18} aria-hidden className="fold-chev" />
          </summary>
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
        </details>
      </section>
    </div>
  );
}

const OP_STATUS: Record<string, [string, string]> = {
  wacht_op_goedkeuring: ["Wacht op jou", "via"],
  bezig: ["Bezig…", "via"],
  gedaan: ["Gedaan", "ok"],
  onzeker: ["Onzeker: kijk in Shopify", "off"],
  mislukt: ["Mislukt", "off"],
  afgewezen: ["Afgewezen", "off"],
};

const euro = (c: number | null) => (c === null ? "?" : `€ ${(c / 100).toFixed(2).replace(".", ",")}`);

/**
 * B204: Business Action Orchestrator op de Webshop-pagina. Prijs, voorraad en publiceren aanpassen gaat via de
 * Shopify-agent: met jouw goedkeuring, of zelfstandig als routine binnen de grenzen die je hier instelt. Elke actie
 * wordt vooraf (klopt de oude waarde nog?) en achteraf (staat de nieuwe waarde echt in Shopify?) gecontroleerd.
 */
function StoreActions() {
  const { backend, navigate, onChange } = useApp();
  const [ov, setOv] = useState<BusinessOverview | null>(null);
  const [variants, setVariants] = useState<ShopVariant[]>([]);
  const [variant, setVariant] = useState("");
  const [price, setPrice] = useState("");
  const [qty, setQty] = useState("");
  const [busy, setBusy] = useState(false);
  const [note, setNote] = useState<{ ok: boolean; text: string } | null>(null);
  const reload = useCallback(async () => {
    const [o, v] = await Promise.all([backend.businessOverview(), backend.shopifyVariants()]);
    setOv(o);
    setVariants(v);
    setVariant((cur) => cur || v[0]?.id || "");
  }, [backend]);
  useEffect(() => {
    void reload().catch((e) => setNote({ ok: false, text: errorText(e) }));
    const t = setInterval(() => void reload().catch(() => undefined), 5000);
    return () => clearInterval(t);
  }, [reload]);
  const chosen = variants.find((v) => v.id === variant) ?? null;
  const run = async (f: () => Promise<string>) => {
    setBusy(true);
    setNote(null);
    try {
      setNote({ ok: true, text: await f() });
      onChange();
      await reload();
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };
  const change = (kind: "prijs" | "voorraad" | "status", value: string) =>
    run(async () => {
      const r = await backend.shopifyChange(kind, variant, value);
      return r.waits_because
        ? `"${r.action.title}" wacht op jouw goedkeuring (geen routine: ${r.waits_because}). Er is nog niets in Shopify veranderd.`
        : `"${r.action.title}" valt binnen jouw routineregels en wordt uitgevoerd en gecontroleerd.`;
    });
  const ruleFor = (action: string): BusinessRule =>
    ov?.rules.find((r) => r.agent_id === "shopify" && r.action === action) ?? { agent_id: "shopify", action, enabled: false, max_change_pct: 10, max_qty_delta: 20, max_per_day: 20, updated_at: "" };
  const saveRule = (r: BusinessRule) => run(async () => {
    const saved = await backend.businessRuleSet(r);
    return `Routineregel opgeslagen: ${saved.enabled ? "aan" : "uit"}`;
  });
  return (
    <section className="card stack" role="region" aria-label="Winkelacties">
      <details className="fold" open>
        <summary className="fold-sum">
        <h2 className="section-title">Winkelacties (prijs, voorraad, publiceren)</h2>
          <ChevronDown size={18} aria-hidden className="fold-chev" />
        </summary>
      <MoreInfo summary={<>Standaard <strong>wacht elke winkelwijziging op jouw goedkeuring</strong>.</>}>
        <p className="muted">
          De Shopify-agent zet de wijziging klaar. Standaard <strong>wacht elke wijziging op jouw goedkeuring</strong>. Wil je dat hij routinewerk zelf doet, zet
          dan hieronder een regel aan en geef de Shopify-agent autonomie 3 (Agents → Shopify → Instellingen). ARNET controleert vooraf of de oude waarde nog
          klopt en leest achteraf terug of Shopify de nieuwe waarde echt heeft. Je Shopify-app heeft hiervoor <code>write_products</code> en, voor voorraad,{" "}
          <code>write_inventory</code> nodig.
        </p>
      </MoreInfo>
      {note && (
        <p className={note.ok ? "ok-text" : "error-text"} role="status">
          {note.text}
        </p>
      )}
      {variants.length === 0 ? (
        <p className="muted">Nog geen producten gelezen. Klik bovenaan op "Nu ophalen".</p>
      ) : (
        <div className="stack">
          <label className="field">
            <span>Product</span>
            <select aria-label="Product om aan te passen" value={variant} onChange={(e) => setVariant(e.target.value)}>
              {variants.map((v) => (
                <option key={v.id} value={v.id}>
                  {v.title && v.title !== "Default Title" ? `${v.product_title} – ${v.title}` : v.product_title} · {euro(v.price_cents)} · voorraad {v.inventory ?? "?"}
                  {v.sku ? ` · ${v.sku}` : ""}
                </option>
              ))}
            </select>
          </label>
          <div className="row">
            <input aria-label="Nieuwe prijs" inputMode="decimal" placeholder="Nieuwe prijs, bijv. 26,95" value={price} onChange={(e) => setPrice(e.target.value)} />
            <button className="btn" disabled={busy || !price.trim()} onClick={() => void change("prijs", price)}>
              Prijs aanpassen
            </button>
            <input aria-label="Nieuwe voorraad" inputMode="numeric" placeholder="Nieuwe voorraad, bijv. 8" value={qty} onChange={(e) => setQty(e.target.value)} />
            <button className="btn" disabled={busy || !qty.trim()} onClick={() => void change("voorraad", qty)}>
              Voorraad aanpassen
            </button>
            {chosen && chosen.product_status !== "ARCHIVED" && (
              <button className="btn ghost" disabled={busy} onClick={() => void change("status", chosen.product_status === "ACTIVE" ? "DRAFT" : "ACTIVE")}>
                {chosen.product_status === "ACTIVE" ? "Terug naar concept" : "Publiceren"}
              </button>
            )}
          </div>
        </div>
      )}

      <h3>Routinewerk (zonder te vragen, binnen jouw grenzen)</h3>
      <label className="row">
        <input
          type="checkbox"
          aria-label="Routinewerk gepauzeerd"
          checked={ov?.paused ?? false}
          disabled={busy || !ov}
          onChange={(e) => {
            const pause = e.target.checked;
            void run(async () => {
              await backend.businessPause(pause);
              return pause ? "Routinewerk gepauzeerd: alles wacht weer op jou." : "Routinewerk weer toegestaan.";
            });
          }}
        />
        <span>
          <strong>Pauze</strong>: alle automatische winkelacties stoppen (voorstellen blijven mogelijk)
        </span>
      </label>
      <ul className="cm-list">
        {(ov?.actions ?? []).map(([id, label]) => {
          const r = ruleFor(id);
          // Nieuwe sleutel na opslaan: dan begint de rij opnieuw met de opgeslagen waarden.
          return <RuleRow key={`${id}-${r.updated_at}`} label={label} rule={r} busy={busy} onSave={saveRule} />;
        })}
      </ul>

      <h3>Laatste winkelacties</h3>
      {ov && ov.recent.length === 0 ? (
        <p className="muted">Nog geen winkelacties.</p>
      ) : (
        <ul className="cm-list" aria-label="Laatste winkelacties">
          {(ov?.recent ?? []).map((o) => {
            const [label, cls] = OP_STATUS[o.status] ?? [o.status, "off"];
            return (
              <li key={o.op_key} className="cm-item">
                <div className="cm-item-head">
                  <b>{o.title}</b>
                  <span className={`sw-st ${cls}`}>{label}</span>
                  {o.routine && <span className="sw-st via">routine</span>}
                </div>
                {(o.result || o.error) && <p className="small">{o.error ?? o.result}</p>}
                <p className="muted small">{formatDateTime(o.created_at)}</p>
              </li>
            );
          })}
        </ul>
      )}
      <button className="btn ghost small" onClick={() => navigate("approvals")}>
        Naar Goedkeuringen
      </button>
      </details>
    </section>
  );
}

function RuleRow({ label, rule, busy, onSave }: { label: string; rule: BusinessRule; busy: boolean; onSave: (r: BusinessRule) => void }) {
  const [r, setR] = useState(rule);
  const num = (k: "max_change_pct" | "max_qty_delta" | "max_per_day", v: string) => setR({ ...r, [k]: Number(v) || 0 });
  return (
    <li className="cm-item" aria-label={`Routineregel ${label}`}>
      <label className="row">
        <input type="checkbox" aria-label={`Routine: ${label}`} checked={r.enabled} onChange={(e) => setR({ ...r, enabled: e.target.checked })} />
        <b>{label}</b>
      </label>
      <div className="row small">
        {r.action.endsWith("prijs") && (
          <label className="field">
            <span>Hooguit ± % per keer</span>
            <input aria-label={`Prijsgrens ${label}`} inputMode="numeric" value={r.max_change_pct} onChange={(e) => num("max_change_pct", e.target.value)} />
          </label>
        )}
        {r.action.endsWith("voorraad") && (
          <label className="field">
            <span>Hooguit ± stuks per keer</span>
            <input aria-label={`Voorraadgrens ${label}`} inputMode="numeric" value={r.max_qty_delta} onChange={(e) => num("max_qty_delta", e.target.value)} />
          </label>
        )}
        <label className="field">
          <span>Hooguit per dag</span>
          <input aria-label={`Daggrens ${label}`} inputMode="numeric" value={r.max_per_day} onChange={(e) => num("max_per_day", e.target.value)} />
        </label>
        <button className="btn small" disabled={busy} onClick={() => onSave(r)}>
          Opslaan
        </button>
      </div>
    </li>
  );
}

/** B206: bol.com-aanbiedingen lezen en prijs/voorraad aanpassen (zelfde regels als Shopify). */
function BolActions() {
  const { backend, navigate, onChange } = useApp();
  const [st, setSt] = useState<BolStatus | null>(null);
  const [offers, setOffers] = useState<BolOffer[]>([]);
  const [offer, setOffer] = useState("");
  const [price, setPrice] = useState("");
  const [qty, setQty] = useState("");
  const [busy, setBusy] = useState(false);
  const [note, setNote] = useState<{ ok: boolean; text: string } | null>(null);
  const reload = useCallback(async () => {
    const [s, o] = await Promise.all([backend.bolStatus(), backend.bolOffers()]);
    setSt(s);
    setOffers(o);
    setOffer((cur) => cur || o[0]?.offer_id || "");
  }, [backend]);
  useEffect(() => {
    void reload().catch(() => undefined);
  }, [reload]);
  const run = async (f: () => Promise<string>) => {
    setBusy(true);
    setNote(null);
    try {
      setNote({ ok: true, text: await f() });
      onChange();
      await reload();
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };
  const change = (kind: "prijs" | "voorraad", value: string) =>
    run(async () => {
      const r = await backend.bolChange(kind, offer, value);
      return r.waits_because
        ? `"${r.action.title}" wacht op jouw goedkeuring (geen routine: ${r.waits_because}). Er is nog niets op bol.com veranderd.`
        : `"${r.action.title}" valt binnen jouw routineregels en wordt uitgevoerd en gecontroleerd.`;
    });
  if (!st) return null;
  if (!st.configured)
    return (
      <section className="card stack" role="region" aria-label="bol.com">
        <h2 className="section-title">bol.com</h2>
        <p className="muted">
          Verkoop je ook op bol.com?{" "}
          <button className="link" onClick={() => navigate("settings", "webshop")}>
            Vul je bol.com API-sleutel in bij Instellingen → Webshop
          </button>
          .
        </p>
      </section>
    );
  const chosen = offers.find((o) => o.offer_id === offer) ?? null;
  return (
    <section className="card stack" role="region" aria-label="bol.com">
      <details className="fold" open>
        <summary className="fold-sum">
          <h2 className="section-title">bol.com</h2>
          <ChevronDown size={18} aria-hidden className="fold-chev" />
        </summary>
      <div className="row between">
        <button className="btn ghost" disabled={busy} onClick={() => void run(async () => `${(await backend.bolSyncNow()).offers} aanbieding(en) gelezen`)}>
          <RefreshCw size={16} aria-hidden /> Nu ophalen
        </button>
      </div>
      <p className="muted">
        {st.last_sync ? `Bijgewerkt ${formatDateTime(st.last_sync)} · ${st.offers} aanbieding(en)` : "Nog niet gelezen"}. Prijs en voorraad aanpassen gaat via de
        Shopify-agent met dezelfde regels: jouw goedkeuring, of routine binnen je grenzen. Staffelprijzen past ARNET niet aan.
      </p>
      {st.last_error && <div className="card warning">Laatste poging mislukt: {st.last_error}</div>}
      {note && (
        <p className={note.ok ? "ok-text" : "error-text"} role="status">
          {note.text}
        </p>
      )}
      {offers.length > 0 && (
        <div className="stack">
          <label className="field">
            <span>Aanbieding</span>
            <select aria-label="bol.com-aanbieding om aan te passen" value={offer} onChange={(e) => setOffer(e.target.value)}>
              {offers.map((o) => (
                <option key={o.offer_id} value={o.offer_id}>
                  {o.reference || "zonder referentie"} · EAN {o.ean} · {euro(o.price_cents)}
                  {o.tiered ? " (staffel)" : ""} · voorraad {o.stock ?? "?"}
                </option>
              ))}
            </select>
          </label>
          <div className="row">
            <input aria-label="Nieuwe bol.com-prijs" inputMode="decimal" placeholder="Nieuwe prijs, bijv. 26,95" value={price} onChange={(e) => setPrice(e.target.value)} />
            <button className="btn" disabled={busy || !price.trim() || !!chosen?.tiered} onClick={() => void change("prijs", price)}>
              Prijs aanpassen
            </button>
            <input aria-label="Nieuwe bol.com-voorraad" inputMode="numeric" placeholder="Nieuwe voorraad, bijv. 8" value={qty} onChange={(e) => setQty(e.target.value)} />
            <button className="btn" disabled={busy || !qty.trim()} onClick={() => void change("voorraad", qty)}>
              Voorraad aanpassen
            </button>
          </div>
        </div>
      )}
        </details>
    </section>
  );
}

/** B312: Amazon-listings lezen en prijs/voorraad aanpassen (zelfde regels; Amazon controleert eerst). */
function AmazonActions() {
  const { backend, navigate, onChange } = useApp();
  const [st, setSt] = useState<AmazonStatus | null>(null);
  const [list, setList] = useState<AmazonItem[]>([]);
  const [sku, setSku] = useState("");
  const [price, setPrice] = useState("");
  const [qty, setQty] = useState("");
  const [busy, setBusy] = useState(false);
  const [note, setNote] = useState<{ ok: boolean; text: string } | null>(null);
  const reload = useCallback(async () => {
    const [s, l] = await Promise.all([backend.amazonStatus(), backend.amazonItems()]);
    setSt(s);
    setList(l);
    setSku((cur) => cur || l[0]?.sku || "");
  }, [backend]);
  useEffect(() => {
    void reload().catch(() => undefined);
  }, [reload]);
  const run = async (f: () => Promise<string>) => {
    setBusy(true);
    setNote(null);
    try {
      setNote({ ok: true, text: await f() });
      onChange();
      await reload();
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };
  const change = (kind: "prijs" | "voorraad", value: string) =>
    run(async () => {
      const r = await backend.amazonChange(kind, sku, value);
      return r.waits_because
        ? `"${r.action.title}" wacht op jouw goedkeuring (geen routine: ${r.waits_because}). Er is nog niets op Amazon veranderd.`
        : `"${r.action.title}" valt binnen jouw routineregels en wordt uitgevoerd en gecontroleerd.`;
    });
  if (!st) return null;
  if (!st.configured)
    return (
      <section className="card stack" role="region" aria-label="Amazon">
        <h2 className="section-title">Amazon</h2>
        <p className="muted">
          Verkoop je ook op Amazon?{" "}
          <button className="link" onClick={() => navigate("settings", "webshop")}>
            Vul je Amazon-sleutels in bij Instellingen → Webshop
          </button>
          . Daarvoor heb je een eigen ontwikkelaarsapp bij Amazon nodig.
        </p>
      </section>
    );
  const chosen = list.find((i) => i.sku === sku) ?? null;
  return (
    <section className="card stack" role="region" aria-label="Amazon">
      <div className="row between">
        <h2 className="section-title">Amazon ({st.marketplace})</h2>
        <button className="btn ghost" disabled={busy} onClick={() => void run(async () => `${(await backend.amazonSyncNow()).items} listing(s) gelezen`)}>
          <RefreshCw size={16} aria-hidden /> Nu ophalen
        </button>
      </div>
      <p className="muted">
        {st.last_sync ? `Bijgewerkt ${formatDateTime(st.last_sync)} · ${st.items} listing(s)` : "Nog niet gelezen"}. Amazon controleert elke wijziging eerst; pas
        daarna past ARNET echt aan. Amazon verwerkt het meestal binnen enkele minuten. Voorraad alleen bij eigen verzending (niet FBA).
      </p>
      {st.last_error && <div className="card warning">Laatste poging mislukt: {st.last_error}</div>}
      {note && (
        <p className={note.ok ? "ok-text" : "error-text"} role="status">
          {note.text}
        </p>
      )}
      {list.length > 0 && (
        <div className="stack">
          <label className="field">
            <span>Listing</span>
            <select aria-label="Amazon-listing om aan te passen" value={sku} onChange={(e) => setSku(e.target.value)}>
              {list.map((i) => (
                <option key={i.sku} value={i.sku}>
                  {i.name || i.sku} · {i.sku} · {euro(i.price_cents)} · {i.fba ? "FBA" : `voorraad ${i.quantity ?? "?"}`}
                </option>
              ))}
            </select>
          </label>
          <div className="row">
            <input aria-label="Nieuwe Amazon-prijs" inputMode="decimal" placeholder="Nieuwe prijs incl. btw, bijv. 26,95" value={price} onChange={(e) => setPrice(e.target.value)} />
            <button className="btn" disabled={busy || !price.trim()} onClick={() => void change("prijs", price)}>
              Prijs aanpassen
            </button>
            <input aria-label="Nieuwe Amazon-voorraad" inputMode="numeric" placeholder="Nieuwe voorraad, bijv. 8" value={qty} onChange={(e) => setQty(e.target.value)} />
            <button className="btn" disabled={busy || !qty.trim() || !!chosen?.fba} onClick={() => void change("voorraad", qty)}>
              Voorraad aanpassen
            </button>
          </div>
        </div>
      )}
    </section>
  );
}

/** B207: WooCommerce-producten lezen, prijs/voorraad aanpassen en publiceren (zelfde regels als Shopify). */
function WooActions() {
  const { backend, navigate, onChange } = useApp();
  const [st, setSt] = useState<WooStatus | null>(null);
  const [list, setList] = useState<WooItem[]>([]);
  const [item, setItem] = useState("");
  const [price, setPrice] = useState("");
  const [qty, setQty] = useState("");
  const [busy, setBusy] = useState(false);
  const [note, setNote] = useState<{ ok: boolean; text: string } | null>(null);
  const reload = useCallback(async () => {
    const [s, l] = await Promise.all([backend.wooStatus(), backend.wooItems()]);
    setSt(s);
    setList(l);
    setItem((cur) => cur || l[0]?.id || "");
  }, [backend]);
  useEffect(() => {
    void reload().catch(() => undefined);
  }, [reload]);
  const run = async (f: () => Promise<string>) => {
    setBusy(true);
    setNote(null);
    try {
      setNote({ ok: true, text: await f() });
      onChange();
      await reload();
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };
  const change = (kind: "prijs" | "voorraad" | "status", value: string) =>
    run(async () => {
      const r = await backend.wooChange(kind, item, value);
      return r.waits_because
        ? `"${r.action.title}" wacht op jouw goedkeuring (geen routine: ${r.waits_because}). Er is nog niets in je winkel veranderd.`
        : `"${r.action.title}" valt binnen jouw routineregels en wordt uitgevoerd en gecontroleerd.`;
    });
  if (!st) return null;
  if (!st.configured)
    return (
      <section className="card stack" role="region" aria-label="WooCommerce">
        <h2 className="section-title">WooCommerce</h2>
        <p className="muted">
          Heb je een WooCommerce-winkel?{" "}
          <button className="link" onClick={() => navigate("settings", "webshop")}>
            Vul je WooCommerce-sleutel in bij Instellingen → Webshop
          </button>
          .
        </p>
      </section>
    );
  const chosen = list.find((i) => i.id === item) ?? null;
  return (
    <section className="card stack" role="region" aria-label="WooCommerce">
      <details className="fold" open>
        <summary className="fold-sum">
          <h2 className="section-title">WooCommerce</h2>
          <ChevronDown size={18} aria-hidden className="fold-chev" />
        </summary>
      <div className="row between">
        <button className="btn ghost" disabled={busy} onClick={() => void run(async () => `${(await backend.wooSyncNow()).items} product(en) en variant(en) gelezen`)}>
          <RefreshCw size={16} aria-hidden /> Nu ophalen
        </button>
      </div>
      <p className="muted">
        {st.last_sync ? `Bijgewerkt ${formatDateTime(st.last_sync)} · ${st.items} product(en) en variant(en)` : "Nog niet gelezen"}. Aanpassen gaat via de
        Shopify-agent met dezelfde regels: jouw goedkeuring, of routine binnen je grenzen. Een product met een aanbiedingsprijs krijgt geen nieuwe gewone prijs.
      </p>
      {st.last_error && <div className="card warning">Laatste poging mislukt: {st.last_error}</div>}
      {note && (
        <p className={note.ok ? "ok-text" : "error-text"} role="status">
          {note.text}
        </p>
      )}
      {list.length > 0 && (
        <div className="stack">
          <label className="field">
            <span>Product</span>
            <select aria-label="WooCommerce-product om aan te passen" value={item} onChange={(e) => setItem(e.target.value)}>
              {list.map((i) => (
                <option key={i.id} value={i.id}>
                  {i.name}
                  {i.sku ? ` · ${i.sku}` : ""} · {euro(i.regular_price_cents)}
                  {i.on_sale ? " (aanbieding)" : ""} · voorraad {i.manage_stock ? (i.stock ?? "?") : "niet beheerd"}
                </option>
              ))}
            </select>
          </label>
          <div className="row">
            <input aria-label="Nieuwe WooCommerce-prijs" inputMode="decimal" placeholder="Nieuwe prijs, bijv. 26,95" value={price} onChange={(e) => setPrice(e.target.value)} />
            <button className="btn" disabled={busy || !price.trim() || !!chosen?.on_sale} onClick={() => void change("prijs", price)}>
              Prijs aanpassen
            </button>
            <input aria-label="Nieuwe WooCommerce-voorraad" inputMode="numeric" placeholder="Nieuwe voorraad, bijv. 8" value={qty} onChange={(e) => setQty(e.target.value)} />
            <button className="btn" disabled={busy || !qty.trim() || !chosen?.manage_stock} onClick={() => void change("voorraad", qty)}>
              Voorraad aanpassen
            </button>
            {chosen && (
              <button className="btn ghost" disabled={busy} onClick={() => void change("status", chosen.status === "publish" ? "draft" : "publish")}>
                {chosen.status === "publish" ? "Terug naar concept" : "Publiceren"}
              </button>
            )}
          </div>
          <table className="log-table" aria-label="WooCommerce-producten">
            <thead>
              <tr>
                <th>Afbeelding</th>
                <th>Product</th>
                <th>Prijs</th>
                <th>Voorraad</th>
              </tr>
            </thead>
            <tbody>
              {list.map((i) => (
                <tr key={i.id}>
                  <td>
                    <ProductThumb
                      productKey={`woo:${i.id}`}
                      remoteUrl={i.image_url}
                      title={i.name}
                      hasLocal={!!i.has_local_image}
                      onChanged={() => void reload()}
                    />
                  </td>
                  <td>
                    {i.name}
                    {i.sku && <span className="muted small"> · {i.sku}</span>}
                  </td>
                  <td>{euro(i.regular_price_cents)}</td>
                  <td>{i.manage_stock ? (i.stock ?? "–") : "niet beheerd"}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
        </details>
    </section>
  );
}

const SHOPS: [string, string][] = [
  ["shopify", "Shopify"],
  ["bol", "bol.com"],
  ["woo", "WooCommerce"],
  ["amazon", "Amazon"],
];
const shopName = (id: string) => SHOPS.find(([x]) => x === id)?.[1] ?? id;

/**
 * B212: voorraad gelijk houden tussen winkels. Eén leidende winkel; producten gekoppeld op SKU (bol.com: je referentie).
 * Verschillen worden voorraadwijzigingen met de gewone regels (goedkeuring of routine). Staat het aan, dan vergelijkt
 * ARNET na elke nieuwe momentopname vanzelf.
 */
function StockSync() {
  const { backend, onChange } = useApp();
  const [cfg, setCfg] = useState<StockSyncConfig | null>(null);
  const [plan, setPlan] = useState<StockSyncPlan | null>(null);
  const [deduct, setDeduct] = useState<StockDeductConfig | null>(null);
  const [busy, setBusy] = useState(false);
  const [note, setNote] = useState<{ ok: boolean; text: string } | null>(null);
  useEffect(() => {
    void backend.stockSyncGet().then(setCfg).catch(() => undefined);
    void backend.stockDeductGet().then(setDeduct).catch(() => setDeduct(null));
  }, [backend]);
  const run = async (f: () => Promise<string>) => {
    setBusy(true);
    setNote(null);
    try {
      setNote({ ok: true, text: await f() });
      onChange();
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };
  if (!cfg) return null;
  const save = (enabled: boolean, master: string) =>
    run(async () => {
      const c = await backend.stockSyncSet(enabled, master);
      setCfg(c);
      setPlan(null);
      // Andere leidende winkel: de aftrek telt vanaf nu (B349); de nieuwe stand opnieuw lezen.
      setDeduct(await backend.stockDeductGet());
      return c.enabled ? `Aan: ${shopName(c.master)} is leidend. ARNET vergelijkt na elke nieuwe momentopname.` : "Uit: ARNET vergelijkt niet meer vanzelf.";
    });
  const saveDeduct = (enabled: boolean) =>
    run(async () => {
      const d = await backend.stockDeductSet(enabled);
      setDeduct(d);
      return d.enabled
        ? `Aan: nieuwe verkopen in andere winkels gaan vanaf nu ook van de voorraad in ${shopName(cfg.master)} af (met jouw goedkeuring of als routine).`
        : "Uit: verkopen in andere winkels gaan niet meer van de leidende voorraad af.";
    });
  return (
    <section className="card stack" role="region" aria-label="Voorraad gelijk houden">
      <details className="fold">
        <summary className="fold-sum">
        <h2 className="section-title">Voorraad gelijk houden tussen winkels</h2>
          <ChevronDown size={18} aria-hidden className="fold-chev" />
        </summary>
      <MoreInfo summary="Kies de leidende winkel; ARNET zet voorraadverschillen bij andere winkels voor je klaar.">
        <p className="muted">
          Kies de winkel waar je voorraad klopt. Staat een product (zelfde SKU; bij bol.com je referentie) in een andere winkel met een ander aantal, dan zet
          ARNET daar een voorraadwijziging klaar: met jouw goedkeuring, of als routine binnen je grenzen. Standaard werkt dit in één richting: verkopen op
          bol.com gaan dan niet vanzelf van de voorraad in de leidende winkel af.
        </p>
      </MoreInfo>
      <div className="row">
        <label className="field">
          <span>Leidende winkel</span>
          <select aria-label="Leidende winkel" value={cfg.master} disabled={busy} onChange={(e) => void save(cfg.enabled, e.target.value)}>
            {SHOPS.map(([id, name]) => (
              <option key={id} value={id}>
                {name}
              </option>
            ))}
          </select>
        </label>
        <label className="row">
          <input type="checkbox" aria-label="Vanzelf gelijk houden" checked={cfg.enabled} disabled={busy} onChange={(e) => void save(e.target.checked, cfg.master)} />
          <span>Vanzelf gelijk houden (na elke nieuwe momentopname)</span>
        </label>
      </div>
      {deduct && (
        <div className="stack">
          <label className="row">
            <input
              type="checkbox"
              aria-label="Verkopen in andere winkels ook van de leidende voorraad afhalen"
              checked={deduct.enabled}
              disabled={busy}
              onChange={(e) => void saveDeduct(e.target.checked)}
            />
            <span>Verkopen in andere winkels ook van de leidende voorraad afhalen</span>
          </label>
          <MoreInfo summary={`Telt nieuwe verkopen op bol.com of WooCommerce één keer en trekt ze af van ${shopName(cfg.master)}.`}>
            <p className="muted small">
              Staat dit aan, dan telt ARNET elke nieuwe verkoop op bol.com of WooCommerce (besteld ná het aanzetten, niet in {shopName(cfg.master)} zelf)
              één keer, en zet per product één voorraadwijziging klaar in {shopName(cfg.master)}: huidige voorraad min verkocht, nooit onder 0. Met jouw
              goedkeuring, of als routine binnen je grenzen. Wacht er voor dat product nog een wijziging, dan telt ARNET de verkopen later samen, en zolang
              slaat "gelijk houden" dat product over (anders zou het de verkoop elders terugdraaien). Eerlijk: verkopen in Shopify en Amazon telt dit (nog)
              niet mee; een later geannuleerde bestelling komt niet vanzelf terug op de voorraad; liep een wijziging "onzeker" af, dan blijft die verkoop
              meegeteld (kijk dan zelf in je winkel); en valt ARNET precies tijdens het klaarzetten weg, dan wordt die ene verkoop niet afgehaald (liever te
              weinig dan dubbel).
            </p>
          </MoreInfo>
          {deduct.last_note && (
            <p className="muted small">
              Laatste keer klaargezet{deduct.last_run ? ` ${formatDateTime(deduct.last_run)}` : ""}: {deduct.last_note}
            </p>
          )}
        </div>
      )}
      {cfg.last_note && (
        <p className="muted small">
          Laatste keer{cfg.last_run ? ` ${formatDateTime(cfg.last_run)}` : ""}: {cfg.last_note}
        </p>
      )}
      <div className="row">
        <button className="btn ghost" disabled={busy} onClick={() => void run(async () => {
          const p = await backend.stockSyncPlan(cfg.master);
          setPlan(p);
          return p.diffs.length ? `${p.diffs.length} verschil(len) gevonden; ${p.in_sync} product(en) zijn al gelijk.` : `Geen verschillen; ${p.in_sync} product(en) zijn gelijk.`;
        })}>
          Nu vergelijken
        </button>
        <button className="btn" disabled={busy || !plan?.diffs.length} onClick={() => void run(async () => {
          const o = await backend.stockSyncRun(cfg.master);
          setPlan(null);
          setCfg(await backend.stockSyncGet());
          return `Klaargezet: ${o.routine} als routine, ${o.waiting} wacht op jouw goedkeuring${o.skipped.length ? `, ${o.skipped.length} overgeslagen` : ""}.`;
        })}>
          Gelijk zetten
        </button>
      </div>
      {note && (
        <p className={note.ok ? "ok-text" : "error-text"} role="status">
          {note.text}
        </p>
      )}
      {plan && plan.diffs.length > 0 && (
        <ul className="cm-list" aria-label="Voorraadverschillen">
          {plan.diffs.map((d) => (
            <li key={`${d.platform}-${d.item}`} className="cm-item">
              <b>{d.name}</b> · {shopName(d.platform)}: {d.current} → {d.target} <span className="muted small">(SKU {d.sku})</span>
            </li>
          ))}
        </ul>
      )}
      {plan && plan.skipped.length > 0 && <p className="muted small">Overgeslagen: {plan.skipped.join("; ")}</p>}
      </details>
    </section>
  );
}

/** B351: proefwijziging met je echte winkel (eindtest C, E, H): voorraad +1, controleren, terugzetten. */
function ProofCard() {
  const { backend, navigate, onChange } = useApp();
  const [proof, setProof] = useState<Proof | null>(null);
  const [variants, setVariants] = useState<ShopVariant[]>([]);
  const [variant, setVariant] = useState("");
  const [note, setNote] = useState<{ ok: boolean; text: string } | null>(null);
  const reload = useCallback(async () => {
    const [p, v] = await Promise.all([backend.proofStatus(), backend.shopifyVariants()]);
    setProof(p);
    setVariants(v.filter((x) => x.inventory !== null && x.inventory_item_id));
  }, [backend]);
  useEffect(() => {
    void reload().catch(() => setProof(null));
    const t = setInterval(() => void reload().catch(() => undefined), 5000);
    return () => clearInterval(t);
  }, [reload]);
  if (!proof) return null;
  const act = async (f: () => Promise<{ waits_because: string | null }>, what: string) => {
    setNote(null);
    try {
      const r = await f();
      setNote({ ok: true, text: r.waits_because ? `${what} klaargezet. Keur het goed bij Goedkeuringen; daarna voert ARNET het uit en leest Shopify terug.` : `${what} gaat als routine door (binnen jouw regels).` });
      onChange();
      await reload();
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    }
  };
  const mark: Record<string, string> = { ja: "ok", nee: "off", "nog niet": "via" };
  const chosen = variant || variants[0]?.id || "";
  return (
    <section className="card stack" role="region" aria-label="Proefwijziging">
      <h2 className="section-title">Proefwijziging met je echte winkel</h2>
      <p className="muted">
        Laat zien dat ARNET echt iets in Shopify kan wijzigen én controleren. Kies een testproduct: de voorraad gaat 1 omhoog (na jouw goedkeuring),
        ARNET leest in Shopify terug of het klopt, en daarna zet je hem met één klik terug. Er wordt niets verkocht of betaald.
      </p>
      <div className="row">
        <select aria-label="Testproduct" value={chosen} onChange={(e) => setVariant(e.target.value)} disabled={!proof.can_start || variants.length === 0}>
          {variants.map((v) => (
            <option key={v.id} value={v.id}>
              {v.title && v.title !== "Default Title" ? `${v.product_title} – ${v.title}` : v.product_title} ({v.inventory})
            </option>
          ))}
        </select>
        <button className="btn" disabled={!proof.can_start || !chosen} onClick={() => void act(() => backend.proofStart(chosen), "Proefwijziging (+1)")}>
          Proef starten (+1)
        </button>
        <button className="btn ghost" disabled={!proof.can_revert} onClick={() => void act(() => backend.proofRevert(), "Terugzetten")}>
          Terugzetten
        </button>
        <button
          className="btn ghost"
          disabled={!proof.can_start_product}
          onClick={async () => {
            setNote(null);
            try {
              await backend.proofProduct();
              setNote({ ok: true, text: "Testproduct klaargezet. Keur het goed bij Goedkeuringen; daarna maakt ARNET het als concept aan (niet zichtbaar voor klanten) en leest het terug. Verwijderen doe je zelf in Shopify." });
              onChange();
              await reload();
            } catch (e) {
              setNote({ ok: false, text: errorText(e) });
            }
          }}
        >
          Testproduct als concept (D)
        </button>
        {proof.up?.approval === "wacht" || proof.back?.approval === "wacht" || proof.product?.approval === "wacht" ? (
          <button className="link" onClick={() => navigate("approvals")}>
            Naar Goedkeuringen
          </button>
        ) : null}
      </div>
      {variants.length === 0 && <p className="muted small">Nog geen producten met bekende voorraad; haal eerst de winkelgegevens op.</p>}
      {note && (
        <p className={note.ok ? "ok-text" : "error-text"} role="status">
          {note.text}
        </p>
      )}
      <ul className="cm-list" aria-label="Eindtest">
        {proof.checks.map((c) => (
          <li key={c.code} className="row">
            <span className={`sw-st ${mark[c.state] ?? "off"}`}>
              {c.code}: {c.state}
            </span>
            <span className="small">{c.label}</span>
          </li>
        ))}
      </ul>
      {proof.evidence && (
        <details>
          <summary>Bewijs (om te bewaren of door te sturen)</summary>
          <pre className="small" style={{ whiteSpace: "pre-wrap" }}>
            {proof.evidence}
          </pre>
        </details>
      )}
    </section>
  );
}

/** B331: bij lage voorraad vanzelf het team inzetten (werkstroom "Winkeltaak met het team"). Standaard uit. */
function EventCard() {
  const { backend } = useApp();
  const [cfg, setCfg] = useState<EventConfig | null>(null);
  const [runs, setRuns] = useState<EventRun[]>([]);
  const [max, setMax] = useState("3");
  const [note, setNote] = useState<{ ok: boolean; text: string } | null>(null);
  useEffect(() => {
    void backend.eventConfig().then((c) => {
      setCfg(c);
      setMax(String(c.max_per_day));
    }).catch(() => setCfg(null));
    void backend.eventRuns().then(setRuns).catch(() => setRuns([]));
  }, [backend]);
  if (!cfg) return null;
  const save = async (enabled: boolean) => {
    setNote(null);
    try {
      const c = await backend.eventConfigSet(enabled, Number(max));
      setCfg(c);
      setNote({ ok: true, text: enabled ? "Aan. Na nieuwe winkelgegevens zet ARNET het team in voor producten die bijna op zijn." : "Uit. Er start niets meer vanzelf." });
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    }
  };
  return (
    <section className="card stack" role="region" aria-label="Vanzelf bij lage voorraad">
      <h2 className="section-title">Vanzelf bij lage voorraad</h2>
      <MoreInfo summary="Start automatisch een voorraadcheck met het team; bijbestellen en betalen blijven altijd bij jou.">
        <p className="muted">
          Als een product bijna op raakt, start ARNET zelf de werkstroom "Winkeltaak met het team": Growth analyseert en geeft een aanvulvoorstel, Finance
          toetst aan je doelen, en de Shopify-agent zet hooguit één winkelwijziging klaar (bijvoorbeeld een prijs). Die wacht op jouw goedkeuring, tenzij
          je daar een routineregel voor aanzette. Het team verhoogt de voorraad niet zonder echte nieuwe voorraad; bijbestellen doe je zelf, ARNET bestelt
          en betaalt niets. Per product hooguit één keer per week; werkt alleen zolang ARNET of de achtergronddienst draait. Noodstop en pauze gelden altijd.
        </p>
      </MoreInfo>
      <div className="row">
        <label className="row">
          Hooguit per dag
          <input aria-label="Hooguit per dag" type="number" min={1} max={10} value={max} onChange={(e) => setMax(e.target.value)} style={{ width: 64 }} />
        </label>
        <button className="btn" onClick={() => void save(!cfg.enabled)}>
          {cfg.enabled ? "Uitzetten" : "Aanzetten"}
        </button>
        <span className={`sw-st ${cfg.enabled ? "ok" : "off"}`}>{cfg.enabled ? `aan (hooguit ${cfg.max_per_day} per dag)` : "uit"}</span>
      </div>
      {note && (
        <p className={note.ok ? "ok-text" : "error-text"} role="status">
          {note.text}
        </p>
      )}
      {runs.length > 0 && (
        <ul className="cm-list" aria-label="Vanzelf gestart">
          {runs.map((r) => (
            <li key={r.id} className="small">
              {formatDateTime(r.started_at)}: {r.name}, {r.root_id > 0 ? `werkstroom #${r.root_id}` : `niet gestart: ${r.error ?? "onbekende fout"}`}
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}

/** B322: bedrijfscontext per winkel. Vers uitgerekend uit wat ARNET al heeft opgehaald; doelen staan in het geheugen. */
function ShopContextCard() {
  const { backend, navigate } = useApp();
  const [ctx, setCtx] = useState<ShopContextT | null>(null);
  const [failed, setFailed] = useState<string | null>(null);
  const [where, setWhere] = useState("Winkel");
  const [goal, setGoal] = useState("");
  const [note, setNote] = useState<{ ok: boolean; text: string } | null>(null);
  const load = useCallback(
    () =>
      backend
        .shopContext()
        .then((c) => {
          setCtx(c);
          setFailed(null);
        })
        .catch((e) => setFailed(errorText(e))),
    [backend],
  );
  useEffect(() => {
    void load();
  }, [load]);
  if (!ctx) {
    return failed ? (
      <section className="card stack" role="region" aria-label="Bedrijfscontext per winkel">
        <h2 className="section-title">Bedrijfscontext per winkel</h2>
        <p className="error-text">Niet beschikbaar: {failed}</p>
      </section>
    ) : null;
  }
  const shown = ctx.shops.filter((s) => s.connected || s.last_sync);
  const unlinkedGoals = ctx.shops.filter((s) => !(s.connected || s.last_sync) && s.goals.length > 0);
  const goalText = (g: { title: string; content: string }) => (g.content.trim() && g.content.trim() !== g.title.trim() ? `${g.title}: ${g.content}` : g.title);
  return (
    <section className="card stack" role="region" aria-label="Bedrijfscontext per winkel">
      <h2 className="section-title">Bedrijfscontext per winkel</h2>
      <p className="muted">
        Wat ARIA en de agents per winkel weten als basis voor advies en voorstellen: verkoop van de laatste 30 dagen, wat bijna op is, wat op jou
        wacht, rechten en jouw doelen. Elke keer vers uitgerekend uit wat ARNET heeft opgehaald; zonder gegevens staat er "geen gegevens", nooit 0.
      </p>
      {ctx.paused && <p className="error-text">Winkelacties staan op pauze: er wordt niets uitgevoerd.</p>}
      <div className="stack" aria-label="Doelen en afspraken">
        <b>Doelen en afspraken</b>
        {ctx.goals.length === 0 && ctx.shops.every((s) => s.goals.length === 0) ? (
          <p className="muted small">Nog geen doelen vastgelegd. ARIA verzint ze niet; voeg ze hieronder toe.</p>
        ) : (
          ctx.goals.map((g) => (
            <p key={g.id} className="small">
              Alle winkels: {goalText(g)}
            </p>
          ))
        )}
        {unlinkedGoals.flatMap((s) =>
          s.goals.map((g) => (
            <p key={g.id} className="small">
              {s.name} (niet gekoppeld): {goalText(g)}
            </p>
          )),
        )}
        <div className="row">
          <select aria-label="Voor welke winkel" value={where} onChange={(e) => setWhere(e.target.value)}>
            <option value="Winkel">Alle winkels</option>
            <option value="Shopify">Shopify</option>
            <option value="bol.com">bol.com</option>
            <option value="WooCommerce">WooCommerce</option>
            <option value="Amazon">Amazon</option>
          </select>
          <input aria-label="Nieuw doel" placeholder="Bijv. marge minstens 30%" value={goal} maxLength={200} onChange={(e) => setGoal(e.target.value)} />
          <button
            className="btn ghost"
            disabled={!goal.trim()}
            onClick={async () => {
              setNote(null);
              try {
                await backend.memoryAdd({ agent_id: null, kind: "voorkeur", project: where, title: goal.trim(), content: goal.trim(), source: "", checked_at: null });
                setGoal("");
                setNote({ ok: true, text: "Doel bewaard in het geheugen (gedeeld met alle agents)." });
                await load();
              } catch (e) {
                setNote({ ok: false, text: errorText(e) });
              }
            }}
          >
            Doel toevoegen
          </button>
        </div>
        <p className="muted small">
          Doelen staan in het gewone geheugen (project "Winkel" of de naam van de winkel); wijzigen of verwijderen doe je bij{" "}
          <button className="link" onClick={() => navigate("agents")}>
            Agents → Kennis
          </button>
          .
        </p>
        {note && (
          <p className={note.ok ? "ok-text" : "error-text"} role="status">
            {note.text}
          </p>
        )}
      </div>
      {shown.length === 0 ? (
        <p className="muted">Nog geen winkel gekoppeld, dus nog geen bedrijfscontext.</p>
      ) : (
        <ul className="cm-list" aria-label="Winkels">
          {shown.map((s) => (
            <li key={s.platform} className="cm-item" aria-label={`Context ${s.name}`}>
              <div className="cm-item-head">
                <b>{s.name}</b>
                <span className="muted small">{s.last_sync ? `opgehaald ${formatDateTime(s.last_sync)}` : "nog niet opgehaald"}</span>
              </div>
              {s.last_error && <p className="error-text small">Laatste poging mislukte: {s.last_error}</p>}
              {s.last_sync && (
                <>
                  <p className="small">
                    {s.products === null ? "Producten: geen gegevens" : `${s.products} product(en)`} ·{" "}
                    {s.sales === null
                      ? "verkoop: geen gegevens"
                      : `${s.sales.orders} bestelling(en), ${s.sales.units} stuk(s)${s.sales.revenue_cents === null ? ", omzetbedrag onbekend" : `, ${formatMoney(s.sales.revenue_cents, s.sales.currency)}`}`}
                  </p>
                  {s.sales_note && <p className="muted small">{s.sales_note}</p>}
                  {s.top.length > 0 && <p className="small">Best verkocht: {s.top.map(([n, q]) => `${n} (${q})`).join(", ")}</p>}
                  {s.low_stock_count > 0 && (
                    <p className="small">
                      Bijna op ({s.low_stock_count}): {s.low_stock.join(", ")}
                    </p>
                  )}
                </>
              )}
              {(s.waiting > 0 || s.done_7d + s.failed_7d > 0) && (
                <p className="small">
                  {s.waiting} winkelactie(s) wachten op jou · deze week {s.done_7d} gedaan, {s.failed_7d} mislukt of onzeker
                </p>
              )}
              {s.rights.length > 0 && <p className="muted small">Rechten: {s.rights.map((r) => `${r.action} ${r.state}`).join(", ")}</p>}
              {s.goals.map((g) => (
                <p key={g.id} className="small">
                  Doel: {goalText(g)}
                </p>
              ))}
            </li>
          ))}
        </ul>
      )}
      {ctx.restock > 0 && <p className="small">Aanvulvoorstel: {ctx.restock} product(en) raken binnenkort op (zie Aanvullen).</p>}
    </section>
  );
}

/** B321: rechten per winkel (ja/nee/onbekend) en wat er ontbreekt. Controleren schrijft niets. */
function ShopRightsCard() {
  const { backend } = useApp();
  const [list, setList] = useState<ShopRightsT[] | null>(null);
  const [busy, setBusy] = useState(false);
  const [note, setNote] = useState<{ ok: boolean; text: string } | null>(null);
  useEffect(() => {
    void backend.shopRights().then(setList).catch(() => setList([]));
  }, [backend]);
  if (!list) return null;
  const connected = list.filter((s) => s.connected);
  const mark: Record<string, string> = { ja: "ok", nee: "off", onbekend: "via" };
  return (
    <section className="card stack" role="region" aria-label="Rechten per winkel">
      <div className="row between">
        <h2 className="section-title">Rechten per winkel</h2>
        <button
          className="btn ghost"
          disabled={busy || connected.length === 0}
          onClick={async () => {
            setBusy(true);
            setNote(null);
            try {
              setList(await backend.shopRightsCheck());
              setNote({ ok: true, text: "Rechten gecontroleerd. Er is niets aan je winkels veranderd." });
            } catch (e) {
              setNote({ ok: false, text: errorText(e) });
            } finally {
              setBusy(false);
            }
          }}
        >
          Rechten controleren
        </button>
      </div>
      <p className="muted">
        Wat ARNET per winkel mag, vóór je iets probeert. Shopify geeft een lijst met rechten; bol.com, WooCommerce en Amazon niet. Daar staat "onbekend"
        tot de eerste wijziging, en dan zegt ARNET precies wat er ontbreekt.
      </p>
      {note && (
        <p className={note.ok ? "ok-text" : "error-text"} role="status">
          {note.text}
        </p>
      )}
      {connected.length === 0 ? (
        <p className="muted">Nog geen winkel gekoppeld.</p>
      ) : (
        <ul className="cm-list" aria-label="Rechten">
          {connected.map((s) => (
            <li key={s.platform} className="cm-item" aria-label={`Rechten ${s.name}`}>
              <div className="cm-item-head">
                <b>{s.name}</b>
                {s.checked_at && <span className="muted small">gecontroleerd {formatDateTime(s.checked_at)}</span>}
              </div>
              {s.note && <p className="muted small">{s.note}</p>}
              <div className="row">
                {s.rights.map((r) => (
                  <span key={r.action} className={`sw-st ${mark[r.state] ?? "off"}`} title={r.hint}>
                    {r.action}: {r.state}
                  </span>
                ))}
              </div>
              {s.rights
                .filter((r) => r.state === "nee")
                .map((r) => (
                  <p key={r.action} className="small">
                    {r.action}: {r.hint}
                  </p>
                ))}
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}

/** B222: aanvulvoorstel. Alleen advies: ARNET bestelt en betaalt niets. */
function Restock() {
  const { backend, navigate } = useApp();
  const [list, setList] = useState<RestockSuggestion[] | null>(null);
  useEffect(() => {
    void backend.restockSuggestions().then(setList).catch(() => setList([]));
  }, [backend]);
  if (!list) return null;
  return (
    <section className="card stack" role="region" aria-label="Aanvullen">
      <h2 className="section-title">Aanvullen (voorstel)</h2>
      <p className="muted">
        Producten die binnenkort op raken, met hoeveel je ongeveer moet bijbestellen: genoeg voor de levertijd plus 14 dagen, op basis van de verkoop van
        de laatste 30 dagen in Shopify en (op dezelfde SKU) WooCommerce en bol.com. bol.com toont bestellingen maar kort; die tellen mee vanaf het
        koppelen. <strong>ARNET bestelt en betaalt niets</strong>; dat doe je zelf bij je leverancier.
      </p>
      {list.length === 0 ? (
        <p className="muted">Niets dat binnenkort op raakt.</p>
      ) : (
        <ul className="cm-list" aria-label="Aanvulvoorstellen">
          {list.map((s) => (
            <li key={s.variant_id} className="cm-item">
              <div className="cm-item-head">
                <b>{s.name}</b>
                <span className={`sw-st ${s.order_qty > 0 ? "via" : "off"}`}>{s.order_qty > 0 ? `Bestel ± ${s.order_qty}` : "Niet aanvullen"}</span>
              </div>
              <p className="small">
                Voorraad {s.stock}
                {s.days_left !== null ? ` · nog ± ${s.days_left} dag(en)` : ""}
                {s.supplier ? ` · leverancier ${s.supplier}` : ""}
              </p>
              <p className="muted small">{s.reason}</p>
            </li>
          ))}
        </ul>
      )}
      {list.some((s) => s.lead_assumed) && (
        <button className="btn ghost small" onClick={() => navigate("dropshipping")}>
          Levertijden invullen bij Dropshipping
        </button>
      )}
    </section>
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
      <details className="fold">
        <summary className="fold-sum">
        <h2 className="section-title">Nieuw product (als concept in Shopify)</h2>
          <ChevronDown size={18} aria-hidden className="fold-chev" />
        </summary>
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
      </details>
    </section>
  );
}
