import { useCallback, useEffect, useMemo, useState } from "react";
import { Cpu, Film, FolderOpen, Image as ImageIcon, Library, Scissors, Sparkles, Wand2 } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { formatDateTime } from "../lib/format";
import { usePolled } from "../lib/hooks";
import type { CreativeAsset, CreativeJob, CreativeModelStatus, CreativeOverview, CreativeParams, CreativeProject, CreativeScene } from "../lib/types";

type Tab = "afbeeldingen" | "videos" | "projecten" | "montage" | "bibliotheek" | "modellen";
const TABS: [Tab, string, typeof ImageIcon][] = [
  ["afbeeldingen", "AI-afbeeldingen", ImageIcon],
  ["videos", "AI-video's", Film],
  ["projecten", "Projecten", Sparkles],
  ["montage", "Montage", Scissors],
  ["bibliotheek", "Bibliotheek", Library],
  ["modellen", "Modellen", Cpu],
];

const RATIOS: [string, number][] = [
  ["1:1", 1],
  ["16:9", 16 / 9],
  ["9:16", 9 / 16],
  ["4:3", 4 / 3],
  ["3:4", 3 / 4],
];

const STATE_LABEL: Record<CreativeJob["state"], [string, string]> = {
  wachtrij: ["In de wachtrij", "off"],
  bezig: ["Bezig", "ok"],
  klaar: ["Klaar", "ok"],
  mislukt: ["Mislukt", "danger"],
  geannuleerd: ["Geannuleerd", "off"],
};

const gb = (b: number) => (b >= 1e9 ? `${(b / 1e9).toFixed(1)} GB` : `${Math.round(b / 1e6)} MB`);
const fileName = (p: string) => p.split(/[\\/]/).pop() ?? p;
const round16 = (n: number) => Math.max(256, Math.round(n / 16) * 16);

const emptyParams = (): CreativeParams => ({
  prompt: "",
  negative: "",
  preset: "midden",
  width: null,
  height: null,
  steps: null,
  cfg_scale: null,
  seed: null,
  count: 1,
  style: "geen",
  init_image: null,
  strength: null,
  mask: null,
  frames: null,
  camera: "geen",
  motion: "normaal",
});

type Msg = { ok: boolean; text: string } | null;

