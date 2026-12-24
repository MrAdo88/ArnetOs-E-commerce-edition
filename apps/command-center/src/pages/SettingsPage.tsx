import { VoiceLibrary } from "../components/VoiceLibrary";
import { InloggegevensCard } from "../components/Inloggegevens";
import { OllamaSetup } from "./AiConnect";
import { lazy, Suspense, useCallback, useEffect, useMemo, useRef, useState } from "react";
import { trackDownload } from "../lib/downloads";
import { ArchiveRestore, BellRing, Copy, ExternalLink, HardDriveDownload, KeyRound, LogIn, LogOut, PlugZap, Save, Sparkles, Trash2 } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { magToestaan } from "../lib/nooitToestaan";
import { AI_PROVIDERS, aiProvider, DEFAULT_WEERGAVE } from "../lib/rules";
import { Segmented } from "../components/ProfileMenu";
import { MoreInfo } from "../components/MoreInfo";
import { RichText } from "../components/ReportCard";
import { ModelPicker } from "../components/ModelPicker";
import { AiRegister } from "../components/AiRegister";
import { Sec, SECTIONS, sectionFor, SettingsHeader, SettingsNav, type SettingsCat } from "../components/SettingsHome";
import type { LeerbankOverzicht, AccountStatus, ComputerBackup, ComputerFolder, ComputerOverview, AriaCapability, AriaHistoryItem, Licenses, MemoryCount, AiProvider, BackgroundChoices, BackgroundStatus, CheckResult, AdAccountChoice, MetaTokenCheck, McpInfo, McpOAuthClient, McpPending, McpSelfTest, TunnelStatus, EditionOptions, ProxyStatus, SecretName, SecretStatus, Settings, ThemeChoice, FontChoice, ReadingSpaceChoice, ChatColorsChoice, UiLang, UpdateInfo, Weergave } from "../lib/types";
import { AccountPanel } from "../components/AccountPanel";
import { AvatarPicker } from "../components/AvatarPicker";
import { AvatarStudio } from "../components/AvatarStudio";
import { AvatarPortrait } from "../components/AvatarPortrait";
import { getAvatarPreset } from "../lib/avatarCatalog";
import { ARIA_3D_MODEL_ID, ariaPresentatie, type AriaPresentatie } from "../components/AriaAvatar";
import { Aria2D5Preview } from "../components/Aria2D5Preview";
import { Aria3DPreview } from "../components/Aria3DPreview";
import { detectGpu } from "../lib/visual3d/capability";
import { QUALITY_LABEL, resolveQuality, type VisualQualityChoice } from "../lib/visual3d/quality";

// De 3D-proef (B229) wordt pas geladen als iemand haar opent: Three.js zit niet in de opstart.
const Engine3DTest = lazy(() => import("../components/visual3d/Engine3DTest"));

type Feedback = { ok: boolean; text: string } | null;

const ROLES: Record<string, string> = { owner: "eigenaar", admin: "beheerder", member: "lid", viewer: "alleen lezen" };

const MCP_SCOPES: [string, string][] = [
  ["lezen", "Gegevens lezen: agents, taken, verkoop, goedkeuringen, logboek, kennis, agenda en mail"],
  ["taken", "Een agent een opdracht geven (de agent werkt met zijn eigen rechten en goedkeuringen)"],
  ["voorstellen", "Een mail of webhook voorstellen (wordt pas verstuurd na jouw goedkeuring)"],
  ["bestanden", "Bestanden lezen in de mappen die je bij Computertoegang hebt vrijgegeven (alleen lezen; de inhoud gaat dan naar de verbonden AI-dienst)"],
];

/**
 * Online koppeling (B121): ChatGPT en Claude (ook op telefoon en web) via een https-adres van Tailscale
 * Funnel, met eigen inlog. Een app krijgt pas toegang na "Toestaan" hier; intrekken werkt meteen.
 */
