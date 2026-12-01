import { useCallback, useEffect, useRef, useState } from "react";
import { ChevronDown, ChevronsLeft, ChevronsRight, CircleCheck, Code, Crown, Ellipsis, Gauge, LayoutDashboard, Megaphone, Pin, PinOff, Plus, ShoppingCart, SquarePlay, TrendingUp, User } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { usePolled } from "../lib/hooks";
import { formatCents } from "../lib/format";
import { GROUPS, groupOf, menuPageOf, PAGES, type Page } from "../lib/navigatie";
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

/** In de eenvoudige weergave zie je per onderdeel hooguit zoveel pagina's; de rest staat onder "⋯" / "Meer…". */
export const SIMPLE_SHOWN = 3;
/** Hooguit zoveel vastgezette pagina's bovenaan (zelfde grens als Snel starten). */
const MAX_PINNED = 6;

/**
 * "⋯" bij een onderdeel (B332): alles wat eronder valt, ook in de eenvoudige weergave. Met 📌 zet je een pagina
 * vast (bovenaan de zijbalk en in Snel starten, B69). Zo verdwijnt er nooit iets uit het menu.
 */
type MenuAt = { id: string; top: number; left?: number; right?: number; maxHeight: number; opener: HTMLElement };

/** Smal venster (tablet, laptop met grote letters, telefoon): de zijbalk toont alleen pictogrammen. */
function useNarrow() {
  const query = "(max-width: 1199px)";
  const [narrow, setNarrow] = useState(() => typeof window !== "undefined" && !!window.matchMedia?.(query).matches);
  useEffect(() => {
    const mq = typeof window !== "undefined" ? window.matchMedia?.(query) : undefined;
    if (!mq) return;
    const on = () => setNarrow(mq.matches);
    mq.addEventListener?.("change", on);
    return () => mq.removeEventListener?.("change", on);
  }, []);
  return narrow;
}

function GroupMenu({ title, items, at, onClose }: { title: string; items: Page[]; at: MenuAt; onClose: (escape?: boolean) => void }) {
  const { navigate, weergave, setWeergave } = useApp();
  const { label, t } = useT();
  const box = useRef<HTMLDivElement>(null);
  useEffect(() => {
    box.current?.querySelector<HTMLButtonElement>("button")?.focus();
    const key = (e: KeyboardEvent) => e.key === "Escape" && onClose(true);
    // Klik buiten het menu sluit het; een klik op "⋯" of "Meer…" regelt dat zelf (anders gaat het meteen weer open).
    const click = (e: MouseEvent) => box.current && !box.current.contains(e.target as Node) && !(e.target as Element).closest?.(".nav-dots, .nav-more, .nav-item.group") && onClose();
    window.addEventListener("keydown", key);
    window.addEventListener("mousedown", click);
    return () => {
      window.removeEventListener("keydown", key);
      window.removeEventListener("mousedown", click);
    };
  }, [onClose]);
  const pinned = weergave.pinned;
  const togglePin = (p: Page) =>
    setWeergave({ pinned: pinned.includes(p) ? pinned.filter((x) => x !== p) : [...pinned, p].slice(-MAX_PINNED) });
  return (
    <div className="group-menu" role="dialog" aria-label={t("side.allUnder", { name: title })} ref={box} style={{ top: at.top, left: at.left, right: at.right, maxHeight: at.maxHeight }}>
      <div className="group-menu-title">{t("side.allUnder", { name: title })}</div>
      <ul>
        {items.map((p) => {
          const Icon = PAGES[p].icon;
          const on = pinned.includes(p);
          const name = label(`nav.${p}`, PAGES[p].label);
          return (
            <li key={p}>
              <button className="group-menu-go" onClick={() => { navigate(p); onClose(); }}>
                <Icon size={18} aria-hidden />
                <span>{name}</span>
                <small>{PAGES[p].hint}</small>
              </button>
              <button className={`group-menu-pin${on ? " on" : ""}`} onClick={() => togglePin(p)} aria-pressed={on} aria-label={on ? t("side.unpin", { name }) : t("side.pin", { name })} title={on ? t("side.unpinTitle") : t("side.pinTitle")}>
                {on ? <PinOff size={16} aria-hidden /> : <Pin size={16} aria-hidden />}
              </button>
            </li>
          );
        })}
      </ul>
    </div>
  );
}

/**
 * Zijbalk "onder één dak" (B332): Vandaag, ARIA, Winkel, Geld, Klanten en reclame, Hulpjes en Gereedschap.
 * De groep van de huidige pagina klapt open; in de eenvoudige weergave met hooguit drie pagina's en "Meer…".
 * "⋯" toont altijd alles wat onder een onderdeel valt. Onderaan wissel je tussen Eenvoudig en Alle functies.
 * Inklappen: alleen iconen.
 */
