import type { ReactNode } from "react";
import { RichText } from "./ReportCard";

/**
 * B574: Compacte uitleg op drukke schermen. Toont één korte kernzin direct zichtbaar;
 * de uitgebreide uitleg staat netjes achter een klikbare "Meer uitleg"-regel (native <details>).
 */
export function MoreInfo({
  summary,
  label = "Meer uitleg",
  className = "more-info",
  children,
}: {
  summary?: ReactNode;
  label?: string;
  className?: string;
  children: ReactNode;
}) {
  return (
    <div className={className}>
      {summary && <p className="muted more-info-lead">{summary}</p>}
      <details className="more-info-details">
        <summary className="more-info-toggle">{label}</summary>
        <div className="more-info-body">{children}</div>
      </details>
    </div>
  );
}

/** B575: Kort een lange tekst netjes in op zins- of woordgrens, zonder losse markdown-tekens. */
export function compactPreview(text: string, previewChars = 240): string {
  const clean = text
    .replace(/\r\n/g, "\n")
    .split("\n")
    .map((l) => l.trim())
    .filter(Boolean)
    .join(" ")
    .replace(/\*\*/g, "")
    .replace(/`/g, "");
  if (clean.length <= previewChars) return clean;
  const slice = clean.slice(0, previewChars);
  const sentEnd = Math.max(slice.lastIndexOf(". "), slice.lastIndexOf("! "), slice.lastIndexOf("? "));
  if (sentEnd >= Math.floor(previewChars * 0.45)) {
    return `${slice.slice(0, sentEnd + 1).trim()} …`;
  }
  const wordEnd = slice.lastIndexOf(" ");
  return `${(wordEnd > 40 ? slice.slice(0, wordEnd) : slice).trim()}…`;
}

/**
 * B575: Toont korte teksten direct opgemaakt (`RichText`, geen losse `**`), en vouwt elke tekst
 * boven `maxChars` (standaard 500 tekens) in tot een korte voorvertoning in een uitklapbaar venster.
 */
export function CollapsibleText({
  text,
  maxChars = 500,
  previewChars = 240,
}: {
  text: string;
  maxChars?: number;
  previewChars?: number;
}) {
  const trimmed = text.trim();
  if (trimmed.length <= maxChars) {
    return (
      <div className="rich-block">
        <RichText text={trimmed} />
      </div>
    );
  }
  return (
    <details className="fold-text">
      <summary className="fold-text-sum">
        <span className="fold-text-preview">{compactPreview(trimmed, previewChars)}</span>
        <span className="fold-text-action fold-text-more">Volledige tekst openen ({trimmed.length} tekens)</span>
        <span className="fold-text-action fold-text-less">Inklappen</span>
      </summary>
      <div className="fold-text-body">
        <RichText text={trimmed} />
      </div>
    </details>
  );
}
