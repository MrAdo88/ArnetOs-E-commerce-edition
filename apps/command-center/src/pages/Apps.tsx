import { useCallback, useEffect, useState } from "react";
import { CalendarDays, ChevronDown, FileText, Mail, Plug, Send } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { formatDateTime } from "../lib/format";
import type { AppsOverview, ConnectionCheckResult, ConnectionStand, EventItem, FileItem, MailItem, NotionPage } from "../lib/types";
import { BrandIcon } from "../components/BrandIcon";
import { CATEGORY_LABEL, INTEGRATIONS, statusOf, type IntegrationCategory } from "../lib/integraties";
import { usePolled } from "../lib/hooks";
import { CATALOG, CATALOG_CATEGORY, catalogBrand, searchCatalog, type CatalogCategory } from "../lib/appcatalogus";

// App-koppelingen (B71, docs/KOPPELINGEN.md): Gmail/Outlook, Google Agenda/Outlook-agenda,
// Instagram/Facebook, Google Drive/OneDrive, Notion en webhooks naar Zapier, Make of n8n.
// Lezen gebeurt alleen als je erom vraagt; alles wat naar buiten gaat, wacht op jouw goedkeuring.

type Note = { ok: boolean; text: string } | null;

const STATUS: Record<string, string> = {
  wacht_op_goedkeuring: "Wacht op goedkeuring",
  bezig: "Bezig",
  gedaan: "Gedaan",
  mislukt: "Mislukt",
  onzeker: "Onzeker — kijk in de app zelf",
  wacht_op_recht: "Wacht op recht — gaat vanzelf door zodra het recht er is",
  afgewezen: "Afgewezen",
};

function useRun() {
  const [busy, setBusy] = useState<string | null>(null);
  const [note, setNote] = useState<Note>(null);
  const [noteKey, setNoteKey] = useState<string | null>(null);
  const run = async (key: string, f: () => Promise<string | void>) => {
    setBusy(key);
    setNoteKey(key);
    setNote(null);
    try {
      const msg = await f();
      if (msg) setNote({ ok: true, text: msg });
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    } finally {
      setBusy(null);
    }
  };
  const view = note && (
    <p className={note.ok ? "ok-text" : "error-text"} role="status">
      {note.text}
    </p>
  );
  return { busy, run, view, viewFor: (key: string) => noteKey === key ? view : null };
}

const PROPOSED = "Voorstel gemaakt: het wacht bij Goedkeuringen. Er is nog niets verstuurd of geplaatst.";

const CHECK_STAND: Record<ConnectionStand, { label: string; tone: string }> = {
  werkt: { label: "Werkt", tone: "ok" },
  werkt_rechten_ontbreken: { label: "Rechten ontbreken", tone: "planned" },
  werkt_niet: { label: "Werkt niet", tone: "danger" },
  sleutel_niet_getest: { label: "Niet getest", tone: "off" },
  niet_gekoppeld: { label: "Niet gekoppeld", tone: "off" },
};

/**
 * Overzicht van alle koppelingen (B99 + B414): per dienst het echte logo, de echte status,
 * een directe alleen-lezen controleknop en "Openen".
 */
