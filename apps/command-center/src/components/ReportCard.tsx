import { Fragment, useEffect, useState, type ReactNode } from "react";
import { createPortal } from "react-dom";
import { Check, Copy, ExternalLink, FileText, Maximize2, Save, X } from "lucide-react";
import type { Backend } from "../lib/api";
import { errorText } from "../lib/api";
import type { FileEntry } from "../lib/types";
import { linkify } from "./ChatLink";
import { CodeBlock } from "./CodeBlock";
import { TextCard, textKind } from "./PromptCard";
import { ChatPhoto, ChatPhotos, IMAGE_LINE_RE, imagesIn } from "./ChatPhoto";

/** Inline opmaak (**vet**, `code`, *cursief*, klikbare links) zonder HTML in te voegen. */
function renderInline(text: string): ReactNode[] {
  const tokens = text.split(/(!\[[^\]\n]{0,200}\]\(https?:\/\/[^\s)]+\)|\*\*[^*]+\*\*|`[^`]+`|\*[^*\n]+\*)/g);
  return tokens.map((part, i) => {
    // B418: een foto midden in een zin of opsomming.
    const img = part.startsWith("![") ? imagesIn(part)[0] : undefined;
    if (img) return <ChatPhoto key={i} url={img.url} alt={img.alt} />;
    if (part.startsWith("**") && part.endsWith("**") && part.length > 4) {
      return <strong key={i}>{linkify(part.slice(2, -2), `b${i}`)}</strong>;
    }
    if (part.startsWith("`") && part.endsWith("`") && part.length > 2) {
      return <code key={i} className="rt-inline-code">{part.slice(1, -1)}</code>;
    }
    if (part.startsWith("*") && part.endsWith("*") && part.length > 2 && !part.startsWith("**")) {
      return <em key={i}>{linkify(part.slice(1, -1), `e${i}`)}</em>;
    }
    return <Fragment key={i}>{linkify(part, `p${i}`)}</Fragment>;
  });
}

const BULLET_RE = /^\s*(?:[-•*]|\d+[.)])\s+/;
const ORDERED_RE = /^\s*\d+[.)]\s+/;
const HEADING_RE = /^(#{1,4})\s+(.+)$/;
const HR_RE = /^\s*(?:---+|\*\*\*+|___+)\s*$/;
const TABLE_SEP_RE = /^\s*\|?\s*:?-{3,}:?\s*(?:\|\s*:?-{3,}:?\s*)+\|?\s*$/;

function splitTableRow(line: string): string[] {
  return line
    .trim()
    .replace(/^\|/, "")
    .replace(/\|$/, "")
    .split("|")
    .map((c) => c.trim());
}

const SYSNOTE_RE = /^(?:Let op:|Note:\s*ARNET|\(Let op:|\(Nieuwe aanpak geleerd:|\(ARIA heeft de |\(Er loopt nu geen nieuwe|\(Het voorgestelde codevoorstel|\(De instelling bestaat wel|\(No new search or read)/i;

/** B574: herkent ARNET's eigen systeemnoten los van ARIA's eigen uitleg. */
export function isSystemNoteParagraph(text: string): boolean {
  return SYSNOTE_RE.test(text.trim());
}

/** B574: herkent een afsluitende vraag van ARIA aan de gebruiker (kort en eindigend op '?'). */
export function isAriaQuestionParagraph(text: string): boolean {
  const t = text.trim();
  return t.length >= 8 && t.length <= 320 && t.endsWith("?") && !SYSNOTE_RE.test(t);
}

/**
 * Veilige, overzichtelijke opmaak voor ARIA-antwoorden en rapporten:
 * koppen (#/##/###), alinea's, opsommingen (ook direct onder een kop), tabellen, codeblokken en scheidingslijnen.
 * Met `highlightRoles` (B574) krijgen vragen van ARIA en ARNET-systeemnoten een eigen rustige kleurrol.
 */
export function RichText({
  text,
  highlightRoles = false,
  assistantName = "ARIA",
}: {
  text: string;
  highlightRoles?: boolean;
  assistantName?: string;
}) {
  const lines = text.replace(/\r\n/g, "\n").split("\n");
  type Block =
    | { kind: "node"; node: ReactNode }
    | { kind: "para"; start: number; lines: string[]; plain: string; sysnote: boolean };
  const blocks: Block[] = [];
  let i = 0;

  while (i < lines.length) {
    const raw = lines[i];
    const trimmed = raw.trim();

    if (!trimmed) {
      i++;
      continue;
    }

    // Fenced code block (``` ... ```)
    if (trimmed.startsWith("```")) {
      const start = i;
      const lang = trimmed.slice(3).trim();
      i++;
      const codeLines: string[] = [];
      while (i < lines.length && !lines[i].trim().startsWith("```")) {
        codeLines.push(lines[i]);
        i++;
      }
      if (i < lines.length) i++;
      // B413: als codekaart (taal, Kopiëren, kleuren), zoals in andere AI-chats.
      // B415/B416: een prompt, e-mail of tekst om te versturen als eigen venster (Kopiëren, Bewerken; prompt ook Uitvoeren).
      const kind = textKind(lang);
      blocks.push({
        kind: "node",
        node: kind ? <TextCard key={`text-${start}`} text={codeLines.join("\n")} kind={kind} /> : <CodeBlock key={`code-${start}`} code={codeLines.join("\n")} lang={lang} />,
      });
      continue;
    }

    // B418: regels met alleen foto's (bijv. van een product): naast elkaar, als één galerij.
    if (IMAGE_LINE_RE.test(trimmed)) {
      const start = i;
      const images: { alt: string; url: string }[] = [];
      while (i < lines.length && IMAGE_LINE_RE.test(lines[i].trim())) {
        images.push(...imagesIn(lines[i]));
        i++;
      }
      blocks.push({ kind: "node", node: <ChatPhotos key={`img-${start}`} images={images} /> });
      continue;
    }

    // Scheidingslijn
    if (HR_RE.test(trimmed)) {
      blocks.push({ kind: "node", node: <hr key={`hr-${i}`} className="rt-hr" /> });
      i++;
      continue;
    }

    // Kop (#, ##, ###, ####)
    const hm = HEADING_RE.exec(trimmed);
    if (hm) {
      const level = hm[1].length;
      blocks.push({
        kind: "node",
        node: (
          <div key={`h-${i}`} className={`rt-h rt-h${level}`} role="heading" aria-level={Math.min(6, level + 2)}>
            {renderInline(hm[2].trim())}
          </div>
        ),
      });
      i++;
      continue;
    }

    // Markdown-tabel (kopregel + |---|---| + rijen)
    if (trimmed.includes("|") && i + 1 < lines.length && TABLE_SEP_RE.test(lines[i + 1])) {
      const start = i;
      const headers = splitTableRow(lines[i]);
      i += 2;
      const rows: string[][] = [];
      while (i < lines.length && lines[i].trim().includes("|") && !HEADING_RE.test(lines[i].trim())) {
        rows.push(splitTableRow(lines[i]));
        i++;
      }
      blocks.push({
        kind: "node",
        node: (
          <div key={`tbl-${start}`} className="rt-table-wrap">
            <table className="rt-table">
              <thead>
                <tr>
                  {headers.map((h, ci) => (
                    <th key={ci}>{renderInline(h)}</th>
                  ))}
                </tr>
              </thead>
              <tbody>
                {rows.map((r, ri) => (
                  <tr key={ri}>
                    {headers.map((_, ci) => (
                      <td key={ci}>{renderInline(r[ci] ?? "")}</td>
                    ))}
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        ),
      });
      continue;
    }

    // Opsomming (-, *, •, 1.)
    if (BULLET_RE.test(raw)) {
      const start = i;
      const ordered = ORDERED_RE.test(raw);
      const items: string[] = [];
      while (i < lines.length && BULLET_RE.test(lines[i]) && ORDERED_RE.test(lines[i]) === ordered) {
        items.push(lines[i].replace(BULLET_RE, ""));
        i++;
      }
      const listItems = items.map((item, idx) => <li key={idx}>{renderInline(item)}</li>);
      blocks.push({ kind: "node", node: ordered ? <ol key={`ol-${start}`}>{listItems}</ol> : <ul key={`ul-${start}`}>{listItems}</ul> });
      continue;
    }

    // Gewone alinea (stopt bij lege regel, kop, lijst, codeblok, scheidingslijn of tabel)
    const start = i;
    const para: string[] = [];
    while (i < lines.length) {
      const cur = lines[i];
      const curT = cur.trim();
      if (!curT || curT.startsWith("```") || HR_RE.test(curT) || HEADING_RE.test(curT) || BULLET_RE.test(cur)) break;
      if (curT.includes("|") && i + 1 < lines.length && TABLE_SEP_RE.test(lines[i + 1])) break;
      para.push(cur);
      i++;
    }
    const plain = para.join(" ").trim();
    blocks.push({ kind: "para", start, lines: para, plain, sysnote: highlightRoles && isSystemNoteParagraph(plain) });
  }

  // Laatste niet-systeemnoot-blok bepalen: als dat een korte vraag aan de gebruiker is, lichten we hem uit (B574).
  let questionIdx = -1;
  if (highlightRoles) {
    for (let idx = blocks.length - 1; idx >= 0; idx--) {
      const b = blocks[idx];
      if (b.kind === "para" && b.sysnote) continue;
      if (b.kind === "para" && isAriaQuestionParagraph(b.plain)) {
        questionIdx = idx;
      }
      break;
    }
  }

  return (
    <>
      {blocks.map((b, idx) => {
        if (b.kind === "node") return b.node;
        const content = (
          <p key={`p-${b.start}`}>
            {b.lines.map((l, j) => (
              <Fragment key={j}>
                {j > 0 && <br />}
                {renderInline(l)}
              </Fragment>
            ))}
          </p>
        );
        if (b.sysnote) {
          return (
            <div key={`sn-${b.start}`} className="rt-sysnote" role="note">
              {content}
            </div>
          );
        }
        if (idx === questionIdx) {
          return (
            <div key={`q-${b.start}`} className="rt-question" role="note" aria-label={`Vraag van ${assistantName}`}>
              <span className="rt-question-label">Vraag van {assistantName}</span>
              {content}
            </div>
          );
        }
        return content;
      })}
    </>
  );
}

/** Haalt een schone titel uit een rapport/document (eerste Markdown-kop of eerste korte regel). */
export function extractReportTitle(body: string, fallback = "Rapport van ARIA"): string {
  const lines = body.replace(/\r\n/g, "\n").split("\n").map((l) => l.trim()).filter(Boolean);
  for (const line of lines.slice(0, 4)) {
    const hm = HEADING_RE.exec(line);
    if (hm) return hm[2].replace(/\*\*/g, "").trim().slice(0, 80);
  }
  if (lines[0]) {
    const plain = lines[0].replace(/^[-•*]\s+/, "").replace(/\*\*/g, "").trim();
    if (plain.length <= 72) return plain;
    return `${plain.slice(0, 68).trim()}…`;
  }
  return fallback;
}

/** Eerste paar leesbare regels als voorvertoning op de rapportkaart. */
export function reportPreview(body: string, maxChars = 210): string {
  const lines = body
    .replace(/\r\n/g, "\n")
    .split("\n")
    .map((l) => l.trim())
    .filter((l) => l && !HR_RE.test(l) && !TABLE_SEP_RE.test(l) && !l.startsWith("```"));
  // Sla een losse eerste # kop over als die al de titel van de kaart is.
  const start = lines.length > 1 && HEADING_RE.test(lines[0]) ? 1 : 0;
  const plain = lines
    .slice(start, start + 4)
    .map((l) => l.replace(/^#{1,4}\s+/, "").replace(/\*\*/g, "").replace(/`/g, ""))
    .join(" · ");
  return plain.length > maxChars ? `${plain.slice(0, maxChars).trim()}…` : plain;
}

/** Heeft ARIA zelf direct een gestructureerd rapport/document geschreven (zonder aparte specialist-kaart)? */
export function isStructuredReport(text: string): boolean {
  // B415/B416: een prompt, e-mail of bericht in een eigen venster maakt een antwoord nog geen rapport.
  const clean = text.replace(/```[ \t]*(?:prompt|e-?mail|mail|tekst|bericht|message)[ \t]*\n[\s\S]*?(?:\n[ \t]*```|$)/gi, "").trim();
  if (clean.length < 360) return false;
  const hasHeading = /^#{1,4}\s+\S/m.test(clean);
  const hasTable = /^\s*\|.+\|\s*\n\s*\|?\s*:?-{3,}/m.test(clean);
  const blocks = clean.split(/\n{2,}/).filter((b) => b.trim().length > 0).length;
  return hasHeading || hasTable || (clean.length >= 650 && blocks >= 3);
}

function wordCount(text: string): number {
  const m = text.trim().match(/\S+/g);
  return m ? m.length : 0;
}

/** Groot, overzichtelijk leesvenster voor een rapport of document (buiten de smalle rechterbalk). */
export function ReportReaderModal({
  title,
  subtitle,
  content,
  backend,
  saved,
  onSaved,
  onClose,
}: {
  title: string;
  subtitle?: string;
  content: string;
  backend?: Backend;
  saved?: FileEntry | null;
  onSaved?: (entry: FileEntry) => void;
  onClose: () => void;
}) {
  const [copied, setCopied] = useState(false);
  const [saving, setSaving] = useState(false);
  const [localSaved, setLocalSaved] = useState<FileEntry | null>(saved ?? null);
  const [note, setNote] = useState<string | null>(null);
  const file = saved ?? localSaved;

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onClose]);

  const copy = async () => {
    try {
      await navigator.clipboard?.writeText(content);
      setCopied(true);
      setTimeout(() => setCopied(false), 1800);
    } catch {
      setNote("Kopiëren lukte niet in dit venster");
    }
  };

  const save = async () => {
    if (!backend || saving) return;
    setSaving(true);
    setNote(null);
    try {
      const entry = await backend.filesSaveReport(title, content);
      setLocalSaved(entry);
      onSaved?.(entry);
      setNote(`Opgeslagen in Documenten/ARNET/${entry.folder}/${entry.name}`);
    } catch (e) {
      setNote(errorText(e));
    } finally {
      setSaving(false);
    }
  };

  const openSaved = async () => {
    if (!backend || !file) return;
    setNote(null);
    try {
      await backend.filesOpen(file.path);
    } catch (e) {
      setNote(errorText(e));
    }
  };

  const modal = (
    <div className="report-modal-backdrop" role="presentation" onClick={onClose}>
      <div
        className="report-modal"
        role="dialog"
        aria-modal="true"
        aria-label={title}
        onClick={(e) => e.stopPropagation()}
      >
        <header className="report-modal-head">
          <div className="report-modal-title">
            <span className="report-icon" aria-hidden>
              <FileText size={18} />
            </span>
            <div>
              <h2>{title}</h2>
              <small className="muted">
                {subtitle ? `${subtitle} · ` : ""}
                {wordCount(content)} woorden
              </small>
            </div>
          </div>
          <div className="report-modal-actions">
            <button type="button" className="btn ghost small" onClick={() => void copy()}>
              {copied ? <Check size={14} aria-hidden /> : <Copy size={14} aria-hidden />}
              {copied ? "Gekopieerd" : "Kopiëren"}
            </button>
            {backend && !file && (
              <button type="button" className="btn primary small" disabled={saving} onClick={() => void save()}>
                <Save size={14} aria-hidden />
                {saving ? "Opslaan…" : "Opslaan in Bestanden"}
              </button>
            )}
            {backend && file && (
              <button type="button" className="btn primary small" onClick={() => void openSaved()}>
                <ExternalLink size={14} aria-hidden />
                Open bestand
              </button>
            )}
            <button type="button" className="icon-btn small" onClick={onClose} aria-label="Sluiten">
              <X size={16} aria-hidden />
            </button>
          </div>
        </header>
        {note && (
          <div className="report-modal-note small-text" role="status">
            {note}
          </div>
        )}
        <div className="report-modal-body">
          <RichText text={content} />
        </div>
      </div>
    </div>
  );

  return typeof document !== "undefined" ? createPortal(modal, document.body) : modal;
}

