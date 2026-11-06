import { useCallback, useEffect, useState, type ReactNode } from "react";
import { CalendarDays, FileText, Mail, Plug, Send } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { formatDateTime } from "../lib/format";
import type { AppsOverview, EventItem, FileItem, MailItem, NotionPage, SecretName, SecretStatus } from "../lib/types";
import { SecretField } from "./SettingsPage";
import { BrandIcon } from "../components/BrandIcon";
import { ConnectCard, ConnectWizard, GUIDES } from "../components/ConnectWizard";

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

function Connections({ overview, reload }: { overview: AppsOverview | null; reload: () => void }) {
  const { backend, settings, reloadSettings, navigate } = useApp();
  const [secrets, setSecrets] = useState<SecretStatus[]>([]);
  const [msId, setMsId] = useState(settings?.microsoft_client_id ?? "");
  const [pageId, setPageId] = useState(settings?.meta_page_id ?? "");
  // Settings worden asynchroon geladen: toon bestaande IDs zodra ze beschikbaar zijn.
  useEffect(() => setMsId(settings?.microsoft_client_id ?? ""), [settings?.microsoft_client_id]);
  useEffect(() => setPageId(settings?.meta_page_id ?? ""), [settings?.meta_page_id]);
  const { busy, run, viewFor } = useRun();
  const loadSecrets = useCallback(() => void backend.secretStatus().then(setSecrets).catch(() => setSecrets([])), [backend]);
  useEffect(loadSecrets, [loadSecrets]);
  const secret = (n: SecretName) => secrets.find((s) => s.name === n);
  const linked = (app: string) => overview?.accounts.find((a) => a.app === app) ?? null;
  const saveSetting = async (patch: Partial<NonNullable<typeof settings>>) => {
    if (!settings) return;
    await backend.patchSettings(patch);
    await reloadSettings();
  };
  const connect = (app: string, before?: () => Promise<void>) =>
    run(app, async () => {
      if (before) await before();
      const a = await backend.appsConnect(app);
      reload();
      return `Gekoppeld: ${a.account}`;
    });
  const disconnect = (app: string) =>
    run(app, async () => {
      await backend.appsDisconnect(app);
      reload();
      return "Ontkoppeld; de sleutel is uit de keyring gewist";
    });
  // Koppelwizard (B97): per app een kaart; "Koppelen" opent vijf stappen met de echte manier van koppelen.
  const [open, setOpen] = useState<string | null>(null);
  const [shopOk, setShopOk] = useState<string | null>(null);
  const hooks = overview?.webhooks ?? [];
  const shopSet = !!settings?.shopify_shop && !!secret("shopify_access_token")?.stored;
  const testShop = () =>
    run("shopify", async () => {
      const info = await backend.shopifyTest();
      setShopOk(`${info.name} (${info.domain})`);
      return `Verbonden met ${info.name} (${info.domain}, ${info.currency})`;
    });
  const card = (id: string, status: "verbonden" | "niet" | "ingesteld", account: string | undefined, body: ReactNode, connected: boolean, actions?: ReactNode) => (
    <ConnectCard
      key={id}
      guide={GUIDES[id]}
      status={status}
      account={account}
      actions={
        <>
          {open !== id && viewFor(id)}
          <div className="row">
            {status !== "verbonden" && open !== id && (
              <button className="btn primary" onClick={() => setOpen(id)} aria-label={`${GUIDES[id].name} koppelen`}>
                <Plug size={15} aria-hidden /> Koppelen
              </button>
            )}
            {actions}
          </div>
        </>
      }
      wizard={
        open === id && (
          <ConnectWizard guide={GUIDES[id]} connected={connected} account={account} onClose={() => setOpen(null)} onRecheck={() => (id === "shopify" ? void testShop() : reload())}>
            {body}
          </ConnectWizard>
        )
      }
    />
  );
  const appCard = (id: string, body: ReactNode) => {
    const a = linked(id);
    return card(
      id,
      a ? "verbonden" : "niet",
      a?.account,
      body,
      !!a,
      a && (
        <button className="btn ghost" disabled={busy !== null} onClick={() => void disconnect(id)}>
          Ontkoppelen
        </button>
      ),
    );
  };

  return (
    <section className="card stack" role="region" aria-label="Koppelingen">
      <h2 className="section-title">
        <Plug size={18} aria-hidden /> Koppelingen
      </h2>
      <p className="muted">
        Kies een app en klik op <b>Koppelen</b>: je krijgt stap voor stap uitleg met de officiële links. Sleutels staan alleen in de beveiligde opslag van je computer
        (keyring). ARNET leest alleen als jij erom vraagt; versturen, plaatsen en afspraken maken gebeurt pas na jouw goedkeuring.
      </p>
      <div className="grid two">
        {appCard(
          "google",
          <>
            <p className="muted">Klik hieronder: je browser opent de officiële inlogpagina van Google. Geef daar toestemming; daarna komt ARNET vanzelf terug.</p>
            <button className="btn primary" disabled={busy !== null} onClick={() => void connect("google")}>
              {busy === "google" ? "Wacht op Google…" : "Koppelen met Google"}
            </button>
            {viewFor("google")}
          </>,
        )}
        {appCard(
          "microsoft",
          <>
            <label className="field">
              <span>Toepassings-ID (client-ID)</span>
              <input aria-label="Microsoft toepassings-ID" placeholder="12345678-abcd-1234-abcd-1234567890ab" value={msId} onChange={(e) => setMsId(e.target.value.trim())} />
            </label>
            <p className="muted small-text">Daarna opent je browser de officiële inlogpagina van Microsoft.</p>
            <button className="btn primary" disabled={busy !== null} onClick={() => void connect("microsoft", () => saveSetting({ microsoft_client_id: msId }))}>
              {busy === "microsoft" ? "Wacht op Microsoft…" : "Koppelen met Microsoft"}
            </button>
            {viewFor("microsoft")}
          </>,
        )}
        {appCard(
          "meta",
          <>
            <label className="field">
              <span>Facebook-pagina-ID</span>
              <input aria-label="Facebook-pagina-ID" placeholder="alleen cijfers" value={pageId} onChange={(e) => setPageId(e.target.value.trim())} />
            </label>
            {secret("meta_page_token") && <SecretField status={secret("meta_page_token")!} onChanged={loadSecrets} />}
            <button className="btn primary" disabled={busy !== null} onClick={() => void connect("meta", () => saveSetting({ meta_page_id: pageId }))}>
              Koppelen met Facebook
            </button>
            {viewFor("meta")}
          </>,
        )}
        {appCard(
          "notion",
          <>
            {secret("notion_token") && <SecretField status={secret("notion_token")!} onChanged={loadSecrets} />}
            <button className="btn primary" disabled={busy !== null} onClick={() => void connect("notion")}>
              Koppelen met Notion
            </button>
            {viewFor("notion")}
          </>,
        )}
        {card(
          "shopify",
          shopOk ? "verbonden" : shopSet ? "ingesteld" : "niet",
          shopOk ?? settings?.shopify_shop ?? undefined,
          <>
            <p className="muted">Vul je winkeladres en de Admin API-sleutel in bij Instellingen → Apps & Accounts → Webshop, en kom daarna terug om de verbinding te testen.</p>
            <div className="row">
              <button className="btn ghost" onClick={() => navigate("settings", "webshop")}>
                Naar Instellingen → Webshop
              </button>
              <button className="btn primary" disabled={busy !== null || !shopSet} onClick={() => void testShop()}>
                Verbinding testen
              </button>
            </div>
            {!shopSet && <p className="muted small-text">Testen kan zodra winkeladres en sleutel zijn ingevuld.</p>}
            {viewFor("shopify")}
          </>,
          !!shopOk,
          shopSet && (
            <button className="btn ghost" disabled={busy !== null} onClick={() => void testShop()}>
              Verbinding testen
            </button>
          ),
        )}
        {card(
          "webhook",
          hooks.length ? "verbonden" : "niet",
          hooks.length ? `${hooks.length} webhook(s): ${hooks.map((h) => h.name).join(", ")}` : undefined,
          <>
            <p className="muted">Plak het adres hieronder bij "Zapier, Make en n8n" en klik op "Webhook bewaren".</p>
            <button className="btn ghost" onClick={() => document.getElementById("webhooks")?.scrollIntoView?.({ block: "start" })}>
              Naar het webhook-formulier
            </button>
          </>,
          hooks.length > 0,
        )}
      </div>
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
      <h2 className="section-title">
        <Mail size={18} aria-hidden /> Mail
      </h2>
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
      <h2 className="section-title">
        <CalendarDays size={18} aria-hidden /> Agenda
      </h2>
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
      <h2 className="section-title">
        <FileText size={18} aria-hidden /> Bestanden en Notion
      </h2>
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
      <h2 className="section-title">
        <Send size={18} aria-hidden /> <span>Zapier, Make en n8n</span><span className="brand-icons"><BrandIcon name="zapier" size={17} /><BrandIcon name="make" size={17} /><BrandIcon name="n8n" size={17} /></span>
      </h2>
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
    </section>
  );
}

export function Apps() {
  const { backend } = useApp();
  const [overview, setOverview] = useState<AppsOverview | null>(null);
  const reload = useCallback(() => void backend.appsOverview().then(setOverview).catch(() => setOverview(null)), [backend]);
  useEffect(reload, [reload]);
  const mailApps = (overview?.accounts ?? []).filter((a) => a.app === "google" || a.app === "microsoft").map((a) => a.app);
  const notion = overview?.accounts.some((a) => a.app === "notion") ?? false;
  return (
    <div className="stack">
      <p className="lead">
        Koppel de apps die je al gebruikt. Je agents lezen mee als jij dat vraagt; <strong>niets gaat naar buiten zonder jouw goedkeuring</strong>, en alles staat in het
        logboek.
      </p>
      <Connections overview={overview} reload={reload} />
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