function Connections({ overview }: { overview: AppsOverview | null; reload: () => void }) {
  const { backend, settings, navigate } = useApp();
  const secrets = usePolled(useCallback(() => backend.secretStatus(), [backend]), 30000);
  const channels = usePolled(useCallback(() => backend.growthChannels().catch(() => []), [backend]), 60000);
  const [checking, setChecking] = useState(false);
  const [checks, setChecks] = useState<ConnectionCheckResult[] | null>(null);
  const [checkErr, setCheckErr] = useState<string | null>(null);
  const src = { overview, settings, secrets: secrets.data ?? [], channels: channels.data ?? [] };
  const cats = Object.keys(CATEGORY_LABEL) as IntegrationCategory[];
  const runCheck = async () => {
    setChecking(true);
    setCheckErr(null);
    try {
      setChecks(await backend.connectionsCheckNow());
    } catch (e) {
      setCheckErr(errorText(e));
    } finally {
      setChecking(false);
    }
  };
  const activeChecks = (checks ?? []).filter((c) => c.stand !== "niet_gekoppeld");
  const unlinkedCount = (checks ?? []).filter((c) => c.stand === "niet_gekoppeld").length;
  return (
    <section className="card stack" role="region" aria-label="Koppelingen">
      <div className="row between wrap">
        <h2 className="section-title">
          <Plug size={18} aria-hidden /> Koppelingen
        </h2>
        <button type="button" className="btn small" disabled={checking} onClick={() => void runCheck()}>
          {checking ? "Controleren…" : "Koppelingen nu controleren"}
        </button>
      </div>
      <p className="muted">
        Kies een dienst en klik op <b>Openen</b>: je krijgt stap voor stap uitleg met de officiële links. Sleutels staan alleen in de beveiligde opslag van je computer
        (keyring). ARNET leest alleen als jij erom vraagt; versturen, plaatsen en afspraken maken gebeurt pas na jouw goedkeuring.
      </p>
      {checkErr && (
        <p className="error-text" role="alert">
          {checkErr}
        </p>
      )}
      {checks && (
        <div className="card stack" role="region" aria-label="Uitkomst koppelingscontrole">
          <strong>Stand van je koppelingen (alleen gelezen, niets verstuurd of gewijzigd)</strong>
          {activeChecks.length === 0 ? (
            <p className="muted small">Er zijn nog geen externe koppelingen ingesteld.</p>
          ) : (
            <ul className="cm-list">
              {activeChecks.map((c) => (
                <li key={c.naam} className="row between wrap" style={{ gap: 8 }}>
                  <div>
                    <strong>{c.naam}</strong>
                    {c.detail && <div className="muted small">{c.detail}</div>}
                    {c.actie && <div className="muted small">Oplossen: {c.actie}</div>}
                  </div>
                  <span className={`badge ${CHECK_STAND[c.stand].tone}`}>{CHECK_STAND[c.stand].label}</span>
                </li>
              ))}
            </ul>
          )}
          {unlinkedCount > 0 && <p className="muted small">Niet gekoppeld: {unlinkedCount} dienst(en).</p>}
        </div>
      )}
      {cats.map((c) => (
        <div key={c} className="stack">
          <h3 className="ia-cat">{CATEGORY_LABEL[c]}</h3>
          <div className="ia-cards">
            {INTEGRATIONS.filter((m) => m.category === c).map((m) => {
              const { status, account } = statusOf(m, src);
              return (
                <div key={m.id} className="ia-tile" role="group" aria-label={m.name}>
                  <span className="ia-tile-logo">{m.brands[0] ? <BrandIcon name={m.brands[0]} size={24} /> : <Plug size={22} aria-hidden />}</span>
                  <span className="g">
                    <b>{m.name}</b>
                    <small>{account ?? m.lead.split(". ")[0]}</small>
                  </span>
                  <span className={`badge ${status === "verbonden" ? "ok" : status === "ingesteld" ? "planned" : "off"}`}>
                    {status === "verbonden" ? "Verbonden" : status === "ingesteld" ? "Ingesteld" : "Niet verbonden"}
                  </span>
                  <button className="btn small" onClick={() => navigate("koppeling", m.id)} aria-label={`${m.name} openen`}>
                    Openen
                  </button>
                </div>
              );
            })}
          </div>
        </div>
      ))}
    </section>
  );
}

/**
 * App-catalogus (B101): honderden bekende apps, eerlijk "via Zapier, Make of n8n". Eén klik opent
 * dezelfde console als de eigen koppelingen, met de stappen en wat (nog) niet kan.
 */
