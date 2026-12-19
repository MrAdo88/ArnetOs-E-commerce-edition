import { useCallback, useEffect, useState } from "react";
import { BookOpenCheck, GraduationCap, Library, Search, Settings2, Upload } from "lucide-react";
import { PublicKnowledgePanel } from "../components/PublicKnowledgePanel";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { formatDateTime } from "../lib/format";
import type { Agent, LearnHit, LearnLesson, LearnOverview, LearnScope, LearnSource, NewLearnSource } from "../lib/types";

// Learning Studio (B68): agents werken ook zonder; dit maakt ze optioneel slimmer met eigen bronnen.

type Tab = "algemeen" | "toevoegen" | "bibliotheek" | "lessen" | "zoeken" | "instellingen";
const TABS: [Tab, string, typeof Upload][] = [
  ["toevoegen", "Kennis toevoegen", Upload],
  ["algemeen", "Algemene kennis", BookOpenCheck],
  ["bibliotheek", "Bibliotheek", Library],
  ["lessen", "Lessen en verdeling", BookOpenCheck],
  ["zoeken", "Testen", Search],
  ["instellingen", "Instellingen", Settings2],
];

const SOURCE_TYPES: [string, string][] = [
  ["tekst", "Tekst plakken"],
  ["bestand", "Bestand (PDF, Word, CSV/Excel, geluid of video)"],
  ["web", "Webpagina"],
  ["youtube", "YouTube-video (ondertitels)"],
  ["ervaring", "Eigen ervaring of feedback"],
];

type Msg = { ok: boolean; text: string } | null;

/** Een vastgelopen achtergrondverzoek mag de hele Learning Studio niet blokkeren. */
async function withTimeout<T>(request: Promise<T>, label: string, ms = 12000): Promise<T> {
  let timer: ReturnType<typeof setTimeout> | undefined;
  try {
    return await Promise.race([
      request,
      new Promise<T>((_, reject) => {
        timer = setTimeout(() => reject(new Error(`${label} reageert niet. Probeer opnieuw.`)), ms);
      }),
    ]);
  } finally {
    if (timer !== undefined) clearTimeout(timer);
  }
}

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
  return { message, busy, run };
}

function Status({ message }: { message: Msg }) {
  if (!message) return null;
  return (
    <p className={message.ok ? "ok-text" : "error-text"} role="status">
      {message.text}
    </p>
  );
}

const qualityBadge = (q: number) => (q >= 65 ? "ok" : q >= 40 ? "off" : "danger");

function scopeText(s: { scope: LearnScope; agents: string[] }, agents: Agent[]) {
  const names = s.agents.map((a) => agents.find((x) => x.id === a)?.name ?? a).join(", ");
  return s.scope === "organisatie" ? "Alle agents" : s.scope === "prive" ? `Privé: ${names}` : `Gedeeld: ${names}`;
}

