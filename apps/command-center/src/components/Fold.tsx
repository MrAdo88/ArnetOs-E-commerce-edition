import type { ReactNode } from "react";
import { ChevronDown } from "lucide-react";

/**
 * B225: een inklapbare groep op een pagina (zelfde stijl als B220). Ingeklapt blijft alles werken en
 * bewaard; er wordt niets weggehaald. `hint` = één regel uitleg die ook dichtgeklapt zichtbaar is.
 */
export function Fold({ title, hint, open = false, children }: { title: string; hint?: string; open?: boolean; children: ReactNode }) {
  return (
    <section className="card fold-group" role="region" aria-label={title}>
      <details className="fold" open={open}>
        <summary className="fold-sum">
          <span className="fold-title">
            <h2 className="section-title">{title}</h2>
            {hint && <small className="muted">{hint}</small>}
          </span>
          <ChevronDown size={18} aria-hidden className="fold-chev" />
        </summary>
        <div className="stack">{children}</div>
      </details>
    </section>
  );
}
