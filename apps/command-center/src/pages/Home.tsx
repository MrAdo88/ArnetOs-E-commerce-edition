import { useCallback, useMemo, useState } from "react";
import {
  ArrowRight,
  AudioLines,
  Bot,
  CalendarDays,
  ChartColumn,
  Check,
  CircleCheck,
  FileText,
  Layers,
  Moon,
  Plus,
  ShoppingCart,
  SquareCheckBig,
  SquarePlay,
  Sun,
  Target,
  Trash2,
  TrendingUp,
  TriangleAlert,
  Zap,
  type LucideIcon,
} from "lucide-react";
import { useApp } from "../App";
import { AgentAvatar, agentState, type AgentState } from "../components/AgentAvatar";
import { errorText } from "../lib/api";
import { formatMoney } from "../lib/format";
import { usePolled } from "../lib/hooks";
import type { Page } from "../lib/navigatie";
import { greeting } from "../lib/rules";
import { HomeMore } from "./HomeMore";
import { DashboardBrowser } from "./DashboardBrowser";
import { useNeuralSources, type NeuralSources } from "../components/NeuralWeb";
import { Sessions } from "./Sessions";
import { VoicePerformance } from "../components/VoicePerformance";
import type { DashboardKpis, Todo } from "../lib/types";

// Command Workspace-dashboard (B92): het goedgekeurde ontwerp, met alleen echte gegevens.
// Geen koppeling = "Nog niet gekoppeld" met een knop; demo-gegevens heten zichtbaar "Demo".

export function ago(iso: string): string {
  const m = Math.max(0, Math.floor((Date.now() - Date.parse(iso)) / 60000));
  if (m < 1) return "zojuist";
  if (m < 60) return `${m} min geleden`;
  const h = Math.floor(m / 60);
  if (h < 24) return `${h} uur geleden`;
  const d = Math.floor(h / 24);
  return d === 1 ? "gisteren" : `${d} dagen geleden`;
}

