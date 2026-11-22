import { SECRETS_CHANGED } from "../lib/events";
import { DashboardBrowser } from "./DashboardBrowser";
import { useCallback, useEffect, useState } from "react";
import { AppWindow, AudioLines, Clapperboard, Clock, Code2, Cpu, Database, FileText, FolderGit2, GraduationCap, Inbox, Link2, Megaphone, Mic, OctagonX, Palette, PenTool, Presentation, QrCode, Radio, Server, Sparkles } from "lucide-react";
import { useApp } from "../App";
import { errorText, formatMinutes } from "../lib/api";
import { Research } from "./Research";
import { aiProvider } from "../lib/rules";
import { demoKpis } from "../lib/demo";
import { budgetPercent, formatCents, formatDateTime, formatEuro, formatMoney } from "../lib/format";
import { usePolled, withLoadDeadline } from "../lib/hooks";
import type { AiRegisterEntry, CheckResult, DesignFile, LessonFile, MediaFile, RuntimeInfo, SecretStatus, ShopSummary } from "../lib/types";
import { PLATFORMS } from "./Stream";
import { CodeerHulp } from "../components/CodeerHulp";

const DAYS = ["ma", "di", "wo", "do", "vr", "za", "zo"];
const WEEKDAY = ["zo", "ma", "di", "wo", "do", "vr", "za"];

/** Labels voor de laatste 7 dagen, eindigend met vandaag. */
function lastSevenDays(): string[] {
  return Array.from({ length: 7 }, (_, i) => {
    const d = new Date();
    d.setDate(d.getDate() - (6 - i));
    return WEEKDAY[d.getDay()];
  });
}

function Bars({ values, labels, format }: { values: number[]; labels: string[]; format: (v: number) => string }) {
  const max = Math.max(...values, 1);
  return (
    <div className="bars" aria-label="Omzet afgelopen 7 dagen">
      {values.map((v, i) => (
        <div key={i} className="bar-col">
          <div className="bar" style={{ height: `${Math.round((v / max) * 100)}%` }} title={format(v)} />
          <span>{labels[i]}</span>
        </div>
      ))}
    </div>
  );
}

function ShopToday({ s }: { s: ShopSummary }) {
  const money = (c: number) => formatMoney(c, s.currency);
  return (
    <div className="grid two">
      <div className="card">
        <div className="card-label">Omzet vandaag · {s.shop_name}</div>
        <div className="kpi">{money(s.revenue_today_cents)}</div>
        <Bars values={s.revenue_last_7_days} labels={lastSevenDays()} format={money} />
        <div className="card-note">Bijgewerkt {s.last_sync ? formatDateTime(s.last_sync) : "–"}</div>
      </div>
      <div className="card">
        <div className="card-label">Bestellingen vandaag</div>
        <div className="kpi">{s.orders_today}</div>
        <div className="card-label spaced">Bijna uitverkocht</div>
        <div className="kpi small">{s.low_stock.length}</div>
        <div className="card-note">{s.low_stock.length ? s.low_stock.join(", ") : "Alle voorraad is in orde"}</div>
      </div>
    </div>
  );
}

type Tone = "ok" | "warn" | "off" | "danger";

function StatusCard(props: { icon: typeof Cpu; title: string; value: string; note: string; tone: Tone }) {
  const Icon = props.icon;
  return (
    <div className="card status-card">
      <div className={`status-dot ${props.tone}`} aria-hidden />
      <Icon size={20} className="status-icon" aria-hidden />
      <div>
        <div className="card-label">{props.title}</div>
        <div className="status-value">{props.value}</div>
        <div className="card-note">{props.note}</div>
      </div>
    </div>
  );
}

/** B254 (klantsimulatie CORE-001 vervolg): bij een bekende oorzaak zeggen wat je moet doen. */
export function runtimeAdvice(error: string): string {
  if (/keyring|sleutelkluis|sleutelopslag/i.test(error)) {
    return "De sleutelkluis van je computer antwoordt niet. Ontgrendel hem (vul je wachtwoord in als daar een venster voor openstaat); daarna werkt ARNET vanzelf weer.";
  }
  if (/database|schijf|disk|sqlite/i.test(error)) return "ARNET kan zijn gegevens niet goed lezen of schrijven. Controleer of de schijf niet vol is en start ARNET opnieuw.";
  return "";
}

export function runtimeCard(info: RuntimeInfo | null): { value: string; note: string; tone: Tone } {
  if (!info) return { value: "Controleren…", note: "", tone: "off" };
  const s = info.status;
  if (!info.alive || !s) {
    // Niet alleen "draait niet": ook de laatste fout en wat je kunt doen.
    const why = s?.last_error ? ` Laatste fout: ${s.last_error}. ${runtimeAdvice(s.last_error)}`.trimEnd() : "";
    return {
      value: "Draait niet",
      note: s ? `Laatst actief ${formatDateTime(s.last_tick)}.${why} Start ARNET opnieuw als dit zo blijft.` : "Nog nooit gestart",
      tone: "warn",
    };
  }
  if (s.paused) return { value: "Gepauzeerd", note: "Door de noodstop", tone: "danger" };
  if (s.last_error) {
    const advice = runtimeAdvice(s.last_error);
    return { value: "Draait, met fout", note: advice ? `${s.last_error}. ${advice}` : s.last_error, tone: "warn" };
  }
  return { value: "Actief", note: s.demo_mode ? "Demo-modus: er wordt niets echt uitgevoerd" : "Agents werken", tone: "ok" };
}

