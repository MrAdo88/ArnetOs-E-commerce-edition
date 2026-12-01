import { useCallback, useState } from "react";
import { Check, ChevronDown, ChevronUp, Pause, Play, Settings2, ShieldCheck, Sparkles, UserPlus, X } from "lucide-react";
import { useApp } from "../App";
import { AgentAvatar, currentWork, STATE_LABEL, type AgentState } from "./AgentAvatar";
import { ModelPicker } from "./ModelPicker";
import { errorText } from "../lib/api";
import { usePolled } from "../lib/hooks";
import { AI_PROVIDERS, aiProvider } from "../lib/rules";
import { AgentSettings } from "../pages/AgentSettings";
import { StatePill } from "../pages/Workspace";
import type { Agent, AgentLine, AgentPresets, AiProvider, CheckResult, ModelReassignment, PermissionPreset, WorkItem } from "../lib/types";

/**
 * Agent Command Center (B211): het hele team op één scherm. Per agent in één oogopslag: wat hij doet, welk
 * AI-model, welke rechten; met Start/Pauze en "Snel instellen" (model, rechten, zelfstandigheid, opdracht)
 * zonder lange instellingenpagina. Bovenaan: één model voor alle agents en aanbevolen rechten voor iedereen.
 * Alles gaat via de kern (versies, logboek, dezelfde controles); het geldrecht verandert hier nooit.
 */

/** Rechten in gewone taal. Onbekende combinaties vallen terug op "onderdeel: handeling". */
const PERMISSION_TEXT: Record<string, string> = {
  "ai.uitvoeren": "AI gebruiken om te denken en te schrijven",
  "agents.lezen": "Werk van andere agents bekijken",
  "agents.uitvoeren": "Werk aan andere agents geven",
  "administratie.lezen": "Facturen en administratie bekijken",
  "administratie.schrijven": "Concepten maken in de administratie",
  "winkel.lezen": "Producten en bestellingen bekijken",
  "winkel.schrijven": "Producten beheren (na jouw goedkeuring)",
  "apps.lezen": "Mail, agenda en apps lezen",
  "apps.schrijven": "Concepten in apps maken",
  "berichten.lezen": "Berichten lezen",
  "berichten.schrijven": "Berichten opstellen",
  "berichten.extern": "Berichten versturen (na jouw goedkeuring)",
  "web.lezen": "Internet gebruiken (lezen en zoeken)",
  "publiceren.publiceren": "Publiceren op sociale media (na jouw goedkeuring)",
  "bestanden.lezen": "Bestanden lezen",
  "bestanden.schrijven": "Bestanden maken en bewerken",
  "bestanden.uitvoeren": "Programma's en ontwikkeltools gebruiken (na jouw goedkeuring)",
  "geld.betalen": "Betalingen voorstellen (altijd binnen jouw limiet en met goedkeuring)",
};

export function permissionText(tool: string, op: string): string {
  return PERMISSION_TEXT[`${tool}.${op}`] ?? `${tool}: ${op}`;
}

export function permissionList(tools: Record<string, string[]>): string[] {
  return Object.entries(tools).flatMap(([tool, ops]) => ops.map((op) => permissionText(tool, op)));
}

const PRESET_LABEL: Record<PermissionPreset, string> = { aanbevolen: "Aanbevolen", beperkt: "Beperkt", ontwikkelaar: "Ontwikkelaar", aangepast: "Aangepast" };
const PRESET_HELP: Record<PermissionPreset, string> = {
  aanbevolen: "Precies wat deze rol nodig heeft, niet meer. Versturen, publiceren en geld vragen altijd jouw goedkeuring.",
  beperkt: "Alleen lezen en concepten maken. Niets wijzigen, versturen of uitvoeren.",
  ontwikkelaar: "Aanbevolen plus werken aan code: bestanden lezen, schrijven en uitvoeren, internet lezen. Tests draaien, toepassen en pushen vragen elke keer jouw goedkeuring; geld blijft zoals het was.",
  aangepast: "Je hebt de rechten zelf ingesteld. Wijzigen kan bij Geavanceerd.",
};