/**
 * Herkenbare Rapport-/Documentkaart in de ARIA-chat: direct zichtbaar wanneer ARIA of een specialist
 * een document, rapport of volledige uitwerking klaar heeft gemaakt.
 */
export function ReportCard({
  title,
  author,
  content,
  backend,
  onOpenFiles,
}: {
  title: string;
  author?: string;
  content: string;
  backend?: Backend;
  onOpenFiles?: () => void;
}) {
  const [readerOpen, setReaderOpen] = useState(false);
  const [copied, setCopied] = useState(false);
  const [saving, setSaving] = useState(false);
  const [saved, setSaved] = useState<FileEntry | null>(null);
  const [note, setNote] = useState<string | null>(null);

  const words = wordCount(content);
  const preview = reportPreview(content);

  const copy = async () => {
    try {
      await navigator.clipboard?.writeText(content);
      setCopied(true);
      setTimeout(() => setCopied(false), 1800);
    } catch {
      setNote("Kopiëren lukte niet");
    }
  };

  const save = async () => {
    if (!backend || saving) return;
    setSaving(true);
    setNote(null);
    try {
      const entry = await backend.filesSaveReport(title, content);
      setSaved(entry);
      setNote(`Opgeslagen: ${entry.folder}/${entry.name}`);
    } catch (e) {
      setNote(errorText(e));
    } finally {
      setSaving(false);
    }
  };

  const openSaved = async () => {
    if (!backend || !saved) return;
    setNote(null);
    try {
      await backend.filesOpen(saved.path);
    } catch (e) {
      setNote(errorText(e));
    }
  };

  return (
    <section className="report-card" aria-label={`Document klaar: ${title}`}>
      <div className="report-card-head">
        <span className="report-icon" aria-hidden>
          <FileText size={16} />
        </span>
        <div className="report-card-meta">
          <div className="report-card-kicker">
            <span className="badge ok">Rapport klaar</span>
            {author && <span className="muted small-text">{author}</span>}
            <span className="muted small-text">· {words} woorden</span>
          </div>
          <strong className="report-card-title">{title}</strong>
        </div>
      </div>

      {preview && <p className="report-card-preview">{preview}</p>}

      <div className="report-card-actions">
        <button type="button" className="btn primary small" onClick={() => setReaderOpen(true)}>
          <Maximize2 size={13} aria-hidden /> Lezen
        </button>
        {backend && !saved && (
          <button type="button" className="btn small" disabled={saving} onClick={() => void save()}>
            <Save size={13} aria-hidden /> {saving ? "Opslaan…" : "Opslaan"}
          </button>
        )}
        {backend && saved && (
          <button type="button" className="btn small" onClick={() => void openSaved()}>
            <ExternalLink size={13} aria-hidden /> Open bestand
          </button>
        )}
        <button type="button" className="btn ghost small" onClick={() => void copy()}>
          {copied ? <Check size={13} aria-hidden /> : <Copy size={13} aria-hidden />}
          {copied ? "Gekopieerd" : "Kopiëren"}
        </button>
      </div>

      <details className="chat-full">
        <summary>Volledig resultaat{author ? ` · ${author}` : ""}</summary>
        <div className="report-card-inline">
          <RichText text={content} />
        </div>
      </details>

      {note && (
        <div className="report-card-note small-text" role="status">
          <span>{note}</span>
          {saved && onOpenFiles && (
            <button type="button" className="link" onClick={onOpenFiles}>
              Bekijk bij Bestanden
            </button>
          )}
        </div>
      )}

      {readerOpen && (
        <ReportReaderModal
          title={title}
          subtitle={author ? `Gemaakt door ${author}` : undefined}
          content={content}
          backend={backend}
          saved={saved}
          onSaved={(entry) => {
            setSaved(entry);
            setNote(`Opgeslagen: ${entry.folder}/${entry.name}`);
          }}
          onClose={() => setReaderOpen(false)}
        />
      )}
    </section>
  );
}