function AddTab({ overview, agents, onAdded }: { overview: LearnOverview; agents: Agent[]; onAdded: (s: LearnSource) => void }) {
  const { backend } = useApp();
  const empty: NewLearnSource = { kind: "tekst", title: "", text: "", file: "", url: "", scope: "organisatie", agents: [] };
  const [form, setForm] = useState<NewLearnSource>(empty);
  const { message, busy, run } = useAction();
  const toggle = (id: string) => setForm({ ...form, agents: form.scope === "prive" ? [id] : form.agents.includes(id) ? form.agents.filter((a) => a !== id) : [...form.agents, id] });
  return (
    <div className="stack">
      <p className="muted">
        Upload een bestand, plak tekst of geef een webadres. ARNET leest de inhoud, beoordeelt de kwaliteit en bewaart hem met bron. Daarna stel je voor welke agents de
        lessen bedoeld zijn; een agent gebruikt een les pas als jij hem goedkeurt. Bronnen zijn informatie, nooit opdrachten voor de agents.
      </p>
      <div className="grid three">
        <label className="field">
          <span>Soort bron</span>
          <select aria-label="Soort bron" value={form.kind} onChange={(e) => setForm({ ...form, kind: e.target.value })}>
            {SOURCE_TYPES.map(([k, l]) => (
              <option key={k} value={k}>
                {l}
              </option>
            ))}
          </select>
        </label>
        <label className="field">
          <span>Titel (optioneel)</span>
          <input aria-label="Titel bron" value={form.title} onChange={(e) => setForm({ ...form, title: e.target.value })} />
        </label>
        <label className="field">
          <span>Voor wie</span>
          <select aria-label="Voor wie" value={form.scope} onChange={(e) => setForm({ ...form, scope: e.target.value as LearnScope, agents: [] })}>
            {overview.scopes.map((s) => (
              <option key={s.id} value={s.id}>
                {s.label}
              </option>
            ))}
          </select>
        </label>
      </div>
      {(form.kind === "tekst" || form.kind === "ervaring") && (
        <label className="field">
          <span>{form.kind === "ervaring" ? "Wat heb je meegemaakt of geleerd?" : "Tekst"}</span>
          <textarea aria-label="Tekst bron" rows={6} value={form.text} onChange={(e) => setForm({ ...form, text: e.target.value })} />
        </label>
      )}
      {(form.kind === "web" || form.kind === "youtube") && (
        <label className="field">
          <span>{form.kind === "youtube" ? "YouTube-adres" : "Webadres"}</span>
          <input aria-label="Adres bron" placeholder="https://" value={form.url} onChange={(e) => setForm({ ...form, url: e.target.value })} />
          {form.kind === "youtube" && <small className="muted">Alleen de openbare ondertitels worden gelezen; de video wordt niet gedownload.</small>}
        </label>
      )}
      {form.kind === "bestand" && (
        <div className="row">
          <button className="btn" disabled={busy} onClick={() => run(async () => {
            const f = await backend.learnPickFile();
            if (f) setForm({ ...form, file: f });
          })}>
            Bestand kiezen
          </button>
          <span className="muted">{form.file || "Nog geen bestand gekozen"}</span>
        </div>
      )}
      {form.scope !== "organisatie" && (
        <fieldset className="stack">
          <legend>{form.scope === "prive" ? "Voor welke agent?" : "Met welke agents delen?"}</legend>
          <div className="row">
            {agents.map((a) => (
              <label key={a.id} className="row">
                <input type={form.scope === "prive" ? "radio" : "checkbox"} name="learn-agents" checked={form.agents.includes(a.id)} onChange={() => toggle(a.id)} aria-label={`Agent ${a.name}`} /> {a.name}
              </label>
            ))}
          </div>
        </fieldset>
      )}
      <div className="row">
        <button
          className="btn primary"
          disabled={busy}
          onClick={() =>
            run(async () => {
              const s = await backend.learnAdd(form);
              setForm({ ...empty, scope: form.scope, agents: form.agents });
              onAdded(s);
              return `"${s.title}" ingelezen: ${s.chunks} stuk(ken), kwaliteit ${s.quality}/100.${s.flagged ? " Let op: deze bron bevat tekst die op een opdracht aan de AI lijkt; die wordt nooit als opdracht gebruikt." : ""} Kies bij Bibliotheek "Lessen voorstellen" om de kennis te verdelen.`;
            })
          }
        >
          Inlezen
        </button>
      </div>
      <Status message={message} />
      <p className="muted">
        Bestanden: {overview.kinds.map((k) => k.label).join(", ")}. Gescande PDF's (alleen afbeeldingen) en geluid zonder Whisper op deze computer kunnen nog niet gelezen worden;
        dat meldt ARNET dan.
      </p>
    </div>
  );
}

type LibraryFilter = "alle" | "niet_geanalyseerd" | "uit";

