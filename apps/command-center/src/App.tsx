import { createContext, useCallback, useContext, useEffect, useMemo, useRef, useState } from "react";
import { backend as defaultBackend, errorText, type Backend } from "./lib/api";
import { DEFAULT_WEERGAVE } from "./lib/rules";
import type { Approval, AriaNews, AriaWeather, Edition, EmergencyStop, Settings, Weergave } from "./lib/types";
import { allowedPages, groupOf, mergedOf, PAGES, SIMPLE_PAGES, type Page } from "./lib/navigatie";
import { rememberRecent } from "./lib/recent";
import { Sidebar } from "./components/Sidebar";
import { PageErrorBoundary } from "./components/PageErrorBoundary";
import { Topbar } from "./components/Topbar";
import { StartupHub } from "./components/studio/StartupHub";
import { CommandPalette } from "./components/CommandPalette";
import { ApprovalPopup } from "./components/ApprovalPopup";
import { LoginPopup } from "./components/LoginPopup";
import { RightRail } from "./components/RightRail";
import { LiveStrip } from "./components/LiveStrip";
import { Dashboard } from "./pages/Dashboard";
import { Agents } from "./pages/Agents";
import { Tasks } from "./pages/Tasks";
import { Approvals } from "./pages/Approvals";
import { ActionLog } from "./pages/ActionLog";
import { SettingsPage } from "./pages/SettingsPage";
import { Webshop } from "./pages/Webshop";
import { Growth } from "./pages/Growth";
import { Exposure } from "./pages/Exposure";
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
import { Onboarding } from "./pages/Onboarding";
import { MyTeam } from "./pages/MyTeam";
import { I18nProvider, dirOf, translate, hasKey } from "./i18n";
import { Apps } from "./pages/Apps";
import { SoftwareRegister } from "./pages/SoftwareRegister";
import { Commander } from "./pages/Commander";
import { Connectors } from "./pages/Connectors";
import { ServerPack } from "./pages/ServerPack";
import { AiConnect } from "./pages/AiConnect";
import { Browser } from "./pages/Browser";
import { Marketing } from "./pages/Marketing";
import { Dropshipping } from "./pages/Dropshipping";
import { Video } from "./pages/Video";
import { Creative } from "./pages/Creative";
import { Learning } from "./pages/Learning";
import { VoiceStudio } from "./pages/VoiceStudio";
import { Stream } from "./pages/Stream";
import { Launcher } from "./pages/Launcher";
import { Projects } from "./pages/Projects";
import { Workspace } from "./pages/Workspace";
import { Sessions } from "./pages/Sessions";
import { Automations, BusinessEvents } from "./pages/Automations";
import { Files } from "./pages/Files";
import { Downloads } from "./pages/Downloads";
import { Koppeling } from "./pages/Koppeling";
import { Dock } from "./components/Dock";
import { formatDateTime } from "./lib/format";
import type { N8nDraft } from "./lib/n8nDraft";


/** B211: Normaal 14px, Groot (aanbevolen) ±16px, Extra groot ±18px basistekst. */
export const TEXT_SCALE: Record<string, number> = { normaal: 1, groot: 1.15, extra: 1.3 };

/**
 * CSS-zoom voor de tekstgrootte (browser-demo, of als de vensterzoom van de app niet lukt). Met CSS-zoom blijft
 * `100vh` de onvergrote vensterhoogte en valt het onderste deel van de app buiten beeld (onderbalk over knoppen,
 * tweede schuifbalk). `--app-vh` is daarom de vensterhoogte gedeeld door de zoom; de CSS gebruikt die overal
 * in plaats van `100vh`.
 */
export function cssZoom(root: HTMLElement, scale: number) {
  if (scale === 1) {
    root.style.removeProperty("zoom");
    root.style.removeProperty("--app-vh");
  } else {
    root.style.setProperty("zoom", String(scale));
    root.style.setProperty("--app-vh", `${100 / scale}vh`);
  }
}

/**
 * B224: de zoom van het venster zelf (Tauri setZoom). Een ingebouwde browser (ChatGPT, Claude) ligt als
 * apart venster bovenop de app en wordt in echte schermpunten geplaatst; de maten uit de pagina (CSS) moeten
 * daarom met deze factor worden vermenigvuldigd, anders steekt hij buiten zijn vak. 1 = geen vensterzoom.
 */
let nativeZoom = 1;
export const nativeZoomFactor = () => nativeZoom;

