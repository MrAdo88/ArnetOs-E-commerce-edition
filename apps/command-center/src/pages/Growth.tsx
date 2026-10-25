import { useCallback, useEffect, useState } from "react";
import { CalendarDays, Compass, PlusCircle, RefreshCw, Search, ShieldCheck, Trash2 } from "lucide-react";
import { useApp } from "../App";
import { EMPTY_GROWTH_INPUT, errorText } from "../lib/api";
import { centsToInput, formatDateTime, formatMoney, parseEuroInput } from "../lib/format";
import { usePolled } from "../lib/hooks";
import type { GrowthChannel, GrowthEconomics, GrowthFinding, GrowthOverview, GrowthPlanItem, GrowthProduct, GrowthProductInput } from "../lib/types";

type Feedback = { ok: boolean; text: string } | null;

const CHANNEL_STATUS: Record<GrowthChannel["status"], { label: string; tone: string }> = {
  verbonden_lezen: { label: "Gekoppeld (alleen lezen)", tone: "ok" },
  niet_gekoppeld: { label: "Niet gekoppeld", tone: "off" },
  lokaal: { label: "Op je eigen pc", tone: "ok" },
  handmatig: { label: "Jij plaatst zelf", tone: "planned" },
  volgt: { label: "Volgt later", tone: "off" },
};

const CERTAINTY: Record<GrowthFinding["certainty"], string> = {
  vastgesteld: "Vastgesteld",
  vermoeden: "Vermoeden",
  geen_gegevens: "Geen gegevens",
};

const SEVERITY_TONE: Record<GrowthFinding["severity"], string> = { goed: "ok", info: "off", let_op: "demo", probleem: "danger" };

const GOALS: Record<GrowthProductInput["goal"], string> = { verkoop: "Meer verkopen", bekendheid: "Meer bekendheid", leads: "Meer aanvragen (leads)" };

const today = () => new Date().toISOString().slice(0, 10);

