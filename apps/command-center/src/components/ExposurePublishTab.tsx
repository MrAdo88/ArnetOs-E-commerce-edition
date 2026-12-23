import { useCallback, useEffect, useState } from "react";
import { Download, Film, Plus, Send, Sparkles, Trash2 } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import type {
  ExposureCampaign,
  ExposureOwnChannelStatus,
  ExposureOwnPlatform,
  ExposurePublication,
} from "../lib/types";

const OWN_PLATFORMS: { id: ExposureOwnPlatform; label: string }[] = [
  { id: "tiktok", label: "TikTok" },
  { id: "instagram", label: "Instagram" },
  { id: "facebook", label: "Facebook" },
  { id: "youtube", label: "YouTube Shorts" },
  { id: "x", label: "X (Twitter)" },
  { id: "reddit", label: "Reddit" },
  { id: "snapchat", label: "Snapchat" },
];

interface Props {
  campaign: ExposureCampaign | null;
  blocked: boolean;
  onNotify: (msg: { ok: boolean; text: string }) => void;
  onUpdated: () => void;
}

export function ExposurePublishTab({ campaign, blocked, onNotify, onUpdated }: Props) {
  const { backend } = useApp();
  const [channels, setChannels] = useState<ExposureOwnChannelStatus[]>([]);
  const [pubs, setPubs] = useState<ExposurePublication[]>([]);
  const [extraNotes, setExtraNotes] = useState("");
  const [busy, setBusy] = useState<string | null>(null);

  // Eigen post aanmaken
  const [platform, setPlatform] = useState<ExposureOwnPlatform>("tiktok");
  const [title, setTitle] = useState("");
  const [description, setDescription] = useState("");
  const [tags, setTags] = useState("");
  const [scheduledAt, setScheduledAt] = useState("");

  // 9:16 Vertical Promo-Clip bouwer
  const [clipSrc, setClipSrc] = useState("");
  const [clipTitle, setClipTitle] = useState("");
  const [clipSecs, setClipSecs] = useState("30");
  const [clipCrop, setClipCrop] = useState<"center_crop" | "blur_pad">("center_crop");
  const [clipAutoEdit, setClipAutoEdit] = useState(true);

  const load = useCallback(async () => {
    try {
      const ch = await backend.exposureOwnChannels();
      setChannels(ch);
      if (campaign) {
        setPubs(await backend.exposureListPublications(campaign.id));
      } else {
        setPubs([]);
      }
    } catch (e) {
      onNotify({ ok: false, text: errorText(e) });
    }
  }, [backend, campaign, onNotify]);

  useEffect(() => {
    void load();
  }, [load]);

  if (!campaign) {
    return (
      <div className="card">
        <p className="muted">Maak eerst een Exposure-campagne aan onder <b>Overzicht &amp; Campagnes</b> om eigen posts en clips te maken.</p>
      </div>
    );
  }

  const handleGeneratePack = async () => {
    setBusy("pack");
    try {
      const created = await backend.exposureGenerateContentPack(campaign.id, extraNotes);
      setExtraNotes("");
      await load();
      onUpdated();
      onNotify({
        ok: true,
        text: `${created.length} kant-en-klare conceptposts gemaakt voor TikTok, Instagram, Facebook, YouTube, X, Reddit en Snapchat.`,
      });
    } catch (e) {
      onNotify({ ok: false, text: errorText(e) });
    } finally {
      setBusy(null);
    }
  };

  const handleBuildClip = async (e: React.FormEvent) => {
    e.preventDefault();
    setBusy("clip");
    try {
      const res = await backend.exposureBuildVerticalClip(campaign.id, {
        source_video_path: clipSrc,
        title: clipTitle,
        max_seconds: Math.max(5, Math.min(60, Number(clipSecs) || 30)),
        crop_mode: clipCrop,
        trim_silences_auto_editor: clipAutoEdit,
      });
      setClipSrc("");
      setClipTitle("");
      onUpdated();
      onNotify({ ok: true, text: `9:16 Promo-clip klaar: ${res.output_path} (${res.detail})` });
    } catch (err) {
      onNotify({ ok: false, text: errorText(err) });
    } finally {
      setBusy(null);
    }
  };

  const handleCreatePost = async (e: React.FormEvent) => {
    e.preventDefault();
    setBusy("post");
    try {
      await backend.exposureCreatePublication(campaign.id, {
        platform,
        title,
        description,
        hashtags: tags.split(/[\s,]+/).filter(Boolean),
        scheduled_at: scheduledAt.trim() || null,
      });
      setTitle("");
      setDescription("");
      setTags("");
      setScheduledAt("");
      await load();
      onUpdated();
      onNotify({ ok: true, text: `Conceptpost voor ${platform} opgeslagen.` });
    } catch (err) {
      onNotify({ ok: false, text: errorText(err) });
    } finally {
      setBusy(null);
    }
  };

  return (
    <div className="stack">
      {/* 1. Status van alle 7 eigen kanalen */}
      <div className="card stack">
        <h3>Jouw eigen social kanalen (7 platforms)</h3>
        <div className="grid" style={{ display: "grid", gridTemplateColumns: "repeat(auto-fit, minmax(220px, 1fr))", gap: 10 }}>
          {channels.map((ch) => (
            <div key={ch.platform} className="cm-item">
              <div className="cm-item-head">
                <b>{ch.label}</b>
                <span className={`sw-st ${ch.connected ? "ok" : ch.route === "handmatige_export" ? "via" : "off"}`}>
                  {ch.connected ? "Gekoppeld" : ch.route === "handmatige_export" ? "Exportpakket" : "Niet gekoppeld"}
                </span>
              </div>
              <p className="muted small">{ch.detail}</p>
            </div>
          ))}
        </div>
      </div>

      {/* 2. Zelfstandige Content-Fabriek */}
      <div className="card stack">
        <div className="row" style={{ alignItems: "center", gap: 8 }}>
          <Sparkles size={18} aria-hidden />
          <h3>Zelfstandige Content-Fabriek (7-platform pakket &amp; 9:16 Video-Clipper)</h3>
        </div>
        <div className="row" style={{ gap: 8, flexWrap: "wrap" }}>
          <input
            style={{ flex: 1, minWidth: 240 }}
            value={extraNotes}
            onChange={(e) => setExtraNotes(e.target.value)}
            placeholder="Optioneel: kernpunt, USP of korte video-samenvatting (nooit verzonnen prijzen)"
          />
          <button className="btn primary" disabled={blocked || busy === "pack"} onClick={() => void handleGeneratePack()}>
            <Sparkles size={14} aria-hidden />{" "}
            {busy === "pack" ? "Maken…" : "Maak 7-platform contentpakket"}
          </button>
        </div>

        <hr />

        <form onSubmit={handleBuildClip} className="stack">
          <div className="row" style={{ alignItems: "center", gap: 8, flexWrap: "wrap" }}>
            <Film size={16} aria-hidden />
            <b>9:16 Vertical Promo-Clip maken (FFmpeg + Auto-Editor)</b>
            <button
              type="button"
              className="btn small"
              disabled={blocked}
              onClick={async () => {
                const f = await backend.exposurePickMediaFile("video");
                if (f) setClipSrc(f);
              }}
            >
              Kies bronvideo
            </button>
          </div>
          <div className="grid" style={{ display: "grid", gridTemplateColumns: "repeat(auto-fit, minmax(180px, 1fr))", gap: 8 }}>
            <input required value={clipSrc} onChange={(e) => setClipSrc(e.target.value)} placeholder="Pad naar bronvideo (.mp4 / .mov)" />
            <input value={clipTitle} onChange={(e) => setClipTitle(e.target.value)} placeholder="Cliptitel (bijv. Hook 1)" />
            <input type="number" min={5} max={60} value={clipSecs} onChange={(e) => setClipSecs(e.target.value)} placeholder="Max. seconden (5-60)" />
            <select value={clipCrop} onChange={(e) => setClipCrop(e.target.value as "center_crop" | "blur_pad")}>
              <option value="center_crop">9:16 Center Crop (beeldvullend)</option>
              <option value="blur_pad">9:16 Blur Pad (hele breedte behouden)</option>
            </select>
          </div>
          <div className="row" style={{ gap: 12, alignItems: "center", flexWrap: "wrap" }}>
            <label className="row small" style={{ gap: 6, alignItems: "center" }}>
              <input type="checkbox" checked={clipAutoEdit} onChange={(e) => setClipAutoEdit(e.target.checked)} />
              Stiltes automatisch wegknippen met Auto-Editor
            </label>
            <button type="submit" className="btn primary small" disabled={blocked || busy === "clip"}>
              {busy === "clip" ? "Renderen…" : "9:16 Clip bouwen"}
            </button>
          </div>
        </form>
      </div>

      {/* 3. Handmatig post-concept toevoegen + lijst */}
      <div className="card stack">
        <h3>Eigen posts inplannen &amp; publiceren ({pubs.length})</h3>
        <form onSubmit={handleCreatePost} className="stack">
          <div className="grid" style={{ display: "grid", gridTemplateColumns: "repeat(auto-fit, minmax(180px, 1fr))", gap: 8 }}>
            <select value={platform} onChange={(e) => setPlatform(e.target.value as ExposureOwnPlatform)}>
              {OWN_PLATFORMS.map((p) => (
                <option key={p.id} value={p.id}>
                  {p.label}
                </option>
              ))}
            </select>
            <input value={title} onChange={(e) => setTitle(e.target.value)} placeholder="Titel / Hook" />
            <input value={tags} onChange={(e) => setTags(e.target.value)} placeholder="Hashtags (bijv. #promo #shorts)" />
            <input value={scheduledAt} onChange={(e) => setScheduledAt(e.target.value)} placeholder="Optioneel: 2026-12-22T18:00:00Z" />
          </div>
          <textarea
            required
            rows={2}
            value={description}
            onChange={(e) => setDescription(e.target.value)}
            placeholder="Beschrijving van je post (geen [haken] laten staan vóór publicatie)"
          />
          <div>
            <button type="submit" className="btn small" disabled={blocked || busy === "post"}>
              <Plus size={14} aria-hidden /> Conceptpost opslaan
            </button>
          </div>
        </form>

        {pubs.length > 0 && (
          <ul className="cm-list">
            {pubs.map((p) => (
              <li key={p.id} className="cm-item">
                <div className="cm-item-head">
                  <b>
                    [{p.platform.toUpperCase()}] {p.title || "(zonder titel)"}
                  </b>
                  <span className={`sw-st ${p.status === "geplaatst" || p.status === "gepland" ? "ok" : p.status === "mislukt" ? "off" : "via"}`}>
                    {p.status}
                  </span>
                </div>
                <p className="small" style={{ whiteSpace: "pre-wrap" }}>
                  {p.description}
                </p>
                <p className="muted small">
                  Route: {p.route}
                  {p.hashtags.length > 0 && ` · ${p.hashtags.join(" ")}`}
                  {p.utm_url && ` · UTM: ${p.utm_url}`}
                </p>
                <div className="row" style={{ gap: 6, flexWrap: "wrap", marginTop: 4 }}>
                  {p.status === "concept" && p.platform !== "snapchat" && (
                    <button
                      className="btn primary small"
                      disabled={blocked || busy !== null}
                      onClick={async () => {
                        setBusy(`pub-${p.id}`);
                        try {
                          await backend.exposureProposePublication(p.id);
                          await load();
                          onUpdated();
                          onNotify({ ok: true, text: `Post voor ${p.platform} aangeboden bij Goedkeuringen.` });
                        } catch (e) {
                          onNotify({ ok: false, text: errorText(e) });
                        } finally {
                          setBusy(null);
                        }
                      }}
                    >
                      <Send size={13} aria-hidden /> Aanbieden ter goedkeuring
                    </button>
                  )}
                  <button
                    className="btn ghost small"
                    disabled={blocked || busy !== null}
                    onClick={async () => {
                      const pack = await backend.exposureExportManualPack(p.id);
                      onNotify({ ok: true, text: `${pack.detail} (${pack.caption_file})` });
                    }}
                  >
                    <Download size={13} aria-hidden /> Exportpakket opslaan
                  </button>
                  <button
                    className="btn ghost small"
                    disabled={blocked || busy !== null}
                    onClick={async () => {
                      await backend.exposureDeletePublication(p.id);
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