export type { Page } from "./lib/navigatie";

interface AppState {
  backend: Backend;
  settings: Settings | null;
  /** Welke editie er draait (null: nog niet geladen of onbekend). */
  edition: Edition | null;
  reloadSettings: () => Promise<void>;
  /** B557: de weergave opnieuw inlezen (na een wijziging via de chat met ARIA). */
  reloadWeergave?: () => Promise<void>;
  /** Na het kiezen van een andere editie: menu, agents en kleuren meteen aanpassen. */
  setEdition: (edition: Edition) => void;
  stop: EmergencyStop | null;
  setStop: (stop: EmergencyStop) => void;
  /** Naar een pagina; `focus` opent iets op die pagina (bijv. een agent in de AI Workspace). */
  navigate: (page: Page, focus?: string | null) => void;
  page: Page;
  focus: string | null;
  /** Tijdelijke opdracht aan n8n; alleen lokaal voorstel, nooit automatisch uitvoeren. */
  n8nDraft: N8nDraft | null;
  setN8nDraft: (draft: N8nDraft | null) => void;
  /** Pagina's in het menu (deze editie en modus). */
  pages: Page[];
  /** Alle pagina's van deze editie (ook in de eenvoudige modus bereikbaar via Applicaties en zoeken). */
  allPages: Page[];
  /** Aantal goedkeuringen dat op de gebruiker wacht (ververst automatisch). */
  pendingApprovals: number | null;
  /** Openstaande goedkeuringen uit dezelfde enkele poll (B390, geen dubbele polling). */
  waitingApprovals: Approval[];
  /** Teller die oploopt zodra een goedkeuring of actie wijzigt (B390). */
  approvalChangeTick: number;
  /** Open de directe goedkeurings-popup voor een specifieke goedkeuring (B390). */
  openApprovalPopup: (approvalId?: number) => void;
  /** Na een actie: tellers direct verversen. */
  onChange: () => void;
  weergave: Weergave;
  /** Weergave aanpassen (wordt meteen bewaard). */
  setWeergave: (patch: Partial<Weergave>) => void;
  /** Eenvoudige weergave aan (instelling simple_view): korter menu, de rest onder "⋯" (B69, B332). */
  simple: boolean;
  /** Eenvoudige of professionele modus (instelling simple_view). */
  setSimple: (simple: boolean) => Promise<void>;
  openSearch: () => void;
  /** Startscherm (Welcome Hub, B256) openen. */
  openHub: () => void;
  /** Versie van deze app (null: onbekend). */
  appVersion: string | null;
  /** Rechterbalk op een klein scherm openen (lade) en eventueel een agent kiezen. */
  openRail: (agentId?: string) => void;
  /** Gekozen gesprek in de ARIA-balk ("aria" of een agent-id). */
  railAgent: string;
  setRailAgent: (agentId: string) => void;
  /** Getypte opdracht voor ARIA van buiten de chat (Live Shell, B163): gaat door dezelfde router als de chat. */
  askAria: (text: string) => void;
  /** Laatste opdracht via askAria; de zichtbare rechterbalk neemt hem één keer over (claimAria). */
  ariaCommand: { text: string; nonce: number } | null;
  claimAria: (nonce: number) => boolean;
  /** B263: gesproken of getypte vraag van de rechterbalk voor de grote chat op het dashboard. */
  dashInbox: { text: string; nonce: number; voice?: boolean } | null;
  sendToDash: (text: string, voice: boolean) => void;
  /** B280: de microfoonknop in het invoervak bedient het gesprek met ARIA in de balk (één spraakfunctie). */
  mic: { on: boolean; available: boolean; request: number };
  requestMic: () => void;
  reportMic: (state: { on?: boolean; available?: boolean }) => void;
  /** B283: de sessie die open stond; terug naar de chat = die sessie weer open (niet leeg). */
  lastSession: number | null;
  setLastSession: (id: number | null) => void;
  /** B284: wat ARIA voor je ophaalde (weer, nieuws, zoekresultaten, websites) voor de uitvoer in de balk. */
  ariaFeed: AriaFeedItem[];
  pushAriaFeed: (item: Omit<AriaFeedItem, "at">) => void;
}

export interface AriaFeedItem {
  kind: "weer" | "nieuws" | "zoeken" | "link";
  title: string;
  text: string;
  url?: string;
  at: number;
  weather?: AriaWeather;
  news?: AriaNews;
}