function McpOnline({ enabled, onError }: { enabled: boolean; onError: (text: string) => void }) {
  const { backend, reloadSettings } = useApp();
  const [tunnel, setTunnel] = useState<TunnelStatus | null>(null);
  const [pending, setPending] = useState<McpPending[]>([]);
  const [apps, setApps] = useState<McpOAuthClient[]>([]);
  const [busy, setBusy] = useState(false);
  // Via een ref, zodat een nieuwe functie van de ouder niet steeds opnieuw laden veroorzaakt.
  const report = useRef(onError);
  report.current = onError;
  const refresh = useCallback(async () => {
    try {
      const [t, p, c] = await Promise.all([backend.mcpTunnelStatus(), backend.mcpOauthPending(), backend.mcpOauthClients()]);
      setTunnel(t);
      setPending(p);
      setApps(c);
    } catch (e) {
      report.current(errorText(e));
    }
  }, [backend]);
  useEffect(() => {
    void refresh();
    // Inlogverzoeken komen binnen terwijl de gebruiker kijkt: elke 3 seconden opnieuw.
    const t = setInterval(() => void backend.mcpOauthPending().then(setPending).catch(() => undefined), 3000);
    return () => clearInterval(t);
  }, [backend, refresh]);
  const act = async (f: () => Promise<unknown>) => {
    setBusy(true);
    try {
      await f();
      await reloadSettings();
      await refresh();
    } catch (e) {
      report.current(errorText(e));
    } finally {
      setBusy(false);
    }
  };
  return (
    <div className="stack" role="region" aria-label="Online koppeling">
      <h3>Online: ChatGPT en Claude (ook op je telefoon)</h3>
      <p className="muted">
        Via een beveiligd https-adres van Tailscale (gratis). Een app krijgt pas toegang als jij hier op Toestaan klikt; dezelfde rechten als hierboven. Je computer
        moet aan staan met ARNET open.
      </p>
      {pending.map((p) => (
        <div key={p.id} className="card" role="alert" aria-label={"Inlogverzoek van " + p.client_name}>
          <p>
            <strong>{p.client_name}</strong> ({p.redirect_host}) wil met ARNET verbinden. Controlecode: <strong>{p.match_code}</strong>, moet hetzelfde zijn als in je browser.
            Heb je dit niet zelf gevraagd, klik dan op Weigeren.
          </p>
          <div className="row">
            <button className="btn" disabled={busy} onClick={() => void act(() => backend.mcpOauthDecide(p.id, true))}>Toestaan</button>
            <button className="btn ghost" disabled={busy} onClick={() => void act(() => backend.mcpOauthDecide(p.id, false))}>Weigeren</button>
          </div>
        </div>
      ))}
      {tunnel && (
        <>
          <p role="status" aria-label="Status online koppeling" className={tunnel.online ? "ok-text" : "muted"}>
            {tunnel.message}
            {tunnel.action_url && (
              <>
                {" "}
                <a href={tunnel.action_url} target="_blank" rel="noreferrer">Funnel aanzetten bij Tailscale</a>
              </>
            )}
          </p>
          {tunnel.online && tunnel.url && (
            <p>
              Adres voor ChatGPT en Claude: <code aria-label="Online adres">{tunnel.url}/mcp</code>
            </p>
          )}
          <div className="row">
            {tunnel.online ? (
              <button className="btn ghost" disabled={busy} onClick={() => void act(() => backend.mcpTunnelSet(false))}>Offline zetten</button>
            ) : (
              <button className="btn" disabled={busy || !enabled || !tunnel.running || !tunnel.url} onClick={() => void act(() => backend.mcpTunnelSet(true))}>
                Online zetten
              </button>
            )}
            <button className="btn ghost" disabled={busy} onClick={() => void refresh()}>Vernieuwen</button>
          </div>
          {!enabled && <p className="muted">Zet eerst de AI-koppeling aan (bovenaan).</p>}
        </>
      )}
      {tunnel?.online && (
        <details>
          <summary>Zo koppel je ChatGPT of Claude</summary>
          <ol>
            <li>ChatGPT (Plus): Instellingen → Apps/Connectors → Geavanceerd → Developer mode aan → Nieuwe app/MCP-server. Plak het adres hierboven, kies OAuth.</li>
            <li>Claude: claude.ai → Instellingen → Connectors → Eigen connector toevoegen. Plak het adres hierboven.</li>
            <li>De app opent de ARNET-inlogpagina. Kom hier terug, controleer de code en klik Toestaan.</li>
          </ol>
        </details>
      )}
      {apps.length > 0 && (
        <ul aria-label="Gekoppelde AI-apps">
          {apps.map((a) => (
            <li key={a.id}>
              <strong>{a.name}</strong> ({a.redirect_hosts.join(", ")}){a.last_used_at ? `, laatst gebruikt ${a.last_used_at.slice(0, 16).replace("T", " ")}` : ""}{" "}
              <button className="btn ghost" disabled={busy} onClick={() => void act(() => backend.mcpOauthRevoke(a.id))}>Intrekken</button>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}

/** AI-koppeling (MCP, B72): de Claude-app (of een andere assistent) mag ARNET-gereedschap gebruiken. */
export function McpCard() {
  const { backend, settings, reloadSettings } = useApp();
  const [info, setInfo] = useState<McpInfo | null>(null);
  const [feedback, setFeedback] = useState<Feedback>(null);
  const [copied, setCopied] = useState(false);
  const [token, setToken] = useState<string | null>(null);
  const [appId, setAppId] = useState("claude-app");
  const [test, setTest] = useState<McpSelfTest | null>(null);
  const [testing, setTesting] = useState(false);
  useEffect(() => {
    backend.mcpInfo().then(setInfo).catch(() => setInfo(null));
  }, [backend]);
  const runTest = async () => {
    setTesting(true);
    setTest(null);
    try {
      setTest(await backend.mcpSelftest());
    } catch (e) {
      setTest({ ok: false, protocol: "", tools: [], message: errorText(e) });
    } finally {
      setTesting(false);
    }
  };
  if (!settings) return null;
  const save = async (patch: Partial<Settings>) => {
    setFeedback(null);
    try {
      await backend.patchSettings({ ...patch, revision: settings.revision ?? "" });
      await reloadSettings();
      setFeedback({ ok: true, text: "Opgeslagen; geldt meteen, ook voor een assistent die al verbonden is." });
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    }
  };
  const toggle = (id: string) => save({ mcp_scopes: settings.mcp_scopes.includes(id) ? settings.mcp_scopes.filter((x) => x !== id) : [...settings.mcp_scopes, id] });
  return (
    <section className="card" role="region" aria-label="AI Connect">
      <h2>AI Connect: Claude-app en andere assistenten</h2>
      <MoreInfo summary="Koppel een lokale AI-assistent via MCP binnen de rechten die jij hieronder aanzet.">
        <p className="muted">
          Laat een AI-assistent op deze computer (bijv. de Claude-app voor Windows of Mac) met ARNET werken via MCP, een open standaard. De assistent kan alleen wat jij
          hieronder aanzet. Geld uitgeven, versturen en plaatsen wachten altijd op jouw goedkeuring in ARNET, en alles staat in het logboek. De noodstop aanzetten mag
          een assistent altijd; uitzetten alleen jij.
        </p>
      </MoreInfo>
      <label className="toggle">
        <input type="checkbox" checked={settings.mcp_enabled} onChange={(e) => void save({ mcp_enabled: e.target.checked })} />
        <span>
          <strong>AI-koppeling aan</strong>
          <span className="muted block">Uit = een verbonden assistent ziet niets (alleen de noodstop).</span>
        </span>
      </label>
      {MCP_SCOPES.map(([id, text]) => (
        <label key={id} className="toggle">
          <input type="checkbox" disabled={!settings.mcp_enabled} checked={settings.mcp_scopes.includes(id)} onChange={() => void toggle(id)} />
          <span>
            <strong>{id[0].toUpperCase() + id.slice(1)}</strong>
            <span className="muted block">{text}</span>
          </span>
        </label>
      ))}
      {info && (() => {
        const app = info.clients.find((c) => c.id === appId) ?? info.clients[0];
        if (!app) return null;
        return (
          <div className="stack">
            <h3>Een AI-app op deze computer koppelen</h3>
            <label className="field">
              <span>Welke AI-app?</span>
              <select aria-label="Welke AI-app" value={app.id} onChange={(e) => { setAppId(e.target.value); setCopied(false); }}>
                {info.clients.map((c) => (
                  <option key={c.id} value={c.id}>{c.name}</option>
                ))}
              </select>
            </label>
            <ol aria-label={"Stappen voor " + app.name}>
              {app.steps.map((step) => (
                <li key={step}>{step}</li>
              ))}
            </ol>
            <p className="muted">Waar: {app.place}</p>
            <pre className="concept" aria-label={"Instelling voor " + app.name}>{app.text}</pre>
            <div className="row">
              <button className="btn ghost" onClick={() => void navigator.clipboard?.writeText(app.text).then(() => setCopied(true), () => setCopied(false))}>
                {copied ? "Gekopieerd" : "Kopiëren"}
              </button>
              <button className="btn" disabled={testing} onClick={() => void runTest()}>
                {testing ? "Bezig met testen…" : "Test verbinding"}
              </button>
            </div>
            {test && (
              <p role="status" aria-label="Uitkomst test verbinding" className={test.ok ? "ok-text" : "error-text"}>
                {test.ok ? "Gelukt: " : "Niet gelukt: "}
                {test.message}
              </p>
            )}
            <p className="muted">
              ChatGPT en Claude op je telefoon of in de browser kunnen niet bij een programma op je computer; die hebben een online adres nodig (zie hieronder, nog niet aan).
            </p>
          </div>
        );
      })()}
      <McpOnline enabled={settings.mcp_enabled} onError={(text) => setFeedback({ ok: false, text })} />
      <details>
        <summary>Geavanceerd: eigen toegangssleutel (alleen op deze computer)</summary>
        <p className="muted">
          Voor eigen scripts op deze computer (http://127.0.0.1:{settings.mcp_http_port}/mcp). Deze sleutel werkt nooit via internet; ChatGPT en Claude gebruiken
          de inlog hierboven.
        </p>
        <label className="toggle">
          <input type="checkbox" disabled={!settings.mcp_enabled} checked={settings.mcp_http_enabled} onChange={(e) => void save({ mcp_http_enabled: e.target.checked })} />
          <span>
            <strong>Online-variant aan (alleen op deze computer)</strong>
            <span className="muted block">Dezelfde rechten als hierboven; elk verzoek zonder geldige sleutel of vanuit een website wordt geweigerd en gelogd.</span>
          </span>
        </label>
        <div className="row">
          <button
            className="btn ghost"
            onClick={() =>
              backend
                .mcpNewToken()
                .then((t) => setToken(t))
                .catch((e) => setFeedback({ ok: false, text: errorText(e) }))
            }
          >
            Nieuwe toegangssleutel maken
          </button>
        </div>
        {token && (
          <p className="ok-text" role="status">
            Nieuwe sleutel (alleen nu zichtbaar; de vorige werkt niet meer): <code aria-label="Toegangssleutel">{token}</code>
          </p>
        )}
      </details>
      {feedback && <Message feedback={feedback} />}
    </section>
  );
}

/** Editie kiezen (ARNET Desktop): menu, agents en kleuren passen zich meteen aan. */
function EditionCard() {
  const { backend, edition, setEdition } = useApp();
  const [options, setOptions] = useState<EditionOptions | null>(null);
  const [feedback, setFeedback] = useState<Feedback>(null);

  useEffect(() => {
    backend
      .editionOptions()
      .then(setOptions)
      .catch(() => setOptions(null));
  }, [backend]);

  if (!options || !edition) return null;
  const choose = async (id: string) => {
    setFeedback(null);
    try {
      const e = await backend.editionChoose(id);
      setEdition(e);
      setFeedback({ ok: true, text: `Je werkt nu met de ${e.name}. Het menu en de agents zijn aangepast; je gegevens blijven gewoon bewaard.` });
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    }
  };

  return (
    <section className="card">
      <h2>Editie</h2>
      {options.choosable ? (
        <>
          <p className="muted">
            Kies welke editie bij je werk past. Dat bepaalt welke pagina's en agents je ziet en de kleuren. Je gegevens
            blijven bewaard als je wisselt.
          </p>
          <label className="field">
            <span>Editie</span>
            <select value={edition.id} onChange={(e) => choose(e.target.value)}>
              {options.choices.map((c) => (
                <option key={c.id} value={c.id}>
                  {c.name}
                </option>
              ))}
            </select>
          </label>
        </>
      ) : (
        <p className="muted">Je werkt met de {edition.name}. Op ARNET OS hoort de editie bij de installatie.</p>
      )}
      <Message feedback={feedback} />
    </section>
  );
}

const PROXY_SOURCE: Record<ProxyStatus["source"], string> = {
  instelling: "hieronder ingevuld",
  omgeving: "uit de omgevingsvariabelen (HTTPS_PROXY)",
  systeem: "de instelling van deze computer",
  geen: "",
};

/** Welke proxy nu wordt gebruikt (na opslaan bijgewerkt). */
function ProxyNow({ saved }: { saved: string }) {
  const { backend } = useApp();
  const [status, setStatus] = useState<ProxyStatus | null>(null);
  useEffect(() => {
    backend
      .proxyStatus()
      .then(setStatus)
      .catch(() => setStatus(null));
  }, [backend, saved]);
  if (!status) return null;
  return (
    <p className="card-note" role="status">
      {status.proxy ? `Nu in gebruik: ${status.proxy} (${PROXY_SOURCE[status.source]}).` : "Nu in gebruik: geen proxy (rechtstreeks)."}
      {status.pac &&
        ` Deze computer gebruikt een automatisch configuratiebestand (${status.pac}); dat kan ARNET niet lezen. Werkt internet niet? Vul dan het proxy-adres hieronder in.`}
    </p>
  );
}

/** Automatische updates: controleren, en pas na een klik installeren (ondertekend). */
function UpdateCard() {
  const { backend } = useApp();
  const [info, setInfo] = useState<UpdateInfo | null>(null);
  const [feedback, setFeedback] = useState<Feedback>(null);
  const [busy, setBusy] = useState(false);

  const check = async () => {
    setBusy(true);
    setFeedback(null);
    try {
      const i = await backend.updateCheck();
      setInfo(i);
      if (i.configured && !i.version) setFeedback({ ok: true, text: `Je hebt de nieuwste versie (${i.current}).` });
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };
  const install = async () => {
    setBusy(true);
    setFeedback({ ok: true, text: "Downloaden en controleren… ARNET start daarna opnieuw." });
    try {
      await trackDownload("update", "Update van ARNET Desktop", "settings", () => backend.updateInstall());
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
      setBusy(false);
    }
  };

  return (
    <section className="card">
      <h2>Updates</h2>
      <p className="muted">
        ARNET Desktop kijkt bij het opstarten of er een nieuwe versie is. Installeren gebeurt alleen als jij op "Nu
        installeren" klikt. Elke update is ondertekend; zonder geldige handtekening installeert ARNET niets.
      </p>
      {info && !info.configured && (
        <p className="muted">Automatische updates zijn in deze versie nog niet ingesteld. Download nieuwe versies via GitHub.</p>
      )}
      {info?.version && (
        <div className="signal" role="note">
          <p>
            <strong>Nieuwe versie {info.version}</strong> (je hebt {info.current}).
            {info.notes ? ` ${info.notes}` : ""}
          </p>
          {info.can_install ? (
            <button className="btn primary" disabled={busy} onClick={install}>
              Nu installeren
            </button>
          ) : (
            <p className="muted">
              Deze installatie (.deb) kan zichzelf niet bijwerken. Download de nieuwe versie op {info.download_url}
            </p>
          )}
        </div>
      )}
      <div className="row">
        <button className="btn ghost" disabled={busy} onClick={check}>
          Controleren op updates
        </button>
      </div>
      <Message feedback={feedback} />
    </section>
  );
}

/** ARNET-account: inloggen met hetzelfde account als Business OS (Supabase). */
function AccountCard() {
  const { backend } = useApp();
  const [status, setStatus] = useState<AccountStatus | null>(null);
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const [feedback, setFeedback] = useState<Feedback>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    backend
      .accountStatus()
      .then(setStatus)
      .catch((e) => setFeedback({ ok: false, text: errorText(e) }));
  }, [backend]);

  const run = async (f: () => Promise<void>) => {
    setBusy(true);
    setFeedback(null);
    try {
      await f();
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };

  const signIn = () =>
    run(async () => {
      const s = await backend.accountSignIn(email, password);
      setPassword("");
      setStatus(s);
    });

  const signOut = () =>
    run(async () => {
      await backend.accountSignOut();
      setStatus({ signed_in: false, account: null, organizations: [], message: null });
      setFeedback({ ok: true, text: "Uitgelogd" });
    });

  return (
    <section className="card">
      <h2>ARNET-account</h2>
      <p className="muted">
        Inloggen met je account van Business OS (Supabase). Je wachtwoord wordt niet bewaard; alleen een inlogsessie in
        de keyring van deze computer.
      </p>
      {status?.signed_in && status.account ? (
        <>
          <p>
            Ingelogd als <strong>{status.account.email}</strong>
          </p>
          {status.organizations.length > 0 ? (
            <ul>
              {status.organizations.map((o) => (
                <li key={o.id}>
                  {o.name} — {ROLES[o.role] ?? o.role}
                </li>
              ))}
            </ul>
          ) : (
            !status.message && <p className="muted">Nog geen organisatie gekoppeld aan dit account.</p>
          )}
          <button className="btn ghost" disabled={busy} onClick={signOut}>
            <LogOut size={16} aria-hidden /> Uitloggen
          </button>
        </>
      ) : (
        <>
          <label className="field">
            <span>E-mailadres</span>
            <input type="email" autoComplete="username" value={email} onChange={(e) => setEmail(e.target.value)} />
          </label>
          <label className="field">
            <span>Wachtwoord</span>
            <input
              type="password"
              autoComplete="current-password"
              value={password}
              onChange={(e) => setPassword(e.target.value)}
            />
          </label>
          <button className="btn" disabled={busy || !email || !password} onClick={signIn}>
            <LogIn size={16} aria-hidden /> Inloggen
          </button>
          <details>
            <summary className="small-text">Nog geen account, wachtwoord vergeten, of inloggen met Apple, Google of GitHub</summary>
            <AccountPanel />
          </details>
        </>
      )}
      {status?.message && <Message feedback={{ ok: false, text: status.message }} />}
      <Message feedback={feedback} />
    </section>
  );
}

/** B151 (AUIC fase 4): het geheugen van alle agents op één plek: zien, exporteren en wissen. */
function MemoryCard() {
  const { backend } = useApp();
  const [rows, setRows] = useState<MemoryCount[] | null>(null);
  const [sure, setSure] = useState<string | null>(null);
  const [note, setNote] = useState("");
  const load = useCallback(() => backend.memoryOverview().then(setRows).catch(() => setRows(null)), [backend]);
  useEffect(() => {
    void load();
  }, [load]);
  const key = (a: string | null) => a ?? "__gedeeld";
  const act = async (f: () => Promise<string>) => {
    setSure(null);
    try {
      setNote(await f());
    } catch (e) {
      setNote(errorText(e));
    }
    await load();
  };
  const exportNow = (agent: string | null) =>
    act(async () => {
      const r = await backend.memoryExport(agent);
      return `${r.count} items opgeslagen in ${r.path}`;
    });
  const wipe = (agent: string | null, naam: string) =>
    act(async () => `${naam}: ${await backend.memoryWipe(agent)} items gewist.`);
  const confirm = (id: string, label: string, onYes: () => void) =>
    sure === id ? (
      <span className="row wrap">
        <span className="small">{label}</span>
        <button className="btn small danger" onClick={onYes}>
          Ja, wissen
        </button>
        <button className="btn small ghost" onClick={() => setSure(null)}>
          Annuleren
        </button>
      </span>
    ) : (
      <button className="btn small ghost" onClick={() => setSure(id)}>
        Wissen
      </button>
    );
  return (
    <section className="card stack" aria-label="Geheugen van je agents">
      <h2>Geheugen van je agents</h2>
      <p className="muted">Wat je agents onthouden (feiten, lessen, voorkeuren). Sleutels en wachtwoorden worden nooit onthouden. Exporteren maakt een bestand in Documenten/ARNET.</p>
      {rows === null ? (
        <p className="muted">Het geheugen kon niet gelezen worden.</p>
      ) : rows.length === 0 ? (
        <p className="muted">Je agents onthouden nog niets.</p>
      ) : (
        <>
          <ul className="aria-caps">
            {rows.map((r) => (
              <li key={key(r.agent_id)}>
                <b>{r.naam}</b>{" "}
                <span className="muted small">
                  {r.goedgekeurd} goedgekeurd{r.voorstellen ? ` · ${r.voorstellen} voorstel(len)` : ""}
                </span>
                <div className="row wrap">
                  <button className="btn small ghost" onClick={() => void exportNow(r.agent_id)}>
                    Exporteren
                  </button>
                  {confirm(key(r.agent_id), `Alles wat ${r.naam} onthoudt wissen?`, () => void wipe(r.agent_id, r.naam))}
                </div>
              </li>
            ))}
          </ul>
          <div className="row wrap">
            <button className="btn small" onClick={() => void exportNow(null)}>
              Alles exporteren
            </button>
            {sure === "__alles" ? (
              confirm("__alles", "Het geheugen van ALLE agents wissen? Exporteer eerst als je het wilt bewaren.", () => void wipe(null, "Alle agents"))
            ) : (
              <button className="btn small ghost" onClick={() => setSure("__alles")}>
                Alles wissen
              </button>
            )}
          </div>
        </>
      )}
      {note && <p className="small" role="status">{note}</p>}
    </section>
  );
}

/** B144: licenties en vermeldingen van derden (Apache-2.0 vraagt dat de licentie en herkomst meegaan). */
function LicensesCard() {
  const { backend } = useApp();
  const [lic, setLic] = useState<Licenses | null>(null);
  const [open, setOpen] = useState<"" | "notices" | "license" | "inventaris">("");
  useEffect(() => {
    backend.licenses().then(setLic).catch(() => setLic(null));
  }, [backend]);
  if (!lic) return null;
  const text = open === "notices" ? lic.notices : open === "license" ? lic.openjarvis_license : open === "inventaris" ? lic.inventaris : "";
  const btn = (id: typeof open, label: string) => (
    <button className={`btn ${open === id ? "" : "ghost"}`} aria-pressed={open === id} onClick={() => setOpen(open === id ? "" : id)}>
      {label}
    </button>
  );
  return (
    <section className="card stack" aria-label="Licenties en vermeldingen">
      <h2>Licenties en vermeldingen</h2>
      <p className="muted">
        ARNET gebruikt open-source onderdelen{lic.onderdelen ? ` (${lic.onderdelen} in totaal)` : ""}. Delen van OpenJarvis zijn
        overgenomen onder de Apache-2.0-licentie; hieronder staat wat en wat ARNET heeft aangepast.
      </p>
      <div className="row wrap">
        {btn("notices", "Vermeldingen")}
        {btn("license", "Apache-2.0-licentie")}
        {btn("inventaris", "Alle onderdelen")}
      </div>
      {text && (
        <pre className="licenses-text" tabIndex={0} aria-label="Licentietekst" style={{ whiteSpace: "pre-wrap", maxHeight: "24rem", overflow: "auto" }}>
          {text}
        </pre>
      )}
    </section>
  );
}

/** B133: wat ARIA met welke app kan, met de echte stand (nooit "verbonden" zonder account en sleutel). */
function AriaCapabilitiesCard() {
  const { backend, settings } = useApp();
  const [caps, setCaps] = useState<AriaCapability[] | null>(null);
  const [sure, setSure] = useState<string | null>(null);
  const [note, setNote] = useState("");
  const load = useCallback(() => backend.ariaCapabilities().then(setCaps).catch(() => setCaps([])), [backend]);
  useEffect(() => {
    void load();
  }, [load, settings]);
  const revoke = async (c: AriaCapability) => {
    setSure(null);
    try {
      await backend.ariaRevoke(c.id);
      setNote(`${c.name}: ingetrokken. ARNET en ARIA kunnen er niet meer bij.`);
    } catch (e) {
      setNote(`${c.name}: ${errorText(e)}`);
    }
    await load();
  };
  const label: Record<string, [string, string]> = {
    lokaal: ["klaar", "ok"],
    verbonden: ["verbonden", "ok"],
    sleutel_aanwezig: ["sleutel aanwezig, niet gecontroleerd", "planned"],
    niet_gekoppeld: ["niet gekoppeld", "muted"],
    uit: ["staat uit", "muted"],
    geblokkeerd: ["noodstop", "danger"],
  };
  if (!caps) return null;
  return (
    <section className="card stack" aria-label="Wat ARIA kan per app">
      <h2>Wat ARIA kan per app</h2>
      <p className="muted">De echte stand: "verbonden" alleen als er een account gekoppeld is én de sleutel bewaard staat. Acties met ✋ vragen eerst jouw bevestiging.</p>
      <ul className="aria-caps">
        {caps.map((c) => (
          <li key={c.id}>
            <b>{c.name}</b> <span className={`badge ${label[c.status]?.[1] ?? "muted"}`}>{label[c.status]?.[0] ?? c.status}</span>
            <div className="muted small">
              {c.operations.map((o) => `${o.allowed ? "✓" : "–"} ${o.name}${o.confirm ? " ✋" : ""}`).join(" · ")}
            </div>
            {c.next && <div className="small">{c.next}</div>}
            {c.kan_intrekken &&
              (sure === c.id ? (
                <div className="row wrap">
                  <span className="small">Account en sleutels van {c.name} weghalen?</span>
                  <button className="btn small danger" onClick={() => void revoke(c)}>
                    Ja, intrekken
                  </button>
                  <button className="btn small ghost" onClick={() => setSure(null)}>
                    Annuleren
                  </button>
                </div>
              ) : (
                <button className="btn small ghost" onClick={() => setSure(c.id)}>
                  Intrekken
                </button>
              ))}
          </li>
        ))}
      </ul>
      {note && <p className="small" role="status">{note}</p>}
    </section>
  );
}

/** B136: wat ARIA laatst deed (uit het actielogboek), met uitkomst en taaknummer. */
function AriaHistoryCard() {
  const { backend } = useApp();
  const [items, setItems] = useState<AriaHistoryItem[] | null>(null);
  const load = useCallback(() => backend.ariaHistory(15).then(setItems).catch(() => setItems([])), [backend]);
  useEffect(() => {
    void load();
  }, [load]);
  const badge: Record<string, string> = { gelukt: "ok", onbekend: "planned", inloggen: "planned", geblokkeerd: "danger", mislukt: "danger" };
  if (!items) return null;
  return (
    <section className="card stack" aria-label="Wat ARIA laatst deed">
      <div className="row">
        <h2>Wat ARIA laatst deed</h2>
        <button className="btn small ghost" onClick={() => void load()}>
          Vernieuwen
        </button>
      </div>
      {items.length === 0 ? (
        <p className="muted">ARIA heeft nog niets gedaan.</p>
      ) : (
        <ul className="aria-history">
          {items.map((h, i) => (
            <li key={`${h.time}-${i}`}>
              <span className="muted small">{new Date(h.time).toLocaleString("nl-NL", { day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" })}</span> <b>{h.action}</b>{" "}
              <span className={`badge ${badge[h.outcome] ?? "muted"}`}>{h.outcome}</span>
              {h.detail && <span className="small"> {h.detail.slice(0, 140)}</span>}
              {h.task_id && <span className="muted small"> ({h.task_id})</span>}
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}

/** B456: de ArnetOS-broncodemap kiezen (mapvenster), erop slepen of intypen. ARNET controleert of het de broncode is. */
function SourceDirField() {
  const { backend, settings, reloadSettings } = useApp();
  const [note, setNote] = useState<{ ok: boolean; text: string } | null>(null);
  const [over, setOver] = useState(false);
  const zone = useRef<HTMLDivElement | null>(null);
  const done = useCallback(
    async (f: () => Promise<{ summary: string } | null>) => {
      setNote(null);
      try {
        const st = await f();
        if (!st) return;
        setNote({ ok: true, text: st.summary });
        await reloadSettings();
      } catch (e) {
        setNote({ ok: false, text: errorText(e) });
      }
    },
    [reloadSettings],
  );
  // Slepen in de desktop-app: het systeem geeft het echte pad van de map (de browser geeft dat niet).
  useEffect(() => {
    if (typeof window === "undefined" || !("__TAURI_INTERNALS__" in window)) return;
    let stop: (() => void) | undefined;
    let live = true;
    void import("@tauri-apps/api/webview").then(async (m) => {
      const un = await m.getCurrentWebview().onDragDropEvent((ev) => {
        const p = ev.payload;
        const r = zone.current?.getBoundingClientRect();
        const inside = (pos: { x: number; y: number }) => {
          if (!r) return false;
          const x = pos.x / window.devicePixelRatio;
          const y = pos.y / window.devicePixelRatio;
          return x >= r.left && x <= r.right && y >= r.top && y <= r.bottom;
        };
        if (p.type === "over") setOver(inside(p.position));
        else if (p.type === "leave") setOver(false);
        else if (p.type === "drop") {
          setOver(false);
          // Elke map die op deze pagina wordt losgelaten telt (de positie hangt af van schermschaal en zoom); veilig,
          // want alleen een echte ArnetOS-broncodemap wordt opgeslagen.
          if (p.paths.length) void done(() => backend.ariaArnetSourceSet(p.paths[0]));
        }
      });
      if (live) stop = un;
      else un();
    });
    return () => {
      live = false;
      stop?.();
    };
  }, [backend, done]);
  if (!settings) return null;
  return (
    <div className="field stack" aria-label="ArnetOS-broncodemap kiezen">
      <span>ArnetOS-broncodemap (optioneel, leeg = automatisch herkennen)</span>
      <div
        ref={zone}
        className={`card${over ? " drop-over" : ""}`}
        style={{ borderStyle: "dashed", padding: 12 }}
        onDragOver={(e) => e.preventDefault()}
        onDrop={(e) => {
          // In de browser-demo geeft slepen geen pad van je computer.
          e.preventDefault();
          if (!("__TAURI_INTERNALS__" in window)) void done(() => backend.ariaArnetSourceSet(e.dataTransfer?.files?.[0]?.name ?? ""));
        }}
      >
        <p className="small">Sleep de map met de ArnetOS-broncode hierheen, of kies hem. Een map erboven (bijv. de uitgepakte ZIP) of erin mag ook.</p>
        <div className="row">
          <button type="button" className="btn" onClick={() => void done(() => backend.ariaArnetSourcePick())}>
            Map kiezen…
          </button>
          <input
            aria-label="ArnetOS-broncodemap"
            defaultValue={settings.arnet_source_dir ?? ""}
            key={settings.arnet_source_dir ?? ""}
            placeholder="of typ het pad, bijv. C:\Users\Noah\Downloads\Arnetos Gemini"
            onBlur={(e) => {
              const v = e.target.value.trim();
              if (v === (settings.arnet_source_dir ?? "")) return;
              if (!v) {
                void done(async () => {
                  await backend.patchSettings({ arnet_source_dir: "", revision: settings.revision ?? "" });
                  return { summary: "Leeg: ARNET zoekt de broncode weer automatisch." };
                });
                return;
              }
              void done(() => backend.ariaArnetSourceSet(v));
            }}
          />
        </div>
      </div>
      <p className="muted small">
        Een map met de ARNET-broncode (een git-kopie of een uitgepakte zip). De geïnstalleerde app bevat de broncode niet. ARIA leest de code alleen als
        je dat vraagt; aanpassen kan pas met niveau 4 aan, na jouw klik op Toepassen, altijd met back-up en een overzicht van de wijzigingen. De app zelf
        verandert pas na opnieuw bouwen.
      </p>
      {note && (
        <p className={note.ok ? "ok-text" : "error-text"} role="status" style={{ whiteSpace: "pre-wrap" }}>
          {note.text}
        </p>
      )}
    </div>
  );
}

/** ARIA-acties (B102): wat ARIA zelf mag openen en lezen. Wordt meteen bewaard. */
function AriaActionsCard() {
  const { backend, settings, reloadSettings } = useApp();
  const [error, setError] = useState<string | null>(null);
  const [brave, setBrave] = useState<SecretStatus | null>(null);
  const [ghRead, setGhRead] = useState<SecretStatus | null>(null);
  const loadBrave = useCallback(() => {
    backend
      .secretStatus()
      .then((l) => {
        setBrave(l.find((x) => x.name === "brave_search_api_key") ?? null);
        setGhRead(l.find((x) => x.name === "arnet_broncode_github_token") ?? null);
      })
      .catch(() => setBrave(null));
  }, [backend]);
  useEffect(loadBrave, [loadBrave]);
  if (!settings) return null;
  const toggle = async (key: "aria_navigeren" | "aria_lezen" | "aria_opdrachten" | "aria_beheren", value: boolean) => {
    setError(null);
    try {
      await backend.patchSettings({ [key]: value, revision: settings.revision ?? "" });
      await reloadSettings();
    } catch (e) {
      setError(errorText(e));
    }
  };
  return (
    <section className="card stack" aria-label="ARIA-acties">
      <h2>ARIA-acties</h2>
      <p className="muted">
        Zeg of typ bijv. "ARIA, open Downloads", "open Meta Ads en ga naar campagnes" of "ga naar Facturen". ARIA opent alleen ARNET-schermen, bekende mappen en officiële
        websites, en zegt eerlijk wat er echt gebeurde. Versturen, publiceren, betalen en verwijderen blijven altijd via jouw goedkeuring; de noodstop houdt alles tegen.
      </p>
      <label className="row">
        <input type="checkbox" checked={settings.aria_navigeren} onChange={(e) => void toggle("aria_navigeren", e.target.checked)} aria-label="ARIA mag openen en navigeren" />
        <span>
          <b>Niveau 1 – openen en navigeren</b>: schermen, websites in de ARNET Browser en bekende mappen (Downloads, Documenten, …).
        </span>
      </label>
      <label className="row">
        <input type="checkbox" checked={settings.aria_lezen} onChange={(e) => void toggle("aria_lezen", e.target.checked)} aria-label="ARIA mag lezen via koppelingen" />
        <span>
          <b>Niveau 2 – lezen via koppelingen</b>: bijv. je lopende Meta-campagnes, alleen als je erom vraagt.
        </span>
      </label>
      <label className="row">
        <input type="checkbox" checked={settings.aria_opdrachten} onChange={(e) => void toggle("aria_opdrachten", e.target.checked)} aria-label="ARIA mag opdrachten aan agents geven" />
        <span>
          <b>Niveau 3 – opdrachten aan je agents</b>: bijv. "laat Marketing drie posts bedenken". De agent werkt met zijn eigen rechten, budget en goedkeuringen.
        </span>
      </label>
      <label className="row">
        <input type="checkbox" checked={settings.aria_beheren} onChange={(e) => void toggle("aria_beheren", e.target.checked)} aria-label="ARIA mag bestanden beheren en programma's sluiten" />
        <span>
          <b>Niveau 4 – bestanden beheren, aanmaken en broncode</b> (standaard uit): nieuwe bestanden aanmaken in bekende mappen (nooit stilzwijgend overschrijven), projectmappen maken in de ARNET-map, bestanden kopiëren, verplaatsen (na jouw
          bevestiging, met Ongedaan maken) en hernoemen, toegestane programma's netjes sluiten, velden invullen op een webpagina in de ARNET
          Browser (nooit wachtwoorden of betaalgegevens; versturen alleen na Bevestigen), en na jouw goedkeuring de lokale ArnetOS-broncode aanpassen (altijd met automatische back-up en diff). Verwijderen kan ARIA niet.
        </span>
      </label>
      <SourceDirField />
      <label className="field">
        <span>Zonder map: broncode lezen via GitHub (eigenaar/repository, leeg = uit)</span>
        <input
          aria-label="ArnetOS-broncode op GitHub"
          defaultValue={settings.arnet_source_github ?? ""}
          placeholder="MrAdo88/ArnetOs-E-commerce-edition"
          maxLength={140}
          onBlur={async (e) => {
            const v = e.target.value.trim();
            if (v === (settings.arnet_source_github ?? "")) return;
            setError(null);
            try {
              await backend.patchSettings({ arnet_source_github: v, revision: settings.revision ?? "" });
              await reloadSettings();
            } catch (err) {
              setError(errorText(err));
            }
          }}
        />
      </label>
      <label className="field">
        <span>Tak op GitHub</span>
        <input
          aria-label="Tak voor de ArnetOS-broncode"
          defaultValue={settings.arnet_source_github_branch ?? "main"}
          placeholder="main"
          maxLength={100}
          onBlur={async (e) => {
            const v = e.target.value.trim() || "main";
            if (v === (settings.arnet_source_github_branch ?? "main")) return;
            setError(null);
            try {
              await backend.patchSettings({ arnet_source_github_branch: v, revision: settings.revision ?? "" });
              await reloadSettings();
            } catch (err) {
              setError(errorText(err));
            }
          }}
        />
        <span className="muted small">
          Via GitHub kan ARIA de broncode alleen lezen en doorzoeken, nooit aanpassen. Een openbare repository werkt zonder sleutel (GitHub staat dan 60
          verzoeken per uur toe; ARNET bewaart wat al gelezen is). Wil je een hogere limiet, maak dan een eigen leessleutel hieronder.
        </span>
      </label>
      {ghRead && (
        <div className="stack">
          <span>
            <b>GitHub-leessleutel (optioneel)</b>: maak hem op github.com/settings/personal-access-tokens/new, kies "Only select repositories" met
            alleen deze repository, en bij Repository permissions alleen Contents: Read-only (Metadata: Read-only komt vanzelf). Plak hem alleen hier,
            nooit in de chat. De sleutel staat in de beveiligde sleutelopslag van je computer.
          </span>
          <SecretField status={ghRead} onChanged={loadBrave} />
        </div>
      )}
      <label className="field">
        <span>Plaats voor het weer</span>
        <input
          aria-label="Plaats voor het weer"
          defaultValue={settings.weer_plaats}
          placeholder="bijv. Utrecht"
          maxLength={80}
          onBlur={async (e) => {
            const v = e.target.value.trim();
            if (v === settings.weer_plaats) return;
            setError(null);
            try {
              await backend.patchSettings({ weer_plaats: v, revision: settings.revision ?? "" });
              await reloadSettings();
            } catch (err) {
              setError(errorText(err));
            }
          }}
        />
        <span className="muted small">Voor "wat voor weer is het?". Weer en nieuws komen van Open-Meteo, NOS en Tweakers (gratis, zonder sleutel), altijd met bron.</span>
      </label>
      <div className="stack">
        <span>
          <b>Zoeken op internet</b> (B158): zonder sleutel zoekt ARIA in Wikipedia (gratis). Met een eigen Brave Search-sleutel (Brave heeft een gratis
          abonnement) zoekt ARIA op het hele internet. De sleutel staat alleen in de beveiligde sleutelopslag van je computer.
        </span>
        {brave && <SecretField status={brave} onChanged={loadBrave} />}
      </div>
      <AriaProgramsList />
      <p className="card-note">Alles wat ARIA doet staat in het actielogboek.</p>
      {error && <Message feedback={{ ok: false, text: error }} />}
    </section>
  );
}

/**
 * Computertoegang (B258): mappen die agents mogen gebruiken. Alleen de gebruiker geeft hier een map vrij;
 * lezen mag dan meteen, wijzigen alleen als "schrijven" aan staat en dan nog per actie met goedkeuring.
 */
/**
 * Leerbank deel B (B290, B291): wat er opgeschoond klaarstaat om te delen. Er gaat niets vanzelf weg: de
 * gebruiker verstuurt elke bijdrage zelf. Toestemming uitzetten wist de lijst, en wat verstuurd is ook bij de
 * leerbank; lukt dat laatste niet, dan blijft het hier staan met de fout erbij.
 */
function LeerbankCard({ aan }: { aan: boolean }) {
  const { backend } = useApp();
  const [data, setData] = useState<LeerbankOverzicht | null>(null);
  const [note, setNote] = useState<{ ok: boolean; text: string } | null>(null);
  const [busy, setBusy] = useState(false);
  const [open, setOpen] = useState<number | null>(null);
  const load = useCallback(async () => {
    try {
      const o = await backend.leerbankOverzicht();
      // Toestemming ingetrokken: wat klaarstond gaat van de computer af.
      if (!o.aan && o.bijdragen.length > 0) {
        const verstuurd = o.bijdragen.some((b) => b.status === "verstuurd" || b.onzeker);
        try {
          const n = await backend.leerbankWissen();
          setNote({ ok: true, text: verstuurd ? `Toestemming staat uit: ${n} bijdrage(n) gewist, ook bij de leerbank.` : `Toestemming staat uit: ${n} bijdrage(n) gewist. Er was niets verstuurd.` });
          setData({ ...o, bijdragen: [] });
        } catch (e) {
          // Wissen bij de leerbank lukte niet: wat daar nog staat blijft hier zichtbaar.
          setNote({ ok: false, text: errorText(e) });
          setData(await backend.leerbankOverzicht());
        }
        return;
      }
      setData(o);
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    }
  }, [backend]);
  useEffect(() => {
    void load();
  }, [load, aan]);
  const run = async (work: () => Promise<string>) => {
    setBusy(true);
    setNote(null);
    try {
      setNote({ ok: true, text: await work() });
      await load();
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };
  const rows = data?.bijdragen ?? [];
  if (!aan && rows.length === 0) return note ? <p className={note.ok ? "ok-text" : "error-text"} role="status">{note.text}</p> : null;
  const STATUS: Record<string, string> = { klaar: "klaar om te delen", verstuurd: "verstuurd", weggehouden: "weggehouden door jou", afgekeurd: "niet klaargezet door het filter" };
  return (
    <div className="stack" role="group" aria-label="Leerbank: klaar om te delen">
      <MoreInfo summary={<><b>Er gaat niets vanzelf weg.</b> Jij keurt elke bijdrage zelf na en persoonsgegevens worden vooraf gewist.</>}>
        <p className="muted">
          <b>Er gaat niets vanzelf weg.</b> Je verstuurt elke bijdrage zelf, nadat je hebt gezien wat erin staat; daarvoor moet je zijn ingelogd bij je ARNET-account. Een verstuurde
          bijdrage kun je intrekken: die wordt dan ook bij de leerbank gewist. Uit elke opdracht zijn sleutels, e-mailadressen, telefoonnummers,
          rekening- en kaartnummers, postcodes, adressen, bestelnummers en de namen die ARNET van je klanten en relaties kent weggehaald. Blijft er iets twijfelachtigs over, dan wordt de opdracht
          niet klaargezet. Werk van een betaalde online AI gaat nooit mee; daarvan blijft alleen jouw vraag over.
        </p>
      </MoreInfo>
      <div className="row">
        {aan && (
          <button className="btn" disabled={busy} onClick={() => run(async () => { const [klaar, afgekeurd] = await backend.leerbankKlaarzetten(); return `${klaar} bijdrage(n) klaargezet, ${afgekeurd} niet klaargezet door het filter. Er is niets verstuurd.`; })}>
            Afgeronde opdrachten klaarzetten
          </button>
        )}
        {rows.length > 0 && (
          <button className="btn ghost" disabled={busy} onClick={() => run(async () => { const verstuurd = rows.some((b) => b.status === "verstuurd" || b.onzeker); const n = await backend.leerbankWissen(); return verstuurd ? `${n} bijdrage(n) gewist van deze computer; je bijdragen bij de leerbank zijn ook gewist.` : `${n} bijdrage(n) gewist van deze computer.`; })}>
            Alles wissen
          </button>
        )}
      </div>
      {note && <p className={note.ok ? "ok-text" : "error-text"} role="status">{note.text}</p>}
      {rows.length === 0 ? (
        <p className="muted">Er staat nog niets klaar.</p>
      ) : (
        <ul className="stack">
          {rows.map((b) => (
            <li key={b.id}>
              <button className="btn ghost" aria-expanded={open === b.id} onClick={() => setOpen(open === b.id ? null : b.id)}>
                Opdracht #{b.work_id}: {b.soort === "voorbeeld" ? "vraag, stappen en resultaat" : "alleen de vraag"}
              </button>{" "}
              <span className={`badge ${b.status === "klaar" || b.status === "verstuurd" ? "ok" : "warn"}`}>{STATUS[b.status] ?? b.status}</span>
              {b.reden && <div className="card-note">{b.reden}</div>}
              {b.onzeker && <div className="card-note">Niet zeker of deze bijdrage is aangekomen. Opnieuw versturen kan veilig: hij komt hooguit één keer aan.</div>}
              {b.laatste_fout && <div className="error-text">Laatste poging: {b.laatste_fout}</div>}
              {aan && b.status === "klaar" && (
                <button className="btn" disabled={busy} aria-label={`Bijdrage van opdracht ${b.work_id} versturen`} onClick={() => run(async () => { await backend.leerbankVersturen(b.id); return `Opdracht #${b.work_id} is verstuurd naar de leerbank.`; })}>
                  Versturen
                </button>
              )}
              {(b.status === "verstuurd" || b.onzeker) && (
                <button className="btn ghost" disabled={busy} aria-label={`Bijdrage van opdracht ${b.work_id} intrekken`} onClick={() => run(async () => { await backend.leerbankIntrekken(b.id); return `Opdracht #${b.work_id} is ingetrokken en gewist bij de leerbank.`; })}>
                  Intrekken
                </button>
              )}
              {b.status === "klaar" && !b.onzeker && (
                <button className="btn ghost" disabled={busy} aria-label={`Bijdrage van opdracht ${b.work_id} niet delen`} onClick={() => run(async () => { await backend.leerbankWeghouden(b.id); return `Opdracht #${b.work_id} wordt niet gedeeld; de opgeschoonde tekst is gewist.`; })}>
                  Niet delen
                </button>
              )}
              {open === b.id && b.inhoud && <pre className="pre-line" aria-label={b.status === "verstuurd" ? `Wat er van opdracht ${b.work_id} is gedeeld` : `Wat er van opdracht ${b.work_id} gedeeld zou worden`}>{JSON.stringify(b.inhoud, null, 2)}</pre>}
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}

function ComputerAccessCard() {
  const { backend, reloadSettings } = useApp();
  const [overview, setOverview] = useState<ComputerOverview | null>(null);
  const [path, setPath] = useState("");
  const [busy, setBusy] = useState(false);
  const [note, setNote] = useState<{ ok: boolean; text: string } | null>(null);
  const [backups, setBackups] = useState<ComputerBackup[]>([]);
  useEffect(() => {
    backend.computerOverview().then(setOverview).catch((e) => setNote({ ok: false, text: errorText(e) }));
    backend.computerBackups().then(setBackups).catch(() => setBackups([]));
  }, [backend]);
  const restore = async (b: ComputerBackup) => {
    setBusy(true);
    setNote(null);
    try {
      setNote({ ok: true, text: await backend.computerRestore(b.name) });
      setBackups(await backend.computerBackups());
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };
  const run = async (f: () => Promise<ComputerFolder[]>, done: string) => {
    setBusy(true);
    setNote(null);
    try {
      const folders = await f();
      setOverview((o) => ({ suggestions: o?.suggestions ?? [], programs: o?.programs ?? [], control: o?.control ?? { enabled: false, supported: false, reason: "" }, folders }));
      setNote({ ok: true, text: done });
      await reloadSettings();
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };
  const folders = overview?.folders ?? [];
  const open = (overview?.suggestions ?? []).filter(([, p]) => !folders.some((f) => f.path === p));
  const add = (p: string) => run(() => backend.computerGrant(p, false), `Vrijgegeven om te lezen: ${p}`).then(() => setPath(""));
  return (
    <section className="card stack" role="region" aria-label="Computertoegang">
      <h3>Computertoegang</h3>
      <MoreInfo summary="Agents komen alleen in de mappen die jij vrijgeeft; wijzigen vraagt altijd goedkeuring en maakt een back-up.">
        <p>
          Hier zie en beheer je in welke mappen op deze computer je agents mogen werken. Zonder vrijgegeven map komen ze nergens. Heeft een agent een map nodig, dan vraagt hij dat in het
          gesprek met ARIA en keur jij het daar goed of af; je kunt een map ook hier zelf vrijgeven. <b>Lezen</b> mag meteen in een vrijgegeven map. <b>Wijzigen</b> kan alleen
          als je dat per map aanzet, en dan vraagt ARNET je nog steeds om goedkeuring voor elke wijziging. Er wordt niets stil overschreven of gewist: van een bestand dat verandert of verdwijnt
          bewaart ARNET een reservekopie.
        </p>
      </MoreInfo>
      {folders.length === 0 ? (
        <p className="muted">Er is nog geen map vrijgegeven.</p>
      ) : (
        <ul aria-label="Vrijgegeven mappen" className="ca-rows">
          {folders.map((f) => (
            <li key={f.path}>
              <code>{f.path}</code>
              <label className="check">
                <input
                  type="checkbox"
                  checked={f.schrijven}
                  disabled={busy}
                  aria-label={`Wijzigen toestaan in ${f.path}`}
                  onChange={(e) => void run(() => backend.computerGrant(f.path, e.target.checked), e.target.checked ? `Wijzigen mag nu in ${f.path}, met goedkeuring per opdracht` : `Alleen lezen in ${f.path}`)}
                />
                <span>Wijzigen toestaan (met goedkeuring per opdracht)</span>
              </label>
              <button type="button" className="ghost" disabled={busy} aria-label={`Niet meer vrijgeven: ${f.path}`} onClick={() => void run(() => backend.computerRevoke(f.path), `Niet meer vrijgegeven: ${f.path}`)}>
                Intrekken
              </button>
            </li>
          ))}
        </ul>
      )}
      {open.length > 0 && (
        <div className="row" role="group" aria-label="Bekende mappen vrijgeven">
          {open.map(([name, p]) => (
            <button key={p} type="button" className="ghost" disabled={busy} title={p} onClick={() => void add(p)}>
              {name} vrijgeven
            </button>
          ))}
        </div>
      )}
      <div className="row">
        <input aria-label="Pad van een andere map" placeholder="Volledig pad van een andere map" value={path} onChange={(e) => setPath(e.target.value)} />
        <button type="button" disabled={busy || !path.trim()} onClick={() => void add(path)}>
          Map vrijgeven
        </button>
      </div>
      <p className="muted">
        Niet vrij te geven: je hele persoonlijke map, systeemmappen, de mappen van ARNET zelf en mappen met sleutels of browsergegevens. Sleutelbestanden worden nooit gelezen. Software
        installeren zit hier niet in.
      </p>
      <div className="stack" role="group" aria-label="Programma's die agents mogen draaien">
        <p>
          <b>Opdrachten uitvoeren</b>: vink aan welke programma's je agents mogen draaien. Dat kan alleen in een map waar wijzigen aan staat, alleen in de vaste vormen hieronder (geen vrije
          opdrachten), zonder internet waar je computer dat kan afschermen, en ARNET vraagt je goedkeuring voor elke opdracht.
        </p>
        {(overview?.programs ?? []).map((p) => (
          <label key={p.id} className="check">
            <input
              type="checkbox"
              checked={p.allowed}
              disabled={busy}
              aria-label={`${p.name} toestaan`}
              onChange={async (e) => {
                // Vooraf uitlezen: na het wachten staat het vinkje weer op de oude stand.
                const on = e.target.checked;
                setBusy(true);
                setNote(null);
                try {
                  const programs = await backend.computerProgram(p.id, on);
                  setOverview((o) => (o ? { ...o, programs } : o));
                  setNote({ ok: true, text: on ? `${p.name} mag nu, met goedkeuring per opdracht` : `${p.name} mag niet meer` });
                  await reloadSettings();
                } catch (err) {
                  setNote({ ok: false, text: errorText(err) });
                } finally {
                  setBusy(false);
                }
              }}
            />
            <span>
              {p.name} <span className="muted">— {p.commands}</span>
            </span>
          </label>
        ))}
      </div>
      <div className="stack" role="group" aria-label="Bediening met muis en toetsenbord">
        <MoreInfo summary={<><b>Bediening met muis en toetsenbord:</b> alleen voor toegestane programma's en altijd eerst na jouw goedkeuring.</>}>
          <p>
            <b>Bediening met muis en toetsenbord</b>: staat dit aan, dan mag een agent een programma bedienen dat je bij ARIA-acties hebt toegestaan. Hij laat je eerst de precieze stappen zien
            (klikken, typen, toetsen) en doet ze pas na jouw goedkeuring. ARNET zelf en vensters die om een wachtwoord of inlog vragen worden nooit bediend, en de noodstop stopt het meteen. Wat
            een klik in een ander programma verandert, kan ARNET niet terugdraaien.
          </p>
          <p className="muted">
            Hoort hierbij: <b>meekijken</b>. Een agent mag je vragen om één beeld van het venster van zo'n programma aan zijn AI-model te laten zien, bijvoorbeeld om een knop te vinden. Dat
            vraagt hij elke keer opnieuw, en in de vraag staat of het beeld op deze computer blijft of naar een online AI-dienst gaat. Alles wat op dat moment in het venster staat, is op het
            beeld te zien.
          </p>
        </MoreInfo>
        <label className="check">
          <input
            type="checkbox"
            checked={overview?.control.enabled ?? false}
            disabled={busy || !(overview?.control.supported ?? false)}
            aria-label="Bediening met muis en toetsenbord toestaan"
            onChange={async (e) => {
              const on = e.target.checked;
              setBusy(true);
              setNote(null);
              try {
                const control = await backend.computerControl(on);
                setOverview((o) => (o ? { ...o, control } : o));
                setNote({ ok: true, text: on ? "Bediening staat aan: elke reeks stappen vraagt eerst je goedkeuring" : "Bediening staat uit" });
                await reloadSettings();
              } catch (err) {
                setNote({ ok: false, text: errorText(err) });
              } finally {
                setBusy(false);
              }
            }}
          />
          <span>Bediening toestaan (met één goedkeuring per opdracht)</span>
        </label>
        {overview && !overview.control.supported && <p className="muted">Op deze computer kan dit nog niet: {overview.control.reason}</p>}
      </div>
      <details className="mk-adv">
        <summary>Reservekopieën ({backups.length})</summary>
        {backups.length === 0 ? (
          <p className="muted">Er zijn nog geen reservekopieën. Die komen er zodra een agent, met jouw goedkeuring, een bestand wijzigt of verwijdert.</p>
        ) : (
          <ul aria-label="Reservekopieën" className="ca-rows two">
            {backups.map((b) => (
              <li key={b.name}>
                <span>
                  <code>{b.original}</code> <span className="muted">({b.made_at})</span>
                </span>
                <button type="button" className="ghost" disabled={busy} aria-label={`Terugzetten: ${b.original} van ${b.made_at}`} onClick={() => void restore(b)}>
                  Terugzetten
                </button>
              </li>
            ))}
          </ul>
        )}
        <p className="muted">Terugzetten overschrijft niets stil: staat er intussen een andere versie, dan bewaart ARNET die eerst.</p>
      </details>
      {note && (
        <p role="status" aria-label="Uitkomst computertoegang" className={note.ok ? "ok-text" : "error-text"}>
          {note.text}
        </p>
      )}
    </section>
  );
}

/** Programma's die ARIA mag starten (B123): alleen na "Toestaan"; hier intrekken. */
function AriaProgramsList() {
  const { backend, settings, reloadSettings } = useApp();
  const [names, setNames] = useState<Record<string, string>>({});
  const [error, setError] = useState<string | null>(null);
  const [pick, setPick] = useState("");
  const change = async (id: string, allow: boolean) => {
    setError(null);
    try {
      await backend.ariaAllowApp(id, allow);
      await reloadSettings();
      setPick("");
    } catch (e) {
      setError(errorText(e));
    }
  };
  useEffect(() => {
    backend
      .ariaTargets()
      .then((t) => setNames(Object.fromEntries((t.installed ?? []).map((a) => [a.id, a.name]))))
      .catch(() => setNames({}));
  }, [backend]);
  const allowed = settings?.aria_apps_allowed ?? [];
  return (
    <div className="stack" role="region" aria-label="Programma's die ARIA mag starten">
      <p>
        <b>Programma's starten</b>: zeg bijv. "ARIA, open Blender". De eerste keer vraagt ARIA of dat mag; daarna start hij het programma en controleert hij of het echt draait.
      </p>
      {allowed.length === 0 ? (
        <p className="muted">ARIA mag nog geen programma's starten.</p>
      ) : (
        <ul>
          {allowed.map((id) => (
            <li key={id}>
              {names[id] ?? id}{" "}
              <button className="btn ghost small" onClick={() => void change(id, false)}>
                Intrekken
              </button>
            </li>
          ))}
        </ul>
      )}
      {/* B467: hier kon je alleen intrekken; ARIA verwees wel hierheen om een programma toe te staan. */}
      <div className="row">
        <select aria-label="Programma om toe te staan" value={pick} onChange={(e) => setPick(e.target.value)}>
          <option value="">Kies een programma…</option>
          {Object.entries(names)
            .filter(([id, name]) => !allowed.includes(id) && magToestaan(name))
            .sort((a, b) => a[1].localeCompare(b[1]))
            .map(([id, name]) => (
              <option key={id} value={id}>
                {name}
              </option>
            ))}
        </select>
        <button className="btn small" disabled={!pick} onClick={() => void change(pick, true)}>
          Toestaan
        </button>
      </div>
      <p className="muted">Een toegestaan programma mag ARIA starten. Staat Bediening met muis en toetsenbord aan (Computertoegang), dan mag een agent het ook bedienen; elke stap keur je eerst goed.</p>
      {error && <Message feedback={{ ok: false, text: error }} />}
    </div>
  );
}

function BackupCard() {
  const { backend, reloadSettings } = useApp();
  const [password, setPassword] = useState("");
  const [repeat, setRepeat] = useState("");
  const [feedback, setFeedback] = useState<Feedback>(null);
  const [busy, setBusy] = useState(false);

  const run = async (f: () => Promise<string | null>) => {
    setBusy(true);
    setFeedback(null);
    try {
      const text = await f();
      if (text) setFeedback({ ok: true, text });
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };

  const create = () =>
    run(async () => {
      if (password !== repeat) throw "De twee wachtwoorden zijn niet gelijk";
      const info = await backend.backupCreate(password);
      if (!info) return null;
      setPassword("");
      setRepeat("");
      return `Back-up opgeslagen: ${info.path}`;
    });

  const restore = () =>
    run(async () => {
      const date = await backend.backupRestore(password);
      if (!date) return null;
      setPassword("");
      await reloadSettings();
      return "Back-up teruggezet. Vul je API-sleutels opnieuw in en zet daarna de noodstop uit.";
    });

  return (
    <section className="card">
      <h2>Back-up</h2>
      <p className="muted">
        Eén versleuteld bestand met je database, instellingen en actielogboek, beveiligd met een wachtwoord dat je zelf kiest.
        Bewaar het op een USB-stick of externe schijf. API-sleutels en wachtwoorden gaan er bewust niet in. Zonder het
        wachtwoord kan niemand de back-up openen, ook jij niet: schrijf het op.
      </p>
      <div className="form-grid">
        <label className="field">
          <span>Wachtwoord back-up (minstens 10 tekens)</span>
          <input aria-label="Wachtwoord back-up" type="password" autoComplete="new-password" value={password} onChange={(e) => setPassword(e.target.value)} />
        </label>
        <label className="field">
          <span>Wachtwoord nog een keer (bij maken)</span>
          <input aria-label="Wachtwoord back-up herhalen" type="password" autoComplete="new-password" value={repeat} onChange={(e) => setRepeat(e.target.value)} />
        </label>
      </div>
      <div className="row">
        <button className="btn primary" disabled={busy || !password} onClick={create}>
          <HardDriveDownload size={16} aria-hidden /> Back-up maken…
        </button>
        <button className="btn ghost" disabled={busy || !password} onClick={restore}>
          <ArchiveRestore size={16} aria-hidden /> Terugzetten…
        </button>
      </div>
      <p className="muted">Terugzetten kan alleen met de noodstop aan, zodat geen agent tussendoor iets doet.</p>
      <Message feedback={feedback} />
    </section>
  );
}

const HOURS = Array.from({ length: 24 }, (_, h) => h);

const EVENTS: {
  key: "notify_approvals" | "notify_budget" | "notify_sales" | "notify_stock" | "notify_briefing" | "notify_tax" | "notify_support" | "notify_marketing" | "notify_dropship" | "notify_stream";
  label: string;
}[] = [
  { key: "notify_approvals", label: "Goedkeuring nodig" },
  { key: "notify_budget", label: "Budget bijna op of uitgave geblokkeerd" },
  { key: "notify_sales", label: "Omzet gisteren flink lager" },
  { key: "notify_stock", label: "Producten bijna uitverkocht" },
  { key: "notify_briefing", label: "Dagelijkse briefing van de CEO-agent" },
  { key: "notify_tax", label: "Herinnering btw-aangifte" },
  { key: "notify_support", label: "Nieuwe klantvraag" },
  { key: "notify_marketing", label: "Advertentie-advies" },
  { key: "notify_dropship", label: "Bestelling ligt stil (dropshipping)" },
  { key: "notify_stream", label: "Livestream begint of hapert" },
];

/** Achtergrond (B91): doorwerken met het venster dicht en starten bij inloggen; beide standaard uit. */
function BackgroundCard() {
  const { backend } = useApp();
  const [status, setStatus] = useState<BackgroundStatus | null>(null);
  const [feedback, setFeedback] = useState<Feedback>(null);
  useEffect(() => {
    backend.backgroundStatus().then(setStatus).catch((e) => setFeedback({ ok: false, text: errorText(e) }));
  }, [backend]);
  const save = async (k: BackgroundChoices) => {
    setFeedback(null);
    try {
      setStatus(await backend.backgroundSave(k));
      setFeedback({ ok: true, text: "Opgeslagen" });
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    }
  };
  const k = status?.keuzes;
  return (
    <section className="card" aria-label="Achtergrond">
      <h2>Achtergrond</h2>
      <p className="muted">
        Geplande taken en werk van je agents lopen alleen zolang ARNET draait. Op je eigen computer betekent dat: nooit als de computer uit
        staat of slaapt. Er is geen (betaalde) server nodig.
      </p>
      {k && (
        <>
          <label className="toggle">
            <input type="checkbox" checked={k.doorwerken} onChange={(e) => void save({ ...k, doorwerken: e.target.checked })} />
            <span>
              Doorwerken op de achtergrond
              <span className="muted"> — venster sluiten verbergt ARNET; een icoon bij de klok blijft staan. Afsluiten via dat icoon stopt alles.</span>
            </span>
          </label>
          <label className="toggle">
            <input type="checkbox" disabled={!k.doorwerken} checked={k.starten_bij_inloggen} onChange={(e) => void save({ ...k, starten_bij_inloggen: e.target.checked })} />
            <span>
              Starten bij inloggen
              <span className="muted"> — ARNET start zonder venster als je inlogt op deze computer (alleen met doorwerken aan).</span>
            </span>
          </label>
          <p role="status">{status.uitleg}</p>
        </>
      )}
      <Message feedback={feedback} />
    </section>
  );
}

function Message({ feedback }: { feedback: Feedback }) {
  if (!feedback) return null;
  return (
    <p className={feedback.ok ? "ok-text" : "error-text"} role="status">
      {feedback.text}
    </p>
  );
}

/** Korte uitleg in gewoon Nederlands + directe link waar elke API-sleutel gemaakt of opgehaald kan worden. */
const SECRET_HELP: Partial<Record<SecretName, { where: string; url?: string; linkLabel?: string }>> = {
  whatsapp_phone_number_id: {
    where: "Meta-app → WhatsApp → API-configuratie → kopieer het getal bij Telefoonnummer-ID (Phone number ID).",
    url: "https://developers.facebook.com/apps/",
    linkLabel: "Meta Apps openen",
  },
  whatsapp_access_token: {
    where: "Om te testen: tijdelijke token bij WhatsApp → API-configuratie (24u). Blijvend: maak een Systeemgebruiker in Meta Business met rechten whatsapp_business_messaging + whatsapp_business_management.",
    url: "https://business.facebook.com/settings/system-users",
    linkLabel: "Meta Systeemgebruikers",
  },
  whatsapp_app_secret: {
    where: "Meta-app → App-instellingen → Basis → klik Tonen bij App-geheim (controleert dat berichten echt van Meta komen).",
    url: "https://developers.facebook.com/apps/",
    linkLabel: "Meta App-instellingen",
  },
  whatsapp_verify_token: {
    where: "Zelf gekozen geheime tekst (of gebruik de knop 'Genereer verify-token' hierboven). Plak exact dezelfde tekst in Meta bij Webhook → Verificatietoken.",
  },
  callmebot_api_key: {
    where: "Gratis voor eenrichtings-meldingen: stuur 'I allow callmebot to send me messages' naar de CallMeBot-bot.",
    url: "https://www.callmebot.com/blog/free-api-whatsapp-messages/",
    linkLabel: "CallMeBot uitleg",
  },
  openai_api_key: {
    where: "OpenAI Platform → API keys → Create new secret key (begint met sk-).",
    url: "https://platform.openai.com/api-keys",
    linkLabel: "OpenAI sleutels",
  },
  anthropic_api_key: {
    where: "Anthropic Console → Settings → API Keys → Create Key (begint met sk-ant-).",
    url: "https://console.anthropic.com/settings/keys",
    linkLabel: "Claude sleutels",
  },
  gemini_api_key: {
    where: "Google AI Studio → Get API key → Create API key.",
    url: "https://aistudio.google.com/apikey",
    linkLabel: "Google AI Studio",
  },
  openrouter_api_key: {
    where: "OpenRouter → Keys → Create Key (één sleutel voor honderden AI-modellen).",
    url: "https://openrouter.ai/keys",
    linkLabel: "OpenRouter sleutels",
  },
  groq_api_key: {
    where: "Groq Console → API Keys → Create API Key.",
    url: "https://console.groq.com/keys",
    linkLabel: "Groq sleutels",
  },
  deepseek_api_key: {
    where: "DeepSeek Platform → API Keys → Create new API key.",
    url: "https://platform.deepseek.com/api_keys",
    linkLabel: "DeepSeek sleutels",
  },
  mistral_api_key: {
    where: "Mistral Console → API Keys → Create new key.",
    url: "https://console.mistral.ai/api-keys",
    linkLabel: "Mistral sleutels",
  },
  xai_api_key: {
    where: "xAI Console → API Keys → Create API Key.",
    url: "https://console.x.ai/",
    linkLabel: "xAI Console",
  },
  elevenlabs_api_key: {
    where: "ElevenLabs → Instellingen → API Keys → Create API Key.",
    url: "https://elevenlabs.io/app/settings/api-keys",
    linkLabel: "ElevenLabs sleutels",
  },
  brave_search_api_key: {
    where: "Brave Search API Dashboard → API Keys (gratis abonnement beschikbaar).",
    url: "https://api-dashboard.search.brave.com/app/keys",
    linkLabel: "Brave Search API",
  },
  github_token: {
    where: "GitHub → Settings → Developer settings → Personal access tokens (Fine-grained).",
    url: "https://github.com/settings/personal-access-tokens",
    linkLabel: "GitHub tokens",
  },
  notion_token: {
    where: "Notion → My Integrations → New integration → kopieer Internal Integration Secret.",
    url: "https://www.notion.so/profile/integrations",
    linkLabel: "Notion integraties",
  },
  shopify_client_secret: {
    where: "Shopify Dev Dashboard → Apps → jouw ARNET-app → Settings → Client secret.",
    url: "https://dev.shopify.com/dashboard",
    linkLabel: "Shopify Dev Dashboard",
  },
  meta_access_token: {
    where: "Meta Graph API Explorer of Business Systeemgebruiker (rechten: ads_read).",
    url: "https://developers.facebook.com/tools/explorer/",
    linkLabel: "Meta API Explorer",
  },
  meta_manage_token: {
    where: "Meta Business Systeemgebruiker met recht ads_management.",
    url: "https://business.facebook.com/settings/system-users",
    linkLabel: "Meta Systeemgebruikers",
  },
  meta_page_token: {
    where: "Meta Graph API Explorer → kies je Facebook-pagina (pages_manage_posts).",
    url: "https://developers.facebook.com/tools/explorer/",
    linkLabel: "Meta API Explorer",
  },
  youtube_client_secret: {
    where: "Google Cloud Console → APIs & Services → Credentials → OAuth 2.0 Client IDs.",
    url: "https://console.cloud.google.com/apis/credentials",
    linkLabel: "Google Cloud Console",
  },
  tiktok_client_secret: {
    where: "TikTok for Developers → Manage apps → jouw app → Client secret.",
    url: "https://developers.tiktok.com/apps/",
    linkLabel: "TikTok Developers",
  },
  pinterest_app_secret: {
    where: "Pinterest Developers → My Apps → jouw app → App secret.",
    url: "https://developers.pinterest.com/apps/",
    linkLabel: "Pinterest Developers",
  },
};

/** Invoerveld voor één sleutel. De opgeslagen waarde wordt nooit getoond. */
export function SecretField({ status, onChanged, plain }: { status: SecretStatus; onChanged: () => void; /** Geen geheim maar bijvoorbeeld een adres: leesbaar tijdens het typen, met dit voorbeeld. */ plain?: string }) {
  const { backend } = useApp();
  const [value, setValue] = useState("");
  const [busy, setBusy] = useState(false);
  const [feedback, setFeedback] = useState<Feedback>(null);
  const help = SECRET_HELP[status.name];

  const run = async (action: () => Promise<void>, done: string) => {
    setBusy(true);
    setFeedback(null);
    try {
      await action();
      setValue("");
      setFeedback({ ok: true, text: done });
      onChanged();
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="secret-field">
      <div className="row between">
        <span className="field-label">
          <KeyRound size={14} aria-hidden /> {status.label}
        </span>
        <span className={`badge ${status.stored ? "ok" : "off"}`}>{status.stored ? "Opgeslagen" : "Niet ingesteld"}</span>
      </div>
      <div className="row">
        <input
          type={plain ? "text" : "password"}
          autoComplete="off"
          aria-label={status.label}
          placeholder={plain ? (status.stored ? `Nieuw adres om te vervangen (${plain})` : plain) : status.stored ? "Nieuwe sleutel om te vervangen" : "Plak hier je sleutel"}
          value={value}
          onChange={(e) => setValue(e.target.value)}
        />
        <button
          className="btn primary"
          disabled={busy || !value.trim()}
          onClick={() => run(() => backend.setSecret(status.name, value), "Veilig opgeslagen in de systeem-keyring")}
        >
          Opslaan
        </button>
        {status.stored && (
          <button
            className="btn ghost"
            disabled={busy}
            aria-label={`${status.label} verwijderen`}
            onClick={() => run(() => backend.deleteSecret(status.name), "Sleutel verwijderd")}
          >
            <Trash2 size={16} aria-hidden />
          </button>
        )}
      </div>
      <Message feedback={feedback} />
      {help && (
        <div className="row between" style={{ gap: 8, marginTop: 4, flexWrap: "wrap" }}>
          <span className="muted small-text">{help.where}</span>
          {help.url && (
            <button
              type="button"
              className="btn ghost small"
              onClick={() => void backend.openLink(help.url!).catch(() => undefined)}
            >
              <ExternalLink size={13} aria-hidden /> {help.linkLabel ?? "Openen"}
            </button>
          )}
        </div>
      )}
    </div>
  );
}

/**
 * B255 (klantsimulatie WOO-002): WooCommerce koppelen met één knop. Leeg veld = wat er al staat blijft
 * staan; daarna wordt de verbinding meteen echt getest (zelfde handeling als "Nu ophalen").
 */
function WooConnect({ secret, onChanged }: { secret: (name: SecretName) => SecretStatus | undefined; onChanged: () => void }) {
  const { backend } = useApp();
  const fields: [SecretName, string, string, boolean][] = [
    ["woo_url", "Adres van je winkel", "https://mijn-webwinkel.nl", true],
    ["woo_consumer_key", "Consumer key", "ck_…", false],
    ["woo_consumer_secret", "Consumer secret", "cs_…", false],
  ];
  const [values, setValues] = useState<Record<string, string>>({});
  const [busy, setBusy] = useState(false);
  const [note, setNote] = useState<Feedback>(null);
  const anyStored = fields.some(([n]) => secret(n)?.stored);
  const anyTyped = fields.some(([n]) => (values[n] ?? "").trim());
  const run = async (work: () => Promise<string>) => {
    setBusy(true);
    setNote(null);
    try {
      setNote({ ok: true, text: await work() });
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
      onChanged();
    }
  };
  return (
    <div className="stack">
      {fields.map(([name, label, example, plain]) => {
        const st = secret(name);
        return (
          <label className="field" key={name}>
            <span className="row between">
              <span>{label}</span>
              <span className={`badge ${st?.stored ? "ok" : "off"}`}>{st?.stored ? "Opgeslagen" : "Niet ingesteld"}</span>
            </span>
            <input
              type={plain ? "text" : "password"}
              autoComplete="off"
              aria-label={`WooCommerce: ${label}`}
              placeholder={st?.stored ? "Leeg laten = niet wijzigen" : example}
              value={values[name] ?? ""}
              onChange={(e) => setValues((v) => ({ ...v, [name]: e.target.value }))}
            />
          </label>
        );
      })}
      <div className="row">
        <button
          className="btn primary"
          disabled={busy || (!anyTyped && !anyStored)}
          onClick={() =>
            void run(async () => {
              for (const [name] of fields) {
                const v = (values[name] ?? "").trim();
                if (v) await backend.setSecret(name, v);
              }
              setValues({});
              const st = await backend.wooSyncNow();
              return `Opgeslagen en verbonden met WooCommerce: ${st.items} product(en) en variant(en) gelezen`;
            })
          }
        >
          <PlugZap size={16} aria-hidden /> {anyTyped ? "Opslaan en testen" : "Verbinding testen"}
        </button>
        {anyStored && (
          <button
            className="btn ghost"
            disabled={busy}
            onClick={() =>
              void run(async () => {
                for (const [name] of fields) if (secret(name)?.stored) await backend.deleteSecret(name);
                return "WooCommerce-koppeling verwijderd";
              })
            }
          >
            <Trash2 size={16} aria-hidden /> Koppeling verwijderen
          </button>
        )}
      </div>
      <Message feedback={note} />
    </div>
  );
}

/** Taal en tijdzone blijven bij "weergave herstellen" (B100): dat is geen uiterlijk. */
function keepLanguage(w: Weergave): Pick<Weergave, "ui_language" | "chat_language" | "content_language" | "timezone"> {
  return { ui_language: w.ui_language, chat_language: w.chat_language, content_language: w.content_language, timezone: w.timezone };
}

const TIMEZONES: string[] = (() => {
  try {
    const f = (Intl as unknown as { supportedValuesOf?: (k: string) => string[] }).supportedValuesOf;
    return f ? f("timeZone") : [];
  } catch {
    return [];
  }
})();

/** Taal en tijdzone (B100): interface, gesprekken en zakelijke content apart; tijdzone los daarvan. */
function LanguageFields() {
  const { weergave, setWeergave } = useApp();
  const own = (v: string) => (["nl", "en", "ar"].includes(v) ? (v as UiLang) : "");
  const langs: [UiLang, string][] = [["nl", "Nederlands"], ["en", "English"], ["ar", "العربية"]];
  const system = Intl.DateTimeFormat().resolvedOptions().timeZone;
  return (
    <div className="form-grid" aria-label="Taal en tijdzone" role="group">
      <label className="field">
        <span>Taal van de interface</span>
        <select aria-label="Taal van de interface" value={weergave.ui_language || "nl"} onChange={(e) => setWeergave({ ui_language: own(e.target.value) || "nl" })}>
          {langs.map(([v, l]) => (
            <option key={v} value={v}>
              {l}
            </option>
          ))}
        </select>
      </label>
      <label className="field">
        <span>Taal van gesprekken (bij twijfel)</span>
        <select aria-label="Taal van gesprekken" value={weergave.chat_language} onChange={(e) => setWeergave({ chat_language: own(e.target.value) })}>
          <option value="">Zelfde als de interface</option>
          {langs.map(([v, l]) => (
            <option key={v} value={v}>
              {l}
            </option>
          ))}
        </select>
      </label>
      <label className="field">
        <span>Taal van zakelijke teksten</span>
        <select aria-label="Taal van zakelijke teksten" value={weergave.content_language} onChange={(e) => setWeergave({ content_language: own(e.target.value) })}>
          <option value="">Zelfde als de interface</option>
          {langs.map(([v, l]) => (
            <option key={v} value={v}>
              {l}
            </option>
          ))}
        </select>
      </label>
      <label className="field">
        <span>Tijdzone</span>
        {TIMEZONES.length > 0 ? (
          <select aria-label="Tijdzone" value={weergave.timezone} onChange={(e) => setWeergave({ timezone: e.target.value })}>
            <option value="">Van deze computer ({system})</option>
            {TIMEZONES.map((z) => (
              <option key={z} value={z}>
                {z}
              </option>
            ))}
          </select>
        ) : (
          <input aria-label="Tijdzone" placeholder={system} value={weergave.timezone} onChange={(e) => setWeergave({ timezone: e.target.value.trim() })} />
        )}
      </label>
    </div>
  );
}

/** Weergave (B73): naam, assistent, thema, ruimte, beweging en Home. Wordt meteen bewaard. */
/** Avatar van ARIA kiezen (B108): een personage uit de collectie, of terug naar het vaste portret. */
function AriaAvatarChoice() {
  const { weergave, setWeergave } = useApp();
  const [open, setOpen] = useState(false);
  const [studio, setStudio] = useState(false);
  const preset = getAvatarPreset(weergave.aria_avatar);
  const isAria3D = weergave.aria_avatar === ARIA_3D_MODEL_ID;
  const custom = weergave.avatar_custom?.aria;
  const name = weergave.assistant_name || "ARIA";
  const mode = ariaPresentatie(weergave);
  return (
    <>
    <div className="form-grid">
      <Segmented<AriaPresentatie>
        label={`Weergave van ${name}`}
        value={mode}
        options={[["2d", "2D · vast portret"], ["2.5d", "2.5D · levend, met diepte"], ["3d", "3D · personage"]]}
        onChange={(v) => {
          // 3D heeft een personage nodig: nog geen gekozen, dan eerst kiezen.
          if (v === "3d" && !preset && !isAria3D) setOpen(true);
          else setWeergave({ aria_weergave: v });
        }}
      />
    </div>
    {mode === "2.5d" && <Aria2D5Preview name={name} animated={weergave.avatar_motion && weergave.motion} />}
    {mode === "3d" && isAria3D && (
      <Aria3DPreview name={name} animated={weergave.avatar_motion && weergave.motion} qualityChoice={weergave.visual_kwaliteit ?? "auto"} />
    )}
    <div className="aria-avatar-row">
      {preset ? <AvatarPortrait avatarId={preset.id} size={48} custom={custom} /> : null}
      <span>
        Avatar van {name}: <b>{isAria3D ? `${name} 3D-model (GLB)` : preset ? preset.name : "vast portret"}</b>
      </span>
      <button
        className={`btn${isAria3D && mode === "3d" ? " primary" : ""}`}
        aria-pressed={isAria3D && mode === "3d"}
        onClick={() => setWeergave({ aria_avatar: ARIA_3D_MODEL_ID, aria_weergave: "3d" })}
      >
        {name} 3D-model (GLB)
      </button>
      <button className="btn" onClick={() => setOpen(true)}>
        Avatar van {name} kiezen
      </button>
      {preset && (
        <button className="btn" onClick={() => setStudio(true)}>
          Uiterlijk aanpassen
        </button>
      )}
      {studio && preset && (
        <AvatarStudio
          avatarId={preset.id}
          name={name}
          value={custom}
          onCancel={() => setStudio(false)}
          onSave={(c) => {
            const all = { ...(weergave.avatar_custom ?? {}) };
            if (c) all.aria = c;
            else delete all.aria;
            setWeergave({ avatar_custom: all });
            setStudio(false);
          }}
        />
      )}
      {open && (
        <AvatarPicker
          value={preset?.id ?? ""}
          onCancel={() => setOpen(false)}
          onChoose={(id) => {
            // Een personage kiezen = 3D tonen; "Standaardportret" = terug naar het vaste portret (2D).
            setWeergave({ aria_avatar: id, aria_weergave: id ? "3d" : "2d" });
            setOpen(false);
          }}
        />
      )}
    </div>
    </>
  );
}

/** 3D-kwaliteit en een proef van de 3D-engine op deze computer (B229). */
function Visual3DChoice() {
  const { weergave, setWeergave } = useApp();
  const [test, setTest] = useState(false);
  const gpu = useMemo(() => detectGpu(), []);
  const choice: VisualQualityChoice = weergave.visual_kwaliteit ?? "auto";
  const quality = resolveQuality(choice, gpu);
  const gpuText = gpu.webgl2 ? `${gpu.renderer ?? "naam onbekend"}${gpu.software ? " · geen grafische kaart gevonden: de processor tekent" : ""}` : gpu.reason ?? "";
  return (
    <div className="v3d-choice">
      <div className="form-grid">
        <Segmented<VisualQualityChoice>
          label="3D-kwaliteit"
          value={choice}
          options={[["auto", "Automatisch"], ["eco", "Eco"], ["balanced", "Balanced"], ["ultra", "Ultra"]]}
          onChange={(v) => setWeergave({ visual_kwaliteit: v })}
        />
      </div>
      <p className="small-text muted">
        Geldt voor de 3D-weergaven, zoals het 3D-web (Dashboard → Vergroten → 3D). {quality ? `Nu: ${QUALITY_LABEL[quality]}${choice === "auto" ? ", past zich aan op de gemeten snelheid" : ""}.` : gpu.reason}
      </p>
      <button className="btn" disabled={!quality} onClick={() => setTest(!test)}>
        {test ? "3D-proef sluiten" : "3D testen op deze computer"}
      </button>
      {test && quality && (
        <Suspense fallback={<p className="small-text muted">3D laden…</p>}>
          <Engine3DTest quality={quality} adaptive={choice === "auto"} motion={weergave.motion && weergave.avatar_motion} gpuText={gpuText} />
        </Suspense>
      )}
    </div>
  );
}

function WeergaveCard() {
  const { weergave, setWeergave, focus } = useApp();
  const ref = useRef<HTMLElement>(null);
  const [names, setNames] = useState({ display_name: weergave.display_name, assistant_name: weergave.assistant_name });
  useEffect(() => setNames({ display_name: weergave.display_name, assistant_name: weergave.assistant_name }), [weergave.display_name, weergave.assistant_name]);
  useEffect(() => {
    if (focus === "weergave") ref.current?.scrollIntoView?.({ block: "start" });
  }, [focus]);
  const changed = names.display_name.trim() !== weergave.display_name || names.assistant_name.trim() !== weergave.assistant_name;

  return (
    <section className="card" ref={ref} aria-label="Weergave">
      <h2>Weergave</h2>
      <p className="muted">Hoe ARNET eruitziet. Je keuzes worden meteen bewaard en gelden alleen op deze computer.</p>
      <div className="form-grid">
        <label className="field">
          <span>Je naam (in de begroeting)</span>
          <input value={names.display_name} maxLength={40} onChange={(e) => setNames({ ...names, display_name: e.target.value })} placeholder="bijv. Sanne" />
        </label>
        <label className="field">
          <span>Naam van de assistent</span>
          <input value={names.assistant_name} maxLength={20} onChange={(e) => setNames({ ...names, assistant_name: e.target.value })} />
        </label>
      </div>
      {changed && (
        <div className="row">
          <button className="btn primary" disabled={!names.assistant_name.trim()} onClick={() => setWeergave({ display_name: names.display_name.trim(), assistant_name: names.assistant_name.trim() })}>
            Namen bewaren
          </button>
        </div>
      )}
      <div className="form-grid">
        <Segmented<ThemeChoice> label="Thema" value={weergave.theme} options={[["donker", "Donker"], ["licht", "Licht"], ["systeem", "Systeem"]]} onChange={(theme) => setWeergave({ theme })} />
        <Segmented label="Tekstgrootte" value={weergave.text_size ?? "groot"} options={[["normaal", "Normaal"], ["groot", "Groot (aanbevolen)"], ["extra", "Extra groot"]]} onChange={(text_size) => setWeergave({ text_size })} />
        <Segmented<FontChoice> label="Lettertype" value={weergave.font_family ?? "inter"} options={[["inter", "Inter"], ["atkinson", "Atkinson (extra leesbaar)"], ["lexend", "Lexend"], ["jakarta", "Jakarta"], ["systeem", "Systeem"]]} onChange={(font_family) => setWeergave({ font_family })} />
        <Segmented<ReadingSpaceChoice> label="Leesruimte (alinea's)" value={weergave.reading_space ?? "ruim"} options={[["ruim", "Ruim (aanbevolen)"], ["normaal", "Normaal"]]} onChange={(reading_space) => setWeergave({ reading_space })} />
        <Segmented<ChatColorsChoice> label="Chat-kleuren (neongroen blijft)" value={weergave.chat_colors ?? "neon"} options={[["neon", "ARNET Neon (standaard)"], ["contrast", "Hoog contrast"], ["rustig", "Rustig"]]} onChange={(chat_colors) => setWeergave({ chat_colors })} />
        <Segmented label="Ruimte" value={weergave.density} options={[["ruim", "Ruim"], ["compact", "Compact"]]} onChange={(density) => setWeergave({ density })} />
        <Segmented label="Beweging (overgangen)" value={weergave.motion ? "aan" : "uit"} options={[["aan", "Aan"], ["uit", "Uit"]]} onChange={(v) => setWeergave({ motion: v === "aan" })} />
        <Segmented label="Avataranimaties" value={weergave.avatar_motion ? "aan" : "uit"} options={[["aan", "Aan"], ["uit", "Uit"]]} onChange={(v) => setWeergave({ avatar_motion: v === "aan" })} />
      </div>
      <div className="readability-preview" aria-label="Voorbeeld van je chatweergave">
        <div className="card-label">Live voorbeeld van je chat</div>
        <div className="chat-msg user">
          <div className="chat-bubble">Een product kost € 121 incl. 21% btw en inkoop is € 45 excl. btw. Wat is mijn marge?</div>
        </div>
        <div className="chat-msg bot">
          <div className="chat-bubble">
            <RichText
              highlightRoles
              assistantName={weergave.assistant_name || "ARIA"}
              text={"**Je brutomarge is 55% (€ 55,00 winst per stuk).**\n\n- Verkoopprijs excl. btw: **€ 100,00** (€ 21,00 btw)\n- Inkoopprijs excl. btw: **€ 45,00**\n\nWil je dat ik ook je verzend- en retourkosten meeneem?\n\nLet op: dit is alleen een voorbeeld om je lettertype, alinea's en kleuren te bekijken."}
            />
          </div>
        </div>
      </div>
      <AriaAvatarChoice />
      <Visual3DChoice />
      <LanguageFields />
      <MoreInfo summary="Alle lettertypes staan lokaal in ARNET (geen internet nodig).">
        <p className="card-note">
          Avataranimaties: de portretten van de agents bewegen rustig mee met wat ze doen; uit = stilstaande portretten. Vraagt je computer om minder beweging, of staat Beweging uit, dan staat alles stil. Vastgepinde apps kies je bij Applicaties; de blokken op Home via "Home
          aanpassen" onderaan Home.
        </p>
      </MoreInfo>
      <div className="row">
        <button className="btn ghost small" onClick={() => setWeergave({ ...DEFAULT_WEERGAVE, display_name: weergave.display_name, ...keepLanguage(weergave) })}>
          Standaardweergave herstellen
        </button>
      </div>
    </section>
  );
}

/** Schrijf alleen de velden terug die de gebruiker werkelijk heeft aangepast. */
function changedSettings(baseline: Settings, next: Settings): Partial<Settings> {
  return Object.fromEntries(
    (Object.keys(next) as (keyof Settings)[])
      .filter((key) => JSON.stringify(next[key]) !== JSON.stringify(baseline[key]))
      .map((key) => [key, next[key]]),
  ) as Partial<Settings>;
}

/** Bewaar niet-opgeslagen invoer als een andere kaart de serverinstellingen ververst. */
export function mergeSettingsDraft(previous: Settings | null, draft: Settings | null, latest: Settings | null): Settings | null {
  if (!draft || !previous || !latest) return latest;
  const patch = changedSettings(previous, draft);
  const conflicts = (Object.keys(patch) as (keyof Settings)[]).some((key) =>
    key !== "revision" && JSON.stringify(previous[key]) !== JSON.stringify(latest[key]) && JSON.stringify(draft[key]) !== JSON.stringify(latest[key]),
  );
  // Een volgend bericht met dezelfde serverwaarde mag een eerder conflict niet
  // stilzwijgend opheffen. Zonder aparte conflictvelden blijven we conservatief:
  // herladen, of alle lokale verschillen oplossen, is nodig voor een nieuwe versie.
  const unresolved = (draft.revision ?? "") !== (previous.revision ?? "")
    && (Object.keys(patch) as (keyof Settings)[]).some((key) => key !== "revision" && JSON.stringify(draft[key]) !== JSON.stringify(latest[key]));
  return { ...latest, ...patch, revision: conflicts || unresolved ? draft.revision : latest.revision };
}

/**
 * Meta (B128): de sleutel controleren (van wie, mag hij lezen?) en het advertentieaccount kiezen uit
 * de accounts die bij de sleutel horen, in plaats van het nummer over te tikken. Alleen lezen.
 */
function MetaAccountPicker({ current, onPick }: { current: string; onPick: (id: string) => void }) {
  const { backend } = useApp();
  const [check, setCheck] = useState<MetaTokenCheck | null>(null);
  const [accounts, setAccounts] = useState<AdAccountChoice[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const run = async (f: () => Promise<void>) => {
    setBusy(true);
    setError(null);
    try {
      await f();
    } catch (e) {
      setError(errorText(e));
    } finally {
      setBusy(false);
    }
  };
  return (
    <div className="stack" role="region" aria-label="Meta-account controleren en kiezen">
      <div className="row">
        <button className="btn ghost" disabled={busy} onClick={() => void run(async () => setCheck(await backend.marketingCheckToken()))}>
          Verbinding controleren
        </button>
        <button className="btn ghost" disabled={busy} onClick={() => void run(async () => setAccounts(await backend.marketingAccounts()))}>
          Account kiezen uit de lijst
        </button>
      </div>
      {check && (
        <p role="status" className={check.ads_read ? "ok-text" : "error-text"}>
          Sleutel van {check.user}: {check.ads_read ? "mag advertenties lezen (ads_read)." : "mist het recht ads_read; maak een sleutel met ads_read."}
          {check.extra.length > 0 && ` Let op: de sleutel kan ook meer (${check.extra.join(", ")}). ARNET gebruikt dat niet; een sleutel met alleen ads_read is veiliger.`}
        </p>
      )}
      {accounts && (accounts.length === 0 ? (
        <p className="muted">Deze sleutel hoort bij geen enkel advertentieaccount.</p>
      ) : (
        <ul aria-label="Advertentieaccounts bij deze sleutel">
          {accounts.map((a) => (
            <li key={a.account_id}>
              <b>{a.name || a.account_id}</b> ({a.account_id}, {a.currency}){a.active ? "" : " — uitgeschakeld bij Meta"}{" "}
              {a.account_id === current ? (
                <span className="badge ok">Gekozen</span>
              ) : (
                <button className="btn small" disabled={!a.active} onClick={() => onPick(a.account_id)}>
                  Kiezen
                </button>
              )}
            </li>
          ))}
        </ul>
      ))}
      {error && <Message feedback={{ ok: false, text: error }} />}
    </div>
  );
}

export function SettingsPage() {
  const { backend, settings, reloadSettings, edition } = useApp();
  const [form, setForm] = useState<Settings | null>(settings);
  const lastServerSettings = useRef<Settings | null>(settings);
  const [secrets, setSecrets] = useState<SecretStatus[]>([]);
  const [keyringError, setKeyringError] = useState<string | null>(null);
  const [saved, setSaved] = useState<Feedback>(null);
  const [ollama, setOllama] = useState<CheckResult | null>(null);
  const [aiCheck, setAiCheck] = useState<CheckResult | null>(null);
  const [pendingProvider, setPendingProvider] = useState<AiProvider | null>(null);
  const [discovered, setDiscovered] = useState<{ provider: string; ok: boolean; count: number; at: Date } | null>(null);
  const [supabase, setSupabase] = useState<CheckResult | null>(null);
  const [shop, setShop] = useState<Feedback>(null);
  const [bolNote, setBolNote] = useState<Feedback>(null);
  const [amzNote, setAmzNote] = useState<Feedback>(null);
  const [notifyResult, setNotifyResult] = useState<Feedback>(null);
  const [waHelperNote, setWaHelperNote] = useState<Feedback>(null);
  const [mailResult, setMailResult] = useState<Feedback>(null);
  const [busy, setBusy] = useState(false);
  const [confirmClear, setConfirmClear] = useState(false);
  const [cleared, setCleared] = useState<Feedback>(null);
  // Tegels en zoeken (B96): een link met een doel ("webshop", "weergave", …) opent die tegel meteen.
  const { focus, navigate, weergave, setWeergave } = useApp();
  const target = sectionFor(focus);
  const [cat, setCat] = useState<SettingsCat | null>(target ? SECTIONS[target].cat : null);
  const [query, setQuery] = useState("");
  const [confirmReset, setConfirmReset] = useState(false);
  const [resetDone, setResetDone] = useState<Feedback>(null);
  useEffect(() => {
    if (target) {
      setCat(SECTIONS[target].cat);
      setQuery("");
    }
  }, [target, focus]);

  const loadSecrets = () =>
    backend
      .secretStatus()
      .then((s) => {
        setSecrets(s);
        setKeyringError(null);
      })
      .catch((e) => {
        setSecrets([]);
        setKeyringError(errorText(e));
      });

  useEffect(() => {
    const previous = lastServerSettings.current;
    setForm((draft) => mergeSettingsDraft(previous, draft, settings));
    lastServerSettings.current = settings;
  }, [settings]);
  useEffect(() => {
    loadSecrets();
  }, [backend]);
  // Modelkiezer (B190): de lijst van de ingestelde aanbieder één keer vanzelf ophalen (kost niets: alleen de
  // modellijst, geen tekst). Zonder sleutel of adres niet: dan staat er wat er nog nodig is.
  const autoDiscovered = useRef(false);
  useEffect(() => {
    if (autoDiscovered.current || !settings) return;
    const p = aiProvider(settings.ai_provider);
    if (!p) return;
    const hasKey = !p.secret || !p.keyRequired || secrets.some((s) => s.name === p.secret && s.stored);
    if (settings.ai_provider === "compatibel" && !settings.ai_compat_url.trim()) return;
    if (!hasKey) return;
    if (p.secret && p.keyRequired && secrets.length === 0) return;
    autoDiscovered.current = true;
    const provider = settings.ai_provider;
    void (provider === "ollama" ? backend.checkOllama() : backend.checkAi(provider))
      .then((r) => {
        if (provider === "ollama") setOllama(r);
        else setAiCheck(r);
        setDiscovered({ provider, ok: r.ok, count: r.models.length, at: new Date() });
      })
      .catch(() => {});
  }, [settings, secrets, backend]);

  if (!form) return <p className="muted">Laden…</p>;

  const update = <K extends keyof Settings>(key: K, value: Settings[K]) => {
    setForm({ ...form, [key]: value });
    setSaved(null);
  };

  /** Slaat op en geeft true terug als dat lukte. */
  const save = async (next: Settings = form): Promise<boolean> => {
    try {
      const changes = await backend.patchSettings({ ...changedSettings(settings ?? next, next), revision: next.revision ?? "" });
      const fresh = await backend.getSettings();
      setForm((draft) => mergeSettingsDraft(next, draft, fresh));
      lastServerSettings.current = fresh;
      await reloadSettings();
      setSaved({ ok: true, text: changes.length ? `Opgeslagen (${changes.length} wijziging(en))` : "Niets gewijzigd" });
      return true;
    } catch (e) {
      setSaved({ ok: false, text: errorText(e) });
      return false;
    }
  };

  /** Keuzes (aanbieder, demo-modus) worden meteen opgeslagen; tekstvelden via de knop. */
  const choose = <K extends keyof Settings>(key: K, value: Settings[K]) => {
    const next = { ...form, [key]: value };
    setForm(next);
    void save(next);
  };

  const reloadAfterConflict = async () => {
    setBusy(true);
    try {
      const fresh = await backend.getSettings();
      setForm(fresh);
      lastServerSettings.current = fresh;
      await reloadSettings();
      setSaved({ ok: true, text: "Actuele instellingen geladen; niet-opgeslagen invoer is vervallen." });
    } catch (e) {
      setSaved({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };

  /** Opslaan en dan testen; geeft true als het opslaan lukte. */
  const test = async (check: () => Promise<CheckResult>, set: (r: CheckResult) => void, patch: Partial<Settings> = {}): Promise<boolean> => {
    setBusy(true);
    try {
      // Eerst opslaan; lukt dat niet, dan de reden bij deze kaart tonen (niet alleen onderaan).
      try {
        const next = { ...form, ...patch };
        await backend.patchSettings({ ...changedSettings(settings ?? next, next), revision: next.revision ?? "" });
        const fresh = await backend.getSettings();
        // De meegestuurde wijziging (bijv. een andere aanbieder) hoort bij het concept, anders toont het scherm de oude waarde.
        setForm((draft) => mergeSettingsDraft(next, draft ? { ...draft, ...patch } : draft, fresh));
        lastServerSettings.current = fresh;
        await reloadSettings();
      } catch (e) {
        set({ ok: false, message: errorText(e), models: [] });
        return false;
      }
      set(await check());
      return true;
    } catch (e) {
      set({ ok: false, message: errorText(e), models: [] });
      return false;
    } finally {
      setBusy(false);
    }
  };

  const testShop = async () => {
    setBusy(true);
    setShop(null);
    try {
      if (await save()) {
        const info = await backend.shopifyTest();
        setShop({ ok: true, text: `Verbonden met ${info.name} (${info.domain}, ${info.currency})` });
      }
    } catch (e) {
      setShop({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };

  const testNotification = async () => {
    setBusy(true);
    setNotifyResult(null);
    try {
      if (await save()) {
        const results = await backend.sendTestNotification();
        setNotifyResult({
          ok: results.every((r) => r.ok),
          text: results.map((r) => `${r.channel}: ${r.ok ? "gelukt" : r.message}`).join(" · "),
        });
      }
    } catch (e) {
      setNotifyResult({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };

  const testMail = async () => {
    setBusy(true);
    setMailResult(null);
    try {
      if (await save()) setMailResult({ ok: true, text: await backend.smtpTest() });
    } catch (e) {
      setMailResult({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };

  const clearDemo = async () => {
    try {
      await backend.clearDemo();
      setCleared({ ok: true, text: "Demogegevens gewist" });
    } catch (e) {
      setCleared({ ok: false, text: errorText(e) });
    } finally {
      setConfirmClear(false);
    }
  };

  const secret = (name: SecretName) => secrets.find((s) => s.name === name);
  // "Eigen AI-adres" zonder adres: nog niet opgeslagen (eerst het adres invullen). Apart bewaard, zodat
  // het opnieuw laden van de instellingen na een eerdere opslag deze keuze niet terugdraait.
  const shownProvider = pendingProvider ?? form.ai_provider;
  const info = aiProvider(shownProvider);
  const providerKey: SecretName | null = info?.secret ?? null;
  // Modelkiezer (B190): laatst gevonden lijst per aanbieder; "Verbonden" alleen na een echte, geslaagde controle.
  const shownCheck = shownProvider === "ollama" ? ollama : discovered?.provider === shownProvider ? aiCheck : null;
  const remember = (provider: string, r: CheckResult) => {
    if (provider === "ollama") setOllama(r);
    else setAiCheck(r);
    setDiscovered({ provider, ok: r.ok, count: r.models.length, at: new Date() });
  };
  const discover = async (provider: AiProvider) => {
    setBusy(true);
    try {
      remember(provider, await (provider === "ollama" ? backend.checkOllama() : backend.checkAi(provider)));
    } catch (e) {
      remember(provider, { ok: false, message: errorText(e), models: [] });
    } finally {
      setBusy(false);
    }
  };
  const providerState = (id: string): { text: string; tone: "ok" | "key" | "no" } => {
    const p = aiProvider(id);
    const used = id === form.ai_provider ? " · in gebruik" : "";
    if (discovered?.provider === id) {
      if (discovered.ok) return { text: `● Verbonden · ${discovered.count} model(len)${used}`, tone: "ok" };
      return { text: `● Niet bereikbaar${used}`, tone: "key" };
    }
    if (id === "ollama") return { text: `○ Op deze computer${used}`, tone: used ? "ok" : "no" };
    if (id === "compatibel") return form.ai_compat_url.trim() ? { text: `○ Adres ingesteld${used}`, tone: "no" } : { text: "○ Adres nodig", tone: "no" };
    const stored = p?.secret ? secret(p.secret)?.stored : false;
    return stored ? { text: `○ Sleutel ingesteld${used}`, tone: "no" } : { text: `● Sleutel nodig${used}`, tone: "key" };
  };

  const resetView = () => {
    setWeergave({ ...DEFAULT_WEERGAVE, display_name: weergave.display_name, assistant_name: weergave.assistant_name, voice_profiles: weergave.voice_profiles, voice_mic_ok: weergave.voice_mic_ok, ...keepLanguage(weergave) });
    setConfirmReset(false);
    setResetDone({ ok: true, text: "Weergave teruggezet. Sleutels, koppelingen, bedrijfsgegevens en je AI-keuze zijn niet veranderd." });
  };
  const showSave = !!(query.trim() || (cat && cat !== "privacy" && cat !== "opslag"));

  return (
    <SettingsNav.Provider value={{ cat, query, focus: target }}>
    <div className="stack narrow">
      <SettingsHeader
        cat={cat}
        query={query}
        onCat={(c) => {
          setCat(c);
          setResetDone(null);
        }}
        onQuery={setQuery}
        onReset={() => setConfirmReset(true)}
      />
      {confirmReset && (
        <div className="card warning" role="alertdialog" aria-label="Standaardinstellingen herstellen">
          <strong>Standaardinstellingen herstellen?</strong>
          <span className="muted">
            Dit zet de weergave terug: thema, ruimte, beweging, menu en de blokken op Home. Je naam, sleutels, koppelingen, bedrijfsgegevens en AI-keuze blijven staan.
          </span>
          <div className="row">
            <button className="btn stop" onClick={resetView}>
              Ja, herstellen
            </button>
            <button className="btn ghost" onClick={() => setConfirmReset(false)}>
              Annuleren
            </button>
          </div>
        </div>
      )}
      <Message feedback={resetDone} />
      {keyringError && (
        <div className="card warning" role="alert">
          <strong>De systeem-keyring is niet bereikbaar</strong>
          <span className="muted">
            API-sleutels kunnen daardoor nu niet veilig worden opgeslagen. Log uit en weer in, of start de computer
            opnieuw. Technische melding: {keyringError}
          </span>
        </div>
      )}
      <Sec id="ai-aanbieder">
      <section className="card">
        <h2>AI-aanbieder</h2>
        <p className="muted">Kies welke AI de agents gebruiken en tik daarna een model aan. Je kunt later altijd wisselen.</p>
        <div className="choices prov-grid" role="radiogroup" aria-label="AI-aanbieder">
          {AI_PROVIDERS.map((p) => {
            const st = providerState(p.id);
            return (
              <label key={p.id} className={`choice prov${shownProvider === p.id ? " selected" : ""}`}>
                <input
                  type="radio"
                  name="provider"
                  checked={shownProvider === p.id}
                  onChange={() => {
                    setAiCheck(null);
                    // Eigen adres zonder adres: eerst het veld laten invullen; opslaan bij "Verbinding testen".
                    if (p.id === "compatibel" && !form.ai_compat_url.trim()) setPendingProvider("compatibel");
                    else {
                      setPendingProvider(null);
                      // Het model van de vorige aanbieder gaat niet mee (CORE-004); de kern bewaakt dit ook.
                      if (p.id !== form.ai_provider) {
                        const next = { ...form, ai_provider: p.id, ai_model: "" };
                        setForm(next);
                        void save(next);
                      } else choose("ai_provider", p.id);
                    }
                  }}
                />
                <span>
                  <strong>{p.label}</strong>
                  {/* B220: alleen bij de gekozen dienst de uitleg; de rest blijft één korte regel. */}
                  {shownProvider === p.id && <span className="muted block">{p.note}</span>}
                  <span className={`prov-st ${st.tone}`}>{st.text}</span>
                </span>
              </label>
            );
          })}
        </div>

        {/* B221: Ollama installeren en een model downloaden, met knoppen, meteen hier. */}
        {shownProvider === "ollama" && <OllamaSetup onModels={() => void discover("ollama")} />}

        <ModelPicker
          provider={shownProvider}
          providerLabel={info?.label ?? shownProvider}
          models={shownCheck ? shownCheck.models : null}
          message={shownCheck?.message ?? null}
          ok={shownCheck ? shownCheck.ok : null}
          checkedAt={discovered?.provider === shownProvider ? discovered.at : null}
          value={shownProvider === form.ai_provider ? form.ai_model : ""}
          busy={busy}
          onPick={(id) => {
            if (shownProvider !== form.ai_provider) {
              setPendingProvider(null);
              void save({ ...form, ai_provider: shownProvider, ai_model: id });
            } else choose("ai_model", id);
          }}
          onDiscover={() => void discover(shownProvider)}
        >
          <label className="field">
            <span>Model</span>
            <input
              placeholder={info?.modelHint}
              value={form.ai_model}
              onChange={(e) => update("ai_model", e.target.value.trim())}
            />
          </label>
          <button className="btn ghost" disabled={busy} onClick={() => void save()}>
            <Save size={16} aria-hidden /> Modelnaam opslaan
          </button>
        </ModelPicker>

        <label className="toggle">
          <input type="checkbox" checked={!!form.ai_local_only} onChange={(e) => choose("ai_local_only", e.target.checked)} />
          <span><strong>Alleen gratis AI op deze computer</strong>
            <span className="muted block">Dan gebruikt ARNET alleen Ollama. Geen betaalde of online AI, ook niet als reservemodel of als een agent een andere AI heeft gekozen.</span>
          </span>
        </label>

        <label className="toggle">
          <input type="checkbox" checked={!!form.training_toestemming} onChange={(e) => choose("training_toestemming", e.target.checked)} />
          <span><strong>Mijn opdrachten mogen gebruikt worden om ARNET-modellen te trainen</strong>
            <span className="muted block">Standaard uit. Aan = ARNET mag van afgeronde opdrachten een trainingsbestand maken op deze computer. Sleutels, e-mailadressen, telefoonnummers, rekening- en kaartnummers worden afgeschermd; namen en adressen van mensen niet. Er wordt niets verstuurd en er is nog geen model getraind.</span>
          </span>
        </label>

        <label className="toggle">
          <input type="checkbox" checked={!!form.leerbank_delen} onChange={(e) => choose("leerbank_delen", e.target.checked)} />
          <span><strong>Bijdragen aan de leerbank</strong>
            <span className="muted block">Standaard uit. Aan = ARNET mag afgeronde opdrachten opschonen en klaarzetten om te delen, zodat ARNET voor iedereen beter wordt. Je ziet hieronder precies wat er klaarstaat en kunt elke bijdrage weghouden. Er gaat niets vanzelf weg: je verstuurt elke bijdrage zelf.</span>
          </span>
        </label>
        <LeerbankCard aan={!!settings?.leerbank_delen} />
        <details className="mk-adv">
          <summary>Meer opties</summary>
        <fieldset className="mk-rollen" aria-label="Lokaal model per rol">
          <legend><strong>Lokaal model per rol</strong></legend>
          <p className="muted">Alleen voor agents met Ollama-model "auto". Vul per rol de naam in van een model dat al op deze computer staat (bijv. qwen2.5:7b). Leeg = ARNET kiest zelf. Staat het model er niet, dan kiest ARNET uit wat er wel staat; nooit een betaalde AI. Dit zijn bestaande open modellen. ARNET's eigen proefmodel Dunky kan hier (nog) niet: het verzon in een proef met ARIA acties.</p>
          {([["ai_rol_klein", "Klein: herkennen en eenvoudige taken"], ["ai_rol_midden", "Midden (The Mule): gereedschap en werk in stappen"], ["ai_rol_groot", "Groot (Dark Horse): plannen, rekenen, redeneren"]] as const).map(([key, label]) => (
            <label key={key}>
              {label}
              <input value={form[key] ?? ""} onChange={(e) => update(key, e.target.value.trim())} />
            </label>
          ))}
          <button className="btn ghost" disabled={busy} onClick={() => void save()}>
            <Save size={16} aria-hidden /> Rollen opslaan
          </button>
        </fieldset>
        <label className="toggle">
          <input type="checkbox" checked={form.autonomous_reasoning_local}
            onChange={(e) => choose("autonomous_reasoning_local", e.target.checked)} />
          <span><strong>AI-advies bij afgerond bedrijfsonderzoek</strong>
            <span className="muted block">Bekijk bij Taken het CEO-model en de gegevens. Je geeft per onderzoek toestemming voor maximaal twee modeloproepen. De CEO heeft autonomieniveau 3 of hoger nodig.</span>
          </span>
        </label>
        </details>
        {form.ai_provider === "ollama" && shownProvider === "ollama" ? (
          <>
            <label className="field">
              <span>Ollama-adres</span>
              <input value={form.ollama_url} onChange={(e) => update("ollama_url", e.target.value)} />
            </label>
            <button className="btn primary" disabled={busy} onClick={() => void test(backend.checkOllama, (r) => remember("ollama", r))}>
              <PlugZap size={16} aria-hidden /> Verbinding testen
            </button>
            {/* Het resultaat ook hier, bij de knop: de modelkiezer erboven staat vaak buiten beeld. */}
            <Message feedback={shownCheck ? { ok: shownCheck.ok, text: shownCheck.message } : null} />
          </>
        ) : (
          <>
            {info?.external && (
              <p className="muted" role="note">
                Let op: met {info.label} gaan de opdrachten van je agents (en de gegevens die erin staan) naar die aanbieder. Wil je dat
                niet, kies dan Ollama. Kosten bewaak je per agent bij Agents → Instellingen → Budget.
              </p>
            )}
            {shownProvider === "compatibel" && (
              <label className="field">
                <span>Adres van je eigen AI</span>
                <input
                  placeholder="bijv. http://localhost:1234/v1 (LM Studio)"
                  value={form.ai_compat_url}
                  onChange={(e) => update("ai_compat_url", e.target.value.trim())}
                />
              </label>
            )}
            {providerKey && secret(providerKey) && <SecretField status={secret(providerKey)!} onChanged={loadSecrets} />}
            <button
              className="btn primary"
              disabled={busy}
              onClick={() =>
                void test(() => backend.checkAi(shownProvider), (r) => remember(shownProvider, r), { ai_provider: shownProvider }).then((ok) => ok && setPendingProvider(null))
              }
            >
              <PlugZap size={16} aria-hidden /> Verbinding testen
            </button>
            <Message feedback={shownCheck ? { ok: shownCheck.ok, text: shownCheck.message } : null} />
          </>
        )}
      </section>
      </Sec>

      <Sec id="ai-modellen">
        <AiRegister />
      </Sec>

      <Sec id="database">
      <section className="card">
        <h2>Database (Supabase)</h2>
        <p className="muted">
          Voor je ARNET-account, synchronisatie en back-up: het project van Business OS. Alleen de anon-sleutel —
          nooit de service_role-sleutel.
        </p>
        <label className="field">
          <span>Project-adres</span>
          <input
            placeholder="https://jouwproject.supabase.co"
            value={form.supabase_url}
            onChange={(e) => update("supabase_url", e.target.value.trim())}
          />
        </label>
        {secret("supabase_anon_key") && (
          <SecretField status={secret("supabase_anon_key")!} onChanged={loadSecrets} />
        )}
        <button className="btn ghost" disabled={busy} onClick={() => test(backend.testSupabase, setSupabase)}>
          <PlugZap size={16} aria-hidden /> Verbinding testen
        </button>
        {supabase && <Message feedback={{ ok: supabase.ok, text: supabase.message }} />}
      </section>
      </Sec>

      <Sec id="editie">
        <EditionCard />
      </Sec>

      <Sec id="account">
        <AccountCard />
      </Sec>

      <Sec id="updates">
        <UpdateCard />
        <LicensesCard />
      </Sec>

      <Sec id="netwerk">
      <section className="card">
        <h2>Netwerk (proxy)</h2>
        <p className="muted">
          Alleen nodig op een bedrijfsnetwerk dat internet via een proxy laat lopen. Leeg laten = de proxy die op deze
          computer is ingesteld (Windows: Internetopties, Mac: Netwerk → Proxy's), anders rechtstreeks. Ollama op deze
          computer gaat nooit via de proxy.
        </p>
        <ProxyNow saved={settings?.proxy_url ?? ""} />
        <label className="field">
          <span>Proxy-adres</span>
          <input
            placeholder="http://proxy.bedrijf.nl:8080"
            value={form.proxy_url}
            onChange={(e) => update("proxy_url", e.target.value.trim())}
          />
        </label>
      </section>
      </Sec>

      {edition?.agents.includes("eng_lead") && (
        <Sec id="projecten">
        <section className="card">
          <h2>Projecten (engineering-team)</h2>
          <p className="muted">
            De engineering-agents lezen alleen projecten in deze map, slaan voorstellen op in <code>.arnet/voorstellen</code> van het project
            en wijzigen je broncode niet. Sleutelbestanden (zoals <code>.env</code>) lezen ze nooit. Leeg laten = de map Projecten in je
            persoonlijke map.
          </p>
          <label className="field">
            <span>Projectmap</span>
            <input placeholder="bijv. C:\Users\naam\Projecten" value={form.projects_dir} onChange={(e) => update("projects_dir", e.target.value.trim())} />
          </label>
        </section>
        </Sec>
      )}

      <Sec id="webshop">
      <section className="card">
        <h2>Webshop (Shopify)</h2>
        <p className="muted">
          De Shopify-agent leest producten, voorraad en bestellingen. Iets veranderen (prijs, voorraad, publiceren, nieuw
          concept) gebeurt alleen na jouw goedkeuring of als routine die jij zelf aanzet (Webshop → Winkelacties).
        </p>
        {/* B247 (klantsimulatie SHOPIFY-001): stap voor stap in plaats van één dichte alinea. */}
        <details className="mk-adv" open={!form.shopify_shop}>
          <summary>Zo koppel je Shopify (eenmalig, ongeveer 10 minuten)</summary>
          <ol aria-label="Shopify koppelen in stappen">
            <li>
              Ga naar <code>dev.shopify.com/dashboard</code> en log in met het account van je winkel.{" "}
              <button type="button" className="btn ghost small" onClick={() => void backend.openLink("https://dev.shopify.com/dashboard").catch(() => undefined)}>
                Dev Dashboard openen
              </button>
            </li>
            <li>
              Kies <strong>Apps → Create app → Start from Dev Dashboard</strong> en noem de app ARNET OS.
            </li>
            <li>
              Kies <strong>Versions → Create version</strong>. Zet bij de toegangsrechten: <code>read_products</code>, <code>read_orders</code>,{" "}
              <code>read_inventory</code>, <code>write_products</code> en <code>write_inventory</code>. Klik op <strong>Release</strong>.
            </li>
            <li>
              Kies <strong>Home → Install app</strong> en installeer de app op je winkel.
            </li>
            <li>
              Open <strong>Settings</strong> van de app. Daar staan de Client ID en het Client secret.
            </li>
            <li>Vul hieronder de winkelnaam, de Client-ID en het Client-secret in en sla op.</li>
            <li>
              Klik op <strong>Verbinding testen</strong>.
            </li>
          </ol>
          <p className="muted small-text">
            Let op: de app en de winkel moeten in dezelfde organisatie staan, anders weigert Shopify. Deel de sleutels nooit in een chat of e-mail.
          </p>
        </details>
        <label className="field">
          <span>Winkelnaam</span>
          <input
            placeholder="jouwwinkel (van jouwwinkel.myshopify.com)"
            value={form.shopify_shop}
            onChange={(e) => update("shopify_shop", e.target.value.trim())}
          />
        </label>
        <label className="field">
          <span>Client-ID</span>
          <input
            autoComplete="off"
            value={form.shopify_client_id}
            onChange={(e) => update("shopify_client_id", e.target.value.trim())}
          />
        </label>
        {secret("shopify_client_secret") && (
          <SecretField status={secret("shopify_client_secret")!} onChanged={loadSecrets} />
        )}
        <details>
          <summary className="muted">Oudere winkel met een bestaand toegangstoken?</summary>
          {secret("shopify_access_token") && (
            <SecretField status={secret("shopify_access_token")!} onChanged={loadSecrets} />
          )}
        </details>
        <button className="btn ghost" disabled={busy} onClick={testShop}>
          <PlugZap size={16} aria-hidden /> Verbinding testen
        </button>
        <Message feedback={shop} />
      </section>
      <section className="card" role="region" aria-label="bol.com koppelen">
        <h2>bol.com (Retailer API)</h2>
        <p className="muted">
          Maak in het bol.com Seller Dashboard (Instellingen → API-instellingen) een sleutel voor de Retailer API en vul hieronder de Client ID en het
          Client secret in. Ze worden alleen in de beveiligde sleutelopslag van je computer bewaard. ARNET leest je aanbiedingen; prijs of voorraad aanpassen
          gebeurt alleen na jouw goedkeuring of als routine die jij zelf aanzet.
        </p>
        {secret("bol_client_id") && <SecretField status={secret("bol_client_id")!} onChanged={loadSecrets} />}
        {secret("bol_client_secret") && <SecretField status={secret("bol_client_secret")!} onChanged={loadSecrets} />}
        <button
          className="btn ghost"
          disabled={busy}
          onClick={async () => {
            setBusy(true);
            setBolNote(null);
            try {
              const st = await backend.bolSyncNow();
              setBolNote({ ok: true, text: `Verbonden met bol.com: ${st.offers} aanbieding(en) gelezen` });
            } catch (e) {
              setBolNote({ ok: false, text: errorText(e) });
            } finally {
              setBusy(false);
            }
          }}
        >
          <PlugZap size={16} aria-hidden /> Verbinding testen
        </button>
        <Message feedback={bolNote} />
      </section>
      <section className="card" role="region" aria-label="WooCommerce koppelen">
        <h2>WooCommerce</h2>
        <p className="muted">
          Maak in WordPress bij WooCommerce → Instellingen → Geavanceerd → REST API een sleutel met de rechten <strong>Lezen/Schrijven</strong>, en vul
          hieronder het adres van je winkel (met https://), de Consumer key en het Consumer secret in. Alles wordt alleen in de beveiligde sleutelopslag van
          je computer bewaard. Aanpassen gebeurt alleen na jouw goedkeuring of als routine die jij zelf aanzet.
        </p>
        {/* B255 (klantsimulatie WOO-002): drie velden, één knop "Opslaan en testen". */}
        <WooConnect secret={secret} onChanged={loadSecrets} />
      </section>
      <section className="card" role="region" aria-label="Amazon koppelen">
        <h2>Amazon (Seller Central)</h2>
        <p className="muted">
          Voor Amazon heb je een eigen ontwikkelaarsapp nodig (Seller Central → Apps en diensten → Apps ontwikkelen; rol "Product Listing", en voor je bestellingen ook
          "Inventory and Order Tracking"). Vul daarna de
          Client ID, het Client secret, de vernieuwingssleutel (refresh token) en je Verkopers-ID (Seller Central → Instellingen → Accountgegevens) in. De
          marktplaats is standaard Nederland. Alles blijft in de beveiligde sleutelopslag van je computer. ARNET laat elke wijziging eerst door Amazon
          controleren en past pas daarna echt aan, alleen na jouw goedkeuring of als routine die jij zelf aanzet.
        </p>
        {(["amazon_client_id", "amazon_client_secret", "amazon_refresh_token", "amazon_seller_id", "amazon_marketplace"] as const).map((n) =>
          secret(n) ? <SecretField key={n} status={secret(n)!} onChanged={loadSecrets} /> : null,
        )}
        <button
          className="btn ghost"
          disabled={busy}
          onClick={async () => {
            setBusy(true);
            setAmzNote(null);
            try {
              const st = await backend.amazonSyncNow();
              setAmzNote({ ok: true, text: `Verbonden met Amazon (${st.marketplace}): ${st.items} listing(s) gelezen` });
            } catch (e) {
              setAmzNote({ ok: false, text: errorText(e) });
            } finally {
              setBusy(false);
            }
          }}
        >
          <PlugZap size={16} aria-hidden /> Verbinding testen
        </button>
        <Message feedback={amzNote} />
      </section>
      </Sec>

      <Sec id="meldingen">
      <section className="card">
        <h2>Meldingen (Executive Assistant)</h2>
        <p className="muted">
          De assistent stuurt jou een bericht als er iets gebeurt. Meerdere meldingen worden gebundeld (hooguit één
          bericht per 10 minuten, maximaal 20 per dag). Tijdens de stille uren wacht hij tot de ochtend. Hij kan zelf
          niets goedkeuren of uitgeven.
        </p>
        <label className="toggle">
          <input type="checkbox" checked={form.notify_desktop} onChange={(e) => choose("notify_desktop", e.target.checked)} />
          <span>
            <strong>Meldingen op het bureaublad</strong>
            <span className="muted block">Een pop-up rechtsonder op deze computer. Gratis en zonder internet.</span>
          </span>
        </label>

        <label className="field">
          <span>Je WhatsApp-nummer (met landcode)</span>
          <input
            placeholder="+31612345678"
            autoComplete="off"
            value={form.whatsapp_phone}
            onChange={(e) => update("whatsapp_phone", e.target.value.replace(/[\s()-]/g, ""))}
          />
        </label>
        {secret("callmebot_api_key") && <SecretField status={secret("callmebot_api_key")!} onChanged={loadSecrets} />}
        <details>
          <summary className="muted">Hoe krijg ik een CallMeBot-sleutel? (gratis, eenmalig)</summary>
          <ol className="steps">
            <li>
              Open <code>callmebot.com/blog/free-api-whatsapp-messages</code> en sla het WhatsApp-nummer van de bot op in
              je contacten.{" "}
              <button
                type="button"
                className="btn ghost small"
                onClick={() => void backend.openLink("https://www.callmebot.com/blog/free-api-whatsapp-messages/").catch(() => undefined)}
              >
                <ExternalLink size={13} aria-hidden /> CallMeBot openen
              </button>
            </li>
            <li>
              Stuur de bot via WhatsApp: <code>I allow callmebot to send me messages</code>
            </li>
            <li>Je krijgt binnen een paar minuten een API-sleutel terug. Plak die hierboven en klik Opslaan.</li>
          </ol>
          <p className="muted">
            CallMeBot is een gratis dienst voor persoonlijk gebruik: berichten gaan alleen naar je eigen nummer. De
            berichttekst gaat via hun server.
          </p>
        </details>

        <div className="row">
          <span className="field-label">Stille uren van</span>
          <select aria-label="Stille uren van" value={form.quiet_from} onChange={(e) => choose("quiet_from", Number(e.target.value))}>
            {HOURS.map((h) => (
              <option key={h} value={h}>{`${h}:00`}</option>
            ))}
          </select>
          <span className="field-label">tot</span>
          <select aria-label="Stille uren tot" value={form.quiet_until} onChange={(e) => choose("quiet_until", Number(e.target.value))}>
            {HOURS.map((h) => (
              <option key={h} value={h}>{`${h}:00`}</option>
            ))}
          </select>
          {form.quiet_from === form.quiet_until && <span className="muted">(geen stille uren)</span>}
        </div>

        <div className="checks" role="group" aria-label="Waarover wil je een melding?">
          {EVENTS.map((ev) => (
            <label key={ev.key}>
              <input type="checkbox" checked={form[ev.key]} onChange={(e) => choose(ev.key, e.target.checked)} />
              {ev.label}
            </label>
          ))}
        </div>

        <button className="btn ghost" disabled={busy} onClick={testNotification}>
          <BellRing size={16} aria-hidden /> Testbericht sturen
        </button>
        <Message feedback={notifyResult} />
      </section>

      <section className="card" aria-label="WhatsApp tweerichtings-chat met ARIA">
        {(() => {
          const waKeyNames: SecretName[] = [
            "whatsapp_phone_number_id",
            "whatsapp_access_token",
            "whatsapp_app_secret",
            "whatsapp_verify_token",
          ];
          const waStoredCount = waKeyNames.filter((k) => secret(k)?.stored).length;
          const waCallbackUrl = (form.whatsapp_public_url ?? "").trim()
            ? `${(form.whatsapp_public_url ?? "").trim().replace(/\/+$/, "")}/webhooks/whatsapp`
            : "";
          const copyText = async (txt: string, label: string) => {
            try {
              await navigator.clipboard.writeText(txt);
              setWaHelperNote({ ok: true, text: `${label} gekopieerd naar je klembord.` });
            } catch {
              setWaHelperNote({ ok: false, text: `Kopiëren lukte niet — selecteer ${label} handmatig.` });
            }
          };
          const generateVerifyToken = async () => {
            const bytes = new Uint8Array(24);
            crypto.getRandomValues(bytes);
            const token = Array.from(bytes, (b) => b.toString(16).padStart(2, "0")).join("");
            try {
              await backend.setSecret("whatsapp_verify_token", token);
              await loadSecrets();
              try {
                await navigator.clipboard.writeText(token);
                setWaHelperNote({
                  ok: true,
                  text: "Nieuw verify-token veilig opgeslagen in de keyring én gekopieerd! Plak deze nu direct in Meta bij Webhook → Verificatietoken.",
                });
              } catch {
                setWaHelperNote({
                  ok: true,
                  text: "Nieuw verify-token veilig opgeslagen in de keyring.",
                });
              }
            } catch (e) {
              setWaHelperNote({ ok: false, text: errorText(e) });
            }
          };
          return (
            <>
              <div className="row between" style={{ gap: 8, flexWrap: "wrap" }}>
                <h2>WhatsApp tweerichtings-chat met ARIA (Meta Cloud API)</h2>
                <span className={`badge ${waStoredCount === 4 ? "ok" : "off"}`}>
                  {waStoredCount === 4 ? "4/4 sleutels opgeslagen" : `${waStoredCount}/4 Meta-sleutels opgeslagen`}
                </span>
              </div>
              <p className="muted">
                Chat via WhatsApp rechtstreeks met ARIA, stel vervolgvragen over proactieve meldingen en laat
                ArnetOS-opdrachten uitvoeren. Leesvragen worden direct beantwoord; uitvoerende of wijzigende opdrachten
                vragen altijd eerst om jouw expliciete <strong>JA</strong>-bevestiging.
              </p>

              <div className="row" style={{ gap: 8, flexWrap: "wrap", marginBottom: 10 }}>
                <button
                  type="button"
                  className="btn ghost small"
                  onClick={() => void backend.openLink("https://developers.facebook.com/apps/").catch(() => undefined)}
                >
                  <ExternalLink size={14} aria-hidden /> 1. Meta Apps openen
                </button>
                <button
                  type="button"
                  className="btn ghost small"
                  onClick={() => void backend.openLink("https://business.facebook.com/settings/system-users").catch(() => undefined)}
                >
                  <ExternalLink size={14} aria-hidden /> 2. Meta Systeemgebruikers (permanente token)
                </button>
                <button
                  type="button"
                  className="btn ghost small"
                  onClick={() => void backend.openLink("https://one.dash.cloudflare.com/").catch(() => undefined)}
                >
                  <ExternalLink size={14} aria-hidden /> 3. Cloudflare Tunnel
                </button>
                <button
                  type="button"
                  className="btn ghost small"
                  onClick={() => void generateVerifyToken()}
                >
                  <Sparkles size={14} aria-hidden /> Verify-token genereren &amp; kopiëren
                </button>
              </div>
              <Message feedback={waHelperNote} />

              <details className="mk-adv" open={waStoredCount < 4}>
                <summary>Stap-voor-stap: waar maak en vind ik alle Meta WhatsApp-sleutels? (ongeveer 5–10 min)</summary>
                <ol className="steps" aria-label="Meta WhatsApp Cloud API instellen in stappen">
                  <li>
                    <strong>Maak een gratis Meta-app aan:</strong> open{" "}
                    <button
                      type="button"
                      className="btn ghost small"
                      onClick={() => void backend.openLink("https://developers.facebook.com/apps/").catch(() => undefined)}
                    >
                      Meta Developers
                    </button>
                    , klik <em>App maken → Overig → Zakelijk (Business)</em> en voeg het product <strong>WhatsApp</strong> toe.
                  </li>
                  <li>
                    <strong>Telefoonnummer-ID &amp; Access Token:</strong> open links in je Meta-app{" "}
                    <em>WhatsApp → API-configuratie</em>. Kopieer daar direct je <strong>Telefoonnummer-ID</strong>.
                    Voor testen kun je de tijdelijke token gebruiken (24 uur geldig). Voor blijvend gebruik maak je een{" "}
                    <strong>permanente token</strong> via{" "}
                    <button
                      type="button"
                      className="btn ghost small"
                      onClick={() => void backend.openLink("https://business.facebook.com/settings/system-users").catch(() => undefined)}
                    >
                      Meta Business → Systeemgebruikers
                    </button>{" "}
                    (kies <em>Toevoegen → Beheerder → Nieuw token genereren</em> met rechten{" "}
                    <code>whatsapp_business_messaging</code> en <code>whatsapp_business_management</code>).
                  </li>
                  <li>
                    <strong>App-geheim (App Secret):</strong> ga links in je Meta-app naar{" "}
                    <em>App-instellingen → Basis</em> en klik op <strong>Tonen</strong> bij <em>App-geheim</em>.
                  </li>
                  <li>
                    <strong>Verify-token:</strong> klik hierboven op <strong>Verify-token genereren &amp; kopiëren</strong>{" "}
                    (of verzin zelf een geheime tekst en sla die hieronder op).
                  </li>
                  <li>
                    <strong>Webhook koppelen in Meta:</strong> ga in je Meta-app naar{" "}
                    <em>WhatsApp → Configuratie → Webhook → Bewerken</em>. Plak je <strong>Meta Callback-URL</strong>{" "}
                    (<code>https://…/webhooks/whatsapp</code>) en je <strong>Verify-token</strong>, klik{" "}
                    <strong>Verifiëren en opslaan</strong> en zet onder <em>Webhook-velden</em> het veld{" "}
                    <code>messages</code> op <strong>Geabonneerd</strong>.{" "}
                    <button
                      type="button"
                      className="btn ghost small"
                      onClick={() => void backend.openLink("https://developers.facebook.com/docs/whatsapp/cloud-api/get-started").catch(() => undefined)}
                    >
                      Officiële Meta-uitleg
                    </button>
                  </li>
                  <li>
                    <strong>Klaar om te chatten:</strong> stuur vanaf je eigen nummer (in de whitelist) <code>/status</code>{" "}
                    naar je WhatsApp Business-nummer. Andere snelle commando's: <code>/nieuw</code> of{" "}
                    <code>/reset</code> (schone sessie) en <code>/annuleer</code> (wachtende bevestiging stoppen).
                  </li>
                </ol>
              </details>

              <label className="toggle">
                <input
                  type="checkbox"
                  checked={Boolean(form.whatsapp_twoway_enabled)}
                  onChange={(e) => choose("whatsapp_twoway_enabled", e.target.checked)}
                />
                <span>
                  <strong>Tweerichtings-WhatsApp met ARIA inschakelen</strong>
                  <span className="muted block">
                    Start de lokale Meta-webhook op <code>/webhooks/whatsapp</code>. Onbekende nummers en groepschats worden
                    altijd stilzwijgend genegeerd.
                  </span>
                </span>
              </label>

              <div className="form-grid">
                <label className="field">
                  <span>Toegestane nummers (whitelist, E.164, komma-gescheiden)</span>
                  <input
                    placeholder="+31612345678, +31687654321"
                    autoComplete="off"
                    value={form.whatsapp_allowed_numbers ?? ""}
                    onChange={(e) => update("whatsapp_allowed_numbers", e.target.value)}
                  />
                  <span className="muted">Leeg = alleen je eigen WhatsApp-nummer hierboven is toegestaan.</span>
                </label>
                <label className="field">
                  <span>Publieke tunnel-URL (Cloudflare Tunnel)</span>
                  <input
                    placeholder="https://jouw-domein.nl"
                    autoComplete="off"
                    value={form.whatsapp_public_url ?? ""}
                    onChange={(e) => update("whatsapp_public_url", e.target.value.trim())}
                  />
                  {waCallbackUrl && (
                    <div className="row" style={{ gap: 6, marginTop: 4, flexWrap: "wrap", alignItems: "center" }}>
                      <span className="muted small-text">
                        Meta Callback-URL: <code>{waCallbackUrl}</code>
                      </span>
                      <button
                        type="button"
                        className="btn ghost small"
                        onClick={() => void copyText(waCallbackUrl, "Meta Callback-URL")}
                      >
                        <Copy size={13} aria-hidden /> Kopiëren
                      </button>
                    </div>
                  )}
                </label>
                <label className="field">
                  <span>Lokale webhook-poort</span>
                  <input
                    type="number"
                    min={1024}
                    max={65535}
                    value={form.whatsapp_webhook_port ?? 8766}
                    onChange={(e) => update("whatsapp_webhook_port", Number(e.target.value))}
                  />
                </label>
                <label className="field">
                  <span>Bevestigingstijd bij uitvoerende opdrachten (seconden)</span>
                  <input
                    type="number"
                    min={30}
                    max={3600}
                    value={form.aria_confirmation_ttl_secs ?? 300}
                    onChange={(e) => update("aria_confirmation_ttl_secs", Number(e.target.value))}
                  />
                </label>
              </div>

              <div className="stack">
                {secret("whatsapp_phone_number_id") && (
                  <SecretField status={secret("whatsapp_phone_number_id")!} onChanged={loadSecrets} />
                )}
                {secret("whatsapp_access_token") && (
                  <SecretField status={secret("whatsapp_access_token")!} onChanged={loadSecrets} />
                )}
                {secret("whatsapp_app_secret") && (
                  <SecretField status={secret("whatsapp_app_secret")!} onChanged={loadSecrets} />
                )}
                {secret("whatsapp_verify_token") && (
                  <SecretField status={secret("whatsapp_verify_token")!} onChanged={loadSecrets} />
                )}
              </div>
            </>
          );
        })()}
      </section>
      </Sec>

      <Sec id="facturen">
      <section className="card">
        <h2>Facturen: bedrijfsgegevens en e-mail</h2>
        <p className="muted">
          Deze gegevens komen op je facturen (verplicht in Nederland). Facturen gaan via je eigen e-mailadres naar je
          klanten — en alleen nadat jij elke factuur hebt goedgekeurd.
        </p>
        <div className="form-grid">
          <label className="field">
            <span>Bedrijfsnaam</span>
            <input value={form.company_name} onChange={(e) => update("company_name", e.target.value)} />
          </label>
          <label className="field">
            <span>KvK-nummer</span>
            <input value={form.company_kvk} onChange={(e) => update("company_kvk", e.target.value.trim())} />
          </label>
          <label className="field">
            <span>Btw-nummer</span>
            <input placeholder="NL123456789B01" value={form.company_vat_id} onChange={(e) => update("company_vat_id", e.target.value.trim())} />
          </label>
          <label className="field">
            <span>IBAN</span>
            <input placeholder="NL91 ABNA 0417 1643 00" value={form.company_iban} onChange={(e) => update("company_iban", e.target.value)} />
          </label>
          <label className="field">
            <span>E-mailadres (afzender)</span>
            <input placeholder="facturen@jouwbedrijf.nl" value={form.company_email} onChange={(e) => update("company_email", e.target.value.trim())} />
          </label>
          <label className="field">
            <span>Betaaltermijn (dagen)</span>
            <input
              type="number"
              min={1}
              max={90}
              value={form.invoice_payment_days}
              onChange={(e) => update("invoice_payment_days", Number(e.target.value))}
            />
          </label>
        </div>
        <label className="field">
          <span>Adres</span>
          <textarea
            rows={2}
            placeholder={"Straat 1\n1234 AB Plaats"}
            value={form.company_address}
            onChange={(e) => update("company_address", e.target.value)}
          />
        </label>

        <h3>Uitgaande e-mail (SMTP)</h3>
        <p className="muted">
          Gmail: server <code>smtp.gmail.com</code>, poort 587, je Gmail-adres en een <strong>app-wachtwoord</strong>{" "}
          (Google-account → Beveiliging → App-wachtwoorden). Outlook: <code>smtp-mail.outlook.com</code>, poort 587. Andere
          providers: zie hun hulppagina.
        </p>
        <div className="form-grid">
          <label className="field wide">
            <span>E-mailserver</span>
            <input placeholder="smtp.gmail.com" value={form.smtp_host} onChange={(e) => update("smtp_host", e.target.value.trim())} />
          </label>
          <label className="field">
            <span>Poort</span>
            <input type="number" value={form.smtp_port} onChange={(e) => update("smtp_port", Number(e.target.value))} />
          </label>
          <label className="field">
            <span>Gebruikersnaam</span>
            <input autoComplete="off" value={form.smtp_username} onChange={(e) => update("smtp_username", e.target.value.trim())} />
          </label>
        </div>
        {secret("smtp_password") && <SecretField status={secret("smtp_password")!} onChanged={loadSecrets} />}
        <button className="btn ghost" disabled={busy} onClick={testMail}>
          <PlugZap size={16} aria-hidden /> Test-e-mail naar mezelf sturen
        </button>
        <Message feedback={mailResult} />
      </section>
      </Sec>

      <Sec id="klantenservice">
      <section className="card">
        <h2>Klantenservice (inkomende e-mail)</h2>
        <p className="muted">
          De Klantenservice-agent leest de e-mails in je inbox en schrijft een conceptantwoord. Hij leest alleen: er wordt
          niets gemarkeerd, verplaatst of verwijderd. Een antwoord gaat pas weg nadat jij het hebt goedgekeurd. Hij gebruikt
          dezelfde gebruikersnaam en hetzelfde wachtwoord als hierboven.
        </p>
        <label className="toggle">
          <input type="checkbox" checked={form.support_enabled} onChange={(e) => choose("support_enabled", e.target.checked)} />
          <span>
            <strong>Klantmails lezen</strong>
            <span className="muted block">Elke 5 minuten kijkt de agent of er nieuwe klantvragen zijn.</span>
          </span>
        </label>
        <div className="form-grid">
          <label className="field wide">
            <span>Server inkomende e-mail (IMAP)</span>
            <input placeholder="imap.gmail.com" value={form.imap_host} onChange={(e) => update("imap_host", e.target.value.trim())} />
          </label>
          <label className="field">
            <span>Poort IMAP</span>
            <input type="number" value={form.imap_port} onChange={(e) => update("imap_port", Number(e.target.value))} />
          </label>
        </div>
        <p className="muted">
          Gmail: <code>imap.gmail.com</code>, poort 993. Outlook: <code>outlook.office365.com</code>, poort 993.
        </p>
        <label className="toggle">
          <input type="checkbox" checked={form.support_ai} onChange={(e) => choose("support_ai", e.target.checked)} />
          <span>
            <strong>Conceptantwoorden met AI schrijven</strong>
            <span className="muted block">
              Gratis met Ollama. Met OpenAI of Claude kost elk concept een klein bedrag bij die aanbieder. Uit: een vaste,
              nette tekst per soort vraag.
            </span>
          </span>
        </label>
      </section>
      </Sec>

      <Sec id="livestream">
      <section className="card">
        <h2>Livestream</h2>
        <p className="muted">
          De Stream-assistent kijkt mee met OBS via de ingebouwde WebSocket-server van OBS. Het makkelijkst: Livestream → OBS
          automatisch koppelen. Zelf doen kan ook (in OBS: Extra → WebSocket-serverinstellingen). Hij leest alleen de status:
          starten, stoppen of scènes wisselen kan hij niet.
        </p>
        <label className="toggle">
          <input type="checkbox" checked={form.obs_enabled} onChange={(e) => choose("obs_enabled", e.target.checked)} />
          <span>
            <strong>OBS meelezen</strong>
            <span className="muted block">Live, opname en weggevallen beelden; nodig voor Markeer moment en clips.</span>
          </span>
        </label>
        <div className="form-grid">
          <label className="field wide">
            <span>OBS-adres</span>
            <input aria-label="OBS-adres" value={form.obs_url} onChange={(e) => update("obs_url", e.target.value.trim())} />
          </label>
          <label className="field wide">
            <span>Twitch-kanaal (chat meelezen, leeg = uit)</span>
            <input
              aria-label="Twitch-kanaal"
              placeholder="bijv. arnetshop"
              value={form.twitch_channel}
              onChange={(e) => update("twitch_channel", e.target.value.trim())}
            />
          </label>
        </div>
        {secret("obs_password") && <SecretField status={secret("obs_password")!} onChanged={loadSecrets} />}
        <p className="muted">
          De chat wordt anoniem meegelezen: er is geen Twitch-account of sleutel nodig, en er wordt nooit iets in de chat geschreven.
        </p>
      </section>
      </Sec>

      <Sec id="dropshipping">
      <section className="card">
        <h2>Dropshipping</h2>
        <p className="muted">
          De Dropshipping-agent bestelt niets: hij waarschuwt als een betaalde bestelling stil ligt, als een marge te laag is
          of als een leverancier trager is dan wat je klanten belooft.
        </p>
        <div className="form-grid">
          <label className="field">
            <span>Melding als een bestelling zoveel dagen niet besteld is</span>
            <input
              type="number"
              min={1}
              max={30}
              value={form.dropship_stale_days}
              onChange={(e) => update("dropship_stale_days", Number(e.target.value))}
            />
          </label>
          <label className="field">
            <span>Waarschuwing onder deze marge (%)</span>
            <input
              type="number"
              min={0}
              max={90}
              value={form.dropship_min_margin_pct}
              onChange={(e) => update("dropship_min_margin_pct", Number(e.target.value))}
            />
          </label>
          <label className="field">
            <span>Levertijd die je klanten belooft (dagen)</span>
            <input
              type="number"
              min={1}
              max={90}
              value={form.promised_delivery_days}
              onChange={(e) => update("promised_delivery_days", Number(e.target.value))}
            />
          </label>
        </div>
      </section>
      </Sec>

      <Sec id="marketing">
      <section className="card">
        <h2>Marketing (Meta-advertenties)</h2>
        <p className="muted">
          De Marketing-agent leest je advertentiecijfers en geeft advies. Hij kan geen geld uitgeven en niets aanpassen. Maak
          in Meta (business.facebook.com → Bedrijfsinstellingen → Systeemgebruikers) een sleutel met <strong>alleen</strong>{" "}
          het recht <code>ads_read</code>.
        </p>
        <div className="form-grid">
          <label className="field wide">
            <span>Advertentieaccount-ID</span>
            <input
              placeholder="act_1234567890"
              value={form.meta_ad_account_id}
              onChange={(e) => update("meta_ad_account_id", e.target.value.trim())}
            />
          </label>
        </div>
        {secret("meta_access_token") && <SecretField status={secret("meta_access_token")!} onChanged={loadSecrets} />}
        <MetaAccountPicker current={form.meta_ad_account_id} onPick={(id) => choose("meta_ad_account_id", id)} />
        <label className="toggle">
          <input type="checkbox" checked={form.marketing_ai} onChange={(e) => choose("marketing_ai", e.target.checked)} />
          <span>
            <strong>Concepten met AI schrijven</strong>
            <span className="muted block">
              Gratis met Ollama. Met OpenAI of Claude kost elk concept een klein bedrag bij die aanbieder. Uit: een vaste
              tekst.
            </span>
          </span>
        </label>
      </section>
      </Sec>

      <Sec id="weergave">
        <WeergaveCard />
      </Sec>

      <Sec id="stemmen">
        <VoiceLibrary />
      </Sec>
      <Sec id="aria">
        <AriaActionsCard />
      </Sec>
      <Sec id="computer">
        <ComputerAccessCard />
        <InloggegevensCard />
        <AriaCapabilitiesCard />
        <AriaHistoryCard />
      </Sec>

      <Sec id="achtergrond">
        <BackgroundCard />
      </Sec>

      <Sec id="backup">
        <BackupCard />
      </Sec>

      <Sec id="geheugen">
        <MemoryCard />
      </Sec>

      <Sec id="algemeen">
      <section className="card">
        <h2>Algemeen</h2>
        <label className="toggle">
          <input type="checkbox" checked={form.demo_mode} onChange={(e) => choose("demo_mode", e.target.checked)} />
          <span>
            <strong>Demo-modus</strong>
            <span className="muted block">
              Agents maken voorbeeldtaken en vragen om goedkeuring, zonder iets echt uit te voeren. Het dashboard toont
              voorbeeldcijfers zolang er geen webshop gekoppeld is.
            </span>
          </span>
        </label>
        <label className="toggle">
          <input type="checkbox" checked={form.simple_view} onChange={(e) => choose("simple_view", e.target.checked)} />
          <span>
            <strong>Eenvoudige modus</strong>
            <span className="muted block">
              Een rustig Home met grote knoppen en de assistent, en een korter menu. Alle andere onderdelen blijven bereikbaar via
              Applicaties en zoeken (Ctrl + K). Ook te wisselen via je profiel linksonder.
            </span>
          </span>
        </label>
        <div className="row">
          {confirmClear ? (
            <>
              <span>Alle demotaken en -goedkeuringen wissen?</span>
              <button className="btn stop" onClick={clearDemo}>
                Ja, wissen
              </button>
              <button className="btn ghost" onClick={() => setConfirmClear(false)}>
                Annuleren
              </button>
            </>
          ) : (
            <button className="btn ghost" onClick={() => setConfirmClear(true)}>
              Demogegevens wissen
            </button>
          )}
          <Message feedback={cleared} />
        </div>
      </section>
      </Sec>

      <Sec id="opslag">
        <section className="card">
          <h2>Downloads en opslag</h2>
          <p className="muted">Modellen en onderdelen download je alleen na een klik; ze staan op deze computer. Beheer ze per onderdeel:</p>
          <div className="row">
            <button className="btn primary" onClick={() => navigate("downloads")}>Downloads en installaties bekijken</button>
            <button className="btn ghost" onClick={() => navigate("aiconnect")}>AI-modellen (AI kiezen)</button>
            <button className="btn ghost" onClick={() => navigate("voice")}>Spraak (Voice Studio)</button>
            <button className="btn ghost" onClick={() => navigate("creative")}>Beeld en video (Creative Studio)</button>
            <button className="btn ghost" onClick={() => navigate("files")}>Bestanden (Documenten/ARNET)</button>
          </div>
        </section>
      </Sec>

      <Sec id="sleutels">
        <section className="card">
          <h2>Sleutels en toegang</h2>
          <p className="muted">
            API-sleutels en wachtwoorden staan alleen in de beveiligde opslag van je computer (keyring), nooit in een bestand of het logboek.
            {keyringError ? " De keyring is nu niet bereikbaar (zie de melding bovenaan)." : ` ${secrets.filter((x) => x.stored).length} van ${secrets.length} sleutels opgeslagen.`}
          </p>
          <div className="row">
            <button className="btn ghost" onClick={() => navigate("apps")}>Koppelingen beheren</button>
            <button className="btn ghost" onClick={() => navigate("aiconnect")}>AI-koppeling (Claude-app) beheren</button>
            <button className="btn ghost" onClick={() => navigate("log")}>Actielogboek</button>
          </div>
        </section>
      </Sec>

      {showSave && (
      <div className="row">
        <button className="btn primary" onClick={() => save()}>
          <Save size={16} aria-hidden /> Instellingen opslaan
        </button>
        <Message feedback={saved} />
      </div>
      )}
      {saved && !saved.ok && saved.text.includes("Instellingen zijn intussen") && (
        <div className="row">
          <button className="btn ghost" disabled={busy} onClick={() => void reloadAfterConflict()}>Instellingen opnieuw laden</button>
          <span className="muted">Je niet-opgeslagen invoer vervalt bij opnieuw laden.</span>
        </div>
      )}
    </div>
    </SettingsNav.Provider>
  );
}