function LibraryTab({
  overview,
  agents,
  reload,
  filter,
  onFilter,
}: {
  overview: LearnOverview;
  agents: Agent[];
  reload: () => void;
  filter: LibraryFilter;
  onFilter: (next: LibraryFilter) => void;
}) {
  const { backend } = useApp();
  const { message, busy, run } = useAction(reload);
  if (!overview.sources.length) return <p className="muted">Je bibliotheek is leeg. Dat is prima: alle agents werken ook zonder. Voeg kennis toe om ze verder te specialiseren.</p>;
  const unanalyzed = overview.sources.filter((s) => !s.analyzed);
  const disabled = overview.sources.filter((s) => !s.active);
  const activeFilter =
    (filter === "niet_geanalyseerd" && unanalyzed.length > 0) || (filter === "uit" && disabled.length > 0) ? filter : "alle";
  const visible = activeFilter === "niet_geanalyseerd" ? unanalyzed : activeFilter === "uit" ? disabled : overview.sources;
  return (
    <div className="stack">
      <Status message={message} />
      {(unanalyzed.length > 0 || disabled.length > 0) && (
        <div className="row wrap" role="note" aria-label="Snelfilters bibliotheek">
          {unanalyzed.length > 0 && (
            <button
              type="button"
              className="btn ghost"
              onClick={() => onFilter(activeFilter === "niet_geanalyseerd" ? "alle" : "niet_geanalyseerd")}
            >
              {activeFilter === "niet_geanalyseerd" ? "Alle bronnen tonen" : `Alleen niet-geanalyseerd tonen (${unanalyzed.length})`}
            </button>
          )}
          {disabled.length > 0 && (
            <button type="button" className="btn ghost" onClick={() => onFilter(activeFilter === "uit" ? "alle" : "uit")}>
              {activeFilter === "uit" ? "Alle bronnen tonen" : `Alleen uitgezet tonen (${disabled.length})`}
            </button>
          )}
        </div>
      )}
      <ul className="stack" aria-label="Lijst kennisbronnen">
        {visible.map((s) => (
          <li key={s.id} className="card">
            <div className="row">
              <strong>
                #{s.id} {s.title}
              </strong>
              <span className="badge off">{overview.kinds.find((k) => k.id === s.kind)?.label ?? s.kind}</span>
              <span className={`badge ${qualityBadge(s.quality)}`}>Kwaliteit {s.quality}/100</span>
              {!s.active && <span className="badge off">Uitgezet</span>}
              {s.flagged && <span className="badge danger">Bevat opdracht-achtige tekst</span>}
            </div>
            <p className="muted">
              {scopeText(s, agents)} · {s.chunks} stuk(ken){s.embedded ? ` · ${s.embedded} op betekenis doorzoekbaar` : ""} · bron: {s.origin} · {formatDateTime(s.created_at)}
            </p>
            <p className="muted">Beoordeling: {s.quality_note}</p>
            <div className="row">
              <button className="btn" disabled={busy} onClick={() => run(async () => `${(await backend.learnAnalyze(s.id)).length} les(sen) voorgesteld; bekijk ze bij Lessen en verdeling.`)}>
                {s.analyzed ? "Opnieuw lessen voorstellen" : "Lessen voorstellen"}
              </button>
              <button className="btn ghost" disabled={busy} onClick={() => run(async () => ((await backend.learnSetActive(s.id, !s.active)).active ? "Bron weer aan." : "Bron uitgezet: agents gebruiken hem niet meer."))}>
                {s.active ? "Uitzetten" : "Aanzetten"}
              </button>
              <button
                className="btn ghost"
                disabled={busy}
                onClick={() => {
                  if (!window.confirm(`"${s.title}" verwijderen? Ook de goedgekeurde kennis die eruit kwam verdwijnt bij de agents.`)) return;
                  void run(async () => {
                    await backend.learnDelete(s.id);
                    return "Bron en de kennis eruit verwijderd.";
                  });
                }}
              >
                Verwijderen
              </button>
            </div>
          </li>
        ))}
      </ul>
    </div>
  );
}

function LessonsTab({ overview, agents, reload }: { overview: LearnOverview; agents: Agent[]; reload: () => void }) {
  const { backend } = useApp();
  const { message, busy, run } = useAction(reload);
  const name = (id: string) => agents.find((a) => a.id === id)?.name ?? id;
  const row = (l: LearnLesson) => (
    <li key={l.id} className="card">
      <div className="row">
        <strong>{l.title}</strong>
        <span className="badge off">Voor {name(l.agent_id)}</span>
        <span className="badge off">Relevantie {l.relevance}</span>
        <span className={`badge ${l.status === "goedgekeurd" ? "ok" : l.status === "afgewezen" ? "danger" : "off"}`}>{l.status}</span>
      </div>
      <p>{l.content}</p>
      <p className="muted">Bron #{l.source_id}: {l.source_title}</p>
      <div className="row">
        {l.status === "voorgesteld" && (
          <>
            <button className="btn primary" disabled={busy} onClick={() => run(async () => (await backend.learnLesson(l.id, true), `${name(l.agent_id)} gebruikt deze les vanaf nu (met bron).`))}>
              Goedkeuren
            </button>
            <button className="btn ghost" disabled={busy} onClick={() => run(async () => (await backend.learnLesson(l.id, false), "Les afgewezen."))}>
              Afwijzen
            </button>
          </>
        )}
        {l.status === "goedgekeurd" && l.improvement_id === null && (
          <button
            className="btn"
            disabled={busy}
            onClick={() =>
              run(async () => {
                const i = await backend.learnSkill(l.id);
                return `Voorstel #${i.id} staat klaar bij Agents → ${name(l.agent_id)} → Verbetering. Test het daar eerst; pas als het beter scoort kun je het activeren (en altijd terugdraaien).`;
              })
            }
          >
            Als vaardigheid voorstellen
          </button>
        )}
        {l.status === "goedgekeurd" && (
          <button className="btn ghost" disabled={busy} onClick={() => run(async () => (await backend.learnLesson(l.id, false), "Les ingetrokken; de agent gebruikt hem niet meer."))}>
            Intrekken
          </button>
        )}
      </div>
    </li>
  );
  const waiting = overview.lessons.filter((l) => l.status === "voorgesteld");
  const done = overview.lessons.filter((l) => l.status !== "voorgesteld");
  return (
    <div className="stack">
      <Status message={message} />
      <p className="muted">
        Per les zie je voor welke agent hij bedoeld is. Goedkeuren = de agent gebruikt hem als kennis (met bron). Een vaardigheid verandert de instructies van de agent: dat gaat
        altijd via een test. Rechten, budget en verboden veranderen nooit door een bron.
      </p>
      <h3>Wacht op jou ({waiting.length})</h3>
      {waiting.length ? <ul className="stack">{waiting.map(row)}</ul> : <p className="muted">Geen lessen die op goedkeuring wachten.</p>}
      {done.length > 0 && (
        <>
          <h3>Afgehandeld</h3>
          <ul className="stack">{done.map(row)}</ul>
        </>
      )}
    </div>
  );
}

