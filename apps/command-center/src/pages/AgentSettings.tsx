import { useCallback, useEffect, useState, type ReactNode } from "react";
import { useApp } from "../App";
import { ModelPicker } from "../components/ModelPicker";
import { MoreInfo } from "../components/MoreInfo";
import { aiProvider } from "../lib/rules";
import { errorText } from "../lib/api";
import { AI_PROVIDERS, formatLlmMetrics } from "../lib/rules";
import { centsToInput, formatCents, formatDateTime, parseEuroInput } from "../lib/format";
import { EvalTab, ImproveTab, MemoryTab } from "./AgentKnowledge";
import type { AiProvider, CheckResult, Agent, AgentConfig, AgentSettingsBundle, AgentTestResult, ArnetLlmModel, ArnetLlmPreview, ModelReference } from "../lib/types";

type Tab = "intelligentie" | "instructies" | "autonomie" | "rechten" | "budget" | "geheugen" | "evaluaties" | "verbeteren" | "geschiedenis";
const TABS: [Tab, string][] = [
  ["intelligentie", "Intelligentie"],
  ["instructies", "Instructies"],
  ["autonomie", "Autonomie"],
  ["rechten", "Rechten"],
  ["budget", "Budget en gebruik"],
  ["geheugen", "Geheugen"],
  ["evaluaties", "Evaluaties"],
  ["verbeteren", "Verbeteren"],
  ["geschiedenis", "Versies"],
];

const PROVIDERS: [string, string][] = [["standaard", "Zoals bij Instellingen"], ["arnet_llm", "ARNET LLM (eigen GGUF, lokaal)"], ...AI_PROVIDERS.map((p): [string, string] => [p.id, p.id === "ollama" ? "Ollama (op deze computer)" : p.label])];

const numOrNull = (v: string): number | null => {
  const t = v.trim();
  if (!t) return null;
  const n = Number(t.replace(",", "."));
  return Number.isFinite(n) ? n : null;
};

