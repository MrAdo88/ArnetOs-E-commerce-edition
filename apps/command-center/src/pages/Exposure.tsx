import { useCallback, useEffect, useState } from "react";
import {
  ArrowRight,
  BookOpen,
  CheckCircle2,
  ClipboardCopy,
  Download,
  Film,
  Image as ImageIcon,
  Link2,
  Megaphone,
  Play,
  Plus,
  RefreshCw,
  Rocket,
  Search,
  Send,
  ShoppingBag,
  Sparkles,
  Trash2,
  Wrench,
  Zap,
} from "lucide-react";
import { useApp } from "../App";
import { ExposureDiscoveryTab } from "../components/ExposureDiscoveryTab";
import { ExposureOutreachTab } from "../components/ExposureOutreachTab";
import { ExposurePublishTab } from "../components/ExposurePublishTab";
import { ExposurePlanTab } from "../components/ExposurePlanTab";
import { errorText } from "../lib/api";
import { formatCents } from "../lib/format";
import type {
  ExposureAssetKind,
  ExposureAutonomyMode,
  ExposureCampaign,
  ExposureCampaignOverview,
  ExposureDealModel,
  ExposureToolsReport,
  ShopProduct,
} from "../lib/types";

type TabId = "overview" | "discovery" | "outreach" | "publish" | "plan" | "tools";

const TABS: { id: TabId; label: string; icon: typeof Rocket }[] = [
  { id: "overview", label: "Overzicht & Campagnes", icon: Rocket },
  { id: "discovery", label: "Clippers & Accounts", icon: Search },
  { id: "outreach", label: "Outreach & Deals", icon: Send },
  { id: "publish", label: "Eigen Accounts & Content", icon: Megaphone },
  { id: "plan", label: "Groot Exposure-Plan", icon: Sparkles },
  { id: "tools", label: "Software & Tools", icon: Wrench },
];

const DEAL_MODELS: { id: ExposureDealModel; label: string; short: string }[] = [
  { id: "cpm", label: "Pay-per-view / CPM (per 1.000 weergaven)", short: "CPM" },
  { id: "flat_fee", label: "Vaste prijs per plaatsing (Flat fee)", short: "Vaste prijs" },
  { id: "bundle", label: "Pakketdeal / Bundel (meerdere clips)", short: "Bundel" },
  { id: "affiliate", label: "Affiliate / Commissie per verkoop (CPA)", short: "Affiliate" },
  { id: "hybrid", label: "Hybride (vaste basis + CPM-bonus)", short: "Hybride" },
];

const AUTONOMY_MODES: { id: ExposureAutonomyMode; label: string }[] = [
  { id: "handmatig", label: "Handmatig (elke stap eerst goedkeuren)" },
  { id: "batch", label: "Batch-goedkeuring (groepen ineens goedkeuren)" },
  { id: "limiet_auto", label: "Automatisch binnen dag- en budgetlimieten" },
];

const TOOL_STATUS_BADGE: Record<string, [string, string]> = {
  gereed: ["Gereed", "ok"],
  gestopt: ["Gestopt", "via"],
  docker_uit: ["Docker staat uit", "via"],
  niet_geinstalleerd: ["Niet geïnstalleerd", "off"],
  geblokkeerd: ["Geblokkeerd", "off"],
};

