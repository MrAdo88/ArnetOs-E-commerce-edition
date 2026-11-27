import { useCallback, useEffect, useState, type ReactNode } from "react";
import { CalendarDays, Clapperboard, Compass, ExternalLink, FlaskConical, PlusCircle, Radar, RefreshCw, Search, ShieldCheck, Trash2, Upload } from "lucide-react";
import { useApp } from "../App";
import { Fold } from "../components/Fold";
import { EMPTY_GROWTH_INPUT, errorText } from "../lib/api";
import { centsToInput, formatDateTime, formatEuro, formatMoney, parseEuroInput } from "../lib/format";
import { usePolled } from "../lib/hooks";
import type {
  AdAction,
  Experiment,
  ExperimentVariant,
  GrowthAsset,
  GrowthChannel,
  GrowthEconomics,
  GrowthFinding,
  GrowthOverview,
  GrowthPlanItem,
  GrowthProduct,
  GrowthProductInput,
  GrowthMode,
  GrowthPlatform,
  GrowthPublication,
  Lesson,
  PinterestBoard,
  Playbook,
  SocialChannel,
  SocialStats,
  YoutubePrivacy,
} from "../lib/types";

type Feedback = { ok: boolean; text: string } | null;

const CHANNEL_STATUS: Record<GrowthChannel["status"], { label: string; tone: string }> = {
  verbonden_lezen: { label: "Gekoppeld (alleen lezen)", tone: "ok" },
  verbonden_plaatsen: { label: "Gekoppeld (plaatsen na goedkeuring)", tone: "ok" },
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

const PUB_STATUS: Record<GrowthPublication["status"], { label: string; tone: string }> = {
  wacht_op_goedkeuring: { label: "Wacht op jouw goedkeuring", tone: "demo" },
  afgewezen: { label: "Afgewezen", tone: "off" },
  bezig: { label: "Wordt geplaatst…", tone: "planned" },
  verwerken: { label: "Het platform verwerkt de video…", tone: "planned" },
  geplaatst: { label: "Geplaatst", tone: "ok" },
  mislukt: { label: "Mislukt", tone: "danger" },
  onzeker: { label: "Onzeker — controleer het platform", tone: "danger" },
};

const PLATFORM: Record<GrowthPlatform, string> = { youtube: "YouTube", tiktok: "TikTok", pinterest: "Pinterest" };

const PRIVACY: Record<YoutubePrivacy, string> = { private: "Privé", unlisted: "Verborgen (alleen met link)", public: "Openbaar" };

function ProposeForm({ asset, item, platform, onDone }: { asset: GrowthAsset; item: GrowthPlanItem; platform: GrowthPlatform; onDone: (text: string, ok: boolean) => void }) {
  const { backend, onChange } = useApp();
  const [title, setTitle] = useState(item.hook.slice(0, 100));
  const [description, setDescription] = useState(platform === "pinterest" ? item.caption.split("\n\n")[1] ?? "" : `${item.caption}\n\n${item.cta}`);
  const [privacy, setPrivacy] = useState<YoutubePrivacy>("private");
  const submit = async () => {
    try {
      if (platform === "youtube") await backend.growthProposeYoutube(asset.id, title, description, privacy);
      else if (platform === "tiktok") await backend.growthProposeTiktok(asset.id, description, privacy === "public" ? "public" : "private");
      else await backend.growthProposePinterest(asset.id, title, description);
      onChange();
      onDone(
        `Goedkeuring gevraagd. Keur het goed bij Goedkeuringen; daarna plaatst ARNET op ${PLATFORM[platform]} en controleert of het er echt staat.`,
        true,
      );
    } catch (e) {
      onDone(errorText(e), false);
    }
  };
  return (
    <div className="form-grid">
      {platform !== "tiktok" && (
        <label className="field wide">
          <span>{platform === "pinterest" ? "Titel van de pin" : "Titel op YouTube"}</span>
          <input value={title} maxLength={100} onChange={(e) => setTitle(e.target.value)} />
        </label>
      )}
      <label className="field wide">
        <span>{platform === "tiktok" ? "Tekst onder de video" : "Beschrijving"}</span>
        <textarea rows={3} value={description} maxLength={platform === "pinterest" ? 500 : undefined} onChange={(e) => setDescription(e.target.value)} />
      </label>
      {platform !== "pinterest" && (
        <label className="field">
          <span>Zichtbaarheid</span>
          <select value={privacy} onChange={(e) => setPrivacy(e.target.value as YoutubePrivacy)}>
            {Object.entries(PRIVACY)
              .filter(([k]) => platform === "youtube" || k !== "unlisted")
              .map(([k, v]) => (
                <option key={k} value={k}>
                  {v}
                </option>
              ))}
          </select>
        </label>
      )}
      <div className="field wide">
        <span className="muted">
          {platform === "youtube" && "Google zet video's van een nog niet gecontroleerd API-project altijd op privé; openbaar zetten doe je dan zelf in YouTube Studio."}
          {platform === "tiktok" && "Zolang je TikTok-app niet door TikTok is gecontroleerd (audit), wordt alles privé geplaatst en alleen op een privé-account."}
          {platform === "pinterest" && "De pin krijgt een link naar je product (met UTM-codes, zodat je in Analytics ziet wat Pinterest oplevert)."}
        </span>
        <button className="btn primary" onClick={submit}>
          Goedkeuring vragen
        </button>
      </div>
    </div>
  );
}

function PlanItemRow({ item, assets, canVideo, onStatus, onChanged }: { item: GrowthPlanItem; assets: GrowthAsset[]; canVideo: boolean; onStatus: (id: number, s: GrowthPlanItem["status"]) => void; onChanged: () => Promise<void> }) {
  const { backend } = useApp();
  const [editing, setEditing] = useState(false);
  const [draft, setDraft] = useState({ hook: item.hook, caption: item.caption, cta: item.cta });
  const [proposing, setProposing] = useState<{ asset: GrowthAsset; platform: GrowthPlatform } | null>(null);
  const [busy, setBusy] = useState(false);
  const [feedback, setFeedback] = useState<Feedback>(null);
  const video = assets.find((a) => a.kind === "video");
  const cover = assets.find((a) => a.kind === "omslag");
  const toggle = (asset: GrowthAsset, platform: GrowthPlatform) => setProposing(proposing?.platform === platform ? null : { asset, platform });

  const save = async () => {
    try {
      await backend.growthUpdatePlanItem(item.id, draft.hook, draft.caption, draft.cta);
      setEditing(false);
      setFeedback(null);
      await onChanged();
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    }
  };
  const makeVideo = async () => {
    setBusy(true);
    setFeedback(null);
    try {
      const made = await backend.growthMakeVideo(item.id);
      const v = made.find((a) => a.kind === "video");
      setFeedback({ ok: true, text: `Video gemaakt (${v?.seconds?.toFixed(0) ?? "?"} seconden) op je pc. Er is niets geplaatst.` });
      await onChanged();
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };

  return (
    <tr>
      <td className="nowrap">{item.day}</td>
      <td>
        <strong>{item.format}</strong> · {item.channel}
        {editing ? (
          <div className="form-grid">
            <label className="field wide">
              <span>Opening (eerste 2 seconden)</span>
              <input value={draft.hook} onChange={(e) => setDraft({ ...draft, hook: e.target.value })} />
            </label>
            <label className="field wide">
              <span>Tekst bij de post</span>
              <textarea rows={3} value={draft.caption} onChange={(e) => setDraft({ ...draft, caption: e.target.value })} />
            </label>
            <label className="field wide">
              <span>Oproep (waar kunnen mensen kopen?)</span>
              <input value={draft.cta} onChange={(e) => setDraft({ ...draft, cta: e.target.value })} />
            </label>
            <div className="row">
              <button className="btn primary small" onClick={save}>
                Opslaan
              </button>
              <button className="btn ghost small" onClick={() => setEditing(false)}>
                Annuleren
              </button>
            </div>
          </div>
        ) : (
          <>
            <div>“{item.hook}”</div>
            <div className="muted">{item.cta}</div>
          </>
        )}
        {assets.length > 0 && (
          <div className="row">
            {assets.map((a) => (
              <button key={a.id} className="btn ghost small" aria-label={`${a.kind === "video" ? "Video" : "Omslag"} van ${item.day} openen`} onClick={() => backend.growthOpenAsset(a.id).catch((e) => setFeedback({ ok: false, text: errorText(e) }))}>
                {a.kind === "video" ? <Clapperboard size={14} aria-hidden /> : null} {a.kind === "video" ? `Video (${a.seconds?.toFixed(0) ?? "?"} s)` : "Omslag"}
              </button>
            ))}
            {video && (
              <button className="btn ghost small" aria-label={`Video van ${item.day} op YouTube zetten`} onClick={() => toggle(video, "youtube")}>
                <Upload size={14} aria-hidden /> Op YouTube zetten…
              </button>
            )}
            {video && (
              <button className="btn ghost small" aria-label={`Video van ${item.day} op TikTok zetten`} onClick={() => toggle(video, "tiktok")}>
                <Upload size={14} aria-hidden /> Op TikTok zetten…
              </button>
            )}
            {cover && (
              <button className="btn ghost small" aria-label={`Pin van ${item.day} maken`} onClick={() => toggle(cover, "pinterest")}>
                <Upload size={14} aria-hidden /> Pin maken…
              </button>
            )}
          </div>
        )}
        {proposing && (
          <ProposeForm
            key={proposing.platform}
            asset={proposing.asset}
            platform={proposing.platform}
            item={item}
            onDone={(text, ok) => {
              setFeedback({ ok, text });
              if (ok) {
                setProposing(null);
                void onChanged();
              }
            }}
          />
        )}
        {feedback && (
          <p className={feedback.ok ? "ok-text" : "error-text"} role="status">
            {feedback.text}
          </p>
        )}
      </td>
      <td className="nowrap">
        {item.status === "concept" ? (
          <>
            <button className="btn ghost small" aria-label={`${item.day} aanpassen`} onClick={() => setEditing(true)}>
              Aanpassen
            </button>
            {canVideo && (
              <button className="btn ghost small" disabled={busy} aria-label={`${item.day} video maken`} onClick={makeVideo}>
                {busy ? "Bezig…" : "Video maken"}
              </button>
            )}
            <button className="btn ghost small" aria-label={`${item.day} zelf geplaatst`} onClick={() => onStatus(item.id, "geplaatst")}>
              Zelf geplaatst
            </button>
            <button className="btn ghost small" aria-label={`${item.day} overslaan`} onClick={() => onStatus(item.id, "overgeslagen")}>
              Overslaan
            </button>
          </>
        ) : (
          <span className={`badge ${item.status === "geplaatst" ? "ok" : "off"}`}>{item.status === "geplaatst" ? "Zelf geplaatst" : "Overgeslagen"}</span>
        )}
      </td>
    </tr>
  );
}

function PlanList({ o, onStatus, onChanged }: { o: GrowthOverview; onStatus: (id: number, s: GrowthPlanItem["status"]) => void; onChanged: () => Promise<void> }) {
  return (
    <table className="log-table">
      <tbody>
        {o.plan.map((i) => (
          <PlanItemRow key={i.id} item={i} assets={o.assets.filter((a) => a.plan_item_id === i.id)} canVideo={o.product.shopify_id !== null} onStatus={onStatus} onChanged={onChanged} />
        ))}
      </tbody>
    </table>
  );
}

function Publications({ list }: { list: GrowthPublication[] }) {
  return (
    <div className="card">
      <table className="log-table" aria-label="Publicaties">
        <tbody>
          {list.map((p) => (
            <tr key={p.id}>
              <td>
                <strong>{p.title}</strong> · {PLATFORM[p.platform]} · {p.platform === "pinterest" ? "pin" : PRIVACY[p.privacy]}
                {p.auto && (
                  <>
                    {" "}
                    <span className="badge planned">autopilot</span>
                  </>
                )}
                {p.url && (
                  <div>
                    <a href={p.url} target="_blank" rel="noreferrer">
                      <ExternalLink size={12} aria-hidden /> {p.url}
                    </a>
                  </div>
                )}
                {p.platform_status && (
                  <div className="muted">
                    {PLATFORM[p.platform]} meldt: {p.platform_status}
                  </div>
                )}
                {p.views !== null && (
                  <div className="muted">
                    {p.views} weergaven · {p.likes ?? 0} likes · {p.comments ?? 0} reacties{p.stats_at ? ` (${formatDateTime(p.stats_at)})` : ""}
                  </div>
                )}
                {p.error && <div className="error-text">{p.error}</div>}
              </td>
              <td className="nowrap">
                <span className={`badge ${PUB_STATUS[p.status].tone}`}>{PUB_STATUS[p.status].label}</span>
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

function ProductDetail({ id, onEdit, onDeleted }: { id: number; onEdit: (p: GrowthProduct) => void; onDeleted: () => void }) {
  const { backend, onChange } = useApp();
  const [o, setO] = useState<GrowthOverview | null>(null);
  const [busy, setBusy] = useState<string | null>(null);
  const [feedback, setFeedback] = useState<Feedback>(null);
  const [start, setStart] = useState(today());
  const [playbookId, setPlaybookId] = useState<string | null>(null);
  const playbooks = usePolled(useCallback(() => backend.growthPlaybooks(), [backend]), 600000);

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
      const items = await backend.growthMakePlan(id, start, playbookId);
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
            <PlaybookSelect list={playbooks.data ?? []} goal={o.product.goal} value={playbookId} onChange={setPlaybookId} />
          </div>
          {o.plan.length > 0 ? (
            <PlanList o={o} onStatus={setStatus} onChanged={load} />
          ) : (
            <p className="muted">Nog geen plan. Klik op "Groeien zonder budget".</p>
          )}
          <div className="card-note">
            Woorden tussen [haken] vul je zelf in (Aanpassen): ARNET verzint geen eigenschappen of resultaten. Video maken gebeurt op je eigen pc met de foto's uit
            Shopify. Op YouTube zetten gaat alleen na jouw goedkeuring; andere kanalen plaats je zelf.
          </div>
        </div>
      </section>

      <ExperimentsSection productId={o.product.id} hasUrl={o.product.url.trim() !== ""} />

      <MemorySection productId={o.product.id} />

      {o.publications.length > 0 && (
        <section className="stack">
          <h3 className="section-title">Publicaties</h3>
          <Publications list={o.publications} />
        </section>
      )}

      {o.runs.length > 0 && (
        <section className="stack">
          <h3 className="section-title">Geschiedenis</h3>
          <div className="card">
            <table className="log-table">
              <tbody>
                {o.runs.map((r) => (
                  <tr key={r.id}>
                    <td className="nowrap">{formatDateTime(r.started_at)}</td>
                    <td>
                      {r.status === "klaar" ? r.diagnosis_text : (r.error ?? r.status)}
                      {r.trigger === "gepland" && (
                        <>
                          {" "}
                          <span className="badge off">gepland</span>
                        </>
                      )}
                    </td>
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

function YoutubeCard() {
  const { backend, settings, reloadSettings } = useApp();
  const state = usePolled(useCallback(() => backend.growthYoutubeState(), [backend]), 30000);
  const [clientId, setClientId] = useState<string | null>(null);
  const [secret, setSecret] = useState("");
  const [busy, setBusy] = useState(false);
  const [feedback, setFeedback] = useState<Feedback>(null);
  const s = state.data;

  const run = async (f: () => Promise<string>) => {
    setBusy(true);
    setFeedback(null);
    try {
      setFeedback({ ok: true, text: await f() });
      await state.reload();
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };
  const saveCredentials = () =>
    run(async () => {
      if (!settings) throw "Instellingen nog niet geladen";
      await backend.patchSettings({ revision: settings.revision ?? "", youtube_client_id: (clientId ?? s?.client_id ?? "").trim() });
      await reloadSettings();
      if (secret.trim()) await backend.setSecret("youtube_client_secret", secret.trim());
      setSecret("");
      return "Opgeslagen (het client-secret staat in de keyring)";
    });

  return (
    <div className="card">
      <div className="card-label">
        <Upload size={14} aria-hidden /> YouTube koppelen
      </div>
      {s?.account ? (
        <>
          <p>
            Gekoppeld met kanaal <strong>{s.account.channel_title}</strong> sinds {formatDateTime(s.account.connected_at)}. ARNET mag video's plaatsen en cijfers lezen,
            maar plaatst alleen na jouw goedkeuring. Verwijderen of je kanaal wijzigen kan ARNET niet.
          </p>
          <div className="row">
            <button className="btn ghost" disabled={busy} onClick={() => run(async () => `${await backend.growthYoutubeStats()} video('s) bijgewerkt`)}>
              <RefreshCw size={16} aria-hidden /> Cijfers ophalen
            </button>
            <button className="btn ghost" disabled={busy} onClick={() => run(async () => (await backend.growthYoutubeDisconnect(), "YouTube ontkoppeld en toegang ingetrokken"))}>
              Ontkoppelen
            </button>
          </div>
        </>
      ) : (
        <>
          <ol className="muted">
            <li>Maak gratis een project op console.cloud.google.com en zet de "YouTube Data API v3" aan.</li>
            <li>Maak bij Inloggegevens een OAuth-client-ID van het type "Desktop-app" en zet jezelf bij Testgebruikers.</li>
            <li>Vul hieronder het client-ID en het client-secret in en klik op Koppelen. Je browser opent bij Google.</li>
          </ol>
          <div className="form-grid">
            <label className="field wide">
              <span>Client-ID</span>
              <input value={clientId ?? s?.client_id ?? ""} placeholder="…apps.googleusercontent.com" onChange={(e) => setClientId(e.target.value)} />
            </label>
            <label className="field wide">
              <span>Client-secret {s?.secret_saved ? "(opgeslagen in de keyring)" : ""}</span>
              <input type="password" value={secret} onChange={(e) => setSecret(e.target.value)} autoComplete="off" />
            </label>
          </div>
          <div className="row">
            <button className="btn ghost" disabled={busy} onClick={saveCredentials}>
              Gegevens opslaan
            </button>
            <button
              className="btn primary"
              disabled={busy || !s?.client_id || !s?.secret_saved}
              onClick={() => run(async () => `Gekoppeld met kanaal ${(await backend.growthYoutubeConnect()).channel_title}`)}
            >
              {busy ? "Wacht op Google…" : "YouTube koppelen"}
            </button>
          </div>
        </>
      )}
      {feedback && (
        <p className={feedback.ok ? "ok-text" : "error-text"} role="status">
          {feedback.text}
        </p>
      )}
    </div>
  );
}

function CalendarCard() {
  const { backend } = useApp();
  const from = new Date(Date.now() - 7 * 86_400_000).toISOString().slice(0, 10);
  const entries = usePolled(useCallback(() => backend.growthCalendar(from), [backend, from]), 30000);
  const list = entries.data ?? [];
  return (
    <div className="card">
      <div className="card-label">
        <CalendarDays size={14} aria-hidden /> Kalender (alle producten, vanaf vorige week)
      </div>
      {list.length === 0 ? (
        <p className="muted">Nog niets gepland.</p>
      ) : (
        <table className="log-table" aria-label="Kalender">
          <tbody>
            {list.map((e, i) => (
              <tr key={i}>
                <td className="nowrap">{e.day}</td>
                <td>
                  {e.title}
                  <div className="muted">
                    {e.product_name} · {e.channel}
                  </div>
                </td>
                <td className="nowrap">
                  <span className="badge off">{e.kind === "idee" ? (e.status === "concept" ? "Idee" : e.status === "geplaatst" ? "Zelf geplaatst" : "Overgeslagen") : (PUB_STATUS[e.status as GrowthPublication["status"]]?.label ?? e.status)}</span>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </div>
  );
}

function MeasureCard() {
  const { backend, settings, reloadSettings } = useApp();
  const data = usePolled(useCallback(() => backend.growthMeasureOverview(), [backend]), 30000);
  const [form, setForm] = useState<{ ga: string; site: string } | null>(null);
  const [busy, setBusy] = useState(false);
  const [feedback, setFeedback] = useState<Feedback>(null);
  const o = data.data;
  const ga = form?.ga ?? settings?.ga4_property_id ?? "";
  const site = form?.site ?? settings?.search_console_site ?? "";

  const run = async (f: () => Promise<string>) => {
    setBusy(true);
    setFeedback(null);
    try {
      setFeedback({ ok: true, text: await f() });
      await data.reload();
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };
  const save = () =>
    run(async () => {
      if (!settings) throw "Instellingen nog niet geladen";
      await backend.patchSettings({ revision: settings.revision ?? "", ga4_property_id: ga.trim(), search_console_site: site.trim() });
      await reloadSettings();
      setForm(null);
      return "Opgeslagen";
    });
  const n = (v: number | null) => (v === null ? "niet gemeten" : String(v));

  return (
    <div className="card">
      <div className="card-label">
        <Search size={14} aria-hidden /> Meten: Google Analytics en Search Console (alleen lezen)
      </div>
      <div className="form-grid">
        <label className="field">
          <span>GA4-property-ID</span>
          <input inputMode="numeric" value={ga} placeholder="123456789" onChange={(e) => setForm({ ga: e.target.value, site })} />
        </label>
        <label className="field wide">
          <span>Search Console-eigendom</span>
          <input value={site} placeholder="sc-domain:jouwwinkel.nl" onChange={(e) => setForm({ ga, site: e.target.value })} />
        </label>
      </div>
      <div className="row">
        <button className="btn ghost" disabled={busy} onClick={save}>
          Meetgegevens opslaan
        </button>
        {o?.connected ? (
          <>
            <button className="btn primary" disabled={busy} onClick={() => run(() => backend.growthMeasureSync())}>
              <RefreshCw size={16} aria-hidden /> Nu ophalen
            </button>
            <button className="btn ghost" disabled={busy} onClick={() => run(async () => (await backend.growthMeasureDisconnect(), "Ontkoppeld en toegang ingetrokken"))}>
              Ontkoppelen
            </button>
          </>
        ) : (
          <button className="btn primary" disabled={busy} onClick={() => run(async () => (await backend.growthMeasureConnect(), "Gekoppeld (alleen lezen). Klik op Nu ophalen."))}>
            {busy ? "Wacht op Google…" : "Koppelen (alleen lezen)"}
          </button>
        )}
      </div>
      <p className="muted">Gebruikt hetzelfde Google Cloud-project als YouTube; zet daarin ook de "Google Analytics Data API" en de "Search Console API" aan.</p>
      {feedback && (
        <p className={feedback.ok ? "ok-text" : "error-text"} role="status">
          {feedback.text}
        </p>
      )}
      {o?.last_error && <p className="error-text">Laatste poging mislukt: {o.last_error}</p>}
      {o?.comparison && (
        <>
          <div className="card-label spaced">
            Aankopen {o.comparison.from} t/m {o.comparison.to}, per bron — niet bij elkaar optellen
          </div>
          <table className="log-table" aria-label="Aankopen per bron">
            <tbody>
              <tr>
                <td>Winkel (de echte verkopen)</td>
                <td>{n(o.comparison.store_orders)}</td>
              </tr>
              <tr>
                <td>Meta Ads (eigen telling)</td>
                <td>{n(o.comparison.meta_purchases)}</td>
              </tr>
              <tr>
                <td>Google Analytics (eigen telling)</td>
                <td>{n(o.comparison.ga4_purchases)}</td>
              </tr>
            </tbody>
          </table>
          {o.comparison.warnings.map((w) => (
            <p key={w} className="error-text">
              {w}
            </p>
          ))}
        </>
      )}
      {o && o.traffic.length > 0 && (
        <>
          <div className="card-label spaced">
            Bezoek per bron, {o.period_from} t/m {o.period_to} (UTM-campagnes staan hier ook)
          </div>
          <table className="log-table" aria-label="Bezoek per bron">
            <tbody>
              {o.traffic.map((t, i) => (
                <tr key={i}>
                  <td>
                    {t.source} / {t.medium}
                    <div className="muted">{t.campaign}</div>
                  </td>
                  <td>{t.sessions} sessies</td>
                  <td>{t.purchases} aankopen</td>
                  <td>{formatEuro(t.revenue_cents / 100)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </>
      )}
      {o && o.queries.length > 0 && (
        <>
          <div className="card-label spaced">
            Zoekwoorden in Google, {o.gsc_from} t/m {o.gsc_to}
          </div>
          <table className="log-table" aria-label="Zoekwoorden">
            <tbody>
              {o.queries.map((q) => (
                <tr key={q.key}>
                  <td>{q.key}</td>
                  <td>{q.impressions} vertoningen</td>
                  <td>{q.clicks} klikken</td>
                  <td>positie {q.position.toFixed(1).replace(".", ",")}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </>
      )}
    </div>
  );
}

const ACTION_STATUS: Record<AdAction["status"], { label: string; tone: string }> = {
  wacht_op_goedkeuring: { label: "Wacht op jouw goedkeuring", tone: "demo" },
  afgewezen: { label: "Afgewezen", tone: "off" },
  bezig: { label: "Bezig…", tone: "planned" },
  uitgevoerd: { label: "Gepauzeerd", tone: "ok" },
  mislukt: { label: "Mislukt", tone: "danger" },
  onzeker: { label: "Onzeker — kijk in Meta", tone: "danger" },
};

function AdsCard() {
  const { backend, settings, reloadSettings, onChange } = useApp();
  const ads = usePolled(useCallback(() => backend.marketingOverview(), [backend]), 30000);
  const actions = usePolled(useCallback(() => backend.growthAdActions(), [backend]), 15000);
  const hits = usePolled(useCallback(() => backend.growthStopLossHits(), [backend]), 30000);
  const [reason, setReason] = useState<Record<string, string>>({});
  const [pausing, setPausing] = useState<string | null>(null);
  const [token, setToken] = useState("");
  const [sl, setSl] = useState<{ amount: string; roas: string; auto: boolean } | null>(null);
  const [feedback, setFeedback] = useState<Feedback>(null);
  const stopLoss = sl ?? {
    amount: centsToInput(settings?.stop_loss_cents || null),
    roas: ((settings?.stop_loss_min_roas_pct ?? 100) / 100).toFixed(1).replace(".", ","),
    auto: settings?.stop_loss_auto_pause ?? false,
  };

  const act = async (f: () => Promise<string>) => {
    setFeedback(null);
    try {
      setFeedback({ ok: true, text: await f() });
      await Promise.all([actions.reload(), hits.reload()]);
      onChange();
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    }
  };
  const saveStopLoss = () =>
    act(async () => {
      if (!settings) throw "Instellingen nog niet geladen";
      const amount = parseEuroInput(stopLoss.amount);
      const roas = Number(stopLoss.roas.replace(",", "."));
      if (amount === undefined || !Number.isFinite(roas) || roas < 0 || roas > 10) throw "Vul een bedrag in (bijv. 50) en een ROAS tussen 0 en 10 (bijv. 1,0)";
      await backend.patchSettings({ revision: settings.revision ?? "", stop_loss_cents: amount ?? 0, stop_loss_min_roas_pct: Math.round(roas * 100), stop_loss_auto_pause: stopLoss.auto });
      await reloadSettings();
      setSl(null);
      return amount ? "Stop-loss opgeslagen" : "Stop-loss staat uit";
    });

  const campaigns = (ads.data?.campaigns ?? []).filter((c) => c.status === "ACTIVE");
  return (
    <div className="card">
      <div className="card-label">
        <ShieldCheck size={14} aria-hidden /> Advertenties: pauzeren en stop-loss (Meta)
      </div>
      <p className="muted">
        ARNET kan alleen pauzeren — nooit een budget verhogen, een campagne maken of aanzetten. Elke pauze vraagt eerst jouw goedkeuring. Pauzeren is in Meta
        Advertentiebeheer met één klik terug te draaien.
      </p>
      {campaigns.length === 0 ? (
        <p className="muted">Geen actieve campagnes bekend. Koppel Meta (alleen lezen) en haal de cijfers op bij Marketing.</p>
      ) : (
        <table className="log-table" aria-label="Actieve campagnes">
          <tbody>
            {campaigns.map((c) => (
              <tr key={c.id}>
                <td>
                  {c.name}
                  <div className="muted">
                    7 dagen: {formatEuro(c.spend_cents / 100)} uitgegeven, {formatEuro(c.value_cents / 100)} opbrengst volgens Meta
                  </div>
                  {pausing === c.id && (
                    <div className="row">
                      <input aria-label={`Reden om ${c.name} te pauzeren`} placeholder="Reden (optioneel)" value={reason[c.id] ?? ""} onChange={(e) => setReason({ ...reason, [c.id]: e.target.value })} />
                      <button
                        className="btn primary small"
                        onClick={() =>
                          act(async () => {
                            await backend.growthProposePause(c.id, reason[c.id] ?? "");
                            setPausing(null);
                            return "Goedkeuring gevraagd. Keur het goed bij Goedkeuringen; daarna pauzeert ARNET en controleert het bij Meta.";
                          })
                        }
                      >
                        Goedkeuring vragen
                      </button>
                    </div>
                  )}
                </td>
                <td className="nowrap">
                  <button className="btn ghost small" aria-label={`${c.name} pauzeren`} onClick={() => setPausing(pausing === c.id ? null : c.id)}>
                    Pauzeren…
                  </button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
      <div className="form-grid">
        <label className="field wide">
          <span>Meta-sleutel om te pauzeren (recht ads_management)</span>
          <input type="password" autoComplete="off" value={token} onChange={(e) => setToken(e.target.value)} />
        </label>
      </div>
      <button className="btn ghost" disabled={!token.trim()} onClick={() => act(async () => (await backend.setSecret("meta_manage_token", token.trim()), setToken(""), "Sleutel opgeslagen in de keyring"))}>
        Sleutel opslaan
      </button>

      <div className="card-label spaced">Stop-loss per campagne</div>
      <div className="form-grid">
        <label className="field">
          <span>Uitgaven in 7 dagen vanaf (€, leeg = uit)</span>
          <input inputMode="decimal" value={stopLoss.amount} onChange={(e) => setSl({ ...stopLoss, amount: e.target.value })} />
        </label>
        <label className="field">
          <span>…met een opbrengst per € onder (ROAS)</span>
          <input inputMode="decimal" value={stopLoss.roas} onChange={(e) => setSl({ ...stopLoss, roas: e.target.value })} />
        </label>
        <label className="field wide">
          <span>
            <input type="checkbox" checked={stopLoss.auto} onChange={(e) => setSl({ ...stopLoss, auto: e.target.checked })} /> Bij stop-loss meteen pauzeren, zonder
            te wachten op mijn goedkeuring (je krijgt wel een melding)
          </span>
        </label>
      </div>
      <button className="btn ghost" onClick={saveStopLoss}>
        Stop-loss opslaan
      </button>
      {(hits.data ?? []).length > 0 && (
        <p className="error-text">Nu over de stop-loss: {(hits.data ?? []).map((h) => `${h.campaign_name} (ROAS ${(h.roas_pct / 100).toFixed(2).replace(".", ",")})`).join(", ")}</p>
      )}
      {feedback && (
        <p className={feedback.ok ? "ok-text" : "error-text"} role="status">
          {feedback.text}
        </p>
      )}
      {(actions.data ?? []).length > 0 && (
        <table className="log-table" aria-label="Advertentie-acties">
          <tbody>
            {(actions.data ?? []).map((a) => (
              <tr key={a.id}>
                <td>
                  {a.campaign_name} — {a.reason}
                  <div className="muted">
                    {formatDateTime(a.created_at)} · {a.trigger === "stop_loss" ? "stop-loss" : "door jou"}
                    {a.auto ? " · zonder goedkeuring (vooraf toegestaan)" : ""}
                  </div>
                  {a.error && <div className="error-text">{a.error}</div>}
                </td>
                <td className="nowrap">
                  <span className={`badge ${ACTION_STATUS[a.status].tone}`}>{ACTION_STATUS[a.status].label}</span>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </div>
  );
}

// --- 10.4: werkstand, experimenten en trendradar ---

const MODES: Record<GrowthMode, { label: string; text: string }> = {
  adviseur: {
    label: "Adviseur",
    text: "Ik doe alleen iets als jij op een knop drukt. Elke actie (zoals een video op YouTube zetten of een campagne pauzeren) vraagt eerst jouw goedkeuring.",
  },
  geassisteerd: {
    label: "Geassisteerd",
    text: "Ik analyseer elke dag zelf al je producten en beoordeel lopende experimenten. Acties vragen nog steeds jouw goedkeuring.",
  },
  autopilot: {
    label: "Autopilot",
    text: "Zoals Geassisteerd, en daarnaast zet ik geplande video's uit de kalender zelf op YouTube (privé), alleen ideeën die jij hebt ingevuld en waar een video bij is, tot de daglimiet hieronder. Nooit iets dat geld kost: budgetten en betalingen blijven altijd jouw beslissing.",
  },
};

function ModeCard() {
  const { backend, settings, reloadSettings, onChange } = useApp();
  const [draft, setDraft] = useState<{ mode: GrowthMode; max: string } | null>(null);
  const [feedback, setFeedback] = useState<Feedback>(null);
  const mode = settings?.growth_mode ?? "adviseur";
  const form = draft ?? { mode, max: String(settings?.growth_autopilot_max_per_day ?? 1) };

  const save = async () => {
    setFeedback(null);
    try {
      if (!settings) throw "Instellingen nog niet geladen";
      const max = Number(form.max);
      if (!Number.isInteger(max) || max < 0 || max > 5) throw "Autopilot: het aantal video's per dag ligt tussen 0 en 5";
      if (form.mode === "autopilot" && mode !== "autopilot" && !window.confirm(`Autopilot aanzetten? ARNET zet dan zelf tot ${max} geplande video('s) per dag privé op YouTube. Geen kosten; de noodstop pauzeert alles.`)) return;
      await backend.patchSettings({ revision: settings.revision ?? "", growth_mode: form.mode, growth_autopilot_max_per_day: max });
      await reloadSettings();
      setDraft(null);
      setFeedback({ ok: true, text: `Stand: ${MODES[form.mode].label}` });
      onChange();
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    }
  };

  return (
    <div className="card briefing">
      <div className="card-label">
        <ShieldCheck size={14} aria-hidden /> Growth Commander · stand: {MODES[mode].label}
      </div>
      <p className="briefing-text">
        Ik onderzoek je product, reken uit wat een verkoop mag kosten, zoek waar het probleem zit, maak een plan, video's en experimenten. Ik wijzig niets in je winkel,
        verhoog nooit een budget en geef geen geld uit. Wat ik niet kan meten, zeg ik eerlijk.
      </p>
      <fieldset className="stack plain-fieldset">
        <legend className="muted">Werkstand</legend>
        {(Object.keys(MODES) as GrowthMode[]).map((m) => (
          <label key={m} className="toggle">
            <input type="radio" name="growth-mode" checked={form.mode === m} onChange={() => setDraft({ ...form, mode: m })} />
            <span>
              <strong>{MODES[m].label}</strong> — {MODES[m].text}
            </span>
          </label>
        ))}
      </fieldset>
      <div className="row">
        <label className="field">
          <span>Autopilot: video's per dag (0–5)</span>
          <input inputMode="numeric" value={form.max} onChange={(e) => setDraft({ ...form, max: e.target.value })} />
        </label>
        <button className="btn primary" disabled={draft === null} onClick={save}>
          Stand opslaan
        </button>
      </div>
      {feedback && (
        <p className={feedback.ok ? "ok-text" : "error-text"} role="status">
          {feedback.text}
        </p>
      )}
    </div>
  );
}

const EXP_STATUS: Record<Experiment["status"], { label: string; tone: string }> = {
  loopt: { label: "Loopt", tone: "planned" },
  winnaar: { label: "Winnaar gevonden", tone: "ok" },
  geen_verschil: { label: "Geen verschil", tone: "off" },
  gestopt: { label: "Gestopt", tone: "off" },
};

const SOURCE: Record<ExperimentVariant["source"], string> = { ga4: "uit GA4", handmatig: "zelf ingevuld", geen: "nog geen cijfers" };

function VariantRow({ v, running, winner, onSave }: { v: ExperimentVariant; running: boolean; winner: boolean; onSave: (visitors: number | null, conversions: number | null) => Promise<boolean> }) {
  const [edit, setEdit] = useState<{ visitors: string; conversions: string } | null>(null);
  const [error, setError] = useState<string | null>(null);
  const save = async () => {
    if (!edit) return;
    setError(null);
    const whole = (t: string) => (/^\d+$/.test(t.trim()) ? Number(t.trim()) : null);
    // Leeg bezoekersveld = eigen cijfers wissen (weer GA4)
    if (edit.visitors.trim() === "") {
      if (await onSave(null, null)) setEdit(null);
      return;
    }
    const visitors = whole(edit.visitors);
    const conversions = edit.conversions.trim() === "" ? 0 : whole(edit.conversions);
    if (visitors === null || conversions === null) {
      setError("Vul hele getallen in (bijv. 250 bezoekers en 12 aankopen)");
      return;
    }
    if (await onSave(visitors, conversions)) setEdit(null);
  };
  return (
    <tr>
      <td>
        <strong>Variant {v.label}</strong>: {v.description} {winner && <span className="badge ok">winnaar</span>}
        {v.link ? (
          <div className="muted">
            Link: <code>{v.link}</code>
          </div>
        ) : (
          <div className="muted">Geen productlink ingevuld: vul de cijfers zelf in, of voeg de link toe bij "Gegevens aanpassen".</div>
        )}
        {edit && (
          <div className="row">
            <label className="field">
              <span>Bezoekers</span>
              <input inputMode="numeric" value={edit.visitors} onChange={(e) => setEdit({ ...edit, visitors: e.target.value })} />
            </label>
            <label className="field">
              <span>Aankopen</span>
              <input inputMode="numeric" value={edit.conversions} onChange={(e) => setEdit({ ...edit, conversions: e.target.value })} />
            </label>
            <button className="btn primary" onClick={() => void save()}>
              Cijfers opslaan
            </button>
            <button className="btn ghost" onClick={() => setEdit(null)}>
              Annuleren
            </button>
          </div>
        )}
        {error && (
          <p className="error-text" role="alert">
            {error}
          </p>
        )}
      </td>
      <td className="nowrap">
        {v.visitors === null ? "—" : `${v.conversions ?? 0} van ${v.visitors}`}
        {v.rate_pct !== null && <div>{v.rate_pct.toFixed(2).replace(".", ",")}%</div>}
        <div className="muted">{SOURCE[v.source]}</div>
      </td>
      <td className="nowrap">
        {running && !edit && (
          <button className="btn ghost" onClick={() => setEdit({ visitors: v.visitors === null ? "" : String(v.visitors), conversions: v.conversions === null ? "" : String(v.conversions) })}>
            Cijfers invullen
          </button>
        )}
      </td>
    </tr>
  );
}

function ExperimentsSection({ productId, hasUrl }: { productId: number; hasUrl: boolean }) {
  const { backend, onChange } = useApp();
  const list = usePolled(useCallback(() => backend.growthExperiments(productId), [backend, productId]), 30000);
  const [form, setForm] = useState<{ name: string; hypothesis: string; variants: string[]; min: string } | null>(null);
  const [feedback, setFeedback] = useState<Feedback>(null);

  const act = async (f: () => Promise<string>) => {
    setFeedback(null);
    try {
      setFeedback({ ok: true, text: await f() });
      await list.reload();
      onChange();
      return true;
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
      return false;
    }
  };
  const create = () =>
    act(async () => {
      if (!form) return "";
      const min = Number(form.min);
      await backend.growthExperimentCreate({
        product_id: productId,
        name: form.name,
        hypothesis: form.hypothesis,
        variants: form.variants.filter((v, i) => i < 2 || v.trim() !== ""),
        min_per_variant: Number.isFinite(min) ? Math.round(min) : 0,
      });
      setForm(null);
      return "Experiment gestart. Gebruik per variant de eigen link, dan meet GA4 elke variant apart.";
    });

  return (
    <section className="stack">
      <div className="row between">
        <h3 className="section-title">
          <FlaskConical size={16} aria-hidden /> Experimenten (A/B-test)
        </h3>
        {form === null && (
          <button className="btn ghost" onClick={() => setForm({ name: "", hypothesis: "", variants: ["", "", ""], min: "200" })}>
            <PlusCircle size={16} aria-hidden /> Experiment starten
          </button>
        )}
      </div>
      <p className="muted">
        Vergelijk twee of drie versies (bijv. twee openingen van een video) op aankopen per bezoeker. Een winnaar komt er pas als elke variant genoeg bezoekers
        heeft én het verschil echt groot genoeg is (statistische toets, 95% zekerheid). Daarvoor zegt ARNET eerlijk: nog geen winnaar.
      </p>
      {form && (
        <div className="card stack">
          <label className="field">
            <span>Naam</span>
            <input value={form.name} onChange={(e) => setForm({ ...form, name: e.target.value })} placeholder="Bijv. Opening van de video" />
          </label>
          <label className="field">
            <span>Hypothese: wat verwacht je en waarom?</span>
            <textarea value={form.hypothesis} onChange={(e) => setForm({ ...form, hypothesis: e.target.value })} placeholder="Bijv. Een vraag als opening levert meer aankopen op, omdat kijkers zich herkennen." />
          </label>
          {form.variants.map((v, i) => (
            <label key={i} className="field">
              <span>
                Variant {"ABC"[i]}
                {i === 2 ? " (optioneel)" : ""}
              </span>
              <input value={v} onChange={(e) => setForm({ ...form, variants: form.variants.map((x, j) => (j === i ? e.target.value : x)) })} />
            </label>
          ))}
          <label className="field">
            <span>Minimaal aantal bezoekers per variant</span>
            <input inputMode="numeric" value={form.min} onChange={(e) => setForm({ ...form, min: e.target.value })} />
          </label>
          {!hasUrl && <p className="muted">Dit product heeft geen link; je vult de cijfers dan zelf in.</p>}
          <div className="row">
            <button className="btn primary" onClick={create}>
              Experiment opslaan
            </button>
            <button className="btn ghost" onClick={() => setForm(null)}>
              Annuleren
            </button>
          </div>
        </div>
      )}
      {feedback && (
        <p className={feedback.ok ? "ok-text" : "error-text"} role="status">
          {feedback.text}
        </p>
      )}
      {(list.data ?? []).map((e) => (
        <div key={e.id} className="card">
          <div className="row between">
            <strong>{e.name}</strong>
            <span className={`badge ${EXP_STATUS[e.status].tone}`}>{EXP_STATUS[e.status].label}</span>
          </div>
          <div className="muted">
            Hypothese: {e.hypothesis} · gestart {e.start_day} · minimaal {e.min_per_variant} bezoekers per variant
          </div>
          <table className="log-table" aria-label={`Varianten van ${e.name}`}>
            <tbody>
              {e.variants.map((v) => (
                <VariantRow
                  key={v.id}
                  v={v}
                  running={e.status === "loopt"}
                  winner={e.winner_id === v.id}
                  onSave={(visitors, conversions) => act(async () => (await backend.growthExperimentManual(v.id, visitors, conversions), `Cijfers van variant ${v.label} opgeslagen`))}
                />
              ))}
            </tbody>
          </table>
          <p className={e.status === "winnaar" ? "ok-text" : "muted"}>{e.status === "loopt" ? e.verdict.text : e.conclusion}</p>
          {e.status === "loopt" && (
            <div className="row">
              <button
                className="btn primary"
                onClick={() =>
                  act(async () => {
                    const r = await backend.growthExperimentEvaluate(e.id);
                    return r.status === "loopt" ? "Beoordeeld: het experiment loopt door" : `Afgerond: ${EXP_STATUS[r.status].label}`;
                  })
                }
              >
                Nu beoordelen
              </button>
              <button
                className="btn ghost"
                onClick={() => {
                  if (window.confirm(`Experiment "${e.name}" stoppen zonder conclusie?`)) void act(async () => (await backend.growthExperimentStop(e.id), "Experiment gestopt"));
                }}
              >
                Stoppen
              </button>
            </div>
          )}
        </div>
      ))}
    </section>
  );
}

const DIRECTION: Record<"stijgt" | "daalt" | "nieuw", { label: string; tone: string }> = {
  nieuw: { label: "Nieuw", tone: "planned" },
  stijgt: { label: "Stijgt", tone: "ok" },
  daalt: { label: "Daalt", tone: "danger" },
};

function TrendCard() {
  const { backend } = useApp();
  const radar = usePolled(useCallback(() => backend.growthTrends(), [backend]), 60000);
  const signals = radar.data?.signals ?? [];
  return (
    <div className="card">
      <div className="card-label">
        <Radar size={14} aria-hidden /> Trendradar (je eigen gegevens)
      </div>
      {signals.length === 0 ? (
        <p className="muted">Nog geen stijgers of dalers gevonden.</p>
      ) : (
        <table className="log-table" aria-label="Trends">
          <tbody>
            {signals.map((t) => (
              <tr key={`${t.source}-${t.key}`}>
                <td>
                  {t.text}
                  <div className="muted">
                    {t.source === "zoekwoorden" ? "Google zoekwoorden (Search Console)" : "Verkopen (Shopify)"} · {t.period_before} → {t.period_now}
                  </div>
                </td>
                <td className="nowrap">
                  <span className={`badge ${DIRECTION[t.direction].tone}`}>{DIRECTION[t.direction].label}</span>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
      {(radar.data?.notes ?? []).map((n) => (
        <div key={n} className="card-note">
          {n}
        </div>
      ))}
    </div>
  );
}

// --- 10.5: playbooks, groeigeheugen, TikTok en Pinterest ---

function PlaybookSelect({ list, goal, value, onChange }: { list: Playbook[]; goal: string; value: string | null; onChange: (id: string | null) => void }) {
  const standard = list.find((p) => p.goal === goal) ?? list[0];
  const chosen = list.find((p) => p.id === value) ?? standard;
  return (
    <label className="field wide">
      <span>Playbook (plan voor je doel)</span>
      <select value={value ?? ""} onChange={(e) => onChange(e.target.value || null)}>
        <option value="">Standaard bij het doel{standard ? ` (${standard.name})` : ""}</option>
        {list.map((p) => (
          <option key={p.id} value={p.id}>
            {p.name}
          </option>
        ))}
      </select>
      {chosen && <span className="muted">{chosen.description}</span>}
    </label>
  );
}

const LESSON_SOURCE: Record<Lesson["source"], string> = { experiment: "uit een experiment", publicaties: "uit publicaties", gebruiker: "door jou" };

function MemorySection({ productId }: { productId: number }) {
  const { backend, onChange } = useApp();
  const memory = usePolled(useCallback(() => backend.growthMemory(productId), [backend, productId]), 30000);
  const [note, setNote] = useState<{ title: string; detail: string; all: boolean } | null>(null);
  const [feedback, setFeedback] = useState<Feedback>(null);
  const act = async (f: () => Promise<string>) => {
    setFeedback(null);
    try {
      setFeedback({ ok: true, text: await f() });
      await memory.reload();
      onChange();
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    }
  };
  const m = memory.data;
  return (
    <section className="stack">
      <div className="row between">
        <h3 className="section-title">Groeigeheugen (wat werkte)</h3>
        {note === null && (
          <button className="btn ghost" onClick={() => setNote({ title: "", detail: "", all: false })}>
            <PlusCircle size={16} aria-hidden /> Les noteren
          </button>
        )}
      </div>
      <p className="muted">Conclusies van experimenten worden hier vanzelf bewaard. Een AI-plan gebruikt ze als richting; ARNET leidt er geen feiten over je product uit af.</p>
      {note && (
        <div className="card stack">
          <label className="field">
            <span>Les (één korte zin)</span>
            <input value={note.title} maxLength={120} onChange={(e) => setNote({ ...note, title: e.target.value })} placeholder="Bijv. Onze klanten reageren op eerlijke prijzen" />
          </label>
          <label className="field">
            <span>Toelichting (optioneel)</span>
            <textarea value={note.detail} onChange={(e) => setNote({ ...note, detail: e.target.value })} />
          </label>
          <label className="toggle">
            <input type="checkbox" checked={note.all} onChange={(e) => setNote({ ...note, all: e.target.checked })} />
            <span>Geldt voor al mijn producten</span>
          </label>
          <div className="row">
            <button
              className="btn primary"
              onClick={() =>
                act(async () => {
                  await backend.growthLessonAdd(note.all ? null : productId, note.title, note.detail);
                  setNote(null);
                  return "Les bewaard";
                })
              }
            >
              Les opslaan
            </button>
            <button className="btn ghost" onClick={() => setNote(null)}>
              Annuleren
            </button>
          </div>
        </div>
      )}
      {feedback && (
        <p className={feedback.ok ? "ok-text" : "error-text"} role="status">
          {feedback.text}
        </p>
      )}
      <div className="card">
        {m && m.lessons.length > 0 ? (
          <table className="log-table" aria-label="Lessen">
            <tbody>
              {m.lessons.map((l) => (
                <tr key={l.id}>
                  <td>
                    <strong>{l.title}</strong>
                    {l.detail && <div className="muted">{l.detail}</div>}
                    <div className="muted">
                      {LESSON_SOURCE[l.source]} · {l.product_id === null ? "alle producten" : l.product_name} · {formatDateTime(l.created_at)}
                    </div>
                  </td>
                  <td className="nowrap">
                    <button className="btn ghost small" aria-label={`Les "${l.title}" verwijderen`} onClick={() => act(async () => (await backend.growthLessonDelete(l.id), "Les verwijderd"))}>
                      <Trash2 size={14} aria-hidden />
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        ) : (
          <p className="muted">Nog geen lessen. Rond een experiment af of noteer zelf wat je geleerd hebt.</p>
        )}
        {(m?.insights ?? []).map((i) => (
          <div key={i.text} className="card-note">
            {i.text} ({i.basis})
          </div>
        ))}
        {m?.note && <div className="card-note">{m.note}</div>}
      </div>
    </section>
  );
}

function useCredentialRunner<T>(reload: () => Promise<T | void>) {
  const [busy, setBusy] = useState(false);
  const [feedback, setFeedback] = useState<Feedback>(null);
  const run = async (f: () => Promise<string>) => {
    setBusy(true);
    setFeedback(null);
    try {
      setFeedback({ ok: true, text: await f() });
      await reload();
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };
  return { busy, feedback, run };
}

// B350: cijfers van TikTok en Instagram lezen (alleen lezen). Onbekend is "onbekend", nooit 0.
const num = (n: number | null) => (n === null ? "onbekend" : n.toLocaleString("nl-NL"));

function ChannelStats<T>({ name, connected, channel, children }: { name: string; connected: boolean; channel: SocialChannel<T> | null; children: (c: T) => ReactNode }) {
  if (!connected || !channel)
    return (
      <p className="muted">
        <strong>{name}:</strong> {connected ? "gekoppeld, nog niet opgehaald (dus nog geen cijfers)" : channel ? "niet meer gekoppeld (oude cijfers worden niet getoond)" : "niet gekoppeld"}
      </p>
    );
  return (
    <div>
      <p>
        <strong>{name}</strong>
        {channel.opgehaald_op ? ` · opgehaald op ${formatDateTime(channel.opgehaald_op)}` : " · nog nooit gelukt"}
      </p>
      {channel.fout && (
        <p className="error-text">
          Laatste poging ({formatDateTime(channel.poging_op)}) mislukt: {channel.fout}
        </p>
      )}
      {channel.cijfers && children(channel.cijfers)}
    </div>
  );
}

/** Eerlijke melding na "Cijfers ophalen": mislukt, deels (profiel of video's/posts niet) of gelukt. */
function socialFetchText(r: SocialStats): string {
  const failed: string[] = [];
  const partly: string[] = [];
  const tt = r.tiktok_gekoppeld ? r.stand.tiktok : null;
  const ig = r.instagram_gekoppeld ? r.stand.instagram : null;
  if (tt?.fout) failed.push("TikTok");
  else if (tt?.cijfers?.profiel_fout) partly.push("TikTok: volgers en likes niet");
  else if (tt?.cijfers?.videos_fout) partly.push("TikTok: video's niet");
  if (ig?.fout) failed.push("Instagram");
  else if (ig?.cijfers?.profiel_fout) partly.push("Instagram: volgers niet");
  else if (ig?.cijfers?.posts_fout) partly.push("Instagram: posts niet");
  const parts = [failed.length ? `${failed.join(" en ")} mislukt` : "", partly.join("; ")].filter(Boolean);
  if (failed.length && failed.length === [tt, ig].filter(Boolean).length) return `Niet opgehaald: ${failed.join(" en ")} mislukte (zie hieronder). Er is niets veranderd.`;
  return parts.length ? `Deels opgehaald: ${parts.join("; ")} (zie hieronder). Er is niets geplaatst of gewijzigd.` : "Cijfers opgehaald (alleen gelezen, er is niets geplaatst of gewijzigd)";
}

function SocialStatsCard() {
  const { backend } = useApp();
  const state = usePolled(useCallback(() => backend.growthSocialStats(), [backend]), 60000);
  // Na de knop ververst `run` de gepeilde stand; zo telt altijd de nieuwste.
  const { busy, feedback, run } = useCredentialRunner(state.reload);
  const s = state.data;
  const fetchNow = () =>
    run(async () => {
      const r = await backend.growthSocialStatsFetch();
      return socialFetchText(r);
    });
  return (
    <section className="card" aria-label="Cijfers van TikTok en Instagram">
      <div className="card-label">
        <Radar size={14} aria-hidden /> Cijfers van TikTok en Instagram
      </div>
      <p className="muted">
        ARNET leest alleen: volgers, likes en per video of post de weergaven, likes en reacties. Op verzoek met de knop, en één keer per dag als een kanaal gekoppeld is. Bereik en
        vertoningen van Instagram leest ARNET niet.
      </p>
      {s?.demo && <p className="muted">Demo: dit zijn voorbeeldcijfers, niet je echte cijfers.</p>}
      {s && (
        <>
          <ChannelStats name="TikTok" connected={s.tiktok_gekoppeld} channel={s.stand.tiktok}>
            {(c) => (
              <>
                {c.profiel_fout ? (
                  <p className="error-text">Volgers en likes niet gelezen: {c.profiel_fout}</p>
                ) : (
                  <p>
                    @{c.account}: {num(c.volgers)} volgers · {num(c.likes)} likes · {num(c.aantal_videos)} video's
                  </p>
                )}
                {c.videos_fout ? (
                  <p className="error-text">Video's niet gelezen: {c.videos_fout}</p>
                ) : (
                  <ul aria-label="Laatste TikTok-video's">
                    {c.videos.map((v) => (
                      <li key={v.id}>
                        {v.titel || "(zonder titel)"}: {num(v.weergaven)} weergaven, {num(v.likes)} likes, {num(v.reacties)} reacties, {num(v.gedeeld)} keer gedeeld
                      </li>
                    ))}
                  </ul>
                )}
              </>
            )}
          </ChannelStats>
          <ChannelStats name="Instagram" connected={s.instagram_gekoppeld} channel={s.stand.instagram}>
            {(c) => (
              <>
                {c.profiel_fout ? (
                  <p className="error-text">Volgers niet gelezen: {c.profiel_fout}</p>
                ) : (
                  <p>
                    @{c.account}: {num(c.volgers)} volgers · {num(c.aantal_posts)} posts
                  </p>
                )}
                {c.posts_fout ? (
                  <p className="error-text">Posts niet gelezen: {c.posts_fout}</p>
                ) : (
                  <ul aria-label="Laatste Instagram-posts">
                    {c.posts.map((p) => (
                      <li key={p.id}>
                        {p.tekst || "(zonder tekst)"}: {num(p.likes)} likes, {num(p.reacties)} reacties
                      </li>
                    ))}
                  </ul>
                )}
              </>
            )}
          </ChannelStats>
        </>
      )}
      <button className="btn ghost" disabled={busy} onClick={fetchNow}>
        <RefreshCw size={14} aria-hidden /> {busy ? "Bezig met ophalen…" : "Cijfers ophalen"}
      </button>
      {feedback && (
        <p className={feedback.ok ? "ok-text" : "error-text"} role="status">
          {feedback.text}
        </p>
      )}
    </section>
  );
}

function TiktokCard() {
  const { backend, settings, reloadSettings } = useApp();
  const state = usePolled(useCallback(() => backend.growthTiktokState(), [backend]), 30000);
  const [key, setKey] = useState<string | null>(null);
  const [secret, setSecret] = useState("");
  const { busy, feedback, run } = useCredentialRunner(state.reload);
  const s = state.data;
  const save = () =>
    run(async () => {
      if (!settings) throw "Instellingen nog niet geladen";
      await backend.patchSettings({ revision: settings.revision ?? "", tiktok_client_key: (key ?? s?.client_key ?? "").trim() });
      await reloadSettings();
      if (secret.trim()) await backend.setSecret("tiktok_client_secret", secret.trim());
      setSecret("");
      return "Opgeslagen (het client secret staat in de keyring)";
    });
  return (
    <div className="card">
      <div className="card-label">
        <Upload size={14} aria-hidden /> TikTok koppelen
      </div>
      {s?.account ? (
        <>
          <p>
            Gekoppeld met <strong>{s.account.display_name}</strong> sinds {formatDateTime(s.account.connected_at)}. ARNET plaatst alleen na jouw goedkeuring. Zolang je
            TikTok-app niet door TikTok is gecontroleerd (audit), wordt alles privé geplaatst en alleen op een privé-account. Cijfers lezen (volgers, weergaven) vraagt twee
            extra rechten: zet in je TikTok-app de Display API aan met user.info.stats en video.list, en klik dan op "Koppel opnieuw met cijfers". Zonder die rechten blijven
            koppelen en plaatsen gewoon werken.
          </p>
          <div className="row">
            <button className="btn ghost" disabled={busy} onClick={() => run(async () => `Opnieuw gekoppeld met ${(await backend.growthTiktokConnect(true)).display_name}, nu ook met de rechten voor cijfers`)}>
              {busy ? "Wacht op TikTok…" : "Koppel opnieuw met cijfers"}
            </button>
            <button className="btn ghost" disabled={busy} onClick={() => run(async () => (await backend.growthTiktokDisconnect(), "TikTok ontkoppeld en toegang ingetrokken"))}>
              Ontkoppelen
            </button>
          </div>
        </>
      ) : (
        <>
          <ol className="muted">
            <li>
              Maak gratis een app op developers.tiktok.com met de producten "Login Kit" (Desktop) en "Content Posting API" (Direct Post aan). Wil je later ook cijfers lezen? Zet dan
              ook "Display API" aan met de rechten user.info.stats en video.list (niet nodig om te plaatsen).
            </li>
            <li>
              Zet bij Login Kit als terugkeeradres: <code>http://127.0.0.1:*/callback/</code>
            </li>
            <li>Vul hieronder de client key en het client secret in en klik op Koppelen. Je browser opent bij TikTok.</li>
          </ol>
          <div className="form-grid">
            <label className="field wide">
              <span>Client key</span>
              <input value={key ?? s?.client_key ?? ""} onChange={(e) => setKey(e.target.value)} />
            </label>
            <label className="field wide">
              <span>Client secret {s?.secret_saved ? "(opgeslagen in de keyring)" : ""}</span>
              <input type="password" value={secret} onChange={(e) => setSecret(e.target.value)} autoComplete="off" />
            </label>
          </div>
          <div className="row">
            <button className="btn ghost" disabled={busy} onClick={save}>
              TikTok-gegevens opslaan
            </button>
            <button className="btn primary" disabled={busy || !s?.client_key || !s?.secret_saved} onClick={() => run(async () => `Gekoppeld met ${(await backend.growthTiktokConnect()).display_name}`)}>
              {busy ? "Wacht op TikTok…" : "TikTok koppelen"}
            </button>
          </div>
        </>
      )}
      {feedback && (
        <p className={feedback.ok ? "ok-text" : "error-text"} role="status">
          {feedback.text}
        </p>
      )}
    </div>
  );
}

function PinterestCard() {
  const { backend, settings, reloadSettings } = useApp();
  const state = usePolled(useCallback(() => backend.growthPinterestState(), [backend]), 30000);
  const [appId, setAppId] = useState<string | null>(null);
  const [secret, setSecret] = useState("");
  const [sandbox, setSandbox] = useState<boolean | null>(null);
  const [boards, setBoards] = useState<PinterestBoard[] | null>(null);
  const { busy, feedback, run } = useCredentialRunner(state.reload);
  const s = state.data;
  const save = () =>
    run(async () => {
      if (!settings) throw "Instellingen nog niet geladen";
      await backend.patchSettings({ revision: settings.revision ?? "", pinterest_app_id: (appId ?? s?.app_id ?? "").trim(), pinterest_sandbox: sandbox ?? s?.sandbox ?? true });
      await reloadSettings();
      if (secret.trim()) await backend.setSecret("pinterest_app_secret", secret.trim());
      setSecret("");
      return "Opgeslagen (het app secret staat in de keyring)";
    });
  return (
    <div className="card">
      <div className="card-label">
        <Upload size={14} aria-hidden /> Pinterest koppelen
      </div>
      {s?.account ? (
        <>
          <p>
            Gekoppeld met <strong>{s.account.username}</strong>
            {s.account.sandbox ? " in de testomgeving (sandbox): niemand ziet de pins" : ""}. Bord: <strong>{s.account.board_name ?? "nog niet gekozen"}</strong>. Pins
            alleen na jouw goedkeuring.
          </p>
          <div className="row">
            <button className="btn ghost" disabled={busy} onClick={() => run(async () => (setBoards(await backend.growthPinterestBoards()), "Borden opgehaald"))}>
              Ander bord kiezen
            </button>
            <button className="btn ghost" disabled={busy} onClick={() => run(async () => (await backend.growthPinterestDisconnect(), "Pinterest ontkoppeld"))}>
              Ontkoppelen
            </button>
          </div>
          {boards && (
            <div className="row">
              {boards.map((b) => (
                <button
                  key={b.id}
                  className={`btn ${b.id === s.account?.board_id ? "primary" : "ghost"} small`}
                  onClick={() =>
                    run(async () => {
                      await backend.growthPinterestSetBoard(b);
                      setBoards(null);
                      return `Bord gekozen: ${b.name}`;
                    })
                  }
                >
                  {b.name}
                </button>
              ))}
            </div>
          )}
        </>
      ) : (
        <>
          <ol className="muted">
            <li>Maak gratis een app op developers.pinterest.com (een zakelijk Pinterest-account is nodig).</li>
            <li>
              Zet als terugkeeradres (redirect URI): <code>http://localhost:8085/</code>
            </li>
            <li>Een nieuwe app heeft Trial-toegang: echte pins maken kan pas met Standard-toegang. Laat daarom eerst de testomgeving aan.</li>
          </ol>
          <div className="form-grid">
            <label className="field wide">
              <span>App-ID</span>
              <input value={appId ?? s?.app_id ?? ""} inputMode="numeric" onChange={(e) => setAppId(e.target.value)} />
            </label>
            <label className="field wide">
              <span>App secret {s?.secret_saved ? "(opgeslagen in de keyring)" : ""}</span>
              <input type="password" value={secret} onChange={(e) => setSecret(e.target.value)} autoComplete="off" />
            </label>
            <label className="toggle">
              <input type="checkbox" checked={sandbox ?? s?.sandbox ?? true} onChange={(e) => setSandbox(e.target.checked)} />
              <span>Testomgeving (sandbox): pins zijn voor niemand zichtbaar</span>
            </label>
          </div>
          <div className="row">
            <button className="btn ghost" disabled={busy} onClick={save}>
              Pinterest-gegevens opslaan
            </button>
            <button className="btn primary" disabled={busy || !s?.app_id || !s?.secret_saved} onClick={() => run(async () => `Gekoppeld met ${(await backend.growthPinterestConnect()).username}`)}>
              {busy ? "Wacht op Pinterest…" : "Pinterest koppelen"}
            </button>
          </div>
        </>
      )}
      {feedback && (
        <p className={feedback.ok ? "ok-text" : "error-text"} role="status">
          {feedback.text}
        </p>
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
      <ModeCard />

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

      <TrendCard />
      <CalendarCard />
      <SocialStatsCard />
      <Fold title="Advertenties: pauzeren en stop-loss (Meta)" hint="ARNET kan alleen pauzeren, nooit een budget verhogen">
        <AdsCard />
      </Fold>
      <Fold title="Koppelingen voor Groei" hint="Google Analytics, YouTube, TikTok, Pinterest en het overzicht van kanalen (eenmalig instellen)">
        <ChannelList />
        <MeasureCard />
        <YoutubeCard />
        <TiktokCard />
        <PinterestCard />
      </Fold>
    </div>
  );
}

