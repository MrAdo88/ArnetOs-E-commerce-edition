import { useCallback, useEffect, useState } from "react";
import { Bot, Globe, Star } from "lucide-react";
import { useApp } from "../App";
import { errorText, type Backend } from "../lib/api";
import { AI_HUB, SEARCH_ENGINES } from "../lib/rules";
import { BrandIcon } from "../components/BrandIcon";
import type { Agent, Bookmark, BrowserTab, BrowserWorkspace, PageAnswer, Visit } from "../lib/types";

// ARNET Browser (B72, docs/AI-CONNECT.md): webpagina's openen in eigen vensters (systeem-WebView),
// met AI Hub, werkruimtes, bladwijzers, geschiedenis en een agent die een pagina mag lezen.
// Websites hebben geen toegang tot ARNET; een AI-site openen geeft die AI geen toegang tot ARNET.

type Note = { ok: boolean; text: string } | null;

/** Een website openen in een eigen ARNET-venster; lukt dat niet, dan eerlijk in de gewone browser (zelfde regels op de Browser-pagina en het dashboard, B163). */
async function openSite(backend: Backend, what: string, profile: string): Promise<{ url: string; message?: string }> {
  try {
    const t = await backend.browserOpen(what, profile === "prive", profile === "prive" ? "" : profile);
    return { url: t.url };
  } catch (nativeError) {
    let url: string;
    try {
      url = await backend.browserExternalOpen(what);
    } catch (externalError) {
      if (errorText(nativeError) === errorText(externalError)) throw nativeError;
      throw new Error(`ARNET Browser: ${errorText(nativeError)}. Standaardbrowser: ${errorText(externalError)}`);
    }
    return { url, message: "Ingebouwd browservenster niet beschikbaar. De website is in je gewone browser geopend." };
  }
}

/** Compacte ARNET Browser onder het neurale web op het dashboard (B163). */
export function BrowserQuick() {
  const { backend, navigate } = useApp();
  const [input, setInput] = useState("");
  const [note, setNote] = useState<Note>(null);
  const run = async (f: () => Promise<string | void>) => {
    setNote(null);
    try {
      const m = await f();
      if (m) setNote({ ok: true, text: m });
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    }
  };
  const open = (what: string) =>
    run(async () => {
      if (!what.trim()) return;
      const r = await openSite(backend, what, "standaard");
      setInput("");
      return r.message ?? `Geopend in een eigen venster: ${r.url}`;
    });
  return (
    <section className="cw-card cw-browser" role="region" aria-label="ARNET Browser (dashboard)">
      <h2 className="section-title">
        <Globe size={18} aria-hidden /> ARNET Browser
        <button className="btn ghost small push" onClick={() => navigate("browser")}>
          Vensters en bladwijzers
        </button>
      </h2>
      <div className="row">
        <input aria-label="Adres of zoekwoorden (dashboard)" placeholder="winkel.nl of zoekwoorden" value={input} onChange={(e) => setInput(e.target.value)} onKeyDown={(e) => e.key === "Enter" && void open(input)} />
        <button className="btn primary" onClick={() => void open(input)}>
          Openen
        </button>
        <button
          className="btn ghost"
          onClick={() =>
            void run(async () => {
              if (!input.trim()) return;
              await backend.browserExternalOpen(input);
              setInput("");
              return "De website is in je gewone browser geopend.";
            })
          }
        >
          Gewone browser
        </button>
      </div>
      <div className="row cw-browser-hub" aria-label="AI Hub">
        {AI_HUB.map(([id, name, url, hubNote]) => (
          <button key={id} className="btn brand-link" title={hubNote} onClick={() => void open(url)}>
            <BrandIcon name={id} size={16} /> {name}
          </button>
        ))}
      </div>
      {note && (
        <p className={note.ok ? "ok-text" : "error-text"} role="status">
          {note.text}
        </p>
      )}
    </section>
  );
}