export function Exposure() {
  const { backend, stop, onChange, navigate } = useApp();
  const [tab, setTab] = useState<TabId>("overview");
  const [campaigns, setCampaigns] = useState<ExposureCampaign[]>([]);
  const [selectedId, setSelectedId] = useState<number | null>(null);
  const [overview, setOverview] = useState<ExposureCampaignOverview | null>(null);
  const [tools, setTools] = useState<ExposureToolsReport | null>(null);
  const [shopProducts, setShopProducts] = useState<ShopProduct[]>([]);
  const [showGuide, setShowGuide] = useState(false);
  const [showLaunchpad, setShowLaunchpad] = useState(false);
  const [busy, setBusy] = useState<string | null>(null);
  const [note, setNote] = useState<{ ok: boolean; text: string } | null>(null);

  // Nieuw/bewerk campagneformulier (handmatig)
  const [showNewForm, setShowNewForm] = useState(false);
  const [cName, setCName] = useState("");
  const [cProduct, setCProduct] = useState("");
  const [cWebsite, setCWebsite] = useState("");
  const [cNiche, setCNiche] = useState("");
  const [cAudience, setCAudience] = useState("");
  const [cGoal, setCGoal] = useState("bereik");
  const [cDealModel, setCDealModel] = useState<ExposureDealModel>("cpm");
  const [cBudgetEuro, setCBudgetEuro] = useState("250");
  const [cAutonomy, setCAutonomy] = useState<ExposureAutonomyMode>("batch");

  // 1-Klik Launchpad velden
  const [lpName, setLpName] = useState("");
  const [lpProduct, setLpProduct] = useState("");
  const [lpWebsite, setLpWebsite] = useState("");
  const [lpNiche, setLpNiche] = useState("");
  const [lpAudience, setLpAudience] = useState("");
  const [lpBudgetEuro, setLpBudgetEuro] = useState("250");
  const [lpMediaKind, setLpMediaKind] = useState<"video" | "image" | "link">("video");
  const [lpMediaSrc, setLpMediaSrc] = useState("");
  const [lpNotes, setLpNotes] = useState("");

  // Promo-asset toevoegen
  const [assetKind, setAssetKind] = useState<ExposureAssetKind>("video");
  const [assetSource, setAssetSource] = useState("");
  const [assetTitle, setAssetTitle] = useState("");
  const [assetCaption, setAssetCaption] = useState("");
  const [assetTags, setAssetTags] = useState("");

  const loadCampaigns = useCallback(async () => {
    try {
      const list = await backend.exposureListCampaigns();
      setCampaigns(list);
      setSelectedId((prev) => {
        if (prev && list.some((c) => c.id === prev)) return prev;
        return list[0]?.id ?? null;
      });
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    }
  }, [backend]);

  const loadOverview = useCallback(
    async (id: number | null) => {
      if (!id) {
        setOverview(null);
        return;
      }
      try {
        setOverview(await backend.exposureCampaignOverview(id));
      } catch (e) {
        setNote({ ok: false, text: errorText(e) });
      }
    },
    [backend],
  );

  const loadTools = useCallback(async () => {
    try {
      setTools(await backend.exposureToolsStatus());
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    }
  }, [backend]);

  useEffect(() => {
    void loadCampaigns();
    void loadTools();
    void backend
      .shopifyProducts()
      .then((list) => setShopProducts(list))
      .catch(() => setShopProducts([]));
  }, [loadCampaigns, loadTools, backend]);

  useEffect(() => {
    void loadOverview(selectedId);
  }, [selectedId, loadOverview]);

  const toCents = (raw: string) => {
    const n = Number(raw.replace(",", "."));
    return Number.isFinite(n) && n >= 0 ? Math.round(n * 100) : 0;
  };

  const applyWebshopProduct = (p: ShopProduct, target: "launchpad" | "manual") => {
    const productName = p.title;
    const campName = `Exposure — ${p.title}`.slice(0, 80);
    if (target === "launchpad") {
      setLpName(campName);
      setLpProduct(productName);
      if (p.image_url) {
        setLpMediaKind("image");
        setLpMediaSrc(p.image_url);
      }
      setLpNotes(`Webshop-product (${p.status})${p.inventory !== null ? `, voorraad: ${p.inventory}` : ""}`);
    } else {
      setCName(campName);
      setCProduct(productName);
    }
    setNote({ ok: true, text: `Product "${p.title}" overgenomen uit je Webshop. Vul nog je productlink en niche in.` });
  };

  const handleQuickLaunch = async (e: React.FormEvent) => {
    e.preventDefault();
    setBusy("launchpad");
    setNote(null);
    try {
      const res = await backend.exposureQuickLaunch({
        name: lpName.trim() || `Exposure — ${lpProduct.trim() || "Nieuwe campagne"}`,
        product_name: lpProduct.trim(),
        website_url: lpWebsite.trim(),
        niche: lpNiche.trim(),
        target_audience: lpAudience.trim(),
        goal: "bereik",
        preferred_deal_model: "cpm",
        max_budget_cents: toCents(lpBudgetEuro),
        promo_media_kind: lpMediaSrc.trim() ? lpMediaKind : null,
        promo_media_path_or_url: lpMediaSrc.trim(),
        extra_notes: lpNotes.trim(),
        horizon_days: 30,
      });
      setLpName("");
      setLpProduct("");
      setLpWebsite("");
      setLpNiche("");
      setLpAudience("");
      setLpMediaSrc("");
      setLpNotes("");
      setShowLaunchpad(false);
      await loadCampaigns();
      setSelectedId(res.campaign.id);
      await loadOverview(res.campaign.id);
      onChange();
      setNote({
        ok: true,
        text: `Exposure-machine gestart voor "${res.campaign.name}": UTM + Media-Kit + ${res.posts_created} eigen posts + 30-dagen Groot Plan staan klaar! Klik op "Stap 2: Clippers zoeken" om accounts te vinden.`,
      });
    } catch (err) {
      setNote({ ok: false, text: errorText(err) });
    } finally {
      setBusy(null);
    }
  };

  const handleCreateCampaign = async (e: React.FormEvent) => {
    e.preventDefault();
    setBusy("campaign");
    setNote(null);
    try {
      const created = await backend.exposureSaveCampaign(null, {
        name: cName,
        product_name: cProduct,
        website_url: cWebsite,
        niche: cNiche,
        target_audience: cAudience,
        goal: cGoal,
        preferred_deal_model: cDealModel,
        max_budget_cents: toCents(cBudgetEuro),
        autonomy_mode: cAutonomy,
        status: "actief",
      });
      setCName("");
      setCProduct("");
      setCWebsite("");
      setCNiche("");
      setCAudience("");
      setShowNewForm(false);
      await loadCampaigns();
      setSelectedId(created.id);
      await loadOverview(created.id);
      onChange();
      setNote({ ok: true, text: `Campagne "${created.name}" aangemaakt met automatische UTM-link en Media-Kit.` });
    } catch (err) {
      setNote({ ok: false, text: errorText(err) });
    } finally {
      setBusy(null);
    }
  };

  const handleDeleteCampaign = async (id: number) => {
    setBusy(`del-${id}`);
    setNote(null);
    try {
      await backend.exposureDeleteCampaign(id);
      await loadCampaigns();
      onChange();
      setNote({ ok: true, text: "Campagne verwijderd." });
    } catch (err) {
      setNote({ ok: false, text: errorText(err) });
    } finally {
      setBusy(null);
    }
  };

  const handlePickFile = async (kind: "video" | "image", target: "asset" | "launchpad" = "asset") => {
    try {
      const picked = await backend.exposurePickMediaFile(kind);
      if (picked) {
        if (target === "launchpad") {
          setLpMediaKind(kind);
          setLpMediaSrc(picked);
        } else {
          setAssetKind(kind);
          setAssetSource(picked);
        }
      }
    } catch (err) {
      setNote({ ok: false, text: errorText(err) });
    }
  };

  const handleAddAsset = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!selectedId) return;
    setBusy("asset");
    setNote(null);
    try {
      const hashtags = assetTags
        .split(/[\s,]+/)
        .map((t) => t.trim())
        .filter(Boolean);
      await backend.exposureAddAsset(selectedId, {
        kind: assetKind,
        source_path_or_url: assetSource,
        title: assetTitle,
        caption: assetCaption,
        hashtags,
      });
      setAssetSource("");
      setAssetTitle("");
      setAssetCaption("");
      setAssetTags("");
      await loadOverview(selectedId);
      onChange();
      setNote({ ok: true, text: "Promo-materiaal toegevoegd en Media-Kit bijgewerkt." });
    } catch (err) {
      setNote({ ok: false, text: errorText(err) });
    } finally {
      setBusy(null);
    }
  };

  const handleDeleteAsset = async (assetId: number) => {
    if (!selectedId) return;
    setBusy(`asset-del-${assetId}`);
    setNote(null);
    try {
      await backend.exposureDeleteAsset(assetId);
      await loadOverview(selectedId);
      onChange();
    } catch (err) {
      setNote({ ok: false, text: errorText(err) });
    } finally {
      setBusy(null);
    }
  };

  const handleInstallTools = async (packages: string[]) => {
    setBusy("install-tools");
    setNote(null);
    try {
      const report = await backend.exposureInstallTools(packages);
      setTools(report);
      onChange();
      setNote({ ok: true, text: `Exposure-software bijgewerkt (${report.ready_count}/${report.total_count} gereed).` });
    } catch (err) {
      setNote({ ok: false, text: errorText(err) });
    } finally {
      setBusy(null);
    }
  };

  const handleStartSearxng = async () => {
    setBusy("searxng");
    setNote(null);
    try {
      const msg = await backend.exposureStartSearxng();
      setNote({ ok: true, text: msg });
      await loadTools();
    } catch (err) {
      setNote({ ok: false, text: errorText(err) });
    } finally {
      setBusy(null);
    }
  };

  const copyText = (text: string, label: string) => {
    if (navigator.clipboard?.writeText) {
      void navigator.clipboard.writeText(text).then(
        () => setNote({ ok: true, text: `${label} gekopieerd naar klembord.` }),
        () => setNote({ ok: false, text: "Kon niet kopiëren naar klembord." }),
      );
    }
  };

  const blocked = !!stop?.active;
  const counts = overview?.counts;

  // Interactieve 5-stappen Roadmap berekenen vanuit echte campagnestatus
  const step1Done = !!overview && (counts?.assets ?? 0) > 0;
  const step2Done = (counts?.prospects ?? 0) > 0;
  const step3Done = (counts?.outreach_total ?? counts?.outreach_sent ?? 0) > 0 || (counts?.deals_total ?? counts?.deals_active ?? 0) > 0;
  const step4Done = (counts?.publications_total ?? counts?.publications_live ?? 0) > 0;
  const step5Done = (counts?.plan_steps_done ?? 0) > 0;

  const roadmapSteps: { num: number; title: string; subtitle: string; done: boolean; tab: TabId }[] = [
    {
      num: 1,
      title: "Product & Promo",
      subtitle: overview ? `${counts?.assets ?? 0} promo-item(s)` : "Start campagne",
      done: step1Done,
      tab: "overview",
    },
    {
      num: 2,
      title: "Clippers zoeken",
      subtitle: `${counts?.prospects ?? 0} gevonden`,
      done: step2Done,
      tab: "discovery",
    },
    {
      num: 3,
      title: "Tarieven & Deals",
      subtitle: `${counts?.outreach_total ?? counts?.outreach_sent ?? 0} berichten · ${counts?.deals_total ?? counts?.deals_active ?? 0} deals`,
      done: step3Done,
      tab: "outreach",
    },
    {
      num: 4,
      title: "Eigen Content & 9:16",
      subtitle: `${counts?.publications_total ?? counts?.publications_live ?? 0} posts klaar`,
      done: step4Done,
      tab: "publish",
    },
    {
      num: 5,
      title: "Plan & Autopilot",
      subtitle: `${counts?.plan_steps_done ?? 0}/${counts?.plan_steps_total ?? 0} stappen`,
      done: step5Done,
      tab: "plan",
    },
  ];

  const nextStep = roadmapSteps.find((s) => !s.done) ?? roadmapSteps[4];
  const searxngReady = tools?.tools.some((t) => t.id === "searxng" && t.status === "gereed") ?? false;

  // Budget- en eCPM-berekening voor visuele cockpit
  const maxBudget = overview?.campaign.max_budget_cents ?? 0;
  const spent = overview?.campaign.spent_cents ?? 0;
  const committed = counts?.deals_committed_cents ?? 0;
  const usedPct = maxBudget > 0 ? Math.min(100, Math.round((spent / maxBudget) * 100)) : 0;
  const committedPct = maxBudget > 0 ? Math.min(100 - usedPct, Math.round((Math.max(0, committed - spent) / maxBudget) * 100)) : 0;
  const verifiedViews = counts?.verified_views_total ?? 0;
  const verifiedPayout = counts?.verified_payout_cents ?? 0;
  const liveEcpmCents = verifiedViews > 0 ? Math.round((verifiedPayout * 1000) / verifiedViews) : null;

  return (
    <div className="stack" role="region" aria-label="Exposure">
      {/* Top Hero + Snelgids knop */}
      <div className="card stack" style={{ borderLeft: "3px solid var(--act, #10b981)" }}>
        <div className="row" style={{ justifyContent: "space-between", alignItems: "flex-start", flexWrap: "wrap", gap: 10 }}>
          <div style={{ flex: 1, minWidth: 240 }}>
            <div className="row" style={{ alignItems: "center", gap: 8 }}>
              <Rocket size={20} aria-hidden />
              <h2 style={{ margin: 0 }}>Exposure Command Center</h2>
            </div>
            <p className="muted small" style={{ marginTop: 6 }}>
              Zet je promo-video, promo-afbeelding of websitelink stap voor stap om in groot bereik: zoek clippers en
              theme pages, vraag automatisch tarieven op, knip 9:16 clips met ondertitels en laat ARNET een compleet
              30-dagen Exposure-plan uitvoeren.
            </p>
          </div>
          <div className="row" style={{ gap: 8, flexWrap: "wrap" }}>
            <button className="btn ghost small" onClick={() => setShowGuide((v) => !v)}>
              <BookOpen size={14} aria-hidden /> {showGuide ? "Sluit uitleg" : "Hoe werkt Exposure?"}
            </button>
            <button
              className="btn primary small"
              disabled={blocked || busy !== null}
              onClick={() => {
                setTab("overview");
                setShowLaunchpad((v) => !v);
                setShowNewForm(false);
              }}
            >
              <Zap size={14} aria-hidden /> {showLaunchpad ? "Sluit Launchpad" : "1-Klik Launchpad"}
            </button>
          </div>
        </div>

        {/* Inklapbare snelgids in gewone taal */}
        {showGuide && (
          <div
            className="grid"
            style={{
              display: "grid",
              gridTemplateColumns: "repeat(auto-fit, minmax(210px, 1fr))",
              gap: 10,
              marginTop: 8,
              paddingTop: 10,
              borderTop: "1px solid var(--line, rgba(255,255,255,0.1))",
            }}
          >
            <div className="cm-item">
              <b>1. Wat is een clipper of theme page?</b>
              <p className="muted small">
                Accounts op TikTok, YouTube Shorts, Instagram of X die korte pakkende clips plaatsen voor groot bereik.
                Jij betaalt ze niet blind vooraf, maar op basis van afgesproken echte weergaven (CPM) of een vaste deal.
              </p>
            </div>
            <div className="cm-item">
              <b>2. Hoe werkt CPM met een hard plafond?</b>
              <p className="muted small">
                Bijv. €2,50 per 1.000 echte views met een maximum van €250. Gaat een clip viraal naar 500.000 views?
                Dan stopt jouw uitbetaling keihard op €250 — nooit onverwachte kosten.
              </p>
            </div>
            <div className="cm-item">
              <b>3. Alles gaat veilig via Goedkeuringen</b>
              <p className="muted small">
                ARNET schrijft de berichten, zoekt de accounts, maakt 7-platform posts en knipt je 9:16 video&apos;s,
                maar verstuurt of betaalt nooit iets naar buiten zonder jouw klik bij <b>Goedkeuringen</b>.
              </p>
            </div>
            <div className="cm-item">
              <b>4. Tip: vraag het ook aan ARIA</b>
              <p className="muted small">
                In de ARIA-chat rechts kun je direct vragen: <i>&ldquo;Hoe staat mijn Exposure-campagne ervoor?&rdquo;</i>
                — ARNET geeft meteen de echte stand uit je database.
              </p>
            </div>
          </div>
        )}

        {/* Interactieve 5-Stappen Roadmap */}
        <div
          aria-label="Exposure 5-stappen roadmap"
          style={{
            display: "grid",
            gridTemplateColumns: "repeat(auto-fit, minmax(150px, 1fr))",
            gap: 8,
            marginTop: 6,
          }}
        >
          {roadmapSteps.map((s) => {
            const isActive = tab === s.tab;
            const isNext = !s.done && nextStep.num === s.num;
            return (
              <button
                key={s.num}
                type="button"
                className={`cm-item${isActive ? " on" : ""}`}
                onClick={() => setTab(s.tab)}
                style={{
                  textAlign: "left",
                  cursor: "pointer",
                  border: isActive
                    ? "1px solid var(--act, #10b981)"
                    : isNext
                      ? "1px dashed var(--act, #10b981)"
                      : undefined,
                }}
              >
                <div className="row" style={{ justifyContent: "space-between", alignItems: "center", gap: 4 }}>
                  <span className="small">
                    <b>
                      {s.done ? "✓" : `Stap ${s.num}`} · {s.title}
                    </b>
                  </span>
                </div>
                <span className="muted small" style={{ display: "block", marginTop: 2 }}>
                  {s.subtitle}
                </span>
              </button>
            );
          })}
        </div>

        {/* Directe aanbevolen vervolgstap */}
        <div className="row" style={{ justifyContent: "space-between", alignItems: "center", flexWrap: "wrap", gap: 8 }}>
          <span className="muted small">
            {overview ? (
              <>
                Actieve campagne: <b>{overview.campaign.name}</b> · Aanbevolen vervolgstap:{" "}
                <b>
                  Stap {nextStep.num}: {nextStep.title}
                </b>
              </>
            ) : (
              <>
                Begin hier: start je eerste campagne via het <b>1-Klik Launchpad</b> of <b>Nieuwe Exposure-campagne</b>.
              </>
            )}
          </span>
          {overview && (
            <button className="btn small" onClick={() => setTab(nextStep.tab)}>
              Ga naar Stap {nextStep.num}: {nextStep.title} <ArrowRight size={14} aria-hidden />
            </button>
          )}
        </div>
      </div>

      {note && (
        <p className={note.ok ? "cm-ok" : "error-banner"} role={note.ok ? "status" : "alert"}>
          {note.text}
        </p>
      )}

      {/* Tab-navigatie */}
      <div className="row" role="tablist" aria-label="Exposure onderdelen" style={{ flexWrap: "wrap", gap: 8 }}>
        {TABS.map(({ id, label, icon: Icon }) => (
          <button
            key={id}
            role="tab"
            aria-selected={tab === id}
            className={`btn small${tab === id ? " primary" : " ghost"}`}
            onClick={() => setTab(id)}
          >
            <Icon size={15} aria-hidden /> {label}
          </button>
        ))}
      </div>

      {/* TAB 1: Overzicht & Campagnes */}
      {tab === "overview" && (
        <div className="stack">
          {/* 1-Klik Launchpad (open op klik of direct als er nog 0 campagnes zijn) */}
          {(showLaunchpad || campaigns.length === 0) && (
            <div className="card stack" style={{ border: "1px solid var(--act, #10b981)" }}>
              <div className="row" style={{ justifyContent: "space-between", alignItems: "center", flexWrap: "wrap", gap: 8 }}>
                <div>
                  <h3 style={{ margin: 0 }}>
                    <Zap size={16} aria-hidden /> 1-Klik Exposure Launchpad
                  </h3>
                  <p className="muted small">
                    Vul je product of promo-link in (of importeer uit je Webshop). ARNET zet met 1 klik je campagne,
                    UTM-link, Media-Kit, 7-platform contentpakket én 30-dagen Groot Exposure-Plan klaar.
                  </p>
                </div>
                {shopProducts.length > 0 && (
                  <div className="row" style={{ gap: 6, alignItems: "center", flexWrap: "wrap" }}>
                    <ShoppingBag size={14} aria-hidden />
                    <select
                      aria-label="Importeer product uit mijn Webshop"
                      defaultValue=""
                      onChange={(e) => {
                        const found = shopProducts.find((p) => p.id === e.target.value);
                        if (found) applyWebshopProduct(found, "launchpad");
                      }}
                    >
                      <option value="">Importeer product uit mijn Webshop ({shopProducts.length})…</option>
                      {shopProducts.slice(0, 40).map((p) => (
                        <option key={p.id} value={p.id}>
                          {p.title}{p.price_cents !== null ? ` (${formatCents(p.price_cents)})` : ""}
                        </option>
                      ))}
                    </select>
                  </div>
                )}
              </div>

              <form onSubmit={handleQuickLaunch} className="stack">
                <div className="grid" style={{ display: "grid", gridTemplateColumns: "repeat(auto-fit, minmax(210px, 1fr))", gap: 10 }}>
                  <label className="stack">
                    <span className="small">Product of merknaam *</span>
                    <input
                      required
                      value={lpProduct}
                      onChange={(e) => setLpProduct(e.target.value)}
                      placeholder="Bijv. Mijn Product of Merk"
                    />
                  </label>
                  <label className="stack">
                    <span className="small">Website- of productlink (krijgt automatisch UTM)</span>
                    <input
                      value={lpWebsite}
                      onChange={(e) => setLpWebsite(e.target.value)}
                      placeholder="https://mijnmerk.nl/product"
                    />
                  </label>
                  <label className="stack">
                    <span className="small">Niche / onderwerp</span>
                    <input
                      value={lpNiche}
                      onChange={(e) => setLpNiche(e.target.value)}
                      placeholder="Bijv. fitness, streetwear, AI, beauty"
                    />
                  </label>
                  <label className="stack">
                    <span className="small">Doelgroep</span>
                    <input
                      value={lpAudience}
                      onChange={(e) => setLpAudience(e.target.value)}
                      placeholder="Bijv. jongvolwassenen NL/BE"
                    />
                  </label>
                  <label className="stack">
                    <span className="small">Campagnenaam (optioneel)</span>
                    <input
                      value={lpName}
                      onChange={(e) => setLpName(e.target.value)}
                      placeholder="Automatisch op productnaam"
                    />
                  </label>
                  <label className="stack">
                    <span className="small">Hard budgetplafond (€)</span>
                    <input
                      type="number"
                      min="0"
                      step="1"
                      value={lpBudgetEuro}
                      onChange={(e) => setLpBudgetEuro(e.target.value)}
                    />
                  </label>
                </div>

                <div className="row" style={{ gap: 8, flexWrap: "wrap", alignItems: "center" }}>
                  <select
                    value={lpMediaKind}
                    onChange={(e) => setLpMediaKind(e.target.value as "video" | "image" | "link")}
                    aria-label="Soort promo-materiaal voor Launchpad"
                  >
                    <option value="video">Promo-video (.mp4 / .mov)</option>
                    <option value="image">Promo-afbeelding (.png / .jpg)</option>
                    <option value="link">Extra promo-link (https://)</option>
                  </select>
                  <input
                    style={{ flex: 1, minWidth: 220 }}
                    value={lpMediaSrc}
                    onChange={(e) => setLpMediaSrc(e.target.value)}
                    placeholder="Optioneel: kies een promo-video/afbeelding of plak een URL"
                  />
                  <button type="button" className="btn small" disabled={blocked} onClick={() => void handlePickFile("video", "launchpad")}>
                    <Film size={14} aria-hidden /> Kies video
                  </button>
                  <button type="button" className="btn small" disabled={blocked} onClick={() => void handlePickFile("image", "launchpad")}>
                    <ImageIcon size={14} aria-hidden /> Kies afbeelding
                  </button>
                </div>

                <input
                  value={lpNotes}
                  onChange={(e) => setLpNotes(e.target.value)}
                  placeholder="Optioneel: belangrijkste sterkte/USP van je product (wordt gebruikt in posts en het 30-dagen plan)"
                />

                <div className="row" style={{ gap: 8, flexWrap: "wrap" }}>
                  <button type="submit" className="btn primary" disabled={blocked || busy === "launchpad"}>
                    <Zap size={15} aria-hidden />{" "}
                    {busy === "launchpad" ? "Bezig met opzetten…" : "Start volledige Exposure-opzet"}
                  </button>
                  <button type="button" className="btn ghost small" onClick={() => { setShowLaunchpad(false); setShowNewForm(true); }}>
                    Liever uitgebreid handmatig formulier
                  </button>
                </div>
              </form>
            </div>
          )}

          {/* Campagne-kiezer & Handmatig formulier */}
          <div className="card">
            <div className="row" style={{ justifyContent: "space-between", alignItems: "center", flexWrap: "wrap", gap: 8 }}>
              <div>
                <h3>Jouw Exposure-campagnes</h3>
                <p className="muted small">
                  Kies een campagne of maak handmatig een nieuwe campagne aan met eigen dealmodel en autonomie-instelling.
                </p>
              </div>
              <button
                className="btn primary"
                disabled={blocked || busy !== null}
                onClick={() => setShowNewForm((v) => !v)}
              >
                <Plus size={16} aria-hidden /> {showNewForm ? "Sluiten" : "Nieuwe Exposure-campagne"}
              </button>
            </div>

            {showNewForm && (
              <form onSubmit={handleCreateCampaign} className="stack" style={{ marginTop: 16 }}>
                {shopProducts.length > 0 && (
                  <div className="row" style={{ gap: 8, alignItems: "center", flexWrap: "wrap" }}>
                    <ShoppingBag size={14} aria-hidden />
                    <select
                      aria-label="Importeer Webshop-product in formulier"
                      defaultValue=""
                      onChange={(e) => {
                        const found = shopProducts.find((p) => p.id === e.target.value);
                        if (found) applyWebshopProduct(found, "manual");
                      }}
                    >
                      <option value="">Vul automatisch in vanuit mijn Webshop…</option>
                      {shopProducts.slice(0, 40).map((p) => (
                        <option key={p.id} value={p.id}>
                          {p.title}
                        </option>
                      ))}
                    </select>
                  </div>
                )}
                <div className="grid" style={{ display: "grid", gridTemplateColumns: "repeat(auto-fit, minmax(220px, 1fr))", gap: 12 }}>
                  <label className="stack">
                    <span className="small">Campagnenaam *</span>
                    <input
                      required
                      value={cName}
                      onChange={(e) => setCName(e.target.value)}
                      placeholder="Bijv. Zomer Lancering 2026"
                    />
                  </label>
                  <label className="stack">
                    <span className="small">Product of merk</span>
                    <input
                      value={cProduct}
                      onChange={(e) => setCProduct(e.target.value)}
                      placeholder="Bijv. Arnet Sneaker"
                    />
                  </label>
                  <label className="stack">
                    <span className="small">Website- of productlink (krijgt automatisch UTM)</span>
                    <input
                      value={cWebsite}
                      onChange={(e) => setCWebsite(e.target.value)}
                      placeholder="https://jouwwebsite.nl/product"
                    />
                  </label>
                  <label className="stack">
                    <span className="small">Niche / categorie</span>
                    <input
                      value={cNiche}
                      onChange={(e) => setCNiche(e.target.value)}
                      placeholder="Bijv. fitness, streetwear, tech, finance"
                    />
                  </label>
                  <label className="stack">
                    <span className="small">Doelgroep</span>
                    <input
                      value={cAudience}
                      onChange={(e) => setCAudience(e.target.value)}
                      placeholder="Bijv. ondernemers 20-40 in NL/BE"
                    />
                  </label>
                  <label className="stack">
                    <span className="small">Hoofddoel</span>
                    <select value={cGoal} onChange={(e) => setCGoal(e.target.value)}>
                      <option value="bereik">Maximaal bereik &amp; naamsbekendheid</option>
                      <option value="verkeer">Websitebezoek (UTM-kliks)</option>
                      <option value="verkoop">Directe verkoop &amp; conversies</option>
                      <option value="volgers">Eigen social accounts laten groeien</option>
                    </select>
                  </label>
                  <label className="stack">
                    <span className="small">Voorkeur clipper-dealmodel</span>
                    <select value={cDealModel} onChange={(e) => setCDealModel(e.target.value as ExposureDealModel)}>
                      {DEAL_MODELS.map((m) => (
                        <option key={m.id} value={m.id}>
                          {m.label}
                        </option>
                      ))}
                    </select>
                  </label>
                  <label className="stack">
                    <span className="small">Maximaal budget (€, harde grens)</span>
                    <input
                      type="number"
                      min="0"
                      step="1"
                      value={cBudgetEuro}
                      onChange={(e) => setCBudgetEuro(e.target.value)}
                    />
                  </label>
                  <label className="stack">
                    <span className="small">Autonomie &amp; goedkeuring</span>
                    <select value={cAutonomy} onChange={(e) => setCAutonomy(e.target.value as ExposureAutonomyMode)}>
                      {AUTONOMY_MODES.map((m) => (
                        <option key={m.id} value={m.id}>
                          {m.label}
                        </option>
                      ))}
                    </select>
                  </label>
                </div>
                <div className="row">
                  <button type="submit" className="btn primary" disabled={blocked || busy === "campaign"}>
                    {busy === "campaign" ? "Opslaan…" : "Campagne aanmaken"}
                  </button>
                </div>
              </form>
            )}

            {campaigns.length === 0 ? (
              <p className="muted" style={{ marginTop: 12 }}>
                Nog geen Exposure-campagnes. Gebruik het <b>1-Klik Launchpad</b> hierboven of klik op{" "}
                <b>Nieuwe Exposure-campagne</b>.
              </p>
            ) : (
              <div className="row" style={{ flexWrap: "wrap", gap: 8, marginTop: 12 }}>
                {campaigns.map((c) => (
                  <button
                    key={c.id}
                    className={`btn small${selectedId === c.id ? " primary" : ""}`}
                    onClick={() => setSelectedId(c.id)}
                  >
                    {c.name} · {formatCents(c.max_budget_cents)}
                  </button>
                ))}
              </div>
            )}
          </div>

          {overview && (
            <>
              {/* Visuele Exposure-Funnel & Live Budget/ROI-Cockpit */}
              <div className="card stack">
                <div className="row" style={{ justifyContent: "space-between", alignItems: "center", flexWrap: "wrap", gap: 8 }}>
                  <h3>Live Exposure-Funnel &amp; Budgetbewaking</h3>
                  <div className="row" style={{ gap: 8, flexWrap: "wrap" }}>
                    {(counts?.outreach_due_followups ?? 0) > 0 && (
                      <button className="btn small" onClick={() => setTab("outreach")}>
                        🔔 {counts?.outreach_due_followups} follow-up(s) klaar
                      </button>
                    )}
                    <button className="btn ghost small" onClick={() => navigate("approvals")}>
                      Bekijk Goedkeuringen →
                    </button>
                  </div>
                </div>

                {/* 6-traps visuele pijplijn */}
                <div className="grid" style={{ display: "grid", gridTemplateColumns: "repeat(auto-fit, minmax(135px, 1fr))", gap: 10 }}>
                  <div className="cm-item" onClick={() => setTab("overview")} style={{ cursor: "pointer" }}>
                    <span className="muted small">Promo-materiaal</span>
                    <strong style={{ fontSize: 22, display: "block" }}>{overview.counts.assets}</strong>
                    <span className="muted small">video/beeld/link</span>
                  </div>
                  <div className="cm-item" onClick={() => setTab("discovery")} style={{ cursor: "pointer" }}>
                    <span className="muted small">Gevonden clippers</span>
                    <strong style={{ fontSize: 22, display: "block" }}>{overview.counts.prospects}</strong>
                    <span className="muted small">over 6 platforms</span>
                  </div>
                  <div className="cm-item" onClick={() => setTab("outreach")} style={{ cursor: "pointer" }}>
                    <span className="muted small">Benaderd / Reacties</span>
                    <strong style={{ fontSize: 22, display: "block" }}>
                      {overview.counts.outreach_sent} / {overview.counts.outreach_replied ?? 0}
                    </strong>
                    <span className="muted small">{overview.counts.outreach_total ?? overview.counts.outreach_sent} totaal</span>
                  </div>
                  <div className="cm-item" onClick={() => setTab("outreach")} style={{ cursor: "pointer" }}>
                    <span className="muted small">Actieve deals</span>
                    <strong style={{ fontSize: 22, display: "block" }}>{overview.counts.deals_active}</strong>
                    <span className="muted small">{overview.counts.deals_total ?? overview.counts.deals_active} voorgesteld</span>
                  </div>
                  <div className="cm-item" onClick={() => setTab("publish")} style={{ cursor: "pointer" }}>
                    <span className="muted small">Eigen posts</span>
                    <strong style={{ fontSize: 22, display: "block" }}>
                      {overview.counts.publications_live} / {overview.counts.publications_total ?? overview.counts.publications_live}
                    </strong>
                    <span className="muted small">live / concept</span>
                  </div>
                  <div className="cm-item" onClick={() => setTab("outreach")} style={{ cursor: "pointer" }}>
                    <span className="muted small">Geverifieerde views</span>
                    <strong style={{ fontSize: 22, display: "block" }}>{verifiedViews.toLocaleString("nl-NL")}</strong>
                    <span className="muted small">
                      {liveEcpmCents !== null ? `eCPM ${formatCents(liveEcpmCents)}/1k` : "nog geen meting"}
                    </span>
                  </div>
                </div>

                {/* Live Budgetbalk */}
                <div className="stack" style={{ gap: 6 }}>
                  <div className="row" style={{ justifyContent: "space-between", flexWrap: "wrap", gap: 8 }}>
                    <span className="small">
                      <b>Budgetplafond:</b> {formatCents(maxBudget)} · Uitgegeven: <b>{formatCents(spent)}</b> · Gereserveerd
                      in deals: <b>{formatCents(committed)}</b> · Resterend: <b>{formatCents(overview.remaining_budget_cents)}</b>
                    </span>
                    <span className="muted small">
                      Plan: {overview.counts.plan_steps_done} / {overview.counts.plan_steps_total} stappen klaar
                    </span>
                  </div>
                  <div
                    role="progressbar"
                    aria-valuenow={usedPct}
                    aria-valuemin={0}
                    aria-valuemax={100}
                    aria-label="Budgetverbruik"
                    style={{
                      height: 10,
                      borderRadius: 999,
                      background: "rgba(255,255,255,0.08)",
                      overflow: "hidden",
                      display: "flex",
                    }}
                  >
                    <div style={{ width: `${usedPct}%`, background: "var(--act, #10b981)" }} title="Uitgegeven" />
                    <div style={{ width: `${committedPct}%`, background: "#f59e0b" }} title="Gereserveerd in deals" />
                  </div>
                </div>
              </div>

              {/* UTM + Campagnedetails */}
              <div className="card stack">
                <div className="row" style={{ justifyContent: "space-between", alignItems: "center", flexWrap: "wrap", gap: 8 }}>
                  <div>
                    <h3>{overview.campaign.name}</h3>
                    <p className="muted small">
                      Product: <b>{overview.campaign.product_name || "—"}</b> · Niche: <b>{overview.campaign.niche || "—"}</b>{" "}
                      · Dealmodel: <b>{overview.campaign.preferred_deal_model}</b> · Autonomie:{" "}
                      <b>{overview.campaign.autonomy_mode}</b>
                    </p>
                  </div>
                  <button
                    className="btn ghost small"
                    disabled={blocked || busy !== null}
                    onClick={() => void handleDeleteCampaign(overview.campaign.id)}
                  >
                    <Trash2 size={14} aria-hidden /> Verwijderen
                  </button>
                </div>

                {overview.campaign.utm_base_url && (
                  <div className="row" style={{ gap: 8, alignItems: "center", flexWrap: "wrap" }}>
                    <Link2 size={15} aria-hidden />
                    <code style={{ wordBreak: "break-all" }}>{overview.campaign.utm_base_url}</code>
                    <button
                      className="btn ghost small"
                      onClick={() => copyText(overview.campaign.utm_base_url, "UTM-promotielink")}
                    >
                      <ClipboardCopy size={14} aria-hidden /> Kopieer UTM-link
                    </button>
                  </div>
                )}
              </div>

              {/* Promo-materiaal (video / afbeelding / websitelink) */}
              <div className="card stack">
                <h3>Promo-materiaal (video, afbeelding of websitelink)</h3>
                <form onSubmit={handleAddAsset} className="stack">
                  <div className="grid" style={{ display: "grid", gridTemplateColumns: "repeat(auto-fit, minmax(190px, 1fr))", gap: 10 }}>
                    <label className="stack">
                      <span className="small">Soort materiaal</span>
                      <select value={assetKind} onChange={(e) => setAssetKind(e.target.value as ExposureAssetKind)}>
                        <option value="video">Promo-filmpje (video)</option>
                        <option value="image">Promo-afbeelding</option>
                        <option value="link">Website- of productlink</option>
                      </select>
                    </label>
                    <label className="stack">
                      <span className="small">Bestandspad of https://-link *</span>
                      <input
                        required
                        value={assetSource}
                        onChange={(e) => setAssetSource(e.target.value)}
                        placeholder={assetKind === "link" ? "https://..." : "Bestandspad of https://-link"}
                      />
                    </label>
                    <label className="stack">
                      <span className="small">Titel / hook</span>
                      <input value={assetTitle} onChange={(e) => setAssetTitle(e.target.value)} placeholder="Bijv. Hook 1 — 15s productdemo" />
                    </label>
                    <label className="stack">
                      <span className="small">Hashtags</span>
                      <input value={assetTags} onChange={(e) => setAssetTags(e.target.value)} placeholder="#promo #product #nl" />
                    </label>
                  </div>
                  <label className="stack">
                    <span className="small">Korte beschrijving of briefing voor clippers</span>
                    <input
                      value={assetCaption}
                      onChange={(e) => setAssetCaption(e.target.value)}
                      placeholder="Wat moeten kijkers doen of weten?"
                    />
                  </label>
                  <div className="row" style={{ gap: 8, flexWrap: "wrap" }}>
                    <button type="button" className="btn small" disabled={blocked} onClick={() => void handlePickFile("video", "asset")}>
                      <Film size={14} aria-hidden /> Kies video
                    </button>
                    <button type="button" className="btn small" disabled={blocked} onClick={() => void handlePickFile("image", "asset")}>
                      <ImageIcon size={14} aria-hidden /> Kies afbeelding
                    </button>
                    <button type="submit" className="btn primary small" disabled={blocked || busy === "asset"}>
                      <Plus size={14} aria-hidden /> {busy === "asset" ? "Toevoegen…" : "Materiaal toevoegen"}
                    </button>
                  </div>
                </form>

                {overview.assets.length === 0 ? (
                  <p className="muted small">Nog geen promo-materiaal gekoppeld aan deze campagne.</p>
                ) : (
                  <ul className="cm-list">
                    {overview.assets.map((a) => (
                      <li key={a.id} className="cm-item">
                        <div className="cm-item-head">
                          <b>
                            [{a.kind}] {a.title || a.source_path_or_url}
                          </b>
                          <button
                            className="btn ghost small"
                            disabled={blocked || busy !== null}
                            onClick={() => void handleDeleteAsset(a.id)}
                          >
                            <Trash2 size={14} aria-hidden />
                          </button>
                        </div>
                        <p className="muted small" style={{ wordBreak: "break-all" }}>
                          {a.source_path_or_url}
                        </p>
                        {a.caption && <p className="small">{a.caption}</p>}
                        {a.hashtags.length > 0 && <p className="muted small">{a.hashtags.join(" ")}</p>}
                      </li>
                    ))}
                  </ul>
                )}
              </div>

              {/* Clipper Media-Kit & Briefing */}
              <div className="card stack">
                <div className="row" style={{ justifyContent: "space-between", alignItems: "center", flexWrap: "wrap", gap: 8 }}>
                  <h3>Clipper Media-Kit &amp; Briefing</h3>
                  <button
                    className="btn ghost small"
                    onClick={() => copyText(overview.campaign.media_kit_markdown, "Clipper Media-Kit")}
                  >
                    <ClipboardCopy size={14} aria-hidden /> Kopieer Media-Kit
                  </button>
                </div>
                <pre style={{ whiteSpace: "pre-wrap", fontSize: 13, margin: 0 }}>{overview.campaign.media_kit_markdown}</pre>
              </div>
            </>
          )}
        </div>
      )}

      {/* TAB 2: Clippers & Accounts (Fase 3) */}
      {tab === "discovery" && (
        <ExposureDiscoveryTab
          campaign={overview?.campaign ?? null}
          blocked={blocked}
          searxngReady={searxngReady}
          onNotify={setNote}
          onUpdated={() => void loadOverview(selectedId)}
          onJumpOutreach={() => setTab("outreach")}
          onJumpTools={() => setTab("tools")}
        />
      )}

      {/* TAB 3: Outreach, Tarieven, Deals & Clip-Verificatie (Fase 3) */}
      {tab === "outreach" && (
        <ExposureOutreachTab
          campaign={overview?.campaign ?? null}
          blocked={blocked}
          onNotify={setNote}
          onUpdated={() => void loadOverview(selectedId)}
        />
      )}

      {/* TAB 4: Eigen Accounts & Content (Fase 4) */}
      {tab === "publish" && (
        <ExposurePublishTab
          campaign={overview?.campaign ?? null}
          blocked={blocked}
          onNotify={setNote}
          onUpdated={() => void loadOverview(selectedId)}
        />
      )}

      {/* TAB 5: Groot Exposure-Plan & Autonome Uitvoering (Fase 5) */}
      {tab === "plan" && (
        <ExposurePlanTab
          campaign={overview?.campaign ?? null}
          blocked={blocked}
          onNotify={setNote}
          onUpdated={() => void loadOverview(selectedId)}
        />
      )}

      {/* TAB 6: Open-source Software & Tools */}
      {tab === "tools" && (
        <div className="card stack">
          <div className="row" style={{ justifyContent: "space-between", alignItems: "center", flexWrap: "wrap", gap: 8 }}>
            <div>
              <h3>Open-source Exposure-software</h3>
              <p className="muted small">
                {tools
                  ? `${tools.ready_count} van ${tools.total_count} tools gereed · Python: ${tools.python_version || "niet gevonden"} · Docker: ${tools.docker_running ? "actief" : tools.docker_found ? "geïnstalleerd (staat uit)" : "niet gevonden"}`
                  : "Status laden…"}
              </p>
            </div>
            <div className="row" style={{ gap: 8, flexWrap: "wrap" }}>
              <button className="btn ghost small" disabled={busy !== null} onClick={() => void loadTools()}>
                <RefreshCw size={14} aria-hidden /> Opnieuw controleren
              </button>
              <button
                className="btn small"
                disabled={blocked || busy !== null}
                onClick={() => void handleStartSearxng()}
              >
                <Play size={14} aria-hidden /> {busy === "searxng" ? "SearXNG starten…" : "SearXNG nu starten (Docker)"}
              </button>
              <button
                className="btn primary small"
                disabled={blocked || busy !== null}
                onClick={() => void handleInstallTools(["yt-dlp", "auto-editor", "faster-whisper"])}
              >
                <Download size={14} aria-hidden />{" "}
                {busy === "install-tools" ? "Installeren…" : "Installeer/update basispakket (venv)"}
              </button>
            </div>
          </div>

          {tools && (
            <ul className="cm-list">
              {tools.tools.map((t) => {
                const [lbl, cls] = TOOL_STATUS_BADGE[t.status] ?? [t.status, "via"];
                return (
                  <li key={t.id} className="cm-item" aria-label={t.name}>
                    <div className="cm-item-head">
                      <span className="row" style={{ gap: 6, alignItems: "center" }}>
                        {t.status === "gereed" && <CheckCircle2 size={15} aria-hidden />}
                        <b>{t.name}</b>
                        {t.version && <span className="muted small">({t.version})</span>}
                      </span>
                      <span className={`sw-st ${cls}`}>{lbl}</span>
                    </div>
                    <p className="small">{t.purpose}</p>
                    <p className="muted small">
                      Licentie: {t.license} · ~{t.approx_mb} MB · Bron:{" "}
                      <a href={t.github_url} target="_blank" rel="noreferrer">
                        {t.github_url}
                      </a>
                    </p>
                    <p className="muted small">{t.detail}</p>
                  </li>
                );
              })}
            </ul>
          )}
        </div>
      )}
    </div>
  );
}
