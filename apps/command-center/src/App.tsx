import { createContext, useCallback, useContext, useEffect, useState } from "react";
import { Bell, Cpu, Globe, GraduationCap, Plug, Sparkles, Inbox, TrendingUp, BookOpen, BookText, Clock, Landmark, ClipboardList, Users, Clapperboard, Megaphone, Package, Radio, Bot, FileText, Headphones, CheckCircle2, LayoutDashboard, ListChecks, ScrollText, Settings as SettingsIcon, Store, Wallet } from "lucide-react";
import { backend as defaultBackend, errorText, type Backend } from "./lib/api";
import type { Edition, EmergencyStop, Settings } from "./lib/types";
import { EmergencyButton } from "./components/EmergencyButton";
import { Dashboard } from "./pages/Dashboard";
import { Agents } from "./pages/Agents";
import { Tasks } from "./pages/Tasks";
import { Approvals } from "./pages/Approvals";
import { ActionLog } from "./pages/ActionLog";
import { SettingsPage } from "./pages/SettingsPage";
import { Webshop } from "./pages/Webshop";
import { Growth } from "./pages/Growth";
import { Notifications } from "./pages/Notifications";
import { Finance } from "./pages/Finance";
import { Bookkeeping } from "./pages/Bookkeeping";
import { Invoices } from "./pages/Invoices";
import { Hours } from "./pages/Hours";
import { Bank } from "./pages/Bank";
import { Purchases } from "./pages/Purchases";
import { Ledger } from "./pages/Ledger";
import { Quotes } from "./pages/Quotes";
import { Relations } from "./pages/Relations";
import { Support } from "./pages/Support";
import { Welcome } from "./pages/Welcome";
import { Apps } from "./pages/Apps";
import { AiConnect } from "./pages/AiConnect";
import { Browser } from "./pages/Browser";
import { Marketing } from "./pages/Marketing";
import { Dropshipping } from "./pages/Dropshipping";
import { Video } from "./pages/Video";
import { Creative } from "./pages/Creative";
import { Learning } from "./pages/Learning";
import { Stream } from "./pages/Stream";
import { formatDateTime } from "./lib/format";

export type Page = "dashboard" | "creative" | "learning" | "apps" | "aiconnect" | "browser" | "growth" | "agents" | "tasks" | "approvals" | "webshop" | "finance" | "bookkeeping" | "bank" | "ledger" | "invoices" | "purchases" | "quotes" | "hours" | "relations" | "support" | "marketing" | "dropshipping" | "video" | "stream" | "notifications" | "log" | "settings";

/** Pagina's in de eenvoudige weergave (als de editie ze heeft). */
const SIMPLE_PAGES: Page[] = ["dashboard", "apps", "agents", "tasks", "approvals", "webshop", "marketing", "notifications", "log", "settings"];

const NAV: { id: Page; label: string; icon: typeof Bot }[] = [
  { id: "dashboard", label: "Dashboard", icon: LayoutDashboard },
  { id: "creative", label: "Creative Studio", icon: Sparkles },
  { id: "learning", label: "Learning Studio", icon: GraduationCap },
  { id: "apps", label: "Apps", icon: Plug },
  { id: "aiconnect", label: "AI Connect", icon: Cpu },
  { id: "browser", label: "Browser", icon: Globe },
  { id: "growth", label: "Groei", icon: TrendingUp },
  { id: "agents", label: "Agents", icon: Bot },
  { id: "tasks", label: "Taken", icon: ListChecks },
  { id: "approvals", label: "Goedkeuringen", icon: CheckCircle2 },
  { id: "webshop", label: "Webshop", icon: Store },
  { id: "finance", label: "Financiën", icon: Wallet },
  { id: "bookkeeping", label: "Boekhouding", icon: BookOpen },
  { id: "bank", label: "Bank", icon: Landmark },
  { id: "ledger", label: "Grootboek", icon: BookText },
  { id: "invoices", label: "Facturen", icon: FileText },
  { id: "purchases", label: "Inkoop", icon: Inbox },
  { id: "quotes", label: "Offertes", icon: ClipboardList },
  { id: "hours", label: "Uren", icon: Clock },
  { id: "relations", label: "Relaties", icon: Users },
  { id: "support", label: "Klantenservice", icon: Headphones },
  { id: "marketing", label: "Marketing", icon: Megaphone },
  { id: "dropshipping", label: "Dropshipping", icon: Package },
  { id: "video", label: "Video", icon: Clapperboard },
  { id: "stream", label: "Livestream", icon: Radio },
  { id: "notifications", label: "Meldingen", icon: Bell },
  { id: "log", label: "Actielogboek", icon: ScrollText },
  { id: "settings", label: "Instellingen", icon: SettingsIcon },
];

