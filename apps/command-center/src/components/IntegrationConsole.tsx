import { useCallback, useEffect, useState, type CSSProperties, type ReactNode } from "react";
import { ArrowLeft, ArrowRight, Bot, CalendarDays, Check, ExternalLink, FolderOpen, Lightbulb, Shield, Wifi } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { usePolled } from "../lib/hooks";
import { METHOD_SHORT, METHOD_TEXT, stepsFor, statusOf, type IntegrationManifest, type TestKind } from "../lib/integraties";
import type { AiProvider, SecretName } from "../lib/types";
import { BrandIcon } from "./BrandIcon";
import { SecretField } from "../pages/SettingsPage";

/**
 * AdaptiveIntegrationConsole (B99): één console voor elke koppeling. Uiterlijk (merkkleur, logo,
 * motief) en inhoud (stappen, rechten, schakelaars, test) komen uit het manifest. Alleen het
 * midden verandert: de merkkleur geldt via CSS-variabelen op deze console, nergens anders.
 */

type Note = { ok: boolean; text: string } | null;

function Art({ m }: { m: IntegrationManifest }) {
  const a = m.theme?.art;
  if (a === "google")
    return (
      <svg className="ia-art" viewBox="0 0 300 200" preserveAspectRatio="xMaxYMin meet" aria-hidden>
        <path d="M300 0v200C250 120 180 40 70 0z" fill="#4285F4" />
        <path d="M300 0v150C258 90 205 35 130 0z" fill="#34A853" />
        <path d="M300 0v100C268 60 232 22 190 0z" fill="#FBBC05" />
        <path d="M300 0v55C282 33 262 14 240 0z" fill="#EA4335" />
      </svg>
    );
  if (a === "microsoft")
    return (
      <svg className="ia-art" viewBox="0 0 300 200" preserveAspectRatio="xMaxYMin meet" aria-hidden>
        <rect x="210" y="-20" width="70" height="70" rx="8" fill="#F25022" opacity=".85" transform="rotate(12 245 15)" />
        <rect x="250" y="40" width="60" height="60" rx="8" fill="#7FBA00" opacity=".85" transform="rotate(12 280 70)" />
        <rect x="170" y="40" width="55" height="55" rx="8" fill="#00A4EF" opacity=".8" transform="rotate(12 197 67)" />
        <rect x="215" y="100" width="50" height="50" rx="8" fill="#FFB900" opacity=".8" transform="rotate(12 240 125)" />
      </svg>
    );
  if (a === "wave")
    return (
      <svg className="ia-art" viewBox="0 0 300 200" preserveAspectRatio="xMaxYMin meet" aria-hidden>
        <path d="M40 0c60 80 160 30 260 110V0z" fill="var(--ia-accent)" opacity=".9" />
        <path d="M120 0c50 55 120 30 180 60V0z" fill="var(--ia-accent)" opacity=".55" />
        <path d="M200 0c30 25 70 20 100 25V0z" fill="#fff" opacity=".5" />
      </svg>
    );
  if (a === "studio")
    return (
      <svg className="ia-art" viewBox="0 0 300 200" preserveAspectRatio="xMaxYMin meet" aria-hidden>
        <defs>
          <radialGradient id="ia-tg" cx=".7" cy=".3" r=".8">
            <stop offset="0" stopColor="var(--ia-accent)" stopOpacity=".55" />
            <stop offset="1" stopColor="var(--ia-accent)" stopOpacity="0" />
          </radialGradient>
        </defs>
        <rect width="300" height="200" fill="url(#ia-tg)" />
        <rect x="150" y="60" width="110" height="70" rx="6" fill="#1f1235" />
        <rect x="156" y="66" width="98" height="58" rx="3" fill="var(--ia-accent)" />
        <path d="M195 82h22v14l-6 6h-6l-4 4v-4h-6z" fill="#fff" />
        <rect x="200" y="130" width="10" height="16" fill="#2a1a45" />
        <rect x="180" y="146" width="50" height="6" rx="3" fill="#2a1a45" />
        <circle cx="118" cy="98" r="14" fill="#2a1a45" />
        <rect x="114" y="110" width="8" height="40" fill="#2a1a45" />
      </svg>
    );
  if (a === "shop")
    return (
      <svg className="ia-art" viewBox="0 0 300 200" preserveAspectRatio="xMaxYMin meet" aria-hidden>
        <path d="M300 0v170C240 110 170 40 90 0z" fill="var(--ia-accent)" opacity=".85" />
        <path d="M300 0v95C262 60 225 25 180 0z" fill="#95BF47" />
      </svg>
    );
  return (
    <svg className="ia-art" viewBox="0 0 300 200" preserveAspectRatio="xMaxYMin meet" aria-hidden>
      <defs>
        <radialGradient id="ia-glow" cx=".8" cy=".2" r=".8">
          <stop offset="0" stopColor="var(--ia-accent)" stopOpacity=".35" />
          <stop offset="1" stopColor="var(--ia-accent)" stopOpacity="0" />
        </radialGradient>
      </defs>
      <rect width="300" height="200" fill="url(#ia-glow)" />
    </svg>
  );
}