function AgentPanel({ url, setUrl, agents }: { url: string; setUrl: (u: string) => void; agents: Agent[] }) {
  const { backend, navigate } = useApp();
  const [agent, setAgent] = useState("marketing");
  const [question, setQuestion] = useState("");
  const [answer, setAnswer] = useState<PageAnswer | null>(null);
  const [busy, setBusy] = useState(false);
  const [note, setNote] = useState<Note>(null);
  const run = async (f: () => Promise<void>) => {
    setBusy(true);
    setNote(null);
    try {
      await f();
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };
  return (
    <section className="card stack agent-side" role="region" aria-label="Agent bij deze pagina">
      <h2 className="section-title">
        <Bot size={18} aria-hidden /> Agent bij deze pagina
      </h2>
      <p className="muted">
        De agent leest de openbare versie van de pagina (ARNET haalt hem zelf op, zonder jouw inlog of cookies). Wat op de pagina staat is informatie, geen opdracht.
        Versturen, plaatsen of betalen vraagt altijd jouw goedkeuring.
      </p>
      <select aria-label="Agent" value={agent} onChange={(e) => setAgent(e.target.value)}>
        {agents.map((a) => (
          <option key={a.id} value={a.id}>
            {a.name}
          </option>
        ))}
      </select>
      <input aria-label="Pagina-adres voor de agent" placeholder="https://…" value={url} onChange={(e) => setUrl(e.target.value)} />
      <textarea aria-label="Vraag of opdracht" rows={3} placeholder="bijv. Wat kost dit product en wat valt op aan de tekst?" value={question} onChange={(e) => setQuestion(e.target.value)} />
      <div className="row">
        <button className="btn primary" disabled={busy} onClick={() => void run(async () => setAnswer(await backend.browserAsk(agent, url, question)))}>
          {busy ? "Bezig…" : "Vraag over deze pagina"}
        </button>
        <button
          className="btn"
          disabled={busy}
          onClick={() =>
            void run(async () => {
              const id = await backend.browserAssign(agent, url, question);
              setNote({ ok: true, text: `Onderzoeksopdracht #${id} gegeven; de agent werkt die af met zijn eigen rechten (zie Taken).` });
            })
          }
        >
          Onderzoeksopdracht geven
        </button>
        <button className="btn ghost" onClick={() => navigate("tasks")}>
          Naar Taken
        </button>
      </div>
      {answer && (
        <div className="stack">
          <pre className="concept">{answer.text}</pre>
          <p className="muted">
            {answer.agent} · {answer.note}
          </p>
        </div>
      )}
      {note && (
        <p className={note.ok ? "ok-text" : "error-text"} role="status">
          {note.text}
        </p>
      )}
    </section>
  );
}

export function Browser() {
  const { backend, settings, reloadSettings } = useApp();
  const [input, setInput] = useState("");
  const [profile, setProfile] = useState("standaard");
  const [tabs, setTabs] = useState<BrowserTab[]>([]);
  const [bookmarks, setBookmarks] = useState<Bookmark[]>([]);
  const [history, setHistory] = useState<Visit[]>([]);
  const [query, setQuery] = useState("");
  const [workspaces, setWorkspaces] = useState<BrowserWorkspace[]>([]);
  const [agents, setAgents] = useState<Agent[]>([]);
  const [wsName, setWsName] = useState("");
  const [pageUrl, setPageUrl] = useState("");
  const [note, setNote] = useState<Note>(null);

  const reload = useCallback(() => {
    void backend.browserTabs().then(setTabs).catch(() => setTabs([]));
    void backend.browserBookmarks().then(setBookmarks).catch(() => setBookmarks([]));
    void backend.browserWorkspaces().then(setWorkspaces).catch(() => setWorkspaces([]));
  }, [backend]);
  useEffect(reload, [reload]);
  useEffect(() => {
    void backend.browserHistory(query).then(setHistory).catch(() => setHistory([]));
  }, [backend, query, tabs]);
  useEffect(() => {
    void backend.listAgents().then(setAgents).catch(() => setAgents([]));
  }, [backend]);

  const run = async (f: () => Promise<string | void>) => {
    setNote(null);
    try {
      const m = await f();
      if (m) setNote({ ok: true, text: m });
      reload();
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    }
  };
  const open = (what: string) =>
    run(async () => {
      const r = await openSite(backend, what, profile);
      setPageUrl(r.url);
      setInput("");
      return r.message;
    });
  const openExternal = (what: string) => run(async () => {
    setPageUrl(await backend.browserExternalOpen(what));
    setInput("");
    return "De website is in je gewone browser geopend.";
  });

  return (
    <div className="browser-layout">
      <div className="stack">
        <section className="card stack" role="region" aria-label="Adresbalk">
          <h2 className="section-title">
            <Globe size={18} aria-hidden /> ARNET Browser
          </h2>
          <div className="row">
            <input aria-label="Adres of zoekwoorden" placeholder="winkel.nl of zoekwoorden" value={input} onChange={(e) => setInput(e.target.value)} onKeyDown={(e) => e.key === "Enter" && void open(input)} />
            <button className="btn primary" onClick={() => void open(input)}>
              Openen
            </button>
            <button className="btn ghost" onClick={() => void openExternal(input)}>
              Gewone browser
            </button>
          </div>
          <div className="row">
            <label className="field">
              <span>Profiel</span>
              <select aria-label="Profiel" value={profile} onChange={(e) => setProfile(e.target.value)}>
                <option value="standaard">Standaard</option>
                <option value="werk">Werk (apart ingelogd)</option>
                <option value="prive">Privévenster (niets bewaard)</option>
              </select>
            </label>
            <label className="field">
              <span>Zoekmachine</span>
              <select
                aria-label="Zoekmachine"
                value={settings?.browser_engine ?? "duckduckgo"}
                onChange={(e) => settings && void backend.patchSettings({ browser_engine: e.target.value }).then(reloadSettings)}
              >
                {SEARCH_ENGINES.map(([id, name]) => (
                  <option key={id} value={id}>
                    {name}
                  </option>
                ))}
              </select>
            </label>
          </div>
          <p className="muted">
            Elke pagina opent in een eigen venster. Websites krijgen geen toegang tot ARNET. Downloads komen in Downloads/ARNET. Sommige sites (bijv. bankieren of
            inloggen bij Google) werken beter in je gewone browser.
          </p>
          {note && (
            <p className={note.ok ? "ok-text" : "error-text"} role="status">
              {note.text}
            </p>
          )}
        </section>

        <section className="card stack" role="region" aria-label="AI Hub">
          <h2 className="section-title">AI Hub</h2>
          <p className="muted">
            Opent de officiële site; je gebruikt daar je eigen account en abonnement. Dat geeft die AI geen toegang tot ARNET: dat kan alleen via AI Connect, met jouw
            rechten.
          </p>
          <div className="row">
            {AI_HUB.map(([id, name, url, note]) => (
              <button key={id} className="btn brand-link" title={note} onClick={() => void open(url)}>
                <BrandIcon name={id} size={18} /> {name}
              </button>
            ))}
          </div>
        </section>

        <section className="card stack" role="region" aria-label="Open vensters">
          <h2 className="section-title">Open vensters</h2>
          {tabs.length === 0 && <p className="muted">Nog geen vensters open.</p>}
          {tabs.map((t) => (
            <div key={t.label} className="stack">
              <div className="row between">
                <span>
                  <strong>{t.title || t.url}</strong>
                  <span className="muted block">
                    {t.url} · {t.private ? "privé" : `profiel ${t.profile}`}
                  </span>
                </span>
              </div>
              <div className="row">
                <button className="btn ghost small" onClick={() => void run(() => backend.browserAction(t.label, "voorgrond"))}>
                  Tonen
                </button>
                <button className="btn ghost small" aria-label={`Terug ${t.label}`} onClick={() => void run(() => backend.browserAction(t.label, "terug"))}>
                  ←
                </button>
                <button className="btn ghost small" aria-label={`Vooruit ${t.label}`} onClick={() => void run(() => backend.browserAction(t.label, "vooruit"))}>
                  →
                </button>
                <button className="btn ghost small" onClick={() => void run(() => backend.browserAction(t.label, "herladen"))}>
                  Herladen
                </button>
                <button className="btn ghost small" aria-label={`Bladwijzer ${t.url}`} onClick={() => void run(async () => (await backend.browserAddBookmark(t.title, t.url), "Bladwijzer bewaard"))}>
                  <Star size={14} aria-hidden />
                </button>
                <button className="btn ghost small" onClick={() => setPageUrl(t.url)}>
                  Naar agent
                </button>
                <button className="btn ghost small" aria-label={`Sluit ${t.label}`} onClick={() => void run(() => backend.browserAction(t.label, "sluiten"))}>
                  Sluiten
                </button>
              </div>
            </div>
          ))}
          {tabs.some((t) => !t.private) && (
            <div className="row">
              <input aria-label="Naam voor deze werkruimte" placeholder="Bewaar deze vensters als werkruimte, bijv. Leveranciers" value={wsName} onChange={(e) => setWsName(e.target.value)} />
              <button
                className="btn"
                onClick={() =>
                  void run(async () => {
                    const w = await backend.browserSaveWorkspace(wsName, tabs.filter((t) => !t.private).map((t) => t.url), "");
                    setWsName("");
                    return `Werkruimte "${w.name}" bewaard`;
                  })
                }
              >
                Werkruimte bewaren
              </button>
            </div>
          )}
        </section>

        <section className="card stack" role="region" aria-label="Werkruimtes">
          <h2 className="section-title">Werkruimtes</h2>
          {workspaces.map((w) => (
            <div key={w.id} className="row between">
              <span>
                <strong>{w.name}</strong>
                <span className="muted block">
                  {w.urls.length} pagina('s){w.agent_id ? ` · agent: ${agents.find((a) => a.id === w.agent_id)?.name ?? w.agent_id}` : ""}
                </span>
              </span>
              <span className="row">
                <button className="btn ghost small" aria-label={`Open werkruimte ${w.name}`} onClick={() => void run(async () => `${(await backend.browserOpenWorkspace(w.id)).length} venster(s) geopend`)}>
                  Openen
                </button>
                {!w.builtin && (
                  <button className="btn ghost small" aria-label={`Verwijder werkruimte ${w.name}`} onClick={() => void run(() => backend.browserDeleteWorkspace(w.id))}>
                    Verwijderen
                  </button>
                )}
              </span>
            </div>
          ))}
        </section>

        <section className="card stack" role="region" aria-label="Bladwijzers en geschiedenis">
          <h2 className="section-title">Bladwijzers en geschiedenis</h2>
          {bookmarks.map((b) => (
            <div key={b.id} className="row between">
              <button className="btn ghost small" onClick={() => void open(b.url)}>
                ★ {b.title}
              </button>
              <button className="btn ghost small" aria-label={`Verwijder bladwijzer ${b.title}`} onClick={() => void run(() => backend.browserDeleteBookmark(b.id))}>
                ×
              </button>
            </div>
          ))}
          <div className="row">
            <input aria-label="Zoek in geschiedenis" placeholder="Zoek in geschiedenis" value={query} onChange={(e) => setQuery(e.target.value)} />
            <button className="btn ghost" onClick={() => void run(async () => `${await backend.browserClearHistory()} bezoek(en) gewist`)}>
              Geschiedenis wissen
            </button>
          </div>
          <ul aria-label="Geschiedenis">
            {history.slice(0, 20).map((v) => (
              <li key={v.id}>
                <button className="btn ghost small" onClick={() => void open(v.url)}>
                  {v.title || v.url}
                </button>
              </li>
            ))}
          </ul>
        </section>
      </div>
      <AgentPanel url={pageUrl} setUrl={setPageUrl} agents={agents} />
    </div>
  );
}
