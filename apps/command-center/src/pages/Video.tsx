import { useCallback, useState } from "react";
import { trackDownload } from "../lib/downloads";
import { Captions, Clapperboard, Copy, Download, FolderOpen, Image, Scissors, ShieldCheck, Smartphone } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { formatDateTime } from "../lib/format";
import { usePolled } from "../lib/hooks";
import type { SubtitleResult, VideoResult } from "../lib/types";

type Feedback = { ok: boolean; text: string } | null;

const fileName = (path: string) => path.split("/").pop() ?? path;

/** Installatie-uitleg voor FFmpeg per besturingssysteem (B52). */
export function ffmpegHint(ua = typeof navigator === "undefined" ? "" : navigator.userAgent): string {
  if (/Windows/i.test(ua)) return "Op Windows: open PowerShell, typ winget install Gyan.FFmpeg en start ARNET daarna opnieuw.";
  if (/Mac OS X|Macintosh/i.test(ua)) return "Op de Mac: installeer Homebrew (brew.sh) en typ in Terminal brew install ffmpeg.";
  return "Op Linux: sudo apt install ffmpeg (in ARNET OS zit het standaard).";
}
const seconds = (s: number) => `${Math.round(s)} seconden`;

function Result({ results, onOpen }: { results: VideoResult[]; onOpen: (path: string) => void }) {
  const [copied, setCopied] = useState(false);
  const caption = results[0]?.caption;
  return (
    <div className="card">
      <h3>Klaar</h3>
      <ul className="steps">
        {results.map((r) => (
          <li key={r.path}>
            <button className="link" onClick={() => onOpen(r.path)}>
              {fileName(r.path)}
            </button>{" "}
            <span className="muted">
              · {seconds(r.seconds)}
              {r.detail && ` · ${r.detail}`}
            </span>
          </li>
        ))}
      </ul>
      {caption && (
        <>
          <label className="field">
            <span>Tekst bij de video</span>
            <textarea aria-label="Tekst bij de video" rows={6} readOnly value={caption} />
          </label>
          <button
            className="btn ghost small"
            onClick={() => {
              navigator.clipboard
                .writeText(caption)
                .then(() => setCopied(true))
                .catch(() => setCopied(false));
            }}
          >
            <Copy size={14} aria-hidden /> {copied ? "Gekopieerd" : "Kopiëren"}
          </button>
        </>
      )}
      <p className="muted">Bijwerken kan in Kdenlive. Plaatsen doe je zelf; de agent uploadt niets.</p>
    </div>
  );
}

