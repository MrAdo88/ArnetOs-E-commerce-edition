import { useCallback, useEffect, useState } from "react";
import { Download, ExternalLink, Mail, Plus, RefreshCw, Search, Send, Sparkles, Trash2, UserPlus, Wrench } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import type { ExposureCampaign, ExposurePlatform, ExposureProspect, ExposureProspectCategory } from "../lib/types";

const ALL_PLATFORMS: { id: ExposurePlatform; label: string }[] = [
  { id: "tiktok", label: "TikTok" },
  { id: "youtube", label: "YouTube" },
  { id: "instagram", label: "Instagram" },
  { id: "x", label: "X (Twitter)" },
  { id: "snapchat", label: "Snapchat" },
  { id: "reddit", label: "Reddit" },
];

const DISCOVERY_PRESETS: { label: string; platforms: ExposurePlatform[]; suffix: string }[] = [
  { label: "TikTok Clippers", platforms: ["tiktok"], suffix: "clips edits promo" },
  { label: "YouTube Shorts Pages", platforms: ["youtube"], suffix: "shorts clips highlights" },
  { label: "Instagram Reels Theme Pages", platforms: ["instagram"], suffix: "reels theme page daily" },
  { label: "X Promo Accounts", platforms: ["x"], suffix: "promo viral threads" },
  { label: "Reddit Niche Communities", platforms: ["reddit"], suffix: "" },
];

interface Props {
  campaign: ExposureCampaign | null;
  blocked: boolean;
  searxngReady?: boolean;
  onNotify: (msg: { ok: boolean; text: string }) => void;
  onUpdated: () => void;
  onJumpOutreach: () => void;
  onJumpTools?: () => void;
}