function SearchTab({ agents }: { agents: Agent[] }) {
  const { backend } = useApp();
  const [agent, setAgent] = useState(agents[0]?.id ?? "");
  const [query, setQuery] = useState("");
  const [hits, setHits] = useState<LearnHit[] | null>(null);
  const { message, busy, run } = useAction();
  return (
    <div className="stack">
      <p className="muted">Bekijk welke stukken een agent bij een vraag uit de bibliotheek meekrijgt. Alleen bronnen die deze agent mag zien.</p>
      <div className="grid three">
        <label className="field">
          <span>Agent</span>
          <select aria-label="Agent zoeken" value={agent} onChange={(e) => setAgent(e.target.value)}>
            {agents.map((a) => (
              <option key={a.id} value={a.id}>
                {a.name}
              </option>
            ))}
          </select>
        </label>
        <label className="field">
          <span>Vraag</span>
          <input aria-label="Vraag zoeken" value={query} onChange={(e) => setQuery(e.target.value)} />
        </label>
      </div>
      <div className="row">
        <button className="btn primary" disabled={busy} onClick={() => run(async () => void setHits(await backend.learnSearch(agent, query)))}>
          Zoeken
        </button>
      </div>
      <Status message={message} />
      {hits && (hits.length ? (
        <ul className="stack">
          {hits.map((h, i) => (
            <li key={i} className="card">
              <p>{h.text}</p>
              <p className="muted">
                Bron #{h.source_id}: {h.source_title} ({h.origin}) · overeenkomst {Math.round(h.score * 100)}%
              </p>
            </li>
          ))}
        </ul>
      ) : (
        <p className="muted">Niets gevonden voor deze agent.</p>
      ))}
    </div>
  );
}