/** Creators Edition: de volgende livestream en de eigen video's (echte gegevens, geen voorbeeldcijfers). */
function ContentToday() {
  const { backend, navigate } = useApp();
  const stream = usePolled(useCallback(() => backend.streamOverview(), [backend]), 30000);
  const videos = usePolled(useCallback(() => backend.videoList(), [backend]), 30000);
  const next = stream.data?.upcoming[0];
  const done = next ? next.checklist.filter((c) => c.done).length : 0;
  const latest = videos.data?.[0];

  return (
    <section>
      <h2 className="section-title">Jouw content</h2>
      <div className="grid two">
        <button className="card card-button" onClick={() => navigate("stream")}>
          <div className="card-label">
            <Radio size={14} aria-hidden /> Volgende livestream
          </div>
          {next ? (
            <>
              <div className="kpi small">{next.title}</div>
              <div className="card-note">
                {formatDateTime(next.starts_at)} · {PLATFORMS.find((p) => p.id === next.platform)?.label} · checklist {done}/
                {next.checklist.length}
              </div>
            </>
          ) : (
            <div className="card-note">Nog niets gepland. Plan je volgende stream →</div>
          )}
        </button>
        <button className="card card-button" onClick={() => navigate("video")}>
          <div className="card-label">
            <Clapperboard size={14} aria-hidden /> Video's
          </div>
          <div className="kpi">{videos.data ? videos.data.length : "–"}</div>
          <div className="card-note">{latest ? `Nieuwste: ${latest.name}` : "Nog geen video's gemaakt. Naar Video →"}</div>
        </button>
      </div>
    </section>
  );
}

/** Business Edition: uren van deze week, nog te factureren en openstaande facturen (echte gegevens). */
function Week() {
  const { backend, navigate } = useApp();
  const hours = usePolled(useCallback(() => backend.hoursSummary(), [backend]), 30000);
  const invoices = usePolled(useCallback(() => backend.invoicesList(), [backend]), 60000);
  const toPay = usePolled(useCallback(() => backend.purchasesSummary(), [backend]), 60000);
  const h = hours.data;
  const p = toPay.data;
  const open = invoices.data?.filter((i) => i.status === "verstuurd") ?? [];
  const late = open.filter((i) => i.due_date && i.due_date < new Date().toISOString().slice(0, 10));
  const openCents = open.reduce((t, i) => t + i.totals.total_cents, 0);

  return (
    <section>
      <h2 className="section-title">Jouw week</h2>
      <div className="grid three">
        <button className="card card-button" onClick={() => navigate("hours")}>
          <div className="card-label">
            <Clock size={14} aria-hidden /> Uren deze week
          </div>
          <div className="kpi">{h ? formatMinutes(h.week_minutes) : "–"}</div>
          <div className="card-note">
            {h
              ? h.timer
                ? `Timer loopt: ${h.timer.client}`
                : h.unbilled_cents > 0
                  ? `${formatCents(h.unbilled_cents)} nog te factureren →`
                  : h.week_minutes > 0
                    ? "Alles is gefactureerd. Uren bijhouden →"
                    : "Nog geen uren deze week. Uren bijhouden →"
              : ""}
          </div>
        </button>
        <button className="card card-button" onClick={() => navigate("invoices")}>
          <div className="card-label">
            <FileText size={14} aria-hidden /> Openstaande facturen
          </div>
          <div className="kpi">{invoices.data ? open.length : "–"}</div>
          <div className="card-note">
            {open.length ? `${formatCents(openCents)} te ontvangen${late.length ? ` · ${late.length} te laat` : ""}` : "Geen openstaande facturen"}
          </div>
        </button>
        <button className="card card-button" onClick={() => navigate("purchases")}>
          <div className="card-label">
            <Inbox size={14} aria-hidden /> Te betalen
          </div>
          <div className="kpi">{p ? formatCents(p.open_cents) : "–"}</div>
          <div className="card-note">
            {p
              ? p.open_count
                ? `${p.open_count} inkoopfactu${p.open_count === 1 ? "ur" : "ren"}${p.overdue_count ? ` · ${p.overdue_count} te laat` : ""}${p.due_soon_count ? ` · ${p.due_soon_count} binnen 7 dagen` : ""}`
                : "Niets te betalen. Inkoopfactuur toevoegen →"
              : ""}
          </div>
        </button>
      </div>
    </section>
  );
}