function OptionIcon({ icon }: { icon: string }) {
  if (icon === "agenda") return <CalendarDays size={20} color="var(--ia-accent)" aria-hidden />;
  if (icon === "bestanden") return <FolderOpen size={20} color="var(--ia-accent)" aria-hidden />;
  return <BrandIcon name={icon} size={18} />;
}

/** De echte controle achter "Verbinding testen". Geeft een eerlijke uitslag. */
async function runTest(backend: ReturnType<typeof useApp>["backend"], kind: TestKind): Promise<string> {
  switch (kind) {
    case "inbox": {
      const r = await backend.appsInbox();
      return `Werkt: ${r.items.length} ongelezen mail(s) gelezen${r.warnings.length ? ` (niet meegedaan: ${r.warnings.join("; ")})` : ""}`;
    }
    case "agenda": {
      const r = await backend.appsAgenda(7);
      return `Werkt: ${r.items.length} afspraak/afspraken gevonden`;
    }
    case "notion": {
      const r = await backend.appsNotionSearch("a");
      return `Werkt: ${r.length} gedeelde pagina('s) gevonden`;
    }
    case "shopify": {
      const i = await backend.shopifyTest();
      return `Werkt: verbonden met ${i.name} (${i.domain}, ${i.currency})`;
    }
    case "metaads": {
      const o = await backend.marketingSyncNow();
      return `Werkt: ${o.campaigns.length} campagne(s) opgehaald${o.account ? ` uit ${o.account.name}` : ""}`;
    }
    case "obs": {
      const o = await backend.streamObsCheck();
      if (!o.connected) throw o.last_error || "OBS is niet bereikbaar";
      return `Werkt: OBS bereikbaar${o.streaming ? ", je bent live" : ""}`;
    }
    case "smtp":
      return backend.smtpTest();
    case "melding": {
      const r = await backend.sendTestNotification();
      const bad = r.filter((x) => !x.ok);
      if (bad.length) throw bad.map((x) => `${x.channel}: ${x.message}`).join(" · ");
      return `Werkt: testbericht verstuurd (${r.map((x) => x.channel).join(", ")})`;
    }
    case "supabase":
    case "ollama":
    default: {
      const r = kind === "supabase" ? await backend.testSupabase() : kind === "ollama" ? await backend.checkOllama() : await backend.checkAi(kind.slice(3) as AiProvider);
      if (!r.ok) throw r.message;
      return `Werkt: ${r.message}`;
    }
  }
}