function modelText(line: AgentLine, defaultLabel: string): string {
  if (line.uses_default_model) return defaultLabel;
  const p = aiProvider(line.provider)?.label ?? (line.provider === "arnet_llm" ? "ARNET LLM" : line.provider);
  return line.model ? `${p} · ${line.model}` : p;
}

export function AgentCenter({ agents, states, work }: { agents: Agent[]; states: Map<string, AgentState>; work: WorkItem[] }) {
  const { backend, settings, navigate } = useApp();
  const overview = usePolled(useCallback(() => backend.agentsOverview(), [backend]), 6000);
  const [open, setOpen] = useState<string | null>(null);
  const [message, setMessage] = useState<{ ok: boolean; text: string } | null>(null);
  const [askModel, setAskModel] = useState(false);
  // Agents met een AI die niet gekoppeld is (B213): eerst het voorstel tonen, pas wijzigen na "Ja".
  const invalid = usePolled(useCallback(() => backend.agentsInvalidModels(), [backend]), 30000);
  const [repair, setRepair] = useState<ModelReassignment[] | null>(null);
  const [preview, setPreview] = useState<{ name: string; add: string[]; remove: string[] }[] | null>(null);
  const [busy, setBusy] = useState(false);
  // Alleen de agents die deze editie toont (zelfde lijst als de rest van de app).
  const shownIds = new Set(agents.map((a) => a.id));
  const lines = (overview.data ?? []).filter((l) => shownIds.has(l.id));
  const provider = settings?.ai_provider ?? "ollama";
  const globalLabel = `${aiProvider(provider)?.label ?? provider} · ${settings?.ai_model?.trim() || "standaardmodel"}`;
  const overrides = lines.filter((l) => !l.uses_default_model);
  const oneModel = lines.length > 0 && overrides.length === 0;
  const notRecommended = lines.filter((l) => l.preset !== "aanbevolen");

  const run = async (work: () => Promise<string>) => {
    setBusy(true);
    setMessage(null);
    try {
      setMessage({ ok: true, text: await work() });
      overview.reload();
    } catch (e) {
      setMessage({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };

  const useOneModel = (replace: boolean) =>
    run(async () => {
      const r = await backend.agentsUseDefaultModel(replace);
      setAskModel(false);
      if (replace) return r.changed.length ? `${r.changed.join(", ")} gebruik${r.changed.length === 1 ? "t" : "en"} nu ook ${globalLabel}.` : "Alle agents gebruikten al hetzelfde model.";
      return `Niets veranderd: ${r.kept.join(", ")} houd${r.kept.length === 1 ? "t" : "en"} een eigen model.`;
    });

  const wrong = (invalid.data ?? []).filter((l) => shownIds.has(l.agent_id));
  const doRepair = () =>
    run(async () => {
      const r = await backend.agentsRepairModels();
      setRepair(null);
      invalid.reload();
      const done = r.filter((l) => l.to);
      const left = r.length - done.length;
      if (done.length === 0) return "Niets omgezet: er is geen AI gekoppeld waar deze agents naartoe kunnen.";
      return `Omgezet: ${done.map((l) => `${l.name} → ${l.to_label}`).join(", ")}.${left ? ` ${left} niet omgezet (zie de uitleg).` : ""} Terugzetten kan per agent bij Versies.`;
    });

  const showPreview = async () => {
    setMessage(null);
    try {
      const rows = await Promise.all(
        notRecommended.map(async (l) => {
          const p: AgentPresets = await backend.agentPresets(l.id);
          const now = new Set(permissionList(l.tools));
          const next = new Set(permissionList(p.recommended));
          return { name: l.name, add: [...next].filter((x) => !now.has(x)), remove: [...now].filter((x) => !next.has(x)) };
        }),
      );
      setPreview(rows);
    } catch (e) {
      setMessage({ ok: false, text: errorText(e) });
    }
  };

  return (
    <div className="ac">
      <div className="ac-bar">
        <section className="ac-box" aria-label="AI-model voor je agents">
          <h2>AI-model</h2>
          <div className="ac-seg" role="group" aria-label="Hoe kiezen agents hun model?">
            <button type="button" aria-pressed={oneModel} onClick={() => (overrides.length ? setAskModel(true) : setMessage({ ok: true, text: `Alle agents gebruiken al ${globalLabel}.` }))}>
              Eén model voor alle agents
            </button>
            <button type="button" aria-pressed={!oneModel && lines.length > 0} onClick={() => setMessage({ ok: true, text: "Kies per agent een model met Snel instellen. Wie niets kiest, volgt het model hierboven." })}>
              Per agent
            </button>
          </div>
          <span>
            <b>{globalLabel}</b>
            {overrides.length > 0 && (
              <>
                {" "}
                <span className="ac-pill warn">{overrides.length} met eigen model</span>
              </>
            )}
          </span>
          <button type="button" className="btn small" onClick={() => navigate("settings", "ai-aanbieder")}>
            <Sparkles size={15} aria-hidden /> Ander model kiezen
          </button>
          {wrong.length > 0 && (
            <button type="button" className="btn small" disabled={busy} onClick={() => setRepair(wrong)}>
              <span className="ac-pill warn">{wrong.length} met een AI die niet gekoppeld is</span> Bekijken en omzetten
            </button>
          )}
          {repair && (
            <div className="ac-warn" role="dialog" aria-label="AI van agents omzetten?">
              <p>Deze agents hebben een AI die nu niet kan werken. Dit is het voorstel; er verandert pas iets als je op Ja tikt.</p>
              <ul>
                {repair.map((l) => (
                  <li key={l.agent_id}>
                    <b>{l.name}</b>: {l.reason}.{" "}
                    {l.to ? (
                      <>
                        Wordt <b>{l.to_label}</b>
                        {l.paid ? " (betaald: kost geld per gebruik, binnen het budget van de agent)" : " (gratis)"}.
                      </>
                    ) : (
                      <>Blijft staan. {l.skipped}</>
                    )}
                  </li>
                ))}
              </ul>
              <div className="row">
                <button type="button" className="btn primary" disabled={busy || !repair.some((l) => l.to)} onClick={() => void doRepair()}>
                  Ja, omzetten
                </button>
                <button type="button" className="btn ghost" disabled={busy} onClick={() => setRepair(null)}>
                  Nee, niets wijzigen
                </button>
              </div>
            </div>
          )}
          {askModel && (
            <div className="ac-warn" role="dialog" aria-label="Eigen modellen vervangen?">
              <p>
                Deze agents hebben nu een eigen model:{" "}
                {overrides.map((o) => `${o.name} (${modelText(o, globalLabel)})`).join(", ")}. Wil je die vervangen door <b>{globalLabel}</b>? Er gaat niets verloren:
                elke agent bewaart de vorige instelling als versie.
              </p>
              <div className="row">
                <button type="button" className="btn primary" disabled={busy} onClick={() => void useOneModel(true)}>
                  Ja, iedereen {globalLabel}
                </button>
                <button type="button" className="btn ghost" disabled={busy} onClick={() => void useOneModel(false)}>
                  Nee, eigen keuzes houden
                </button>
              </div>
            </div>
          )}
        </section>

        <section className="ac-box" aria-label="Rechten van je agents">
          <h2>Rechten</h2>
          <span title="Aanbevolen = alleen wat de rol nodig heeft. Versturen, publiceren en geld vragen altijd jouw goedkeuring; het recht om te betalen verandert hier nooit.">
            <b>
              {lines.length - notRecommended.length} van {lines.length}
            </b>{" "}
            aanbevolen
          </span>
          <button type="button" className="btn small primary" disabled={busy || notRecommended.length === 0} onClick={() => void showPreview()}>
            <ShieldCheck size={15} aria-hidden /> Aanbevolen rechten voor alle agents
          </button>
          {preview && (
            <div className="ac-note" role="dialog" aria-label="Dit verandert er">
              <b>Dit verandert er:</b>
              <ul>
                {preview.map((p) => (
                  <li key={p.name}>
                    <b>{p.name}</b>
                    {p.add.length > 0 && <> · erbij: {p.add.join(", ")}</>}
                    {p.remove.length > 0 && <> · eraf: {p.remove.join(", ")}</>}
                    {p.add.length === 0 && p.remove.length === 0 && <> · volgorde gelijkgetrokken</>}
                  </li>
                ))}
              </ul>
              <div className="row">
                <button
                  type="button"
                  className="btn primary"
                  disabled={busy}
                  onClick={() =>
                    void run(async () => {
                      const r = await backend.agentApplyPreset(null, "aanbevolen");
                      setPreview(null);
                      return r.changed.length ? `Aanbevolen rechten toegepast bij ${r.changed.join(", ")}.` : "Alle agents hadden al de aanbevolen rechten.";
                    })
                  }
                >
                  <Check size={15} aria-hidden /> Toepassen
                </button>
                <button type="button" className="btn ghost" onClick={() => setPreview(null)}>
                  Annuleren
                </button>
              </div>
            </div>
          )}
        </section>

        <section className="ac-box" aria-label="Team">
          <h2>Team</h2>
          <button type="button" className="btn small" onClick={() => navigate("team")}>
            <UserPlus size={15} aria-hidden /> Agent toevoegen of archiveren
          </button>
          <button type="button" className="btn small" onClick={() => navigate("agents")}>
            Opdracht geven
          </button>
        </section>
      </div>

      {message && (
        <p className={message.ok ? "ac-note" : "error-banner"} role="status">
          {message.text}
        </p>
      )}
      {overview.error && <div className="error-banner">{overview.error}</div>}
      {!overview.data && <p className="muted">Laden…</p>}

      <div className="ac-list" role="list" aria-label="Alle agents">
        {lines.map((l) => {
          const agent = agents.find((a) => a.id === l.id);
          const st = states.get(l.id) ?? "rust";
          const cur = currentWork(l.id, work);
          const isOpen = open === l.id;
          const paused = l.status === "gepauzeerd";
          return (
            <div key={l.id} role="listitem" className={`ac-row${paused ? " paused" : ""}`} aria-label={l.name}>
              <button type="button" className="ac-who" aria-label={`${l.name}: ${STATE_LABEL[st]}`} title="Agentpagina: taken en logboek" onClick={() => navigate("workspace", l.id)}>
                <AgentAvatar agentId={l.id} avatarId={l.avatar} status={st} size={128} />
                <span className="ac-name">
                  <b>{l.name}</b>
                  <span>{l.role}</span>
                </span>
              </button>
              <div className="ac-cell keep">
                <StatePill state={st} />
                <span>{cur && st !== "rust" ? cur.title : agent && agent.kpi.done > 0 ? `${agent.kpi.done} taken afgerond` : "Nog geen taken"}</span>
              </div>
              <div className="ac-cell model">
                <span>AI-model</span>
                <b title={modelText(l, globalLabel)}>{l.uses_default_model ? `Aanbevolen (automatisch)` : modelText(l, globalLabel)}</b>
                {l.last_choice && !l.takeover && (
                  <small className="muted" title={`${l.last_choice.reason} (${l.last_choice.at})`}>
                    Laatste taak: {l.last_choice.model || l.last_choice.provider}
                  </small>
                )}
                {l.takeover && (
                  <span className="ac-pill warn" title={`${l.takeover.from_label} werkte niet: ${l.takeover.reason}`}>
                    Laatste taak via {l.takeover.to_label}
                  </span>
                )}
              </div>
              <div className="ac-cell rights">
                <span>Rechten</span>
                <span className={`ac-pill${l.preset === "aanbevolen" ? " ok" : l.preset === "aangepast" ? " warn" : ""}`}>{PRESET_LABEL[l.preset]}</span>
              </div>
              <div className="ac-actions">
                <button
                  type="button"
                  className="btn small"
                  disabled={busy}
                  aria-label={paused ? `${l.name} starten` : `${l.name} pauzeren`}
                  onClick={() =>
                    void run(async () => {
                      await backend.teamSetStatus(l.id, paused ? "actief" : "gepauzeerd", null);
                      return paused ? `${l.name} werkt weer.` : `${l.name} staat op pauze en krijgt geen nieuw werk.`;
                    })
                  }
                >
                  {paused ? <Play size={14} aria-hidden /> : <Pause size={14} aria-hidden />} {paused ? "Start" : "Pauze"}
                </button>
                <button type="button" className="btn small primary" aria-expanded={isOpen} onClick={() => setOpen(isOpen ? null : l.id)}>
                  <Settings2 size={14} aria-hidden /> Snel instellen {isOpen ? <ChevronUp size={14} aria-hidden /> : <ChevronDown size={14} aria-hidden />}
                </button>
              </div>
              {isOpen && agent && <QuickSettings line={l} agent={agent} globalLabel={globalLabel} onChanged={() => overview.reload()} onClose={() => setOpen(null)} />}
            </div>
          );
        })}
      </div>
    </div>
  );
}

type QTab = "model" | "rechten" | "zelfstandig" | "opdracht";

/** Snel instellen (B211): de vier dingen die je het vaakst wijzigt, zonder te scrollen. De rest bij Geavanceerd. */
function QuickSettings({ line, agent, globalLabel, onChanged, onClose }: { line: AgentLine; agent: Agent; globalLabel: string; onChanged: () => void; onClose: () => void }) {
  const { backend, navigate } = useApp();
  const [tab, setTab] = useState<QTab>("model");
  const [msg, setMsg] = useState<{ ok: boolean; text: string } | null>(null);
  const [busy, setBusy] = useState(false);
  const [advanced, setAdvanced] = useState(false);
  // Model
  const [own, setOwn] = useState(!line.uses_default_model);
  const [prov, setProv] = useState<string>(line.uses_default_model ? "openai" : line.provider);
  const [model, setModel] = useState(line.uses_default_model ? "" : line.model);
  const [found, setFound] = useState<{ r: CheckResult; at: Date } | null>(null);
  // Rechten
  const presets = usePolled(useCallback(() => backend.agentPresets(line.id), [backend, line.id]), 60000);
  const [preset, setPreset] = useState<PermissionPreset>(line.preset);
  // Zelfstandigheid
  const bundle = usePolled(useCallback(() => backend.agentSettings(line.id), [backend, line.id]), 60000);
  const [autonomy, setAutonomy] = useState(line.autonomy);
  // Opdracht
  const [task, setTask] = useState("");

  const act = async (work: () => Promise<string>) => {
    setBusy(true);
    setMsg(null);
    try {
      setMsg({ ok: true, text: await work() });
      onChanged();
    } catch (e) {
      setMsg({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };
  const discover = async () => {
    setBusy(true);
    try {
      const r = prov === "ollama" ? await backend.checkOllama() : await backend.checkAi(prov as AiProvider);
      setFound({ r, at: new Date() });
    } catch (e) {
      setFound({ r: { ok: false, message: errorText(e), models: [] }, at: new Date() });
    } finally {
      setBusy(false);
    }
  };

  const shown = preset === "aanbevolen" ? presets.data?.recommended : preset === "beperkt" ? presets.data?.limited : preset === "ontwikkelaar" ? presets.data?.developer : line.tools;
  const nowList = new Set(permissionList(line.tools));
  const levels = bundle.data?.autonomy_levels ?? [];

  return (
    <div className="ac-panel" role="region" aria-label={`Snel instellen: ${line.name}`}>
      <div className="ac-tabs" role="tablist" aria-label="Snel instellen">
        {(
          [
            ["model", "AI-model"],
            ["rechten", "Rechten"],
            ["zelfstandig", "Zelfstandigheid"],
            ["opdracht", "Taak en opdracht"],
          ] as [QTab, string][]
        ).map(([id, label]) => (
          <button key={id} type="button" role="tab" aria-selected={tab === id} className={`btn small${tab === id ? " on" : " ghost"}`} onClick={() => setTab(id)}>
            {label}
          </button>
        ))}
        <span className="grow" />
        <button type="button" className="btn small ghost" onClick={() => setAdvanced(true)}>
          Geavanceerd
        </button>
        <button type="button" className="btn small ghost" aria-label="Sluiten" onClick={onClose}>
          <X size={14} aria-hidden />
        </button>
      </div>

      {tab === "model" && (
        <>
          <div className="ac-seg" role="group" aria-label="Model van deze agent">
            <button type="button" aria-pressed={!own} onClick={() => setOwn(false)}>
              Aanbevolen (automatisch)
            </button>
            <button type="button" aria-pressed={own} onClick={() => setOwn(true)}>
              Eigen model
            </button>
          </div>
          {!own && (
            <p className="muted small">
              Volgt het model van iedereen: <b>{globalLabel}</b>. Werkt die AI even niet, dan neemt een andere gekoppelde AI het vanzelf over: gratis Ollama altijd, een
              andere betaalde AI alleen als jij dat bij deze agent hebt toegestaan.
            </p>
          )}
          {own && (
            <>
              <label className="field">
                AI-dienst
                <select
                  value={prov}
                  onChange={(e) => {
                    setProv(e.target.value);
                    setModel("");
                    setFound(null);
                  }}
                >
                  {AI_PROVIDERS.map((p) => (
                    <option key={p.id} value={p.id}>
                      {p.label}
                    </option>
                  ))}
                </select>
              </label>
              <ModelPicker
                provider={prov}
                providerLabel={aiProvider(prov)?.label ?? prov}
                models={found?.r.models ?? null}
                message={found?.r.message ?? null}
                ok={found ? found.r.ok : null}
                checkedAt={found?.at ?? null}
                value={model}
                busy={busy}
                onPick={setModel}
                onDiscover={() => void discover()}
              />
              <p className="muted small">Een betaalde AI kost geld per gebruik bij die dienst. ARNET gebruikt hem alleen voor deze agent, binnen zijn budget.</p>
            </>
          )}
          <div className="row">
            <button
              type="button"
              className="btn primary"
              disabled={busy || (own && !model.trim() && prov !== "ollama")}
              onClick={() =>
                void act(async () => {
                  await backend.agentSetModel(line.id, own ? prov : "standaard", own ? model : "");
                  return own ? `${line.name} gebruikt nu ${aiProvider(prov)?.label ?? prov}${model ? ` · ${model}` : ""}.` : `${line.name} gebruikt nu hetzelfde model als iedereen.`;
                })
              }
            >
              Opslaan
            </button>
          </div>
        </>
      )}

      {tab === "rechten" && (
        <>
          <div className="ac-seg" role="group" aria-label="Rechten van deze agent">
            {(["aanbevolen", "beperkt", "ontwikkelaar", "aangepast"] as PermissionPreset[]).map((p) => (
              <button key={p} type="button" aria-pressed={preset === p} onClick={() => setPreset(p)}>
                {PRESET_LABEL[p]}
              </button>
            ))}
          </div>
          <p className="muted">{PRESET_HELP[preset]}</p>
          {shown && (
            <ul className="ac-perms" aria-label="Wat deze agent mag">
              {permissionList(shown).map((p) => (
                <li key={p}>
                  <Check size={15} aria-hidden /> {p}
                  {!nowList.has(p) && <span className="ac-pill ok">nieuw</span>}
                </li>
              ))}
              {[...nowList]
                .filter((p) => !permissionList(shown).includes(p))
                .map((p) => (
                  <li key={p} className="off">
                    <X size={15} aria-hidden /> {p}
                  </li>
                ))}
            </ul>
          )}
          <div className="row">
            {preset === "aangepast" ? (
              <button type="button" className="btn" onClick={() => setAdvanced(true)}>
                Rechten zelf instellen
              </button>
            ) : (
              <button
                type="button"
                className="btn primary"
                disabled={busy || preset === line.preset}
                onClick={() =>
                  void act(async () => {
                    const r = await backend.agentApplyPreset(line.id, preset);
                    return r.changed.length ? (preset === "aanbevolen" ? "Aanbevolen rechten toegepast." : preset === "ontwikkelaar" ? "Ontwikkelaarsrechten toegepast." : "Beperkte rechten toegepast.") : "Deze rechten had de agent al.";
                  })
                }
              >
                {preset === "aanbevolen" ? "Aanbevolen rechten toepassen" : preset === "ontwikkelaar" ? "Ontwikkelaarsrechten toepassen" : "Beperkte rechten toepassen"}
              </button>
            )}
          </div>
        </>
      )}

      {tab === "zelfstandig" && (
        <>
          <div className="ac-seg" role="group" aria-label="Hoe zelfstandig werkt deze agent?">
            {levels.map(([n, label]) => (
              <button key={n} type="button" aria-pressed={autonomy === n} onClick={() => setAutonomy(n)}>
                {n} · {label}
              </button>
            ))}
          </div>
          <p className="muted">{levels.find(([n]) => n === autonomy)?.[2] ?? ""} Geld en versturen blijven altijd binnen jouw limieten en goedkeuringen.</p>
          <div className="row">
            <button
              type="button"
              className="btn primary"
              disabled={busy || !bundle.data || autonomy === line.autonomy}
              onClick={() =>
                void act(async () => {
                  const cfg = structuredClone(bundle.data!.stored.config);
                  cfg.autonomy = autonomy;
                  await backend.agentSettingsSave(line.id, cfg, "zelfstandigheid (snel instellen)");
                  bundle.reload();
                  return `Zelfstandigheid van ${line.name} is nu ${autonomy}.`;
                })
              }
            >
              Opslaan
            </button>
          </div>
        </>
      )}

      {tab === "opdracht" && (
        <>
          <p>
            <b>{line.role}</b>
            {agent.purpose ? ` — ${agent.purpose}` : ""}
          </p>
          <label className="field">
            Opdracht voor {line.name}
            <textarea rows={2} value={task} onChange={(e) => setTask(e.target.value)} placeholder="Bijv. bedenk drie posts voor de nieuwe collectie" />
          </label>
          <div className="row">
            <button
              type="button"
              className="btn primary"
              disabled={busy || !task.trim() || line.status === "gepauzeerd"}
              onClick={() =>
                void act(async () => {
                  const text = task.trim();
                  const w = await backend.workCreate({ agent_id: line.id, title: text.length > 80 ? `${text.slice(0, 77)}…` : text, description: text, required_outputs: "", acceptance_criteria: "", priority: 2 });
                  setTask("");
                  return `Opdracht #${w.id} staat klaar bij ${w.agent_name}. Je ziet de voortgang bij ARIA → Taken.`;
                })
              }
            >
              Opdracht geven
            </button>
            <button type="button" className="btn" onClick={() => navigate("team")}>
              Naam en rol wijzigen
            </button>
          </div>
        </>
      )}

      {msg && (
        <p className={msg.ok ? "ac-note" : "error-banner"} role="status">
          {msg.text}
        </p>
      )}
      {advanced && (
        <AgentSettings
          agent={agent}
          onClose={() => {
            setAdvanced(false);
            onChanged();
          }}
        />
      )}
    </div>
  );
}
