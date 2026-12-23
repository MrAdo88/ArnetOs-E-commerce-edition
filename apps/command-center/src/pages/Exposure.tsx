import { useCallback, useEffect, useState } from "react";
import {
  CheckCircle2,
  ClipboardCopy,
  Download,
  Film,
  Image as ImageIcon,
  Link2,
  Megaphone,
  Plus,
  RefreshCw,
  Rocket,
  Search,
  Send,
  Sparkles,
  Trash2,
  Wrench,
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
  const { backend, stop, onChange } = useApp();
  const [tab, setTab] = useState<TabId>("overview");
  const [campaigns, setCampaigns] = useState<ExposureCampaign[]>([]);
  const [selectedId, setSelectedId] = useState<number | null>(null);
  const [overview, setOverview] = useState<ExposureCampaignOverview | null>(null);
  const [tools, setTools] = useState<ExposureToolsReport | null>(null);
  const [busy, setBusy] = useState<string | null>(null);
  const [note, setNote] = useState<{ ok: boolean; text: string } | null>(null);

  // Nieuw/bewerk campagneformulier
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
  }, [loadCampaigns, loadTools]);

  useEffect(() => {
    void loadOverview(selectedId);
  }, [selectedId, loadOverview]);

  const toCents = (raw: string) => {
    const n = Number(raw.replace(",", "."));
    return Number.isFinite(n) && n >= 0 ? Math.round(n * 100) : 0;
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

  const handlePickFile = async (kind: "video" | "image") => {
    try {
      const picked = await backend.exposurePickMediaFile(kind);
      if (picked) {
        setAssetKind(kind);
        setAssetSource(picked);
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

  const copyText = (text: string, label: string) => {
    if (navigator.clipboard?.writeText) {
      void navigator.clipboard.writeText(text).then(
        () => setNote({ ok: true, text: `${label} gekopieerd naar klembord.` }),
        () => setNote({ ok: false, text: "Kon niet kopiëren naar klembord." }),
      );
    }
  };

  const blocked = !!stop?.active;

  return (
    <div className="stack" role="region" aria-label="Exposure">
      <p className="lead">
        Zet je promo-video, promo-afbeelding of websitelink om in maximaal bereik: vind clippers &amp; grote accounts,
        vraag automatisch tarieven op, plaats content op je eigen kanalen en voer een compleet Exposure-plan uit.
      </p>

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
          <div className="card">
            <div className="row" style={{ justifyContent: "space-between", alignItems: "center", flexWrap: "wrap", gap: 8 }}>
              <div>
                <h3>Jouw Exposure-campagnes</h3>
                <p className="muted small">
                  Kies een campagne of start direct een nieuwe met een promo-video, promo-afbeelding of websitelink.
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
                Nog geen Exposure-campagnes. Klik op <b>Nieuwe Exposure-campagne</b> om je eerste product, promo-video of
                websitelink toe te voegen.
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
              {/* KPI-kaarten */}
              <div className="grid" style={{ display: "grid", gridTemplateColumns: "repeat(auto-fit, minmax(160px, 1fr))", gap: 12 }}>
                <div className="card">
                  <span className="muted small">Promo-materiaal</span>
                  <strong style={{ fontSize: 22, display: "block" }}>{overview.counts.assets}</strong>
                </div>
                <div className="card">
                  <span className="muted small">Gevonden clippers/accounts</span>
                  <strong style={{ fontSize: 22, display: "block" }}>{overview.counts.prospects}</strong>
                </div>
                <div className="card">
                  <span className="muted small">Outreach verstuurd</span>
                  <strong style={{ fontSize: 22, display: "block" }}>{overview.counts.outreach_sent}</strong>
                </div>
                <div className="card">
                  <span className="muted small">Actieve deals</span>
                  <strong style={{ fontSize: 22, display: "block" }}>{overview.counts.deals_active}</strong>
                </div>
                <div className="card">
                  <span className="muted small">Eigen posts live</span>
                  <strong style={{ fontSize: 22, display: "block" }}>{overview.counts.publications_live}</strong>
                </div>
                <div className="card">
                  <span className="muted small">Resterend budget</span>
                  <strong style={{ fontSize: 22, display: "block" }}>{formatCents(overview.remaining_budget_cents)}</strong>
                </div>
              </div>

              {/* Campagne-details + UTM */}
              <div className="card stack">
                <div className="row" style={{ justifyContent: "space-between", alignItems: "center", flexWrap: "wrap", gap: 8 }}>
                  <div>
                    <h3>{overview.campaign.name}</h3>
                    <p className="muted small">
                      Product: {overview.campaign.product_name || "—"} · Niche: {overview.campaign.niche || "—"} · Dealmodel:{" "}
                      <b>{overview.campaign.preferred_deal_model}</b> · Status: <b>{overview.campaign.status}</b>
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
                  <div className="row" style={{ alignItems: "center", gap: 8, flexWrap: "wrap" }}>
                    <span className="small">
                      <b>Traceerbare UTM-link:</b> <code>{overview.campaign.utm_base_url}</code>
                    </span>
                    <button
                      className="btn ghost small"
                      onClick={() => copyText(overview.campaign.utm_base_url, "UTM-link")}
                    >
                      <ClipboardCopy size={14} aria-hidden /> Kopiëren
                    </button>
                  </div>
                )}
              </div>

              {/* Promo-materiaal toevoegen (video, afbeelding, link) */}
              <div className="card stack">
                <h3>Promo-materiaal (video, afbeelding of link)</h3>
                <form onSubmit={handleAddAsset} className="stack">
                  <div className="row" style={{ flexWrap: "wrap", gap: 8 }}>
                    <select value={assetKind} onChange={(e) => setAssetKind(e.target.value as ExposureAssetKind)}>
                      <option value="video">Promo-filmpje (video)</option>
                      <option value="image">Promo-afbeelding</option>
                      <option value="link">Website- of productlink</option>
                    </select>
                    <button
                      type="button"
                      className="btn small"
                      disabled={blocked}
                      onClick={() => void handlePickFile("video")}
                    >
                      <Film size={14} aria-hidden /> Kies video
                    </button>
                    <button
                      type="button"
                      className="btn small"
                      disabled={blocked}
                      onClick={() => void handlePickFile("image")}
                    >
                      <ImageIcon size={14} aria-hidden /> Kies afbeelding
                    </button>
                  </div>
                  <div className="grid" style={{ display: "grid", gridTemplateColumns: "repeat(auto-fit, minmax(220px, 1fr))", gap: 10 }}>
                    <input
                      required
                      value={assetSource}
                      onChange={(e) => setAssetSource(e.target.value)}
                      placeholder="Bestandspad of https://-link"
                    />
                    <input
                      value={assetTitle}
                      onChange={(e) => setAssetTitle(e.target.value)}
                      placeholder="Korte titel (bijv. Hook 1 — 15s demo)"
                    />
                    <input
                      value={assetTags}
                      onChange={(e) => setAssetTags(e.target.value)}
                      placeholder="Hashtags (bijv. #promo #product)"
                    />
                  </div>
                  <textarea
                    rows={2}
                    value={assetCaption}
                    onChange={(e) => setAssetCaption(e.target.value)}
                    placeholder="Optionele beschrijving / CTA voor eigen posts en clippers"
                  />
                  <div>
                    <button type="submit" className="btn primary small" disabled={blocked || busy === "asset"}>
                      <Plus size={14} aria-hidden /> Materiaal toevoegen
                    </button>
                  </div>
                </form>

                {overview.assets.length > 0 && (
                  <ul className="cm-list">
                    {overview.assets.map((a) => (
                      <li key={a.id} className="cm-item">
                        <div className="cm-item-head">
                          <b>
                            {a.kind === "video" ? "🎬" : a.kind === "image" ? "🖼️" : "🔗"} {a.title || a.source_path_or_url}
                          </b>
                          <button
                            className="btn ghost small"
                            disabled={blocked || busy !== null}
                            onClick={() => void handleDeleteAsset(a.id)}
                          >
                            <Trash2 size={13} aria-hidden />
                          </button>
                        </div>
                        <p className="muted small">
                          <code>{a.source_path_or_url}</code>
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
                <div className="row" style={{ justifyContent: "space-between", alignItems: "center" }}>
                  <h3>Automatische Clipper Media-Kit &amp; Briefing</h3>
                  <button
                    className="btn ghost small"
                    onClick={() => copyText(overview.campaign.media_kit_markdown, "Media-Kit")}
                  >
                    <ClipboardCopy size={14} aria-hidden /> Kopiëren
                  </button>
                </div>
                <pre style={{ whiteSpace: "pre-wrap", fontSize: 13, margin: 0 }}>
                  {overview.campaign.media_kit_markdown}
                </pre>
              </div>
            </>
          )}
        </div>
      )}

      {/* TAB 2: Clippers & Accounts (Discovery — Fase 3 LIVE!) */}
      {tab === "discovery" && (
        <ExposureDiscoveryTab
          campaign={overview?.campaign ?? null}
          blocked={blocked}
          onNotify={setNote}
          onUpdated={() => {
            void loadOverview(selectedId);
            onChange();
          }}
          onJumpOutreach={() => setTab("outreach")}
        />
      )}

      {/* TAB 3: Outreach, Deals & Clip-Verificatie (Fase 3 LIVE!) */}
      {tab === "outreach" && (
        <ExposureOutreachTab
          campaign={overview?.campaign ?? null}
          blocked={blocked}
          onNotify={setNote}
          onUpdated={() => {
            void loadOverview(selectedId);
            onChange();
          }}
        />
      )}

      {/* TAB 4: Eigen Accounts & Content (Fase 4 LIVE!) */}
      {tab === "publish" && (
        <ExposurePublishTab
          campaign={overview?.campaign ?? null}
          blocked={blocked}
          onNotify={setNote}
          onUpdated={() => {
            void loadOverview(selectedId);
            onChange();
          }}
        />
      )}

      {/* TAB 5: Groot Exposure-Plan (Fase 5 LIVE!) */}
      {tab === "plan" && (
        <ExposurePlanTab
          campaign={overview?.campaign ?? null}
          blocked={blocked}
          onNotify={setNote}
          onUpdated={() => {
            void loadOverview(selectedId);
            onChange();
          }}
        />
      )}

      {/* TAB 6: Software & Tools (LIVE werkend vanuit Fase 1!) */}
      {tab === "tools" && (
        <div className="stack">
          <div className="card stack">
            <div className="row" style={{ justifyContent: "space-between", alignItems: "center", flexWrap: "wrap", gap: 8 }}>
              <div>
                <h3>Open-source Exposure-software</h3>
                <p className="muted small">
                  {tools
                    ? `${tools.ready_count} van ${tools.total_count} tools gereed · Python: ${
                        tools.python_found ? tools.python_version : "niet gevonden"
                      } · Docker: ${tools.docker_running ? "actief" : tools.docker_found ? "geïnstalleerd (staat uit)" : "niet gevonden"}`
                    : "Controleren…"}
                </p>
              </div>
              <div className="row" style={{ gap: 8 }}>
                <button className="btn small" disabled={busy !== null} onClick={() => void loadTools()}>
                  <RefreshCw size={14} aria-hidden /> Opnieuw controleren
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
                  const [label, cls] = TOOL_STATUS_BADGE[t.status] ?? [t.status, "off"];
                  return (
                    <li key={t.id} className="cm-item" aria-label={t.name}>
                      <div className="cm-item-head">
                        <b>
                          {t.status === "gereed" && <CheckCircle2 size={14} style={{ verticalAlign: -2, marginRight: 4 }} aria-hidden />}
                          {t.name} {t.version && <span className="muted small">({t.version})</span>}
                        </b>
                        <span className={`sw-st ${cls}`}>{label}</span>
                      </div>
                      <p className="small">{t.purpose}</p>
                      <p className="muted small">
                        Licentie: {t.license} · ~{t.approx_mb} MB · Bron:{" "}
                        <a href={t.github_url} target="_blank" rel="noreferrer">
                          <Link2 size={12} style={{ verticalAlign: -2 }} aria-hidden /> {t.github_url}
                        </a>
                      </p>
                      {t.detail && <p className="muted small">{t.detail}</p>}
                    </li>
                  );
                })}
              </ul>
            )}
          </div>
        </div>
      )}
    </div>
  );
}
