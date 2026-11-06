import { useCallback, useState } from "react";
import { FileText, FolderOpen, Image, Music, Video } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { formatDateTime } from "../lib/format";
import { usePolled } from "../lib/hooks";
import type { FileEntry } from "../lib/types";

function iconFor(name: string) {
  const ext = name.split(".").pop()?.toLowerCase() ?? "";
  if (["png", "jpg", "jpeg", "webp", "gif"].includes(ext)) return Image;
  if (["mp4", "mov", "webm", "mkv"].includes(ext)) return Video;
  if (["wav", "mp3", "ogg", "m4a"].includes(ext)) return Music;
  return FileText;
}

function size(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${Math.round(bytes / 1024)} kB`;
  return `${(bytes / 1024 / 1024).toFixed(1).replace(".", ",")} MB`;
}

/** Bestanden (B92): wat ARNET maakte en bewaarde in Documenten/ARNET. Alleen lezen en openen. */
export function Files() {
  const { backend } = useApp();
  const list = usePolled(useCallback(() => backend.filesList(), [backend]), 30000);
  const [error, setError] = useState<string | null>(null);
  const open = async (f: FileEntry | null) => {
    setError(null);
    try {
      await backend.filesOpen(f?.path ?? null);
    } catch (e) {
      setError(errorText(e));
    }
  };
  const d = list.data;
  return (
    <div className="stack">
      <p className="lead">Alles wat ARNET voor je maakte en bewaarde: facturen, exports, voice-overs en beelden. Ze staan op deze computer in de map {d?.root ?? "Documenten/ARNET"}.</p>
      <div className="row">
        <button className="btn primary" onClick={() => void open(null)}>
          <FolderOpen size={16} aria-hidden /> Map openen
        </button>
      </div>
      {error && (
        <p className="error-text" role="alert">
          {error}
        </p>
      )}
      {list.error && <div className="error-banner">{list.error}</div>}
      {d && d.files.length === 0 && (
        <div className="card empty">{d.exists ? "De map is nog leeg." : "Nog geen bestanden: zodra ARNET iets bewaart (bijv. een factuur als PDF), staat het hier."}</div>
      )}
      {d && d.files.length > 0 && (
        <table className="log-table" aria-label="Bestanden">
          <thead>
            <tr>
              <th>Naam</th>
              <th>Map</th>
              <th>Grootte</th>
              <th>Gewijzigd</th>
            </tr>
          </thead>
          <tbody>
            {d.files.map((f) => {
              const Icon = iconFor(f.name);
              return (
                <tr key={f.path}>
                  <td>
                    <button className="link file-link" onClick={() => void open(f)}>
                      <Icon size={16} aria-hidden /> {f.name}
                    </button>
                  </td>
                  <td>{f.folder || "—"}</td>
                  <td className="nowrap">{size(f.size)}</td>
                  <td className="nowrap">{f.modified ? formatDateTime(f.modified) : "onbekend"}</td>
                </tr>
              );
            })}
          </tbody>
        </table>
      )}
      {d?.more && <p className="muted">Alleen de nieuwste 200 bestanden staan hier; de rest vind je via "Map openen".</p>}
    </div>
  );
}
