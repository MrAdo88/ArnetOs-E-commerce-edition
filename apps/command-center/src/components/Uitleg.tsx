import { useId, useState } from "react";
import { useT } from "../i18n";

/**
 * Kleine "?"-knop met uitleg in gewone woorden (B343), voor een vakterm die moet blijven staan (bijv. "verlegde btw").
 * Klik of Enter toont de uitleg eronder; nogmaals klikken of Escape sluit hem. De tekst staat ook in de tooltip.
 */
export function Uitleg({ term, children }: { term: string; children: string }) {
  const [open, setOpen] = useState(false);
  const { t } = useT();
  const id = useId();
  return (
    <span className="uitleg">
      <button
        type="button"
        className="uitleg-btn"
        aria-label={t("uitleg.what", { term })}
        aria-expanded={open}
        aria-controls={id}
        title={children}
        onClick={() => setOpen(!open)}
        onKeyDown={(e) => e.key === "Escape" && setOpen(false)}
      >
        ?
      </button>
      {open && (
        <span id={id} role="note" className="uitleg-tekst">
          {children}
        </span>
      )}
    </span>
  );
}