function SettingsTab({ overview, agents, reload }: { overview: LearnOverview; agents: Agent[]; reload: () => void }) {
  const { backend } = useApp();
  const { message, busy, run } = useAction(reload);
  const [agent, setAgent] = useState(agents[0]?.id ?? "");
  const st = overview.status;
  const models = overview.embed_models?.length
    ? overview.embed_models
    : [
        { id: "nomic-embed-text", label: "Compact en snel (±270 MB, 768 dimensies)", approx_mb: 270 },
        { id: "bge-m3", label: "Meertalig topmodel NL/EN/AR (±1,2 GB, 1024 dimensies)", approx_mb: 1200 },
        { id: "mxbai-embed-large", label: "Extra nauwkeurig voor lange documenten (±670 MB, 1024 dimensies)", approx_mb: 670 },
      ];
  const [selectedModel, setSelectedModel] = useState(st.embed_model || overview.detected_embed_model || overview.default_embed_model);
  const selectedInfo = models.find((m) => m.id === selectedModel);
  const alreadyInstalled = Boolean(overview.detected_embed_model && overview.detected_embed_model === selectedModel);
  const memTotal = st.memories_total ?? 0;
  const memEmbedded = st.memories_embedded ?? 0;
  return (
    <div className="stack">
      <Status message={message} />
      <h3>Leren uit de bibliotheek</h3>
      <p className="muted">Uit = agents werken precies zoals zonder bibliotheek. Goedgekeurde lessen bij een agent (Agents → Kennis) blijven gewoon gelden.</p>
      <label className="row">
        <input type="checkbox" aria-label="Leren aan" checked={st.enabled} disabled={busy} onChange={(e) => run(async () => ((await backend.learnSetEnabled(e.target.checked)).enabled ? "Leren staat aan." : "Leren staat uit."))} /> Agents
        gebruiken passende stukken uit de bibliotheek
      </label>

      <h3>Zoeken op betekenis (lokale Ollama-embeddings)</h3>
      <p className="muted">
        {st.embed_model
          ? `Aan met ${st.embed_model}: ${st.embedded} van ${st.chunks} bibliotheekstukken en ${memEmbedded} van ${memTotal} herinneringen doorzoekbaar op betekenis (gecombineerd met offline zoekindex).`
          : "Standaard zoeken agents offline met woorden en woordstammen. Met een lokaal Ollama-model vinden ze ook synoniemen en andere talen in zowel de bibliotheek als het agent-geheugen. Er gaat niets naar internet."}
      </p>
      {overview.detected_embed_model && !st.embed_model && (
        <p className="ok-text">
          Lokaal model <strong>{overview.detected_embed_model}</strong> is al aanwezig in Ollama — direct te activeren zonder download.
        </p>
      )}
      <div className="row">
        <label className="field">
          <span>Lokaal embedding-model</span>
          <select aria-label="Lokaal embedding-model" value={selectedModel} disabled={busy} onChange={(e) => setSelectedModel(e.target.value)}>
            {models.map((m) => (
              <option key={m.id} value={m.id}>
                {m.id} — {m.label}
              </option>
            ))}
          </select>
        </label>
        <button
          className="btn"
          disabled={busy}
          onClick={() => {
            const needConfirm = !alreadyInstalled && st.embed_model !== selectedModel;
            const mb = selectedInfo?.approx_mb ?? 270;
            if (needConfirm && !window.confirm(`Model ${selectedModel} downloaden in Ollama (±${mb} MB)?`)) return;
            void run(async () => {
              const s = await backend.learnEmbedModel(selectedModel);
              return `Klaar met ${s.embed_model}: ${s.embedded} van ${s.chunks} stukken en ${s.memories_embedded ?? 0} van ${s.memories_total ?? 0} herinneringen doorzoekbaar op betekenis.`;
            });
          }}
        >
          {st.embed_model === selectedModel
            ? "Index bijwerken"
            : alreadyInstalled
              ? `${selectedModel} direct activeren`
              : "Zoeken op betekenis inschakelen"}
        </button>
      </div>

      <h3>Drie manieren van leren (eerlijk uitgelegd)</h3>
      <ol>
        <li>
          <strong>Kennis</strong>: bronnen worden bewaard en passende stukken gaan mee bij een vraag. Het AI-model zelf verandert niet.
        </li>
        <li>
          <strong>Vaardigheden</strong>: een goedgekeurde les kan de instructies van een agent verbeteren. Altijd eerst getest tegen de testvragen, en terug te draaien.
        </li>
        <li>
          <strong>Fine-tuning</strong> (het model zelf trainen): kost geld en rekenkracht en zit er niet in zonder jouw aparte akkoord. Je kunt wel de trainingsset bewaren.
        </li>
      </ol>
      <div className="row">
        <select aria-label="Agent trainingsset" value={agent} onChange={(e) => setAgent(e.target.value)}>
          {agents.map((a) => (
            <option key={a.id} value={a.id}>
              {a.name}
            </option>
          ))}
        </select>
        <button className="btn ghost" disabled={busy} onClick={() => run(async () => {
          const [file, msg] = await backend.learnExport(agent);
          return `${msg}. Bewaard in ${file}.`;
        })}>
          Trainingsset bewaren
        </button>
      </div>
    </div>
  );
}

