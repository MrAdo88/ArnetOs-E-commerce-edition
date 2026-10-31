import { useEffect, useMemo, useRef, useState } from "react";
import { Bot, CornerDownLeft, Search, Sparkles } from "lucide-react";
import { useApp } from "../App";
import { groupOf, PAGES, searchPages, type Page } from "../lib/navigatie";
import { recentPages } from "../lib/recent";
import type { Agent } from "../lib/types";
import { CommandResult, useCommand } from "./Assistant";

type Item = { key: string; label: string; hint: string; icon: typeof Bot; run: () => void };

/**
 * Zoeken en opdrachten (Ctrl/Cmd + K, B73). Vindt pagina's, agents en recente pagina's in deze
 * editie. Werkt altijd zonder AI; met een AI kun je ook een opdracht of vraag aan de assistent geven
 * (eerst zien wat er gebeurt, dan pas uitvoeren).
 */
export function CommandPalette({ onClose }: { onClose: () => void }) {
  const { backend, allPages: pages, navigate, weergave } = useApp();
  const [query, setQuery] = useState("");
  const [active, setActive] = useState(0);
  const [agents, setAgents] = useState<Agent[]>([]);
  const input = useRef<HTMLInputElement>(null);
  const cmd = useCommand();

  useEffect(() => {
    input.current?.focus();
    backend
      .listAgents()
      .then(setAgents)
      .catch(() => setAgents([]));
  }, [backend]);

  const items: Item[] = useMemo(() => {
    const q = query.trim().toLowerCase();
    const pageItem = (p: Page): Item => ({
      key: `p-${p}`,
      label: PAGES[p].label === "Overzicht" ? "AI Workspace" : PAGES[p].label,
      hint: `${groupOf(p).label} · ${PAGES[p].hint}`,
      icon: PAGES[p].icon,
      run: () => navigate(p),
    });
    const recent = recentPages().filter((p) => pages.includes(p));
    const found = q ? searchPages(q, pages) : [...recent, ...pages.filter((p) => !recent.includes(p))].slice(0, 8);
    const list = found.map(pageItem);
    const agentHits = agents.filter((a) => q && `${a.name} ${a.role}`.toLowerCase().includes(q)).slice(0, 5);
    for (const a of agentHits)
      list.push({ key: `a-${a.id}`, label: a.name, hint: `Agent · ${a.role}`, icon: Bot, run: () => navigate("workspace", a.id) });
    if (q.length > 2)
      list.push({ key: "ask", label: `Vraag ${weergave.assistant_name}: "${query.trim()}"`, hint: "Opdracht of vraag; je ziet eerst wat er gebeurt", icon: Sparkles, run: () => void cmd.understand(query.trim()) });
    return list;
  }, [query, pages, agents, navigate, weergave.assistant_name, cmd]);

  useEffect(() => setActive(0), [query]);

  const onKey = (e: React.KeyboardEvent) => {
    if (e.key === "Escape") onClose();
    else if (e.key === "ArrowDown") {
      e.preventDefault();
      setActive((a) => Math.min(a + 1, items.length - 1));
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      setActive((a) => Math.max(a - 1, 0));
    } else if (e.key === "Enter" && items[active]) {
      e.preventDefault();
      items[active].run();
    }
  };

  return (
    <div className="dialog-backdrop palette-backdrop" onMouseDown={(e) => e.target === e.currentTarget && onClose()}>
      <div className="palette" role="dialog" aria-modal="true" aria-label="Zoeken" onKeyDown={onKey}>
        <div className="palette-input">
          <Search size={18} aria-hidden />
          <input
            ref={input}
            aria-label="Zoek een app, agent of instelling"
            placeholder="Zoek een app, agent of instelling… of typ een opdracht"
            value={query}
            onChange={(e) => {
              setQuery(e.target.value);
              cmd.reset();
            }}
            role="combobox"
            aria-expanded="true"
            aria-controls="palette-list"
            aria-activedescendant={items[active] ? `palette-${items[active].key}` : undefined}
          />
          <kbd className="kbd">Esc</kbd>
        </div>
        <ul className="palette-list" id="palette-list" role="listbox" aria-label="Resultaten">
          {!query && <li className="nav-label">Recent en veelgebruikt</li>}
          {items.length === 0 && <li className="muted palette-empty">Niets gevonden. Probeer een ander woord, zoals "factuur" of "agenda".</li>}
          {items.map((it, i) => {
            const Icon = it.icon;
            return (
              <li
                key={it.key}
                id={`palette-${it.key}`}
                role="option"
                aria-selected={i === active}
                className={`palette-item${i === active ? " active" : ""}`}
                onMouseEnter={() => setActive(i)}
                onClick={it.run}
              >
                <Icon size={17} aria-hidden />
                <span className="palette-text">
                  {it.label}
                  <small>{it.hint}</small>
                </span>
                {i === active && <CornerDownLeft size={15} aria-hidden className="muted" />}
              </li>
            );
          })}
        </ul>
        {(cmd.busy || cmd.proposal || cmd.outcome || cmd.error) && (
          <div className="palette-answer">
            {cmd.busy && !cmd.proposal && <p className="muted">Even denken…</p>}
            <CommandResult cmd={cmd} />
          </div>
        )}
      </div>
    </div>
  );
}
