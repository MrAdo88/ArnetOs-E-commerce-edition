import { useCallback, useEffect, useState } from "react";
import { ArrowDown, ArrowRight, ArrowUp, Bell, Bot, CalendarDays, CheckCircle2, ChevronRight, Circle, Eye, EyeOff, Folder, ListChecks, LayoutGrid, RotateCcw, SendHorizontal, SlidersHorizontal } from "lucide-react";
import { useApp } from "../App";
import { AgentAvatar, agentState, currentWork, STATE_LABEL, workProgress } from "../components/AgentAvatar";
import { AssistantFigure, CommandResult, useCommand } from "../components/Assistant";
import { DashboardBrowser, EditionSection, SystemSection, useAiStatus } from "./Dashboard";
import { AppTile } from "./Launcher";
import { Progress } from "./Workspace";
import { DEFAULT_QUICK, PAGES, type Page } from "../lib/navigatie";
import { DEFAULT_WEERGAVE, greeting, HOME_BLOCKS, homeSuggestions, type HomeSuggestion } from "../lib/rules";
import { usePolled } from "../lib/hooks";
import type { HomeBlock } from "../lib/types";

const BLOCK_LABEL: Record<HomeBlock, string> = {
  vandaag: "Vandaag",
  agents: "AI Agent Status",
  activiteit: "Recente activiteit",
  snelstart: "Snel starten",
  aanbevolen: "Aanbevolen voor vandaag",
  bedrijf: "Bedrijf en editie",
  systeem: "Systeemstatus en briefing",
  browser: "Browser",
};

/** De vier panelen die naast elkaar staan (de rest beslaat de volle breedte). */
const PANELS: HomeBlock[] = ["vandaag", "agents", "activiteit", "snelstart"];

function ago(iso: string): string {
  const m = Math.max(0, Math.floor((Date.now() - Date.parse(iso)) / 60000));
  if (m < 1) return "zojuist";
  if (m < 60) return `${m} ${m === 1 ? "minuut" : "minuten"} geleden`;
  const h = Math.floor(m / 60);
  if (h < 24) return `${h} uur geleden`;
  const d = Math.floor(h / 24);
  return d === 1 ? "gisteren" : `${d} dagen geleden`;
}

/** Klok die elke 20 seconden bijwerkt (tijd en datum zoals de computer ze instelt). */
function useNow() {
  const [now, setNow] = useState(() => new Date());
  useEffect(() => {
    const id = setInterval(() => setNow(new Date()), 20000);
    return () => clearInterval(id);
  }, []);
  return now;
}

/** Alle gegevens voor Home, echt en elke paar seconden ververst. */
function useHomeData() {
  const { backend, settings, allPages, stop } = useApp();
  const agents = usePolled(useCallback(() => backend.listAgents(), [backend]), 5000);
  const work = usePolled(useCallback(() => backend.workList(), [backend]), 5000);
  const tasks = usePolled(useCallback(() => backend.listTasks(200), [backend]), 5000);
  const approvals = usePolled(useCallback(() => backend.listApprovals("wacht", 100), [backend]), 5000);
  const log = usePolled(useCallback(() => backend.readLog(6), [backend]), 8000);
  const notes = usePolled(useCallback(() => backend.listNotifications(100), [backend]), 15000);
  const projects = usePolled(useCallback(() => backend.creativeProjects(), [backend]), 30000);
  const agenda = usePolled(useCallback(() => backend.appsAgenda(1).catch(() => null), [backend]), 300000);
  const shop = usePolled(useCallback(() => backend.shopifySummary(), [backend]), 30000);
  const hasInvoices = allPages.includes("invoices");
  const invoices = usePolled(useCallback(() => (hasInvoices ? backend.invoicesList() : Promise.resolve([])), [backend, hasInvoices]), 60000);
  const ai = useAiStatus();

  const w = work.data ?? [];
  const list = agents.data ?? [];
  const states = new Map(list.map((a) => [a.id, agentState(a, w, tasks.data ?? [], approvals.data ?? [], stop)]));
  const running = w.filter((x) => x.parent_id === null && ["RUNNING", "VERIFYING", "QUEUED"].includes(x.state));
  const today = new Date().toISOString().slice(0, 10);
  const late = (invoices.data ?? []).filter((i) => i.status === "verstuurd" && i.due_date && i.due_date < today).length;
  const realShop = settings?.shopify_shop && shop.data?.last_sync ? shop.data : null;
  const dayStart = new Date();
  dayStart.setHours(0, 0, 0, 0);
  const notesToday = (notes.data ?? []).filter((n) => Date.parse(n.created_at) >= dayStart.getTime());

  const suggestions = homeSuggestions({
    pendingApprovals: approvals.data?.length ?? 0,
    agentSignals: list.filter((a) => a.signal).map((a) => ({ name: a.name, signal: a.signal! })),
    aiReady: ai.aiReady,
    lowStock: realShop?.low_stock ?? [],
    lateInvoices: late,
    shopLinked: !!settings?.shopify_shop,
    hasShopPage: allPages.includes("webshop"),
    hasInvoices: allPages.includes("invoices"),
  });

  return { agents, work, tasks, approvals, log, notesToday, notes, projects, agenda, ai, states, running, suggestions, list, w };
}