function Subtitles({ onMade }: { onMade: () => void }) {
  const { backend, settings, reloadSettings } = useApp();
  const status = usePolled(useCallback(() => backend.subtitlesStatus(), [backend]), 2000);
  const [burn, setBurn] = useState(true);
  const [busy, setBusy] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [result, setResult] = useState<SubtitleResult | null>(null);
  const s = status.data;
  const chosen = s?.models.find((m) => m.id === s.chosen);

  const act = async (label: string, f: () => Promise<void>) => {
    setBusy(label);
    setError(null);
    try {
      await f();
    } catch (e) {
      setError(errorText(e));
    } finally {
      setBusy(null);
      await status.reload();
    }
  };

  const choose = (id: "base" | "small" | "turbo") =>
    act("opslaan", async () => {
      if (!settings) return;
      await backend.patchSettings({ revision: settings.revision ?? "", subtitle_model: id });
      await reloadSettings();
    });

  const make = () =>
    act("ondertitels maken", async () => {
      const path = await backend.videoPickFile();
      if (!path) return;
      setResult(await backend.subtitlesMake(path, burn));
      onMade();
    });

  return (
    <div className="card">
      <h3>
        <Captions size={16} aria-hidden className="inline-icon" /> Ondertitels (Nederlands)
      </h3>
      <p className="muted">
        whisper.cpp luistert naar je video op deze pc en schrijft ondertitels. De video gaat nergens heen; alleen het taalmodel
        wordt één keer gedownload.
      </p>
      {s && !s.program && <p className="error-text">Het ondertitelprogramma ontbreekt — werk ARNET OS bij.</p>}
      <div className="stack">
        {s?.models.map((m) => (
          <label key={m.id} className="row">
            <input type="radio" name="taalmodel" aria-label={m.label} checked={s.chosen === m.id} onChange={() => choose(m.id)} />
            <span>
              {m.label} ·{" "}
              {m.installed ? (
                <span className="ok-text">gedownload</span>
              ) : m.downloading !== null ? (
                <span>downloaden… {Math.floor((m.downloading * 100) / m.size)}%</span>
              ) : (
                <button className="btn ghost small" disabled={!!busy} onClick={() => act("downloaden", () => trackDownload(`ondertitels-${m.id}`, `Ondertitelmodel ${m.label}`, "video", () => backend.subtitlesDownload(m.id)))}>
                  <Download size={14} aria-hidden /> Downloaden
                </button>
              )}
            </span>
          </label>
        ))}
      </div>
      <label className="row">
        <input type="checkbox" checked={burn} onChange={(e) => setBurn(e.target.checked)} />
        <span>Ook een video maken met de ondertitels in beeld</span>
      </label>
      <button className="btn primary" disabled={!!busy || !chosen?.installed} onClick={make}>
        <Captions size={16} aria-hidden /> Video kiezen…
      </button>
      {busy === "ondertitels maken" && <p className="muted">Bezig met luisteren… ongeveer zo lang als de video (met het nauwkeurige model langer).</p>}
      {busy === "downloaden" && <p className="muted">Taalmodel downloaden en controleren…</p>}
      {error && <p className="error-text">{error}</p>}
      {result && (
        <div className="stack">
          <p className="ok-text">
            {result.cues} ondertitels gemaakt → {result.srt_path.split("/").pop()}
            {result.video && ` en ${result.video.path.split("/").pop()}`}
          </p>
          <label className="field">
            <span>Uitgeschreven tekst</span>
            <textarea aria-label="Uitgeschreven tekst" rows={4} readOnly value={result.text} />
          </label>
        </div>
      )}
    </div>
  );
}