function useAction(after?: () => void) {
  const [message, setMessage] = useState<Msg>(null);
  const [busy, setBusy] = useState(false);
  const run = async (f: () => Promise<string | void>) => {
    setBusy(true);
    setMessage(null);
    try {
      const t = await f();
      if (t) setMessage({ ok: true, text: t });
      after?.();
    } catch (e) {
      setMessage({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };
  return { message, busy, run, setMessage };
}

function Status({ message }: { message: Msg }) {
  if (!message) return null;
  return (
    <p className={message.ok ? "ok-text" : "error-text"} role="status">
      {message.text}
    </p>
  );
}

/** Voorbeeld van een eigen resultaat (wordt pas geladen als het in beeld komt). */
function Preview({ asset }: { asset: { path: string; kind: string } }) {
  const { backend } = useApp();
  const [src, setSrc] = useState<string | null>(null);
  const [err, setErr] = useState<string | null>(null);
  useEffect(() => {
    let alive = true;
    backend
      .creativePreview(asset.path)
      .then((s) => alive && setSrc(s))
      .catch((e) => alive && setErr(errorText(e)));
    return () => {
      alive = false;
    };
  }, [backend, asset.path]);
  if (err) return <p className="muted">{err}</p>;
  if (!src) return <p className="muted">Laden…</p>;
  return asset.kind === "video" ? (
    <video src={src} controls muted loop className="creative-media" aria-label={`Video ${fileName(asset.path)}`} />
  ) : (
    <img src={src} alt={`Resultaat ${fileName(asset.path)}`} className="creative-media" />
  );
}

function Queue({ jobs, onCancel, busy }: { jobs: CreativeJob[]; onCancel: (id: number) => void; busy: boolean }) {
  const active = jobs.filter((j) => j.state === "wachtrij" || j.state === "bezig");
  if (active.length === 0) return null;
  return (
    <section className="card" aria-label="Wachtrij">
      <h3>Wachtrij ({active.length})</h3>
      <ul className="stack">
        {active.map((j) => (
          <li key={j.id}>
            <span className={`badge ${STATE_LABEL[j.state][1]}`}>{STATE_LABEL[j.state][0]}</span> #{j.id} {j.kind}
            {j.model_id && j.model_id !== "ffmpeg" ? ` · ${j.model_id}` : ""} {j.created_by !== "gebruiker" && <span className="muted">(door {j.created_by})</span>}
            <progress max={1} value={j.progress} aria-label={`Voortgang #${j.id}`} />
            <span className="muted"> {j.message}</span>{" "}
            <button className="btn ghost" disabled={busy} onClick={() => onCancel(j.id)}>
              Annuleren
            </button>
          </li>
        ))}
      </ul>
    </section>
  );
}

function ModelSelect({ models, kind, value, onChange }: { models: CreativeModelStatus[]; kind: string; value: string; onChange: (id: string) => void }) {
  return (
    <label className="field">
      <span>Model</span>
      <select aria-label="Model" value={value} onChange={(e) => onChange(e.target.value)}>
        {models
          .filter((m) => m.model.kind === kind)
          .map((m) => (
            <option key={m.model.id} value={m.model.id}>
              {m.model.name}
              {m.installed ? "" : " (nog downloaden)"}
              {m.fits ? "" : " — past niet goed"}
            </option>
          ))}
      </select>
    </label>
  );
}

/** Eén formulier voor afbeeldingen en video's. */
function CreateForm({
  kind,
  overview,
  onCreated,
  initial,
  projectId,
}: {
  kind: "afbeelding" | "video";
  overview: CreativeOverview;
  onCreated: () => void;
  initial?: Partial<CreativeParams>;
  projectId: number | null;
}) {
  const { backend } = useApp();
  const firstModel = overview.models.find((m) => m.model.kind === kind && m.installed && m.fits) ?? overview.models.find((m) => m.model.kind === kind);
  const [modelId, setModelId] = useState(firstModel?.model.id ?? "");
  const [p, setP] = useState<CreativeParams>({ ...emptyParams(), ...initial });
  const [ratio, setRatio] = useState(kind === "video" ? "16:9" : "1:1");
  const { message, busy, run } = useAction(onCreated);
  useEffect(() => {
    if (initial) setP((old) => ({ ...old, ...initial }));
  }, [initial]);
  const status = overview.models.find((m) => m.model.id === modelId);
  const model = status?.model;
  const caps = model?.caps ?? [];
  const base = model ? (p.preset === "laag" ? model.low : p.preset === "hoog" ? model.high : model.medium) : null;
  const size = useMemo(() => {
    if (!base || !base.width) return null;
    if (kind === "video") return ratio === "9:16" ? { w: base.height, h: base.width } : { w: base.width, h: base.height };
    const r = RATIOS.find(([n]) => n === ratio)?.[1] ?? 1;
    return r >= 1 ? { w: base.width, h: round16(base.width / r) } : { w: round16(base.height * r), h: base.height };
  }, [base, ratio, kind]);
  const set = (patch: Partial<CreativeParams>) => setP({ ...p, ...patch });
  const pick = (field: "init_image" | "mask") =>
    run(async () => {
      const f = await backend.creativePickFile("afbeelding");
      if (f) set({ [field]: f });
    });

  if (!model) return <p className="muted">Geen model voor {kind} in de catalogus.</p>;
  return (
    <div className="stack">
      <div className="grid three">
        <ModelSelect models={overview.models} kind={kind} value={modelId} onChange={setModelId} />
        <label className="field">
          <span>Kwaliteit</span>
          <select aria-label="Kwaliteit" value={p.preset} onChange={(e) => set({ preset: e.target.value as CreativeParams["preset"] })}>
            <option value="laag">Laag (snel, weinig videogeheugen)</option>
            <option value="midden">Midden</option>
            <option value="hoog">Hoog (traag, veel videogeheugen)</option>
          </select>
        </label>
        <label className="field">
          <span>Verhouding</span>
          <select aria-label="Verhouding" value={ratio} onChange={(e) => setRatio(e.target.value)}>
            {(kind === "video" ? RATIOS.filter(([n]) => n === "16:9" || n === "9:16") : RATIOS).map(([n]) => (
              <option key={n} value={n}>
                {n}
              </option>
            ))}
          </select>
        </label>
      </div>
      {status && !status.installed && (
        <p className="card-note">
          {model.name} staat nog niet op deze computer ({gb(status.missing_bytes)} downloaden). Ga naar het tabblad Modellen.
        </p>
      )}
      {status && !status.fits && <p className="card-note">{status.fit_note}</p>}
      <label className="field">
        <span>Beschrijving</span>
        <textarea aria-label={kind === "video" ? "Beschrijving video" : "Beschrijving afbeelding"} rows={3} value={p.prompt} onChange={(e) => set({ prompt: e.target.value })} placeholder="Wat wil je zien? Engels werkt bij de meeste modellen het best." />
      </label>
      <div className="row">
        <button
          className="btn ghost"
          disabled={busy || !p.prompt.trim()}
          onClick={() =>
            run(async () => {
              set({ prompt: await backend.creativeImprovePrompt(p.prompt) });
              return "Beschrijving verbeterd door de Creative Director (pas gerust aan).";
            })
          }
        >
          <Wand2 size={14} aria-hidden /> Verbeter beschrijving
        </button>
      </div>
      <div className="grid three">
        {kind === "afbeelding" && (
          <label className="field">
            <span>Stijl</span>
            <select aria-label="Stijl" value={p.style} onChange={(e) => set({ style: e.target.value })}>
              {overview.styles.map((s) => (
                <option key={s.id} value={s.id}>
                  {s.label}
                </option>
              ))}
            </select>
          </label>
        )}
        {kind === "video" && (
          <>
            <label className="field">
              <span>Camerabeweging</span>
              <select aria-label="Camerabeweging" value={p.camera} onChange={(e) => set({ camera: e.target.value })}>
                {overview.camera.map((s) => (
                  <option key={s.id} value={s.id}>
                    {s.label}
                  </option>
                ))}
              </select>
            </label>
            <label className="field">
              <span>Beweging</span>
              <select aria-label="Beweging" value={p.motion} onChange={(e) => set({ motion: e.target.value })}>
                {overview.motion.map((s) => (
                  <option key={s.id} value={s.id}>
                    {s.label}
                  </option>
                ))}
              </select>
            </label>
          </>
        )}
        {kind === "afbeelding" && (
          <label className="field">
            <span>Varianten</span>
            <select aria-label="Varianten" value={p.count} onChange={(e) => set({ count: Number(e.target.value) })}>
              {[1, 2, 3, 4].map((n) => (
                <option key={n} value={n}>
                  {n}
                </option>
              ))}
            </select>
          </label>
        )}
      </div>
      {kind === "video" && (
        <p className="card-note">
          Camerabeweging en hoeveelheid beweging gaan mee als beschrijving; de videomodellen hebben geen aparte camerabesturing, dus het resultaat kan
          afwijken. Een eindbeeld kiezen kan met deze modellen nog niet.
        </p>
      )}
      {caps.includes("negatief") && (
        <label className="field">
          <span>Niet in beeld (negatief, optioneel)</span>
          <input aria-label="Negatieve beschrijving" value={p.negative} onChange={(e) => set({ negative: e.target.value })} />
        </label>
      )}
      {(caps.includes("beeld") || caps.includes("beeld-video")) && (
        <div className="row">
          <button className="btn ghost" disabled={busy} onClick={() => pick("init_image")}>
            {kind === "video" ? "Startbeeld kiezen" : "Referentiebeeld kiezen"}
          </button>
          {p.init_image && (
            <>
              <span className="muted">{fileName(p.init_image)}</span>
              <button className="btn ghost" onClick={() => set({ init_image: null, mask: null })}>
                Weghalen
              </button>
            </>
          )}
          {caps.includes("inpainting") && p.init_image && (
            <button className="btn ghost" disabled={busy} onClick={() => pick("mask")}>
              Masker kiezen (inpainting)
            </button>
          )}
          {p.mask && <span className="muted">masker: {fileName(p.mask)}</span>}
        </div>
      )}
      {kind === "video" && !caps.includes("beeld-video") && <p className="card-note">{model.name} kan alleen tekst-naar-video; kies Wan 2.2 voor beeld-naar-video.</p>}
      <details>
        <summary>Geavanceerd</summary>
        <div className="grid three">
          <label className="field">
            <span>Seed (leeg = willekeurig)</span>
            <input aria-label="Seed" inputMode="numeric" value={p.seed ?? ""} onChange={(e) => set({ seed: e.target.value.trim() ? Number(e.target.value) : null })} />
          </label>
          <label className="field">
            <span>Stappen (leeg = {base?.steps})</span>
            <input aria-label="Stappen" inputMode="numeric" value={p.steps ?? ""} onChange={(e) => set({ steps: e.target.value.trim() ? Number(e.target.value) : null })} />
          </label>
          <label className="field">
            <span>Sturing / CFG (leeg = {model.cfg_scale})</span>
            <input aria-label="Sturing" inputMode="decimal" value={p.cfg_scale ?? ""} onChange={(e) => set({ cfg_scale: e.target.value.trim() ? Number(e.target.value.replace(",", ".")) : null })} />
          </label>
          {kind === "video" && (
            <label className="field">
              <span>Aantal beelden (leeg = {base?.frames})</span>
              <input aria-label="Aantal beelden" inputMode="numeric" value={p.frames ?? ""} onChange={(e) => set({ frames: e.target.value.trim() ? Number(e.target.value) : null })} />
            </label>
          )}
          {kind === "afbeelding" && p.init_image && (
            <label className="field">
              <span>Hoeveel mag veranderen (0–1)</span>
              <input aria-label="Sterkte" inputMode="decimal" value={p.strength ?? ""} placeholder="0.75" onChange={(e) => set({ strength: e.target.value.trim() ? Number(e.target.value.replace(",", ".")) : null })} />
            </label>
          )}
        </div>
      </details>
      <div className="row">
        <button
          className="btn primary"
          disabled={busy || !p.prompt.trim() || !status?.installed}
          onClick={() =>
            run(async () => {
              const j = await backend.creativeCreate(kind, modelId, { ...p, width: size?.w ?? null, height: size?.h ?? null }, projectId, null);
              return `Opdracht #${j.id} staat in de wachtrij${size ? ` (${size.w}×${size.h})` : ""}.`;
            })
          }
        >
          {kind === "video" ? "Video maken" : "Afbeelding maken"}
        </button>
        {!overview.engine && <span className="muted">Installeer eerst de AI-motor (tabblad Modellen).</span>}
      </div>
      <Status message={message} />
    </div>
  );
}

function Results({ jobs, kind, onUseAsStart, onUpscale }: { jobs: CreativeJob[]; kind: string; onUseAsStart?: (path: string) => void; onUpscale?: (path: string) => void }) {
  const { backend } = useApp();
  // Bij afbeeldingen ook de opgeschaalde versies tonen.
  const kinds = kind === "afbeelding" ? ["afbeelding", "opschalen"] : [kind];
  const done = jobs.filter((j) => kinds.includes(j.kind) && (j.state === "klaar" || j.state === "mislukt")).slice(0, 8);
  if (done.length === 0) return <p className="muted">Nog geen resultaten.</p>;
  return (
    <div className="creative-grid">
      {done.map((j) =>
        j.state === "mislukt" ? (
          <div key={j.id} className="signal">
            <span className="badge danger">Mislukt</span> #{j.id}
            <p className="pre-line">{j.message}</p>
          </div>
        ) : (
          j.outputs.map((path) => (
            <figure key={path} className="signal">
              <Preview asset={{ path, kind: kind === "video" ? "video" : "afbeelding" }} />
              <figcaption className="card-note">
                {String(j.params.prompt ?? "").slice(0, 120)} · seed {String(j.params.seed ?? "?")} · {j.message}
              </figcaption>
              <div className="row">
                <button className="btn ghost" onClick={() => backend.creativeOpen(path)}>
                  Openen
                </button>
                {onUseAsStart && (
                  <button className="btn ghost" onClick={() => onUseAsStart(path)}>
                    Naar video
                  </button>
                )}
                {onUpscale && (
                  <button className="btn ghost" onClick={() => onUpscale(path)}>
                    4× groter
                  </button>
                )}
              </div>
            </figure>
          ))
        ),
      )}
    </div>
  );
}

function ModelsTab({ overview, jobs, reload }: { overview: CreativeOverview; jobs: CreativeJob[]; reload: (refresh?: boolean) => void }) {
  const { backend } = useApp();
  const { message, busy, run } = useAction(() => reload());
  const hw = overview.hardware;
  const downloading = (kind: string, id: string) => jobs.find((j) => j.kind === kind && j.model_id === id && (j.state === "wachtrij" || j.state === "bezig"));
  const engineJob = downloading("motor", "");
  const tierLabel = { processor: "Alleen processor (traag)", laag: "Laag (tot ±6 GB)", midden: "Midden (±6–12 GB)", hoog: "Hoog (12 GB of meer)" }[overview.tier];
  return (
    <div className="stack">
      <section className="card" aria-label="Deze computer">
        <h3>Deze computer</h3>
        <ul className="stack">
          <li>
            Systeem: {hw.os} ({hw.arch})
          </li>
          <li>
            Videokaart:{" "}
            {hw.gpus.length === 0
              ? hw.unified_memory
                ? "Apple Silicon (gedeeld geheugen)"
                : "geen gevonden"
              : hw.gpus.map((g) => `${g.name} (${g.vram_mb === null ? "geheugen onbekend" : `${Math.round(g.vram_mb / 1024)} GB`})`).join(", ")}
          </li>
          <li>Werkgeheugen: {hw.ram_mb === null ? "onbekend" : `${Math.round(hw.ram_mb / 1024)} GB`}</li>
          <li>Vrije schijfruimte: {hw.free_disk_mb === null ? "onbekend" : `${Math.round(hw.free_disk_mb / 1024)} GB`}</li>
          <li>
            Klasse: <strong>{tierLabel}</strong> · motorversie: {overview.variant}
          </li>
        </ul>
        <button className="btn ghost" disabled={busy} onClick={() => run(async () => (reload(true), "Opnieuw gemeten."))}>
          Opnieuw meten
        </button>
      </section>

      <section className="card" aria-label="AI-motor">
        <h3>AI-motor (stable-diffusion.cpp, {overview.engine_license})</h3>
        {overview.engine ? (
          <p>
            Geïnstalleerd: versie {overview.engine.version} ({overview.engine.variant}), {formatDateTime(overview.engine.installed_at)}.
          </p>
        ) : (
          <p className="muted">
            Nog niet geïnstalleerd. De motor is één gratis programma (geen Python of CUDA zelf installeren). ARNET haalt de versie die bij deze computer past
            bij GitHub ({overview.variant}, meestal 50–600 MB) en installeert die pas na een controle van het controlegetal (sha256).
          </p>
        )}
        <div className="row">
          <button
            className="btn primary"
            disabled={busy || !!engineJob}
            onClick={() =>
              run(async () => {
                await backend.creativeDownload("motor", "");
                return "Motor wordt gedownload; de voortgang staat in de wachtrij.";
              })
            }
          >
            {overview.engine ? "Motor bijwerken" : "Motor installeren"}
          </button>
          {engineJob && <span className="muted">{engineJob.message}</span>}
        </div>
      </section>

      <section className="card" aria-label="Modellen">
        <h3>Modellen</h3>
        <p className="muted">
          Open modellen; alle hieronder mogen zakelijk gebruikt worden (zie licentie). Downloaden gebeurt alleen als jij op de knop drukt; elk bestand wordt
          gecontroleerd. Map: {overview.models_dir}
        </p>
        <ul className="stack">
          {overview.models.map((s) => {
            const job = downloading("model", s.model.id);
            return (
              <li key={s.model.id} className="signal">
                <strong>{s.model.name}</strong> <span className="badge off">{s.model.kind}</span>{" "}
                {s.installed ? <span className="badge ok">Op deze computer</span> : <span className="badge off">{gb(s.missing_bytes)} te downloaden</span>}{" "}
                {!s.fits && <span className="badge danger">Past niet goed</span>}
                <p>{s.model.description}</p>
                <p className="card-note">
                  Licentie: {s.model.license} — {s.model.license_note} · {s.fit_note} · totaal {gb(s.total_bytes)}
                </p>
                <div className="row">
                  {!s.installed && (
                    <button
                      className="btn primary"
                      disabled={busy || !!job}
                      onClick={() =>
                        run(async () => {
                          if (!window.confirm(`${s.model.name} downloaden (${gb(s.missing_bytes)})? Dit kan lang duren en neemt schijfruimte in.`)) return;
                          await backend.creativeDownload("model", s.model.id);
                          return `${s.model.name} wordt gedownload; de voortgang staat in de wachtrij.`;
                        })
                      }
                    >
                      Downloaden ({gb(s.missing_bytes)})
                    </button>
                  )}
                  {s.installed && (
                    <button className="btn ghost" disabled={busy} onClick={() => run(async () => `${gb(await backend.creativeModelRemove(s.model.id))} vrijgemaakt.`)}>
                      Verwijderen
                    </button>
                  )}
                  {job && (
                    <>
                      <progress max={1} value={job.progress} aria-label={`Download ${s.model.name}`} /> <span className="muted">{job.message}</span>
                    </>
                  )}
                </div>
              </li>
            );
          })}
        </ul>
      </section>
      <Status message={message} />
    </div>
  );
}

function ProjectsTab({ overview, jobs }: { overview: CreativeOverview; jobs: CreativeJob[] }) {
  const { backend, focus } = useApp();
  const projects = usePolled(useCallback(() => backend.creativeProjects(), [backend]), 10000);
  // Geopend vanuit Projecten (B73): meteen dat project kiezen.
  const [current, setCurrent] = useState<number | null>(focus?.startsWith("project:") ? Number(focus.slice(8)) || null : null);
  const [scenes, setScenes] = useState<CreativeScene[]>([]);
  const [form, setForm] = useState({ name: "", brief: "" });
  const [script, setScript] = useState("");
  const [publication, setPublication] = useState<string | null>(null);
  const loadScenes = useCallback(async () => {
    if (current !== null) setScenes(await backend.creativeScenes(current));
  }, [backend, current]);
  // Na een knop alleen de projectlijst verversen; scènes worden alleen bij kiezen/opslaan opnieuw geladen,
  // zodat niet-opgeslagen wijzigingen blijven staan.
  const { message, busy, run } = useAction(() => projects.reload());
  useEffect(() => {
    void loadScenes();
  }, [loadScenes]);
  // Klaar met een scènebeeld of -video: alleen die paden bijwerken, zodat niet-opgeslagen wijzigingen blijven staan.
  const finishedForScenes = jobs.filter((j) => j.scene_id !== null && j.state === "klaar").length;
  useEffect(() => {
    if (current === null || finishedForScenes === 0) return;
    backend
      .creativeScenes(current)
      .then((fresh) =>
        setScenes((old) =>
          old.map((s) => {
            const f = fresh.find((x) => x.id === s.id);
            return f ? { ...s, image_path: f.image_path, video_path: f.video_path } : s;
          }),
        ),
      )
      .catch(() => undefined);
  }, [backend, current, finishedForScenes]);
  const imageModel = overview.models.find((m) => m.model.kind === "afbeelding" && m.installed)?.model.id;
  const videoModel = overview.models.find((m) => m.model.kind === "video" && m.installed && m.model.caps.includes("beeld-video"))?.model.id ?? overview.models.find((m) => m.model.kind === "video" && m.installed)?.model.id;
  const setScene = (i: number, patch: Partial<CreativeScene>) => setScenes(scenes.map((s, j) => (j === i ? { ...s, ...patch } : s)));
  const move = (i: number, d: number) => {
    const n = [...scenes];
    const [x] = n.splice(i, 1);
    n.splice(Math.max(0, Math.min(n.length, i + d)), 0, x);
    setScenes(n);
  };
  const project = projects.data?.find((p) => p.id === current);
  return (
    <div className="stack">
      <div className="grid three">
        <label className="field">
          <span>Nieuw project</span>
          <input aria-label="Projectnaam" value={form.name} onChange={(e) => setForm({ ...form, name: e.target.value })} placeholder="bijv. Zomercampagne" />
        </label>
        <label className="field">
          <span>Doel (optioneel)</span>
          <input aria-label="Projectdoel" value={form.brief} onChange={(e) => setForm({ ...form, brief: e.target.value })} />
        </label>
        <div className="row">
          <button
            className="btn primary"
            disabled={busy || !form.name.trim()}
            onClick={() =>
              run(async () => {
                const p = await backend.creativeProjectCreate(form.name, form.brief);
                setForm({ name: "", brief: "" });
                setCurrent(p.id);
                return `Project "${p.name}" gemaakt.`;
              })
            }
          >
            Project maken
          </button>
        </div>
      </div>
      {projects.data && projects.data.length > 0 && (
        <label className="field">
          <span>Project</span>
          <select aria-label="Kies project" value={current ?? ""} onChange={(e) => setCurrent(e.target.value ? Number(e.target.value) : null)}>
            <option value="">— kies —</option>
            {projects.data.map((p: CreativeProject) => (
              <option key={p.id} value={p.id}>
                {p.name}
              </option>
            ))}
          </select>
        </label>
      )}
      {project && (
        <section className="card" aria-label={`Project ${project.name}`}>
          <h3>Storyboard: {project.name}</h3>
          <label className="field">
            <span>Idee of script voor de Creative Director</span>
            <textarea aria-label="Script" rows={3} value={script} onChange={(e) => setScript(e.target.value)} />
          </label>
          <div className="row">
            <button
              className="btn ghost"
              disabled={busy || !script.trim()}
              onClick={() =>
                run(async () => {
                  const s = await backend.creativeStoryboard(project.id, script);
                  setScenes(s);
                  return `Storyboard met ${s.length} scène(s). Pas aan wat je wilt en sla op.`;
                })
              }
            >
              <Sparkles size={14} aria-hidden /> Storyboard maken
            </button>
            <button
              className="btn ghost"
              onClick={() =>
                setScenes([...scenes, { id: 0, project_id: project.id, position: scenes.length, title: `Scène ${scenes.length + 1}`, prompt: "", camera: "geen", seconds: 4, image_path: null, video_path: null, notes: "" }])
              }
            >
              Scène toevoegen
            </button>
          </div>
          <ol className="stack">
            {scenes.map((s, i) => (
              <li key={s.id || `nieuw-${i}`} className="signal">
                <div className="grid three">
                  <label className="field">
                    <span>Titel</span>
                    <input aria-label={`Titel scène ${i + 1}`} value={s.title} onChange={(e) => setScene(i, { title: e.target.value })} />
                  </label>
                  <label className="field">
                    <span>Camera</span>
                    <select aria-label={`Camera scène ${i + 1}`} value={s.camera || "geen"} onChange={(e) => setScene(i, { camera: e.target.value })}>
                      {overview.camera.map((c) => (
                        <option key={c.id} value={c.id}>
                          {c.label}
                        </option>
                      ))}
                    </select>
                  </label>
                  <label className="field">
                    <span>Seconden</span>
                    <input aria-label={`Seconden scène ${i + 1}`} inputMode="decimal" value={s.seconds} onChange={(e) => setScene(i, { seconds: Number(e.target.value.replace(",", ".")) || 0 })} />
                  </label>
                </div>
                <label className="field">
                  <span>Beschrijving</span>
                  <textarea aria-label={`Beschrijving scène ${i + 1}`} rows={2} value={s.prompt} onChange={(e) => setScene(i, { prompt: e.target.value })} />
                </label>
                {s.image_path && <Preview asset={{ path: s.image_path, kind: "afbeelding" }} />}
                {s.video_path && <Preview asset={{ path: s.video_path, kind: "video" }} />}
                <div className="row">
                  <button className="btn ghost" onClick={() => move(i, -1)} disabled={i === 0}>
                    Omhoog
                  </button>
                  <button className="btn ghost" onClick={() => move(i, 1)} disabled={i === scenes.length - 1}>
                    Omlaag
                  </button>
                  <button className="btn ghost" onClick={() => setScenes(scenes.filter((_, j) => j !== i))}>
                    Verwijderen
                  </button>
                  {s.id > 0 && imageModel && (
                    <button
                      className="btn ghost"
                      disabled={busy}
                      onClick={() =>
                        run(async () => {
                          const j = await backend.creativeCreate("afbeelding", imageModel, { ...emptyParams(), prompt: s.prompt, style: "film", width: 1024, height: 576 }, project.id, s.id);
                          return `Beeld voor "${s.title}" in de wachtrij (#${j.id}).`;
                        })
                      }
                    >
                      Beeld maken
                    </button>
                  )}
                  {s.id > 0 && videoModel && (
                    <button
                      className="btn ghost"
                      disabled={busy}
                      onClick={() =>
                        run(async () => {
                          const canStart = overview.models.find((m) => m.model.id === videoModel)?.model.caps.includes("beeld-video");
                          const j = await backend.creativeCreate("video", videoModel, { ...emptyParams(), prompt: s.prompt, camera: s.camera || "geen", init_image: canStart ? s.image_path : null }, project.id, s.id);
                          return `Video voor "${s.title}" in de wachtrij (#${j.id})${canStart && s.image_path ? ", vanaf het scènebeeld" : ""}.`;
                        })
                      }
                    >
                      Video maken
                    </button>
                  )}
                </div>
              </li>
            ))}
          </ol>
          {scenes.length > 0 && (!imageModel || !videoModel) && <p className="card-note">Download eerst een beeld- en videomodel (tabblad Modellen) om scènes te maken.</p>}
          <div className="row">
            <button className="btn primary" disabled={busy || scenes.length === 0} onClick={() => run(async () => {
              const saved = await backend.creativeScenesSave(project.id, scenes);
              setScenes(saved);
              return `${saved.length} scène(s) opgeslagen.`;
            })}>
              Storyboard opslaan
            </button>
            <button
              className="btn ghost"
              disabled={busy || scenes.filter((s) => s.video_path).length < 2}
              onClick={() =>
                run(async () => {
                  const inputs = scenes.map((s) => s.video_path).filter((v): v is string => !!v);
                  const j = await backend.creativeMontage({ action: "samenvoegen", inputs, start: 0, end: 0, width: 1280, height: 720, fps: 24, audio: null, title: project.name }, project.id);
                  return `Scènes worden samengevoegd (#${j.id}).`;
                })
              }
            >
              Scènes samenvoegen
            </button>
            <button
              className="btn ghost"
              disabled={busy}
              onClick={() =>
                run(async () => {
                  const v = await backend.creativePublication(`${project.name}. ${project.brief} ${scenes.map((s) => s.title).join(", ")}`);
                  setPublication(`Titels: ${v.titels.join(" / ")}\n${v.beschrijving}\n${v.hashtags.join(" ")}`);
                })
              }
            >
              Titels en tekst voorstellen
            </button>
            <button
              className="btn ghost"
              disabled={busy}
              onClick={() =>
                run(async () => {
                  if (!window.confirm(`Project "${project.name}" verwijderen? De gemaakte bestanden blijven bewaard.`)) return;
                  await backend.creativeProjectDelete(project.id);
                  setCurrent(null);
                  setScenes([]);
                  return "Project verwijderd (bestanden blijven bewaard).";
                })
              }
            >
              Project verwijderen
            </button>
          </div>
          {publication && <p className="pre-line signal">{publication}</p>}
        </section>
      )}
      <Status message={message} />
    </div>
  );
}

function MontageTab({ overview, assets, onDone }: { overview: CreativeOverview; assets: CreativeAsset[]; onDone: () => void }) {
  const { backend } = useApp();
  const videos = assets.filter((a) => a.kind === "video" && a.exists);
  const [action, setAction] = useState("samenvoegen");
  const [chosen, setChosen] = useState<string[]>([]);
  const [range, setRange] = useState({ start: "0", end: "3" });
  const [audio, setAudio] = useState<string | null>(null);
  const [title, setTitle] = useState("");
  const { message, busy, run } = useAction(onDone);
  const toggle = (p: string) => setChosen(chosen.includes(p) ? chosen.filter((x) => x !== p) : action === "samenvoegen" ? [...chosen, p] : [p]);
  return (
    <div className="stack">
      <p className="muted">Monteren gebeurt met FFmpeg op deze computer. "Groter" en "Vloeiender" zijn bewerkingen van FFmpeg, géén AI.</p>
      <label className="field">
        <span>Wat wil je doen?</span>
        <select aria-label="Montage" value={action} onChange={(e) => (setAction(e.target.value), setChosen([]))}>
          {overview.montage.map((m) => (
            <option key={m.id} value={m.id}>
              {m.label}
            </option>
          ))}
        </select>
      </label>
      {videos.length === 0 && <p className="muted">Nog geen video's in de bibliotheek.</p>}
      <ul className="stack">
        {videos.map((v) => (
          <li key={v.path}>
            <label className="row">
              <input type="checkbox" checked={chosen.includes(v.path)} onChange={() => toggle(v.path)} aria-label={`Kies ${fileName(v.path)}`} />
              {chosen.includes(v.path) && action === "samenvoegen" && <span className="badge ok">{chosen.indexOf(v.path) + 1}</span>}
              {fileName(v.path)} <span className="muted">{v.prompt.slice(0, 60)}</span>
            </label>
          </li>
        ))}
      </ul>
      {action === "inkorten" && (
        <div className="grid three">
          <label className="field">
            <span>Begin (s)</span>
            <input aria-label="Begin" value={range.start} onChange={(e) => setRange({ ...range, start: e.target.value })} />
          </label>
          <label className="field">
            <span>Eind (s)</span>
            <input aria-label="Eind" value={range.end} onChange={(e) => setRange({ ...range, end: e.target.value })} />
          </label>
        </div>
      )}
      {action === "muziek" && (
        <div className="row">
          <button className="btn ghost" onClick={() => run(async () => setAudio(await backend.creativePickFile("muziek")))}>
            Muziek kiezen
          </button>
          {audio && <span className="muted">{fileName(audio)} (zorg zelf dat je de rechten hebt)</span>}
        </div>
      )}
      <label className="field">
        <span>Titel (voor de bestandsnaam)</span>
        <input aria-label="Titel montage" value={title} onChange={(e) => setTitle(e.target.value)} />
      </label>
      <button
        className="btn primary"
        disabled={busy || chosen.length === 0}
        onClick={() =>
          run(async () => {
            const j = await backend.creativeMontage(
              { action, inputs: chosen, start: Number(range.start.replace(",", ".")), end: Number(range.end.replace(",", ".")), width: 1280, height: 720, fps: 24, audio, title },
              null,
            );
            return `Montage #${j.id} staat in de wachtrij.`;
          })
        }
      >
        Uitvoeren
      </button>
      <Status message={message} />
    </div>
  );
}

function LibraryTab({ assets }: { assets: CreativeAsset[] }) {
  const { backend } = useApp();
  const [open, setOpen] = useState<string | null>(null);
  return (
    <div className="stack">
      <div className="row">
        <button className="btn ghost" onClick={() => backend.creativeOpenFolder()}>
          <FolderOpen size={14} aria-hidden /> Map openen
        </button>
      </div>
      {assets.length === 0 && <p className="muted">Nog niets gemaakt.</p>}
      <table className="log-table">
        <thead>
          <tr>
            <th>Bestand</th>
            <th>Soort</th>
            <th>Beschrijving</th>
            <th>Gemaakt</th>
          </tr>
        </thead>
        <tbody>
          {assets.map((a) => (
            <tr key={a.path}>
              <td>
                <button className="link" onClick={() => setOpen(open === a.path ? null : a.path)} aria-expanded={open === a.path}>
                  {fileName(a.path)}
                </button>
                {!a.exists && <span className="badge danger">verplaatst of verwijderd</span>}
                {open === a.path && a.exists && (
                  <div className="stack">
                    <Preview asset={a} />
                    <button className="btn ghost" onClick={() => backend.creativeOpen(a.path)}>
                      Openen
                    </button>
                  </div>
                )}
              </td>
              <td>{a.kind}</td>
              <td>{a.prompt.slice(0, 80)}</td>
              <td>{formatDateTime(a.created_at)}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

/** Creative Studio (B65): afbeeldingen en video's maken op de eigen computer, gratis. */
export function Creative() {
  const { backend, focus } = useApp();
  const [tab, setTab] = useState<Tab>(focus?.startsWith("project:") ? "projecten" : "afbeeldingen");
  const [overview, setOverview] = useState<CreativeOverview | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [videoStart, setVideoStart] = useState<Partial<CreativeParams> | undefined>(undefined);
  const jobs = usePolled(useCallback(() => backend.creativeJobs(100), [backend]), 2000);
  const assets = usePolled(useCallback(() => backend.creativeAssets(300), [backend]), 5000);
  const { message, busy, run } = useAction(() => jobs.reload());
  const load = useCallback(
    (refresh = false) =>
      backend
        .creativeOverview(refresh)
        .then((o) => (setOverview(o), setError(null)))
        .catch((e) => setError(errorText(e))),
    [backend],
  );
  useEffect(() => {
    void load();
  }, [load]);
  // Na een afgeronde download het overzicht verversen.
  const finishedDownloads = (jobs.data ?? []).filter((j) => (j.kind === "motor" || j.kind === "model") && j.state === "klaar").length;
  useEffect(() => {
    if (finishedDownloads > 0) void load();
  }, [finishedDownloads, load]);

  if (!overview) return <section className="card">{error ? <p className="error-text">{error}</p> : <p className="muted">Laden…</p>}</section>;
  const list = jobs.data ?? [];
  const gpu = overview.hardware.gpus[0];
  const upscaler = overview.models.find((m) => m.model.kind === "opschalen" && m.installed);
  return (
    <div className="stack">
      <section className="card">
        <h2 className="section-title">
          <Sparkles size={18} aria-hidden /> Creative Studio
        </h2>
        <p className="muted">
          Afbeeldingen en video's maken met open AI-modellen op je eigen computer: geen abonnement en geen betaalde credits. Stroom, hardware en de eerste
          downloads zijn voor jezelf. Na het downloaden werkt het zonder internet.
        </p>
        <p>
          <span className={`badge ${overview.engine ? "ok" : "off"}`}>Motor: {overview.engine ? `geïnstalleerd (${overview.engine.variant})` : "niet geïnstalleerd"}</span>{" "}
          <span className="badge off">
            {gpu ? `${gpu.name}${gpu.vram_mb ? ` · ${Math.round(gpu.vram_mb / 1024)} GB` : ""}` : overview.hardware.unified_memory ? "Apple Silicon" : "Geen videokaart gevonden"}
          </span>{" "}
          <span className="badge off">{overview.models.filter((m) => m.installed).length} model(len) op deze computer</span>
        </p>
        <div className="row" role="tablist">
          {TABS.map(([id, label, Icon]) => (
            <button key={id} role="tab" aria-selected={tab === id} className={`btn ${tab === id ? "primary" : "ghost"}`} onClick={() => setTab(id)}>
              <Icon size={14} aria-hidden /> {label}
            </button>
          ))}
        </div>
      </section>

      <Queue jobs={list} busy={busy} onCancel={(id) => run(async () => `Opdracht #${(await backend.creativeCancel(id)).id}: ${(await backend.creativeJobs(100)).find((j) => j.id === id)?.message ?? "gestopt"}.`)} />
      <Status message={message} />

      <section className="card">
        {tab === "afbeeldingen" && (
          <div className="stack">
            <CreateForm kind="afbeelding" overview={overview} onCreated={() => jobs.reload()} projectId={null} />
            <h3>Laatste afbeeldingen</h3>
            <Results
              jobs={list}
              kind="afbeelding"
              onUseAsStart={(path) => {
                setVideoStart({ init_image: path });
                setTab("videos");
              }}
              onUpscale={
                upscaler
                  ? (path) =>
                      run(async () => {
                        const j = await backend.creativeCreate("opschalen", upscaler.model.id, { ...emptyParams(), init_image: path }, null, null);
                        return `Opschalen in de wachtrij (#${j.id}).`;
                      })
                  : undefined
              }
            />
          </div>
        )}
        {tab === "videos" && (
          <div className="stack">
            <CreateForm kind="video" overview={overview} onCreated={() => jobs.reload()} initial={videoStart} projectId={null} />
            <h3>Laatste video's</h3>
            <Results jobs={list} kind="video" />
          </div>
        )}
        {tab === "projecten" && <ProjectsTab overview={overview} jobs={list} />}
        {tab === "montage" && <MontageTab overview={overview} assets={assets.data ?? []} onDone={() => jobs.reload()} />}
        {tab === "bibliotheek" && <LibraryTab assets={assets.data ?? []} />}
        {tab === "modellen" && <ModelsTab overview={overview} jobs={list} reload={(refresh) => void load(refresh)} />}
      </section>
    </div>
  );
}
