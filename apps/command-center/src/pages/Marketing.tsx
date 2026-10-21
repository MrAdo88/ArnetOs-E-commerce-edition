import { useCallback, useState } from "react";
import { Copy, Mail, MessageSquare, RefreshCw, ShieldCheck } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { formatDateTime, formatMoney } from "../lib/format";
import { usePolled } from "../lib/hooks";
import type { Concept } from "../lib/types";

type Feedback = { ok: boolean; text: string } | null;

const roasText = (r: number | null) => (r === null ? "—" : r.toFixed(1).replace(".", ","));

const STATUS: Record<string, string> = { ACTIVE: "Actief", PAUSED: "Gepauzeerd", CAMPAIGN_PAUSED: "Gepauzeerd", ARCHIVED: "Gearchiveerd" };

function Ads() {
  const { backend, navigate, settings } = useApp();
  const overview = usePolled(useCallback(() => backend.marketingOverview(), [backend]), 30000);
  const [feedback, setFeedback] = useState<Feedback>(null);
  const [busy, setBusy] = useState(false);
  const o = overview.data;
  const currency = o?.account?.currency ?? "EUR";

  const syncNow = async () => {
    setBusy(true);
    setFeedback(null);
    try {
      const r = await backend.marketingSyncNow();
      setFeedback({ ok: true, text: `${r.campaigns.length} campagne(s) gelezen` });
      await overview.reload();
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };

  return (
    <section className="stack">
      <div className="row between">
        <h2 className="section-title">Advertenties (Meta, laatste 7 dagen)</h2>
        <button className="btn ghost" disabled={busy} onClick={syncNow}>
          <RefreshCw size={16} aria-hidden /> Nu ophalen
        </button>
      </div>
      {!settings?.meta_ad_account_id && (
        <div className="card warning" role="note">
          <span>
            Nog geen Meta-advertentieaccount gekoppeld.{" "}
            <button className="link" onClick={() => navigate("settings")}>
              Koppelen bij Instellingen
            </button>
          </span>
        </div>
      )}
      {o?.account?.last_error && <div className="card warning">Laatste poging mislukt: {o.account.last_error}</div>}
      {o?.account?.last_sync && o.account.spend_cap_cents === null && (
        <div className="card warning" role="note">
          Er staat geen uitgavenlimiet op je advertentieaccount. Stel er een in bij Meta (Facturering → Limiet voor
          accountuitgaven): dan kan Meta nooit meer uitgeven dan jij wilt, ook niet als er iets misgaat.
        </div>
      )}
      {feedback && (
        <p className={feedback.ok ? "ok-text" : "error-text"} role="status">
          {feedback.text}
        </p>
      )}

      {o?.account?.last_sync && (
        <>
          <div className="grid four">
            <div className="card">
              <div className="card-label">Uitgegeven</div>
              <div className="kpi small">{formatMoney(o.spend_cents, currency)}</div>
            </div>
            <div className="card">
              <div className="card-label">Opbrengst volgens Meta</div>
              <div className="kpi small">{formatMoney(o.value_cents, currency)}</div>
            </div>
            <div className="card">
              <div className="card-label">Winkelomzet per € advertentie</div>
              <div className="kpi small">{roasText(o.blended_roas)}</div>
            </div>
            <div className="card">
              <div className="card-label">Limiet op het account</div>
              <div className="kpi small">{o.account.spend_cap_cents === null ? "Geen" : formatMoney(o.account.spend_cap_cents, currency)}</div>
            </div>
          </div>
          <p className="muted">
            {o.account.name} · bijgewerkt {formatDateTime(o.account.last_sync)}. ROAS = opbrengst per uitgegeven euro; onder 1
            kost een campagne meer dan hij oplevert.
          </p>

          {o.advice.length > 0 && (
            <div className="card">
              <h3>Advies van vandaag</h3>
              <ul className="steps">
                {o.advice.map((a) => (
                  <li key={a.campaign_id}>
                    <span className={`badge ${a.kind === "pauzeren" ? "danger" : "ok"}`}>{a.kind === "pauzeren" ? "Pauzeren?" : "Verhogen?"}</span>{" "}
                    {a.text}
                  </li>
                ))}
              </ul>
              <p className="muted">Alleen advies: de agent verandert niets. Aanpassen doe je zelf in Meta Advertentiebeheer.</p>
            </div>
          )}

          <table className="log-table">
            <thead>
              <tr>
                <th>Campagne</th>
                <th>Status</th>
                <th>Dagbudget</th>
                <th>Uitgegeven</th>
                <th>Kliks</th>
                <th>Aankopen</th>
                <th>Opbrengst</th>
                <th>ROAS</th>
              </tr>
            </thead>
            <tbody>
              {o.campaigns.map((c) => (
                <tr key={c.id}>
                  <td>{c.name}</td>
                  <td className="muted">{STATUS[c.status] ?? c.status}</td>
                  <td className="nowrap">{c.daily_budget_cents === null ? "—" : formatMoney(c.daily_budget_cents, currency)}</td>
                  <td className="nowrap">{formatMoney(c.spend_cents, currency)}</td>
                  <td>{c.clicks}</td>
                  <td>{c.purchases}</td>
                  <td className="nowrap">{formatMoney(c.value_cents, currency)}</td>
                  <td>{roasText(c.roas)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </>
      )}
    </section>
  );
}

function Seo() {
  const { backend } = useApp();
  const seo = usePolled(useCallback(() => backend.marketingSeo(), [backend]), 60000);
  return (
    <section className="stack">
      <h2 className="section-title">SEO-controle webshop</h2>
      {!seo.data?.length ? (
        <p className="muted">Geen verbeterpunten gevonden (of de winkelgegevens zijn nog niet opgehaald).</p>
      ) : (
        <div className="card">
          {seo.data.map((p) => (
            <div key={p.product_id}>
              <h3>{p.title}</h3>
              <ul className="steps">
                {p.issues.map((i) => (
                  <li key={i}>{i}</li>
                ))}
              </ul>
            </div>
          ))}
          <p className="muted">Aanpassen doe je zelf in Shopify (Producten → product → Zoekmachinevermelding).</p>
        </div>
      )}
    </section>
  );
}

function Concepts() {
  const { backend } = useApp();
  const products = usePolled(useCallback(() => backend.shopifyProducts(), [backend]), 60000);
  const [product, setProduct] = useState("");
  const [concept, setConcept] = useState<Concept | null>(null);
  const [feedback, setFeedback] = useState<Feedback>(null);
  const [busy, setBusy] = useState(false);
  const active = products.data?.filter((p) => p.status === "ACTIVE") ?? [];
  const chosen = product || active[0]?.id || "";

  const make = async (kind: "social" | "email") => {
    setBusy(true);
    setFeedback(null);
    try {
      setConcept(await backend.marketingConcept(chosen, kind));
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };

  const copy = async () => {
    if (!concept) return;
    try {
      await navigator.clipboard.writeText(concept.subject ? `${concept.subject}\n\n${concept.text}` : concept.text);
      setFeedback({ ok: true, text: "Gekopieerd" });
    } catch {
      setFeedback({ ok: false, text: "Kopiëren lukte niet — selecteer de tekst en kopieer met Ctrl+C" });
    }
  };

  return (
    <section className="stack">
      <h2 className="section-title">Concepten voor social media en e-mail</h2>
      {active.length === 0 ? (
        <p className="muted">Haal eerst de winkelgegevens op (Webshop) om concepten te maken.</p>
      ) : (
        <div className="card">
          <div className="row">
            <label className="field">
              <span>Product</span>
              <select aria-label="Product" value={chosen} onChange={(e) => setProduct(e.target.value)}>
                {active.map((p) => (
                  <option key={p.id} value={p.id}>
                    {p.title}
                  </option>
                ))}
              </select>
            </label>
            <button className="btn ghost" disabled={busy || !chosen} onClick={() => make("social")}>
              <MessageSquare size={16} aria-hidden /> Social-mediapost
            </button>
            <button className="btn ghost" disabled={busy || !chosen} onClick={() => make("email")}>
              <Mail size={16} aria-hidden /> Nieuwsbrief
            </button>
          </div>
          {concept && (
            <>
              {concept.subject && (
                <p>
                  <strong>Onderwerp:</strong> {concept.subject}
                </p>
              )}
              <textarea aria-label="Concepttekst" rows={9} value={concept.text} onChange={(e) => setConcept({ ...concept, text: e.target.value })} />
              <div className="row">
                <button className="btn ghost" onClick={copy}>
                  <Copy size={16} aria-hidden /> Kopiëren
                </button>
                <span className="muted">
                  {concept.source === "sjabloon" ? "Vaste tekst" : `Geschreven met ${concept.source.replace("ai:", "")}`} — controleer
                  de tekst en plaats hem zelf. De agent plaatst of verstuurt niets.
                </span>
              </div>
            </>
          )}
          {feedback && (
            <p className={feedback.ok ? "ok-text" : "error-text"} role="status">
              {feedback.text}
            </p>
          )}
        </div>
      )}
    </section>
  );
}

export function Marketing() {
  return (
    <div className="stack">
      <p className="lead">
        <ShieldCheck size={16} aria-hidden className="inline-icon" /> De Marketing-agent <strong>leest</strong> je
        advertentiecijfers, geeft advies, controleert je productpagina's en schrijft concepten. Hij kan{" "}
        <strong>geen geld uitgeven</strong> en verandert niets aan je advertenties of winkel.
      </p>
      <Ads />
      <Seo />
      <Concepts />
    </div>
  );
}