/** Marketing Edition: advertentiecijfers (Meta, alleen lezen) en de laatste campagnelinks (echte gegevens). */
function Campaigns() {
  const { backend, navigate } = useApp();
  const ads = usePolled(useCallback(() => backend.marketingOverview(), [backend]), 60000);
  const links = usePolled(useCallback(() => backend.utmRecent(), [backend]), 60000);
  const o = ads.data;
  const currency = o?.account?.currency ?? "EUR";
  const active = o?.campaigns.filter((c) => c.status === "ACTIVE").length ?? 0;
  const roas = o && o.spend_cents > 0 ? (o.value_cents / o.spend_cents).toFixed(1).replace(".", ",") : null;
  const latest = links.data?.[0];

  return (
    <section>
      <h2 className="section-title">Jouw campagnes</h2>
      <div className="grid two">
        <button className="card card-button" onClick={() => navigate("marketing")}>
          <div className="card-label">
            <Megaphone size={14} aria-hidden /> Advertenties (Meta, laatste 7 dagen)
          </div>
          {o?.account?.last_sync ? (
            <>
              <div className="kpi">{formatMoney(o.spend_cents, currency)}</div>
              <div className="card-note">
                uitgegeven · {active} actieve campagne(s){roas ? ` · rendement ${roas}` : ""}
              </div>
            </>
          ) : (
            <div className="card-note">Nog geen advertentieaccount gekoppeld. Koppel Meta bij Instellingen → Marketing →</div>
          )}
        </button>
        <button className="card card-button" onClick={() => navigate("marketing")}>
          <div className="card-label">
            <Link2 size={14} aria-hidden /> Campagnelinks
          </div>
          <div className="kpi">{links.data ? links.data.length : "–"}</div>
          <div className="card-note">
            {latest ? `Laatste: ${latest.campaign} (${latest.source} / ${latest.medium})` : "Nog geen links gemaakt. Maak er een bij Marketing →"}
          </div>
        </button>
      </div>
    </section>
  );
}

/** Developer Edition: ontwikkeltools, projecten in ~/Projecten en lokale databases (echte gegevens, alleen lezen). */
/** Bestandsgrootte leesbaar: 182 kB, 6,2 MB */
const fileSize = (b: number) => (b >= 1_000_000 ? `${(b / 1_000_000).toFixed(1).replace(".", ",")} MB` : `${Math.max(1, Math.round(b / 1000))} kB`);

/** Hoe lang geleden: "2 uur geleden", "gisteren", "3 dagen geleden" */
function ago(iso: string): string {
  const h = Math.floor((Date.now() - Date.parse(iso)) / 3_600_000);
  if (h < 1) return "net";
  if (h < 24) return `${h} uur geleden`;
  const d = Math.floor(h / 24);
  return d === 1 ? "gisteren" : `${d} dagen geleden`;
}

