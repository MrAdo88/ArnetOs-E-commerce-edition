import { useCallback, useEffect, useState } from "react";
import { ChevronDown, Copy, Link2, Mail, Megaphone, MessageSquare, Radar, RefreshCw, ShieldCheck, Trash2 } from "lucide-react";
import { useApp } from "../App";
import { CompetitorRadarTab } from "../components/CompetitorRadarTab";
import { errorText } from "../lib/api";
import { formatDateTime, formatMoney } from "../lib/format";
import { usePolled } from "../lib/hooks";
import type { Concept, NewUtmLink } from "../lib/types";
import { ContentCalendar } from "./ContentCalendar";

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
            <button className="link" onClick={() => navigate("settings", "marketing")}>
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

const EMPTY_LINK: NewUtmLink = { base: "", source: "", medium: "", campaign: "", term: "", content: "" };
const MEDIUMS = ["social", "email", "cpc", "paid-social", "influencer", "qr", "affiliate"];

/** Campagnelinks met UTM-codes: zo zie je in Google Analytics welke campagne bezoekers oplevert. */
export function UtmBuilder() {
  const { backend } = useApp();
  const recent = usePolled(useCallback(() => backend.utmRecent(), [backend]), 60000);
  const [link, setLink] = useState<NewUtmLink>(EMPTY_LINK);
  const [made, setMade] = useState<string | null>(null);
  const [feedback, setFeedback] = useState<Feedback>(null);
  const set = (k: keyof NewUtmLink) => (e: { target: { value: string } }) => setLink({ ...link, [k]: e.target.value });

  const copy = async (url: string) => {
    try {
      await navigator.clipboard.writeText(url);
      setFeedback({ ok: true, text: "Link gekopieerd" });
    } catch {
      setFeedback({ ok: false, text: "Kopiëren lukte niet — selecteer de link en kopieer met Ctrl+C" });
    }
  };

  const make = async () => {
    setFeedback(null);
    try {
      const saved = await backend.utmCreate(link);
      setMade(saved.url);
      // Pagina en bron laten staan: vaak maak je meerdere links voor dezelfde campagne
      setLink({ ...link, source: "", term: "", content: "" });
      await recent.reload();
    } catch (e) {
      setMade(null);
      setFeedback({ ok: false, text: errorText(e) });
    }
  };

  return (
    <section className="stack">
      {/* B225: ingeklapt; je maakt zelden een campagnelink. */}
      <details className="fold">
        <summary className="fold-sum">
          <h2 className="section-title">Campagnelinks (UTM)</h2>
          <ChevronDown size={18} aria-hidden className="fold-chev" />
        </summary>
      <div className="card">
        <p className="muted">
          Plak de link van je pagina en vul in waar de link komt te staan. In Google Analytics zie je daarna precies welke
          campagne bezoekers en verkopen oplevert.
        </p>
        <div className="form-grid">
          <label className="field wide">
            <span>Pagina</span>
            <input placeholder="https://jouwwinkel.nl/zomer" value={link.base} onChange={set("base")} />
          </label>
          <label className="field">
            <span>Bron (waar staat de link?)</span>
            <input placeholder="bijv. instagram, nieuwsbrief" value={link.source} onChange={set("source")} />
          </label>
          <label className="field">
            <span>Medium</span>
            <input list="utm-mediums" placeholder="bijv. social, email, cpc" value={link.medium} onChange={set("medium")} />
            <datalist id="utm-mediums">
              {MEDIUMS.map((m) => (
                <option key={m} value={m} />
              ))}
            </datalist>
          </label>
          <label className="field">
            <span>Campagne</span>
            <input placeholder="bijv. zomeractie-2026" value={link.campaign} onChange={set("campaign")} />
          </label>
          <label className="field">
            <span>Zoekwoord (optioneel)</span>
            <input value={link.term} onChange={set("term")} />
          </label>
          <label className="field">
            <span>Variant (optioneel)</span>
            <input placeholder="bijv. knop-rood" value={link.content} onChange={set("content")} />
          </label>
        </div>
        <div className="row">
          <button className="btn primary" onClick={make}>
            <Link2 size={16} aria-hidden /> Link maken
          </button>
        </div>
        {made && (
          <div className="row">
            <code aria-label="Gemaakte link">{made}</code>
            <button className="btn ghost small" onClick={() => copy(made)}>
              <Copy size={14} aria-hidden /> Kopiëren
            </button>
          </div>
        )}
        {feedback && (
          <p className={feedback.ok ? "ok-text" : "error-text"} role="status">
            {feedback.text}
          </p>
        )}
        {!!recent.data?.length && (
          <>
            <h3>Eerder gemaakt</h3>
            <table className="log-table">
              <tbody>
                {recent.data.slice(0, 10).map((l) => (
                  <tr key={l.id}>
                    <td>{l.campaign}</td>
                    <td className="muted">
                      {l.source} / {l.medium}
                    </td>
                    <td className="muted">{formatDateTime(l.created_at)}</td>
                    <td className="nowrap">
                      <button className="btn ghost small" aria-label={`Link ${l.campaign} ${l.source} kopiëren`} onClick={() => copy(l.url)}>
                        <Copy size={14} aria-hidden />
                      </button>
                      <button
                        className="btn ghost small"
                        aria-label={`Link ${l.campaign} ${l.source} verwijderen`}
                        onClick={() => backend.utmDelete(l.id).then(recent.reload)}
                      >
                        <Trash2 size={14} aria-hidden />
                      </button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </>
        )}
      </div>
      </details>
    </section>
  );
}

export function Marketing() {
  const { edition, settings, focus } = useApp();
  const [tab, setTab] = useState<"overzicht" | "radar">(focus === "radar" ? "radar" : "overzicht");
  useEffect(() => {
    if (focus === "radar") setTab("radar");
  }, [focus]);
  // SEO-controle en concepten gaan over webshopproducten: alleen tonen als die er (kunnen) zijn
  const hasShop = (edition?.pages.includes("webshop") ?? true) || !!settings?.shopify_shop;
  const tabBar = (
    <div className="row" role="tablist" aria-label="Marketing onderdelen" style={{ flexWrap: "wrap", gap: 8 }}>
      <button
        type="button"
        role="tab"
        aria-selected={tab === "overzicht"}
        className={tab === "overzicht" ? "btn primary small" : "btn ghost small"}
        onClick={() => setTab("overzicht")}
      >
        <Megaphone size={14} aria-hidden /> Overzicht &amp; Campagnes
      </button>
      <button
        type="button"
        role="tab"
        aria-selected={tab === "radar"}
        className={tab === "radar" ? "btn primary small" : "btn ghost small"}
        onClick={() => setTab("radar")}
      >
        <Radar size={14} aria-hidden /> Concurrentie-radar
      </button>
    </div>
  );
  if (tab === "radar") {
    return (
      <div className="stack">
        {tabBar}
        <CompetitorRadarTab />
      </div>
    );
  }
  return (
    <div className="stack">
      {tabBar}
      <p className="lead">
        <ShieldCheck size={16} aria-hidden className="inline-icon" /> De Marketing-agent <strong>leest</strong> je
        advertentiecijfers en geeft advies{hasShop ? ", controleert je productpagina's en schrijft concepten" : ""}. Hij kan{" "}
        <strong>geen geld uitgeven</strong> en verandert niets aan je advertenties{hasShop ? " of winkel" : ""}.
      </p>
      <Ads />
      <UtmBuilder />
      {hasShop && <Seo />}
      {hasShop && <Concepts />}
      <ContentCalendar />
    </div>
  );
}