export function Video() {
  const { backend, navigate } = useApp();
  const status = usePolled(useCallback(() => backend.videoStatus(), [backend]), 60000);
  const files = usePolled(useCallback(() => backend.videoList(), [backend]), 15000);
  const products = usePolled(useCallback(() => backend.shopifyProducts(), [backend]), 60000);
  const [product, setProduct] = useState("");
  const [busy, setBusy] = useState<string | null>(null);
  const [feedback, setFeedback] = useState<Feedback>(null);
  const [results, setResults] = useState<VideoResult[] | null>(null);
  const active = products.data?.filter((p) => p.status === "ACTIVE") ?? [];
  const chosen = product || active[0]?.id || "";

  const run = async (label: string, action: () => Promise<VideoResult | VideoResult[] | null>) => {
    setBusy(label);
    setFeedback(null);
    setResults(null);
    try {
      const r = await action();
      if (r) {
        setResults(Array.isArray(r) ? r : [r]);
        await files.reload();
      }
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    } finally {
      setBusy(null);
    }
  };

  /** Kies een video en verwerk hem; annuleren in de bestandskiezer doet niets. */
  const withFile = (label: string, action: (path: string) => Promise<VideoResult | VideoResult[]>) =>
    run(label, async () => {
      const path = await backend.videoPickFile();
      return path ? action(path) : null;
    });

  const open = (path: string | null) => backend.videoOpen(path).catch((e) => setFeedback({ ok: false, text: errorText(e) }));

  return (
    <div className="stack">
      <div className="row between">
        <p className="lead">
          <ShieldCheck size={16} aria-hidden className="inline-icon" /> De Video-agent maakt video's <strong>op deze pc</strong>{" "}
          met FFmpeg. Er wordt <strong>niets geüpload of geplaatst</strong>.
        </p>
        <button className="btn ghost" onClick={() => open(null)}>
          <FolderOpen size={16} aria-hidden /> Map openen
        </button>
      </div>

      {status.data && !status.data.ffmpeg && (
        <div className="card warning" role="note">
          FFmpeg ontbreekt. {ffmpegHint()}
        </div>
      )}
      {busy && (
        <p className="muted" role="status">
          Bezig: {busy}… Dit kan even duren (ongeveer zo lang als de video zelf).
        </p>
      )}
      {feedback && (
        <p className={feedback.ok ? "ok-text" : "error-text"} role="status">
          {feedback.text}
        </p>
      )}
      {results && <Result results={results} onOpen={open} />}

      <div className="grid three">
        <div className="card">
          <h3>
            <Image size={16} aria-hidden className="inline-icon" /> Productvideo
          </h3>
          <p className="muted">Staande video (9:16) uit de foto's van een product, met naam, prijs en een slotbeeld.</p>
          {active.length ? (
            <>
              <label className="field">
                <span>Product</span>
                <select aria-label="Product voor video" value={chosen} onChange={(e) => setProduct(e.target.value)}>
                  {active.map((p) => (
                    <option key={p.id} value={p.id}>
                      {p.title}
                    </option>
                  ))}
                </select>
              </label>
              <button className="btn primary" disabled={!!busy} onClick={() => run("productvideo maken", () => backend.videoProduct(chosen))}>
                <Clapperboard size={16} aria-hidden /> Productvideo maken
              </button>
            </>
          ) : (
            <p className="muted">
              Haal eerst je winkelgegevens op bij{" "}
              <button className="link" onClick={() => navigate("webshop")}>
                Webshop
              </button>
              .
            </p>
          )}
        </div>
        <div className="card">
          <h3>
            <Scissors size={16} aria-hidden className="inline-icon" /> Stiltes wegknippen
          </h3>
          <p className="muted">Kies een eigen opname. Pauzes van meer dan 0,6 seconde worden eruit geknipt.</p>
          <button className="btn ghost" disabled={!!busy} onClick={() => withFile("stiltes wegknippen", (p) => backend.videoRemoveSilences(p))}>
            <Scissors size={16} aria-hidden /> Video kiezen…
          </button>
        </div>
        <div className="card">
          <h3>
            <Smartphone size={16} aria-hidden className="inline-icon" /> Shorts maken
          </h3>
          <p className="muted">Een lange video wordt staand (9:16) in stukken van hooguit 60 seconden.</p>
          <button className="btn ghost" disabled={!!busy} onClick={() => withFile("shorts maken", (p) => backend.videoShorts(p))}>
            <Smartphone size={16} aria-hidden /> Video kiezen…
          </button>
        </div>
      </div>

      <Subtitles onMade={() => void files.reload()} />

      <section>
        <h2 className="section-title">Gemaakte video's</h2>
        {files.data?.length ? (
          <table className="log-table">
            <thead>
              <tr>
                <th>Bestand</th>
                <th>Gemaakt</th>
                <th>Grootte</th>
              </tr>
            </thead>
            <tbody>
              {files.data.map((f) => (
                <tr key={f.path}>
                  <td>
                    <button className="link" onClick={() => open(f.path)}>
                      {f.name}
                    </button>
                  </td>
                  <td className="nowrap">{formatDateTime(f.modified)}</td>
                  <td className="nowrap">{(f.size_bytes / 1_000_000).toFixed(1).replace(".", ",")} MB</td>
                </tr>
              ))}
            </tbody>
          </table>
        ) : (
          <p className="muted">Nog geen video's. Ze komen in {status.data?.folder ?? "Video's/ARNET"}.</p>
        )}
      </section>
    </div>
  );
}