type HomeData = ReturnType<typeof useHomeData>;

function Assistant({ data, compact = false }: { data: HomeData; compact?: boolean }) {
  const { weergave, settings } = useApp();
  const cmd = useCommand();
  const [text, setText] = useState("");
  const name = weergave.assistant_name;
  const online = data.ai.aiReady;
  const n = data.suggestions.length;
  const ask = (t: string) => {
    setText(t);
    void cmd.understand(t);
  };

  return (
    <section className={`assistant${compact ? " compact" : ""}`} aria-label={`Assistent ${name}`}>
      <AssistantFigure size={compact ? 190 : 190} state={cmd.busy ? "denkt" : online === false ? "offline" : "rust"} />
      <div className="assistant-bubble">
        <div className="assistant-name">
          <b>{name}</b>
          <span className={`presence ${online ? "on" : online === false ? "off" : ""}`} aria-hidden />
          <span className="muted small-text">{online === null ? "controleren…" : online ? "online" : "AI nog niet klaar"}</span>
        </div>
        <p>
          {online === false
            ? `Kies je AI bij AI Connect, dan kan ik je helpen. Zoeken en alle knoppen werken ook zonder.`
            : n > 0
              ? `Ik heb ${n} ${n === 1 ? "suggestie" : "suggesties"} voor je vandaag.`
              : `Waar kan ik je vandaag mee helpen${settings?.company_name ? `, ${settings.company_name}` : ""}?`}
        </p>
        <form
          className="assistant-input"
          onSubmit={(e) => {
            e.preventDefault();
            if (text.trim()) void cmd.understand(text.trim());
          }}
        >
          <input size={8} value={text} onChange={(e) => setText(e.target.value)} placeholder="Stel een vraag of geef een opdracht…" aria-label={`Vraag of opdracht voor ${name}`} disabled={cmd.busy} />
          <button className="icon-btn" type="submit" disabled={cmd.busy || !text.trim()} aria-label="Versturen">
            <SendHorizontal size={17} aria-hidden />
          </button>
        </form>
        {compact && (
          <div className="quick-asks">
            <button className="btn ghost small" onClick={() => ask("Hoe ging de verkoop deze week?")}>
              Mijn verkoop
            </button>
            <button className="btn ghost small" onClick={() => ask("Welke facturen zijn te laat?")}>
              Te late facturen
            </button>
          </div>
        )}
        {cmd.busy && !cmd.proposal && <p className="muted">Even denken…</p>}
        <CommandResult cmd={cmd} />
      </div>
    </section>
  );
}

function Kpis({ data }: { data: HomeData }) {
  const { navigate, pendingApprovals } = useApp();
  const busyAgents = data.list.filter((a) => data.states.get(a.id) === "bezig").length;
  const nearly = data.running.filter((r) => (workProgress(r, data.w) ?? 0) >= 75).length;
  const projects = data.projects.data?.length;
  return (
    <div className="kpi-row">
      <button className="card kpi-tile" onClick={() => navigate("tasks")}>
        <span className="kpi-icon" style={{ background: "linear-gradient(135deg,#6366f1,#3b82f6)" }} aria-hidden>
          <ListChecks size={21} />
        </span>
        <span>
          <small>Lopende taken</small>
          <b>{data.work.data ? data.running.length : "–"}</b>
          <em className="accent-text">{nearly ? `${nearly} bijna klaar` : data.running.length ? "aan het werk" : "niets lopend"}</em>
        </span>
      </button>
      <button className="card kpi-tile" onClick={() => navigate("workspace")}>
        <span className="kpi-icon" style={{ background: "linear-gradient(135deg,#14b8a6,#0ea5e9)" }} aria-hidden>
          <Bot size={21} />
        </span>
        <span>
          <small>AI Agents</small>
          <b>
            {data.agents.data ? busyAgents : "–"}
            {data.agents.data && <span className="kpi-of"> van {data.list.length}</span>}
          </b>
          <em className="ok-text">aan het werk</em>
        </span>
      </button>
      <button className="card kpi-tile" onClick={() => navigate("projects")}>
        <span className="kpi-icon" style={{ background: "linear-gradient(135deg,#3b82f6,#2563eb)" }} aria-hidden>
          <Folder size={21} />
        </span>
        <span>
          <small>Projecten</small>
          <b>{projects ?? "–"}</b>
          <em className="muted">{projects ? "in de Creative Studio" : "nog geen projecten"}</em>
        </span>
      </button>
      <button className="card kpi-tile" onClick={() => navigate(pendingApprovals ? "approvals" : "notifications")}>
        <span className="kpi-icon" style={{ background: "linear-gradient(135deg,#f472b6,#e11d48)" }} aria-hidden>
          <Bell size={21} />
        </span>
        <span>
          <small>Meldingen</small>
          <b>{data.notes.data ? data.notesToday.length : "–"}</b>
          <em className={pendingApprovals ? "warn-text" : "muted"}>{pendingApprovals ? `${pendingApprovals} wacht${pendingApprovals === 1 ? "" : "en"} op jou` : "niets wacht op jou"}</em>
        </span>
      </button>
    </div>
  );
}