const AppContext = createContext<AppState | null>(null);

export function useApp(): AppState {
  const ctx = useContext(AppContext);
  if (!ctx) throw new Error("useApp buiten App gebruikt");
  return ctx;
}

/** Startscherm (B256) maar één keer per start van de app, ook als het venster herlaadt. */
function hubShownThisLaunch(): boolean {
  try {
    if (sessionStorage.getItem("arnet.hub") === "1") return true;
    sessionStorage.setItem("arnet.hub", "1");
  } catch {
    // geen opslag: gewoon tonen
  }
  return false;
}

export function App({ backend = defaultBackend }: { backend?: Backend }) {
  const [page, setPage] = useState<Page>("dashboard");
  const [focus, setFocus] = useState<string | null>(null);
  const [n8nDraft, setN8nDraft] = useState<N8nDraft | null>(null);
  const [settings, setSettings] = useState<Settings | null>(null);
  const [stop, setStop] = useState<EmergencyStop | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [newVersion, setNewVersion] = useState<string | null>(null);
  const [appVersion, setAppVersion] = useState<string | null>(null);
  const [railAgent, setRailAgent] = useState("aria");
  const [ariaCommand, setAriaCommand] = useState<{ text: string; nonce: number } | null>(null);
  const [dashInbox, setDashInbox] = useState<{ text: string; nonce: number; voice?: boolean } | null>(null);
  const [mic, setMic] = useState({ on: false, available: false, request: 0 });
  const [lastSession, setLastSession] = useState<number | null>(null);
  const [ariaFeed, setAriaFeed] = useState<AriaFeedItem[]>([]);
  const pushAriaFeed = useCallback(
    (item: Omit<AriaFeedItem, "at">) => setAriaFeed((f) => [{ ...item, at: Date.now() }, ...f.filter((x) => !(x.kind === item.kind && x.title === item.title))].slice(0, 12)),
    [],
  );
  const requestMic = useCallback(() => setMic((m) => ({ ...m, request: m.request + 1 })), []);
  const reportMic = useCallback(
    (state: { on?: boolean; available?: boolean }) =>
      setMic((m) => ((state.on ?? m.on) === m.on && (state.available ?? m.available) === m.available ? m : { ...m, ...state })),
    [],
  );
  const claimed = useRef(0);
  const [pendingApprovals, setPending] = useState<number | null>(null);
  const [waitingApprovals, setWaitingApprovals] = useState<Approval[]>([]);
  const [approvalChangeTick, setApprovalChangeTick] = useState(0);
  const [popupApprovalId, setPopupApprovalId] = useState<number | null>(null);
  const [edition, setEdition] = useState<Edition | null>(null);
  const [weergave, setW] = useState<Weergave>(DEFAULT_WEERGAVE);
  const [searchOpen, setSearchOpen] = useState(false);
  const [hubOpen, setHubOpen] = useState(false);
  const [weergaveLoaded, setWeergaveLoaded] = useState(false);
  // Kleine schermen: de rechterbalk is een lade (B82).
  const [drawerOpen, setDrawerOpen] = useState(false);
  const mainRef = useRef<HTMLElement>(null);

  const refreshPending = useCallback(() => {
    backend
      .listApprovals("wacht", 1000)
      .then((list) => {
        setWaitingApprovals(list);
        setPending(list.length);
      })
      .catch(() => setPending(null));
  }, [backend]);

  const notifyChange = useCallback(() => {
    refreshPending();
    setApprovalChangeTick((t) => t + 1);
  }, [refreshPending]);

  const openApprovalPopup = useCallback((approvalId?: number) => {
    if (approvalId !== undefined) {
      setPopupApprovalId(approvalId);
      refreshPending();
    } else {
      backend
        .listApprovals("wacht", 10)
        .then((list) => {
          setWaitingApprovals(list);
          if (list[0]) setPopupApprovalId(list[0].id);
        })
        .catch(() => undefined);
    }
  }, [backend, refreshPending]);

  useEffect(() => {
    refreshPending();
    const id = setInterval(refreshPending, 3000);
    return () => clearInterval(id);
  }, [refreshPending]);

  // Eén keer bij het opstarten kijken of er een nieuwe versie is (installeren pas na een klik bij Instellingen).
  useEffect(() => {
    backend
      .updateCheck()
      .then((u) => {
        setNewVersion(u.configured ? u.version : null);
        setAppVersion(/^\d+\.\d+/.test(u.current) ? u.current : null);
      })
      .catch(() => setNewVersion(null));
  }, [backend]);

  useEffect(() => {
    backend
      .getEdition()
      .then(setEdition)
      .catch(() => setEdition(null));
    backend
      .weergaveGet()
      .then(setW)
      .catch(() => setW(DEFAULT_WEERGAVE))
      .finally(() => setWeergaveLoaded(true));
  }, [backend]);

  // Accentkleur van de editie (styles.css, html[data-thema]); onbekende edities en Hybrid: ARNET-standaard
  useEffect(() => {
    const root = document.documentElement;
    if (edition) root.dataset.thema = edition.id;
    else delete root.dataset.thema;
  }, [edition]);

  // Licht/donker (ook "zoals het systeem"), dichtheid en beweging
  useEffect(() => {
    const root = document.documentElement;
    const mq = typeof window.matchMedia === "function" ? window.matchMedia("(prefers-color-scheme: light)") : null;
    const apply = () => {
      root.dataset.kleur = weergave.theme === "systeem" ? (mq?.matches ? "licht" : "donker") : weergave.theme;
    };
    apply();
    root.dataset.dichtheid = weergave.density;
    root.dataset.beweging = weergave.motion ? "aan" : "uit";
    root.dataset.font = weergave.font_family ?? "inter";
    root.dataset.leesruimte = weergave.reading_space ?? "ruim";
    root.dataset.chatKleur = weergave.chat_colors ?? "neon";
    mq?.addEventListener?.("change", apply);
    return () => mq?.removeEventListener?.("change", apply);
  }, [weergave.theme, weergave.density, weergave.motion, weergave.font_family, weergave.reading_space, weergave.chat_colors]);

  // Tekstgrootte (B211): de hele app schaalt mee (tekst, knoppen, ruimte), zodat niets wordt afgekapt.
  // In de app via de zoom van het venster (zoals Ctrl + in een browser; muis en schermbreedte kloppen dan),
  // in de browser-demo via CSS-zoom.
  const textSize = weergave.text_size ?? "groot";
  useEffect(() => {
    const root = document.documentElement;
    const scale = TEXT_SCALE[textSize] ?? TEXT_SCALE.groot;
    root.dataset.tekst = textSize;
    if (typeof window !== "undefined" && "__TAURI_INTERNALS__" in window) {
      import("@tauri-apps/api/webview")
        .then((m) => m.getCurrentWebview().setZoom(scale))
        .then(() => {
          nativeZoom = scale;
          cssZoom(root, 1);
          // Ingebouwde browsers opnieuw plaatsen met de nieuwe maten.
          window.dispatchEvent(new Event("resize"));
        })
        .catch(() => {
          nativeZoom = 1;
          cssZoom(root, scale);
        });
    } else {
      cssZoom(root, scale);
    }
  }, [textSize]);

  // Taal van de interface (B100): lang en schrijfrichting op <html> (Arabisch: rechts naar links)
  const uiLang = weergave.ui_language || "nl";
  useEffect(() => {
    const root = document.documentElement;
    root.lang = uiLang;
    root.dir = dirOf(uiLang);
  }, [uiLang]);

  // Ctrl+K (Windows/Linux) of Cmd+K (Mac): zoeken op elke pagina
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        setSearchOpen((o) => !o);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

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

  // Meteen tonen, daarna bewaren; mislukt bewaren: terug naar wat er was, met uitleg.
  const current = useRef(weergave);
  current.current = weergave;
  const setWeergave = useCallback(
    (patch: Partial<Weergave>) => {
      const old = current.current;
      const next = { ...old, ...patch };
      current.current = next;
      setW(next);
      backend
        .weergaveSave(next)
        .then((saved) => {
          current.current = saved;
          setW(saved);
        })
        .catch((e) => {
          current.current = old;
          setW(old);
          setError(errorText(e));
        });
    },
    [backend],
  );

  const reloadWeergave = useCallback(async () => {
    const w = await backend.weergaveGet();
    current.current = w;
    setW(w);
  }, [backend]);

  const setSimple = useCallback(
    async (simple: boolean) => {
      if (!settings || settings.simple_view === simple) return;
      try {
        await backend.patchSettings({ revision: settings.revision ?? "", simple_view: simple });
        await reloadSettings();
      } catch (e) {
        setError(errorText(e));
      }
    },
    [backend, settings, reloadSettings],
  );

  const navigate = useCallback((to: Page, f: string | null = null) => {
    setPage(to);
    setFocus(f);
    rememberRecent(to);
    setSearchOpen(false);
    // Alleen het midden scrolt (B82): bij een andere pagina weer bovenaan beginnen.
    mainRef.current?.scrollTo?.({ top: 0 });
  }, []);

  // Alleen de pagina's van deze editie; in de eenvoudige modus een korter menu (B69).
  // De huidige pagina blijft altijd zichtbaar; alles blijft bereikbaar via Applicaties en zoeken.
  const editionPages = useMemo(() => allowedPages(edition ? edition.pages : null), [edition]);
  const simple = settings?.simple_view ?? false;
  const pages = useMemo(() => (simple ? editionPages.filter((p) => SIMPLE_PAGES.includes(p) || p === page) : editionPages), [simple, editionPages, page]);

  const state: AppState = {
    backend,
    settings,
    edition,
    reloadSettings,
    reloadWeergave,
    setEdition,
    stop,
    setStop,
    navigate,
    page,
    focus,
    n8nDraft,
    setN8nDraft,
    pages,
    allPages: editionPages,
    pendingApprovals,
    waitingApprovals,
    approvalChangeTick,
    openApprovalPopup,
    onChange: notifyChange,
    weergave,
    setWeergave,
    simple,
    setSimple,
    openSearch: () => setSearchOpen(true),
    openHub: () => setHubOpen(true),
    appVersion,
    openRail: (agentId?: string) => {
      if (agentId) setRailAgent(agentId);
      if (weergave.rail_collapsed) setWeergave({ rail_collapsed: false });
      if (typeof window !== "undefined" && window.matchMedia?.("(max-width: 1199px)").matches) setDrawerOpen(true);
      setTimeout(() => document.getElementById("rail-chat-input")?.focus(), 60);
    },
    railAgent,
    setRailAgent,
    askAria: (text: string) => {
      const t = text.trim();
      if (!t) return;
      setRailAgent("aria");
      if (weergave.rail_collapsed) setWeergave({ rail_collapsed: false });
      if (typeof window !== "undefined" && window.matchMedia?.("(max-width: 1199px)").matches) setDrawerOpen(true);
      setAriaCommand({ text: t, nonce: Date.now() });
    },
    ariaCommand,
    claimAria: (nonce: number) => {
      if (claimed.current === nonce) return false;
      claimed.current = nonce;
      return true;
    },
    dashInbox,
    sendToDash: (text: string, voice: boolean) => setDashInbox({ text, nonce: Date.now() + Math.random(), voice }),
    mic,
    requestMic,
    reportMic,
    lastSession,
    setLastSession,
    ariaFeed,
    pushAriaFeed,
  };

  const info = PAGES[page];
  const group = groupOf(page);
  const merged = mergedOf(page);
  const tl = (key: string, fallback: string) => (uiLang === "nl" || !hasKey(key) ? fallback : translate(uiLang, key));
  // Openingswizard (B100): voor een nieuwe gebruiker, of vrijwillig via "Mijn team personaliseren".
  const showWizard = !!settings && (!settings.welcome_done || page === "welkom");
  // Startscherm (B256): één keer per start van de app, na de openingswizard, als de gebruiker het niet uitzette.
  const hubChecked = useRef(false);
  useEffect(() => {
    if (hubChecked.current || !settings || !weergaveLoaded) return;
    hubChecked.current = true;
    if (settings.welcome_done && weergave.startup_hub !== false && !hubShownThisLaunch()) setHubOpen(true);
  }, [settings, weergave.startup_hub, weergaveLoaded]);

  return (
    <AppContext.Provider value={state}>
     <I18nProvider lang={uiLang}>
      <div className={`shell with-rail${weergave.sidebar_collapsed ? " collapsed" : ""}${weergave.rail_collapsed ? " rail-collapsed" : ""}`}>
        <Topbar />
        <Sidebar editionPages={editionPages} />

        <main className={`main${page === "dashboard" ? " is-dashboard" : ""}${page === "koppeling" ? " is-skinned" : ""}`} ref={mainRef}>
          <LiveStrip />
          {stop?.active && (
            <div className="stop-banner" role="alert">
              <strong>Noodstop actief</strong> sinds {stop.since ? formatDateTime(stop.since) : "onbekend"} — alle
              agents zijn gepauzeerd. Reden: {stop.reason}
            </div>
          )}
          {newVersion && page !== "settings" && (
            <div className="signal update-signal" role="note">
              Er is een nieuwe versie van ARNET Desktop: {newVersion}.{" "}
              <button className="btn ghost" onClick={() => navigate("settings", "updates")}>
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
            {/* Openingswizard (B100) in een zwevend studiovenster (B256); dezelfde stappen en opslag als voorheen. */}
            {showWizard && settings && (
              <div className="studio-backdrop wizard">
                <div className="studio-modal" role="dialog" aria-modal="true" aria-label="ARNET inrichten">
                  <Onboarding settings={settings} />
                </div>
              </div>
            )}
            {!showWizard && page !== "dashboard" && (
              <header className="page-head">
                {group.id !== "settings" && (
                  <div className="crumbs">
                    {tl(`group.${group.id}`, group.label)} › {merged ? tl(`merged.${merged.id}`, merged.title) : tl(`nav.${page}`, info.label)}
                  </div>
                )}
                <h1>{merged ? tl(`merged.${merged.id}`, merged.title) : tl(`nav.${page}`, info.label)}</h1>
                {/* Samengevoegd scherm (B352): de vroegere losse pagina's als tabbladen. */}
                {merged && (
                  <div className="page-tabs" role="tablist" aria-label={tl(`merged.${merged.id}`, merged.title)}>
                    {merged.tabs
                      .filter((t) => editionPages.includes(t.page))
                      .map((t) => (
                        <button key={t.page} role="tab" aria-selected={t.page === page} className={t.page === page ? "on" : ""} onClick={() => navigate(t.page)}>
                          {tl(`tab.${t.page}`, t.label)}
                        </button>
                      ))}
                  </div>
                )}
              </header>
            )}
            {!showWizard && <PageErrorBoundary key={page}>
              {page === "dashboard" && <Dashboard />}
            {page === "team" && <MyTeam />}
            {page === "workspace" && <Workspace />}
            {page === "sessies" && <Sessions />}
            {page === "automations" && <><Automations /><BusinessEvents /></>}
            {page === "files" && <Files />}
            {page === "downloads" && <Downloads />}
            {page === "koppeling" && <Koppeling />}
            {page === "launcher" && <Launcher />}
            {page === "projects" && <Projects />}
            {page === "growth" && <Growth />}
            {page === "exposure" && <Exposure />}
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
            {page === "voice" && <VoiceStudio />}
            {page === "apps" && <Apps />}
            {page === "software" && <SoftwareRegister />}
            {page === "commander" && <Commander />}
            {page === "connectors" && <Connectors />}
            {page === "serverpack" && <ServerPack />}
            {page === "aiconnect" && <AiConnect />}
            {page === "browser" && <Browser />}
            {page === "stream" && <Stream />}
            {page === "notifications" && <Notifications />}
            {page === "log" && <ActionLog />}
              {page === "settings" && <SettingsPage />}
            </PageErrorBoundary>}
          </div>
        </main>
        {!weergave.rail_collapsed && <RightRail />}
        <Dock />
      </div>
      {/* Ingeklapt of klein scherm: één knop opent het gesprek en de agents (als lade). */}
      <button
        className={`rail-open-btn${weergave.rail_collapsed ? " always" : ""}`}
        onClick={() => (weergave.rail_collapsed ? setWeergave({ rail_collapsed: false }) : setDrawerOpen(true))}
        aria-label="Gesprek en agents openen"
      >
        <img src={`${import.meta.env.BASE_URL}brand/aria-teamleider.webp`} alt="" className="rail-open-face" /> {weergave.assistant_name}
      </button>
      {drawerOpen && !weergave.rail_collapsed && (
        <div className="rail-drawer-backdrop" onClick={() => setDrawerOpen(false)}>
          <div onClick={(e) => e.stopPropagation()}>
            <RightRail drawer onClose={() => setDrawerOpen(false)} />
          </div>
        </div>
      )}
      {searchOpen && <CommandPalette onClose={() => setSearchOpen(false)} />}
      {hubOpen && !showWizard && <StartupHub onClose={() => setHubOpen(false)} />}
      <ApprovalPopup
        suppressed={showWizard || hubOpen}
        requestedId={popupApprovalId}
        onClearRequest={() => setPopupApprovalId(null)}
      />
      <LoginPopup suppressed={showWizard || hubOpen} />
     </I18nProvider>
    </AppContext.Provider>
  );
}