export function Sidebar({ editionPages }: { editionPages: Page[] }) {
  const { page, pages, navigate, pendingApprovals, weergave, setWeergave, backend, simple, setSimple } = useApp();
  const current = groupOf(page);
  // Een tabblad van een samengevoegd scherm (B352) licht op als de menuregel van dat scherm.
  const menuPage = menuPageOf(page);
  const collapsed = weergave.sidebar_collapsed;
  const [wsOpen, setWsOpen] = useState(true);
  const [menu, setMenu] = useState<MenuAt | null>(null);
  const narrow = useNarrow();
  // Alleen pictogrammen (ingeklapt of smal venster): een klik op een onderdeel opent meteen "alles onder …".
  const iconOnly = collapsed || narrow;
  // Het menu ligt over de pagina heen (position: fixed), anders valt het weg achter de rand van de zijbalk.
  // Bij tekstgrootte via CSS-zoom zijn schermmaten groter dan CSS-maten: daarom delen door de zoom. Het menu past
  // altijd in het venster (hoogte) en staat in een rechts-naar-links-taal links van de zijbalk.
  const openMenu = (id: string, el: HTMLElement) => {
    if (menu?.id === id) return setMenu(null);
    const z = Number.parseFloat(getComputedStyle(document.documentElement).zoom || "1") || 1;
    const r = el.closest(".nav-group")?.getBoundingClientRect() ?? el.getBoundingClientRect();
    const vh = window.innerHeight / z;
    let top = Math.max(8, r.top / z);
    if (vh - top - 8 < 320) top = Math.max(8, vh - 8 - Math.min(560, vh - 16));
    const maxHeight = Math.max(160, vh - top - 8);
    const rtl = document.documentElement.dir === "rtl";
    setMenu(rtl ? { id, top, right: (window.innerWidth - r.left) / z + 6, maxHeight, opener: el } : { id, top, left: r.right / z + 6, maxHeight, opener: el });
  };
  const pinned = weergave.pinned.filter((p): p is Page => p in PAGES && editionPages.includes(p as Page)).slice(0, MAX_PINNED);
  const downloads = useDownloads(backend, 4000);
  const activeDownloads = (downloads.tasks ?? []).filter(isActive).length;
  const counts: Partial<Record<string, number>> = { hulpjes: pendingApprovals ?? 0, gereedschap: activeDownloads };
  const { t, label } = useT();
  const gl = (g: { id: string; label: string }) => label(`group.${g.id}`, g.label);
  const pl = (p: Page) => label(`nav.${p}`, PAGES[p].label);
  // Na Escape gaat de focus terug naar de knop waarmee het menu openging (toetsenbord).
  const closeMenu = useCallback((escape?: boolean) => setMenu((m) => { if (escape) setTimeout(() => m?.opener.focus(), 0); return null; }), []);

  return (
    <aside className="sidebar">
      <nav aria-label={t("nav.menu")}>
        {pinned.length > 0 && (
          <>
            <div className="nav-label">{t("side.pinned")}</div>
            {pinned.map((p) => {
              const PIcon = PAGES[p].icon;
              return (
                <button key={p} className={`nav-item${page === p ? " active" : ""}`} onClick={() => navigate(p)} aria-label={t("side.pinnedItem", { name: pl(p) })} title={iconOnly ? pl(p) : undefined}>
                  <PIcon size={18} aria-hidden />
                  <span className="nav-text">{pl(p)}</span>
                  <Pin size={12} className="nav-pin" aria-hidden />
                </button>
              );
            })}
            <div className="nav-label">{t("side.menu")}</div>
          </>
        )}
        {GROUPS.map((g) => {
          if (g.id === "settings") return null;
          const Icon = g.icon;
          if (g.id === "workspaces") {
            return (
              <div key={g.id} className="nav-group">
                <button className="nav-item group" onClick={() => setWsOpen(!wsOpen)} aria-expanded={wsOpen} aria-label={iconOnly ? gl(g) : undefined} title={iconOnly ? gl(g) : undefined}>
                  <Icon size={21} aria-hidden />
                  <span className="nav-text">{gl(g)}</span>
                  <ChevronDown size={17} className="nav-text nav-chev" aria-hidden style={{ transform: wsOpen ? "none" : "rotate(-90deg)" }} />
                </button>
              </div>
            );
          }
          // Alles van deze editie onder dit onderdeel ("⋯"), en wat de weergave nu in de lijst toont.
          const all = g.pages.filter((p) => editionPages.includes(p));
          if (all.length === 0) return null;
          const visible = g.pages.filter((p) => pages.includes(p));
          const open = g.id === current.id;
          // Eenvoudig: de eerste drie van het onderdeel (de volgorde in GROUPS), de rest onder "Meer…"/"⋯".
          let shown = simple ? all.slice(0, SIMPLE_SHOWN) : visible;
          if (open && !shown.includes(menuPage) && all.includes(menuPage)) shown = [...shown, menuPage];
          const more = all.length - shown.length;
          const count = counts[g.id] ?? 0;
          const waiting = g.id === "hulpjes" && count > 0;
          const start = all[0];
          return (
            <div key={g.id} className="nav-group">
              <div className="nav-row">
                <button
                  className={`nav-item group${open ? " active" : ""}`}
                  onClick={(e) => (iconOnly && all.length > 1 ? openMenu(g.id, e.currentTarget) : navigate(start))}
                  aria-haspopup={iconOnly && all.length > 1 ? "dialog" : undefined}
                  aria-current={open && all.length === 1 ? "page" : undefined}
                  aria-expanded={all.length > 1 ? open : undefined}
                  // Alleen pictogrammen: de tekst is verborgen, dus de naam staat in het label en de tooltip (B341).
                  aria-label={waiting ? `${gl(g)}, ${count} wachtend` : iconOnly ? gl(g) : undefined}
                  aria-description={g.id === "gereedschap" && count > 0 ? `${count} download(s) bezig` : undefined}
                  title={iconOnly ? gl(g) : undefined}
                >
                  <Icon size={21} aria-hidden />
                  <span className="nav-text">{gl(g)}</span>
                  {count > 0 && (
                    <span className={`nav-count${waiting ? " warn" : ""}`} aria-hidden>
                      {count}
                    </span>
                  )}
                </button>
                {all.length > 1 && !collapsed && (
                  <button
                    className={`nav-dots${menu?.id === g.id ? " on" : ""}`}
                    onClick={(e) => openMenu(g.id, e.currentTarget)}
                    aria-expanded={menu?.id === g.id}
                    aria-haspopup="dialog"
                    aria-label={t("side.allUnder", { name: gl(g) })}
                    title={t("side.allUnder", { name: gl(g) })}
                  >
                    <Ellipsis size={20} aria-hidden />
                  </button>
                )}
              </div>
              {menu?.id === g.id && <GroupMenu title={gl(g)} items={all} at={menu} onClose={closeMenu} />}
              {open && all.length > 1 && (
                <div className="nav-sub">
                  {shown.map((p) => (
                    <button
                      key={p}
                      className={`nav-item sub${menuPage === p ? " active" : ""}`}
                      onClick={() => navigate(p)}
                      aria-current={menuPage === p ? "page" : undefined}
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
                  {more > 0 && (
                    <button className="nav-item sub nav-more" onClick={(e) => openMenu(g.id, e.currentTarget)} aria-haspopup="dialog">
                      <span className="nav-text">{t("side.more", { n: more })}</span>
                    </button>
                  )}
                </div>
              )}
            </div>
          );
        })}
      </nav>
      {wsOpen && !collapsed && <Workspaces />}
      <div className="sidebar-foot">
        {/* Alleen pictogrammen: geen ruimte; de weergave kies je dan via de profielknop (Modus). */}
        {!iconOnly && (
          <div className="view-switch" role="group" aria-label={t("side.viewGroup")}>
            <span className="view-switch-label">{t("side.view")}</span>
            <div>
              <button className={simple ? "on" : ""} aria-pressed={simple} onClick={() => void setSimple(true)} title={t("side.simpleHint")}>
                {t("side.simple")}
              </button>
              <button className={simple ? "" : "on"} aria-pressed={!simple} onClick={() => void setSimple(false)} title={t("side.allHint")}>
                {t("side.all")}
              </button>
            </div>
          </div>
        )}
        <SystemCard />
        <button
          className="nav-item collapse-btn"
          onClick={() => setWeergave({ sidebar_collapsed: !collapsed })}
          aria-label={collapsed ? t("side.expand") : t("side.collapse")}
          title={collapsed ? t("side.expand") : t("side.collapse")}
        >
          {collapsed ? <ChevronsRight size={18} aria-hidden /> : <ChevronsLeft size={18} aria-hidden />}
          <span className="nav-text">{t("side.collapseShort")}</span>
        </button>
      </div>
    </aside>
  );
}
