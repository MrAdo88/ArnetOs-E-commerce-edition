import { Pin, PinOff } from "lucide-react";
import { useApp } from "../App";
import { PAGES, type Page } from "../lib/navigatie";

const SECTIONS: { title: string; pages: Page[] }[] = [
  { title: "Verkopen en klanten", pages: ["webshop", "growth", "marketing", "dropshipping", "support", "relations"] },
  { title: "Geld en administratie", pages: ["invoices", "quotes", "purchases", "finance", "bookkeeping", "bank", "ledger", "hours"] },
  { title: "Maken en publiceren", pages: ["creative", "video", "stream", "browser"] },
  { title: "AI en automatisering", pages: ["workspace", "agents", "learning", "voice", "aiconnect", "tasks", "apps"] },
];

/** Eén app-tegel; ook gebruikt in Snel starten op Home. */
export function AppTile({ page, large = false }: { page: Page; large?: boolean }) {
  const { navigate } = useApp();
  const info = PAGES[page];
  const Icon = info.icon;
  const label = page === "workspace" ? "AI Workspace" : info.label;
  return (
    <button className={`app-tile${large ? " large" : ""}`} onClick={() => navigate(page)} title={info.hint}>
      <span className="app-icon" style={{ backgroundColor: info.color ?? "var(--violet)" }} aria-hidden>
        <Icon size={large ? 24 : 20} />
      </span>
      <span className="app-name">{label}</span>
    </button>
  );
}

/**
 * Applicaties (B73): alles wat ARNET in deze editie kan, op één overzicht, ook in de eenvoudige
 * modus. Vastpinnen zet een app in Snel starten en bovenaan de zijbalk.
 */
export function Launcher() {
  const { allPages, weergave, setWeergave } = useApp();
  const pinned = weergave.pinned;
  const toggle = (p: Page) => setWeergave({ pinned: pinned.includes(p) ? pinned.filter((x) => x !== p) : [...pinned, p].slice(-12) });

  return (
    <div className="stack">
      <p className="lead">Alles wat ARNET voor je kan doen. Pin wat je vaak gebruikt: dat komt in Snel starten op Home en bovenaan de zijbalk.</p>
      {SECTIONS.map((s) => {
        const list = s.pages.filter((p) => allPages.includes(p));
        if (!list.length) return null;
        return (
          <section key={s.title}>
            <h2 className="section-title">{s.title}</h2>
            <div className="launcher-grid">
              {list.map((p) => (
                <div key={p} className="card launcher-card">
                  <AppTile page={p} />
                  <p className="card-note">{PAGES[p].hint}</p>
                  <button
                    className="btn ghost small pin-btn"
                    aria-pressed={pinned.includes(p)}
                    onClick={() => toggle(p)}
                    aria-label={pinned.includes(p) ? `${PAGES[p].label} losmaken` : `${PAGES[p].label} vastpinnen`}
                  >
                    {pinned.includes(p) ? <PinOff size={14} aria-hidden /> : <Pin size={14} aria-hidden />}
                    {pinned.includes(p) ? "Vastgepind" : "Vastpinnen"}
                  </button>
                </div>
              ))}
            </div>
          </section>
        );
      })}
    </div>
  );
}