interface AppState {
  backend: Backend;
  settings: Settings | null;
  /** Welke editie er draait (null: nog niet geladen of onbekend). */
  edition: Edition | null;
  reloadSettings: () => Promise<void>;
  /** Na het kiezen van een andere editie: menu, agents en kleuren meteen aanpassen. */
  setEdition: (edition: Edition) => void;
  stop: EmergencyStop | null;
  setStop: (stop: EmergencyStop) => void;
  navigate: (page: Page) => void;
  /** Aantal goedkeuringen dat op de gebruiker wacht (ververst automatisch). */
  pendingApprovals: number | null;
  /** Na een actie: tellers direct verversen. */
  onChange: () => void;
}

const AppContext = createContext<AppState | null>(null);

export function useApp(): AppState {
  const ctx = useContext(AppContext);
  if (!ctx) throw new Error("useApp buiten App gebruikt");
  return ctx;
}

export function App({ backend = defaultBackend }: { backend?: Backend }) {
  const [page, setPage] = useState<Page>("dashboard");
  const [settings, setSettings] = useState<Settings | null>(null);
  const [stop, setStop] = useState<EmergencyStop | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [newVersion, setNewVersion] = useState<string | null>(null);
  const [pendingApprovals, setPending] = useState<number | null>(null);
  const [edition, setEdition] = useState<Edition | null>(null);

  const refreshPending = useCallback(() => {
    backend
      .listApprovals("wacht", 1000)
      .then((list) => setPending(list.length))
      .catch(() => setPending(null));
  }, [backend]);

  useEffect(() => {
    refreshPending();
    const id = setInterval(refreshPending, 5000);
    return () => clearInterval(id);
  }, [refreshPending]);

  // Eén keer bij het opstarten kijken of er een nieuwe versie is (installeren pas na een klik bij Instellingen).
  useEffect(() => {
    backend
      .updateCheck()
      .then((u) => setNewVersion(u.configured ? u.version : null))
      .catch(() => setNewVersion(null));
  }, [backend]);

  useEffect(() => {
    backend
      .getEdition()
      .then(setEdition)
      .catch(() => setEdition(null));
  }, [backend]);

  // Kleuren van de editie (styles.css, html[data-thema]); onbekende edities en Hybrid: ARNET-standaard
  useEffect(() => {
    const root = document.documentElement;
    if (edition) root.dataset.thema = edition.id;
    else delete root.dataset.thema;
  }, [edition]);

  // Alleen de pagina's van deze editie (zonder editiegegevens: alles).
  // De Learning Studio hoort bij de kern en staat in elke editie (B68).
  const all = edition ? NAV.filter((n) => n.id === "learning" || n.id === "apps" || n.id === "aiconnect" || n.id === "browser" || edition.pages.includes(n.id)) : NAV;
  // Eenvoudige weergave (B69): alleen de belangrijkste pagina's; de huidige pagina blijft altijd zichtbaar.
  const nav = settings?.simple_view ? all.filter((n) => SIMPLE_PAGES.includes(n.id) || n.id === page) : all;

  const reloadSettings = useCallback(async () => {
    setSettings(await backend.getSettings());
  }, [backend]);

  useEffect(() => {
    Promise.all([backend.getSettings(), backend.getEmergencyStop()])
      .then(([s, e]) => {
        setSettings(s);
        setStop(e);
      })
      .catch((e) => setError(errorText(e)));
  }, [backend]);

  const state: AppState = {
    backend,
    settings,
    edition,
    reloadSettings,
    setEdition,
    stop,
    setStop,
    navigate: setPage,
    pendingApprovals,
    onChange: refreshPending,
  };

  return (
    <AppContext.Provider value={state}>
      <div className="shell">
        <aside className="sidebar">
          <div className="brand">
            <img src="/logo.svg" alt="" width={36} height={36} />
            <div>
              <div className="brand-name">ARNET</div>
              <div className="brand-sub">Command Center</div>
            </div>
          </div>
          <nav>
            {nav.map(({ id, label, icon: Icon }) => (
              <button
                key={id}
                className={`nav-item${page === id ? " active" : ""}`}
                onClick={() => setPage(id)}
                aria-current={page === id ? "page" : undefined}
              >
                <Icon size={18} aria-hidden />
                {label}
                {id === "approvals" && pendingApprovals ? (
                  <span className="nav-count" aria-label={`${pendingApprovals} wachtend`}>
                    {pendingApprovals}
                  </span>
                ) : null}
              </button>
            ))}
          </nav>
          <div className="sidebar-foot">
            ARNET OS {edition?.version ?? "1.0"}
            {edition && <div className="sidebar-edition">{edition.name}</div>}
          </div>
        </aside>

        <main className="main">
          <header className="topbar">
            <h1>{NAV.find((n) => n.id === page)?.label}</h1>
            <div className="topbar-right">
              {settings?.demo_mode && <span className="badge demo">Demo-modus</span>}
              <EmergencyButton />
            </div>
          </header>

          {stop?.active && (
            <div className="stop-banner" role="alert">
              <strong>Noodstop actief</strong> sinds {stop.since ? formatDateTime(stop.since) : "onbekend"} — alle
              agents zijn gepauzeerd. Reden: {stop.reason}
            </div>
          )}
          {newVersion && page !== "settings" && (
            <div className="signal" role="note">
              Er is een nieuwe versie van ARNET Desktop: {newVersion}.{" "}
              <button className="btn ghost" onClick={() => setPage("settings")}>
                Bekijk bij Instellingen
              </button>
            </div>
          )}
          {error && (
            <div className="error-banner" role="alert">
              {error}
            </div>
          )}

          <div className="content">
            {settings && !settings.welcome_done && <Welcome settings={settings} />}
            {page === "dashboard" && <Dashboard />}
            {page === "growth" && <Growth />}
            {page === "agents" && <Agents />}
            {page === "tasks" && <Tasks />}
            {page === "approvals" && <Approvals />}
            {page === "webshop" && <Webshop />}
            {page === "finance" && <Finance />}
            {page === "bookkeeping" && <Bookkeeping />}
            {page === "bank" && <Bank />}
            {page === "purchases" && <Purchases />}
            {page === "ledger" && <Ledger />}
            {page === "invoices" && <Invoices />}
            {page === "quotes" && <Quotes />}
            {page === "hours" && <Hours />}
            {page === "relations" && <Relations />}
            {page === "support" && <Support />}
            {page === "marketing" && <Marketing />}
            {page === "dropshipping" && <Dropshipping />}
            {page === "video" && <Video />}
            {page === "creative" && <Creative />}
            {page === "learning" && <Learning />}
            {page === "apps" && <Apps />}
            {page === "aiconnect" && <AiConnect />}
            {page === "browser" && <Browser />}
            {page === "stream" && <Stream />}
            {page === "notifications" && <Notifications />}
            {page === "log" && <ActionLog />}
            {page === "settings" && <SettingsPage />}
          </div>
        </main>
      </div>
    </AppContext.Provider>
  );
}