function ChannelList() {
  const { backend } = useApp();
  const channels = usePolled(useCallback(() => backend.growthChannels(), [backend]), 30000);
  return (
    <div className="card">
      <div className="card-label">
        <Compass size={14} aria-hidden /> Bronnen en kanalen
      </div>
      <table className="log-table">
        <tbody>
          {(channels.data ?? []).map((c) => (
            <tr key={c.id}>
              <td>
                {c.name}
                <div className="muted">{c.note}</div>
              </td>
              <td className="nowrap">
                <span className={`badge ${CHANNEL_STATUS[c.status].tone}`}>{CHANNEL_STATUS[c.status].label}</span>
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

function ProductForm({ initial, onSaved, onCancel }: { initial: GrowthProduct | null; onSaved: (p: GrowthProduct) => void; onCancel: () => void }) {
  const { backend } = useApp();
  const [f, setF] = useState<GrowthProductInput>(initial ? { ...initial } : { ...EMPTY_GROWTH_INPUT });
  const [money, setMoney] = useState({
    price: centsToInput(initial?.price_cents ?? null),
    cost: centsToInput(initial?.cost_cents ?? null),
    shipping: centsToInput(initial?.shipping_cents ?? null),
    budget: centsToInput(initial?.monthly_budget_cents || null),
  });
  const [error, setError] = useState<string | null>(null);
  const text = (k: keyof GrowthProductInput) => (e: React.ChangeEvent<HTMLInputElement | HTMLTextAreaElement | HTMLSelectElement>) => setF({ ...f, [k]: e.target.value });
  const amount = (k: keyof typeof money) => (e: React.ChangeEvent<HTMLInputElement>) => setMoney({ ...money, [k]: e.target.value });

  const save = async () => {
    const parsed = { price: parseEuroInput(money.price), cost: parseEuroInput(money.cost), shipping: parseEuroInput(money.shipping), budget: parseEuroInput(money.budget) };
    if (Object.values(parsed).some((v) => v === undefined)) {
      setError("Vul bedragen in als 12,50 (of laat ze leeg)");
      return;
    }
    try {
      const saved = await backend.growthSaveProduct(initial?.id ?? null, {
        ...f,
        price_cents: parsed.price ?? null,
        cost_cents: parsed.cost ?? null,
        shipping_cents: parsed.shipping ?? null,
        monthly_budget_cents: parsed.budget ?? 0,
      });
      onSaved(saved);
    } catch (e) {
      setError(errorText(e));
    }
  };

  return (
    <div className="card">
      <div className="form-grid">
        <label className="field wide">
          <span>Naam van het product of de dienst</span>
          <input value={f.name} onChange={text("name")} />
        </label>
        <label className="field wide">
          <span>Link (productpagina)</span>
          <input inputMode="url" placeholder="https://" value={f.url} onChange={text("url")} />
        </label>
        <label className="field wide">
          <span>Wat doet het, welk probleem lost het op?</span>
          <textarea rows={2} value={f.description} onChange={text("description")} />
        </label>
        <label className="field wide">
          <span>Voor wie is het? (als je dat weet)</span>
          <input value={f.audience} onChange={text("audience")} />
        </label>
        <label className="field">
          <span>Verkoopprijs incl. btw (€)</span>
          <input inputMode="decimal" value={money.price} onChange={amount("price")} placeholder={f.shopify_id ? "komt uit Shopify" : ""} />
        </label>
        <label className="field">
          <span>Inkoopprijs per stuk (€)</span>
          <input inputMode="decimal" value={money.cost} onChange={amount("cost")} />
        </label>
        <label className="field">
          <span>Verzendkosten die jij betaalt (€)</span>
          <input inputMode="decimal" value={money.shipping} onChange={amount("shipping")} />
        </label>
        <label className="field">
          <span>Doel</span>
          <select value={f.goal} onChange={text("goal")}>
            {Object.entries(GOALS).map(([k, v]) => (
              <option key={k} value={k}>
                {v}
              </option>
            ))}
          </select>
        </label>
        <label className="field">
          <span>Landen</span>
          <input value={f.countries} onChange={text("countries")} />
        </label>
        <label className="field">
          <span>Advertentiebudget per maand (€, 0 = zonder budget)</span>
          <input inputMode="decimal" value={money.budget} onChange={amount("budget")} placeholder="0" />
        </label>
      </div>
      {error && (
        <p className="error-text" role="alert">
          {error}
        </p>
      )}
      <div className="row">
        <button className="btn primary" onClick={save}>
          Opslaan
        </button>
        <button className="btn ghost" onClick={onCancel}>
          Annuleren
        </button>
      </div>
    </div>
  );
}

function EconomicsCard({ e }: { e: GrowthEconomics }) {
  const m = (v: number | null) => (v === null ? "onbekend" : formatMoney(v, e.currency));
  return (
    <div className="card">
      <div className="card-label">Winst per verkoop</div>
      <table className="log-table">
        <tbody>
          <tr>
            <td>Verkoopprijs{e.price_source === "shopify" ? " (Shopify)" : ""}</td>
            <td>{m(e.price_cents)}</td>
          </tr>
          <tr>
            <td>Zonder btw</td>
            <td>{m(e.price_ex_vat_cents)}</td>
          </tr>
          <tr>
            <td>Inkoop</td>
            <td>− {m(e.cost_cents)}</td>
          </tr>
          <tr>
            <td>Verzending</td>
            <td>− {m(e.shipping_cents ?? 0)}</td>
          </tr>
          <tr>
            <td>Betaalkosten (schatting)</td>
            <td>− {m(e.payment_fee_cents)}</td>
          </tr>
          <tr>
            <td>
              <strong>Over per verkoop</strong>
            </td>
            <td>
              <strong>{m(e.margin_cents)}</strong>
              {e.margin_pct !== null && <span className="muted"> ({e.margin_pct}%)</span>}
            </td>
          </tr>
          <tr>
            <td>Mag een verkoop via advertenties hooguit kosten</td>
            <td>{m(e.break_even_cpa_cents)}</td>
          </tr>
          <tr>
            <td>Nodige opbrengst per € advertentie (break-even-ROAS)</td>
            <td>{e.break_even_roas === null ? "onbekend" : e.break_even_roas.toFixed(2).replace(".", ",")}</td>
          </tr>
        </tbody>
      </table>
      {e.missing.length > 0 && <p className="error-text">Ontbreekt: {e.missing.join(", ")}. ARNET rekent daar niet mee en vult niets zelf in.</p>}
      <div className="card-note">{e.assumptions.join(" · ")}</div>
    </div>
  );
}

function FindingItem({ f }: { f: GrowthFinding }) {
  return (
    <div className="card">
      <div className="row between">
        <strong>{f.title}</strong>
        <span className="row">
          <span className={`badge ${SEVERITY_TONE[f.severity]}`}>{CERTAINTY[f.certainty]}</span>
        </span>
      </div>
      <p>{f.detail}</p>
      {f.evidence.length > 0 && (
        <table className="log-table" aria-label={`Bewijs: ${f.title}`}>
          <thead>
            <tr>
              <th>Bron</th>
              <th>Meting</th>
              <th>Waarde</th>
              <th>Periode</th>
              <th>Opgehaald</th>
            </tr>
          </thead>
          <tbody>
            {f.evidence.map((x, i) => (
              <tr key={i}>
                <td>{x.source}</td>
                <td>{x.metric}</td>
                <td>{x.value}</td>
                <td>{x.period}</td>
                <td className="muted">{x.as_of ? formatDateTime(x.as_of) : "–"}</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
      {f.recommendation && <p className="card-note">Advies: {f.recommendation}</p>}
    </div>
  );
}

function PlanList({ items, onStatus }: { items: GrowthPlanItem[]; onStatus: (id: number, s: GrowthPlanItem["status"]) => void }) {
  return (
    <table className="log-table">
      <tbody>
        {items.map((i) => (
          <tr key={i.id}>
            <td className="nowrap">{i.day}</td>
            <td>
              <strong>{i.format}</strong> · {i.channel}
              <div>“{i.hook}”</div>
              <div className="muted">{i.cta}</div>
            </td>
            <td className="nowrap">
              {i.status === "concept" ? (
                <>
                  <button className="btn ghost small" aria-label={`${i.day} zelf geplaatst`} onClick={() => onStatus(i.id, "geplaatst")}>
                    Zelf geplaatst
                  </button>
                  <button className="btn ghost small" aria-label={`${i.day} overslaan`} onClick={() => onStatus(i.id, "overgeslagen")}>
                    Overslaan
                  </button>
                </>
              ) : (
                <span className={`badge ${i.status === "geplaatst" ? "ok" : "off"}`}>{i.status === "geplaatst" ? "Zelf geplaatst" : "Overgeslagen"}</span>
              )}
            </td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}

function ProductDetail({ id, onEdit, onDeleted }: { id: number; onEdit: (p: GrowthProduct) => void; onDeleted: () => void }) {
  const { backend, onChange } = useApp();
  const [o, setO] = useState<GrowthOverview | null>(null);
  const [busy, setBusy] = useState<string | null>(null);
  const [feedback, setFeedback] = useState<Feedback>(null);
  const [start, setStart] = useState(today());

  const load = useCallback(async () => {
    try {
      setO(await backend.growthOverview(id));
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    }
  }, [backend, id]);

  useEffect(() => {
    setO(null);
    setFeedback(null);
    void load();
  }, [load]);

  const act = async (name: string, f: () => Promise<string>) => {
    setBusy(name);
    setFeedback(null);
    try {
      setFeedback({ ok: true, text: await f() });
      await load();
      onChange();
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    } finally {
      setBusy(null);
    }
  };

  const analyze = () =>
    act("analyse", async () => {
      const r = await backend.growthAnalyze(id);
      if (r.status !== "klaar") throw r.error ?? "De analyse is mislukt";
      return `Analyse klaar: ${r.diagnosis_text}`;
    });
  const makePlan = () =>
    act("plan", async () => {
      const items = await backend.growthMakePlan(id, start);
      return `Plan gemaakt: ${items.filter((i) => i.status === "concept").length} ideeën. ARNET plaatst niets; jij plaatst zelf.`;
    });
  const setStatus = (itemId: number, status: GrowthPlanItem["status"]) => act("status", async () => (await backend.growthPlanStatus(itemId, status), "Plan bijgewerkt"));
  const remove = () => {
    if (!o || !window.confirm(`${o.product.name} en alle analyses ervan verwijderen?`)) return;
    backend.growthDeleteProduct(id).then(onDeleted, (e) => setFeedback({ ok: false, text: errorText(e) }));
  };

  if (!o) return <p className="muted">Laden…</p>;
  const order = { probleem: 0, let_op: 1, info: 2, goed: 3 };
  const findings = [...o.findings].sort((a, b) => order[a.severity] - order[b.severity]);

  return (
    <div className="stack">
      <div className="row between">
        <h2 className="section-title">{o.product.name}</h2>
        <span className="row">
          <button className="btn ghost" onClick={() => onEdit(o.product)}>
            Gegevens aanpassen
          </button>
          <button className="btn ghost" aria-label={`${o.product.name} verwijderen`} onClick={remove}>
            <Trash2 size={16} aria-hidden />
          </button>
        </span>
      </div>

      <div className="card">
        <div className="card-label">Vraag het de Growth Commander</div>
        <div className="row">
          <button className="btn primary" disabled={busy !== null} onClick={analyze}>
            <Search size={16} aria-hidden /> {busy === "analyse" ? "Bezig…" : "Waarom verkoopt dit (niet)?"}
          </button>
          <button className="btn ghost" disabled={busy !== null} onClick={analyze}>
            Is het klaar om te promoten?
          </button>
          <button className="btn ghost" disabled={busy !== null} onClick={makePlan}>
            <CalendarDays size={16} aria-hidden /> {busy === "plan" ? "Bezig…" : "Groeien zonder budget"}
          </button>
        </div>
        {feedback && (
          <p className={feedback.ok ? "ok-text" : "error-text"} role="status">
            {feedback.text}
          </p>
        )}
      </div>

      <div className="grid two">
        <EconomicsCard e={o.economics} />
        <div className="card">
          <div className="card-label">Diagnose</div>
          {o.latest ? (
            <>
              <div className="kpi small">{o.latest.diagnosis_text}</div>
              <div className="card-note">
                Analyse van {formatDateTime(o.latest.finished_at ?? o.latest.started_at)} · {o.latest.summary}
              </div>
            </>
          ) : (
            <p className="muted">Nog geen analyse. Klik op "Waarom verkoopt dit (niet)?".</p>
          )}
        </div>
      </div>

      {findings.length > 0 && (
        <section className="stack">
          <h3 className="section-title">Bevindingen met bewijs</h3>
          {findings.map((f) => (
            <FindingItem key={f.code} f={f} />
          ))}
        </section>
      )}

      <section className="stack">
        <h3 className="section-title">Plan zonder budget (€0)</h3>
        <div className="card">
          <div className="row">
            <label className="field">
              <span>Startdatum</span>
              <input type="date" value={start} onChange={(e) => setStart(e.target.value)} />
            </label>
          </div>
          {o.plan.length > 0 ? (
            <PlanList items={o.plan} onStatus={setStatus} />
          ) : (
            <p className="muted">Nog geen plan. Klik op "Groeien zonder budget".</p>
          )}
          <div className="card-note">
            Woorden tussen [haken] vul je zelf in: ARNET verzint geen eigenschappen of resultaten. Video maken kan bij Video. Plaatsen doe je zelf; automatisch plaatsen
            volgt later.
          </div>
        </div>
      </section>

      {o.runs.length > 0 && (
        <section className="stack">
          <h3 className="section-title">Geschiedenis</h3>
          <div className="card">
            <table className="log-table">
              <tbody>
                {o.runs.map((r) => (
                  <tr key={r.id}>
                    <td className="nowrap">{formatDateTime(r.started_at)}</td>
                    <td>{r.status === "klaar" ? r.diagnosis_text : (r.error ?? r.status)}</td>
                    <td className="nowrap">
                      <span className={`badge ${r.status === "klaar" ? "ok" : "danger"}`}>{r.status}</span>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </section>
      )}
    </div>
  );
}

export function Growth() {
  const { backend } = useApp();
  const products = usePolled(useCallback(() => backend.growthProducts(), [backend]), 30000);
  const [selected, setSelected] = useState<number | null>(null);
  const [editing, setEditing] = useState<GrowthProduct | null | "new">(null);
  const [feedback, setFeedback] = useState<Feedback>(null);
  const list = products.data ?? [];
  const current = selected !== null && list.some((p) => p.id === selected) ? selected : (list[0]?.id ?? null);

  const importShop = async () => {
    setFeedback(null);
    try {
      const n = await backend.growthImportShopify();
      setFeedback({ ok: true, text: n ? `${n} product(en) uit Shopify toegevoegd` : "Geen nieuwe producten gevonden (haal eerst de winkelgegevens op bij Webshop)" });
      await products.reload();
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    }
  };

  return (
    <div className="stack">
      <div className="card briefing">
        <div className="card-label">
          <ShieldCheck size={14} aria-hidden /> Growth Commander · stand: Adviseur
        </div>
        <p className="briefing-text">
          Ik onderzoek je product, reken uit wat een verkoop mag kosten, zoek waar het probleem zit en maak een plan. In deze stand plaats ik niets, wijzig ik
          niets in je winkel of advertenties en geef ik geen geld uit. Wat ik niet kan meten, zeg ik eerlijk.
        </p>
      </div>

      <section className="stack">
        <div className="row between">
          <h2 className="section-title">Producten</h2>
          <span className="row">
            <button className="btn ghost" onClick={importShop}>
              <RefreshCw size={16} aria-hidden /> Uit Shopify toevoegen
            </button>
            <button className="btn ghost" onClick={() => setEditing("new")}>
              <PlusCircle size={16} aria-hidden /> Product toevoegen
            </button>
          </span>
        </div>
        {feedback && (
          <p className={feedback.ok ? "ok-text" : "error-text"} role="status">
            {feedback.text}
          </p>
        )}
        {editing !== null && (
          <ProductForm
            initial={editing === "new" ? null : editing}
            onCancel={() => setEditing(null)}
            onSaved={(p) => {
              setEditing(null);
              setSelected(p.id);
              void products.reload();
            }}
          />
        )}
        {list.length === 0 && editing === null ? (
          <div className="card empty">Nog geen producten. Voeg ze toe uit Shopify of vul er zelf één in (ook een dienst of app kan).</div>
        ) : (
          <div className="row">
            {list.map((p) => (
              <button key={p.id} className={`btn ${p.id === current ? "primary" : "ghost"}`} aria-pressed={p.id === current} onClick={() => setSelected(p.id)}>
                {p.name}
              </button>
            ))}
          </div>
        )}
      </section>

      {current !== null && editing === null && (
        <ProductDetail
          key={current}
          id={current}
          onEdit={(p) => setEditing(p)}
          onDeleted={() => {
            setSelected(null);
            void products.reload();
          }}
        />
      )}

      <ChannelList />
    </div>
  );
}
