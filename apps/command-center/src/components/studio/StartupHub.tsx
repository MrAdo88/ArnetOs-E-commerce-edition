// Startscherm / Welcome Hub (B256). Verschijnt bij het openen van ARNET (eens per keer dat de app start),
// tenzij de gebruiker "Niet meer tonen bij opstarten" koos; altijd opnieuw te openen via de titelbalk.
// Alles komt uit bestaande, echte bronnen: de werkruimtes, de laatst geopende pagina's, de Live Shell
// (wat ARNET echt deed) en de meldingen. Niets verzonnen: zonder gegevens staat er "nog niets".
import { useCallback, useEffect, useRef } from "react";
import { Bell, Bot, FolderKanban, LayoutDashboard, MessageSquarePlus, Sparkles, X, Zap } from "lucide-react";
import { useApp } from "../../App";
import { usePolled } from "../../lib/hooks";
import { PAGES } from "../../lib/navigatie";
import { recentPages } from "../../lib/recent";
import { shellTime } from "../../lib/liveShell";

/** Wat er nieuw is in ARNET (uit de releaseteksten; alleen wat echt in de app zit). */
export const WHATS_NEW: { version: string; text: string }[] = [
  { version: "Studio", text: "Nieuwe werkplek: titelbalk, vaste panelen links en rechts, scherpere letters op hoge resolutie." },
  { version: "0.24.24", text: "Betrouwbaarder werken: een taak is pas klaar na controle; een wijziging buiten ARNET gebeurt nooit twee keer." },
  { version: "0.24.23", text: "ARIA in 2.5D en het ARNET Brain-web in 3D (Dashboard → Vergroten → 3D)." },
];

const icon = { size: 15, strokeWidth: 1.5 } as const;

