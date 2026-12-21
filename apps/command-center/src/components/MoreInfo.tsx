import type { ReactNode } from "react";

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
