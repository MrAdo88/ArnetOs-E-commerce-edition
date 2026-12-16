import { useCallback, useEffect, useRef, useState } from "react";
import type { Backend } from "./api";
import type { Page } from "./navigatie";

/**
 * Downloads en installaties op één plek (B98, UX-opdracht stap 4). Er komt geen nieuwe opslag bij:
 * de voortgang komt uit wat ARNET al meet (Creative Studio, Ollama, ARNET LLM). Onderdelen die
 * geen voortgang melden (spraak, updates, ondertitels) worden alleen gevolgd zolang ze lopen, met
 * een bewegend balkje zonder percentage. Er wordt nooit een percentage of tijd verzonnen.
 */
export type DlState = "wachtrij" | "bezig" | "klaar" | "mislukt" | "geannuleerd";

export interface DlTask {
  id: string;
  title: string;
  /** Merk voor het logo (BrandIcon), bijv. "ollama". */
  brand?: string;
  state: DlState;
  /** Bytes, alleen als de bron ze echt meldt. */
  done: number | null;
  total: number | null;
  /** 0–1, alleen als de bron voortgang meldt; null = onbekend (bewegend balkje). */
  fraction: number | null;
  stage: string;
  error: string | null;
  page: Page;
  /** Kan verder waar hij was na annuleren of een herstart (half bestand blijft staan). */
  resumable: boolean;
  cancel?: () => Promise<unknown>;
  retry?: () => Promise<unknown>;
  /** Gemeten op deze computer; null = nog niet te meten. */
  bytesPerSecond?: number | null;
  secondsLeft?: number | null;
}

// --- Onderdelen zonder eigen voortgang: gevolgd zolang de opdracht loopt (alleen in dit venster) ---

const tracked = new Map<string, DlTask>();
const listeners = new Set<() => void>();
const notify = () => listeners.forEach((l) => l());

/** Volg een download of installatie die zelf geen voortgang meldt. Geeft het resultaat door. */
export async function trackDownload<T>(id: string, title: string, page: Page, run: () => Promise<T>): Promise<T> {
  const base: DlTask = { id: `onderdeel:${id}`, title, state: "bezig", done: null, total: null, fraction: null, stage: "Bezig met downloaden en installeren…", error: null, page, resumable: false };
  tracked.set(base.id, base);
  notify();
  try {
    const r = await run();
    // Een oudere, overlappende opdracht mag de status van een nieuwere niet overschrijven.
    if (tracked.get(base.id) === base) tracked.set(base.id, { ...base, state: "klaar", fraction: 1, stage: "Gedownload en geïnstalleerd" });
    return r;
  } catch (e) {
    if (tracked.get(base.id) === base) tracked.set(base.id, { ...base, state: "mislukt", stage: "Mislukt", error: String((e as { message?: string })?.message ?? e), retry: () => trackDownload(id, title, page, run) });
    throw e;
  } finally {
    notify();
  }
}

/** Alleen voor tests. */
export function resetTracked() {
  tracked.clear();
  notify();
}

/** A reported byte count or progress of 100% is not proof that verification finished. */
function verifiedFraction(progress: number | null, state: DlState): number | null {
  if (state === "klaar") return 1;
  if (progress === null || !Number.isFinite(progress) || progress < 0 || progress >= 1) return null;
  return progress;
}

/** Ignore corrupt byte counters; Infinity/NaN must never imply a verified download. */
const validTotal = (n: number): number | null => Number.isFinite(n) && n > 0 ? n : null;
const validDone = (n: number): number | null => Number.isFinite(n) && n >= 0 ? n : null;

// --- Bronnen samenvoegen ---

