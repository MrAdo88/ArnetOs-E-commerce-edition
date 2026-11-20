import { useCallback, useEffect, useRef, useState } from "react";
import { nativeZoomFactor } from "../App";
import { ArrowLeft, ArrowRight, Bot, ExternalLink, Globe, Lock, Plus, RotateCw, X } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import type { Agent, BrowserTab, EmbedBounds, PageAnswer } from "../lib/types";

// ARNET Browser op het Dashboard (B72, ontwerp founder): tabbladen, adresbalk, de echte website
// ingebouwd in ARNET, en rechts de AI-assistent. De website zelf is een eigen webweergave van het
// systeem die precies over het grote vlak wordt gelegd; websites hebben geen toegang tot ARNET.

const QUICK: [string, string][] = [
  ["ChatGPT", "https://chatgpt.com/"],
  ["Claude", "https://claude.ai/"],
  ["Shopify", "https://admin.shopify.com/"],
  ["Gemini", "https://gemini.google.com/"],
  ["Perplexity", "https://www.perplexity.ai/"],
];

const host = (url: string) => url.replace(/^https?:\/\//, "").split(/[/?#]/)[0];

/** Het zichtbare deel van het vlak in het venster; null als er te weinig van in beeld is (dan verbergen). */
function boundsOf(el: HTMLElement | null): EmbedBounds | null {
  if (!el) return null;
  const r = el.getBoundingClientRect();
  const top = Math.max(r.top, document.querySelector(".topbar")?.getBoundingClientRect().bottom ?? 0, 0);
  const bottom = Math.min(r.bottom, window.innerHeight);
  const left = Math.max(0, r.left);
  const right = Math.min(r.right, window.innerWidth);
  // Een native WebView mag nooit buiten het zichtbare vlak over andere knoppen liggen.
  if (right - left < 50 || bottom - top < 120) return null;
  // B223: de pagina is ingezoomd (tekstgrootte); het browservenster ligt in echte punten erbovenop.
  const z = nativeZoomFactor();
  return { x: Math.round(left * z), y: Math.round(top * z), width: Math.round((right - left) * z), height: Math.round((bottom - top) * z) };
}

function Assistant({ url }: { url: string }) {
  const { backend } = useApp();
  const [agents, setAgents] = useState<Agent[]>([]);
  const [agent, setAgent] = useState("assistent");
  const [question, setQuestion] = useState("");
  const [answer, setAnswer] = useState<PageAnswer | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    void backend.listAgents().then(setAgents).catch(() => setAgents([]));
  }, [backend]);
  const ask = async () => {
    setBusy(true);
    setError(null);
    try {
      setAnswer(await backend.browserAsk(agent, url, question));
    } catch (e) {
      setError(errorText(e));
    } finally {
      setBusy(false);
    }
  };
  return (
    <div className="card stack embed-assistant" role="region" aria-label="AI-assistent">
      <strong className="row" style={{ alignItems: "center", gap: 8 }}>
        <Bot size={18} aria-hidden /> AI-assistent
      </strong>
      <select aria-label="Agent van de assistent" value={agent} onChange={(e) => setAgent(e.target.value)}>
        {agents.map((a) => (
          <option key={a.id} value={a.id}>
            {a.name}
          </option>
        ))}
      </select>
      {answer && (
        <div className="embed-bubble" role="status">
          {answer.text}
          <div className="muted">{answer.note}</div>
        </div>
      )}
      {error && (
        <p className="error-text" role="status">
          {error}
        </p>
      )}
      <textarea aria-label="Vraag aan de assistent" rows={3} placeholder={url ? `Vraag iets over ${host(url)}…` : "Open eerst een website"} value={question} onChange={(e) => setQuestion(e.target.value)} />
      <button className="btn primary" disabled={busy || !url} onClick={() => void ask()}>
        {busy ? "Bezig…" : "Vraag"}
      </button>
      <span className="muted">Taken en automatiseringen alleen na jouw goedkeuring.</span>
    </div>
  );
}

