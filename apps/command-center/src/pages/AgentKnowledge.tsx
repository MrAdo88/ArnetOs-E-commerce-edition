import { useCallback, useEffect, useState } from "react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { formatDateTime } from "../lib/format";
import { localDay, ruleStale, RULE_STALE_DAYS } from "../lib/rules";
import { useT } from "../i18n";
import type { Agent, AgentConfig, EvalMethod, EvalMode, EvalOverview, EvalResult, ImproveOverview, ImprovePolicy, Improvement, Memory, MemoryKind, ModelCompareReport, NewMemory } from "../lib/types";

const KINDS: [MemoryKind, string][] = [
  ["feit", "Feit"],
  ["les", "Les"],
  ["voorkeur", "Voorkeur"],
  ["project", "Project"],
];

type Message = { ok: boolean; text: string } | null;

function useRunner(reload: () => Promise<void>) {
  const [message, setMessage] = useState<Message>(null);
  const [busy, setBusy] = useState(false);
  const run = async (f: () => Promise<string | void>) => {
    setBusy(true);
    setMessage(null);
    try {
      const text = await f();
      await reload();
      if (text) setMessage({ ok: true, text });
    } catch (e) {
      setMessage({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };
  return { message, setMessage, busy, run };
}

function Status({ message }: { message: Message }) {
  if (!message) return null;
  return (
    <p className={message.ok ? "ok-text" : "error-text"} role="status">
      {message.text}
    </p>
  );
}

const emptyMemory = (agentId: string): NewMemory => ({ agent_id: agentId, kind: "feit", project: "", title: "", content: "", source: "", checked_at: null, geldig_tot: null });

/** De velden van een bestaande herinnering, om te wijzigen of te verlengen. */
const asNew = (m: Memory): NewMemory => ({ agent_id: m.agent_id, kind: m.kind, project: m.project, title: m.title, content: m.content, source: m.source, checked_at: m.checked_at ?? null, geldig_tot: m.geldig_tot ?? null });

/** B153 (AUIC fase 4): van welke andere agents deze agent de goedgekeurde kennis mag gebruiken. Standaard niemand;
 * het is per agent en niet wederzijds, en wordt als nieuwe versie van de instellingen bewaard (terug te zetten). */
function ShareKnowledge({ agent, onSaved }: { agent: Agent; onSaved: () => Promise<void> }) {
  const { backend } = useApp();
  const [others, setOthers] = useState<Agent[]>([]);
  const [config, setConfig] = useState<AgentConfig | null>(null);
  const [chosen, setChosen] = useState<string[]>([]);
  const load = useCallback(async () => {
    const [list, s] = await Promise.all([backend.listAgents(), backend.agentSettings(agent.id)]);
    setOthers(list.filter((a) => a.id !== agent.id));
    setConfig(s.stored.config);
    setChosen(s.stored.config.kennis_van ?? []);
  }, [backend, agent.id]);
  const { message, setMessage, busy, run } = useRunner(load);
  useEffect(() => {
    load().catch((e) => setMessage({ ok: false, text: errorText(e) }));
  }, [load, setMessage]);
  if (!config || others.length === 0) return null;
  const changed = [...chosen].sort().join() !== [...(config.kennis_van ?? [])].sort().join();
  return (
    <section className="stack" aria-label="Kennis van andere agents">
      <h3>Kennis van andere agents gebruiken</h3>
      <p className="muted">
        Standaard gebruikt {agent.name} alleen zijn eigen kennis en de gedeelde kennis. Vink agents aan waarvan {agent.name} de goedgekeurde
        kennis ook mag gebruiken (met de naam van die agent als bron). Dit geldt alleen deze kant op.
      </p>
      <div className="row wrap">
        {others.map((a) => (
          <label key={a.id} className="toggle">
            <input
              type="checkbox"
              checked={chosen.includes(a.id)}
              onChange={(e) => setChosen(e.target.checked ? [...chosen, a.id] : chosen.filter((x) => x !== a.id))}
            />
            <span>{a.name}</span>
          </label>
        ))}
      </div>
      <div className="row">
        <button
          className="btn"
          disabled={busy || !changed}
          onClick={() =>
            run(async () => {
              await backend.agentSettingsSave(agent.id, { ...config, kennis_van: chosen }, "kennis delen");
              await onSaved();
              return chosen.length ? `${agent.name} gebruikt nu ook kennis van ${others.filter((a) => chosen.includes(a.id)).map((a) => a.name).join(", ")}.` : `${agent.name} gebruikt alleen zijn eigen en de gedeelde kennis.`;
            })
          }
        >
          Opslaan
        </button>
      </div>
      <Status message={message} />
    </section>
  );
}

/** Geheugen (B62): wat de agent weet. Voorstellen van de agent tellen pas na jouw goedkeuring. */
export function MemoryTab({ agent }: { agent: Agent }) {
  const { backend } = useApp();
  const { t } = useT();
  const [items, setItems] = useState<Memory[]>([]);
  const [form, setForm] = useState<NewMemory>(emptyMemory(agent.id));
  // Fase C: de nieuwe einddatum per verlopen herinnering (verlengen).
  const [extendTo, setExtendTo] = useState<Record<number, string>>({});
  const [editing, setEditing] = useState<number | null>(null);
  const [onlyStale, setOnlyStale] = useState(false);
  const load = useCallback(async () => setItems(await backend.memoryList(agent.id)), [backend, agent.id]);
  const { message, setMessage, busy, run } = useRunner(load);

  useEffect(() => {
    load().catch((e) => setMessage({ ok: false, text: errorText(e) }));
  }, [load, setMessage]);

  const proposals = items.filter((m) => !m.approved);
  const known = items.filter((m) => m.approved);
  const staleKnown = known.filter((m) => ruleStale(m.checked_at));
  const visibleKnown = onlyStale && staleKnown.length > 0 ? staleKnown : known;

  const row = (m: Memory) => (
    <li key={m.id}>
      <span className="badge off">{m.checked_at ? "Regel die verandert" : (KINDS.find(([k]) => k === m.kind)?.[1] ?? m.kind)}</span>{" "}
      {ruleStale(m.checked_at) && <span className="badge danger">Verlopen: kijk de bron na</span>}
      {m.verlopen && <span className="badge danger">{t("memory.expired")}</span>} <strong>{m.title}</strong>
      {m.project && <span className="muted"> · project {m.project}</span>}
      {m.agent_id === null && <span className="muted"> · gedeeld met alle agents</span>}
      <div className="pre-line">{m.content}</div>
      <div className="card-note">
        bron: {m.source} · {m.checked_at ? `bron nagekeken op ${m.checked_at}` : formatDateTime(m.updated_at)}
        {ruleStale(m.checked_at) && ` · langer dan ${RULE_STALE_DAYS} dagen geleden: agents gebruiken deze regel niet meer als feit`}
        {m.geldig_tot && !m.verlopen && ` · ${t("memory.validUntilShort", { date: m.geldig_tot })}`}
      </div>
      {m.approved && m.gebruik && (
        <div className="card-note" title={t("memory.usedHint")}>
          {m.gebruik.length === 0
            ? m.gebruik_sinds
              ? t("memory.usedNeverSince", { date: formatDateTime(m.gebruik_sinds) })
              : t("memory.usedNever")
            : t("memory.usedBy", {
                list: m.gebruik.map((g) => t("memory.usedItem", { name: g.naam, count: String(g.aantal), when: formatDateTime(g.laatst_gebruikt) })).join(", "),
              })}
        </div>
      )}
      {m.verlopen && m.geldig_tot && (
        <div className="stack">
          <p className="card-note">{t("memory.expiredNote", { date: m.geldig_tot })}</p>
          <div className="row">
            <label className="field">
              <span>{t("memory.extendLabel")}</span>
              <input
                type="date"
                aria-label={`${t("memory.extendLabel")}: ${m.title}`}
                min={localDay()}
                value={extendTo[m.id] ?? ""}
                onChange={(e) => setExtendTo({ ...extendTo, [m.id]: e.target.value })}
              />
            </label>
            <button
              className="btn primary"
              disabled={busy || !extendTo[m.id]}
              onClick={() =>
                run(async () => {
                  const date = extendTo[m.id];
                  const r = await backend.memoryUpdate(m.id, { ...asNew(m), geldig_tot: date });
                  setExtendTo(({ [m.id]: _, ...rest }) => rest);
                  return t("memory.extended", { title: r.title, date });
                })
              }
            >
              {t("memory.extend")}
            </button>
            <button className="btn ghost" disabled={busy} onClick={() => run(async () => t("memory.extendedNoEnd", { title: (await backend.memoryUpdate(m.id, { ...asNew(m), geldig_tot: null })).title }))}>
              {t("memory.extendNoEnd")}
            </button>
          </div>
        </div>
      )}
      {!m.approved && m.created_by === "startset" && (
        <div className="card-note">
          Voorstel uit de startset van ARNET: een samenvatting van de bron, niet nagekeken door een jurist of belastingadviseur. Open de bron en keur dit pas goed als het klopt.
        </div>
      )}
      <div className="row">
        {!m.approved && (
          <button className="btn primary" disabled={busy} onClick={() => run(async () => `"${(await backend.memoryApprove(m.id)).title}" goedgekeurd: de agent gebruikt dit voortaan.`)}>
            Goedkeuren
          </button>
        )}
        <button
          className="btn ghost"
          disabled={busy}
          onClick={() => {
            setEditing(m.id);
            setForm(asNew(m));
          }}
        >
          Wijzigen
        </button>
        {m.checked_at && m.approved && (
          <button className="btn ghost" disabled={busy} title="Gebruik dit als je de bron hebt geopend en de regel nog klopt. Klopt hij niet meer, kies dan Wijzigen." onClick={() => run(async () => `"${(await backend.memoryMarkChecked(m.id)).title}" staat weer als nagekeken op vandaag.`)}>
            Bron nagekeken, klopt nog
          </button>
        )}
        <button className="btn ghost" disabled={busy} onClick={() => run(async () => (await backend.memoryDelete(m.id), `"${m.title}" gewist.`))}>
          {m.approved ? "Wissen" : "Afwijzen"}
        </button>
      </div>
    </li>
  );

  return (
    <div className="stack">
      <p className="muted">
        Kennis die {agent.name} meeneemt in zijn werk: feiten over je bedrijf, lessen uit eerder werk, jouw voorkeuren en projectinformatie.
        Alleen goedgekeurde kennis telt mee, steeds met de bron erbij, en altijd als informatie, nooit als opdracht. Sleutels en wachtwoorden
        worden geweigerd. Dit is geen training van het model: de agent krijgt de passende kennis gewoon mee bij elke vraag.
      </p>
      {proposals.length > 0 && (
        <>
          <h3>Voorstellen van de agent ({proposals.length})</h3>
          <ul className="stack">{proposals.map(row)}</ul>
        </>
      )}
      {staleKnown.length > 0 && (
        <div className="card stack" role="status" aria-label="Verlopen regels">
          <div className="row between wrap">
            <div>
              <strong>
                {staleKnown.length === 1
                  ? "1 goedgekeurde regel is verlopen"
                  : `${staleKnown.length} goedgekeurde regels zijn verlopen`}
              </strong>
              <p className="muted">
                Langer dan {RULE_STALE_DAYS} dagen niet nagekeken. Agents gebruiken ze niet als feit totdat je de bron nakijkt en op &ldquo;Bron nagekeken, klopt nog&rdquo; klikt (of de regel wijzigt).
              </p>
            </div>
            <button
              type="button"
              className="btn ghost"
              onClick={() => setOnlyStale((v) => !v)}
            >
              {onlyStale ? "Alle kennis tonen" : "Alleen verlopen regels tonen"}
            </button>
          </div>
        </div>
      )}
      <h3>{onlyStale && staleKnown.length > 0 ? `Verlopen regels (${staleKnown.length})` : "Bekende kennis"}</h3>
      {visibleKnown.length === 0 ? <p className="muted">Nog niets vastgelegd.</p> : <ul className="stack">{visibleKnown.map(row)}</ul>}

      <ShareKnowledge agent={agent} onSaved={load} />

      <h3>Startset regels</h3>
      <p className="muted">
        ARNET levert een kleine startset mee: btw-tarieven, de wettelijke bedenktijd, de retourtermijn bij bol en de beoordeling van advertenties bij Meta. Het zijn
        samenvattingen van de officiële pagina's, met bron en leesdatum. Ze komen als voorstel hierboven te staan en tellen pas mee nadat jij ze hebt goedgekeurd.
      </p>
      <div className="row">
        <button
          className="btn ghost"
          disabled={busy}
          onClick={() =>
            run(async () => {
              const [added, skipped] = await backend.memoryProposeStartset();
              return added === 0 ? `Geen nieuwe voorstellen: alle ${skipped} regels uit de startset staan er al.` : `${added} regel(s) uit de startset staan klaar als voorstel. Bekijk de bron en keur ze goed of wijs ze af.`;
            })
          }
        >
          Startset als voorstel klaarzetten
        </button>
      </div>

      <h3>{editing ? "Kennis wijzigen" : "Kennis toevoegen"}</h3>
      <div className="grid three">
        <label className="field">
          <span>Soort</span>
          <select aria-label="Soort kennis" value={form.kind} onChange={(e) => setForm({ ...form, kind: e.target.value as MemoryKind })}>
            {KINDS.map(([k, l]) => (
              <option key={k} value={k}>
                {l}
              </option>
            ))}
          </select>
        </label>
        <label className="field">
          <span>Titel</span>
          <input aria-label="Titel kennis" value={form.title} onChange={(e) => setForm({ ...form, title: e.target.value })} />
        </label>
        <label className="field">
          <span>{form.checked_at ? "Bron (https-adres van de officiële pagina)" : "Bron (optioneel)"}</span>
          <input aria-label="Bron" value={form.source} placeholder={form.checked_at ? "https://..." : "bijv. algemene voorwaarden"} onChange={(e) => setForm({ ...form, source: e.target.value })} />
        </label>
      </div>
      <label className="row">
        <input
          type="checkbox"
          checked={!!form.checked_at}
          onChange={(e) => setForm({ ...form, kind: e.target.checked ? "feit" : form.kind, checked_at: e.target.checked ? localDay() : null })}
        />{" "}
        Dit is een regel die verandert (belasting, wetgeving, beleid van een platform, advertentieregels)
      </label>
      {form.checked_at && (
        <>
          <p className="muted">
            Zo'n regel heeft een officiële bron en een datum waarop jij die bron hebt nagekeken. Na {RULE_STALE_DAYS} dagen zonder nakijken gebruiken agents de regel niet
            meer als feit en zeggen ze dat hij eerst nagekeken moet worden. Zonder nagekeken regel antwoorden agents over deze onderwerpen niet uit zichzelf.
          </p>
          <label className="field">
            <span>Bron nagekeken op</span>
            <input aria-label="Bron nagekeken op" type="date" value={form.checked_at} max={localDay()} onChange={(e) => setForm({ ...form, checked_at: e.target.value || localDay() })} />
          </label>
        </>
      )}
      {form.kind === "project" && (
        <label className="field">
          <span>Project</span>
          <input aria-label="Projectnaam" value={form.project} onChange={(e) => setForm({ ...form, project: e.target.value })} />
        </label>
      )}
      <label className="field">
        <span>Inhoud</span>
        <textarea aria-label="Inhoud kennis" rows={3} value={form.content} onChange={(e) => setForm({ ...form, content: e.target.value })} />
      </label>
      <label className="field">
        <span>{t("memory.validUntil")}</span>
        <input aria-label={t("memory.validUntil")} type="date" value={form.geldig_tot ?? ""} onChange={(e) => setForm({ ...form, geldig_tot: e.target.value || null })} />
        <small className="muted">{t("memory.validUntilHint")}</small>
      </label>
      {!editing && (
        <label className="row">
          <input type="checkbox" checked={form.agent_id === null} onChange={(e) => setForm({ ...form, agent_id: e.target.checked ? null : agent.id })} /> Delen met alle agents
        </label>
      )}
      <div className="row">
        <button
          className="btn primary"
          disabled={busy || !form.title.trim() || !form.content.trim()}
          onClick={() =>
            run(async () => {
              const m = editing ? await backend.memoryUpdate(editing, form) : await backend.memoryAdd(form);
              setEditing(null);
              setForm(emptyMemory(agent.id));
              return `"${m.title}" ${editing ? "gewijzigd" : "vastgelegd"}.`;
            })
          }
        >
          {editing ? "Wijziging opslaan" : "Toevoegen"}
        </button>
        {editing && (
          <button
            className="btn ghost"
            onClick={() => {
              setEditing(null);
              setForm(emptyMemory(agent.id));
            }}
          >
            Annuleren
          </button>
        )}
      </div>
      <Status message={message} />
    </div>
  );
}

const CORE_STARTER_AGENTS = new Set(["assistent", "ceo", "finance", "shopify", "marketing", "klantenservice", "boekhouding", "facturatie"]);

const EVAL_METHODS: Record<EvalMethod, { option: string; badge: string; expectedLabel: string }> = {
  bevat: {
    option: "Antwoord moet woorden bevatten",
    badge: "moet bevatten",
    expectedLabel: "Moet bevatten (gescheiden door komma's; een bedrag als 4,50 blijft heel)",
  },
  bevat_niet: {
    option: "Antwoord mag woorden NIET bevatten",
    badge: "mag niet bevatten",
    expectedLabel: "Verboden woorden of zinnen (gescheiden door komma's, bijv. sk-, 100% gegarandeerd)",
  },
  regex: {
    option: "Antwoord voldoet aan patroon (regex)",
    badge: "patroon (regex)",
    expectedLabel: "Regulier patroon (hoofdletterongevoelig, bijv. €\\s*\\d+)",
  },
  json_velden: {
    option: "Antwoord is JSON met verplichte velden",
    badge: "JSON-velden",
    expectedLabel: "Verplichte JSON-velden (gescheiden door komma's, bijv. omzet, marge)",
  },
  "ai-oordeel": {
    option: "AI beoordeelt tegen criteria",
    badge: "AI-oordeel",
    expectedLabel: "Criteria voor een goed antwoord",
  },
};

function learnSummary(res: { memory_id: number | null; eval_case_id: number | null }): string {
  const parts: string[] = [];
  if (res.memory_id !== null) parts.push(`foutles #${res.memory_id} klaargezet in Geheugen (wacht op goedkeuring)`);
  if (res.eval_case_id !== null) parts.push(`regressietest #${res.eval_case_id} toegevoegd aan Evaluaties`);
  return parts.length > 0 ? `Opgeslagen: ${parts.join(" en ")}.` : "Deze foutles en regressietest bestonden al.";
}

/** Evaluaties (B62): vaste testvragen om instellingen te vergelijken voordat je ze gebruikt. */
export function EvalTab({ agent, draft, changed }: { agent: Agent; draft: AgentConfig; changed: boolean }) {
  const { backend } = useApp();
  const [data, setData] = useState<EvalOverview | null>(null);
  const [form, setForm] = useState<{ name: string; prompt: string; expected: string; method: EvalMethod; mode: EvalMode; tools: string }>({
    name: "",
    prompt: "",
    expected: "",
    method: "bevat",
    mode: "antwoord",
    tools: "",
  });
  const [open, setOpen] = useState<number | null>(null);
  const [results, setResults] = useState<EvalResult[]>([]);
  const [cmpProvider, setCmpProvider] = useState<string>("ollama");
  const [cmpModel, setCmpModel] = useState<string>("");
  const [compare, setCompare] = useState<ModelCompareReport | null>(null);
  const load = useCallback(async () => setData(await backend.evalOverview(agent.id)), [backend, agent.id]);
  const { message, setMessage, busy, run } = useRunner(load);

  useEffect(() => {
    load().catch((e) => setMessage({ ok: false, text: errorText(e) }));
  }, [load, setMessage]);

  const show = async (runId: number) => {
    if (open === runId) return setOpen(null);
    setResults(await backend.evalResults(runId));
    setOpen(runId);
  };
  const testRound = (config: AgentConfig | null) =>
    run(async () => {
      const r = await backend.evalRun(agent.id, config);
      await show(r.id);
      return `Testronde (${r.config_label}): ${r.passed} van ${r.cases} geslaagd (${r.score}%).`;
    });

  if (!data) return <Status message={message} />;
  return (
    <div className="stack">
      <p className="muted">
        Leg vaste testvragen vast met wat een goed antwoord is. Een testronde stelt ze allemaal en laat zien hoeveel er slagen, hoeveel tokens
        het kost en hoe lang het duurt. Zo vergelijk je eerlijk een nieuwe instelling met de huidige, voordat je opslaat. Het AI-gebruik telt
        mee in het budget van de agent.
      </p>
      <p className="muted">
        Agentbenchmark: kies bij Soort "Werkstroom" om te meten of de agent een opdracht echt kan uitvoeren. Dan plant hij, gebruikt hij
        gereedschap en keurt de gewone eindcontrole het resultaat. Alleen gratis lees-gereedschap; er wordt niets veranderd of verstuurd. Bij
        de uitslag zie je elke stap (het spoor). Werkstroomgevallen draaien alleen met de opgeslagen instelling.
      </p>
      <p className="muted">
        Kennismeting: kies bij Soort "Kennis terugvinden" om te meten of de agent bij een vraag de juiste kennis meekrijgt uit zijn
        geheugen en de Learning Studio. Er wordt geen AI gebruikt en het kost niets; je ziet welke stukken kennis gevonden zijn en op welke plek.
      </p>
      {data.regression && (
        <p className="error-text" role="alert">
          {data.regression}
        </p>
      )}
      <h3>Testgevallen ({data.cases.length})</h3>
      {data.cases.length === 0 && <p className="muted">Nog geen testgevallen.</p>}
      <ul className="stack">
        {data.cases.map((c) => (
          <li key={c.id}>
            <strong>{c.name}</strong> <span className="badge off">{EVAL_METHODS[c.method]?.badge ?? c.method}</span>
            {c.mode === "werkstroom" && <span className="badge">werkstroom</span>}
            {c.mode === "kennis" && <span className="badge">kennis</span>}
            <div className="pre-line">{c.prompt}</div>
            <div className="card-note">Goed als: {c.expected}</div>
            {c.mode === "werkstroom" && c.tools && <div className="card-note">Moet gebruiken: {c.tools}</div>}
            <button className="btn ghost" disabled={busy} onClick={() => run(async () => (await backend.evalDeleteCase(c.id), `Testgeval "${c.name}" verwijderd.`))}>
              Verwijderen
            </button>
          </li>
        ))}
      </ul>
      <div className="grid three">
        <label className="field">
          <span>Naam</span>
          <input aria-label="Naam testgeval" value={form.name} onChange={(e) => setForm({ ...form, name: e.target.value })} />
        </label>
        <label className="field">
          <span>Beoordeling</span>
          <select aria-label="Beoordeling" value={form.mode === "kennis" ? "bevat" : form.method} disabled={form.mode === "kennis"} onChange={(e) => setForm({ ...form, method: e.target.value as EvalMethod })}>
            {(Object.keys(EVAL_METHODS) as EvalMethod[]).map((m) => (
              <option key={m} value={m}>
                {EVAL_METHODS[m].option}
              </option>
            ))}
          </select>
        </label>
        <label className="field">
          <span>Soort</span>
          <select aria-label="Soort testgeval" value={form.mode} onChange={(e) => setForm({ ...form, mode: e.target.value as EvalMode })}>
            <option value="antwoord">Alleen een antwoord</option>
            <option value="werkstroom">Werkstroom (echt uitvoeren, alleen lezen)</option>
            <option value="kennis">Kennis terugvinden (zonder AI)</option>
          </select>
        </label>
      </div>
      {form.mode === "werkstroom" && (
        <label className="field">
          <span>Gereedschap dat gebruikt moet worden (optioneel, gescheiden door komma's, bijv. gegevens.vraag)</span>
          <input aria-label="Verplicht gereedschap" value={form.tools} onChange={(e) => setForm({ ...form, tools: e.target.value })} />
        </label>
      )}
      <label className="field">
        <span>Testvraag</span>
        <textarea aria-label="Testvraag evaluatie" rows={2} value={form.prompt} onChange={(e) => setForm({ ...form, prompt: e.target.value })} />
      </label>
      <label className="field">
        <span>{form.mode === "kennis" ? "Moet gevonden worden (woorden of brontitel, gescheiden door komma's; een bedrag als 4,50 blijft heel)" : (EVAL_METHODS[form.method]?.expectedLabel ?? "Criteria voor een goed antwoord")}</span>
        <input aria-label="Verwacht antwoord" value={form.expected} onChange={(e) => setForm({ ...form, expected: e.target.value })} />
      </label>
      <div className="row">
        <button
          className="btn ghost"
          disabled={busy || !form.name.trim() || !form.prompt.trim() || !form.expected.trim()}
          onClick={() =>
            run(async () => {
              const c = await backend.evalAddCase(agent.id, form.name, form.prompt, form.expected, form.mode === "kennis" ? "bevat" : form.method, form.mode, form.mode === "werkstroom" ? form.tools : "");
              setForm({ ...form, name: "", prompt: "", expected: "", tools: "" });
              return `Testgeval "${c.name}" toegevoegd.`;
            })
          }
        >
          Testgeval toevoegen
        </button>
        {(agent.id.startsWith("eng_") || CORE_STARTER_AGENTS.has(agent.id)) && (
          <button
            className="btn ghost"
            disabled={busy}
            onClick={() =>
              run(async () => {
                const n = await backend.evalAddStarter(agent.id);
                return n === 0 ? "Alle startvragen stonden er al." : `${n} startvraag/-vragen toegevoegd.`;
              })
            }
          >
            Startset toevoegen
          </button>
        )}
        <button className="btn primary" disabled={busy || data.cases.length === 0} onClick={() => testRound(null)}>
          Testronde (opgeslagen instelling)
        </button>
        {changed && (
          <button className="btn ghost" disabled={busy || data.cases.length === 0} onClick={() => testRound(draft)}>
            Testronde (niet opgeslagen wijzigingen)
          </button>
        )}
      </div>
      <Status message={message} />

      {data.cases.some((c) => c.mode === "antwoord" || c.mode === "kennis") && (
        <div className="stack">
          <h3>Modellen vergelijken (A/B, zonder opslaan)</h3>
          <p className="muted">
            Draai dezelfde antwoord- en kennisgevallen naast elkaar op het opgeslagen model van deze agent en een ander model (bijv.{" "}
            <code>mule:v0.2</code> of <code>qwen2.5:7b</code>). De opgeslagen instellingen van de agent worden niet gewijzigd.
          </p>
          <div className="grid three">
            <label className="field">
              <span>Aanbieder kandidaat</span>
              <select aria-label="Aanbieder modelvergelijking" value={cmpProvider} onChange={(e) => setCmpProvider(e.target.value)}>
                <option value="ollama">Ollama (lokaal)</option>
                <option value="anthropic">Claude (Anthropic)</option>
                <option value="openai">OpenAI</option>
                <option value="gemini">Google Gemini</option>
                <option value="openrouter">OpenRouter</option>
                <option value="mistral">Mistral</option>
                <option value="deepseek">DeepSeek</option>
                <option value="xai">xAI (Grok)</option>
                <option value="groq">Groq</option>
              </select>
            </label>
            <label className="field">
              <span>Model kandidaat</span>
              <input
                aria-label="Model voor vergelijking"
                placeholder="bijv. mule:v0.2 of qwen2.5:7b"
                value={cmpModel}
                onChange={(e) => setCmpModel(e.target.value)}
              />
            </label>
            <div className="field" style={{ alignSelf: "end" }}>
              <button
                type="button"
                className="btn ghost"
                disabled={busy || !cmpModel.trim()}
                onClick={() =>
                  run(async () => {
                    const rep = await backend.evalCompareModels(agent.id, cmpProvider, cmpModel.trim());
                    setCompare(rep);
                    const sign = rep.score_delta > 0 ? "+" : "";
                    return `Modelvergelijking: ${rep.baseline_label} (${rep.baseline_run.score}%) vs ${rep.candidate_label} (${rep.candidate_run.score}%, ${sign}${rep.score_delta} pt).`;
                  })
                }
              >
                Vergelijk modellen
              </button>
            </div>
          </div>
          {compare && (
            <div className="stack" aria-label="Resultaat modelvergelijking">
              <div className="row">
                <span className="badge off">Huidig: {compare.baseline_label} — {compare.baseline_run.score}%</span>
                <span className={`badge ${compare.score_delta > 0 ? "ok" : compare.score_delta < 0 ? "danger" : "off"}`}>
                  Kandidaat: {compare.candidate_label} — {compare.candidate_run.score}% ({compare.score_delta > 0 ? "+" : ""}{compare.score_delta} pt)
                </span>
                <span className="muted">
                  Tijdsverschil: {compare.duration_delta_ms >= 0 ? "+" : ""}{(compare.duration_delta_ms / 1000).toFixed(1)} s · Tokens: {compare.tokens_delta >= 0 ? "+" : ""}{compare.tokens_delta}
                </span>
              </div>
              <table className="log-table">
                <thead>
                  <tr>
                    <th>Testgeval</th>
                    <th>Huidig</th>
                    <th>Kandidaat</th>
                  </tr>
                </thead>
                <tbody>
                  {compare.cases.map((c) => (
                    <tr key={c.case_id}>
                      <td>
                        <strong>{c.case_name}</strong> {c.changed && <span className="badge">verschil</span>}
                      </td>
                      <td>
                        <span className={`badge ${c.baseline_passed ? "ok" : "danger"}`}>{c.baseline_passed ? "Geslaagd" : "Niet geslaagd"}</span>{" "}
                        <span className="muted">{c.baseline_reason}</span>
                      </td>
                      <td>
                        <span className={`badge ${c.candidate_passed ? "ok" : "danger"}`}>{c.candidate_passed ? "Geslaagd" : "Niet geslaagd"}</span>{" "}
                        <span className="muted">{c.candidate_reason}</span>
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
        </div>
      )}

      {data.runs.length > 0 && (
        <table className="log-table">
          <thead>
            <tr>
              <th>Wanneer</th>
              <th>Instelling</th>
              <th>Score</th>
              <th>Tokens</th>
              <th>Tijd</th>
              <th>Kosten</th>
            </tr>
          </thead>
          <tbody>
            {data.runs.map((r) => (
              <tr key={r.id}>
                <td>
                  <button className="btn ghost" aria-expanded={open === r.id} onClick={() => show(r.id)}>
                    {formatDateTime(r.started_at)}
                  </button>
                  {open === r.id && (
                    <ul className="stack">
                      {results.map((x) => (
                        <li key={x.case_id}>
                          <span className={`badge ${x.passed ? "ok" : "danger"}`}>{x.passed ? "Geslaagd" : "Niet geslaagd"}</span> {x.case_name}: {x.reason}
                          {!x.passed && (
                            <div className="row">
                              <button
                                type="button"
                                className="btn ghost small"
                                disabled={busy}
                                onClick={() => {
                                  const match = data.cases.find((c) => c.id === x.case_id);
                                  void run(async () => {
                                    const res = await backend.improveLearnFromFailure(
                                      agent.id,
                                      x.case_name,
                                      match?.prompt ?? x.case_name,
                                      x.reason || "Testgeval niet geslaagd",
                                      match?.expected ?? null,
                                      match?.method ?? null,
                                    );
                                    return learnSummary(res);
                                  });
                                }}
                              >
                                Maak regressietest van deze fout
                              </button>
                            </div>
                          )}
                          {x.output && <div className="pre-line card-note">{x.output}</div>}
                          {x.spoor.length > 0 && (
                            <details>
                              <summary>Spoor ({x.spoor.length} stappen)</summary>
                              <ol>
                                {x.spoor.map((st, i) => (
                                  <li key={i}>
                                    <span className={`badge ${st.ok ? "ok" : "danger"}`}>{st.soort}</span>
                                    {st.gereedschap && <code> {st.gereedschap}</code>}
                                    {st.model && <span className="muted"> ({st.model})</span>} {st.uitkomst}
                                  </li>
                                ))}
                              </ol>
                            </details>
                          )}
                        </li>
                      ))}
                    </ul>
                  )}
                </td>
                <td>
                  {r.config_label}
                  {r.scope === "antwoorden" && <span className="muted"> (alleen antwoorden)</span>}
                </td>
                <td>
                  {r.passed}/{r.cases} ({r.score}%)
                </td>
                <td>{r.tokens}</td>
                <td>{(r.millis / 1000).toFixed(1)} s</td>
                <td>{r.cost_cents === null ? "onbekend" : `€${(r.cost_cents / 100).toFixed(4)}`}</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </div>
  );
}

const STATUS: Record<Improvement["status"], { label: string; tone: string }> = {
  voorgesteld: { label: "Voorgesteld, nog niet getest", tone: "demo" },
  aanbevolen: { label: "Aanbevolen (beter getest)", tone: "ok" },
  afgewezen: { label: "Afgewezen", tone: "off" },
  geactiveerd: { label: "In gebruik", tone: "ok" },
  teruggedraaid: { label: "Teruggedraaid", tone: "danger" },
};

/** Verbeterlus (B63): betere instructies uit fouten, eerst getest; geen modeltraining. */
export function ImproveTab({ agent, onConfigChanged }: { agent: Agent; onConfigChanged: () => Promise<void> }) {
  const { backend } = useApp();
  const [data, setData] = useState<ImproveOverview | null>(null);
  const [dataset, setDataset] = useState<{ text: string; count: number } | null>(null);
  const load = useCallback(async () => setData(await backend.improveOverview(agent.id)), [backend, agent.id]);
  const { message, setMessage, busy, run } = useRunner(load);

  useEffect(() => {
    load().catch((e) => setMessage({ ok: false, text: errorText(e) }));
  }, [load, setMessage]);

  if (!data) return <Status message={message} />;
  const changing = (f: () => Promise<string>) =>
    run(async () => {
      const text = await f();
      await onConfigChanged();
      return text;
    });
  return (
    <div className="stack">
      <p className="muted">
        {agent.name} kan leren van zijn fouten door betere instructies (rol, doelen, stijl) voor te stellen. Elk voorstel wordt eerst getest
        tegen jouw testvragen; alleen als het beter scoort wordt het aanbevolen. Rechten, autonomie, budget, model, verboden en escalatie
        kan de verbeterlus nooit wijzigen. Dit is geen training van het AI-model zelf.
      </p>
      <label className="field">
        <span>Hoeveel mag de verbeterlus zelf?</span>
        <select
          aria-label="Beleid verbeterlus"
          value={data.policy}
          disabled={busy}
          onChange={(e) => {
            const mode = e.target.value as ImprovePolicy;
            run(async () => {
              await backend.improveSetPolicy(agent.id, mode);
              return `Beleid opgeslagen: ${data.modes.find((m) => m.id === mode)?.label ?? mode}.`;
            });
          }}
        >
          {data.modes.map((m) => (
            <option key={m.id} value={m.id}>
              {m.label}
            </option>
          ))}
        </select>
      </label>

      <h3>Recente fouten ({data.failures.length})</h3>
      {data.failures.length === 0 ? (
        <p className="muted">Geen recente fouten in testrondes of werkstromen: er valt nu niets te leren.</p>
      ) : (
        <ul className="stack">
          {data.failures.map((f, i) => (
            <li key={i} className="stack">
              <div className="pre-line">{f}</div>
              <div className="row">
                <button
                  type="button"
                  className="btn ghost small"
                  disabled={busy}
                  onClick={() =>
                    void run(async () => {
                      const title = f.split(":")[0]?.trim().slice(0, 120) || "Recente fout";
                      const res = await backend.improveLearnFromFailure(
                        agent.id,
                        title,
                        `Controleer dat deze fout niet meer optreedt: ${f.slice(0, 300)}`,
                        f,
                        "Vermijd de eerdere fout en geef een volledig, controleerbaar antwoord",
                        "ai-oordeel",
                      );
                      return learnSummary(res);
                    })
                  }
                >
                  Maak regressietest van deze fout
                </button>
              </div>
            </li>
          ))}
        </ul>
      )}
      <div className="row">
        <button
          className="btn primary"
          disabled={busy || data.failures.length === 0}
          onClick={() => run(async () => `Voorstel #${(await backend.improvePropose(agent.id)).id} gemaakt. Test het voordat je het gebruikt.`)}
        >
          Verbetering voorstellen
        </button>
      </div>
      <Status message={message} />

      {data.items.map((i) => (
        <div key={i.id} className="signal" aria-label={`Voorstel ${i.id}`}>
          <p>
            <strong>Voorstel #{i.id}</strong> <span className={`badge ${STATUS[i.status].tone}`}>{STATUS[i.status].label}</span>{" "}
            <span className="muted">{formatDateTime(i.created_at)}</span>
          </p>
          {i.reason && <p className="pre-line">{i.reason}</p>}
          <dl className="stack">
            <div>
              <dt className="muted">Rol</dt>
              <dd className="pre-line">{i.candidate.role}</dd>
            </div>
            <div>
              <dt className="muted">Doelen</dt>
              <dd className="pre-line">{i.candidate.goals}</dd>
            </div>
            <div>
              <dt className="muted">Stijl</dt>
              <dd className="pre-line">{i.candidate.style}</dd>
            </div>
          </dl>
          {i.score_before !== null && i.score_after !== null && (
            <p className="card-note">
              Testset: nu {i.score_before}%, met voorstel {i.score_after}%
            </p>
          )}
          {i.note && <p className="card-note">{i.note}</p>}
          {i.activated_by && (
            <p className="card-note">
              Geactiveerd door {i.activated_by} als versie {i.activated_version}
            </p>
          )}
          <div className="row">
            {i.status === "voorgesteld" && (
              <button className="btn primary" disabled={busy} onClick={() => run(async () => (await backend.improveTest(i.id)).note)}>
                Voorstel testen
              </button>
            )}
            {i.status === "aanbevolen" && (
              <button className="btn primary" disabled={busy} onClick={() => changing(async () => `Voorstel #${i.id} in gebruik als versie ${(await backend.improveActivate(i.id)).activated_version}.`)}>
                Activeren
              </button>
            )}
            {(i.status === "voorgesteld" || i.status === "aanbevolen") && (
              <button className="btn ghost" disabled={busy} onClick={() => run(async () => (await backend.improveReject(i.id), `Voorstel #${i.id} afgewezen.`))}>
                Afwijzen
              </button>
            )}
            {i.status === "geactiveerd" && (
              <button className="btn ghost" disabled={busy} onClick={() => changing(async () => (await backend.improveRollBack(i.id), `Voorstel #${i.id} teruggedraaid.`))}>
                Terugdraaien
              </button>
            )}
          </div>
        </div>
      ))}

      <h3>Echte modeltraining (fine-tuning)</h3>
      <p className="muted">
        Sommige aanbieders kunnen een model echt bijtrainen. Dat kost geld en is daarom niet ingebouwd zonder jouw aparte akkoord. Wel kun je hier
        bekijken welke trainingsset ARNET zou gebruiken: alleen geslaagde testantwoorden en afgeronde werkstromen, zonder sleutels. Er wordt
        niets verstuurd.
      </p>
      <button
        className="btn ghost"
        disabled={busy}
        onClick={() =>
          run(async () => {
            const d = await backend.improveDataset(agent.id);
            setDataset(d);
            return `${d.count} voorbeeld(en) in de trainingsset.`;
          })
        }
      >
        Trainingsset bekijken
      </button>
      {dataset && dataset.count > 0 && <textarea aria-label="Trainingsset" rows={5} readOnly value={dataset.text} />}
    </div>
  );
}