function Today({ data }: { data: HomeData }) {
  const { navigate } = useApp();
  const events = data.agenda.data?.items ?? [];
  const waiting = data.approvals.data ?? [];
  const time = (iso: string) => new Date(iso).toLocaleTimeString("nl-NL", { hour: "2-digit", minute: "2-digit" });
  return (
    <section className="card panel">
      <h2>Vandaag</h2>
      {events.length === 0 && waiting.length === 0 && (
        <p className="muted">
          Niets gepland en niets dat op je wacht.{" "}
          {data.agenda.data === null && (
            <button className="link" onClick={() => navigate("apps")}>
              Koppel je agenda
            </button>
          )}
        </p>
      )}
      <ul className="today-list">
        {events.map((e) => (
          <li key={e.id}>
            <CalendarDays size={18} className="accent-text" aria-hidden />
            <span>
              {e.title}
              <small>{e.all_day ? "hele dag" : `${time(e.start)} – ${time(e.end)}`}{e.location ? ` · ${e.location}` : ""}</small>
            </span>
          </li>
        ))}
        {waiting.slice(0, 4).map((a) => (
          <li key={a.id}>
            <Circle size={18} className="warn-text" aria-hidden />
            <button className="row-link" onClick={() => navigate("approvals")}>
              Beslissen: {a.title}
              <small>
                {a.agent_name}
                {a.demo ? " · voorbeeld" : ""}
              </small>
            </button>
          </li>
        ))}
      </ul>
    </section>
  );
}

function AgentStatus({ data }: { data: HomeData }) {
  const { navigate } = useApp();
  const order = ["wacht", "bezig", "letop", "voltooid", "gepauzeerd", "rust"];
  const list = [...data.list].sort((a, b) => order.indexOf(data.states.get(a.id)!) - order.indexOf(data.states.get(b.id)!)).slice(0, 5);
  return (
    <section className="card panel">
      <h2>
        AI Agent Status
        <button className="more" onClick={() => navigate("workspace")}>
          Alles bekijken
        </button>
      </h2>
      {!data.agents.data && <p className="muted">Laden…</p>}
      {list.map((a) => {
        const st = data.states.get(a.id)!;
        const cur = currentWork(a.id, data.w);
        const pct = cur && st === "bezig" ? workProgress(cur, data.w) : null;
        return (
          <button key={a.id} className="agent-row" onClick={() => navigate("workspace", a.id)}>
            <AgentAvatar agentId={a.id} status={st} size={38} />
            <span className="agent-row-text">
              {a.name}
              <small>{st === "rust" ? STATE_LABEL.rust : cur && st !== "wacht" ? cur.title : STATE_LABEL[st]}</small>
            </span>
            {st === "bezig" ? (
              <>
                <Progress value={pct} />
                <span className="pct">{pct === null ? "" : `${pct}%`}</span>
              </>
            ) : st === "wacht" ? (
              <span className="state-pill w">
                <i aria-hidden /> wacht
              </span>
            ) : null}
          </button>
        );
      })}
    </section>
  );
}

