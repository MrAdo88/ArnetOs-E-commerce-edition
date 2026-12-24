import { Fragment, useCallback, useEffect, useRef, useState } from "react";
import { Cpu, Download, Gauge, Trash2 } from "lucide-react";
import { useApp } from "../App";
import { Uitleg } from "../components/Uitleg";
import { Fold } from "../components/Fold";
import { errorText } from "../lib/api";
import { AI_PROVIDERS, ARNET_LLM_FIT_LABEL, formatLlmMetrics } from "../lib/rules";
import { centsToInput, parseEuroInput, formatCents } from "../lib/format";
import { parseFxRatePpm } from "../lib/finopsFx";
import type { AiConnectOverview, AiModelUsage, EigenModel, ArnetLlmCatalogEntry, ArnetLlmCatalogProgress, ArnetLlmModel, ArnetLlmRuntimeInfo, ArnetLlmPlan, ArnetLlmPreview, Benchmark, PullProgress, SecretStatus, FinopsPolicy, FinopsReservation, PublicPriceReference, FinopsReconcileCandidate, FinopsAccountCostSnapshot, FinopsAuditReport, ToolLatency, ToolEntry } from "../lib/types";
import { McpCard } from "./SettingsPage";
import { BrandIcon } from "../components/BrandIcon";
import { ResourceMonitor } from "../components/ResourceMonitor";
import { MoreInfo } from "../components/MoreInfo";

// AI Connect (B72, docs/AI-CONNECT.md): kies je AI, zie wat het kost, beheer gratis lokale modellen
// (Ollama) en laat de Claude-app met ARNET werken (MCP). Niets schakelt vanzelf over naar betaald.

type Note = { ok: boolean; text: string } | null;

const gb = (mb: number) => `${(mb / 1024).toFixed(1).replace(".", ",")} GB`;
/** Familie van een Ollama-model, voor de koppen in de lijst (B221). */
export function family(name: string): string {
  const n = name.toLowerCase();
  if (n.startsWith("qwen")) return "Qwen (Alibaba)";
  if (n.startsWith("llama")) return "Llama (Meta)";
  if (n.startsWith("gemma")) return "Gemma (Google)";
  if (n.startsWith("mistral")) return "Mistral";
  if (n.startsWith("deepseek")) return "DeepSeek";
  if (n.startsWith("phi")) return "Phi (Microsoft)";
  return "Overig";
}

const FIT: Record<string, string> = { aanrader: "Aanrader voor deze computer", past: "Past", zwaar: "Zwaar (traag)", te_groot: "Te groot voor deze computer" };
const MODE: Record<string, string> = { gratis: "Gratis (op deze computer)", gemengd: "Gemengd: deels betaald", betaald: "Betaald (per gebruik)" };

function groupPaid(paid: { agent: string; provider: string; role: string }[]): [string, string, string[]][] {
  const groups = new Map<string, [string, string, string[]]>();
  for (const p of paid) {
    const key = `${p.provider}|${p.role}`;
    const label = `${AI_PROVIDERS.find((x) => x.id === p.provider)?.label ?? p.provider} (${p.role})`;
    if (!groups.has(key)) groups.set(key, [key, label, []]);
    groups.get(key)![2].push(p.agent);
  }
  return [...groups.values()];
}

