import { useCallback, useState } from "react";
import { Clapperboard, Copy, FolderOpen, Image, Scissors, ShieldCheck, Smartphone } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { formatDateTime } from "../lib/format";
import { usePolled } from "../lib/hooks";
import type { VideoResult } from "../lib/types";

type Feedback = { ok: boolean; text: string } | null;

const fileName = (path: string) => path.split("/").pop() ?? path;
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
          FFmpeg ontbreekt. Installeer het met <code>sudo apt install ffmpeg</code> (in ARNET OS zit het standaard).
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