function AppCatalog({ overview }: { overview: AppsOverview | null }) {
  const { navigate } = useApp();
  const [query, setQuery] = useState("");
  const [cat, setCat] = useState<CatalogCategory | "">("");
  const [shown, setShown] = useState(24);
  const list = searchCatalog(query, cat);
  const hooks = overview?.webhooks ?? [];
  return (
    <section className="card stack" role="region" aria-label="Meer apps">
      <details className="fold">
        <summary className="fold-sum">
      <h2 className="section-title">
        <Plug size={18} aria-hidden /> Meer apps ({CATALOG.length})
      </h2>
          <ChevronDown size={18} aria-hidden className="fold-chev" />
        </summary>
      <p className="muted">
        Deze apps verbind je via je eigen <b>Zapier, Make of n8n</b>: ARNET stuurt na jouw goedkeuring een bericht, jouw zap of scenario zet het in de app. Lezen uit
        deze apps kan (nog) niet. Of een app in Zapier, Make of n8n zit, zie je daar zelf.
      </p>
      <div className="row">
        <input
          type="search"
          className="app-catalog-search"
          aria-label="Zoek een app"
          placeholder="Zoek een app, bijv. HubSpot of Mollie"
          value={query}
          onChange={(e) => {
            setQuery(e.target.value);
            setShown(24);
          }}
        />
        <select aria-label="Soort app" value={cat} onChange={(e) => (setCat(e.target.value as CatalogCategory | ""), setShown(24))}>
          <option value="">Alle soorten</option>
          {(Object.keys(CATALOG_CATEGORY) as CatalogCategory[]).map((c) => (
            <option key={c} value={c}>
              {CATALOG_CATEGORY[c]}
            </option>
          ))}
        </select>
      </div>
      {list.length === 0 ? (
        <p className="muted">Geen app gevonden. Staat hij in Zapier, Make of n8n? Dan kun je hem toch koppelen via Zapier, Make en n8n hierboven.</p>
      ) : (
        <div className="ia-cards app-catalog">
          {list.slice(0, shown).map((a) => {
            const hook = hooks.find((w) => w.name.toLowerCase().includes(a.name.toLowerCase()));
            return (
              <div key={a.id} className="ia-tile" role="group" aria-label={a.name}>
                <span className="ia-tile-logo">
                  <BrandIcon name={catalogBrand(a)} size={22} />
                </span>
                <span className="g">
                  <b>{a.name}</b>
                  <small>{CATALOG_CATEGORY[a.category]}</small>
                </span>
                <span className={`badge ${hook ? "planned" : "off"}`}>{hook ? "Webhook ingesteld" : "Via Zapier, Make of n8n"}</span>
                <button className="btn small" onClick={() => navigate("koppeling", `app:${a.id}`)} aria-label={`${a.name} openen`}>
                  Openen
                </button>
              </div>
            );
          })}
        </div>
      )}
      {list.length > shown && (
        <button className="btn ghost" onClick={() => setShown(shown + 96)}>
          Meer tonen ({list.length - shown})
        </button>
      )}
      </details>
    </section>
  );
}