export function ExposureDiscoveryTab({
  campaign,
  blocked,
  searxngReady = false,
  onNotify,
  onUpdated,
  onJumpOutreach,
  onJumpTools,
}: Props) {
  const { backend } = useApp();
  const [prospects, setProspects] = useState<ExposureProspect[]>([]);
  const [selectedPlatforms, setSelectedPlatforms] = useState<ExposurePlatform[]>([
    "tiktok",
    "youtube",
    "instagram",
    "x",
    "snapchat",
    "reddit",
  ]);
  const [query, setQuery] = useState("");
  const [filterPlatform, setFilterPlatform] = useState("");
  const [filterStatus, setFilterStatus] = useState("");
  const [pickedIds, setPickedIds] = useState<number[]>([]);
  const [offerSummary, setOfferSummary] = useState("");
  const [outreachTone, setOutreachTone] = useState<"" | "dm_vlot" | "email_zakelijk" | "reddit_community">("");
  const [busy, setBusy] = useState<string | null>(null);

  // Handmatig account toevoegen
  const [showManual, setShowManual] = useState(false);
  const [mPlatform, setMPlatform] = useState<ExposurePlatform>("tiktok");
  const [mHandle, setMHandle] = useState("");
  const [mUrl, setMUrl] = useState("");
  const [mCategory, setMCategory] = useState<ExposureProspectCategory>("clipper");
  const [mContactChannel, setMContactChannel] = useState("email");
  const [mContactValue, setMContactValue] = useState("");

  const load = useCallback(async () => {
    if (!campaign) {
      setProspects([]);
      return;
    }
    try {
      setProspects(await backend.exposureListProspects(campaign.id, filterPlatform || null, filterStatus || null));
    } catch (e) {
      onNotify({ ok: false, text: errorText(e) });
    }
  }, [backend, campaign, filterPlatform, filterStatus, onNotify]);

  useEffect(() => {
    void load();
  }, [load]);

  if (!campaign) {
    return (
      <div className="card">
        <p className="muted">
          Maak eerst een Exposure-campagne aan onder <b>Overzicht &amp; Campagnes</b> om clippers en accounts te zoeken.
        </p>
      </div>
    );
  }

  const togglePlatform = (p: ExposurePlatform) => {
    setSelectedPlatforms((prev) => (prev.includes(p) ? prev.filter((x) => x !== p) : [...prev, p]));
  };

  const togglePick = (id: number) => {
    setPickedIds((prev) => (prev.includes(id) ? prev.filter((x) => x !== id) : [...prev, id]));
  };

  const runDiscovery = async (platforms: ExposurePlatform[], customQuery: string) => {
    setBusy("discover");
    try {
      const report = await backend.exposureDiscoverProspects({
        campaign_id: campaign.id,
        platforms,
        query: customQuery.trim() || campaign.niche || campaign.product_name || campaign.name,
        max_per_platform: 8,
      });
      await load();
      onUpdated();
      const warn = report.warnings.length ? ` Waarschuwingen: ${report.warnings.join(" · ")}` : "";
      onNotify({
        ok: true,
        text: `Discovery klaar: ${report.added} nieuwe accounts/clippers gevonden (${report.skipped_duplicates} al bekend). Bronnen: ${report.providers_used.join(", ") || "geen"}.${warn}`,
      });
    } catch (err) {
      onNotify({ ok: false, text: errorText(err) });
    } finally {
      setBusy(null);
    }
  };

  const handleDiscover = async (e: React.FormEvent) => {
    e.preventDefault();
    await runDiscovery(selectedPlatforms, query);
  };

  const handlePreset = (preset: (typeof DISCOVERY_PRESETS)[number]) => {
    const base = campaign.niche || campaign.product_name || campaign.name;
    const q = preset.suffix ? `${base} ${preset.suffix}`.trim() : base;
    setSelectedPlatforms(preset.platforms);
    setQuery(q);
    void runDiscovery(preset.platforms, q);
  };

  const handleAddManual = async (e: React.FormEvent) => {
    e.preventDefault();
    setBusy("manual");
    try {
      await backend.exposureAddProspect(campaign.id, {
        platform: mPlatform,
        handle: mHandle,
        profile_url: mUrl,
        category: mCategory,
        niche: campaign.niche,
        language: campaign.language,
        contact_channel: mContactChannel,
        contact_value: mContactValue,
      });
      setMHandle("");
      setMUrl("");
      setMContactValue("");
      setShowManual(false);
      await load();
      onUpdated();
      onNotify({ ok: true, text: "Clipper/account handmatig toegevoegd." });
    } catch (err) {
      onNotify({ ok: false, text: errorText(err) });
    } finally {
      setBusy(null);
    }
  };

  const handleBatchDraft = async () => {
    const ids = pickedIds.length > 0 ? pickedIds : prospects.filter((p) => p.status !== "opt_out").map((p) => p.id);
    if (ids.length === 0) {
      onNotify({ ok: false, text: "Selecteer eerst één of meer accounts (die niet op opt-out staan)." });
      return;
    }
    setBusy("draft");
    try {
      const res = await backend.exposureDraftBatchOutreach({
        campaign_id: campaign.id,
        prospect_ids: ids,
        deal_offer_summary: offerSummary,
        follow_up_after_days: 4,
        tone: outreachTone,
      });
      setPickedIds([]);
      await load();
      onUpdated();
      onNotify({
        ok: true,
        text: `${res.created} gepersonaliseerde tariefaanvragen klaargezet${res.skipped_opt_out > 0 ? ` (${res.skipped_opt_out} opt-out overgeslagen)` : ""}. Ga naar Outreach & Deals om te bekijken en goed te keuren.`,
      });
      onJumpOutreach();
    } catch (err) {
      onNotify({ ok: false, text: errorText(err) });
    } finally {
      setBusy(null);
    }
  };

  const handleExportCsv = async () => {
    try {
      const csv = await backend.exposureExportProspectsCsv(campaign.id);
      if (navigator.clipboard?.writeText) {
        await navigator.clipboard.writeText(csv);
        onNotify({ ok: true, text: "CSV-lijst gekopieerd naar klembord." });
      }
    } catch (err) {
      onNotify({ ok: false, text: errorText(err) });
    }
  };

  return (
    <div className="stack">
      {/* Tip als SearXNG nog uitstaat */}
      {!searxngReady && onJumpTools && (
        <div className="card row" style={{ justifyContent: "space-between", alignItems: "center", flexWrap: "wrap", gap: 8 }}>
          <span className="muted small">
            <b>Tip voor meer live zoekresultaten:</b> lokale <b>SearXNG</b> staat nog uit. Start SearXNG in 1 klik via
            Docker onder Software &amp; Tools voor gratis en privé zoeken over alle 6 platformen.
          </span>
          <button className="btn ghost small" onClick={onJumpTools}>
            <Wrench size={14} aria-hidden /> Naar Software &amp; Tools
          </button>
        </div>
      )}

      {/* Zoekpaneel + 1-Klik Presets */}
      <div className="card stack">
        <div>
          <h3>Stap 2 · Clippers, Grote Accounts &amp; Communities zoeken</h3>
          <p className="muted small">
            Kies een 1-klik zoek-preset of selecteer zelf platformen en een niche. Daarna zet je voor alle goede
            matches direct persoonlijke tariefaanvragen klaar.
          </p>
        </div>

        {/* 1-Klik Zoek-Presets */}
        <div className="row" style={{ flexWrap: "wrap", gap: 6, alignItems: "center" }}>
          <span className="muted small">
            <Sparkles size={13} aria-hidden /> Snel zoeken:
          </span>
          {DISCOVERY_PRESETS.map((pr) => (
            <button
              key={pr.label}
              type="button"
              className="btn ghost small"
              disabled={blocked || busy === "discover"}
              onClick={() => handlePreset(pr)}
            >
              {pr.label}
            </button>
          ))}
        </div>

        <form onSubmit={handleDiscover} className="stack">
          <div className="row" style={{ flexWrap: "wrap", gap: 6 }}>
            {ALL_PLATFORMS.map((p) => (
              <button
                key={p.id}
                type="button"
                className={`btn small${selectedPlatforms.includes(p.id) ? " primary" : " ghost"}`}
                onClick={() => togglePlatform(p.id)}
              >
                {p.label}
              </button>
            ))}
          </div>
          <div className="row" style={{ gap: 8, flexWrap: "wrap" }}>
            <input
              style={{ flex: 1, minWidth: 220 }}
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              placeholder={`Zoekterm of niche (standaard: ${campaign.niche || campaign.product_name || campaign.name})`}
            />
            <button type="submit" className="btn primary" disabled={blocked || busy === "discover"}>
              <Search size={15} aria-hidden /> {busy === "discover" ? "Zoeken…" : "Zoek clippers & accounts"}
            </button>
            <button type="button" className="btn small" disabled={blocked} onClick={() => setShowManual((v) => !v)}>
              <Plus size={14} aria-hidden /> Handmatig toevoegen
            </button>
          </div>
        </form>

        {showManual && (
          <form onSubmit={handleAddManual} className="stack" style={{ marginTop: 10 }}>
            <div className="grid" style={{ display: "grid", gridTemplateColumns: "repeat(auto-fit, minmax(180px, 1fr))", gap: 8 }}>
              <select value={mPlatform} onChange={(e) => setMPlatform(e.target.value as ExposurePlatform)}>
                {ALL_PLATFORMS.map((p) => (
                  <option key={p.id} value={p.id}>
                    {p.label}
                  </option>
                ))}
              </select>
              <input required value={mHandle} onChange={(e) => setMHandle(e.target.value)} placeholder="@handle of r/subreddit" />
              <input required value={mUrl} onChange={(e) => setMUrl(e.target.value)} placeholder="https://..." />
              <select value={mCategory} onChange={(e) => setMCategory(e.target.value as ExposureProspectCategory)}>
                <option value="clipper">Clipper</option>
                <option value="theme_page">Theme page</option>
                <option value="creator">Creator</option>
                <option value="pagina">Pagina</option>
                <option value="community">Community</option>
              </select>
              <select value={mContactChannel} onChange={(e) => setMContactChannel(e.target.value)}>
                <option value="email">E-mail</option>
                <option value="dm">DM</option>
                <option value="form">Contactformulier</option>
                <option value="modmail">Reddit Modmail</option>
                <option value="onbekend">Onbekend</option>
              </select>
              <input value={mContactValue} onChange={(e) => setMContactValue(e.target.value)} placeholder="E-mailadres of contactlink" />
            </div>
            <div>
              <button type="submit" className="btn primary small" disabled={blocked || busy === "manual"}>
                Account opslaan
              </button>
            </div>
          </form>
        )}
      </div>

      {/* Actiebalk + lijst */}
      <div className="card stack">
        <div className="row" style={{ justifyContent: "space-between", alignItems: "center", flexWrap: "wrap", gap: 8 }}>
          <div className="row" style={{ gap: 8, flexWrap: "wrap" }}>
            <select value={filterPlatform} onChange={(e) => setFilterPlatform(e.target.value)} aria-label="Filter op platform">
              <option value="">Alle platforms ({prospects.length})</option>
              {ALL_PLATFORMS.map((p) => (
                <option key={p.id} value={p.id}>
                  {p.label}
                </option>
              ))}
            </select>
            <select value={filterStatus} onChange={(e) => setFilterStatus(e.target.value)} aria-label="Filter op status">
              <option value="">Alle statussen</option>
              <option value="gevonden">Gevonden</option>
              <option value="geselecteerd">Geselecteerd</option>
              <option value="bericht_klaar">Bericht klaar</option>
              <option value="benaderd">Benaderd</option>
              <option value="tarief_bekend">Tarief bekend</option>
              <option value="akkoord">Akkoord</option>
              <option value="geverifieerd">Geverifieerd</option>
              <option value="opt_out">Opt-out</option>
            </select>
            <button className="btn ghost small" onClick={() => void handleExportCsv()}>
              <Download size={14} aria-hidden /> CSV kopiëren
            </button>
          </div>
          <div className="row" style={{ gap: 8, flexWrap: "wrap" }}>
            <select
              value={outreachTone}
              onChange={(e) => setOutreachTone(e.target.value as "" | "dm_vlot" | "email_zakelijk" | "reddit_community")}
              aria-label="Toon van tariefaanvraag"
            >
              <option value="">Toon: Automatisch per kanaal</option>
              <option value="dm_vlot">Toon: Vlot &amp; kort (TikTok/IG DM)</option>
              <option value="email_zakelijk">Toon: Zakelijk &amp; netjes (E-mail)</option>
              <option value="reddit_community">Toon: Community-vriendelijk (Reddit)</option>
            </select>
            <input
              value={offerSummary}
              onChange={(e) => setOfferSummary(e.target.value)}
              placeholder="Optioneel dealvoorstel (bijv. €2,50/1k views tot €250)"
              style={{ minWidth: 210 }}
            />
            <button
              className="btn primary small"
              disabled={blocked || busy === "draft" || prospects.length === 0}
              onClick={() => void handleBatchDraft()}
            >
              <Send size={14} aria-hidden />{" "}
              {pickedIds.length > 0
                ? `Maak tariefaanvragen (${pickedIds.length})`
                : `Maak tariefaanvragen (alle ${prospects.filter((p) => p.status !== "opt_out").length})`}
            </button>
          </div>
        </div>

        {prospects.length === 0 ? (
          <p className="muted small">
            Nog geen clippers of accounts gevonden voor deze campagne. Klik op één van de <b>Snel zoeken</b>-presets of
            op <b>Zoek clippers &amp; accounts</b> om te starten.
          </p>
        ) : (
          <ul className="cm-list">
            {prospects.map((p) => (
              <li key={p.id} className="cm-item">
                <div className="cm-item-head">
                  <label className="row" style={{ gap: 8, alignItems: "center" }}>
                    <input
                      type="checkbox"
                      checked={pickedIds.includes(p.id)}
                      disabled={p.status === "opt_out"}
                      onChange={() => togglePick(p.id)}
                    />
                    <b>
                      [{p.platform.toUpperCase()}] {p.handle}
                    </b>
                    <span className="muted small">
                      ({p.category} · score {p.relevance_score}/100)
                    </span>
                  </label>
                  <span className={`sw-st ${p.status === "opt_out" ? "off" : p.status === "geverifieerd" || p.status === "akkoord" ? "ok" : "via"}`}>
                    {p.status}
                  </span>
                </div>
                <p className="muted small">
                  Bereik: {p.followers !== null ? `${p.followers.toLocaleString("nl-NL")} volgers` : "volgers onbekend"} ·{" "}
                  {p.avg_views !== null ? `${p.avg_views.toLocaleString("nl-NL")} gem. views` : "views onbekend"} · Contact:{" "}
                  <b>{p.contact_channel}</b> ({p.contact_value || "onbekend"})
                  {p.subreddit_rules_ok === false && " · ⚠️ Let op: subreddit beperkt zelfpromotie"}
                </p>
                {p.reason && <p className="muted small">Waarom passend: {p.reason}</p>}
                <div className="row" style={{ gap: 6, flexWrap: "wrap", marginTop: 4 }}>
                  {p.profile_url && (
                    <button
                      className="btn ghost small"
                      onClick={() => void backend.openLink(p.profile_url)}
                    >
                      <ExternalLink size={13} aria-hidden /> Open profiel
                    </button>
                  )}
                  <button
                    className="btn ghost small"
                    disabled={blocked || busy !== null}
                    onClick={async () => {
                      setBusy(`enrich-${p.id}`);
                      try {
                        await backend.exposureEnrichProspect(p.id);
                        await load();
                        onNotify({ ok: true, text: `${p.handle} verrijkt via yt-dlp.` });
                      } catch (e) {
                        onNotify({ ok: false, text: errorText(e) });
                      } finally {
                        setBusy(null);
                      }
                    }}
                  >
                    <RefreshCw size={13} aria-hidden /> Verrijk (yt-dlp)
                  </button>
                  <button
                    className="btn ghost small"
                    disabled={blocked || busy !== null || p.relation_id !== null}
                    onClick={async () => {
                      setBusy(`rel-${p.id}`);
                      try {
                        await backend.exposureSyncProspectRelation(p.id);
                        await load();
                        onNotify({ ok: true, text: `${p.handle} toegevoegd aan Relaties.` });
                      } catch (e) {
                        onNotify({ ok: false, text: errorText(e) });
                      } finally {
                        setBusy(null);
                      }
                    }}
                  >
                    <UserPlus size={13} aria-hidden /> {p.relation_id ? "In Relaties ✓" : "Zet in Relaties"}
                  </button>
                  {p.status !== "opt_out" && (
                    <button
                      className="btn ghost small"
                      disabled={blocked || busy !== null}
                      onClick={async () => {
                        await backend.exposureUpdateProspectStatus(p.id, "opt_out");
                        await load();
                        onNotify({ ok: true, text: `${p.handle} op opt-out gezet (wordt nooit meer benaderd).` });
                      }}
                    >
                      <Mail size={13} aria-hidden /> Opt-out
                    </button>
                  )}
                  <button
                    className="btn ghost small"
                    disabled={blocked || busy !== null}
                    onClick={async () => {
                      await backend.exposureDeleteProspect(p.id);
                      await load();
                      onUpdated();
                    }}
                  >
                    <Trash2 size={13} aria-hidden />
                  </button>
                </div>
              </li>
            ))}
          </ul>
        )}
      </div>
    </div>
  );
}