function RecentActivity({ data }: { data: HomeData }) {
  const { navigate } = useApp();
  const items = data.log.data ?? [];
  return (
    <section className="card panel">
      <h2>
        Recente activiteit
        <button className="more" onClick={() => navigate("log")}>
          Alles bekijken
        </button>
      </h2>
      {items.length === 0 && <p className="muted">Nog niets gebeurd.</p>}
      <ul className="activity-list">
        {items.map((l, i) => (
          <li key={i}>
            <span className={`act-icon ${l.actor === "gebruiker" ? "me" : "agent"}`} aria-hidden>
              {l.actor === "gebruiker" ? <CheckCircle2 size={16} /> : <Bot size={16} />}
            </span>
            <span className="grow">
              {l.action}
              <small>
                {l.actor === "gebruiker" ? "jij" : l.actor} · {ago(l.time)}
              </small>
            </span>
          </li>
        ))}
      </ul>
    </section>
  );
}

function QuickStart({ large = false }: { large?: boolean }) {
  const { weergave, allPages, navigate } = useApp();
  const chosen = (weergave.pinned.length ? weergave.pinned : DEFAULT_QUICK).filter((p): p is Page => p in PAGES && allPages.includes(p as Page));
  const list = chosen.slice(0, large ? 5 : 8);
  return (
    <section className={large ? "" : "card panel"}>
      {!large && (
        <h2>
          Snel starten
          <button className="more" onClick={() => navigate("launcher")}>
            Aanpassen
          </button>
        </h2>
      )}
      <div className={large ? "big-tiles" : "quick-grid"}>
        {list.map((p) => (
          <AppTile key={p} page={p} large={large} />
        ))}
        <button className={`app-tile${large ? " large" : ""}`} onClick={() => navigate("launcher")}>
          <span className="app-icon" style={{ backgroundColor: "#475569" }} aria-hidden>
            <LayoutGrid size={large ? 24 : 20} />
          </span>
          <span className="app-name">Alle apps</span>
        </button>
      </div>
    </section>
  );
}

function Suggestions({ list }: { list: HomeSuggestion[] }) {
  const { navigate } = useApp();
  if (list.length === 0) return null;
  return (
    <section>
      <h2 className="home-h2">Aanbevolen voor vandaag</h2>
      <div className="suggest-row">
        {list.map((s) => (
          <button key={s.id} className="card suggest" onClick={() => navigate(s.page as Page)}>
            <span className={`suggest-icon ${s.tone}`} aria-hidden>
              <ArrowRight size={18} />
            </span>
            <span className="grow">
              {s.title}
              <small>{s.text}</small>
            </span>
            <ChevronRight size={18} className="muted" aria-hidden />
          </button>
        ))}
      </div>
    </section>
  );
}

/** Home aanpassen: blokken verbergen en verplaatsen; standaard herstellen. Niets verandert vanzelf. */
function Customize({ onDone }: { onDone: () => void }) {
  const { weergave, setWeergave } = useApp();
  const order = weergave.block_order;
  const move = (b: HomeBlock, d: -1 | 1) => {
    const i = order.indexOf(b);
    const j = i + d;
    if (j < 0 || j >= order.length) return;
    const next = [...order];
    [next[i], next[j]] = [next[j], next[i]];
    setWeergave({ block_order: next });
  };
  const toggle = (b: HomeBlock) => setWeergave({ hidden_blocks: weergave.hidden_blocks.includes(b) ? weergave.hidden_blocks.filter((x) => x !== b) : [...weergave.hidden_blocks, b] });
  return (
    <section className="card customize" aria-label="Home aanpassen">
      <h2>Home aanpassen</h2>
      <p className="muted">Kies wat je ziet en in welke volgorde. De vier panelen (Vandaag t/m Snel starten) staan naast elkaar.</p>
      <ul className="customize-list">
        {order.map((b, i) => {
          const hidden = weergave.hidden_blocks.includes(b);
          return (
            <li key={b} className={hidden ? "muted" : ""}>
              <span className="grow">{BLOCK_LABEL[b]}</span>
              <button className="icon-btn" disabled={i === 0} onClick={() => move(b, -1)} aria-label={`${BLOCK_LABEL[b]} omhoog`}>
                <ArrowUp size={16} aria-hidden />
              </button>
              <button className="icon-btn" disabled={i === order.length - 1} onClick={() => move(b, 1)} aria-label={`${BLOCK_LABEL[b]} omlaag`}>
                <ArrowDown size={16} aria-hidden />
              </button>
              <button className="icon-btn" onClick={() => toggle(b)} aria-label={hidden ? `${BLOCK_LABEL[b]} tonen` : `${BLOCK_LABEL[b]} verbergen`}>
                {hidden ? <EyeOff size={16} aria-hidden /> : <Eye size={16} aria-hidden />}
              </button>
            </li>
          );
        })}
      </ul>
      <div className="row">
        <button className="btn primary" onClick={onDone}>
          Klaar
        </button>
        <button className="btn ghost" onClick={() => setWeergave({ block_order: [...HOME_BLOCKS], hidden_blocks: [] })}>
          <RotateCcw size={15} aria-hidden /> Standaard herstellen
        </button>
      </div>
    </section>
  );
}