async function collect(backend: Backend): Promise<DlTask[]> {
  const out: DlTask[] = [];
  const [jobs, pulls, llm, gh] = await Promise.all([
    backend.creativeJobs(40).catch(() => []),
    backend.ollamaPullProgress().catch(() => []),
    backend.arnetLlmCatalogProgress().catch(() => null),
    // Ook een oudere of nagebootste backend zonder GitHub-installaties: dan gewoon geen.
    Promise.resolve().then(() => backend.githubInstallaties()).catch(() => []),
  ]);
  for (const j of jobs) {
    if (j.kind !== "motor" && j.kind !== "model") continue;
    const active = j.state === "wachtrij" || j.state === "bezig";
    out.push({
      id: `creative:${j.id}`,
      title: j.kind === "motor" ? "AI-motor voor beeld en video" : `Beeldmodel ${j.model_id}`,
      state: j.state,
      done: null,
      total: null,
      fraction: verifiedFraction(j.progress, j.state),
      stage: j.message || (j.state === "wachtrij" ? "Wacht op de vorige download" : ""),
      error: j.state === "mislukt" ? j.message : null,
      page: "creative",
      resumable: true,
      cancel: active ? () => backend.creativeCancel(j.id) : undefined,
      retry: j.state === "mislukt" || j.state === "geannuleerd" ? () => backend.creativeDownload(j.kind as "motor" | "model", j.model_id) : undefined,
    });
  }
  for (const p of pulls) {
    const total = validTotal(p.total);
    const completed = validDone(p.completed);
    const state: DlState = p.error ? "mislukt" : p.done ? "klaar" : "bezig";
    out.push({
      id: `ollama:${p.name}`,
      title: `AI-model ${p.name} (Ollama)`,
      brand: "ollama",
      state,
      done: total !== null ? completed : null,
      total,
      fraction: verifiedFraction(total !== null && completed !== null ? completed / total : null, state),
      stage: p.error ? "Mislukt" : p.status || "Downloaden…",
      error: p.error,
      page: "aiconnect",
      resumable: true,
      retry: p.error ? () => backend.ollamaPull(p.name) : undefined,
    });
  }
  if (llm && llm.id) {
    const total = validTotal(llm.total);
    const completed = validDone(llm.done);
    const state: DlState = llm.error ? "mislukt" : llm.running ? "bezig" : total !== null && completed !== null && completed >= total ? "klaar" : "geannuleerd";
    out.push({
      id: `arnetllm:${llm.id}`,
      title: `ARNET LLM-model ${llm.id}`,
      state,
      done: total !== null ? completed : null,
      total,
      fraction: verifiedFraction(total !== null && completed !== null ? completed / total : null, state),
      stage: llm.error ? "Mislukt" : llm.running ? "Downloaden en controleren…" : state === "klaar" ? "Klaar en gecontroleerd" : "Gestopt",
      error: llm.error,
      page: "aiconnect",
      resumable: true,
      cancel: state === "bezig" ? () => backend.arnetLlmCatalogCancel() : undefined,
    });
  }
  // GitHub-software (B552): alleen na goedkeuring gedownload. "klaar" betekent hier: de download is af; of hij
  // gecontroleerd en geïnstalleerd is, staat eerlijk in de tekst eronder.
  for (const i of gh) {
    if (i.status === "afgewezen") continue;
    const state: DlState =
      i.status === "downloaden" ? "bezig"
      : i.status === "mislukt" ? "mislukt"
      : i.status === "geannuleerd" ? "geannuleerd"
      : i.status === "wacht_op_goedkeuring" || i.status === "wachtrij" ? "wachtrij"
      : "klaar";
    const total = validTotal(i.grootte);
    const done = validDone(i.gedaan);
    const stage =
      i.status === "wacht_op_goedkeuring" ? "Wacht op jouw goedkeuring"
      : i.status === "wachtrij" ? "Goedgekeurd; de download start zo"
      : i.status === "downloaden" ? "Downloaden…"
      : i.status === "geinstalleerd" ? `Geïnstalleerd: staat in Apps${i.app ? ` als ${i.app}` : ""}`
      : i.status === "geopend" ? "Installatieprogramma geopend; nog niet gecontroleerd"
      : i.status === "gedownload" ? (i.controle === "gecontroleerd" ? "Gedownload en gecontroleerd; open het installatieprogramma op het scherm GitHub" : "Gedownload, niet te controleren (geen controlesom); open het op het scherm GitHub")
      : i.status === "geannuleerd" ? "Geannuleerd"
      : "Mislukt";
    out.push({
      id: `github:${i.id}`,
      title: `${i.repo} ${i.tag} (GitHub)`,
      brand: "github",
      state,
      done: total !== null && state === "bezig" ? done : null,
      total: state === "bezig" ? total : null,
      fraction: verifiedFraction(total !== null && done !== null && state === "bezig" ? done / total : null, state),
      stage,
      error: i.status === "mislukt" || i.status === "geannuleerd" ? i.fout : null,
      page: "github",
      resumable: false,
      cancel: ["wacht_op_goedkeuring", "wachtrij", "downloaden"].includes(i.status) ? () => backend.githubInstallatieAnnuleren(i.id) : undefined,
    });
  }
  out.push(...tracked.values());
  return out;
}