export function StartupHub({ onClose }: { onClose: () => void }) {
  const { backend, navigate, openRail, openSearch, weergave, setWeergave, settings } = useApp();
  const dialog = useRef<HTMLDivElement>(null);
  const agents = usePolled(useCallback(() => backend.listAgents(), [backend]), 60000);
  const feed = usePolled(useCallback(() => backend.liveShell(30), [backend]), 15000);
  const notes = usePolled(useCallback(() => backend.listNotifications(8), [backend]), 30000);
  const spaces = usePolled(useCallback(() => backend.workspacesOverview(), [backend]), 60000);
  const recent = recentPages();
  const name = weergave.assistant_name || "ARIA";
  const company = settings?.company_name?.trim();

  useEffect(() => {
    dialog.current?.focus();
    const key = (e: KeyboardEvent) => e.key === "Escape" && onClose();
    window.addEventListener("keydown", key);
    return () => window.removeEventListener("keydown", key);
  }, [onClose]);

  const go = (fn: () => void) => () => {
    fn();
    onClose();
  };
  const lines = [...(feed.data ?? [])].sort((a, b) => b.at.localeCompare(a.at)).slice(0, 14);
  const shortcuts = (agents.data ?? []).slice(0, 4);

  return (
    <div className="studio-backdrop" onMouseDown={(e) => e.target === e.currentTarget && onClose()}>
      <div ref={dialog} className="studio-modal hub" role="dialog" aria-modal="true" aria-label="Welkom in ARNET" tabIndex={-1}>
        <header className="hub-head">
          <div>
            <b>Welkom terug{company ? ` · ${company}` : ""}</b>
            <span className="mono">{new Date().toLocaleDateString("nl-NL", { weekday: "long", day: "numeric", month: "long" })}</span>
          </div>
          <button type="button" className="studio-icon-btn" onClick={onClose} aria-label="Startscherm sluiten">
            <X {...icon} aria-hidden />
          </button>
        </header>
        <div className="hub-body">
          <section className="hub-col" aria-label="Snel aan de slag">
            <h3 className="studio-label">Snel aan de slag</h3>
            <div className="hub-actions">
              <button type="button" className="hub-action primary" onClick={go(() => openRail("aria"))}>
                <MessageSquarePlus {...icon} aria-hidden /> Nieuwe opdracht aan {name}
              </button>
              <button type="button" className="hub-action" onClick={go(() => navigate("projects"))}>
                <FolderKanban {...icon} aria-hidden /> Nieuw project
              </button>
              <button type="button" className="hub-action" onClick={go(() => navigate("automations"))}>
                <Zap {...icon} aria-hidden /> Nieuwe werkstroom
              </button>
              <button type="button" className="hub-action" onClick={go(openSearch)}>
                <Sparkles {...icon} aria-hidden /> Zoeken of opdracht geven
              </button>
            </div>
            <h3 className="studio-label">Agents</h3>
            <ul className="hub-list">
              {agents.data === null ? (
                <li className="hub-empty">Laden…</li>
              ) : shortcuts.length === 0 ? (
                <li className="hub-empty">Nog geen agents.</li>
              ) : (
                shortcuts.map((a) => (
                  <li key={a.id}>
                    <button type="button" onClick={go(() => openRail(a.id))}>
                      <Bot {...icon} aria-hidden /> {a.name}
                    </button>
                  </li>
                ))
              )}
            </ul>
            <h3 className="studio-label">Recent</h3>
            <ul className="hub-list">
              {(spaces.data?.items ?? []).slice(0, 3).map((w) => (
                <li key={w.id}>
                  <button type="button" onClick={go(() => navigate("dashboard"))} title="Werkruimte">
                    <LayoutDashboard {...icon} aria-hidden /> {w.name}
                    {w.id === spaces.data?.current && <span className="hub-tag">open</span>}
                    <span className="mono hub-time">{w.created_at.slice(0, 10)}</span>
                  </button>
                </li>
              ))}
              {recent.map((p) => (
                <li key={p}>
                  <button type="button" onClick={go(() => navigate(p))}>
                    <FolderKanban {...icon} aria-hidden /> {PAGES[p]?.label ?? p}
                  </button>
                </li>
              ))}
              {!recent.length && !(spaces.data?.items ?? []).length && <li className="hub-empty">Nog niets geopend.</li>}
            </ul>
          </section>
          <section className="hub-col feed" aria-label="Activiteit in je bedrijf">
            <h3 className="studio-label">Activiteit</h3>
            <ol className="hub-feed">
              {feed.data === null ? (
                <li className="hub-empty">{feed.error ? "Geen verbinding met de kern." : "Laden…"}</li>
              ) : lines.length === 0 ? (
                <li className="hub-empty">Nog geen activiteit. Zodra je agents werken, zie je het hier.</li>
              ) : (
                lines.map((l) => (
                  <li key={l.key}>
                    <span className="mono hub-time">{shellTime(l.at)}</span>
                    <span>{l.text}</span>
                  </li>
                ))
              )}
            </ol>
            {(notes.data ?? []).length > 0 && (
              <>
                <h3 className="studio-label">Meldingen</h3>
                <ul className="hub-list">
                  {(notes.data ?? []).slice(0, 3).map((n) => (
                    <li key={n.id}>
                      <button type="button" onClick={go(() => navigate("notifications"))}>
                        <Bell {...icon} aria-hidden /> <span className="hub-ellipsis" title={n.text}>{n.text}</span>
                      </button>
                    </li>
                  ))}
                </ul>
              </>
            )}
            <h3 className="studio-label">Nieuw in ARNET</h3>
            <ul className="hub-news">
              {WHATS_NEW.map((n) => (
                <li key={n.version}>
                  <span className="mono hub-tag">{n.version}</span> {n.text}
                </li>
              ))}
            </ul>
          </section>
        </div>
        <footer className="hub-foot">
          <label className="studio-toggle">
            <input type="checkbox" checked={weergave.startup_hub === false} onChange={(e) => setWeergave({ startup_hub: !e.target.checked })} />
            <span aria-hidden />
            Niet meer tonen bij opstarten
          </label>
          <button type="button" className="studio-btn primary" onClick={onClose}>
            Naar de studio
          </button>
        </footer>
      </div>
    </div>
  );
}