function MailBox({ apps }: { apps: string[] }) {
  const { backend } = useApp();
  const [mails, setMails] = useState<MailItem[] | null>(null);
  const [warnings, setWarnings] = useState<string[]>([]);
  const [summary, setSummary] = useState("");
  const [reply, setReply] = useState<MailItem | null>(null);
  const [instruction, setInstruction] = useState("");
  const [compose, setCompose] = useState<{ app: string; to: string; subject: string; body: string } | null>(null);
  const { busy, run, view } = useRun();
  const start = (m: MailItem | null) => {
    setReply(m);
    setCompose({ app: m?.app ?? apps[0], to: m?.from_address ?? "", subject: m ? (m.subject.toLowerCase().startsWith("re:") ? m.subject : `Re: ${m.subject}`) : "", body: "" });
  };
  return (
    <section className="card stack" role="region" aria-label="Mail">
      <details className="fold" open>
        <summary className="fold-sum">
      <h2 className="section-title">
        <Mail size={18} aria-hidden /> Mail
      </h2>
          <ChevronDown size={18} aria-hidden className="fold-chev" />
        </summary>
      <div className="row">
        <button
          className="btn primary"
          disabled={busy !== null}
          onClick={() =>
            void run("inbox", async () => {
              const r = await backend.appsInbox();
              setMails(r.items);
              setWarnings(r.warnings);
              setSummary("");
            })
          }
        >
          {busy === "inbox" ? "Ophalen…" : "Ongelezen mail ophalen"}
        </button>
        {mails && mails.length > 0 && (
          <button className="btn" disabled={busy !== null} onClick={() => void run("sum", async () => setSummary(await backend.appsMailSummary(mails)))}>
            {busy === "sum" ? "Bezig…" : "Samenvatten"}
          </button>
        )}
        <button className="btn ghost" onClick={() => start(null)}>
          Nieuwe mail
        </button>
      </div>
      {warnings.map((w) => (
        <p key={w} className="muted" role="note">
          Niet meegedaan: {w}
        </p>
      ))}
      {summary && <pre className="concept">{summary}</pre>}
      {mails && mails.length === 0 && <p className="muted">Geen ongelezen mail.</p>}
      {mails && mails.length > 0 && (
        <table className="log-table">
          <tbody>
            {mails.map((m) => (
              <tr key={`${m.app}-${m.id}`}>
                <td>
                  <strong>{m.subject || "(geen onderwerp)"}</strong>
                  <div className="muted">
                    {m.from} · {m.app === "google" ? "Gmail" : "Outlook"}
                  </div>
                  <div className="muted">{m.snippet}</div>
                </td>
                <td className="nowrap">
                  <button className="btn ghost small" aria-label={`Beantwoord ${m.subject}`} onClick={() => start(m)}>
                    Beantwoorden
                  </button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
      {compose && (
        <div className="card stack" role="group" aria-label="Mail schrijven">
          {reply && (
            <div className="row">
              <input aria-label="Wat moet het antwoord zeggen" placeholder="Wat moet het antwoord zeggen? (optioneel)" value={instruction} onChange={(e) => setInstruction(e.target.value)} />
              <button
                className="btn"
                disabled={busy !== null}
                onClick={() =>
                  void run("draft", async () => {
                    const body = await backend.appsMailDraft(reply, instruction);
                    setCompose((c) => (c ? { ...c, body } : c));
                    return "Concept geschreven door de Assistent: lees het na en vul [haken] in.";
                  })
                }
              >
                {busy === "draft" ? "Schrijven…" : "Laat de Assistent een concept schrijven"}
              </button>
            </div>
          )}
          {apps.length > 1 && !reply && (
            <select aria-label="Versturen via" value={compose.app} onChange={(e) => setCompose({ ...compose, app: e.target.value })}>
              {apps.map((a) => (
                <option key={a} value={a}>
                  {a === "google" ? "Gmail" : "Outlook"}
                </option>
              ))}
            </select>
          )}
          <input aria-label="Aan" placeholder="naam@voorbeeld.nl" value={compose.to} onChange={(e) => setCompose({ ...compose, to: e.target.value })} />
          <input aria-label="Onderwerp" value={compose.subject} onChange={(e) => setCompose({ ...compose, subject: e.target.value })} />
          <textarea aria-label="Tekst van de mail" rows={7} value={compose.body} onChange={(e) => setCompose({ ...compose, body: e.target.value })} />
          <div className="row">
            <button
              className="btn primary"
              disabled={busy !== null}
              onClick={() =>
                void run("send", async () => {
                  await backend.appsProposeMail(compose.app, compose.to, compose.subject, compose.body, reply);
                  setCompose(null);
                  setReply(null);
                  return PROPOSED;
                })
              }
            >
              <Send size={16} aria-hidden /> Versturen (vraagt goedkeuring)
            </button>
            <button className="btn ghost" onClick={() => (setCompose(null), setReply(null))}>
              Annuleren
            </button>
          </div>
        </div>
      )}
      {view}
      </details>
    </section>
  );
}

const fmtEvent = (e: EventItem) => (e.all_day ? `${e.start} (hele dag)` : formatDateTime(e.start));

function Agenda({ apps }: { apps: string[] }) {
  const { backend } = useApp();
  const [events, setEvents] = useState<EventItem[] | null>(null);
  const [warnings, setWarnings] = useState<string[]>([]);
  const [form, setForm] = useState({ app: apps[0], title: "", start: "", end: "", location: "" });
  const { busy, run, view } = useRun();
  return (
    <section className="card stack" role="region" aria-label="Agenda">
      <details className="fold" open>
        <summary className="fold-sum">
      <h2 className="section-title">
        <CalendarDays size={18} aria-hidden /> Agenda
      </h2>
          <ChevronDown size={18} aria-hidden className="fold-chev" />
        </summary>
      <button
        className="btn primary"
        disabled={busy !== null}
        onClick={() =>
          void run("agenda", async () => {
            const r = await backend.appsAgenda(7);
            setEvents(r.items);
            setWarnings(r.warnings);
          })
        }
      >
        {busy === "agenda" ? "Ophalen…" : "Komende 7 dagen"}
      </button>
      {warnings.map((w) => (
        <p key={w} className="muted" role="note">
          Niet meegedaan: {w}
        </p>
      ))}
      {events && events.length === 0 && <p className="muted">Geen afspraken.</p>}
      {events && events.length > 0 && (
        <ul className="stack">
          {events.map((e) => (
            <li key={`${e.app}-${e.id}`}>
              <strong>{e.title}</strong> <span className="muted">— {fmtEvent(e)}{e.location ? ` · ${e.location}` : ""}</span>
            </li>
          ))}
        </ul>
      )}
      <div className="card stack" role="group" aria-label="Nieuwe afspraak">
        <strong>Nieuwe afspraak</strong>
        {apps.length > 1 && (
          <select aria-label="Agenda van" value={form.app} onChange={(e) => setForm({ ...form, app: e.target.value })}>
            {apps.map((a) => (
              <option key={a} value={a}>
                {a === "google" ? "Google Agenda" : "Outlook-agenda"}
              </option>
            ))}
          </select>
        )}
        <input aria-label="Titel van de afspraak" placeholder="bijv. Bellen met leverancier" value={form.title} onChange={(e) => setForm({ ...form, title: e.target.value })} />
        <div className="row">
          <label className="field">
            <span>Begin</span>
            <input type="datetime-local" aria-label="Begin" value={form.start} onChange={(e) => setForm({ ...form, start: e.target.value })} />
          </label>
          <label className="field">
            <span>Einde</span>
            <input type="datetime-local" aria-label="Einde" value={form.end} onChange={(e) => setForm({ ...form, end: e.target.value })} />
          </label>
        </div>
        <input aria-label="Plaats" placeholder="Plaats (optioneel)" value={form.location} onChange={(e) => setForm({ ...form, location: e.target.value })} />
        <button
          className="btn"
          disabled={busy !== null}
          onClick={() =>
            void run("event", async () => {
              await backend.appsProposeEvent(form.app, form.title, form.start, form.end, form.location, "");
              setForm({ ...form, title: "", start: "", end: "", location: "" });
              return PROPOSED;
            })
          }
        >
          Afspraak maken (vraagt goedkeuring)
        </button>
      </div>
      {view}
      </details>
    </section>
  );
}

function Files({ apps, notion }: { apps: string[]; notion: boolean }) {
  const { backend } = useApp();
  const sources = [...apps, ...(notion ? ["notion"] : [])];
  const [source, setSource] = useState(sources[0]);
  const [query, setQuery] = useState("");
  const [files, setFiles] = useState<FileItem[] | null>(null);
  const [pages, setPages] = useState<NotionPage[] | null>(null);
  const [newPage, setNewPage] = useState<{ parent: NotionPage; title: string; text: string } | null>(null);
  const { busy, run, view } = useRun();
  const label: Record<string, string> = { google: "Google Drive", microsoft: "OneDrive", notion: "Notion" };
  const done = "In de Learning Studio gezet (voor alle agents). Daar kun je hem laten analyseren en lessen goedkeuren.";
  return (
    <section className="card stack" role="region" aria-label="Bestanden en Notion">
      <details className="fold" open>
        <summary className="fold-sum">
      <h2 className="section-title">
        <FileText size={18} aria-hidden /> Bestanden en Notion
      </h2>
          <ChevronDown size={18} aria-hidden className="fold-chev" />
        </summary>
      <p className="muted">Zet documenten uit Drive, OneDrive of Notion in de Learning Studio, zodat je agents je bedrijf beter kennen. ARNET leest alleen.</p>
      <div className="row">
        {sources.length > 1 && (
          <select aria-label="Zoeken in" value={source} onChange={(e) => (setSource(e.target.value), setFiles(null), setPages(null))}>
            {sources.map((s) => (
              <option key={s} value={s}>
                {label[s]}
              </option>
            ))}
          </select>
        )}
        <input aria-label="Zoek een bestand of pagina" placeholder={`Zoeken in ${label[source]}`} value={query} onChange={(e) => setQuery(e.target.value)} />
        <button
          className="btn primary"
          disabled={busy !== null}
          onClick={() =>
            void run("zoek", async () => {
              if (source === "notion") setPages(await backend.appsNotionSearch(query));
              else setFiles(await backend.appsFiles(source, query));
            })
          }
        >
          Zoeken
        </button>
      </div>
      {files?.length === 0 && <p className="muted">Niets gevonden.</p>}
      {files?.map((f) => (
        <div key={f.id} className="row between">
          <span>
            {f.name}
            <span className="muted block">{f.modified ? formatDateTime(f.modified) : ""}</span>
          </span>
          <button className="btn ghost small" aria-label={`${f.name} naar Learning Studio`} disabled={busy !== null} onClick={() => void run(f.id, async () => (await backend.appsImportFile(source, f.id, "organisatie", []), done))}>
            Naar Learning Studio
          </button>
        </div>
      ))}
      {pages?.length === 0 && <p className="muted">Niets gevonden. Deel de pagina in Notion eerst met je integratie.</p>}
      {pages?.map((p) => (
        <div key={p.id} className="row between">
          <span>{p.title}</span>
          <span className="row">
            <button className="btn ghost small" aria-label={`${p.title} naar Learning Studio`} disabled={busy !== null} onClick={() => void run(p.id, async () => (await backend.appsNotionImport(p.id, "organisatie", []), done))}>
              Naar Learning Studio
            </button>
            <button className="btn ghost small" aria-label={`Nieuwe pagina onder ${p.title}`} onClick={() => setNewPage({ parent: p, title: "", text: "" })}>
              Nieuwe pagina hieronder
            </button>
          </span>
        </div>
      ))}
      {newPage && (
        <div className="card stack" role="group" aria-label="Nieuwe Notion-pagina">
          <strong>Nieuwe pagina onder "{newPage.parent.title}"</strong>
          <input aria-label="Titel van de pagina" value={newPage.title} onChange={(e) => setNewPage({ ...newPage, title: e.target.value })} />
          <textarea aria-label="Tekst van de pagina" rows={5} value={newPage.text} onChange={(e) => setNewPage({ ...newPage, text: e.target.value })} />
          <button
            className="btn"
            disabled={busy !== null}
            onClick={() =>
              void run("page", async () => {
                await backend.appsNotionPropose(newPage.parent.id, newPage.parent.title, newPage.title, newPage.text);
                setNewPage(null);
                return PROPOSED;
              })
            }
          >
            Pagina maken (vraagt goedkeuring)
          </button>
        </div>
      )}
      {view}
      </details>
    </section>
  );
}

function Webhooks({ overview, reload }: { overview: AppsOverview | null; reload: () => void }) {
  const { backend } = useApp();
  const hooks = overview?.webhooks ?? [];
  const free = [1, 2, 3, 4, 5].find((n) => !hooks.some((h) => h.slot === n));
  const [name, setName] = useState("");
  const [url, setUrl] = useState("");
  const [message, setMessage] = useState<Record<number, string>>({});
  const { busy, run, view } = useRun();
  return (
    <section id="webhooks" className="card stack" role="region" aria-label="Zapier, Make en n8n">
      <details className="fold">
        <summary className="fold-sum">
      <h2 className="section-title">
        <Send size={18} aria-hidden /> <span>Zapier, Make en n8n</span><span className="brand-icons"><BrandIcon name="zapier" size={17} /><BrandIcon name="make" size={17} /><BrandIcon name="n8n" size={17} /></span>
      </h2>
          <ChevronDown size={18} aria-hidden className="fold-chev" />
        </summary>
      <p className="muted">
        Via een webhook bereikt ARNET duizenden andere apps (Google Sheets, Slack, Trello, HubSpot, …). Maak in Zapier ("Catch Hook"), Make ("Custom webhook") of
        n8n ("Webhook") een adres en plak het hier. Het adres staat in de keyring; elk bericht wacht op jouw goedkeuring. Agents kunnen ook zelf een bericht voorstellen.
      </p>
      {hooks.map((h) => (
        <div key={h.slot} className="stack">
          <div className="row between">
            <span>
              <strong>{h.name}</strong> <span className="muted">({h.host})</span>
            </span>
            <button className="btn ghost small" aria-label={`Verwijder ${h.name}`} disabled={busy !== null} onClick={() => void run(`del${h.slot}`, async () => (await backend.appsWebhookDelete(h.slot), reload(), "Webhook verwijderd"))}>
              Verwijderen
            </button>
          </div>
          <div className="row">
            <input aria-label={`Bericht voor ${h.name}`} placeholder="Bericht (bijv. testbericht)" value={message[h.slot] ?? ""} onChange={(e) => setMessage({ ...message, [h.slot]: e.target.value })} />
            <button
              className="btn"
              disabled={busy !== null}
              onClick={() =>
                void run(`send${h.slot}`, async () => {
                  await backend.appsWebhookPropose(h.slot, message[h.slot] ?? "");
                  setMessage({ ...message, [h.slot]: "" });
                  reload();
                  return PROPOSED;
                })
              }
            >
              Sturen (vraagt goedkeuring)
            </button>
          </div>
        </div>
      ))}
      {free && (
        <div className="row">
          <input aria-label="Naam van de webhook" placeholder="Naam, bijv. Zapier: bestellingen naar Sheets" value={name} onChange={(e) => setName(e.target.value)} />
          <input aria-label="Webhook-adres" placeholder="https://hooks.zapier.com/…" value={url} onChange={(e) => setUrl(e.target.value)} />
          <button
            className="btn primary"
            disabled={busy !== null}
            onClick={() =>
              void run("add", async () => {
                const w = await backend.appsWebhookSet(free, name, url);
                setName("");
                setUrl("");
                reload();
                return `Webhook "${w.name}" bewaard (adres in de keyring)`;
              })
            }
          >
            Webhook bewaren
          </button>
        </div>
      )}
      {view}
      </details>
    </section>
  );
}

export function Apps() {
  const { backend, focus } = useApp();
  const [overview, setOverview] = useState<AppsOverview | null>(null);
  const reload = useCallback(() => void backend.appsOverview().then(setOverview).catch(() => setOverview(null)), [backend]);
  useEffect(reload, [reload]);
  // Vanuit de console van Zapier/Make/n8n: meteen naar het webhook-formulier.
  useEffect(() => {
    if (focus === "webhooks") setTimeout(() => document.getElementById("webhooks")?.scrollIntoView?.({ block: "start" }), 50);
  }, [focus]);
  const mailApps = (overview?.accounts ?? []).filter((a) => a.app === "google" || a.app === "microsoft").map((a) => a.app);
  const notion = overview?.accounts.some((a) => a.app === "notion") ?? false;
  return (
    <div className="stack">
      <p className="lead">
        Koppel de apps die je al gebruikt. Je agents lezen mee als jij dat vraagt; <strong>niets gaat naar buiten zonder jouw goedkeuring</strong>, en alles staat in het
        logboek.
      </p>
      <Connections overview={overview} reload={reload} />
      <AppCatalog overview={overview} />
      {mailApps.length > 0 && <MailBox apps={mailApps} />}
      {mailApps.length > 0 && <Agenda apps={mailApps} />}
      {(mailApps.length > 0 || notion) && <Files apps={mailApps} notion={notion} />}
      <Webhooks overview={overview} reload={reload} />
      {overview && overview.actions.length > 0 && (
        <section className="card stack" role="region" aria-label="Acties">
          <h2 className="section-title">Laatste acties</h2>
          <table className="log-table">
            <tbody>
              {overview.actions.map((a) => (
                <tr key={a.id}>
                  <td>
                    {a.title}
                    <div className="muted">
                      {formatDateTime(a.created_at)}
                      {a.due_at ? ` · gepland ${formatDateTime(a.due_at)}` : ""}
                      {a.result ? ` · ${a.result}` : ""}
                      {a.error ? ` · ${a.error}` : ""}
                    </div>
                  </td>
                  <td className="nowrap">{STATUS[a.status] ?? a.status}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </section>
      )}
    </div>
  );
}