/** Snelheid en resterende tijd alleen uit echte metingen (twee opeenvolgende waarnemingen). */
function measure(tasks: DlTask[], prev: Map<string, { t: number; done: number | null; total: number | null; fraction: number | null }>, now: number): DlTask[] {
  // A finished or removed task must not leave stale speed samples behind. Reusing its ID
  // for a later download must start with a fresh measurement, not a fabricated ETA.
  const present = new Set(tasks.map((task) => task.id));
  for (const id of prev.keys()) if (!present.has(id)) prev.delete(id);
  return tasks.map((task) => {
    // A completed, failed, cancelled or queued task ends the previous transfer session.
    // The same ID can later be reused for a new run: do not inherit its old speed.
    if (task.state !== "bezig") {
      prev.delete(task.id);
      return { ...task, bytesPerSecond: null, secondsLeft: null };
    }
    const p = prev.get(task.id);
    prev.set(task.id, { t: now, done: task.done, total: task.total, fraction: task.fraction });
    // A changed byte total identifies a new transfer or phase; require a fresh pair of samples.
    if (!p || p.total !== task.total) return { ...task, bytesPerSecond: null, secondsLeft: null };
    const dt = (now - p.t) / 1000;
    if (dt < 0.5) return { ...task, bytesPerSecond: null, secondsLeft: null };
    if (task.done !== null && task.total !== null && p.done !== null && task.done > p.done) {
      const bps = (task.done - p.done) / dt;
      return { ...task, bytesPerSecond: bps, secondsLeft: Math.max(0, (task.total - task.done) / bps) };
    }
    if (task.fraction !== null && p.fraction !== null && task.fraction > p.fraction) {
      const rate = (task.fraction - p.fraction) / dt;
      return { ...task, bytesPerSecond: null, secondsLeft: Math.max(0, (1 - task.fraction) / rate) };
    }
    return { ...task, bytesPerSecond: null, secondsLeft: null };
  });
}

/** Alle downloads, ververst elke `ms` milliseconden. */
export function useDownloads(backend: Backend, ms = 1500) {
  // Bind each snapshot to its provider: never show another account's downloads while switching.
  const [snapshot, setSnapshot] = useState<{ backend: Backend; tasks: DlTask[] | null }>({ backend, tasks: null });
  const previousBackend = useRef(backend);
  const prev = useRef(new Map<string, { t: number; done: number | null; total: number | null; fraction: number | null }>());
  // A slow earlier poll must never replace a newer snapshot or update an unmounted hook.
  const requestSeq = useRef(0);
  const inFlight = useRef(false);
  const load = useCallback(() => {
    const request = ++requestSeq.current;
    inFlight.current = true;
    void collect(backend).then((t) => {
      if (request !== requestSeq.current) return;
      setSnapshot({ backend, tasks: measure(t, prev.current, Date.now()) });
    }).finally(() => {
      if (request === requestSeq.current) inFlight.current = false;
    });
  }, [backend]);
  useEffect(() => {
    if (previousBackend.current !== backend) {
      previousBackend.current = backend;
      // Never calculate transfer rates across accounts/providers with matching task IDs.
      prev.current.clear();
    }
    load();
    // A backend slower than the polling interval must still get a chance to finish.
    // Explicit reloads continue to supersede stale requests.
    const timer = setInterval(() => { if (!inFlight.current) load(); }, ms);
    listeners.add(load);
    return () => {
      requestSeq.current++;
      inFlight.current = false;
      clearInterval(timer);
      listeners.delete(load);
    };
  }, [load, ms]);
  return { tasks: snapshot.backend === backend ? snapshot.tasks : null, reload: load };
}

export const isActive = (t: DlTask) => t.state === "bezig" || t.state === "wachtrij";

export function formatBytes(n: number): string {
  if (n >= 1e9) return `${(n / 1e9).toLocaleString("nl-NL", { maximumFractionDigits: 1 })} GB`;
  if (n >= 1e6) return `${(n / 1e6).toLocaleString("nl-NL", { maximumFractionDigits: 1 })} MB`;
  return `${Math.max(0, Math.round(n / 1e3)).toLocaleString("nl-NL")} kB`;
}

export function formatLeft(s: number): string {
  if (s < 60) return `± ${Math.max(1, Math.round(s))} sec`;
  if (s < 3600) return `± ${Math.round(s / 60)} min`;
  return `± ${(s / 3600).toLocaleString("nl-NL", { maximumFractionDigits: 1 })} uur`;
}
