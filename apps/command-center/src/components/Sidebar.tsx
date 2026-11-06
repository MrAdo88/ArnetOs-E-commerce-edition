import { useCallback, useState } from "react";
import { ChevronDown, ChevronsLeft, ChevronsRight, CircleCheck, Code, Crown, Gauge, LayoutDashboard, Megaphone, Pin, Plus, ShoppingCart, SquarePlay, TrendingUp, User } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { usePolled } from "../lib/hooks";
import { formatCents } from "../lib/format";
import { GROUPS, groupOf, PAGES, type Page } from "../lib/navigatie";
import type { WorkspaceInfo } from "../lib/types";
import { isActive, useDownloads } from "../lib/downloads";
import { useT } from "../i18n";

/** Logo: het ARNET-symbool (B92, verloop blauw–paars). */
export function Logo({ size = 32 }: { size?: number }) {
  return (
    <svg width={size} height={size} viewBox="0 0 128 128" aria-hidden>
      <defs>
        <linearGradient id="arnet-logo" x1="0" y1="1" x2="1" y2="0">
          <stop stopColor="#277CFF" />
          <stop offset=".48" stopColor="#824FFF" />
          <stop offset="1" stopColor="#51EBFF" />
        </linearGradient>
      </defs>
      <path d="M18 105 L57 21 Q64 8 72 21 L112 105 L86 105 L65 57 L44 105Z" fill="url(#arnet-logo)" />
      <path d="M50 78 L79 78 L88 97 L42 97Z" fill="#E9F0FF" opacity=".85" />
    </svg>
  );
}

/** Icoon en kleur van een workspace (op soort; de standaardworkspace volgt de editie). */
function workspaceLook(w: WorkspaceInfo, editionId: string | undefined) {
  const kind = w.kinds[0] ?? (w.id === "standaard" ? (editionId === "content" ? "content" : editionId === "developer" ? "software" : editionId === "business" ? "dienstverlening" : "webshop") : "anders");
  const map: Record<string, [typeof ShoppingCart, string]> = {
    webshop: [ShoppingCart, "#8b5cf6"],
    content: [SquarePlay, "#ef4444"],
    software: [Code, "#3b82f6"],
    dienstverlening: [TrendingUp, "#10b981"],
    marketing: [Megaphone, "#ec4899"],
    persoonlijk: [User, "#64748b"],
  };
  return map[kind] ?? [LayoutDashboard, "#6366f1"];
}

/** Mijn Workspaces (B87/B92): echte workspaces; wisselen geldt na een herstart (nooit halverwege een taak). */
function Workspaces() {
  const { backend, edition } = useApp();
  const ov = usePolled(useCallback(() => backend.workspacesOverview(), [backend]), 30000);
  const [adding, setAdding] = useState(false);
  const [name, setName] = useState("");
  const [msg, setMsg] = useState<{ ok: boolean; text: string } | null>(null);
  const act = async (f: () => Promise<unknown>, ok: string) => {
    setMsg(null);
    try {
      await f();
      ov.reload();
      setMsg({ ok: true, text: ok });
    } catch (e) {
      setMsg({ ok: false, text: errorText(e) });
    }
  };
  const data = ov.data;
  return (
    <section className="ws-box" aria-label="Mijn Workspaces">
      <h4>Mijn Workspaces</h4>
      <ul>
        {data?.items.map((w) => {
          const [Icon, color] = workspaceLook(w, edition?.id);
          const current = w.id === data.current;
          const chosen = w.id === data.chosen;
          return (
            <li key={w.id}>
              <button
                className={`ws-item${current ? " on" : ""}`}
                aria-current={current ? "true" : undefined}
                onClick={() => (chosen ? undefined : void act(() => backend.workspaceChoose(w.id), `${w.name} opent na een herstart van ARNET.`))}
                title={current ? "Hier werk je nu in" : chosen ? "Opent na een herstart" : `Wisselen naar ${w.name}`}
              >
                <span className="ws-icon" style={{ background: color }}>
                  <Icon size={13} color="#fff" aria-hidden />
                </span>
                <span className="nav-text">{w.name}</span>
                {current && <CircleCheck size={17} className="ws-check" aria-label="huidige workspace" />}
                {!current && chosen && <small className="ws-next">na herstart</small>}
              </button>
            </li>
          );
        })}
      </ul>
      {adding ? (
        <form
          className="ws-add-form"
          onSubmit={(e) => {
            e.preventDefault();
            void act(async () => {
              await backend.workspaceCreate(name, []);
              setName("");
              setAdding(false);
            }, "Workspace aangemaakt: eigen gegevens en sleutels, leeg team.");
          }}
        >
          <input aria-label="Naam nieuwe workspace" value={name} maxLength={60} autoFocus onChange={(e) => setName(e.target.value)} placeholder="Naam, bijv. Mijn tweede shop" />
          <button className="btn primary small" disabled={!name.trim()}>
            Maken
          </button>
        </form>
      ) : (
        <button className="ws-item" onClick={() => setAdding(true)}>
          <Plus size={17} aria-hidden />
          <span className="nav-text">Workspace toevoegen</span>
        </button>
      )}
      {msg && (
        <p className={`small-text ${msg.ok ? "ok-text" : "error-text"}`} role="status">
          {msg.text}
        </p>
      )}
    </section>
  );
}