const DAYS = ["Zo", "Ma", "Di", "Wo", "Do", "Vr", "Za"];
const MONTHS = ["jan", "feb", "mrt", "apr", "mei", "jun", "jul", "aug", "sep", "okt", "nov", "dec"];
const localDay = (d: Date) => `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
const shortDay = (iso: string) => {
  const [, m, d] = iso.split("-").map(Number);
  return `${d} ${MONTHS[m - 1]}`;
};

function Hero({ demo }: { demo: boolean }) {
  const { weergave, setWeergave, settings } = useApp();
  const now = new Date();
  const light = weergave.theme === "licht";
  const name = weergave.display_name || settings?.company_name || "";
  const day = now.getHours() >= 6 && now.getHours() < 19;
  return (
    <header className="cw-hero">
      <div className="cw-earth" aria-hidden />
      {day ? <Sun size={44} color="#fbbf24" className="cw-sun" aria-hidden /> : <Moon size={40} color="#c7d2fe" className="cw-sun" aria-hidden />}
      <div className="cw-greet">
        <h1>
          {greeting(now.getHours())}
          {name ? `, ${name}` : ""} <span aria-hidden>👋</span>
        </h1>
        <p>Jouw AI business team staat klaar.</p>
        {demo && (
          <p className="cw-demo-note" role="note">
            <span className="badge demo">Demo</span> Voorbeeldcijfers; koppel je webshop voor je echte omzet.
          </p>
        )}
      </div>
      <span className="cw-date">
        <CalendarDays size={18} aria-hidden /> {DAYS[now.getDay()]} {now.getDate()} {MONTHS[now.getMonth()]} {now.getFullYear()}
      </span>
      <div className="cw-theme" role="group" aria-label="Kleur van het midden">
        <button aria-pressed={light} aria-label="Licht midden" onClick={() => setWeergave({ theme: "licht" })}>
          <Sun size={18} aria-hidden />
        </button>
        <button aria-pressed={!light} aria-label="Donker midden" onClick={() => setWeergave({ theme: "donker" })}>
          <Moon size={18} aria-hidden />
        </button>
      </div>
    </header>
  );
}

const TILES: [string, LucideIcon, string, Page[]][] = [
  ["E-commerce", ShoppingCart, "#b46cff", ["webshop", "dropshipping"]],
  ["Content", SquarePlay, "#ff4d5a", ["video", "creative"]],
  ["Marketing", Target, "#38bdf8", ["marketing", "growth"]],
  ["AI Agents", Bot, "#a78bfa", ["workspace"]],
  ["Analytics", ChartColumn, "#4ade80", ["growth", "marketing"]],
  ["Projecten", Layers, "#60a5fa", ["projects"]],
  ["Automatiseren", Zap, "#fbbf24", ["automations"]],
  ["Meer Apps", Plus, "#cbd5e1", ["launcher"]],
];

function Tiles() {
  const { navigate, allPages } = useApp();
  return (
    <nav className="cw-tiles" aria-label="Apps">
      {TILES.map(([label, Icon, color, targets]) => {
        const to = targets.find((p) => allPages.includes(p)) ?? "launcher";
        return (
          <button key={label} className="cw-tile" onClick={() => navigate(to)} style={{ ["--tile" as string]: color }}>
            <span className="cw-tile-icon">
              <Icon size={34} color={color} strokeWidth={2.2} aria-hidden />
            </span>
            {label}
          </button>
        );
      })}
    </nav>
  );
}

/** Verschil in procenten t.o.v. de vorige periode; alleen als die echt bekend is. */
function delta(now: number | null, prev: number | null): string | null {
  if (now === null || prev === null || prev === 0) return null;
  const pct = ((now - prev) / prev) * 100;
  return `${pct >= 0 ? "+" : ""}${pct.toLocaleString("nl-NL", { maximumFractionDigits: 1 })}%`;
}

/** Demo-modus zonder echte webshop: duidelijk gemarkeerde voorbeeldcijfers. */
const DEMO: DashboardKpis = {
  shop_linked: true,
  currency: "EUR",
  last_shop_sync: null,
  revenue_30d: 8642000,
  orders_30d: 1842,
  revenue_prev_30d: 6925000,
  orders_prev_30d: 1552,
  revenue_series: Array.from({ length: 30 }, (_, i) => {
    const d = new Date();
    d.setDate(d.getDate() - (29 - i));
    return { day: localDay(d), cents: Math.round((180000 + i * 9000 + Math.sin(i / 2) * 40000) * 1) };
  }),
  analytics_linked: true,
  conversion_pct: 3.92,
  conversion_period: null,
  automations_active: 0,
  automations_total: 0,
  ai_cents_month: 0,
  ai_budget_month: null,
};

function useKpis(days: number) {
  const { backend, settings } = useApp();
  const real = usePolled(useCallback(() => backend.dashboardKpis(days), [backend, days]), 60000);
  const demo = !!settings?.demo_mode && real.data !== null && !real.data.shop_linked;
  const data = demo && real.data ? { ...DEMO, automations_active: real.data.automations_active, automations_total: real.data.automations_total, revenue_series: DEMO.revenue_series.slice(-days) } : real.data;
  // Gekoppeld volgens de kern (niet de demo-cijfers).
  return { data, demo, error: real.error, shopLinked: real.data ? real.data.shop_linked : null };
}

function Kpi({ icon: Icon, color, label, value, sub, connect, demo }: { icon: LucideIcon; color: string; label: string; value: string | null; sub: string | null; connect?: { label: string; onClick: () => void }; /** Voorbeeldcijfer: het label staat bij het getal zelf, niet alleen bovenaan de pagina. */ demo?: boolean }) {
  return (
    <div className="cw-kpi">
      <Icon size={34} color={color} strokeWidth={2.2} aria-hidden />
      <div>
        <small>
          {label}
          {demo && value !== null && <span className="badge demo cw-demo-tag">Voorbeeld</span>}
        </small>
        {value === null ? (
          <div className="cw-kpi-empty">
            <b>Nog niet gekoppeld</b>
            {connect && (
              <button className="link" onClick={connect.onClick}>
                {connect.label}
              </button>
            )}
          </div>
        ) : (
          <div className="cw-kpi-val">
            <b>{value}</b>
            {sub && <span className={`cw-delta${sub.startsWith("-") ? " down" : ""}`}>{sub}</span>}
          </div>
        )}
      </div>
    </div>
  );
}

function Kpis({ k, demo }: { k: DashboardKpis | null; demo: boolean }) {
  const { navigate } = useApp();
  if (!k) return <div className="cw-kpis" aria-busy="true" />;
  const money = (c: number | null) => (c === null ? null : formatMoney(c, k.currency).replace(/,00$/, ""));
  return (
    <section className="cw-kpis" aria-label="Kerncijfers">
      <Kpi icon={TrendingUp} color="#22c55e" label="Omzet (30 dagen)" demo={demo} value={money(k.revenue_30d)} sub={delta(k.revenue_30d, k.revenue_prev_30d)} connect={{ label: "Webshop koppelen", onClick: () => navigate("settings", "webshop") }} />
      <Kpi icon={ShoppingCart} color="#3b82f6" label="Bestellingen" demo={demo} value={k.orders_30d === null ? null : k.orders_30d.toLocaleString("nl-NL")} sub={delta(k.orders_30d, k.orders_prev_30d)} connect={{ label: "Webshop koppelen", onClick: () => navigate("settings", "webshop") }} />
      <Kpi
        icon={Target}
        color="#a855f7"
        label="Conversie"
        demo={demo}
        value={k.conversion_pct === null ? null : `${k.conversion_pct.toLocaleString("nl-NL", { minimumFractionDigits: 2, maximumFractionDigits: 2 })}%`}
        sub={null}
       
        connect={{ label: k.analytics_linked ? "Nog geen bezoekers gemeten" : "Analytics koppelen", onClick: () => navigate("marketing") }}
      />
      <Kpi icon={Zap} color="#f59e0b" label="Automatiseringen" value={String(k.automations_active)} sub={k.automations_active > 0 ? "● Actief" : null} />
    </section>
  );
}

function RevenueChart({ k, days, setDays, demo }: { k: DashboardKpis | null; days: number; setDays: (d: number) => void; demo: boolean }) {
  const { navigate } = useApp();
  const series = k?.revenue_series ?? [];
  const W = 460,
    H = 150,
    x0 = 46,
    top = 8;
  const max = Math.max(1, ...series.map((s) => s.cents));
  const step = max <= 1000000 ? 200000 : max <= 10000000 ? 2000000 : 20000000;
  const ceil = Math.ceil(max / step) * step;
  const px = (i: number) => x0 + (i / Math.max(1, series.length - 1)) * (W - x0 - 8);
  const py = (c: number) => top + H - (c / ceil) * H;
  const pts = series.map((s, i) => `${px(i)},${py(s.cents)}`).join(" ");
  const ticks = Array.from({ length: 6 }, (_, i) => (ceil / 5) * i);
  const labelEvery = Math.max(1, Math.round(series.length / 7));
  const euro = (c: number) => (c >= 100000 ? `€${Math.round(c / 100000)}K` : `€${Math.round(c / 100)}`);
  return (
    <section className="cw-card" aria-label="Omzetontwikkeling">
      <div className="cw-card-hd">
        <h2>
          Omzetontwikkeling
          {demo && series.length > 0 && <span className="badge demo cw-demo-tag">Voorbeeld</span>}
        </h2>
        <select aria-label="Periode" value={days} onChange={(e) => setDays(Number(e.target.value))}>
          <option value={7}>7 dagen</option>
          <option value={30}>30 dagen</option>
          <option value={60}>60 dagen</option>
        </select>
      </div>
      {!k ? (
        <div className="cw-chart-empty">Laden…</div>
      ) : !k.shop_linked || series.length === 0 ? (
        <div className="cw-chart-empty">
          <ShoppingCart size={30} aria-hidden />
          <p>
            <b>Nog geen omzetgegevens</b>
            <br />
            Koppel je webshop, dan zie je hier je omzet per dag.
          </p>
          <button className="btn primary small" onClick={() => navigate("settings", "webshop")}>
            Webshop koppelen
          </button>
        </div>
      ) : (
        <svg viewBox={`0 0 ${W} ${H + 30}`} className="cw-chart" role="img" aria-label={`Omzet per dag, laatste ${days} dagen`}>
          <defs>
            <linearGradient id="cw-area" x1="0" y1="0" x2="0" y2="1">
              <stop stopColor="#7c5cff" stopOpacity=".55" />
              <stop offset="1" stopColor="#3b82f6" stopOpacity=".04" />
            </linearGradient>
          </defs>
          {ticks.map((t) => (
            <g key={t}>
              <line x1={x0} x2={W} y1={py(t)} y2={py(t)} className="grid" />
              <text x={x0 - 6} y={py(t) + 4} textAnchor="end">
                {euro(t)}
              </text>
            </g>
          ))}
          {series.map((s, i) =>
            (i % labelEvery === 0 && series.length - 1 - i >= labelEvery / 2) || i === series.length - 1 ? (
              <text key={s.day} x={px(i)} y={top + H + 18} textAnchor="middle">
                {shortDay(s.day)}
              </text>
            ) : null,
          )}
          <polygon points={`${px(0)},${py(0)} ${pts} ${px(series.length - 1)},${py(0)}`} fill="url(#cw-area)" />
          <polyline points={pts} fill="none" stroke="#8b7bff" strokeWidth="2.5" />
          {series.map((s, i) =>
            i % labelEvery === 0 || i === series.length - 1 ? (
              <circle key={s.day} cx={px(i)} cy={py(s.cents)} r="4" className="dot">
                <title>
                  {shortDay(s.day)}: {formatMoney(s.cents, k.currency)}
                </title>
              </circle>
            ) : null,
          )}
        </svg>
      )}
    </section>
  );
}

function dueLabel(t: Todo): [string, string] {
  if (t.done_at) return ["Klaar", "klaar"];
  if (!t.due) return ["Geen dag", "later"];
  const today = localDay(new Date());
  const tomorrow = localDay(new Date(Date.now() + 86400000));
  if (t.due < today) return ["Te laat", "laat"];
  if (t.due === today) return ["Vandaag", "vandaag"];
  if (t.due === tomorrow) return ["Morgen", "morgen"];
  return [shortDay(t.due), "later"];
}

/** Mijn Taken (B92): je eigen lijstje; afvinken wordt meteen bewaard. */
function MyTasks() {
  const { backend } = useApp();
  const list = usePolled(useCallback(() => backend.todosList(), [backend]), 30000);
  const [all, setAll] = useState(false);
  const [onlyUrgent, setOnlyUrgent] = useState(false);
  const [title, setTitle] = useState("");
  const [due, setDue] = useState<"vandaag" | "morgen" | "geen">("vandaag");
  const [error, setError] = useState<string | null>(null);
  const run = async (f: () => Promise<unknown>) => {
    setError(null);
    try {
      await f();
      list.reload();
    } catch (e) {
      setError(errorText(e));
    }
  };
  const todos = list.data ?? [];
  const today = localDay(new Date());
  const overdueTodos = todos.filter((t) => !t.done_at && t.due && t.due < today);
  const todayTodos = todos.filter((t) => !t.done_at && t.due === today);
  const urgentTodos = [...overdueTodos, ...todayTodos];
  const filteringUrgent = onlyUrgent && urgentTodos.length > 0;
  const shown = filteringUrgent ? urgentTodos : all ? todos : todos.slice(0, 4);
  const add = () =>
    run(async () => {
      const d = due === "geen" ? null : localDay(new Date(Date.now() + (due === "morgen" ? 86400000 : 0)));
      await backend.todoAdd(title, d);
      setTitle("");
    });
  return (
    <section className="cw-card" aria-label="Mijn Taken">
      <div className="cw-card-hd">
        <h2>
          <SquareCheckBig size={22} color="#3b82f6" aria-hidden /> Mijn Taken
        </h2>
        {todos.length > 4 && (
          <button className="cw-more" onClick={() => setAll(!all)}>
            {all ? "Minder" : `Alles bekijken (${todos.length})`} <ArrowRight size={14} aria-hidden />
          </button>
        )}
      </div>
      {list.data && todos.length === 0 && <p className="cw-empty">Nog geen taken. Zet hieronder wat je niet wilt vergeten.</p>}
      {urgentTodos.length > 0 && (
        <div className="row between wrap" role="status" aria-label="Dringende eigen taken">
          <span className="muted small-text">
            <strong>
              {[
                overdueTodos.length > 0 ? `${overdueTodos.length} te laat` : "",
                todayTodos.length > 0 ? `${todayTodos.length} voor vandaag` : "",
              ]
                .filter(Boolean)
                .join(" · ")}
            </strong>{" "}
            — ARNET vinkt nooit zelf je eigen taken af.
          </span>
          <button type="button" className="btn ghost small" onClick={() => setOnlyUrgent((v) => !v)}>
            {filteringUrgent ? "Alle taken tonen" : `Alleen te laat & vandaag tonen (${urgentTodos.length})`}
          </button>
        </div>
      )}
      <ul className="cw-todos">
        {shown.map((t) => {
          const [label, tone] = dueLabel(t);
          return (
            <li key={t.id} className={t.done_at ? "done" : ""}>
              <label>
                <input type="checkbox" checked={!!t.done_at} onChange={(e) => void run(() => backend.todoDone(t.id, e.target.checked))} />
                <span className="cw-check" aria-hidden>
                  {t.done_at && <Check size={13} strokeWidth={3} />}
                </span>
                <span className="cw-todo-title">{t.title}</span>
              </label>
              <span className={`cw-pill ${tone}`}>{label}</span>
              <button className="icon-btn small cw-todo-del" onClick={() => void run(() => backend.todoDelete(t.id))} aria-label={`Taak verwijderen: ${t.title}`}>
                <Trash2 size={14} aria-hidden />
              </button>
            </li>
          );
        })}
      </ul>
      <form
        className="cw-todo-add"
        onSubmit={(e) => {
          e.preventDefault();
          if (title.trim()) void add();
        }}
      >
        <Plus size={16} aria-hidden />
        <input aria-label="Nieuwe taak" placeholder="Nieuwe taak toevoegen…" value={title} maxLength={200} onChange={(e) => setTitle(e.target.value)} />
        <select aria-label="Wanneer" value={due} onChange={(e) => setDue(e.target.value as typeof due)}>
          <option value="vandaag">Vandaag</option>
          <option value="morgen">Morgen</option>
          <option value="geen">Geen dag</option>
        </select>
        <button className="btn primary small" disabled={!title.trim()}>
          Toevoegen
        </button>
      </form>
      {error && (
        <p className="error-text small-text" role="alert">
          {error}
        </p>
      )}
    </section>
  );
}

const STATE_PILL: Record<AgentState, [string, string]> = {
  bezig: ["Werkt", "werkt"],
  wacht: ["Wacht", "wacht"],
  letop: ["Let op", "letop"],
  rust: ["Actief", "actief"],
  gepauzeerd: ["Gepauzeerd", "uit"],
  voltooid: ["Klaar", "actief"],
};

/** Actieve Agents: het echte team; klik = gesprek met die agent rechts. */
/** Gebruikt dezelfde gegevens als het neurale web (geen dubbele aanvragen). */
function ActiveAgents({ src }: { src: NeuralSources }) {
  const { stop, navigate, openRail } = useApp();
  const agents = { data: src.agents };
  const work = { data: src.work };
  const tasks = { data: src.tasks };
  const approvals = { data: src.approvals };
  const order: AgentState[] = ["wacht", "letop", "bezig", "voltooid", "rust", "gepauzeerd"];
  const rows = useMemo(
    () =>
      (agents.data ?? [])
        .map((a) => ({ a, s: agentState(a, work.data ?? [], tasks.data ?? [], approvals.data ?? [], stop) }))
        .sort((x, y) => order.indexOf(x.s) - order.indexOf(y.s) || x.a.name.localeCompare(y.a.name)),
    [agents.data, work.data, tasks.data, approvals.data, stop],
  );
  const busy = rows.filter((r) => r.s === "bezig" || r.s === "wacht").length;
  return (
    <section className="cw-card" aria-label="Actieve Agents">
      <div className="cw-card-hd">
        <h2>
          <Bot size={22} color="#60a5fa" aria-hidden /> Actieve Agents ({busy})
        </h2>
        <button className="cw-more" onClick={() => navigate("workspace")}>
          Alles bekijken <ArrowRight size={14} aria-hidden />
        </button>
      </div>
      <div className="cw-agents">
        {rows.slice(0, 3).map(({ a, s }) => {
          const [label, tone] = STATE_PILL[s];
          return (
            <button key={a.id} className="cw-agent" onClick={() => openRail(a.id)} aria-label={`Gesprek met ${a.name} (${label})`}>
              <AgentAvatar agentId={a.id} avatarId={a.avatar} status={s} size={128} />
              <b>{a.name}</b>
              <span className={`cw-state ${tone}`}>{label}</span>
            </button>
          );
        })}
        <button className="cw-agent add" onClick={() => navigate("agents")}>
          <Plus size={26} aria-hidden />
          Agent toevoegen
        </button>
      </div>
    </section>
  );
}

function actionIcon(action: string): [LucideIcon, string] {
  const a = action.toLowerCase();
  if (a.includes("bestelling") || a.includes("shopify") || a.includes("webshop")) return [ShoppingCart, "#8b5cf6"];
  if (a.includes("automatisering") || a.includes("runtime")) return [Zap, "#f59e0b"];
  if (a.includes("afgerond") || a.includes("goedgekeurd") || a.includes("klaar") || a.includes("afgevinkt")) return [CircleCheck, "#22c55e"];
  if (a.includes("noodstop") || a.includes("mislukt") || a.includes("fout")) return [TriangleAlert, "#ef4444"];
  if (a.includes("factuur")) return [FileText, "#0ea5e9"];
  return [AudioLines, "#60a5fa"];
}

/** Recente Activiteit uit het echte actielogboek; klik = details. */
function RecentActivity({ src }: { src: NeuralSources }) {
  const { navigate } = useApp();
  const log = { data: src.log };
  const [open, setOpen] = useState<number | null>(null);
  return (
    <section className="cw-card" aria-label="Recente Activiteit">
      <div className="cw-card-hd">
        <h2>
          <AudioLines size={22} color="#60a5fa" aria-hidden /> Recente Activiteit
        </h2>
        <button className="cw-more" onClick={() => navigate("log")}>
          Alles bekijken <ArrowRight size={14} aria-hidden />
        </button>
      </div>
      {log.data && log.data.length === 0 && <p className="cw-empty">Nog niets gebeurd.</p>}
      <ul className="cw-activity">
        {(log.data ?? []).slice(0, 4).map((e, i) => {
          const [Icon, color] = actionIcon(e.action);
          return (
            <li key={`${e.time}-${i}`}>
              <button onClick={() => setOpen(open === i ? null : i)} aria-expanded={open === i}>
                <Icon size={19} color={color} aria-hidden />
                <span className="cw-act-text">{e.action}</span>
                <time dateTime={e.time}>{ago(e.time)}</time>
              </button>
              {open === i && (
                <p className="cw-act-detail">
                  {e.actor} · {e.detail || "geen details"}
                </p>
              )}
            </li>
          );
        })}
      </ul>
    </section>
  );
}

export function Home() {
  const [days, setDays] = useState(30);
  const { data, demo, error, shopLinked } = useKpis(days);
  const src = useNeuralSources(shopLinked);
  const { weergave } = useApp();
  return (
    <div className="cw">
      {/* B263 (founder): de werkplek-chat staat waar het neurale web stond; het web staat nu in de rechterbalk. */}
      <section className="cw-workspace" aria-label="Werkplek met ARIA">
        <Hero demo={demo} />
        <Sessions embedded />
        <Tiles />
      </section>
      {/* Volledige ARNET Browser direct onder het neurale web (founder, 19-11); verbergen kan via Home aanpassen. */}
      {!weergave.hidden_blocks.includes("browser") && <DashboardBrowser />}
      <div className="cw-body">
        {error && <div className="error-banner">{error}</div>}
        <VoicePerformance />
        <Kpis k={data} demo={demo} />
        <div className="cw-row">
          <RevenueChart k={data} days={days} setDays={setDays} demo={demo} />
          <MyTasks />
        </div>
        <div className="cw-row">
          <ActiveAgents src={src} />
          <RecentActivity src={src} />
        </div>
        <HomeMore />
      </div>
    </div>
  );
}
