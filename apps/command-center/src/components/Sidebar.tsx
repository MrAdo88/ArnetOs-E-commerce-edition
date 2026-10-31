import { ChevronsLeft, ChevronsRight, Pin } from "lucide-react";
import { useApp } from "../App";
import { GROUPS, groupOf, PAGES, type Page } from "../lib/navigatie";
import { recentPages } from "../lib/recent";
import { ProfileMenu } from "./ProfileMenu";

/** Logo: gestileerde A (eigen tekening). */
export function Logo({ size = 32 }: { size?: number }) {
  return (
    <svg width={size} height={size} viewBox="0 0 34 34" aria-hidden>
      <defs>
        <linearGradient id="arnet-logo" x1="0" y1="0" x2="1" y2="1">
          <stop offset="0" stopColor="#60a5fa" />
          <stop offset="1" stopColor="var(--violet, #3b82f6)" />
        </linearGradient>
      </defs>
      <path d="M17 3 L31 31 H24 L17 16 L10 31 H3 Z" fill="url(#arnet-logo)" />
      <path d="M6 21 Q17 14 28 21" stroke="#93c5fd" strokeWidth="2.4" fill="none" />
    </svg>
  );
}

/**
 * Zijbalk met zeven hoofdgroepen (B73). De groep van de huidige pagina klapt open en toont zijn
 * pagina's; vastgepinde en laatst gebruikte apps staan eronder. Inklappen: alleen iconen.
 */
export function Sidebar({ editionPages }: { editionPages: Page[] }) {
  const { page, pages, navigate, pendingApprovals, weergave, setWeergave, edition } = useApp();
  const recent = recentPages();
  const current = groupOf(page);
  const collapsed = weergave.sidebar_collapsed;
  const pinned = weergave.pinned.filter((p): p is Page => p in PAGES && editionPages.includes(p as Page)).slice(0, 6);
  const recentList = recent.filter((p) => editionPages.includes(p) && !pinned.includes(p) && p !== page).slice(0, 3);

  return (
    <aside className="sidebar">
      <div className="brand">
        <Logo />
        <div className="brand-text">
          <div className="brand-name">
            ARNET <span>OS</span>
          </div>
          {edition && <div className="brand-sub">{edition.name}</div>}
        </div>
      </div>
      <nav aria-label="Hoofdmenu">
        {GROUPS.map((g) => {
          const visible = g.pages.filter((p) => pages.includes(p));
          if (visible.length === 0) return null;
          const open = g.id === current.id;
          const Icon = g.icon;
          const count = g.id === "activity" && pendingApprovals ? pendingApprovals : 0;
          return (
            <div key={g.id} className="nav-group">
              <button
                className={`nav-item group${open ? " active" : ""}`}
                onClick={() => navigate(visible[0])}
                aria-current={open && visible.length === 1 ? "page" : undefined}
                aria-expanded={visible.length > 1 ? open : undefined}
                aria-label={count > 0 ? `${g.label}, ${count} wachtend` : undefined}
                title={collapsed ? g.label : undefined}
              >
                <Icon size={20} aria-hidden />
                <span className="nav-text">{g.label}</span>
                {count > 0 && (
                  <span className="nav-count" aria-hidden>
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
                      aria-label={p === "approvals" && pendingApprovals ? `${PAGES[p].label}, ${pendingApprovals} wachtend` : undefined}
                    >
                      <span className="nav-text">{PAGES[p].label}</span>
                      {p === "approvals" && pendingApprovals ? (
                        <span className="nav-count" aria-hidden>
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
              const Icon = PAGES[p].icon;
              return (
                <button key={p} className="nav-item" onClick={() => navigate(p)} aria-label={`${PAGES[p].label} (vastgepind)`} title={collapsed ? PAGES[p].label : undefined}>
                  <Icon size={17} aria-hidden />
                  <span className="nav-text">{PAGES[p].label}</span>
                  <Pin size={12} className="nav-pin" aria-hidden />
                </button>
              );
            })}
          </>
        )}
        {recentList.length > 0 && !collapsed && (
          <>
            <div className="nav-label">Recent</div>
            {recentList.map((p) => {
              const Icon = PAGES[p].icon;
              return (
                <button key={p} className="nav-item" onClick={() => navigate(p)} aria-label={`${PAGES[p].label} (recent)`}>
                  <Icon size={17} aria-hidden />
                  <span className="nav-text">{PAGES[p].label}</span>
                </button>
              );
            })}
          </>
        )}
      </nav>
      <div className="sidebar-foot">
        <button
          className="nav-item"
          onClick={() => setWeergave({ sidebar_collapsed: !collapsed })}
          aria-label={collapsed ? "Zijbalk uitklappen" : "Zijbalk inklappen"}
          title={collapsed ? "Zijbalk uitklappen" : "Zijbalk inklappen"}
        >
          {collapsed ? <ChevronsRight size={18} aria-hidden /> : <ChevronsLeft size={18} aria-hidden />}
          <span className="nav-text">Inklappen</span>
        </button>
        <ProfileMenu />
        <div className="sidebar-version profile-text">ARNET OS {edition?.version ?? "1.0"}</div>
      </div>
    </aside>
  );
}