export function IntegrationConsole({ m }: { m: IntegrationManifest }) {
  const { backend, settings, reloadSettings, navigate } = useApp();
  const overview = usePolled(useCallback(() => backend.appsOverview(), [backend]), 15000);
  const secrets = usePolled(useCallback(() => backend.secretStatus(), [backend]), 30000);
  const channels = usePolled(useCallback(() => backend.growthChannels().catch(() => []), [backend]), 60000);
  const src = { overview: overview.data, settings, secrets: secrets.data ?? [], channels: channels.data ?? [] };
  const { status, account } = statusOf(m, src);
  const [tested, setTested] = useState<Note>(null);
  const [busy, setBusy] = useState<string | null>(null);
  const [note, setNote] = useState<Note>(null);
  const steps = stepsFor(m);
  const last = steps.length - 1;
  const [step, setStep] = useState(status === "niet" ? 0 : last);
  const [msId, setMsId] = useState(settings?.microsoft_client_id ?? "");
  const [pageId, setPageId] = useState(settings?.meta_page_id ?? "");
  useEffect(() => setStep(status === "niet" ? 0 : last), [m.id]); // eslint-disable-line react-hooks/exhaustive-deps

  const connected = status === "verbonden" || tested?.ok === true;
  const shown: { label: string; tone: string } = tested?.ok
    ? { label: "Verbonden (getest)", tone: "ok" }
    : tested
      ? { label: "Fout", tone: "danger" }
      : status === "verbonden"
        ? { label: "Verbonden", tone: "ok" }
        : status === "ingesteld"
          ? { label: "Ingesteld, nog niet getest", tone: "planned" }
          : { label: "Niet verbonden", tone: "off" };

  const act = async (key: string, f: () => Promise<string | void>) => {
    setBusy(key);
    setNote(null);
    try {
      const msg = await f();
      if (msg) setNote({ ok: true, text: msg });
      overview.reload();
      secrets.reload();
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    } finally {
      setBusy(null);
    }
  };
  const test = () =>
    m.test &&
    void (async () => {
      setBusy("test");
      try {
        setTested({ ok: true, text: await runTest(backend, m.test!) });
      } catch (e) {
        setTested({ ok: false, text: errorText(e) });
      } finally {
        setBusy(null);
      }
    })();
  const connect = (app: string, before?: () => Promise<void>) =>
    act(app, async () => {
      if (before) await before();
      const a = await backend.appsConnect(app);
      setStep((s) => Math.max(s, steps.indexOf("Kiezen") >= 0 ? steps.indexOf("Kiezen") : last));
      return `Gekoppeld: ${a.account}`;
    });
  const saveSetting = async (patch: Record<string, string>) => {
    await backend.patchSettings(patch);
    await reloadSettings();
  };
  const secret = (n: SecretName) => secrets.data?.find((s) => s.name === n);
  const off = settings?.apps_off ?? [];
  const toggle = (key: string) =>
    act(key, async () => {
      const next = off.includes(key) ? off.filter((x) => x !== key) : [...off, key];
      await backend.patchSettings({ apps_off: next });
      await reloadSettings();
    });
  const open = (url: string) => void backend.openLink(url).catch(() => undefined);
  const style = m.theme ? ({ "--ia-accent": m.theme.accent, "--ia-soft": m.theme.soft } as CSSProperties) : undefined;

  const connectStep: ReactNode = m.connectHere ? (
    <div className="ia-connect">
      {m.connectHere === "google" && (
        <>
          <p className="ia-hint">Je browser opent de officiële inlogpagina van Google. Geef daar toestemming; daarna komt ARNET vanzelf terug.</p>
          <button className="ia-primary" disabled={busy !== null} onClick={() => void connect("google")}>
            {busy === "google" ? "Wacht op Google…" : "Koppelen met Google"}
          </button>
        </>
      )}
      {m.connectHere === "microsoft" && (
        <>
          <label className="ia-field">
            <span>Toepassings-ID (client-ID)</span>
            <input aria-label="Microsoft toepassings-ID" placeholder="12345678-abcd-1234-abcd-1234567890ab" value={msId} onChange={(e) => setMsId(e.target.value.trim())} />
          </label>
          <p className="ia-hint">Daarna opent je browser de officiële inlogpagina van Microsoft.</p>
          <button className="ia-primary" disabled={busy !== null} onClick={() => void connect("microsoft", () => saveSetting({ microsoft_client_id: msId }))}>
            {busy === "microsoft" ? "Wacht op Microsoft…" : "Koppelen met Microsoft"}
          </button>
        </>
      )}
      {m.connectHere === "meta" && (
        <>
          <label className="ia-field">
            <span>Facebook-pagina-ID</span>
            <input aria-label="Facebook-pagina-ID" placeholder="alleen cijfers" value={pageId} onChange={(e) => setPageId(e.target.value.trim())} />
          </label>
          {secret("meta_page_token") && <SecretField status={secret("meta_page_token")!} onChanged={secrets.reload} />}
          <button className="ia-primary" disabled={busy !== null} onClick={() => void connect("meta", () => saveSetting({ meta_page_id: pageId }))}>
            Koppelen met Facebook
          </button>
        </>
      )}
      {m.connectHere === "notion" && (
        <>
          {secret("notion_token") && <SecretField status={secret("notion_token")!} onChanged={secrets.reload} />}
          <button className="ia-primary" disabled={busy !== null} onClick={() => void connect("notion")}>
            Koppelen met Notion
          </button>
        </>
      )}
    </div>
  ) : (
    <div className="ia-connect">
      <p className="ia-hint">{METHOD_TEXT[m.method]} De velden staan op één vaste plek in ARNET:</p>
      <button className="ia-primary" onClick={() => navigate(m.setup!.page, m.setup!.focus ?? null)}>
        Naar {m.setup!.label} <ArrowRight size={15} aria-hidden />
      </button>
      <p className="ia-hint">Kom daarna terug en kies Controleren om de verbinding echt te testen.</p>
    </div>
  );

  const current = steps[step];
  return (
    <div className="ia" style={style} data-skin={m.theme ? m.id : "arnet"} role="region" aria-label={`${m.name} koppelen`}>
      <Art m={m} />
      <button className="ia-back" onClick={() => navigate("apps")}>
        <ArrowLeft size={14} aria-hidden /> Koppelingen
      </button>
      <div className="ia-head">
        <span className="ia-logo">{m.brands[0] ? <BrandIcon name={m.brands[0]} size={40} /> : <Wifi size={34} aria-hidden />}</span>
        <div>
          <h2>{m.name} koppelen aan ARNET OS</h2>
          <p>{m.lead}</p>
        </div>
      </div>
      <ol className="ia-stepper" aria-label="Stappen">
        {steps.map((s, i) => (
          <li key={s} className={i < step ? "done" : i === step ? "now" : ""} aria-current={i === step ? "step" : undefined}>
            <span className="dot">{i < step ? <Check size={13} aria-hidden /> : i + 1}</span>
            <b>{s}</b>
          </li>
        ))}
      </ol>
      <div className="ia-grid">
        <div className="ia-steps">
          {steps.map((s, i) => (
            <button key={s} className={`ia-vstep${i < step ? " done" : i === step ? " now" : ""}`} onClick={() => setStep(i)} aria-label={`Stap ${i + 1}: ${s}`}>
              <span className="dot">{i < step ? <Check size={12} aria-hidden /> : i + 1}</span>
              <span>
                <b>
                  {i + 1}. {s}
                </b>
                <small>{s === "Overzicht" ? "Wat ARNET kan" : s === "Kiezen" ? "Wat je wilt aanzetten" : s === "Controleren" ? "Testen en beheren" : METHOD_SHORT[m.method]}</small>
              </span>
            </button>
          ))}
        </div>
        <div className="ia-card ia-main">
          {current === "Overzicht" && (
            <>
              <h3>Wat ARNET OS met {m.name} kan</h3>
              <ul className="ia-can">
                {m.can.map((c) => (
                  <li key={c}>
                    <Check size={15} aria-hidden /> {c}
                  </li>
                ))}
              </ul>
              {m.notYet && <p className="ia-later">Nog niet beschikbaar: {m.notYet}</p>}
              <h3>Voorbereiden</h3>
              <ol className="ia-prep">
                {m.prepare.map((p) => (
                  <li key={p.text}>
                    {p.text}
                    {p.link && (
                      <button className="ia-link" onClick={() => open(p.link!.url)}>
                        <ExternalLink size={13} aria-hidden /> {p.link.label}
                      </button>
                    )}
                  </li>
                ))}
              </ol>
            </>
          )}
          {current !== "Overzicht" && current !== "Kiezen" && current !== "Controleren" && (
            <>
              <h3>{current}</h3>
              {connectStep}
            </>
          )}
          {current === "Kiezen" && (
            <>
              <h3>Kies wat ARNET OS gebruikt</h3>
              <p className="ia-hint">Zet aan wat je wilt. Wat je uitzet, leest ARNET echt niet meer.</p>
              {account && (
                <div className="ia-account">
                  <span className="ia-avatar">{account.slice(0, 1).toUpperCase()}</span>
                  <span className="g">
                    <b>{account}</b>
                    <small>{m.name}</small>
                  </span>
                  <span className="ia-ok">● Verbonden</span>
                </div>
              )}
              {m.options!.map((o) => {
                const on = !off.includes(o.key);
                return (
                  <div key={o.key} className="ia-opt">
                    <span className="ia-oicon">
                      <OptionIcon icon={o.icon} />
                    </span>
                    <span className="g">
                      <b>{o.label}</b>
                      <small>{o.text}</small>
                    </span>
                    <button role="switch" aria-checked={on} aria-label={o.label} className={`ia-switch${on ? " on" : ""}`} disabled={busy !== null} onClick={() => void toggle(o.key)} />
                  </div>
                );
              })}
              <div className="ia-opt">
                <span className="ia-oicon">
                  <Bot size={20} color="#7c3aed" aria-hidden />
                </span>
                <span className="g">
                  <b>Welke agents mogen meelezen</b>
                  <small>Stel je per agent in (rechten → Gekoppelde apps); standaard leest geen agent zomaar mee.</small>
                </span>
                <button className="ia-link" onClick={() => navigate("agents")}>
                  Agents
                </button>
              </div>
            </>
          )}
          {current === "Controleren" && (
            <>
              <h3>Verbinding</h3>
              <div className="ia-account">
                <span className="ia-avatar">{account ? account.slice(0, 1).toUpperCase() : "?"}</span>
                <span className="g">
                  <b>{account ?? "Nog geen account"}</b>
                  <small>{m.name}</small>
                </span>
                <span className={`badge ${shown.tone}`}>{shown.label}</span>
              </div>
              {tested && (
                <p className={tested.ok ? "ok-text" : "error-text"} role="status">
                  {tested.text}
                </p>
              )}
              {!m.test && <p className="ia-hint">Voor {m.name} heeft ARNET (nog) geen aparte test; de status hierboven komt uit wat ARNET echt weet.</p>}
              {connected && <p className="ia-hint">{m.next}</p>}
              <div className="ia-row">
                {m.connectHere && status === "verbonden" && (
                  <button
                    className="ia-ghost"
                    disabled={busy !== null}
                    onClick={() =>
                      void act("ontkoppelen", async () => {
                        await backend.appsDisconnect(m.connectHere!);
                        setTested(null);
                        return "Ontkoppeld; de sleutel is uit de keyring gewist";
                      })
                    }
                  >
                    Ontkoppelen
                  </button>
                )}
                {(m.connectHere || m.setup) && (
                  <button className="ia-ghost" onClick={() => setStep(1)}>
                    {status === "niet" ? "Koppelen" : "Opnieuw koppelen of wijzigen"}
                  </button>
                )}
              </div>
            </>
          )}
          {note && (
            <p className={note.ok ? "ok-text" : "error-text"} role="status">
              {note.text}
            </p>
          )}
        </div>
        <div className="ia-side">
          <div className="ia-card">
            <div className="ia-row between">
              <h3>Status</h3>
              <span className={`badge ${shown.tone}`}>{shown.label}</span>
            </div>
            <dl className="ia-dl">
              <dt>Account</dt>
              <dd>{account ?? "—"}</dd>
              <dt>Hoe je koppelt</dt>
              <dd>{METHOD_SHORT[m.method]}</dd>
            </dl>
          </div>
          <div className="ia-card ia-perm">
            <h3>
              <Shield size={17} color="#16a34a" aria-hidden /> Wat ARNET OS mag
            </h3>
            {m.rights.map(([a, b]) => (
              <div key={a} className="ia-right">
                <Check size={13} aria-hidden />
                <span>
                  <b>{a}</b>
                  <small>{b}</small>
                </span>
              </div>
            ))}
          </div>
        </div>
      </div>
      <div className="ia-foot">
        <div className="ia-tip">
          <span className="ia-tipicon">
            <Lightbulb size={20} color="#7c3aed" aria-hidden />
          </span>
          <span>
            <b>
              ARIA-hulp <em>Tip</em>
            </b>
            <small>{m.tip}</small>
          </span>
        </div>
        {step < last ? (
          <button className="ia-primary" onClick={() => setStep(step + 1)}>
            Doorgaan <ArrowRight size={15} aria-hidden />
          </button>
        ) : null}
        {m.test && (
          <button className="ia-ghost" disabled={busy !== null || status === "niet"} onClick={() => { setStep(last); test(); }} title={status === "niet" ? "Kan pas na het koppelen" : undefined}>
            <Wifi size={16} aria-hidden /> {busy === "test" ? "Testen…" : "Verbinding testen"}
          </button>
        )}
      </div>
    </div>
  );
}
