import { useCallback, useState } from "react";
import { ChartColumn, FolderOpen, Globe, House, Lightbulb, LayoutGrid, Bot, SquarePlay, Sparkles, X } from "lucide-react";
import { useApp } from "../App";
import { usePolled } from "../lib/hooks";
import { groupOf, type Page } from "../lib/navigatie";

/** Het kleine ARNET-robotje (B92): eigen vectortekening, scherp op elk scherm. */
export function Mascot({ size = 96 }: { size?: number }) {
  return (
    <svg width={size} height={size * 1.15} viewBox="0 0 100 115" aria-hidden className="mascot-svg">
      <defs>
        <linearGradient id="m-body" x1="0" y1="0" x2="0" y2="1">
          <stop stopColor="#ffffff" />
          <stop offset="1" stopColor="#c9d6ee" />
        </linearGradient>
        <radialGradient id="m-eye">
          <stop stopColor="#bff6ff" />
          <stop offset="1" stopColor="#21b8ff" />
        </radialGradient>
      </defs>
      <ellipse cx="50" cy="110" rx="26" ry="4" fill="#3b82f6" opacity=".35" />
      <rect x="22" y="62" width="56" height="40" rx="18" fill="url(#m-body)" />
      <path d="M44 74 L50 62 L56 74 L53 74 L50 68 L47 74Z" fill="#3b6dff" />
      <circle cx="50" cy="82" r="9" fill="#1f3b8f" />
      <path d="M45 87 L50 76 L55 87 L52.5 87 L50 82 L47.5 87Z" fill="#7dd3fc" />
      <rect x="10" y="68" width="12" height="24" rx="6" fill="url(#m-body)" />
      <rect x="78" y="62" width="12" height="22" rx="6" fill="url(#m-body)" transform="rotate(-25 84 73)" />
      <rect x="14" y="10" width="72" height="54" rx="26" fill="url(#m-body)" />
      <rect x="22" y="20" width="56" height="36" rx="18" fill="#0b1640" />
      <ellipse cx="38" cy="38" rx="7" ry="8" fill="url(#m-eye)" className="mascot-eye" />
      <ellipse cx="62" cy="38" rx="7" ry="8" fill="url(#m-eye)" className="mascot-eye" />
      <path d="M44 48 Q50 52 56 48" stroke="#7dd3fc" strokeWidth="2.4" fill="none" strokeLinecap="round" />
      <rect x="8" y="30" width="7" height="16" rx="3.5" fill="#3b82f6" />
      <rect x="85" y="30" width="7" height="16" rx="3.5" fill="#3b82f6" />
    </svg>
  );
}

interface Tip {
  key: string;
  text: string;
  action?: { label: string; page: Page };
}

const TIP_KEY = "arnet.tip.weg";

function dismissed(): string[] {
  try {
    return JSON.parse(localStorage.getItem(TIP_KEY) ?? "[]") as string[];
  } catch {
    return [];
  }
}

/** Eén korte, eerlijke tip die past bij wat er nu speelt; weg te klikken (per tip). */
function useTip(): [Tip | null, () => void] {
  const { backend, pendingApprovals, settings, allPages, weergave } = useApp();
  const kpis = usePolled(useCallback(() => backend.dashboardKpis(30), [backend]), 60000);
  const [gone, setGone] = useState<string[]>(dismissed);
  const aria = weergave.assistant_name;
  const tips: Tip[] = [];
  if (pendingApprovals) tips.push({ key: `goedkeuring-${pendingApprovals}`, text: `Er ${pendingApprovals === 1 ? "wacht 1 actie" : `wachten ${pendingApprovals} acties`} op jouw goedkeuring.`, action: { label: "Bekijken", page: "approvals" } });
  if (settings && !settings.ai_provider) tips.push({ key: "ai", text: `Kies je AI (gratis op je eigen computer kan ook), dan kan ${aria} je echt helpen.`, action: { label: "AI kiezen", page: "aiconnect" } });
  if (kpis.data && !kpis.data.shop_linked && allPages.includes("webshop")) tips.push({ key: "webshop", text: "Koppel je webshop, dan zie je hier je echte omzet en bestellingen.", action: { label: "Koppelen", page: "settings" } });
  if (kpis.data && kpis.data.automations_total === 0) tips.push({ key: "automatiseren", text: `Automatiseer terugkerend werk: zeg tegen ${aria} "iedere maandag om 9 uur een salesoverzicht".`, action: { label: "Automatiseringen", page: "automations" } });
  const tip = tips.find((t) => !gone.includes(t.key)) ?? null;
  const dismiss = () => {
    if (!tip) return;
    const next = [...gone, tip.key];
    setGone(next);
    try {
      localStorage.setItem(TIP_KEY, JSON.stringify(next.slice(-50)));
    } catch {
      /* geen opslag: alleen voor deze sessie weg */
    }
  };
  return [tip, dismiss];
}

const ITEMS: [string, typeof House, Page[]][] = [
  ["Home", House, ["dashboard"]],
  ["Apps", LayoutGrid, ["launcher"]],
  ["Browser", Globe, ["browser"]],
  ["Bestanden", FolderOpen, ["files"]],
  ["Agents", Bot, ["workspace"]],
  ["Analytics", ChartColumn, ["growth", "marketing"]],
  ["Studio", SquarePlay, ["creative", "video"]],
];

/** Zwevende dock onderaan (B92) met het robotje, een tip van ARIA en Snelle Opdrachten. */
export function Dock() {
  const { page, navigate, allPages, openSearch, weergave } = useApp();
  const [tip, dismiss] = useTip();
  const current = groupOf(page).id;
  return (
    <div className="dock-zone">
      {page === "dashboard" && (
        <div className="mascot">
          <Mascot />
          {tip && (
            <div className="tip" role="note" aria-label={`Tip van ${weergave.assistant_name}`}>
              <b>
                <Lightbulb size={15} color="#fbbf24" aria-hidden /> Tip van {weergave.assistant_name}
              </b>
              <span>{tip.text}</span>
              {tip.action && (
                <button className="link" onClick={() => navigate(tip.action!.page)}>
                  {tip.action.label}
                </button>
              )}
              <button className="tip-close" onClick={dismiss} aria-label="Tip wegklikken">
                <X size={14} aria-hidden />
              </button>
            </div>
          )}
        </div>
      )}
      <div className="dock-bar">
      <nav className="dock" aria-label="Snelle navigatie">
        {ITEMS.map(([label, Icon, targets]) => {
          const target = targets.find((p) => allPages.includes(p));
          if (!target) return null;
          const on = target === page || (label !== "Home" && groupOf(target).id === current && targets.includes(page));
          return (
            <button key={label} className={`dk${on ? " on" : ""}`} onClick={() => navigate(target)} aria-current={on ? "page" : undefined} aria-label={`${label} (dock)`}>
              <Icon size={26} aria-hidden strokeWidth={1.8} color={label === "Studio" ? "#ff4d5a" : undefined} />
              <span>{label}</span>
            </button>
          );
        })}
      </nav>
      <button className="snel" onClick={openSearch}>
        <Sparkles size={16} aria-hidden /> Snelle Opdrachten
      </button>
      </div>
    </div>
  );
}