function Greeting({ big = false }: { big?: boolean }) {
  const { weergave } = useApp();
  const now = useNow();
  const name = weergave.display_name;
  return (
    <div className="greeting">
      <span className="wave" aria-hidden>
        {now.getHours() < 18 ? "👋" : "🌙"}
      </span>
      <div>
        <h1 className={big ? "big" : ""}>
          {greeting(now.getHours())}
          {name ? `, ${name}` : ""}
        </h1>
        <p>{big ? "Wat wil je vandaag doen? Typ het gewoon, of kies hieronder." : "Klaar om vandaag meer te bereiken?"}</p>
      </div>
    </div>
  );
}

function Clock() {
  const now = useNow();
  return (
    <div className="clock" aria-label="Datum en tijd">
      <small>{now.toLocaleDateString("nl-NL", { weekday: "long", day: "numeric", month: "long", year: "numeric" })}</small>
      <b>{now.toLocaleTimeString("nl-NL", { hour: "2-digit", minute: "2-digit" })}</b>
    </div>
  );
}

/** Eenvoudige modus: grote knoppen, de assistent en alleen wat vandaag telt. */
function SimpleHome({ data }: { data: HomeData }) {
  const { navigate, pendingApprovals } = useApp();
  return (
    <div className="home simple-home">
      <div className="simple-main">
        <Greeting big />
        {pendingApprovals ? (
          <button className="card attention-bar" onClick={() => navigate("approvals")}>
            <CheckCircle2 size={22} aria-hidden />
            <span className="grow">
              <b>
                {pendingApprovals} {pendingApprovals === 1 ? "ding wacht" : "dingen wachten"} op jouw akkoord
              </b>
              <small>Niets gebeurt zonder jou. Bekijk en beslis.</small>
            </span>
            <ChevronRight size={18} aria-hidden />
          </button>
        ) : null}
        <QuickStart large />
        <section className="card stack" aria-label="Browser en AI-websites">
          <h2>Browser en AI-websites</h2>
          <p className="muted">ChatGPT, Claude en andere websites blijven ook in eenvoudige modus bereikbaar.</p>
          <button className="btn primary" onClick={() => navigate("browser")}>Browser openen</button>
        </section>
        <Today data={data} />
      </div>
      <aside className="card simple-side">
        <Clock />
        <Assistant data={data} compact />
      </aside>
    </div>
  );
}

/** Home (B73): begroeting, assistent, kerncijfers en de panelen in de volgorde die de gebruiker kiest. */
export function Home() {
  const { settings, weergave } = useApp();
  const data = useHomeData();
  const [editing, setEditing] = useState(false);
  if (!settings) return <p className="muted">Laden…</p>;
  if (settings.simple_view) return <SimpleHome data={data} />;

  const shown = (weergave.block_order.length ? weergave.block_order : DEFAULT_WEERGAVE.block_order).filter((b) => !weergave.hidden_blocks.includes(b));
  const panels = shown.filter((b) => PANELS.includes(b));
  const firstPanel = shown.findIndex((b) => PANELS.includes(b));
  const render = (b: HomeBlock) => {
    switch (b) {
      case "vandaag":
        return <Today key={b} data={data} />;
      case "agents":
        return <AgentStatus key={b} data={data} />;
      case "activiteit":
        return <RecentActivity key={b} data={data} />;
      case "snelstart":
        return <QuickStart key={b} />;
      case "aanbevolen":
        return <Suggestions key={b} list={data.suggestions} />;
      case "bedrijf":
        return <EditionSection key={b} />;
      case "systeem":
        return <SystemSection key={b} />;
      case "browser":
        return <DashboardBrowser key={b} />;
    }
  };

  return (
    <div className="home stack">
      <div className="hero">
        <div className="hero-left">
          <div className="hero-top">
            <Greeting />
            <Clock />
          </div>
          <Kpis data={data} />
        </div>
        <Assistant data={data} />
      </div>
      {shown.map((b, i) =>
        PANELS.includes(b) ? (
          i === firstPanel ? (
            <div key="panels" className={`panel-row n${panels.length}`}>
              {panels.map(render)}
            </div>
          ) : null
        ) : (
          render(b)
        ),
      )}
      {editing ? (
        <Customize onDone={() => setEditing(false)} />
      ) : (
        <button className="btn ghost small customize-btn" onClick={() => setEditing(true)}>
          <SlidersHorizontal size={15} aria-hidden /> Home aanpassen
        </button>
      )}
    </div>
  );
}