/** Instellingen van één agent (B60): model, instructies, autonomie, rechten, budget en versies. */
export function AgentSettings({ agent, onClose }: { agent: Agent; onClose: () => void }) {
  const { backend, settings } = useApp();
  // Modelkiezer per agent (B191): gevonden lijsten per aanbieder, alleen na een klik op "Modellen zoeken".
  const [found, setFound] = useState<Record<string, { r: CheckResult; at: Date }>>({});
  const [finding, setFinding] = useState(false);
  const discover = async (provider: string) => {
    setFinding(true);
    try {
      const r = provider === "ollama" ? await backend.checkOllama() : await backend.checkAi(provider as AiProvider);
      setFound((f) => ({ ...f, [provider]: { r, at: new Date() } }));
    } catch (e) {
      setFound((f) => ({ ...f, [provider]: { r: { ok: false, message: errorText(e), models: [] }, at: new Date() } }));
    } finally {
      setFinding(false);
    }
  };
  const picker = (provider: string, value: string, onPick: (id: string) => void, field: ReactNode) => (
    <ModelPicker
      provider={provider}
      providerLabel={aiProvider(provider)?.label ?? provider}
      models={found[provider]?.r.models ?? null}
      message={found[provider]?.r.message ?? null}
      ok={found[provider] ? found[provider].r.ok : null}
      checkedAt={found[provider]?.at ?? null}
      value={value}
      busy={finding}
      onPick={onPick}
      onDiscover={() => void discover(provider)}
    >
      {field}
    </ModelPicker>
  );
  const [bundle, setBundle] = useState<AgentSettingsBundle | null>(null);
  const [draft, setDraft] = useState<AgentConfig | null>(null);
  const [tab, setTab] = useState<Tab>("intelligentie");
  const [message, setMessage] = useState<{ ok: boolean; text: string } | null>(null);
  const [busy, setBusy] = useState(false);
  const [testPrompt, setTestPrompt] = useState("");
  const [testResult, setTestResult] = useState<AgentTestResult | null>(null);
  const [localModels, setLocalModels] = useState<ArnetLlmModel[]>([]);
  const [localModel, setLocalModel] = useState("");
  const [localAccepted, setLocalAccepted] = useState(false);
  const [localResult, setLocalResult] = useState<ArnetLlmPreview | null>(null);
  const [taskAccepted, setTaskAccepted] = useState(false);
  const [taskAnswer, setTaskAnswer] = useState<string | null>(null);
  const [transfer, setTransfer] = useState("");

  const load = useCallback(async () => {
    const b = await backend.agentSettings(agent.id);
    setBundle(b);
    setDraft(structuredClone(b.stored.config));
  }, [backend, agent.id]);

  useEffect(() => {
    load().catch((e) => setMessage({ ok: false, text: errorText(e) }));
    backend.arnetLlmModels().then(setLocalModels).catch(() => setLocalModels([]));
  }, [load, backend]);

  const run = async (f: () => Promise<string | void>) => {
    setBusy(true);
    setMessage(null);
    try {
      const text = await f();
      if (text) setMessage({ ok: true, text });
    } catch (e) {
      setMessage({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };

  if (!bundle || !draft) {
    return <section className="card">{message ? <p className="error-text">{message.text}</p> : <p className="muted">Laden…</p>}</section>;
  }
  const set = (f: (c: AgentConfig) => void) => {
    const c = structuredClone(draft);
    f(c);
    setDraft(c);
  };
  const changed = JSON.stringify(draft) !== JSON.stringify(bundle.stored.config);
  const caps = bundle.capabilities[draft.model.primary.provider] ?? { temperature: false, max_output_tokens: false, effort: false };
  const savedNative = bundle.stored.config.model.primary.provider === "arnet_llm";
  const save = () =>
    run(async () => {
      const s = await backend.agentSettingsSave(agent.id, draft, "");
      await load();
      return `Opgeslagen als versie ${s.version}.`;
    });

  return (
    <section className="card" aria-label={`Instellingen ${agent.name}`}>
      <div className="row between">
        <h2 className="section-title">Instellingen: {agent.name}</h2>
        <button className="btn ghost" onClick={onClose}>
          Sluiten
        </button>
      </div>
      <p className="muted">
        Versie {bundle.stored.version === 0 ? "standaard (nog niet gewijzigd)" : bundle.stored.version}
        {bundle.stored.updated_at && ` · gewijzigd ${formatDateTime(bundle.stored.updated_at)}`}. Alleen jij kunt dit wijzigen; een
        agent kan zijn eigen rechten of budget nooit verhogen. Geld vraagt altijd jouw goedkeuring, behalve binnen de automatische
        limiet die je zelf instelt.
      </p>
      {/* B220: de vijf tabbladen die je het vaakst nodig hebt; geheugen, evaluaties, verbeteren en versies onder "Meer". */}
      <div className="row" role="tablist">
        {TABS.slice(0, 5).map(([id, label]) => (
          <button key={id} role="tab" aria-selected={tab === id} className={`btn ${tab === id ? "primary" : "ghost"}`} onClick={() => setTab(id)}>
            {label}
          </button>
        ))}
        <details className="tab-more" open={TABS.slice(5).some(([id]) => id === tab) || undefined}>
          <summary className="btn ghost">Meer</summary>
          <span className="row">
            {TABS.slice(5).map(([id, label]) => (
              <button key={id} role="tab" aria-selected={tab === id} className={`btn ${tab === id ? "primary" : "ghost"}`} onClick={() => setTab(id)}>
                {label}
              </button>
            ))}
          </span>
        </details>
      </div>

      {tab === "intelligentie" && (
        <div className="stack">
          <label className="field">
            <span>AI-aanbieder</span>
            <select aria-label="AI-aanbieder" value={draft.model.primary.provider} onChange={(e) => set((c) => {
              const wasLocal = c.model.primary.provider === "arnet_llm";
              c.model.primary.provider = e.target.value;
              if (e.target.value === "arnet_llm") {
                c.model.primary.model = "";
                c.model.fallback = null;
                c.model.temperature = null;
                c.model.effort = null;
                c.model.max_retries = 0;
                c.model.max_output_tokens = 64;
                c.model.timeout_secs = 120;
              } else if (wasLocal) {
                c.model.primary.model = "";
              }
              // Eerst gratis lokaal heeft alleen zin vóór een betaalde hoofd-AI (B78).
              if (e.target.value === "ollama" || e.target.value === "arnet_llm") c.model.local_first = null;
            })}>
              {PROVIDERS.map(([id, label]) => (
                <option key={id} value={id}>
                  {label}
                </option>
              ))}
            </select>
          </label>
          {draft.model.primary.provider === "arnet_llm" ? (
            <label className="field">
              <span>Model</span>
              <select value={draft.model.primary.model} onChange={(e) => set((c) => (c.model.primary.model = e.target.value))}>
                <option value="">Selecteer eerst een gecontroleerd GGUF-model</option>
                {localModels.map((m) => <option key={m.sha256} value={m.name}>{m.name}</option>)}
              </select>
            </label>
          ) : (
            picker(
              draft.model.primary.provider === "standaard" ? settings?.ai_provider ?? "ollama" : draft.model.primary.provider,
              draft.model.primary.model,
              (id) => set((c) => (c.model.primary.model = id)),
              <label className="field">
                <span>Model</span>
                <input placeholder="leeg = standaard" value={draft.model.primary.model} onChange={(e) => set((c) => (c.model.primary.model = e.target.value.trim()))} />
              </label>,
            )
          )}
          {draft.model.primary.provider === "arnet_llm" && (
            <p className="card-note" role="note">
              Eigen GGUF-model, alleen CPU. Vereist een geverifieerde lokale runtime en voldoende RAM.
              Geen cloud-fallback, geen automatische retries, maximaal 64 outputtokens en een vaste timeout van 120 seconden.
              Token- en eurobudgetlimieten worden nog niet gemeten en zijn daarom niet toegestaan.
              Bewaar eerst je keuze; de agent gebruikt dan uitsluitend dit lokale model voor teksttaken.
            </p>
          )}
          {/* B220: technische instellingen ingeklapt; de keuze van het model staat erboven. */}
          <details className="mk-adv">
            <summary>Technische instellingen (reservemodel, kosten besparen, creativiteit, wachttijd)</summary>
          {draft.model.primary.provider !== "arnet_llm" && <label className="field">
            <span>Reservemodel (bij een fout)</span>
            <input
              placeholder="leeg = geen"
              value={draft.model.fallback?.model ?? ""}
              onChange={(e) =>
                set((c) => {
                  const m = e.target.value.trim();
                  c.model.fallback = m ? { provider: c.model.fallback?.provider ?? c.model.primary.provider, model: m } : null;
                })
              }
            />
          </label>}
          {!["ollama", "arnet_llm"].includes(draft.model.primary.provider) && (
            <div className="stack" role="group" aria-label="Kosten besparen">
              <label className="row">
                <input type="checkbox" checked={!!draft.model.local_first}
                  onChange={(e) => set((c) => (c.model.local_first = e.target.checked ? { provider: "ollama", model: "" } : null))} />
                Eerst gratis lokaal proberen (Ollama op deze computer)
              </label>
              {draft.model.local_first &&
                picker(
                  "ollama",
                  draft.model.local_first.model,
                  (id) => set((c) => (c.model.local_first = { provider: "ollama", model: id })),
                  <label className="field">
                    <span>Lokaal model (leeg = het eerste gedownloade Ollama-model)</span>
                    <input value={draft.model.local_first.model}
                      onChange={(e) => set((c) => (c.model.local_first = { provider: "ollama", model: e.target.value.trim() }))} />
                  </label>,
                )}
            </div>
          )}
          {(draft.model.local_first || draft.model.fallback) && draft.model.primary.provider !== "arnet_llm" && (
            <label className="row">
              <input type="checkbox" checked={draft.model.allow_paid_fallback === true}
                onChange={(e) => set((c) => (c.model.allow_paid_fallback = e.target.checked))} />
              Betaalde AI mag het overnemen als de vorige AI faalt (kost geld)
            </label>
          )}
          {(draft.model.local_first || draft.model.fallback) && draft.model.allow_paid_fallback !== true && (
            <p className="card-note">Lukt de vorige AI niet, dan stopt ARNET en meldt het wat de betaalde AI naar schatting had gekost. Er wordt niets betaald zonder dit vinkje.</p>
          )}
          {caps.temperature && (
            <label className="field">
              <span>Creativiteit (temperatuur 0–2, leeg = standaard)</span>
              <input value={draft.model.temperature ?? ""} onChange={(e) => set((c) => (c.model.temperature = numOrNull(e.target.value)))} />
            </label>
          )}
          {(caps.max_output_tokens || draft.model.primary.provider === "arnet_llm") && (
            <label className="field">
              <span>Maximale antwoordlengte (tokens, leeg = standaard)</span>
              <input value={draft.model.max_output_tokens ?? ""} onChange={(e) => set((c) => (c.model.max_output_tokens = numOrNull(e.target.value)))} />
            </label>
          )}
          {caps.effort && (
            <label className="field">
              <span>Denkniveau</span>
              <select value={draft.model.effort ?? ""} onChange={(e) => set((c) => (c.model.effort = e.target.value || null))}>
                <option value="">standaard</option>
                <option value="low">laag (snel, goedkoop)</option>
                <option value="medium">middel</option>
                <option value="high">hoog (grondig)</option>
              </select>
            </label>
          )}
          {draft.model.primary.provider !== "arnet_llm" && <label className="field">
            <span>Wachttijd (seconden)</span>
            <input value={draft.model.timeout_secs} onChange={(e) => set((c) => (c.model.timeout_secs = numOrNull(e.target.value) ?? 0))} />
          </label>}
          {draft.model.primary.provider !== "arnet_llm" && <label className="field">
            <span>Opnieuw proberen bij een tijdelijke fout (0–3)</span>
            <input value={draft.model.max_retries} onChange={(e) => set((c) => (c.model.max_retries = numOrNull(e.target.value) ?? 0))} />
          </label>}
          </details>
          <p className="card-note">Instellingen die deze aanbieder niet gebruikt, worden niet getoond.</p>
        </div>
      )}

      {tab === "instructies" && (
        <div className="stack">
          {(
            [
              ["system", "Basisinstructies"],
              ["role", "Rol"],
              ["goals", "Doelen en prioriteiten"],
              ["style", "Schrijfstijl"],
              ["escalation", "Stop en vraag het mij als…"],
            ] as const
          ).map(([key, label]) => (
            <label key={key} className="field">
              <span>{label}</span>
              <textarea aria-label={label} rows={3} value={draft.prompts[key]} onChange={(e) => set((c) => (c.prompts[key] = e.target.value))} />
            </label>
          ))}
          <label className="field">
            <span>Nooit doen (één per regel)</span>
            <textarea
              aria-label="Nooit doen"
              rows={3}
              value={draft.prompts.prohibited.join("\n")}
              onChange={(e) => set((c) => (c.prompts.prohibited = e.target.value.split("\n").map((x) => x.trim()).filter(Boolean)))}
            />
          </label>
          <p className="card-note">De vaste veiligheidsregels van ARNET gaan altijd voor; deze instructies komen erbij.</p>
        </div>
      )}

      {tab === "autonomie" && (
        <div className="stack" role="radiogroup" aria-label="Autonomie">
          {bundle.autonomy_levels.map(([level, label, uitleg]) => (
            <label key={level} className="toggle">
              <input type="radio" name={`autonomie-${agent.id}`} checked={draft.autonomy === level} onChange={() => set((c) => (c.autonomy = level))} />
              <span>
                <strong>
                  {level} — {label}
                </strong>
                <span className="muted block">{uitleg}</span>
              </span>
            </label>
          ))}
          <p className="card-note">
            Ook op het hoogste niveau gelden je harde limieten, rechten en de noodstop. De automatische limiet stel je bij de kaart
            van de agent in (Limieten).
          </p>
        </div>
      )}

      {tab === "rechten" && (
        <table className="log-table">
          <thead>
            <tr>
              <th>Gereedschap</th>
              {bundle.ops.map((o) => (
                <th key={o.id}>{o.label}</th>
              ))}
            </tr>
          </thead>
          <tbody>
            {bundle.tools.map((t) => (
              <tr key={t.id}>
                <td>{t.label}</td>
                {bundle.ops.map((o) => (
                  <td key={o.id}>
                    <input
                      type="checkbox"
                      aria-label={`${t.label}: ${o.label}`}
                      checked={(draft.tools[t.id] ?? []).includes(o.id)}
                      onChange={(e) =>
                        set((c) => {
                          const list = new Set(c.tools[t.id] ?? []);
                          if (e.target.checked) list.add(o.id);
                          else list.delete(o.id);
                          if (list.size) c.tools[t.id] = bundle.ops.map((x) => x.id).filter((x) => list.has(x));
                          else delete c.tools[t.id];
                        })
                      }
                    />
                  </td>
                ))}
              </tr>
            ))}
          </tbody>
        </table>
      )}

      {tab === "budget" && (
        <div className="stack">
          <p>
            Vandaag: {bundle.usage.calls_today} aanroep(en), {bundle.usage.tokens_today} tokens
            {bundle.usage.cents_today !== null ? ` (${formatCents(bundle.usage.cents_today)})` : " (kosten onbekend: geen prijs ingevuld of geen verbruik gemeld door de aanbieder)"}. Deze
            maand: {bundle.usage.tokens_month} tokens
            {bundle.usage.cents_month !== null ? ` (${formatCents(bundle.usage.cents_month)})` : ""}.
          </p>
          {(
            [
              ["tokens_per_day", "Tokens per dag (leeg = geen grens)"],
              ["tokens_per_month", "Tokens per maand (leeg = geen grens)"],
            ] as const
          ).map(([key, label]) => (
            <label key={key} className="field">
              <span>{label}</span>
              <input value={draft.budget[key] ?? ""} onChange={(e) => set((c) => (c.budget[key] = numOrNull(e.target.value)))} />
            </label>
          ))}
          {(
            [
              ["cents_per_day", "AI-kosten per dag in euro (leeg = geen grens)"],
              ["cents_per_month", "AI-kosten per maand in euro (leeg = geen grens)"],
              ["cents_per_request", "Geschatte kosten per AI-aanroep in euro"],
              ["price_input_cents_per_mtok", "Prijs per miljoen invoertokens in euro"],
              ["price_output_cents_per_mtok", "Prijs per miljoen uitvoertokens in euro"],
            ] as const
          ).map(([key, label]) => (
            <label key={key} className="field">
              <span>{label}</span>
              <input
                // Na "Overnemen" (openbare prijs) moet het veld de nieuwe waarde tonen.
                key={`${key}-${draft.budget[key] ?? ""}`}
                defaultValue={draft.budget[key] === null ? "" : centsToInput(draft.budget[key])}
                onBlur={(e) =>
                  set((c) => {
                    const v = parseEuroInput(e.target.value);
                    c.budget[key] = v === undefined ? c.budget[key] : v;
                  })
                }
              />
            </label>
          ))}
          {draft.model.primary.provider !== "arnet_llm" && draft.model.primary.provider !== "ollama" && (
            <PriceReference
              provider={draft.model.primary.provider}
              model={draft.model.primary.model}
              onApply={(input, output) => set((c) => {
                c.budget.price_input_cents_per_mtok = input;
                c.budget.price_output_cents_per_mtok = output;
              })}
            />
          )}
          {draft.model.primary.provider === "arnet_llm" ? (
            <p className="card-note">ARNET LLM draait lokaal. Zolang tokenmeting ontbreekt, kun je geen token- of eurobudgetlimieten opslaan; ongekende tokenaantallen worden niet als nul geboekt.</p>
          ) : (
            <p className="card-note">Deze grenzen gelden per agent. De organisatiebrede limieten staan bij AI kiezen. Betaalde AI met budget vereist een maximale antwoordlengte en geldige EUR-prijzen. Kosten zijn schattingen, geen factuurgarantie. Ollama blijft lokaal en gratis.</p>
          )}
        </div>
      )}

      {tab === "geheugen" && <MemoryTab agent={agent} />}

      {tab === "evaluaties" && <EvalTab agent={agent} draft={draft} changed={changed} />}

      {tab === "verbeteren" && <ImproveTab agent={agent} onConfigChanged={load} />}

      {tab === "geschiedenis" && (
        <div className="stack">
          {bundle.versions.length === 0 && <p className="muted">Nog geen wijzigingen: de standaardinstellingen gelden.</p>}
          {bundle.versions.length > 0 && (
            <table className="log-table">
              <thead>
                <tr>
                  <th>Versie</th>
                  <th>Wanneer</th>
                  <th>Notitie</th>
                  <th />
                </tr>
              </thead>
              <tbody>
                {bundle.versions.map((v) => (
                  <tr key={v.version}>
                    <td>{v.version}</td>
                    <td>{formatDateTime(v.created_at)}</td>
                    <td>{v.note}</td>
                    <td>
                      {v.version !== bundle.stored.version && (
                        <button
                          className="btn ghost"
                          disabled={busy}
                          onClick={() =>
                            run(async () => {
                              const s = await backend.agentSettingsRestore(agent.id, v.version);
                              await load();
                              return `Versie ${v.version} teruggezet (nu versie ${s.version}).`;
                            })
                          }
                        >
                          Terugzetten
                        </button>
                      )}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
          <div className="row">
            <button
              className="btn ghost"
              disabled={busy}
              onClick={() =>
                run(async () => {
                  setTransfer(await backend.agentSettingsExport(agent.id));
                  return "Hieronder staan de instellingen als tekst om te bewaren of op een andere computer te importeren.";
                })
              }
            >
              Exporteren
            </button>
            <button
              className="btn ghost"
              disabled={busy || !transfer.trim()}
              onClick={() =>
                run(async () => {
                  const s = await backend.agentSettingsImport(agent.id, transfer);
                  await load();
                  return `Geïmporteerd als versie ${s.version}.`;
                })
              }
            >
              Importeren
            </button>
            <button
              className="btn ghost"
              disabled={busy}
              onClick={() =>
                run(async () => {
                  const s = await backend.agentSettingsReset(agent.id);
                  await load();
                  return `Standaardinstellingen teruggezet (versie ${s.version}).`;
                })
              }
            >
              Standaard terugzetten
            </button>
          </div>
          <textarea aria-label="Instellingen als tekst" rows={4} value={transfer} onChange={(e) => setTransfer(e.target.value)} placeholder="Plak hier een geëxporteerd agentbestand om te importeren" />
        </div>
      )}

      <div className="stack">
        <label className="field">
          <span>Uitproberen (wordt niet opgeslagen)</span>
          <input aria-label="Testvraag" value={testPrompt} placeholder="bijv. Stel jezelf in twee zinnen voor" onChange={(e) => setTestPrompt(e.target.value)} />
        </label>
        <div className="row">
          <button
            className="btn ghost"
            disabled={busy || !testPrompt.trim() || draft.model.primary.provider === "arnet_llm"}
            onClick={() =>
              run(async () => {
                setTestResult(await backend.agentSettingsTest(agent.id, draft, testPrompt));
              })
            }
          >
            Testen
          </button>
          <button className="btn primary" disabled={busy || !changed} onClick={save}>
            Opslaan
          </button>
          {changed && <span className="muted">Niet opgeslagen wijzigingen</span>}
        </div>
        {draft.model.primary.provider === "arnet_llm" && (
          <p className="card-note">Voor deze aanbieder gebruik je de afzonderlijke lokale agenttest hieronder; die vereist handmatige bevestiging en echte desktopinference.</p>
        )}
        {testResult && (
          <div className="signal" role="note">
            <p className="pre-line">{testResult.text}</p>
            <p className="card-note">
              {testResult.provider}/{testResult.model} · {testResult.input_tokens} + {testResult.output_tokens} tokens · {testResult.millis} ms
              {testResult.cost_cents !== null ? ` · €${(testResult.cost_cents / 100).toFixed(4)}` : ""}
            </p>
          </div>
        )}
        <section className="stack" role="region" aria-label="ARNET LLM lokale agenttest">
          <h3>ARNET LLM — lokale agenttest</h3>
          <MoreInfo summary="Test deze agent lokaal op je eigen pc met een GGUF-model (zonder cloud-API of acties).">
            <p className="card-note">
              Probeer deze agent met een geverifieerd GGUF-model op je eigen computer. Dit gebruikt de OPGESLAGEN
              agentinstructies en AI-rechten, zonder cloud-API of wijziging van je AI-aanbieder.
              Er worden geen acties uitgevoerd. Token- en eurobudgetlimieten kunnen nog niet worden gemeten:
              bij ingestelde tokenlimieten wordt de proef geweigerd.
            </p>
          </MoreInfo>
          <label className="field">
            <span>Geïmporteerd lokaal model</span>
            <select value={localModel} disabled={busy} onChange={(e) => { setLocalModel(e.target.value); setLocalResult(null); }}>
              <option value="">Selecteer een model uit AI kiezen</option>
              {localModels.map((model) => <option key={model.sha256} value={model.name}>{model.name}</option>)}
            </select>
          </label>
          {localModels.length === 0 && <p className="muted">Importeer eerst een GGUF-model bij AI kiezen.</p>}
          <label className="toggle">
            <input type="checkbox" checked={localAccepted} disabled={busy} onChange={(e) => setLocalAccepted(e.target.checked)} />
            Ik start deze lokale agenttest zelf, zonder automatische routering of betaalde fallback.
          </label>
          <button className="btn ghost" disabled={busy || !testPrompt.trim() || !localModel || !localAccepted || changed}
            onClick={() => run(async () => {
              setLocalResult(null);
              setLocalResult(await backend.arnetLlmAgentPreview(agent.id, localModel, testPrompt, localAccepted));
              return "Lokale agenttest voltooid; er is geen cloud-API aangeroepen.";
            })}>
            Test agent lokaal met ARNET LLM
          </button>
          {changed && <p className="muted">Sla eerst je gewijzigde agentinstellingen op. De lokale test gebruikt alleen opgeslagen rechten en instructies.</p>}
          {localResult && (
            <div className="signal" role="note">
              <p className="pre-line">{localResult.text}</p>
              <p className="card-note">{localResult.model} · CPU-only · tokengebruik onbekend</p>
              <p className="card-note">Gemeten op deze computer: {formatLlmMetrics(localResult.metrics)}</p>
            </div>
          )}
        </section>
        {draft.model.primary.provider === "arnet_llm" && (
          <section className="stack" role="region" aria-label="ARNET LLM opgeslagen teksttaak">
            <h3>ARNET LLM — teksttaak uitvoeren</h3>
            <MoreInfo summary="Voert één lokale teksttaak uit met je opgeslagen model en rechten (geen externe tools of cloud).">
              <p className="card-note">
                Voer één lokale teksttaak uit met het OPGESLAGEN model en de OPGESLAGEN rechten.
                Geen externe tools, automatische acties, API-betalingen of cloud-fallback.
                De noodstop en modelintegriteit worden opnieuw gecontroleerd.
                Tokengebruik is nog niet betrouwbaar meetbaar.
              </p>
            </MoreInfo>
            <p className="card-note">
              {savedNative
                ? `Opgeslagen lokaal model: ${bundle.stored.config.model.primary.model}`
                : "Bewaar eerst je ARNET LLM-provider en geregistreerde model om deze teksttaak te starten."}
            </p>
            <label className="toggle">
              <input type="checkbox" checked={taskAccepted} disabled={busy || changed || !savedNative}
                onChange={(e) => setTaskAccepted(e.target.checked)} />
              Ik geef toestemming voor deze ene lokale, alleen-tekst-agenttaak.
            </label>
            <button className="btn primary" disabled={busy || changed || !savedNative || !taskAccepted || !testPrompt.trim()}
              onClick={() => run(async () => {
                setTaskAnswer(null);
                // Toestemming geldt voor precies één poging, ook als die mislukt.
                setTaskAccepted(false);
                const answer = await backend.arnetLlmAgentTask(agent.id, testPrompt, taskAccepted);
                setTaskAnswer(answer);
                return "Lokale ARNET LLM-teksttaak uitgevoerd zonder cloud of externe tools.";
              })}>
              Voer opgeslagen ARNET LLM-teksttaak uit
            </button>
            {taskAnswer && (
              <div className="signal" role="note" aria-label="ARNET LLM teksttaakresultaat">
                <p className="pre-line">{taskAnswer}</p>
                <p className="card-note">Eigen CPU-model · kosten cloud-API €0 · tokengebruik onbekend</p>
              </div>
            )}
          </section>
        )}
        {message && (
          <p className={message.ok ? "ok-text" : "error-text"} role="status">
            {message.text}
          </p>
        )}
      </div>
    </section>
  );
}

/**
 * P2 stap 2 (B77): openbare prijs en kenmerken van het gekozen model opzoeken (OpenRouter, alleen
 * lezen). De gebruiker kiest de koers en neemt het voorstel bewust over; opslaan blijft apart.
 */
function PriceReference({ provider, model, onApply }: { provider: string; model: string; onApply: (input: number, output: number) => void }) {
  const { backend } = useApp();
  const [rate, setRate] = useState("");
  const [ref, setRef] = useState<ModelReference | null>(null);
  const [note, setNote] = useState<{ ok: boolean; text: string } | null>(null);
  const [busy, setBusy] = useState(false);
  useEffect(() => { setRef(null); setNote(null); }, [provider, model]);
  const eurPerUsd = Number(rate.trim().replace(",", "."));
  const rateOk = rate.trim() !== "" && Number.isFinite(eurPerUsd);
  const lookup = async () => {
    setBusy(true); setNote(null); setRef(null);
    try { setRef(await backend.agentModelReference(provider, model, eurPerUsd)); }
    catch (e) { setNote({ ok: false, text: errorText(e) }); }
    finally { setBusy(false); }
  };
  return (
    <div className="stack" role="region" aria-label="Openbare prijs opzoeken">
      <h4>Prijs opzoeken</h4>
      <p className="muted">ARNET haalt de openbare prijs van {model.trim() ? <strong>{model}</strong> : "het gekozen model"} op bij OpenRouter (alleen lezen, kost niets) en rekent om met jouw koers. Controleer bij twijfel de prijspagina van de aanbieder; je eigen afspraken kunnen afwijken.</p>
      <label className="field">
        <span>Koers: euro per dollar (bijv. van je bank)</span>
        <input value={rate} inputMode="decimal" placeholder="bijv. 0,92" onChange={(e) => setRate(e.target.value)} />
      </label>
      <button className="btn ghost" disabled={busy || !rateOk} onClick={() => void lookup()}>
        {busy ? "Opzoeken…" : "Openbare prijs opzoeken"}
      </button>
      {ref && (
        <div className="signal" role="note" aria-label="Openbare prijs">
          <p>
            <strong>{ref.openrouter_id}</strong>: invoer ${ref.price.input_usd_per_million} en uitvoer ${ref.price.output_usd_per_million} per miljoen tokens
            {" "}(bron OpenRouter, {formatDateTime(ref.price.checked_at)}).
          </p>
          <p>
            Voorstel met koers {ref.eur_per_usd.toLocaleString("nl-NL")}: invoer {formatCents(ref.suggested_input_cents_per_mtok)} en uitvoer {formatCents(ref.suggested_output_cents_per_mtok)} per miljoen tokens (naar boven afgerond).
          </p>
          <p className="card-note">
            Kenmerken: {ref.context_length == null ? "contextlengte onbekend" : `context ${ref.context_length.toLocaleString("nl-NL")} tokens`} · hulpmiddelen {ref.supports_tools ? "ja" : "nee of onbekend"} · gestructureerde antwoorden {ref.supports_structured_output ? "ja" : "nee of onbekend"}
          </p>
          <button className="btn primary" onClick={() => {
            onApply(ref.suggested_input_cents_per_mtok, ref.suggested_output_cents_per_mtok);
            setNote({ ok: true, text: "Overgenomen in de prijsvelden. Klik Opslaan om het te bewaren." });
          }}>Overnemen in de prijsvelden</button>
        </div>
      )}
      {note && <p role="status" className={note.ok ? "ok-text" : "error-text"}>{note.text}</p>}
    </div>
  );
}