export function DashboardBrowser() {
  const { backend } = useApp();
  const [tabs, setTabs] = useState<BrowserTab[]>([]);
  const [active, setActive] = useState<string | null>(null);
  const [address, setAddress] = useState("");
  const [adding, setAdding] = useState(false);
  const [newInput, setNewInput] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [mode, setMode] = useState<"ingebouwd" | "venster">("ingebouwd");
  const holder = useRef<HTMLDivElement>(null);
  useEffect(() => {
    void backend.browserEmbedMode().then(setMode).catch(() => setMode("ingebouwd"));
  }, [backend]);
  const activeTab = tabs.find((t) => t.label === active) ?? null;

  const reload = useCallback(async () => {
    const t = await backend.browserEmbedTabs();
    setTabs(t);
    return t;
  }, [backend]);

  // Het ingebouwde tabblad volgt het vlak bij scrollen en een andere venstergrootte.
  const sync = useCallback(() => {
    const b = boundsOf(holder.current);
    void backend.browserEmbedShow(active && b ? active : "", b).catch(() => undefined);
  }, [backend, active]);
  useEffect(() => {
    let frame = 0;
    const on = () => {
      cancelAnimationFrame(frame);
      frame = requestAnimationFrame(sync);
    };
    on();
    window.addEventListener("scroll", on, true);
    window.addEventListener("resize", on);
    return () => {
      cancelAnimationFrame(frame);
      window.removeEventListener("scroll", on, true);
      window.removeEventListener("resize", on);
    };
  }, [sync]);
  // Weg van het Dashboard: alles verbergen (de tabbladen blijven open).
  useEffect(() => () => void backend.browserEmbedShow("", null).catch(() => undefined), [backend]);
  useEffect(() => {
    void reload().then((t) => setActive((a) => a ?? t[0]?.label ?? null));
  }, [reload]);
  useEffect(() => setAddress(activeTab?.url ?? ""), [activeTab?.url]);

  const run = async (f: () => Promise<void>) => {
    setError(null);
    try {
      await f();
    } catch (e) {
      setError(errorText(e));
    }
  };
  const open = (input: string) =>
    run(async () => {
      setNotice(null);
      holder.current?.scrollIntoView?.({ block: "nearest" });
      const b = boundsOf(holder.current) ?? { x: 0, y: 0, width: 800, height: 520 };
      try {
        const t = await backend.browserEmbedOpen(input, b);
        await reload();
        setActive(t.label);
      } catch (embedError) {
        // Native child-WebViews zijn niet op ieder systeem betrouwbaar. De normale
        // Browser-app kan hetzelfde adres dan in een zelfstandig venster openen.
        try {
          await backend.browserOpen(input, false, "standaard");
          setNotice("De website is in een eigen browservenster geopend omdat de ingebouwde weergave niet beschikbaar is.");
        } catch (windowError) {
          // Een ongeldig adres hoort niet in een browserfallback thuis.
          if (errorText(windowError) === errorText(embedError)) throw embedError;
          try {
            await backend.browserExternalOpen(input);
            setNotice("De website is in je gewone browser geopend omdat ARNET geen browservenster kon starten.");
          } catch (externalError) {
            throw new Error(`ARNET Browser: ${errorText(embedError)}. Eigen venster: ${errorText(windowError)}. Standaardbrowser: ${errorText(externalError)}`);
          }
        }
      }
      setAdding(false);
      setNewInput("");
    });
  const act = (label: string, action: "terug" | "vooruit" | "herladen" | "sluiten" | "venster") =>
    run(async () => {
      await backend.browserEmbedAction(label, action);
      const t = await reload();
      if ((action === "sluiten" || action === "venster") && label === active) setActive(t[0]?.label ?? null);
    });

  return (
    <section role="region" aria-label="ARNET Browser">
      <h2 className="section-title">
        <Globe size={18} aria-hidden /> ARNET Browser
      </h2>
      <div className="card stack" style={{ gap: 12 }}>
        <div className="row embed-tabs" role="tablist" aria-label="Tabbladen">
          {tabs.map((t) => (
            <div key={t.label} className={`embed-tab${t.label === active ? " active" : ""}`} role="tab" aria-selected={t.label === active}>
              <button
                className="embed-tab-title"
                onClick={() => {
                  setActive(t.label);
                  // Eigen venster (Linux): naar voren halen.
                  if (mode === "venster") void backend.browserEmbedAction(t.label, "venster").catch(() => undefined);
                }}
              >
                <Globe size={15} aria-hidden /> {t.title || host(t.url)}
              </button>
              <button className="embed-tab-close" aria-label={`Sluit ${t.title || host(t.url)}`} onClick={() => void act(t.label, "sluiten")}>
                <X size={14} />
              </button>
            </div>
          ))}
          <button className="btn ghost small" aria-label="Nieuw tabblad" onClick={() => setAdding((a) => !a)}>
            <Plus size={16} />
          </button>
        </div>
        {adding && (
          <div className="row">
            <input aria-label="Nieuw tabblad: adres of zoekwoorden" placeholder="winkel.nl of zoekwoorden" value={newInput} onChange={(e) => setNewInput(e.target.value)} onKeyDown={(e) => e.key === "Enter" && void open(newInput)} />
            <button className="btn primary" onClick={() => void open(newInput)}>
              Openen
            </button>
          </div>
        )}
        <div className="row embed-address">
          <button className="btn ghost small" aria-label="Terug" disabled={!active} onClick={() => active && void act(active, "terug")}>
            <ArrowLeft size={17} />
          </button>
          <button className="btn ghost small" aria-label="Vooruit" disabled={!active} onClick={() => active && void act(active, "vooruit")}>
            <ArrowRight size={17} />
          </button>
          <button className="btn ghost small" aria-label="Herladen" disabled={!active} onClick={() => active && void act(active, "herladen")}>
            <RotateCw size={16} />
          </button>
          {address.startsWith("https://") && <Lock size={16} aria-label="Beveiligde verbinding" className="ok-text" />}
          <input
            aria-label="Adres van dit tabblad"
            value={address}
            placeholder="Kies hieronder een website of open een nieuw tabblad"
            onChange={(e) => setAddress(e.target.value)}
            onKeyDown={(e) => {
              if (e.key !== "Enter") return;
              if (active) void run(async () => (await backend.browserEmbedGo(active, address), void (await reload())));
              else void open(address);
            }}
          />
          <button className="btn ghost small" aria-label="Openen in eigen venster" disabled={!active} onClick={() => active && void act(active, "venster")}>
            <ExternalLink size={16} />
          </button>
        </div>
        {error && (
          <p className="error-text" role="alert">
            {error}
          </p>
        )}
        {notice && <p className="muted" role="status">{notice}</p>}
        <div className="row" role="group" aria-label="AI-websites" style={{ flexWrap: "wrap" }}>
          {QUICK.map(([name, url]) => (
            <button key={name} className="btn ghost small" onClick={() => void open(url)}>{name}</button>
          ))}
        </div>
        <div className="embed-body">
          <div ref={holder} className="embed-page" aria-label="Website">
            {activeTab ? (
              <span className="muted" style={{ textAlign: "center" }}>
                {mode === "venster" ? (
                  <>
                    {activeTab.url} staat open in een eigen venster naast ARNET.
                    <br />
                    Op dit systeem kan de website nog niet hier in het blok staan; klik op het tabblad om het venster naar voren te halen.
                  </>
                ) : (
                  activeTab.url
                )}
              </span>
            ) : (
              <div className="stack" style={{ alignItems: "center" }}>
                <strong>Open een website in ARNET</strong>
                <span className="muted">Je logt in met je eigen account. Websites hebben geen toegang tot ARNET.</span>
              </div>
            )}
          </div>
          <Assistant url={activeTab?.url ?? ""} />
        </div>
      </div>
    </section>
  );
}