function Billing({ o }: { o: AiConnectOverview }) {
  const b = o.billing;
  return (
    <section className={`card stack${b.mode === "gratis" ? "" : " warning"}`} role="region" aria-label="Kostenmodus">
      <h2 className="section-title">
        <Cpu size={18} aria-hidden /> Kostenmodus: {MODE[b.mode]}
      </h2>
      <p>{b.explanation}</p>
      {b.paid.length > 0 && (
        // Gegroepeerd per aanbieder en rol (B191): één regel in plaats van twintig bijna gelijke.
        <ul>
          {groupPaid(b.paid).map(([key, label, agents]) => (
            <li key={key}>
              <strong>{label}</strong>
              {agents.length > 1 ? ` · ${agents.length} agents` : ""}: {agents.join(", ")}
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}

function Providers() {
  const { backend, settings, navigate } = useApp();
  const [secrets, setSecrets] = useState<SecretStatus[]>([]);
  useEffect(() => {
    backend.secretStatus().then(setSecrets).catch(() => setSecrets([]));
  }, [backend]);
  const stored = (n: string | null) => !!n && secrets.some((s) => s.name === n && s.stored);
  return (
    <section className="card stack" role="region" aria-label="Aanbieders">
      <h2 className="section-title">Aanbieders</h2>
      <table className="log-table">
        <tbody>
          {AI_PROVIDERS.map((p) => (
            <tr key={p.id}>
              <td>
                <span className="brand-title"><BrandIcon name={p.id} size={18} /><strong>{p.label}</strong></span>
                {settings?.ai_provider === p.id && <span className="badge ok"> standaard</span>}
                <div className="muted">{p.note}</div>
              </td>
              <td className="nowrap">{!p.external ? "Op deze computer" : p.secret && stored(p.secret) ? "Sleutel ingesteld" : p.keyRequired ? "Geen sleutel" : "Eigen adres"}</td>
            </tr>
          ))}
          <tr>
            <td>
              <strong>ChatGPT- of Claude-abonnement</strong>
              <div className="muted">
                Een abonnement geeft andere programma's geen toegang tot het AI-model; ARNET kan er dus geen tekst mee laten schrijven. Wel kan de Claude-app (met je
                abonnement) ARNET bedienen via de AI-koppeling hieronder. ChatGPT kan dat alleen via een online adres (nog niet aan).
              </div>
            </td>
            <td className="nowrap">Via AI-koppeling</td>
          </tr>
        </tbody>
      </table>
      <button className="btn ghost" onClick={() => navigate("settings", "ai-aanbieder")}>
        Standaard-AI en sleutels kiezen bij Instellingen
      </button>
    </section>
  );
}

/**
 * B221: dezelfde Ollama-kaart (installeren, modellen voor deze computer downloaden met voortgang) ook in
 * Instellingen → AI & Agents, zodat je op een verse installatie niet vastloopt op "Ollama is niet bereikbaar"
 * of "nog geen model gedownload". `onModels` hoort als het aantal geïnstalleerde modellen verandert.
 */
export function OllamaSetup({ onModels }: { onModels?: () => void }) {
  const { backend } = useApp();
  const [o, setO] = useState<AiConnectOverview | null>(null);
  const [failed, setFailed] = useState(false);
  const count = useRef<number | null>(null);
  const tell = useRef(onModels);
  tell.current = onModels;
  const reload = useCallback(() => {
    backend
      .aiconnectOverview()
      .then((x) => {
        setO(x);
        setFailed(false);
        const n = x.ollama.models.length;
        if (count.current !== null && count.current !== n) tell.current?.();
        count.current = n;
      })
      .catch(() => setFailed(true));
  }, [backend]);
  useEffect(() => reload(), [reload]);
  if (failed) return <p className="error-text">De stand van Ollama kon niet gelezen worden.</p>;
  return o ? <Ollama o={o} reload={reload} /> : <p className="muted">Ollama controleren…</p>;
}

function Ollama({ o, reload }: { o: AiConnectOverview; reload: () => void }) {
  const { backend } = useApp();
  const [pulls, setPulls] = useState<PullProgress[]>([]);
  const [confirm, setConfirm] = useState<string | null>(null);
  const [bench, setBench] = useState<Benchmark | null>(null);
  const [busy, setBusy] = useState<string | null>(null);
  const [note, setNote] = useState<Note>(null);
  const active = pulls.some((p) => !p.done);
  useEffect(() => {
    backend.ollamaPullProgress().then(setPulls).catch(() => setPulls([]));
  }, [backend]);
  useEffect(() => {
    if (!active) return;
    const t = setInterval(() => {
      backend
        .ollamaPullProgress()
        .then((p) => {
          setPulls(p);
          if (p.every((x) => x.done)) reload();
        })
        .catch(() => undefined);
    }, 1000);
    return () => clearInterval(t);
  }, [active, backend, reload]);
  const run = async (key: string, f: () => Promise<string | void>) => {
    setBusy(key);
    setNote(null);
    try {
      const m = await f();
      if (m) setNote({ ok: true, text: m });
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    } finally {
      setBusy(null);
    }
  };
  const hw = o.hardware;
  const best = o.recommendations.find((r) => r.fit === "aanrader") ?? null;
  const bestPull = best ? pulls.find((x) => x.name === best.name && !x.done) : undefined;
  const gpu = hw.gpus.map((g) => `${g.name}${g.vram_mb ? ` (${gb(g.vram_mb)})` : ""}`).join(", ");
  return (
    <section className="card stack" role="region" aria-label="Ollama">
      <h2 className="section-title">Gratis AI op deze computer (Ollama)</h2>
      <p className="muted">
        Geen AI-rekening, je gegevens blijven op je computer. Het kost wel schijfruimte, stroom en geheugen.
        <Uitleg term="een model">Het "brein" dat de AI gebruikt: een groot bestand dat je één keer downloadt. Groter is slimmer maar trager; ARNET raadt er hieronder één aan dat goed past bij jouw computer.</Uitleg>
      </p>
      {/* B221: eerst de computercheck en één aanbevolen model met één knop; de hele lijst staat eronder. */}
      <div className="ac-note stack" role="region" aria-label="Computercheck">
        <b>Computercheck</b>
        <span>
          Werkgeheugen {hw.ram_mb ? gb(hw.ram_mb) : "onbekend"} · videokaart {gpu || "geen of onbekend"} · vrije schijf{" "}
          {hw.free_disk_mb ? gb(hw.free_disk_mb) : "onbekend"}
        </span>
        {o.speed_note && (
          <span className="warn-text" role="note" aria-label="Verwachte snelheid">
            {o.speed_note}
          </span>
        )}
        {best ? (
          <>
            <span>
              Aanbevolen voor deze computer: <b>{best.name}</b> — {best.description} (± {gb(best.approx_mb)} download)
            </span>
            {best.installed ? (
              <span className="badge ok">Aanbevolen model is geïnstalleerd</span>
            ) : !o.ollama.running ? (
              <span className="muted">Installeer eerst Ollama hieronder; daarna zet je dit model er met één klik op.</span>
            ) : (
              <div className="row">
                <button
                  className="btn primary"
                  disabled={busy !== null || !!bestPull}
                  onClick={() =>
                    void run(`p${best.name}`, async () => {
                      await backend.ollamaPull(best.name);
                      setPulls(await backend.ollamaPullProgress());
                      reload();
                    })
                  }
                >
                  <Download size={16} aria-hidden /> Aanbevolen model installeren (± {gb(best.approx_mb)})
                </button>
                {bestPull && !bestPull.done && (
                  <span className="muted" role="status">
                    {bestPull.status}
                    {bestPull.total > 0 ? ` · ${Math.round((bestPull.completed / bestPull.total) * 100)}%` : ""}
                  </span>
                )}
              </div>
            )}
          </>
        ) : (
          <span>
            Deze computer heeft weinig geheugen voor een lokale AI. Een klein model kan wel (zie hieronder), maar een AI met je eigen sleutel (bijv.
            OpenAI) werkt dan sneller.
          </span>
        )}
      </div>
      {!o.ollama.running ? (
        <div className="stack">
          <p className="error-text" role="status">
            {o.ollama.message}
          </p>
          <div className="row">
            <button className="btn primary" onClick={() => void backend.ollamaOpenDownload()}>
              Ollama installeren (officiële site)
            </button>
            <button className="btn ghost" onClick={reload}>
              Opnieuw controleren
            </button>
          </div>
        </div>
      ) : (
        <>
          <p className="ok-text">
            {o.ollama.message}
            {o.ollama.version ? ` · versie ${o.ollama.version}` : ""}
          </p>
          {o.ollama.models.length > 0 && (
            <table className="log-table" aria-label="Geïnstalleerde modellen">
              <tbody>
                {o.ollama.models.map((m) => (
                  <tr key={m.name}>
                    <td>
                      <strong>{m.name}</strong>
                      <div className="muted">
                        {gb(m.size_mb)}
                        {m.parameters ? ` · ${m.parameters}` : ""}
                        {o.ollama.loaded.some((l) => l.name === m.name) ? " · nu geladen" : ""}
                      </div>
                    </td>
                    <td className="nowrap">
                      <button className="btn ghost small" aria-label={`Snelheidstest ${m.name}`} disabled={busy !== null} onClick={() => void run(`b${m.name}`, async () => setBench(await backend.ollamaBenchmark(m.name)))}>
                        <Gauge size={14} aria-hidden /> {busy === `b${m.name}` ? "Testen…" : "Snelheidstest"}
                      </button>
                      {o.ollama.loaded.some((l) => l.name === m.name) && (
                        <button className="btn ghost small" disabled={busy !== null} onClick={() => void run(`u${m.name}`, async () => (await backend.ollamaUnload(m.name), reload(), "Geheugen vrijgemaakt"))}>
                          Geheugen vrijmaken
                        </button>
                      )}
                      <button className="btn ghost small" aria-label={`Verwijder ${m.name}`} disabled={busy !== null} onClick={() => void run(`d${m.name}`, async () => (await backend.ollamaDelete(m.name), reload(), `${m.name} verwijderd`))}>
                        <Trash2 size={14} aria-hidden />
                      </button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
          {bench && (
            <p className="muted" role="status">
              {bench.model}: {String(bench.tokens_per_second).replace(".", ",")} woorden per seconde (laden {String(bench.load_seconds).replace(".", ",")} s). Antwoord: "{bench.answer}"
            </p>
          )}
          <details className="mk-adv" open={!best || undefined}>
          <summary>Andere modellen voor deze computer ({o.recommendations.length})</summary>
          <table className="log-table" aria-label="Aanbevolen modellen">
            <tbody>
              {o.recommendations.map((r, i) => {
                const p = pulls.find((x) => x.name === r.name);
                // B221: per familie een kop (Qwen, Llama, Gemma, Mistral, DeepSeek, Phi).
                const fam = family(r.name);
                const head = i === 0 || family(o.recommendations[i - 1].name) !== fam;
                return (
                  <Fragment key={r.name}>
                  {head && (
                    <tr className="fam-row">
                      <th colSpan={2} scope="colgroup">
                        {fam}
                      </th>
                    </tr>
                  )}
                  <tr>
                    <td>
                      <strong>{r.name}</strong> <span className={`badge ${r.fit === "aanrader" ? "ok" : r.fit === "te_groot" ? "off" : ""}`}>{FIT[r.fit]}</span>
                      <div className="muted">
                        {r.description} · ± {gb(r.approx_mb)} download, ± {gb(r.needs_mb)} geheugen
                      </div>
                      {p && !p.done && (
                        <div className="muted" role="status">
                          {p.status}
                          {p.total > 0 ? ` · ${Math.round((p.completed / p.total) * 100)}%` : ""}
                        </div>
                      )}
                      {p?.error && <div className="error-text">{p.error}</div>}
                    </td>
                    <td className="nowrap">
                      {r.installed ? (
                        <span className="badge ok">Geïnstalleerd</span>
                      ) : confirm === r.name ? (
                        <button
                          className="btn primary small"
                          onClick={() =>
                            void run(`p${r.name}`, async () => {
                              setConfirm(null);
                              await backend.ollamaPull(r.name);
                              setPulls(await backend.ollamaPullProgress());
                              reload();
                            })
                          }
                        >
                          Ja, ± {gb(r.approx_mb)} downloaden
                        </button>
                      ) : (
                        <button className="btn ghost small" aria-label={`Download ${r.name}`} disabled={r.fit === "te_groot" || !!(p && !p.done)} onClick={() => setConfirm(r.name)}>
                          <Download size={14} aria-hidden /> Downloaden
                        </button>
                      )}
                    </td>
                  </tr>
                  </Fragment>
                );
              })}
            </tbody>
          </table>
          </details>
        </>
      )}
      {note && (
        <p className={note.ok ? "ok-text" : "error-text"} role="status">
          {note.text}
        </p>
      )}
      {o.dunky && o.ollama.running && <Dunky o={o} model={o.dunky} reload={reload} />}
    </section>
  );
}

/**
 * B346: ARNET's eigen model (Dunky, proefversie) toevoegen uit een gedownload bestand. De kern controleert het
 * controlegetal voordat er iets naar Ollama gaat. Geen rol Klein meer (B360): in de ARIA-proef verzon Dunky acties.
 */
function Dunky({ o, model, reload }: { o: AiConnectOverview; model: EigenModel; reload: () => void }) {
  const { backend } = useApp();
  const [busy, setBusy] = useState(false);
  const [note, setNote] = useState<Note>(null);
  const installed = o.ollama.models.some((m) => m.name === model.naam);
  const add = async () => {
    setBusy(true);
    setNote(null);
    try {
      const naam = await backend.dunkyToevoegen();
      if (naam) {
        setNote({ ok: true, text: `${naam} staat nu op deze computer.` });
        reload();
      }
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };
  return (
    <div className="ac-note stack" role="region" aria-label="Dunky (proefversie)">
      <b>Dunky (proefversie): ARNET's eigen model</b>
      <span>{model.uitleg}</span>
      <span className="warn-text" role="note" aria-label="Nog niet voor dagelijks werk">
        Nog niet voor dagelijks werk: in een proef met ARIA gaf Dunky verwarrende antwoorden en beweerde het soms iets te hebben gedaan wat niet
        gebeurd was. ARNET kiest Dunky daarom nooit zelf. Wil je het proberen, kies het dan zelf als model bij een agent en lees alles na.
      </span>
      <span className="muted">
        Je hebt het Dunky-bestand van ARNET nodig: {model.bestand} (± {(model.bytes / 1e9).toFixed(1).replace(".", ",")} GB). Download het van de
        releasepagina: <span className="mono">{model.download}</span>.
        ARNET controleert het controlegetal voordat het wordt toegevoegd, en geeft het bestand alleen aan je eigen Ollama (niet aan ARNET
        of een AI-dienst). Daarna mag het gedownloade bestand weg; Ollama heeft dan zijn eigen kopie.
      </span>
      {installed ? (
        <span className="badge ok">{model.naam} staat op deze computer</span>
      ) : (
        <>
          <div className="row">
            <button className="btn primary" disabled={busy} onClick={() => void add()}>
              {busy ? "Bezig met controleren en toevoegen…" : "Dunky-bestand kiezen en toevoegen"}
            </button>
          </div>
        </>
      )}
      {note && (
        <p className={note.ok ? "ok-text" : "error-text"} role="status">
          {note.text}
        </p>
      )}
    </div>
  );
}

/** Activiteitencentrum: wat AI-koppelingen, de browser en de AI-modellen recent deden (uit het logboek). */
/** B148 (AUIC fase 2): verbruik per model uit de eigen boekhouding van ARNET. */
const SOURCE_LABEL: Record<ToolEntry["source"], string> = { agents: "Agents", ai_koppeling: "AI-koppeling", connector: "Koppeling", aria: "ARIA" };

/** B234: één register van al het gereedschap: wat er is, wat het mag en wat het riskeert. */
export function ToolRegistry() {
  const { backend } = useApp();
  const [rows, setRows] = useState<ToolEntry[] | null>(null);
  const [failed, setFailed] = useState(false);
  useEffect(() => {
    let active = true;
    setFailed(false);
    backend
      .toolRegistry()
      .then((list) => {
        if (active) setRows(list);
      })
      .catch(() => {
        if (active) {
          setRows(null);
          setFailed(true);
        }
      });
    return () => {
      active = false;
    };
  }, [backend]);
  if (failed) return <p className="muted">Het gereedschap kon niet gelezen worden.</p>;
  if (rows === null) return <p className="muted">Gereedschap laden…</p>;
  return (
    <section className="stack" role="region" aria-label="Register van al het gereedschap">
      <p className="muted">
        {rows.length} gereedschappen. Alles wat iets buiten ARNET verandert, wordt nooit twee keer uitgevoerd en vraagt standaard jouw goedkeuring.
      </p>
      <table className="log-table">
        <thead>
          <tr>
            <th>Gereedschap</th>
            <th>Voor</th>
            <th>Risico</th>
            <th>Recht</th>
            <th>Nu</th>
          </tr>
        </thead>
        <tbody>
          {rows.map((r) => (
            <tr key={r.id} title={`${r.description}\nControle: ${r.verification}`}>
              <td>
                {r.name}
                {r.external_write && <small className="muted"> · verandert iets buiten ARNET</small>}
              </td>
              <td>{SOURCE_LABEL[r.source]}</td>
              <td>{r.risk}</td>
              <td>{r.permission}</td>
              <td>{r.available ? "beschikbaar" : "uit"}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </section>
  );
}

/** B230: hoe snel elk gereedschap echt is (gemeten bij elke uitvoering). */
export function ToolSpeed() {
  const { backend } = useApp();
  const [rows, setRows] = useState<ToolLatency[] | null>(null);
  useEffect(() => {
    backend.toolLatency().then(setRows).catch(() => setRows(null));
  }, [backend]);
  const sec = (ms: number) => (ms < 1000 ? `${ms} ms` : `${(ms / 1000).toLocaleString("nl-NL", { maximumFractionDigits: 1 })} s`);
  return (
    <section className="card stack" role="region" aria-label="Snelheid van gereedschap">
      <h2 className="section-title">Snelheid van gereedschap</h2>
      {rows === null ? (
        <p className="muted">De metingen konden niet gelezen worden.</p>
      ) : rows.length === 0 ? (
        <p className="muted">Nog niets gemeten. Zodra agents gereedschap gebruiken, zie je hier hoe snel dat echt is.</p>
      ) : (
        <table className="log-table">
          <thead>
            <tr>
              <th>Gereedschap</th>
              <th>Keer</th>
              <th>Meestal (P50)</th>
              <th>Traag (P95)</th>
              <th>Mislukt</th>
            </tr>
          </thead>
          <tbody>
            {rows.map((r) => (
              <tr key={r.tool}>
                <td>{r.tool}</td>
                <td>{r.count}</td>
                <td>{sec(r.p50_ms)}</td>
                <td>{sec(r.p95_ms)}</td>
                <td>{r.failed}</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </section>
  );
}

const SPEECH_STEP_LABELS: Record<string, string> = {
  "spraak.luisteren": "Spraakherkenning (luisteren)",
  "spraak.voorlezen": "Stem (voorlezen)",
  "spraak.voorlezen_stream": "Stem (live stream)",
  "spraak.keten": "Volledige spraakbeurt",
};

/** B433 (Harness 2.0): echte duur van de spraakketen, bewaard in de kern (P50/P95). */
export function SpeechSpeed() {
  const { backend } = useApp();
  const [rows, setRows] = useState<ToolLatency[] | null>(null);
  useEffect(() => {
    backend.speechLatency().then(setRows).catch(() => setRows(null));
  }, [backend]);
  const sec = (ms: number) => (ms < 1000 ? `${ms} ms` : `${(ms / 1000).toLocaleString("nl-NL", { maximumFractionDigits: 1 })} s`);
  return (
    <section className="card stack" role="region" aria-label="Snelheid van de spraakketen">
      <h2 className="section-title">Snelheid van de spraakketen</h2>
      {rows === null ? (
        <p className="muted">De spraakmetingen konden niet gelezen worden.</p>
      ) : rows.length === 0 ? (
        <p className="muted">Nog niets gemeten. Zodra je met spraak werkt, bewaart ARNET hier de echte duur per stap (nooit wat je zei).</p>
      ) : (
        <table className="log-table">
          <thead>
            <tr>
              <th>Spraakstap</th>
              <th>Keer</th>
              <th>Meestal (P50)</th>
              <th>Traag (P95)</th>
              <th>Mislukt</th>
            </tr>
          </thead>
          <tbody>
            {rows.map((r) => (
              <tr key={r.tool}>
                <td>{SPEECH_STEP_LABELS[r.tool] ?? r.tool}</td>
                <td>{r.count}</td>
                <td>{sec(r.p50_ms)}</td>
                <td>{sec(r.p95_ms)}</td>
                <td>{r.failed}</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </section>
  );
}

function ModelUsage() {
  const { backend } = useApp();
  const [periode, setPeriode] = useState<"vandaag" | "maand">("maand");
  const [rows, setRows] = useState<AiModelUsage[] | null>(null);
  useEffect(() => {
    backend.aiUsageByModel(periode).then(setRows).catch(() => setRows(null));
  }, [backend, periode]);
  const nf = new Intl.NumberFormat("nl-NL");
  const kosten = (r: AiModelUsage) => (r.kosten_millicents === null ? `onbekend (${r.onbekende_kosten}× zonder prijs)` : r.kosten_millicents === 0 ? "gratis" : formatCents(Math.round(r.kosten_millicents / 1000)));
  const snelheid = (ms?: number | null) => (ms == null || ms <= 0 ? "–" : ms < 1000 ? `${ms} ms` : `${(ms / 1000).toLocaleString("nl-NL", { maximumFractionDigits: 1 })} s`);
  return (
    <section className="card stack" role="region" aria-label="Verbruik per model">
      <h2 className="section-title">Verbruik per model</h2>
      <div className="row wrap">
        {(["vandaag", "maand"] as const).map((p) => (
          <button key={p} className={`btn small ${periode === p ? "" : "ghost"}`} aria-pressed={periode === p} onClick={() => setPeriode(p)}>
            {p === "vandaag" ? "Vandaag" : "Deze maand"}
          </button>
        ))}
      </div>
      {rows === null ? (
        <p className="muted">Het verbruik kon niet gelezen worden.</p>
      ) : rows.length === 0 ? (
        <p className="muted">Nog geen AI-gebruik in deze periode.</p>
      ) : (
        <table className="log-table">
          <thead>
            <tr>
              <th>Model</th>
              <th>Aanroepen</th>
              <th>Tokens (in + uit)</th>
              <th>Gem. per aanroep</th>
              <th>Agents</th>
              <th>Snelheid (P50)</th>
              <th>Kosten</th>
            </tr>
          </thead>
          <tbody>
            {rows.map((r) => (
              <tr key={`${r.provider}/${r.model}`}>
                <td>
                  <strong>{r.model}</strong> <span className="muted">· {r.provider}</span>
                </td>
                <td>{nf.format(r.aanroepen)}</td>
                <td>
                  {nf.format(r.input_tokens)} + {nf.format(r.output_tokens)}
                </td>
                <td>{nf.format(r.gemiddeld_tokens)}</td>
                <td>{r.agents}</td>
                <td>{snelheid(r.p50_ms)}</td>
                <td>{kosten(r)}</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </section>
  );
}

function Activity() {
  const { backend } = useApp();
  const [items, setItems] = useState<{ time: string; actor: string; action: string; detail: string }[]>([]);
  useEffect(() => {
    backend
      .readLog(300)
      .then((l) => setItems(l.filter((e) => e.actor.startsWith("AI-koppeling") || /browser|AI-model|AI-koppeling|Pagina gelezen|Werkstroom gestart/i.test(e.action)).slice(0, 25)))
      .catch(() => setItems([]));
  }, [backend]);
  return (
    <section className="card stack" role="region" aria-label="Activiteit">
      <h2 className="section-title">Activiteit van AI-koppelingen en browser</h2>
      {items.length === 0 ? (
        <p className="muted">Nog niets. Alles wat een assistent, de browser of een agent hier doet, verschijnt hier en in het Actielogboek.</p>
      ) : (
        <table className="log-table">
          <tbody>
            {items.map((e, i) => (
              <tr key={i}>
                <td className="nowrap">{e.time.replace("T", " ").slice(0, 16)}</td>
                <td>
                  <strong>{e.action}</strong> <span className="muted">· {e.actor}</span>
                  <div className="muted">{e.detail}</div>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </section>
  );
}


/** Offline GGUF library; importing always requires an explicit native picker. */
function ArnetLlmLibrary() {
  const { backend } = useApp();
  const [models, setModels] = useState<ArnetLlmModel[]>([]);
  const [plan, setPlan] = useState<ArnetLlmPlan | null>(null);
  const [selected, setSelected] = useState("");
  const [prompt, setPrompt] = useState("Explain in one sentence what local AI means.");
  const [answer, setAnswer] = useState<ArnetLlmPreview | null>(null);
  const [testing, setTesting] = useState(false);
  const [runtime, setRuntime] = useState<ArnetLlmRuntimeInfo | null>(null);
  const [runtimeAccepted, setRuntimeAccepted] = useState(false);
  const [installBusy, setInstallBusy] = useState(false);
  useEffect(() => {
    void backend.arnetLlmRuntimeStatus().then(setRuntime)
      .catch((e) => setNote({ ok:false, text:errorText(e) }));
  }, [backend]);
  const [sha, setSha] = useState("");
  const [licensed, setLicensed] = useState(false);
  const [loading, setLoading] = useState(false);
  const [note, setNote] = useState<Note>(null);
  const refresh = useCallback(() => {
    void backend.arnetLlmModels().then(setModels)
      .catch((e) => setNote({ ok: false, text: errorText(e) }));
  }, [backend]);
  useEffect(refresh, [refresh]);
  useEffect(() => {
    void backend.arnetLlmPlan().then(setPlan).catch((e) => setNote({ok:false,text:errorText(e)}));
  }, [backend]);
  const importFile = async () => {
    setLoading(true);
    setNote(null);
    try {
      const imported = await backend.arnetLlmImport(sha.trim(), licensed);
      if (imported) {
        // The imported model is not ready for selection until both the library
        // and hardware-aware planner have refreshed. Do not announce success early.
        const [updatedModels, updatedPlan] = await Promise.all([
          backend.arnetLlmModels(),
          backend.arnetLlmPlan(),
        ]);
        setModels(updatedModels);
        setPlan(updatedPlan);
        setSha("");
        setLicensed(false);
        setNote({ ok: true, text: imported.name + " gecontroleerd en lokaal geïmporteerd" });
      }
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    } finally {
      setLoading(false);
    }
  };
  const chosen = plan?.models.find((m) => m.name === selected);
  const testModel = async () => {
    if (!selected || !chosen?.can_preview || !prompt.trim()) return;
    setTesting(true);setAnswer(null);setNote(null);
    try {
      const result = await backend.arnetLlmPreview(selected, prompt);
      setAnswer(result);
    } catch(e) { setNote({ok:false,text:errorText(e)}); }
    finally { setTesting(false); }
  };
  return (
    <section className="card stack" role="region" aria-label="ARNET LLM">
      <h2 className="section-title"><Cpu size={18} aria-hidden /> ARNET LLM — lokale GGUF-modellen</h2>
      <p>Eigen lokale AI-runtime, zonder verplichte Ollama-installatie of API-kosten. De CPU-route is met echte GGUF-inferentie getest op Windows en Linux. Een gecontroleerde installer is beschikbaar voor Windows x64 en macOS Apple Silicon; Linux-installatie en GPU-versnelling zijn nog geen eindgebruikersfunctie. Agents schakelen niet automatisch over.</p>
      <div className="stack">
        <h3>Native inference-engine: llama.cpp</h3>
        <p className="muted">{runtime?.message ?? "Installatiestatus controleren…"}</p>
        {runtime && !runtime.installed && (
          <>
            <p className="muted">Officiële vastgepinde versie: {runtime.release}. {runtime.supported ? runtime.platform === "macos-arm64" ? "macOS ARM64 CPU-pakket (tar.gz)" : "Windows x64 CPU-pakket (ZIP)" : "Gecontroleerde pakketinstallatie nog niet beschikbaar voor dit platform"}. Er wordt niets automatisch gedownload.</p>
            <button className="btn ghost" disabled={installBusy} onClick={() => void backend.arnetLlmReleaseOpen().catch((e) => setNote({ ok:false,text:errorText(e) }))}>
              Officiële llama.cpp-releasepagina openen
            </button>
            {runtime.supported && (
              <>
                <p className="muted">Selecteer uitsluitend {runtime.archive_name} van die release. Vereiste SHA-256: <code>{runtime.archive_sha256}</code>. ARNET controleert dit automatisch.</p>
                <label className="row">
                  <input type="checkbox" checked={runtimeAccepted} onChange={(e) => setRuntimeAccepted(e.target.checked)} />
                  Ik heb de officiële pakketbron en de MIT-licentie gecontroleerd en kies zelf voor installatie.
                </label>
                <button className="btn primary" disabled={installBusy || !runtimeAccepted} onClick={() => void (async () => {
                  setInstallBusy(true); setNote(null);
                  try {
                    const installed=await backend.arnetLlmRuntimeInstall(runtimeAccepted);
                    if (installed) {
                      setRuntime(installed);
                      setNote({ok:true,text:installed.message});
                      void backend.arnetLlmPlan().then(setPlan)
                        .catch((e) => setNote({ok:false,text:errorText(e)}));
                    }
                  } catch(e) { setNote({ok:false,text:errorText(e)}); }
                  finally { setInstallBusy(false); }
                })()}>
                  {installBusy ? "Pakket controleren…" : "Officieel runtimepakket kiezen en installeren"}
                </button>
              </>
            )}
          </>
        )}
        {runtime?.installed && <p className="ok-text">llama.cpp-runtime is lokaal op integriteit gecontroleerd. Je kunt hieronder bewust een CPU-proefrun starten.</p>}
      </div>
      {models.length > 0 ? (
        <table className="log-table" aria-label="Geïmporteerde ARNET LLM-modellen">
          <tbody>
            {models.map((m) => (
              <tr key={m.sha256}>
                <td><strong>{m.name}</strong><div className="muted">{(m.size_bytes / (1024 ** 3)).toFixed(2)} GB · SHA-256 gecontroleerd bij import</div></td>
                <td className="nowrap">Lokaal opgeslagen</td>
              </tr>
            ))}
          </tbody>
        </table>
      ) : <p className="muted">Nog geen lokale GGUF-modellen geïmporteerd.</p>}
      <button className="btn ghost" type="button" onClick={() => {
        void backend.arnetLlmPlan().then(setPlan)
          .catch((e) => setNote({ok:false,text:errorText(e)}));
      }}>Modeladvies vernieuwen</button>
      {plan && (
        <div className="stack" role="region" aria-label="Hardwarebewuste modelplanner">
          <h3>Modeladvies voor deze computer (CPU)</h3>
          <p className="muted">RAM: {plan.hardware.ram_mb == null ? "Onbekend" : gb(plan.hardware.ram_mb)} · GPU's gevonden: {plan.hardware.gpus.length} (GPU-acceleratie is nog uitgeschakeld)</p>
          <p className="muted">{plan.notes}</p>
          {plan.models.length > 0 && (
            <>
              <label htmlFor="arnet-llm-local-model">Kies een lokaal model voor een handmatige test</label>
              <select className="input" id="arnet-llm-local-model" value={selected} disabled={testing}
                onChange={(e) => {setSelected(e.target.value);setAnswer(null);}}>
                <option value="">Selecteer een geïmporteerd model</option>
                {plan.models.map((m) => (
                  <option key={m.name} value={m.name}>{m.name} — {m.fit === "recommended" ? "Aanbevolen" : m.fit === "fits" ? "Past waarschijnlijk" : m.fit === "heavy" ? "Zwaar" : m.fit === "too_large" ? "Te groot" : "RAM onbekend"}</option>
                ))}
              </select>
              {chosen && <p className="muted">Geschat RAM: {gb(chosen.required_mb)} / beschikbaar CPU-budget: {chosen.usable_mb == null ? "Onbekend" : gb(chosen.usable_mb)}. {chosen.reason}</p>}
              <label htmlFor="arnet-llm-test-prompt">Proefprompt (blijft lokaal)</label>
              <textarea className="input" id="arnet-llm-test-prompt" rows={3} maxLength={4000}
                value={prompt} disabled={testing} onChange={(e) => setPrompt(e.target.value)} />
              <button className="btn primary" disabled={testing || !chosen?.can_preview || !prompt.trim()}
                onClick={() => void testModel()}>
                {testing ? "Lokaal model uitvoeren…" : "Voer lokale CPU-proefrun uit"}
              </button>
              {answer && <div role="status" className="stack">
                <strong>Antwoord van {answer.model} (CPU, {answer.elapsed_ms} ms)</strong>
                <p style={{ whiteSpace:"pre-wrap", overflowWrap:"anywhere" }}>{answer.text}</p>
                <p className="card-note">Gemeten op deze computer: {formatLlmMetrics(answer.metrics)}</p>
              </div>}
            </>
          )}
        </div>
      )}
      <ArnetLlmCatalog onInstalled={async () => {
        const [updatedModels, updatedPlan] = await Promise.all([backend.arnetLlmModels(), backend.arnetLlmPlan()]);
        setModels(updatedModels);
        setPlan(updatedPlan);
      }} />
      <h3>Zelf een GGUF-bestand importeren (gevorderd)</h3>
      <p className="muted">Download een GGUF-model zelf van een vertrouwde bron. Controleer de modellicentie en vergelijk de officiële SHA-256. Een checksum bewijst bestandsintegriteit, niet automatisch de veiligheid of commerciële gebruiksrechten.</p>
      <label htmlFor="arnet-llm-sha">Officiële SHA-256 (64 hextekens)</label>
      <input
        id="arnet-llm-sha"
        className="input"
        value={sha}
        spellCheck={false}
        autoComplete="off"
        maxLength={64}
        placeholder="Plak de SHA-256 van de modelbron"
        onChange={(e) => setSha(e.target.value)}
      />
      <label className="row">
        <input type="checkbox" checked={licensed} onChange={(e) => setLicensed(e.target.checked)} />
        Ik heb de licentievoorwaarden van dit model gecontroleerd en geaccepteerd.
      </label>
      <div className="row">
        <button className="btn primary" disabled={loading || !/^[0-9a-fA-F]{64}$/.test(sha.trim()) || !licensed} onClick={() => void importFile()}>
          <Download size={14} aria-hidden /> {loading ? "Controleren en kopiëren…" : "GGUF-bestand kiezen en importeren"}
        </button>
        <button className="btn ghost" disabled={loading} onClick={refresh}>Vernieuwen</button>
      </div>
      {note && <p role="status" className={note.ok ? "ok-text" : "error-text"}>{note.text}</p>}
    </section>
  );
}


const gbText = (bytes: number) => `${(bytes / 1e9).toLocaleString("nl-NL", { maximumFractionDigits: 1, minimumFractionDigits: 1 })} GB`;

/**
 * P1 stap 4 (B76): gratis modellen met één klik. Niets wordt gedownload zonder klik én
 * licentiebevestiging; de kern controleert elk bestand (vaste versie en SHA-256).
 */
function ArnetLlmCatalog({ onInstalled }: { onInstalled: () => Promise<void> }) {
  const { backend } = useApp();
  const [items, setItems] = useState<ArnetLlmCatalogEntry[]>([]);
  const [accepted, setAccepted] = useState<Record<string, boolean>>({});
  const [progress, setProgress] = useState<ArnetLlmCatalogProgress | null>(null);
  const [note, setNote] = useState<Note>(null);
  const load = useCallback(async () => {
    try { setItems(await backend.arnetLlmCatalog()); } catch (e) { setNote({ ok: false, text: errorText(e) }); }
  }, [backend]);
  useEffect(() => { void load(); }, [load]);
  const running = progress?.running ?? false;
  useEffect(() => {
    if (!running) return;
    const t = setInterval(() => {
      void backend.arnetLlmCatalogProgress().then((p) => setProgress((old) => (old?.running ? { ...p, running: true } : old))).catch(() => undefined);
    }, 1000);
    return () => clearInterval(t);
  }, [running, backend]);
  const start = async (m: ArnetLlmCatalogEntry) => {
    setNote(null);
    setProgress({ id: m.id, done: 0, total: m.size, running: true, error: null });
    try {
      const model = await backend.arnetLlmCatalogDownload(m.id, accepted[m.id] === true);
      setNote({ ok: true, text: `${model.name} gedownload, gecontroleerd en klaar voor gebruik` });
      await load();
      await onInstalled();
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    } finally {
      setAccepted((a) => ({ ...a, [m.id]: false }));
      setProgress(null);
    }
  };
  return (
    <div className="stack" role="region" aria-label="Gratis modellen downloaden">
      <h3>Gratis modellen downloaden</h3>
      <p className="muted">Kies een model; ARNET downloadt het pas na jouw klik, controleert het bestand en zet het klaar. Werkt daarna zonder internet en zonder kosten.</p>
      <table className="log-table" aria-label="ARNET LLM-catalogus">
        <tbody>
          {items.map((m) => {
            const busy = progress?.id === m.id;
            const pct = busy && progress.total > 0 ? Math.min(100, Math.round((progress.done / progress.total) * 100)) : 0;
            return (
              <tr key={m.id}>
                <td>
                  <strong>{m.name}</strong> <span className="muted">· {gbText(m.size)} · licentie {m.license}</span>
                  <div className="muted">{m.summary}</div>
                  <div className={m.advice.fit === "too_large" || m.advice.fit === "unknown" ? "error-text" : "muted"}>
                    {ARNET_LLM_FIT_LABEL[m.advice.fit]}{m.advice.fit === "heavy" ? ": andere programma's kunnen trager worden" : ""}
                  </div>
                  {busy && (
                    <div className="stack">
                      <progress value={pct} max={100} aria-label={`Download ${m.name}`} />
                      <span className="muted">{gbText(progress.done)} van {gbText(progress.total)} ({pct}%)</span>
                    </div>
                  )}
                </td>
                <td className="nowrap">
                  {m.installed ? (
                    <span className="ok-text">Staat op deze computer</span>
                  ) : busy ? (
                    <button className="btn ghost" onClick={() => void backend.arnetLlmCatalogCancel()}>Stoppen</button>
                  ) : m.can_download ? (
                    <div className="stack">
                      <label className="row">
                        <input type="checkbox" checked={accepted[m.id] === true} disabled={running}
                          onChange={(e) => setAccepted((a) => ({ ...a, [m.id]: e.target.checked }))} />
                        Ik ga akkoord met de licentie ({m.license})
                      </label>
                      <button className="btn primary" disabled={running || accepted[m.id] !== true} onClick={() => void start(m)}>
                        <Download size={14} aria-hidden /> Downloaden ({gbText(m.size)})
                      </button>
                    </div>
                  ) : (
                    <span className="muted">Niet beschikbaar</span>
                  )}
                </td>
              </tr>
            );
          })}
        </tbody>
      </table>
      {note && <p role="status" className={note.ok ? "ok-text" : "error-text"}>{note.text}</p>}
    </div>
  );
}

/** C2: org-wide AI budgets, pending reservation audit and reference-only OpenRouter pricing. */
export function FinopsControls() {
  const { backend } = useApp();
  const [policy, setPolicy] = useState<FinopsPolicy | null>(null);
  const [entry, setEntry] = useState({ cents_per_request: "", cents_per_day: "", cents_per_month: "" });
  const [pending, setPending] = useState<FinopsReservation[]>([]);
  const [model, setModel] = useState("");
  const [quote, setQuote] = useState<PublicPriceReference | null>(null);
  const [busy, setBusy] = useState(false);
  const [note, setNote] = useState<Note>(null);
  const load = useCallback(async () => {
    const [p, reservations] = await Promise.all([backend.finopsPolicy(), backend.finopsPending()]);
    setPolicy(p);
    setEntry({
      cents_per_request: centsToInput(p.cents_per_request),
      cents_per_day: centsToInput(p.cents_per_day),
      cents_per_month: centsToInput(p.cents_per_month),
    });
    setPending(reservations);
  }, [backend]);
  useEffect(() => { void load().catch((e) => setNote({ ok: false, text: errorText(e) })); }, [load]);
  const save = async () => {
    const request = parseEuroInput(entry.cents_per_request);
    const day = parseEuroInput(entry.cents_per_day);
    const month = parseEuroInput(entry.cents_per_month);
    if ([request, day, month].some((v) => v === undefined)) {
      setNote({ ok: false, text: "Gebruik geldige eurobedragen of laat het veld leeg." });
      return;
    }
    setBusy(true);
    setNote(null);
    try {
      await backend.finopsPolicySave({ cents_per_request: request!, cents_per_day: day!, cents_per_month: month! });
      await load();
      setNote({ ok: true, text: "Totaal AI-budget opgeslagen. Limieten gelden direct voor nieuwe betaalde agentverzoeken." });
    } catch (e) { setNote({ ok: false, text: errorText(e) }); }
    finally { setBusy(false); }
  };
  const lookup = async () => {
    setBusy(true);
    setNote(null);
    setQuote(null);
    try { setQuote(await backend.finopsOpenrouterPrice(model.trim())); }
    catch (e) { setNote({ ok: false, text: errorText(e) }); }
    finally { setBusy(false); }
  };
  return (
    <section className="card stack" role="region" aria-label="FinOps kostenbeveiliging">
      <h2 className="section-title">FinOps — totale AI-kostenbeveiliging</h2>
      <p className="muted">Deze budgetten gelden voor alle agents samen, ook bij gelijktijdige aanvragen. Leeg betekent geen grens. € 0,00 blokkeert betaalde verzoeken. De limieten bewaken schattingen, geen gegarandeerde factuurbedragen.</p>
      <div className="row wrap">
        {([
          ["cents_per_request", "Maximaal per AI-aanroep (€)"],
          ["cents_per_day", "Totaal per dag (€)"],
          ["cents_per_month", "Totaal per maand (€)"],
        ] as const).map(([field, label]) => (
          <label className="field" key={field}>
            <span>{label}</span>
            <input aria-label={label} value={entry[field]} onChange={(e) => setEntry((old) => ({ ...old, [field]: e.target.value }))} placeholder="geen grens" />
          </label>
        ))}
      </div>
      <div className="row">
        <button className="btn primary" disabled={busy || !policy} onClick={() => void save()}>Budget opslaan</button>
        <button className="btn ghost" disabled={busy} onClick={() => void load().catch((e) => setNote({ ok: false, text: errorText(e) }))}>Vernieuwen</button>
      </div>
      <p className="card-note">Voor externe AI met een ingesteld budget zijn ingevulde EUR-modelprijzen en een maximale antwoordlengte vereist. Onzekere kosten blijven gereserveerd; ARNET geeft mogelijk gefactureerde bedragen niet automatisch vrij.</p>
      <h3>Openstaande AI-reserveringen ({pending.length})</h3>
      {pending.length === 0 ? <p className="muted">Geen openstaande reserveringen.</p> : (
        <table className="log-table"><thead><tr><th>Agent</th><th>Model</th><th>Datum</th><th>Geschat</th><th>Status</th></tr></thead><tbody>
          {pending.map((x) => <tr key={x.id}>
            <td>{x.agent_id}</td><td>{x.provider + "/" + x.model}</td><td>{x.day}</td>
            <td>{x.reserved_millicents === null ? "onbekend" : formatCents(Math.ceil(x.reserved_millicents / 1000))}</td>
            <td>{x.status === "pending" ? "In behandeling" : "Onzeker: afrekenen vereist"}</td>
          </tr>)}
        </tbody></table>
      )}
      <h3>Openbaar modeltarief — OpenRouter</h3>
      <p className="muted">Tarieven worden alleen na jouw klik opgehaald. Dit zijn USD-bedragen per miljoen tokens: geen automatische EUR-omrekening, geen betaalde AI-aanroep en geen wijziging van ingestelde budgetprijzen.</p>
      <div className="row">
        <label className="field"><span>Exact OpenRouter-model-ID</span>
          <input value={model} onChange={(e) => setModel(e.target.value)} placeholder="organisatie/model" />
        </label>
        <button className="btn ghost" disabled={busy || !model.trim()} onClick={() => void lookup()}>Tarief opvragen</button>
      </div>
      {quote && <p role="status">Model: <strong>{quote.model}</strong> · invoer: <strong>{"$"}{quote.input_usd_per_million}</strong>/miljoen · uitvoer: <strong>{"$"}{quote.output_usd_per_million}</strong>/miljoen · bron: OpenRouter, {quote.checked_at}. Indicatief, geen EUR-factuurprijs.</p>}
      {note && <p role="status" className={note.ok ? "ok-text" : "error-text"}>{note.text}</p>}
    </section>
  );
}


/** A provider statement is independent read-only evidence; changing EUR spend requires confirmation. */
export function FinopsReconciliation() {
  const { backend } = useApp();
  const [rows, setRows] = useState<FinopsReconcileCandidate[]>([]);
  const [fx, setFx] = useState("0,90");
  const [source, setSource] = useState("");
  const [confirmedId, setConfirmedId] = useState<number | null>(null);
  const [busyId, setBusyId] = useState<number | null>(null);
  const [message, setMessage] = useState<Note>(null);
  const reload = useCallback(async () => {
    setRows(await backend.finopsReconcileCandidates());
  }, [backend]);
  useEffect(() => { void reload().catch((e) => setMessage({ ok: false, text: errorText(e) })); }, [reload]);
  const verify = async (id: number) => {
    setBusyId(id); setMessage(null);
    try {
      const proof = await backend.finopsVerifyOpenrouter(id);
      await reload();
      setConfirmedId(null);
      setMessage({ ok: true, text: "OpenRouter-bewijs opgeslagen: " + proof.provider_request_id + " (" + proof.status + "). De EUR-kosten zijn nog niet gewijzigd." });
    } catch (e) { setMessage({ ok: false, text: errorText(e) }); }
    finally { setBusyId(null); }
  };
  const approve = async (id: number) => {
    const scaled = parseFxRatePpm(fx);
    if (scaled === undefined || source.trim().length < 8 || confirmedId !== id) {
      setMessage({ ok: false, text: "Gebruik een koers van 0,1–3 met maximaal zes decimalen, vermeld de bron en datum en bevestig de afrekening." });
      return;
    }
    setBusyId(id); setMessage(null);
    try {
      const receipt = await backend.finopsApproveEurConversion(id, scaled, source.trim());
      await reload();
      setConfirmedId(null);
      setMessage({ ok: true, text: "Afrekening definitief vastgelegd: " + formatCents(Math.ceil((receipt.settled_eur_millicents ?? 0) / 1000)) + " (milli-cent nauwkeurig in de database)." });
    } catch (e) { setMessage({ ok: false, text: errorText(e) }); }
    finally { setBusyId(null); }
  };
  return (
    <section className="card stack" role="region" aria-label="Verifieerbare AI-kostenafstemming">
      <h2 className="section-title">C3 — Verifieerbare AI-kostenafstemming</h2>
      <p className="muted">Voor OpenRouter koppelt ARNET een generatie-ID aan het AI-verzoek. Met jouw opdracht vraagt ARNET de kosten en tokens op bij de aanbieder. Alleen een exact overeenkomend verzoek en model wordt als bewijs opgeslagen. Er zijn geen betaalde generatieaanroepen nodig.</p>
      <div className="row">
        <button className="btn ghost" disabled={busyId !== null} onClick={() => void reload().catch((e) => setMessage({ ok: false, text: errorText(e) }))}>Bewijzen vernieuwen</button>
      </div>
      {rows.length === 0 ? <p className="muted">Nog geen OpenRouter-verzoeken met een verifieerbaar generatie-ID. Oudere aanvragen zonder ID blijven ongewijzigd gereserveerd.</p> : (
        <>
          <label className="field"><span>Door jou gecontroleerde koers: EUR per USD</span>
            <input value={fx} onChange={(e) => { setFx(e.target.value); setConfirmedId(null); }} aria-label="EUR per USD koers" />
          </label>
          <label className="field"><span>Bron en koersdatum (bijv. ECB-koers van 2026-11-04)</span>
            <input value={source} onChange={(e) => { setSource(e.target.value); setConfirmedId(null); }} aria-label="Koersbron en datum" placeholder="Bron + datum" />
          </label>
          <table className="log-table">
            <thead><tr><th>Agent/verzoek</th><th>Providerbewijs</th><th>Bedrag</th><th>Actie</th></tr></thead>
            <tbody>{rows.map((r) => (
              <tr key={r.reservation_id}>
                <td><strong>{r.agent_id}</strong><div className="muted">{r.day} · {r.model}</div><div className="muted">{r.reservation_status}</div></td>
                <td><span className="muted">{r.provider_request_id}</span><div>{r.receipt_status ?? "Niet gecontroleerd"}</div></td>
                <td>{r.billed_microusd === null ? "Nog niet vastgesteld" : "$" + (r.billed_microusd / 1_000_000).toFixed(6) + " USD"}
                  {r.settled_eur_millicents !== null && <div className="muted">EUR vastgelegd (milli-cent): {r.settled_eur_millicents}</div>}
                </td>
                <td>{r.receipt_status === null ? (
                  <button className="btn ghost" disabled={busyId !== null} onClick={() => void verify(r.reservation_id)}>Bij provider verifiëren</button>
                ) : r.receipt_status === "verified_usd" ? (
                  <>
                    <label className="row">
                      <input
                        type="checkbox"
                        aria-label={`Ik bevestig het providerbewijs en de koers voor verzoek ${r.reservation_id}`}
                        checked={confirmedId === r.reservation_id}
                        disabled={busyId !== null}
                        onChange={(e) => setConfirmedId(e.target.checked ? r.reservation_id : null)}
                      />
                      <span>Ik heb voor dit verzoek het providerbewijs, de wisselkoers en de bron gecontroleerd.</span>
                    </label>
                    <button className="btn primary" disabled={busyId !== null || confirmedId !== r.reservation_id} onClick={() => void approve(r.reservation_id)}>EUR-bedrag bevestigen</button>
                  </>
                ) : <span className="muted">Afgerekend</span>}</td>
              </tr>
            ))}</tbody>
          </table>
        </>
      )}
      <p className="card-note">Deze verificatie controleert OpenRouter-generaties, geen volledige bankfactuur, BTW, BYOK-upstreamkosten of andere AI-providers. Een onbekend provider-ID, afwijkend model of onbetrouwbare facturering houdt de reservering vast. De koers wordt nooit automatisch verzonnen.</p>
      {message && <p role="status" className={message.ok ? "ok-text" : "error-text"}>{message.text}</p>}
    </section>
  );
}


/** C4: explicitly fetched organization-wide cost snapshots; NEVER mutate EUR budgets. */
export function FinopsAccountCostAudit() {
  const { backend } = useApp();
  const [provider, setProvider] = useState<"openai" | "anthropic">("openai");
  const [utcDay, setUtcDay] = useState(() => new Date(Date.now() - 86_400_000).toISOString().slice(0, 10));
  const [snapshots, setSnapshots] = useState<FinopsAccountCostSnapshot[]>([]);
  const [busy, setBusy] = useState(false);
  const [notice, setNotice] = useState<Note>(null);
  const reload = useCallback(async () => {
    setSnapshots(await backend.finopsAccountSnapshots());
  }, [backend]);
  useEffect(() => { void reload().catch((e) => setNotice({ ok: false, text: errorText(e) })); }, [reload]);
  const usd = (value: number) => {
    const abs = Math.abs(value);
    const whole = Math.floor(abs / 1_000_000).toLocaleString("nl-NL");
    const decimal = String(abs % 1_000_000).padStart(6, "0");
    return (value < 0 ? "−" : "") + "$" + whole + "." + decimal + " USD";
  };
  const refreshDay = async () => {
    if (!/^\d{4}-\d{2}-\d{2}$/.test(utcDay)) {
      setNotice({ ok: false, text: "Kies een geldige UTC-dag." }); return;
    }
    setBusy(true); setNotice(null);
    try {
      const report = await backend.finopsCaptureAccountDay(provider, utcDay);
      await reload();
      const difference = report.delta_microusd === null ? "" :
        " Verschil met vorige meting: " + usd(report.delta_microusd) + " (controleer mogelijke correctie).";
      setNotice({ ok: true, text: "Organisatierapport opgeslagen: " + usd(report.snapshot.amount_microusd) +
        " · status " + report.snapshot.coverage + "." + difference + " Geen EUR-budgetten gewijzigd." });
    } catch (e) { setNotice({ ok: false, text: errorText(e) }); }
    finally { setBusy(false); }
  };
  return (
    <section className="card stack" role="region" aria-label="Dagelijkse organisatiekosten van AI-providers">
      <h2 className="section-title">C4 — Organisatiekosten en afwijkingen</h2>
      <MoreInfo summary="Vergelijk de officiële dagelijkse USD-organisatiekosten van OpenAI of Claude (alleen lezen).">
        <p className="muted">Lees op jouw verzoek de officiële, dagelijkse <strong>USD-organisatiekosten</strong> van OpenAI of Claude. Dit is alleen een vergelijking op organisatieniveau: andere apps, projecten of gebruikers kunnen in dezelfde rekening zitten. Er worden geen EUR-budgetten, reserveringen of per-verzoekkosten gewijzigd.</p>
        <p className="card-note">Vereist een aparte organisatie-admin-sleutel in <strong>Sleutels</strong>: OpenAI organisatiekosten of Claude organisatiekosten. Een gewone AI-modelsleutel is hiervoor niet altijd bevoegd. De sleutel blijft in de native keyring.</p>
      </MoreInfo>
      <div className="row">
        <label className="field"><span>Provider</span>
          <select value={provider} onChange={(e) => setProvider(e.target.value as "openai" | "anthropic")} aria-label="Kostenprovider">
            <option value="openai">OpenAI</option><option value="anthropic">Anthropic / Claude</option>
          </select>
        </label>
        <label className="field"><span>UTC-dag</span>
          <input type="date" value={utcDay} max={new Date().toISOString().slice(0, 10)} onChange={(e) => setUtcDay(e.target.value)} aria-label="UTC-datum van het rapport"/>
        </label>
      </div>
      <div className="row">
        <button className="btn primary" disabled={busy} onClick={() => void refreshDay()}>
          {busy ? "Rapport wordt gecontroleerd…" : "Officieel kostenrapport ophalen"}
        </button>
        <button className="btn ghost" disabled={busy} onClick={() => void reload().catch((e) => setNotice({ ok: false, text: errorText(e) }))}>Opgeslagen rapporten vernieuwen</button>
      </div>
      {snapshots.length === 0 ? <p className="muted">Nog geen organisatiekostenrapporten opgeslagen.</p> : (
        <table className="log-table">
          <thead><tr><th>Provider / UTC-dag</th><th>Gerapp. kosten</th><th>Versheid</th><th>Afwijkingen</th></tr></thead>
          <tbody>{snapshots.map((r) => (
            <tr key={r.id}>
              <td><strong>{r.provider === "openai" ? "OpenAI" : "Claude"}</strong><div className="muted">{r.utc_day}</div></td>
              <td>{usd(r.amount_microusd)}</td>
              <td>{r.coverage === "partial" ? "Nog onvolledig" : r.coverage === "unknown" ? "Onbekende verversing" : "Gegevens ververst"}
                <div className="muted">{r.source_refreshed_at === "not_provided" ? "Geen versheidstijd opgegeven" : r.source_refreshed_at}</div>
              </td>
              <td>{r.revision_detected ? "Bedrag gewijzigd sinds eerdere opname — controle nodig" : "Geen eerdere afwijking vastgesteld"}</td>
            </tr>
          ))}</tbody>
        </table>
      )}
      <MoreInfo summary="Let op: dit overzicht is een indicatie en geen definitieve factuur.">
        <p className="card-note">Ook een volledig opgehaald rapport is géén definitieve factuur: bedragen kunnen nog worden bijgesteld, bevatten mogelijk niet alle belasting, credits, prepaid of contractkosten. Anthropic meldt een verversingstijd; OpenAI geeft voor dit rapport geen vergelijkbare versheidstijd. Er wordt geen automatische USD→EUR-conversie of afboeking uitgevoerd.</p>
      </MoreInfo>
      {notice && <p role="status" className={notice.ok ? "ok-text" : "error-text"}>{notice.text}</p>}
    </section>
  );
}


/** Local C5 consistency audit; "clear" is NOT a release/production PASS. */
export function FinopsIntegrityAudit() {
  const { backend } = useApp();
  const [report, setReport] = useState<FinopsAuditReport | null>(null);
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState<string | null>(null);
  const inspect = async () => {
    setBusy(true); setMessage(null);
    try {
      setReport(await backend.finopsIntegrityAudit());
    } catch (e) {
      setReport(null);
      setMessage(errorText(e));
    } finally { setBusy(false); }
  };
  return (
    <section className="card stack" role="region" aria-label="Controle financiële database-integriteit">
      <h2 className="section-title">C5 — Financiële integriteitscontrole</h2>
      <p className="muted">
        Controleer de lokale reserveringen, provider-ID's, bevestigde EUR-afrekeningen en kostenrapporten.
        Dit is uitsluitend een leescontrole: geen API-verzoeken, geen budgetwijzigingen en geen automatische vrijgave van geld.
      </p>
      <div className="row">
        <button className="btn primary" disabled={busy} onClick={() => void inspect()}>
          {busy ? "Controle uitvoeren…" : "Lokale kostenintegriteit controleren"}
        </button>
      </div>
      {report && (
        <>
          <p role="status">
            {report.blockers.length > 0
              ? "Actie nodig: " + report.blockers.length + " categorieën met financiële blokkades."
              : "Geen inconsistenties gevonden in de gecontroleerde lokale database."}
            {" "}Er zijn {report.warnings.length} categorieën met aandachtspunten.
          </p>
          {report.blockers.length > 0 && (
            <>
              <h3>Blokkades</h3>
              <ul>{report.blockers.map((finding) => (
                <li key={finding.code}>
                  <strong>{finding.count}× — {finding.explanation}</strong>
                  <div className="muted">{finding.next_action}</div>
                </li>
              ))}</ul>
            </>
          )}
          {report.warnings.length > 0 && (
            <>
              <h3>Aandachtspunten</h3>
              <ul>{report.warnings.map((finding) => (
                <li key={finding.code}>
                  <strong>{finding.count}× — {finding.explanation}</strong>
                  <div className="muted">{finding.next_action}</div>
                </li>
              ))}</ul>
            </>
          )}
          <p className="card-note">
            Lokaal beoordeeld op {report.checked_at}. Ook zonder blokkades is dit geen productie-PASS.
            Echte providerfacturen, andere apparaten en native acceptatietests zijn niet gecontroleerd.
          </p>
        </>
      )}
      {message && <p role="alert" className="error-text">{message}</p>}
    </section>
  );
}

export function AiConnect() {
  const { backend, focus } = useApp();
  const [o, setO] = useState<AiConnectOverview | null>(null);
  const [error, setError] = useState<string | null>(null);
  const mcpRef = useRef<HTMLDivElement>(null);
  const reload = useCallback(() => {
    backend
      .aiconnectOverview()
      .then((x) => (setO(x), setError(null)))
      .catch((e) => setError(errorText(e)));
  }, [backend]);
  useEffect(reload, [reload]);
  useEffect(() => {
    if (focus === "mcp" && typeof mcpRef.current?.scrollIntoView === "function") {
      mcpRef.current.scrollIntoView({ behavior: "smooth", block: "start" });
    }
  }, [focus]);
  return (
    <div className="stack">
      <p className="lead">
        Jij kiest de AI. ARNET levert de werkplek, het gereedschap en de controle: <strong>gratis op je eigen computer</strong>, of met je eigen sleutel bij een betaalde
        aanbieder. ARNET schakelt nooit vanzelf over naar betaald.
      </p>
      {error && <p className="error-text">{error}</p>}
      {o && <Billing o={o} />}
      {o && <Ollama o={o} reload={reload} />}
      <ResourceMonitor />
      <Providers />
      <Fold title="ARNET LLM: eigen modelbestanden" hint="Gratis modellen downloaden of een GGUF-bestand importeren, zonder Ollama">
        <ArnetLlmLibrary />
      </Fold>
      <div ref={mcpRef} id="mcp-instellingen">
        <Fold
          title="AI-apps en assistenten koppelen"
          hint="Claude-app, ChatGPT, Gemini en andere assistenten laten werken met ARNET (MCP)"
          open={focus === "mcp"}
        >
          <McpCard />
        </Fold>
      </div>
      <Fold title="Al het gereedschap" hint="Eén register: wat agents, de AI-koppeling en je koppelingen kunnen, met risico en rechten">
        <ToolRegistry />
      </Fold>
      <Fold title="Verbruik en activiteit" hint="Wat elk model gebruikte en wat AI-koppelingen deden">
        <ModelUsage />
        <ToolSpeed />
        <SpeechSpeed />
        <Activity />
      </Fold>
      <Fold title="Kostenbeveiliging en controles (gevorderd)" hint="Limieten, reserveringen, afstemming en integriteitscontrole van AI-kosten">
        <FinopsControls />
        <FinopsReconciliation />
        <FinopsAccountCostAudit />
        <FinopsIntegrityAudit />
      </Fold>
    </div>
  );
}