/** Design Edition: recente ontwerpen, "Klaar voor web" en de ontwerpprogramma's. */
function Studio() {
  const { backend } = useApp();
  const studio = usePolled(useCallback(() => backend.studioOverview(), [backend]), 30000);
  const [feedback, setFeedback] = useState<{ ok: boolean; text: string } | null>(null);
  const [busy, setBusy] = useState<string | null>(null);
  const [maxPx, setMaxPx] = useState(2000);
  const s = studio.data;

  const webReady = async (f: DesignFile) => {
    setBusy(f.path);
    setFeedback(null);
    try {
      const r = await backend.studioWebExport(f.path, maxPx);
      // Per bestand vergelijken met het origineel (een JPG kan bij een simpele afbeelding groter worden)
      const names = r.files
        .map((x) => {
          const pct = Math.min(99, Math.round((1 - x.bytes / r.original_bytes) * 100));
          return `${x.path.split("/").pop()} (${fileSize(x.bytes)}, ${pct > 0 ? `${pct}% kleiner` : "niet kleiner"})`;
        })
        .join(" en ");
      setFeedback({ ok: true, text: `Klaar voor web: ${names} in Ontwerpen/Klaar-voor-web. Origineel: ${fileSize(r.original_bytes)}.` });
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    } finally {
      setBusy(null);
    }
  };

  return (
    <section>
      <h2 className="section-title">Jouw studio</h2>
      <div className="grid two">
        <div className="card">
          <div className="card-label">
            <PenTool size={14} aria-hidden /> Recente ontwerpen
          </div>
          {!s ? (
            <p className="muted">Laden…</p>
          ) : s.files.length === 0 ? (
            <div className="card-note">Nog geen ontwerpen. Bewaar je werk in {s.design_dir}; maak per klant een eigen map.</div>
          ) : (
            <table className="log-table">
              <tbody>
                {s.files.map((f) => (
                  <tr key={f.path}>
                    <td>
                      {f.name}
                      <div className="muted">
                        {f.folder || "Ontwerpen"} · {f.kind} · {fileSize(f.bytes)} · {ago(f.modified)}
                      </div>
                    </td>
                    <td className="nowrap">
                      <button
                        className="btn ghost small"
                        aria-label={`${f.name} openen`}
                        onClick={() => backend.studioOpenFile(f.path).then(() => setFeedback(null)).catch((e) => setFeedback({ ok: false, text: errorText(e) }))}
                      >
                        Openen
                      </button>
                      {f.web_ready && (
                        <button className="btn ghost small" disabled={busy !== null} aria-label={`${f.name} klaar voor web`} onClick={() => webReady(f)}>
                          {busy === f.path ? "Bezig…" : "Klaar voor web"}
                        </button>
                      )}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
          <label className="field">
            <span>Klaar voor web: maximaal</span>
            <select aria-label="Maximale maat" value={maxPx} onChange={(e) => setMaxPx(Number(e.target.value))}>
              <option value={1080}>1080 px (social media)</option>
              <option value={2000}>2000 px (website)</option>
              <option value={3000}>3000 px (groot scherm)</option>
            </select>
          </label>
          {feedback && (
            <p className={feedback.ok ? "ok-text" : "error-text"} role="status">
              {feedback.text}
            </p>
          )}
        </div>
        <div className="card">
          <div className="card-label">
            <Palette size={14} aria-hidden /> Ontwerpprogramma's
          </div>
          {s && (
            <table className="log-table">
              <tbody>
                {s.tools.map((t) => (
                  <tr key={t.id}>
                    <td>{t.name}</td>
                    <td className={t.version ? "" : "muted"}>{t.version ?? "niet geïnstalleerd"}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
          <div className="card-note">
            "Klaar voor web" maakt van een PNG of JPG een lichte WebP en JPG (zonder verborgen gegevens zoals locatie). Je origineel blijft
            ongewijzigd.
          </div>
        </div>
      </div>
    </section>
  );
}

/** Aanbevolen gratis apps (Flathub) voor deze editie; installeren gaat via Ontdekken. */
function Recommended() {
  const { backend } = useApp();
  const apps = usePolled(useCallback(() => backend.recommendedApps(), [backend]), 60000);
  const [feedback, setFeedback] = useState<{ ok: boolean; text: string } | null>(null);
  if (!apps.data?.length) return null;

  const open = (id: string, name: string) =>
    backend
      .recommendedOpen(id)
      .then(() => setFeedback({ ok: true, text: `${name} wordt geopend in Ontdekken. Klik daar op Installeren.` }))
      .catch((e) => setFeedback({ ok: false, text: errorText(e) }));

  return (
    <section>
      <h2 className="section-title">Aanbevolen voor jouw editie</h2>
      <div className="card">
        <div className="card-label">
          <AppWindow size={14} aria-hidden /> Gratis en open source, niet standaard geïnstalleerd
        </div>
        <table className="log-table">
          <tbody>
            {apps.data.map((a) => (
              <tr key={a.id}>
                <td>
                  {a.name}
                  <div className="muted">
                    {a.purpose} · {a.license}
                  </div>
                </td>
                <td className="nowrap">
                  {a.installed ? (
                    <span className="badge ok">Geïnstalleerd</span>
                  ) : (
                    <button className="btn ghost small" aria-label={`${a.name} installeren`} onClick={() => open(a.id, a.name)}>
                      Installeren
                    </button>
                  )}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
        {feedback && (
          <p className={feedback.ok ? "ok-text" : "error-text"} role="status">
            {feedback.text}
          </p>
        )}
        <div className="card-note">Installeren gebeurt in Ontdekken (Flathub) en vraagt je wachtwoord. ARNET installeert niets zonder jou.</div>
      </div>
    </section>
  );
}

/** Education Edition: recent lesmateriaal, hand-out (PDF), QR-code en de lesprogramma's. */
function Lessons() {
  const { backend } = useApp();
  const lessons = usePolled(useCallback(() => backend.lessonsOverview(), [backend]), 30000);
  const [feedback, setFeedback] = useState<{ ok: boolean; text: string } | null>(null);
  const [busy, setBusy] = useState<string | null>(null);
  const [url, setUrl] = useState("");
  const l = lessons.data;

  const run = async (key: string, action: () => Promise<{ path: string; bytes: number }>, what: string) => {
    setBusy(key);
    setFeedback(null);
    try {
      const r = await action();
      setFeedback({ ok: true, text: `${what}: ${r.path.split("/").pop()} (${fileSize(r.bytes)}) in Lessen/Hand-outs.` });
      return true;
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
      return false;
    } finally {
      setBusy(null);
    }
  };
  const handout = (f: LessonFile) => run(f.path, () => backend.lessonsHandout(f.path), "Hand-out klaar");
  const qr = async () => {
    if (await run("qr", () => backend.lessonsQr(url), "QR-code klaar")) setUrl("");
  };

  return (
    <section>
      <h2 className="section-title">Jouw lessen</h2>
      <div className="grid two">
        <div className="card">
          <div className="card-label">
            <Presentation size={14} aria-hidden /> Recent lesmateriaal
          </div>
          {!l ? (
            <p className="muted">Laden…</p>
          ) : l.files.length === 0 ? (
            <div className="card-note">Nog geen lesmateriaal. Bewaar je presentaties en documenten in {l.lessons_dir}; maak per cursus een eigen map.</div>
          ) : (
            <table className="log-table">
              <tbody>
                {l.files.map((f) => (
                  <tr key={f.path}>
                    <td>
                      {f.name}
                      <div className="muted">
                        {f.folder || "Lessen"} · {f.kind} · {fileSize(f.bytes)} · {ago(f.modified)}
                      </div>
                    </td>
                    <td className="nowrap">
                      <button
                        className="btn ghost small"
                        aria-label={`${f.name} openen`}
                        onClick={() => backend.lessonsOpenFile(f.path).then(() => setFeedback(null)).catch((e) => setFeedback({ ok: false, text: errorText(e) }))}
                      >
                        Openen
                      </button>
                      {f.handout_ready && (
                        <button className="btn ghost small" disabled={busy !== null} aria-label={`Hand-out van ${f.name}`} onClick={() => handout(f)}>
                          {busy === f.path ? "Bezig…" : "Hand-out (PDF)"}
                        </button>
                      )}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
          <label className="field">
            <span>
              <QrCode size={14} aria-hidden /> QR-code voor een link (bijv. je evaluatieformulier of de cursuspagina)
            </span>
            <div className="row">
              <input aria-label="Link voor de QR-code" placeholder="https://" value={url} onChange={(e) => setUrl(e.target.value)} />
              <button className="btn ghost small" disabled={busy !== null || !url.trim()} onClick={qr}>
                {busy === "qr" ? "Bezig…" : "QR-code maken"}
              </button>
            </div>
          </label>
          {feedback && (
            <p className={feedback.ok ? "ok-text" : "error-text"} role="status">
              {feedback.text}
            </p>
          )}
        </div>
        <div className="card">
          <div className="card-label">
            <GraduationCap size={14} aria-hidden /> Lesprogramma's
          </div>
          {l && (
            <table className="log-table">
              <tbody>
                {l.tools.map((t) => (
                  <tr key={t.id}>
                    <td>{t.name}</td>
                    <td className={t.version ? "" : "muted"}>{t.version ?? "niet geïnstalleerd"}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
          <div className="card-note">
            Een hand-out is een PDF van je presentatie of document, om te mailen of te printen; je origineel blijft ongewijzigd. De
            QR-code is een SVG die je in een dia of werkboek zet en die scherp blijft op elk formaat.
          </div>
        </div>
      </div>
    </section>
  );
}

/** Luidheid leesbaar: -23.44 → "−23,4" */
const lufs = (v: number) => v.toFixed(1).replace(".", ",").replace("-", "−");

/** Speelduur leesbaar: 1865.5 → "31:05", 4000 → "1:06:40" */
function playTime(seconds: number) {
  const s = Math.round(seconds);
  const pad = (n: number) => String(n).padStart(2, "0");
  return s >= 3600 ? `${Math.floor(s / 3600)}:${pad(Math.floor((s % 3600) / 60))}:${pad(s % 60)}` : `${Math.floor(s / 60)}:${pad(s % 60)}`;
}

/** Media Edition: recente producties, "Podcast klaar" en de audio- en videoprogramma's. */
function Productions() {
  const { backend } = useApp();
  const media = usePolled(useCallback(() => backend.mediaOverview(), [backend]), 30000);
  const [feedback, setFeedback] = useState<{ ok: boolean; text: string } | null>(null);
  const [busy, setBusy] = useState<string | null>(null);
  const m = media.data;

  const podcast = async (f: MediaFile) => {
    setBusy(f.path);
    setFeedback(null);
    try {
      const r = await backend.mediaPodcast(f.path);
      setFeedback({
        ok: true,
        text: `Podcast klaar: ${r.path.split("/").pop()} (${fileSize(r.bytes)}, ${playTime(r.seconds)}) in Producties/Klaar. Luidheid ${lufs(r.loudness_before)} → ${lufs(r.loudness_after)} LUFS.`,
      });
    } catch (e) {
      setFeedback({ ok: false, text: errorText(e) });
    } finally {
      setBusy(null);
    }
  };

  return (
    <section>
      <h2 className="section-title">Jouw producties</h2>
      <div className="grid two">
        <div className="card">
          <div className="card-label">
            <Mic size={14} aria-hidden /> Recente opnames en projecten
          </div>
          {!m ? (
            <p className="muted">Laden…</p>
          ) : m.files.length === 0 ? (
            <div className="card-note">Nog geen producties. Bewaar je opnames en projecten in {m.media_dir}; maak per serie of klant een eigen map.</div>
          ) : (
            <table className="log-table">
              <tbody>
                {m.files.map((f) => (
                  <tr key={f.path}>
                    <td>
                      {f.name}
                      <div className="muted">
                        {f.folder || "Producties"} · {f.kind} · {fileSize(f.bytes)} · {ago(f.modified)}
                      </div>
                    </td>
                    <td className="nowrap">
                      <button
                        className="btn ghost small"
                        aria-label={`${f.name} openen`}
                        onClick={() => backend.mediaOpenFile(f.path).then(() => setFeedback(null)).catch((e) => setFeedback({ ok: false, text: errorText(e) }))}
                      >
                        Openen
                      </button>
                      {f.podcast_ready && (
                        <button className="btn ghost small" disabled={busy !== null} aria-label={`Podcast klaar van ${f.name}`} onClick={() => podcast(f)}>
                          {busy === f.path ? "Bezig…" : "Podcast klaar"}
                        </button>
                      )}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
          {feedback && (
            <p className={feedback.ok ? "ok-text" : "error-text"} role="status">
              {feedback.text}
            </p>
          )}
        </div>
        <div className="card">
          <div className="card-label">
            <AudioLines size={14} aria-hidden /> Audio- en videoprogramma's
          </div>
          {m && (
            <table className="log-table">
              <tbody>
                {m.tools.map((t) => (
                  <tr key={t.id}>
                    <td>{t.name}</td>
                    <td className={t.version ? "" : "muted"}>{t.version ?? "niet geïnstalleerd"}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
          <div className="card-note">
            "Podcast klaar" maakt van een opname (ook het geluid van een video) een MP3 op −16 LUFS, de luidheid die Spotify en Apple
            Podcasts aanraden: elke aflevering klinkt even hard. Je origineel blijft ongewijzigd.
          </div>
        </div>
      </div>
    </section>
  );
}

function DevWorkplace() {
  const { backend } = useApp();
  const dev = usePolled(useCallback(() => backend.devOverview(), [backend]), 30000);
  const [error, setError] = useState<string | null>(null);
  const d = dev.data;
  const hasCodium = d?.tools.some((t) => t.id === "codium" && t.version) ?? false;

  return (
    <section>
      <h2 className="section-title">Jouw werkplek</h2>
      {error && <div className="error-banner">{error}</div>}
      <div className="grid two">
        <div className="card">
          <div className="card-label">
            <FolderGit2 size={14} aria-hidden /> Projecten
          </div>
          {!d ? (
            <p className="muted">Laden…</p>
          ) : d.projects.length === 0 ? (
            <div className="card-note">Nog geen projecten. Zet of clone ze in {d.projects_dir}.</div>
          ) : (
            <table className="log-table">
              <tbody>
                {d.projects.map((p) => (
                  <tr key={p.path}>
                    <td>{p.name}</td>
                    <td className="muted">{p.branch ?? (p.changes === null ? "geen git" : "")}</td>
                    <td>
                      {p.changes === null ? null : p.changes === 0 ? (
                        <span className="badge ok">bijgewerkt</span>
                      ) : (
                        <span className="badge demo">{p.changes} gewijzigd</span>
                      )}
                    </td>
                    <td>
                      {hasCodium && (
                        <button
                          className="btn ghost small"
                          aria-label={`${p.name} openen in VSCodium`}
                          onClick={() => backend.devOpenProject(p.path).then(() => setError(null)).catch((e) => setError(errorText(e)))}
                        >
                          Openen
                        </button>
                      )}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
        </div>
        <div className="card">
          <div className="card-label">
            <Code2 size={14} aria-hidden /> Ontwikkeltools
          </div>
          {d && (
            <table className="log-table">
              <tbody>
                {d.tools.map((t) => (
                  <tr key={t.id}>
                    <td>{t.name}</td>
                    <td className={t.version ? "" : "muted"}>{t.version ?? "niet geïnstalleerd"}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
          <div className="card-label spaced">
            <Database size={14} aria-hidden /> Lokale databases
          </div>
          {d && (
            <table className="log-table">
              <tbody>
                {d.databases
                  .filter((db) => db.installed)
                  .map((db) => (
                    <tr key={db.id}>
                      <td>{db.name}</td>
                      <td>
                        {db.active ? <span className="badge ok">draait · poort {db.port}</span> : <span className="badge off">uit</span>}
                      </td>
                      <td className="muted">{db.active ? "" : <code>{db.start}</code>}</td>
                    </tr>
                  ))}
              </tbody>
            </table>
          )}
          <div className="card-note">Databases staan standaard uit, zodat ze geen geheugen gebruiken als je ze niet nodig hebt.</div>
        </div>
      </div>
      <CodeerHulp backend={backend} />
    </section>
  );
}

/** Is de gekozen AI klaar? (Ollama bereikbaar, of een sleutel/adres ingesteld.) Null: nog onbekend. */
export function useAiStatus() {
  const { backend, settings } = useApp();
  const [ollama, setOllama] = useState<CheckResult | null>(null);
  const [secrets, setSecrets] = useState<SecretStatus[] | null>(null);
  const [keyringError, setKeyringError] = useState(false);
  const [error, setError] = useState<string | null>(null);
  // B252 (klantsimulatie CORE-003): wat het modelregister echt weet (bijv. sleutel geweigerd).
  const [register, setRegister] = useState<AiRegisterEntry[]>([]);

  useEffect(() => {
    let cancelled = false;
    setOllama(null);
    setSecrets(null);
    setKeyringError(false);
    setError(null);
    withLoadDeadline(Promise.resolve().then(() => backend.checkOllama()))
      .then((result) => { if (!cancelled) setOllama(result); })
      .catch((e) => {
        if (cancelled) return;
        const message = `AI-status niet beschikbaar: ${errorText(e)}`;
        setError(message);
        setOllama({ ok: false, message, models: [] });
      });
    withLoadDeadline(Promise.resolve().then(() => backend.secretStatus()))
      .then((result) => { if (!cancelled) setSecrets(result); })
      .catch(() => { if (!cancelled) setKeyringError(true); });
    return () => { cancelled = true; };
  }, [backend]);

  // Een sleutel opgeslagen of verwijderd (waar dan ook in de app): lees de stand opnieuw, zodat de
  // statusbalk en het ARIA-paneel niet "Nog geen API-sleutel ingesteld" blijven tonen.
  useEffect(() => {
    let cancelled = false;
    const loadRegister = () => {
      Promise.resolve()
        .then(() => backend.aiRegisterOverview())
        .then((r) => { if (!cancelled) setRegister(r); })
        .catch(() => undefined);
    };
    const reload = () => {
      withLoadDeadline(Promise.resolve().then(() => backend.secretStatus()))
        .then((result) => { if (!cancelled) { setSecrets(result); setKeyringError(false); } })
        .catch(() => { if (!cancelled) setKeyringError(true); });
      loadRegister();
    };
    loadRegister();
    // Ook na "Verbinding testen" (geen sleutelwijziging) moet de balk de uitkomst kennen.
    const timer = window.setInterval(loadRegister, 15000);
    window.addEventListener(SECRETS_CHANGED, reload);
    return () => { cancelled = true; window.clearInterval(timer); window.removeEventListener(SECRETS_CHANGED, reload); };
  }, [backend]);

  const provider = settings?.ai_provider ?? "ollama";
  const keyStored = (name: string) => secrets?.find((s) => s.name === name)?.stored ?? false;
  const known = provider === "ollama" ? ollama !== null : secrets !== null || keyringError;
  // Een sleutel die de dienst geweigerd heeft (of een dienst die de gebruiker uitzette) is niet "klaar".
  const refused = provider === "ollama" ? undefined : register.find((e) => e.provider === provider && (e.status === "AUTH_FAILED" || e.status === "DISABLED"));
  const aiReady =
    !refused &&
    (provider === "ollama" ? ollama?.ok ?? false : provider === "compatibel" ? (settings?.ai_compat_url ?? "") !== "" : keyStored(aiProvider(provider)?.secret ?? ""));
  const aiNote =
    provider === "ollama"
      ? ollama?.message ?? "Controleren…"
      : keyringError
        ? "Systeem-keyring niet bereikbaar"
        : refused
          ? refused.status === "AUTH_FAILED"
            ? "Sleutel geweigerd door de AI-dienst: vul een geldige sleutel in bij Instellingen → AI"
            : "Deze AI-dienst heb je uitgezet"
          : aiReady
          ? provider === "compatibel"
            ? "Eigen AI-adres ingesteld"
            : "API-sleutel staat in de keyring"
          : "Nog geen API-sleutel ingesteld";
  const supabaseReady = (settings?.supabase_url ?? "") !== "" && keyStored("supabase_anon_key");
  return { provider, aiReady: known ? aiReady : null, aiNote, supabaseReady, error };
}

/** Systeemstatus, briefing van de CEO-agent en goedkeuringen (professionele modus). */
export function SystemSection() {
  const { backend, settings, stop, navigate, pendingApprovals } = useApp();
  const ai = useAiStatus();
  const runtime = usePolled(useCallback(() => backend.runtimeStatus(), [backend]));
  const briefing = usePolled(useCallback(() => backend.latestBriefing(), [backend]), 30000);
  if (!settings) return null;
  const rt = runtime.error ? { value: "Niet beschikbaar", note: runtime.error, tone: "warn" as Tone } : runtimeCard(runtime.data);

  return (
    <>
      {ai.error && <div className="error-banner">{ai.error}</div>}
      <section>
        <h2 className="section-title">Systeemstatus</h2>
        <div className="grid four">
          <StatusCard icon={Cpu} title="AI-aanbieder" value={aiProvider(ai.provider)?.label ?? ai.provider} note={ai.aiNote} tone={ai.aiReady ? "ok" : "warn"} />
          <StatusCard
            icon={Database}
            title="Database (Supabase)"
            value={ai.supabaseReady ? "Ingesteld" : "Niet gekoppeld"}
            note={ai.supabaseReady ? "Test de verbinding bij Instellingen" : "Koppel je project bij Instellingen"}
            tone={ai.supabaseReady ? "ok" : "off"}
          />
          <StatusCard icon={Server} title="Agent-runtime" value={rt.value} note={rt.note} tone={rt.tone} />
          <StatusCard
            icon={OctagonX}
            title="Noodstop"
            value={stop?.active ? "Actief" : "Uit"}
            note={stop?.active ? "Alle agents gepauzeerd" : "Agents mogen werken"}
            tone={stop?.active ? "danger" : "ok"}
          />
        </div>
      </section>

      <section className="grid two">
        <div className="card briefing">
          <div className="card-label">
            <Sparkles size={14} aria-hidden /> Briefing van de CEO-agent
          </div>
          {briefing.data ? (
            <>
              <p className="briefing-text">{briefing.data.text}</p>
              <div className="card-note">
                {formatDateTime(briefing.data.created_at)} ·{" "}
                {briefing.data.source === "sjabloon" ? "vaste tekst (geen AI beschikbaar)" : `geschreven met ${briefing.data.source.replace("ai:", "")}`}
              </div>
            </>
          ) : (
            <p className="muted">Nog geen briefing. De CEO-agent maakt er elke dag één zodra de agent-runtime draait.</p>
          )}
        </div>
        <button className="card card-button" onClick={() => navigate("approvals")}>
          <div className="card-label">Wacht op jouw goedkeuring</div>
          <div className="kpi">{pendingApprovals ?? "–"}</div>
          <div className="card-note">Bekijk goedkeuringen →</div>
        </button>
      </section>
    </>
  );
}

/** Het deel per editie: winkelcijfers, content, week, studio, lessen of producties (echte gegevens of duidelijk gemarkeerde voorbeelden). */
export function EditionSection() {
  const { backend, settings, edition } = useApp();
  const shop = usePolled(useCallback(() => backend.shopifySummary(), [backend]), 30000);
  if (!settings) return null;
  const realShop = settings.shopify_shop && shop.data?.last_sync ? shop.data : null;
  const k = demoKpis;
  const adPct = budgetPercent(k.adSpendToday, k.adBudgetToday);

  return (
    <>
      {edition?.id === "creators" ? (
        <ContentToday />
      ) : edition?.id === "developer" ? (
        <DevWorkplace />
      ) : edition?.id === "marketing" ? (
        <Campaigns />
      ) : edition?.id === "business" ? (
        <Week />
      ) : edition?.id === "design" ? (
        <>
          <Studio />
          <Week />
        </>
      ) : edition?.id === "education" ? (
        <>
          <Lessons />
          <Research />
          <Week />
        </>
      ) : edition?.id === "media" ? (
        <>
          <Productions />
          <Week />
        </>
      ) : (
        <section>
          <h2 className="section-title">
            Bedrijf vandaag{" "}
            {realShop ? (
              <span className="badge ok">Echte winkelcijfers</span>
            ) : (
              settings.demo_mode && <span className="badge demo">Voorbeeldcijfers</span>
            )}
          </h2>
          {realShop ? (
            <ShopToday s={realShop} />
          ) : settings.demo_mode ? (
            <div className="grid two">
              <div className="card">
                <div className="card-label">Omzet vandaag</div>
                <div className="kpi">{formatEuro(k.revenueToday)}</div>
                <Bars values={k.revenueLast7Days} labels={DAYS} format={formatEuro} />
              </div>
              <div className="card">
                <div className="card-label">Bestellingen vandaag</div>
                <div className="kpi">{k.ordersToday}</div>
                <div className="card-label spaced">Advertentie-uitgaven</div>
                <div className="kpi small">
                  {formatEuro(k.adSpendToday)} <span className="muted">van {formatEuro(k.adBudgetToday)}</span>
                </div>
                <div className="progress" role="progressbar" aria-valuenow={adPct} aria-valuemin={0} aria-valuemax={100}>
                  <div className={`progress-fill${adPct >= 80 ? " warn" : ""}`} style={{ width: `${adPct}%` }} />
                </div>
                <div className="card-note">{adPct}% van het dagbudget gebruikt</div>
              </div>
            </div>
          ) : (
            <div className="card empty">
              {settings.shopify_shop
                ? "Je winkel is gekoppeld, maar de gegevens zijn nog niet gelezen. Kijk bij Webshop."
                : "Er is nog geen webshop gekoppeld. Koppel je Shopify-winkel bij Instellingen, of zet de demo-modus aan om voorbeeldcijfers te zien."}
            </div>
          )}
        </section>
      )}
      <Recommended />
    </>
  );
}

export { DashboardBrowser };
export { Home as Dashboard } from "./Home";