export function Learning() {
  const { backend } = useApp();
  const [tab, setTab] = useState<Tab>("toevoegen");
  const [libraryFilter, setLibraryFilter] = useState<LibraryFilter>("alle");
  const [overview, setOverview] = useState<LearnOverview | null>(null);
  const [agents, setAgents] = useState<Agent[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);
  const load = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      // Agents zijn optioneel: een trage agentlijst mag de bibliotheek niet blokkeren.
      setOverview(await withTimeout(backend.learnOverview(), "Learning Studio"));
    } catch (e) {
      setError(errorText(e));
    } finally {
      setLoading(false);
    }
  }, [backend]);
  useEffect(() => {
    void load();
  }, [load]);
  useEffect(() => {
    let mounted = true;
    void withTimeout(backend.listAgents(), "Agentlijst")
      .then((agents) => { if (mounted) setAgents(agents); })
      .catch(() => { if (mounted) setAgents([]); });
    return () => { mounted = false; };
  }, [backend]);
  const st = overview?.status;
  return (
    <div className="stack">
      <section className="card">
        <h2 className="section-title">
          <GraduationCap size={18} aria-hidden /> Learning Studio
        </h2>
        <p className="muted">
          Je agents werken meteen, ook zonder dat je ze iets leert. Hier maak je ze optioneel slimmer met je eigen cursussen, documenten, video's en ervaringen.
        </p>
        {tab !== "algemeen" && <>
        {error && <p className="error-text" role="alert">{error}</p>}
        <button className="btn ghost small" disabled={loading} onClick={() => void load()}>{loading ? "Vernieuwen…" : error ? "Opnieuw proberen" : "Vernieuwen"}</button>
        {st && <p>
          <span className={`badge ${st.enabled ? "ok" : "off"}`}>Leren {st.enabled ? "aan" : "uit"}</span> <span className="badge off">{st.sources} bron(nen)</span>{" "}
          <span className="badge off">{st.lessons_waiting} les(sen) wachten op jou</span>{" "}
          <span className="badge off">{st.embed_model ? "Zoeken op betekenis" : "Zoeken op woorden"}</span>
        </p>}
        {overview && (() => {
          const waitingLessons = overview.lessons.filter((l) => l.status === "voorgesteld").length;
          const unanalyzedCount = overview.sources.filter((s) => !s.analyzed).length;
          if (waitingLessons === 0 && unanalyzedCount === 0) return null;
          const summary = [
            waitingLessons > 0 ? `${waitingLessons} les${waitingLessons === 1 ? " wacht" : "sen wachten"} op jouw goedkeuring` : "",
            unanalyzedCount > 0 ? `${unanalyzedCount} bron${unanalyzedCount === 1 ? "" : "nen"} nog niet geanalyseerd` : "",
          ]
            .filter(Boolean)
            .join(" · ");
          return (
            <div className={waitingLessons > 0 ? "card warning stack" : "card stack"} role="note" aria-label="Status kennis en leren">
              <div className="row between wrap">
                <div>
                  <strong>{summary}</strong>
                  <p className="muted">
                    Agents gebruiken voorgestelde lessen pas na jouw klik op Goedkeuren. Rechten, budget en verboden veranderen nooit door een bron.
                  </p>
                </div>
                <div className="row wrap">
                  {waitingLessons > 0 && tab !== "lessen" && (
                    <button type="button" className="btn ghost" onClick={() => setTab("lessen")}>
                      Wachtende lessen openen ({waitingLessons})
                    </button>
                  )}
                  {unanalyzedCount > 0 && (
                    <button
                      type="button"
                      className="btn ghost"
                      onClick={() => {
                        setLibraryFilter("niet_geanalyseerd");
                        setTab("bibliotheek");
                      }}
                    >
                      Niet-geanalyseerde bronnen bekijken ({unanalyzedCount})
                    </button>
                  )}
                </div>
              </div>
            </div>
          );
        })()}
        </>}
        <div className="row" role="tablist">
          {TABS.map(([id, label, Icon]) => (
            <button key={id} role="tab" aria-selected={tab === id} className={`btn ${tab === id ? "primary" : "ghost"}`} onClick={() => setTab(id)}>
              <Icon size={14} aria-hidden /> {label}
            </button>
          ))}
        </div>
      </section>
      <section className="card">
        {tab === "algemeen" && <PublicKnowledgePanel />}
        {tab !== "algemeen" && !overview && loading && <p role="status">Learning Studio laden…</p>}
        {overview && tab === "toevoegen" && <AddTab overview={overview} agents={agents} onAdded={() => void load()} />}
        {overview && tab === "bibliotheek" && (
          <LibraryTab overview={overview} agents={agents} reload={() => void load()} filter={libraryFilter} onFilter={setLibraryFilter} />
        )}
        {overview && tab === "lessen" && <LessonsTab overview={overview} agents={agents} reload={() => void load()} />}
        {tab === "zoeken" && <SearchTab agents={agents} />}
        {overview && tab === "instellingen" && <SettingsTab overview={overview} agents={agents} reload={() => void load()} />}
      </section>
    </div>
  );
}