/** ARNET-kaart onderaan: editie, AI-gebruik deze maand (eerlijk: onbekend ≠ €0) en systeemstatus. */
function SystemCard() {
  const { backend, edition, stop, navigate } = useApp();
  const kpis = usePolled(useCallback(() => backend.dashboardKpis(30), [backend]), 60000);
  const runtime = usePolled(useCallback(() => backend.runtimeStatus(), [backend]), 15000);
  const k = kpis.data;
  const spent = k?.ai_cents_month;
  const budget = k?.ai_budget_month ?? null;
  const pct = spent != null && budget ? Math.min(100, Math.round((spent / budget) * 100)) : null;
  const healthy = !stop?.active && runtime.data?.alive !== false;
  const state = stop?.active ? "noodstop actief" : runtime.data?.alive === false ? "niet actief" : runtime.data ? "gezond" : "controleren…";
  return (
    <section className="sys-card" aria-label="ARNET OS">
      <div className="sys-head">
        <Logo size={28} />
        <span className="nav-text">
          <b>ARNET OS</b>
          <small>{edition?.name ?? "Editie laden…"}</small>
        </span>
        <Crown size={18} color="#fbbf24" aria-hidden className="nav-text" />
      </div>
      <button className="sys-row" onClick={() => navigate("aiconnect")} title="AI-gebruik deze maand (alle agents)">
        <Gauge size={16} aria-hidden />
        <span className="nav-text">AI-gebruik</span>
        <b className="nav-text">{spent === undefined ? "…" : spent === null ? "onbekend" : pct !== null ? `${pct}%` : formatCents(spent)}</b>
      </button>
      {pct !== null && (
        <span className="sys-bar nav-text" role="progressbar" aria-valuenow={pct} aria-valuemin={0} aria-valuemax={100} aria-label="AI-gebruik van de maandgrens">
          <i style={{ width: `${pct}%` }} />
        </span>
      )}
      <button className="sys-row" onClick={() => navigate(stop?.active ? "settings" : "log")}>
        <i className={`sys-dot ${healthy ? "ok" : "bad"}`} aria-hidden />
        <span className="nav-text">Systeem</span>
        <small className="nav-text sys-state">{state}</small>
      </button>
    </section>
  );
}

/**
 * Zijbalk (B92, goedgekeurd ontwerp): Dashboard, Mijn Werk, Agents, Apps, Browser, Projecten,
 * Automatiseringen, Analytics, Bestanden, AI Studio en Workspaces. De groep van de huidige pagina
 * klapt open en toont zijn pagina's. Inklappen: alleen iconen.
 */