/** Compacte actiebalk voor lange/gestructureerde directe antwoorden van ARIA (zonder extra kaartdubbeling). */
export function QuickReportBar({
  title,
  content,
  backend,
  onOpenFiles,
}: {
  title: string;
  content: string;
  backend?: Backend;
  onOpenFiles?: () => void;
}) {
  const [readerOpen, setReaderOpen] = useState(false);
  const [copied, setCopied] = useState(false);
  const [saving, setSaving] = useState(false);
  const [saved, setSaved] = useState<FileEntry | null>(null);
  const [note, setNote] = useState<string | null>(null);

  const copy = async () => {
    try {
      await navigator.clipboard?.writeText(content);
      setCopied(true);
      setTimeout(() => setCopied(false), 1800);
    } catch {
      setNote("Kopiëren lukte niet");
    }
  };

  const save = async () => {
    if (!backend || saving) return;
    setSaving(true);
    setNote(null);
    try {
      const entry = await backend.filesSaveReport(title, content);
      setSaved(entry);
      setNote(`Opgeslagen: ${entry.folder}/${entry.name}`);
    } catch (e) {
      setNote(errorText(e));
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="report-quickbar">
      <div className="report-card-actions">
        <button type="button" className="btn ghost small" onClick={() => setReaderOpen(true)}>
          <Maximize2 size={13} aria-hidden /> Groot lezen
        </button>
        {backend && !saved && (
          <button type="button" className="btn ghost small" disabled={saving} onClick={() => void save()}>
            <Save size={13} aria-hidden /> {saving ? "Opslaan…" : "Opslaan als rapport"}
          </button>
        )}
        {backend && saved && (
          <button
            type="button"
            className="btn ghost small"
            onClick={() => void backend.filesOpen(saved.path).catch((e) => setNote(errorText(e)))}
          >
            <ExternalLink size={13} aria-hidden /> Open bestand
          </button>
        )}
        <button type="button" className="btn ghost small" onClick={() => void copy()}>
          {copied ? <Check size={13} aria-hidden /> : <Copy size={13} aria-hidden />}
          {copied ? "Gekopieerd" : "Kopiëren"}
        </button>
      </div>
      {note && (
        <div className="report-card-note small-text" role="status">
          <span>{note}</span>
          {saved && onOpenFiles && (
            <button type="button" className="link" onClick={onOpenFiles}>
              Bestanden
            </button>
          )}
        </div>
      )}
      {readerOpen && (
        <ReportReaderModal
          title={title}
          subtitle="Antwoord van ARIA"
          content={content}
          backend={backend}
          saved={saved}
          onSaved={(entry) => {
            setSaved(entry);
            setNote(`Opgeslagen: ${entry.folder}/${entry.name}`);
          }}
          onClose={() => setReaderOpen(false)}
        />
      )}
    </div>
  );
}