export function Sidebar({ editionPages }: { editionPages: Page[] }) {
  const { page, pages, navigate, pendingApprovals, weergave, setWeergave, backend } = useApp();
  const current = groupOf(page);
  const collapsed = weergave.sidebar_collapsed;
  const [wsOpen, setWsOpen] = useState(true);
  const agents = usePolled(useCallback(() => backend.listAgents(), [backend]), 30000);
  const appCount = GROUPS.find((g) => g.id === "apps")!.pages.filter((p) => editionPages.includes(p)).length;
  const pinned = weergave.pinned.filter((p): p is Page => p in PAGES && editionPages.includes(p as Page)).slice(0, 6);
  const downloads = useDownloads(backend, 4000);
  const activeDownloads = (downloads.tasks ?? []).filter(isActive).length;
  const counts: Partial<Record<string, number>> = { werk: pendingApprovals ?? 0, ai: agents.data?.length ?? 0, apps: appCount, files: activeDownloads };
  const { t, label } = useT();
  const gl = (g: { id: string; label: string }) => label(`group.${g.id}`, g.label);
  const pl = (p: Page) => label(`nav.${p}`, PAGES[p].label);

  return (
    <aside className="sidebar">
      <nav aria-label={t("nav.menu")}>
        {GROUPS.map((g) => {
          if (g.id === "settings") return null;
          const Icon = g.icon;
          if (g.id === "workspaces") {
            return (
              <div key={g.id} className="nav-group">
                <button className="nav-item group" onClick={() => setWsOpen(!wsOpen)} aria-expanded={wsOpen} title={collapsed ? gl(g) : undefined}>
                  <Icon size={21} aria-hidden />
                  <span className="nav-text">{gl(g)}</span>
                  <ChevronDown size={17} className="nav-text nav-chev" aria-hidden style={{ transform: wsOpen ? "none" : "rotate(-90deg)" }} />
                </button>
              </div>
            );
          }
          const visible = g.pages.filter((p) => pages.includes(p));
          if (visible.length === 0) return null;
          const open = g.id === current.id;
          const count = counts[g.id] ?? 0;
          const waiting = g.id === "werk" && count > 0;
          return (
            <div key={g.id} className="nav-group">
              <button
                className={`nav-item group${open ? " active" : ""}`}
                onClick={() => navigate(visible[0])}
                aria-current={open && visible.length === 1 ? "page" : undefined}
                aria-expanded={visible.length > 1 ? open : undefined}
                aria-label={waiting ? `${gl(g)}, ${count} wachtend` : undefined}
                aria-description={g.id === "files" && count > 0 ? `${count} download(s) bezig` : undefined}
                title={collapsed ? gl(g) : undefined}
              >
                <Icon size={21} aria-hidden />
                <span className="nav-text">{gl(g)}</span>
                {count > 0 && (
                  <span className={`nav-count${waiting ? " warn" : ""}`} aria-hidden>
                    {count}
                  </span>
                )}
              </button>
              {open && visible.length > 1 && (
                <div className="nav-sub">
                  {visible.map((p) => (
                    <button
                      key={p}
                      className={`nav-item sub${page === p ? " active" : ""}`}
                      onClick={() => navigate(p)}
                      aria-current={page === p ? "page" : undefined}
                      aria-label={p === "approvals" && pendingApprovals ? `${pl(p)}, ${pendingApprovals} wachtend` : undefined}
                    >
                      <span className="nav-text">{pl(p)}</span>
                      {p === "approvals" && pendingApprovals ? (
                        <span className="nav-count warn" aria-hidden>
                          {pendingApprovals}
                        </span>
                      ) : null}
                    </button>
                  ))}
                </div>
              )}
            </div>
          );
        })}
        {pinned.length > 0 && (
          <>
            <div className="nav-label">Vastgepind</div>
            {pinned.map((p) => {
              const PIcon = PAGES[p].icon;
              return (
                <button key={p} className="nav-item" onClick={() => navigate(p)} aria-label={`${pl(p)} (vastgepind)`} title={collapsed ? pl(p) : undefined}>
                  <PIcon size={18} aria-hidden />
                  <span className="nav-text">{pl(p)}</span>
                  <Pin size={12} className="nav-pin" aria-hidden />
                </button>
              );
            })}
          </>
        )}
      </nav>
      {wsOpen && !collapsed && <Workspaces />}
      <div className="sidebar-foot">
        <SystemCard />
        <button
          className="nav-item collapse-btn"
          onClick={() => setWeergave({ sidebar_collapsed: !collapsed })}
          aria-label={collapsed ? "Zijbalk uitklappen" : "Zijbalk inklappen"}
          title={collapsed ? "Zijbalk uitklappen" : "Zijbalk inklappen"}
        >
          {collapsed ? <ChevronsRight size={18} aria-hidden /> : <ChevronsLeft size={18} aria-hidden />}
          <span className="nav-text">Inklappen</span>
        </button>
      </div>
    </aside>
  );
}
