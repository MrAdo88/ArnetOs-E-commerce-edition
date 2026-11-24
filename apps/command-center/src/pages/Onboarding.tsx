import { useEffect, useMemo, useRef, useState } from "react";
import { Check, Plus, Sparkles, Trash2 } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { hasKey, LANGS, systemLang, useT, type Key } from "../i18n";
import type {
  AgentProfile,
  AutomationIdea,
  OnboardingDraft,
  OnboardingFinished,
  OnboardingGoal,
  Settings,
  TeamPreset,
  TeamSlot,
  TeamSuggestion,
  TeamTemplate,
  UiLang,
  WorkspaceKind,
} from "../lib/types";
import { AccountPanel } from "../components/AccountPanel";
import { AvatarPicker } from "../components/AvatarPicker";
import { AvatarPortrait } from "../components/AvatarPortrait";
import { AriaAvatarWizard } from "../components/AriaAvatarWizard";
import { getAvatarPreset } from "../lib/avatarCatalog";
import { useAiStatus } from "./Dashboard";

// Openingswizard (B100, teams fase D): 7 stappen, hervatbaar (concept in de kern na elke stap),
// "Start mijn team" zonder duplicaten (kern: onboarding.rs). Geen sleutels of wachtwoorden in het
// concept: die gaan via de keyring. Bestaande gebruikers komen hier alleen vrijwillig ("Mijn team
// personaliseren") en verliezen niets.

const STEP_KEYS: Key[] = ["wiz.step.lang", "wiz.step.account", "wiz.step.company", "wiz.step.goals", "wiz.step.team", "wiz.step.ai", "wiz.step.review"];
const KINDS: WorkspaceKind[] = ["webshop", "dienstverlening", "marketing", "content", "software", "onderzoek", "persoonlijk", "anders"];
const GOALS: OnboardingGoal[] = ["verkopen", "klanten", "marketing", "content", "administratie", "software", "onderzoek", "planning"];
const EMPTY: OnboardingDraft = { step: 0, company: "", about: "", aim: "", works: "", time_sinks: "", kinds: [], goals: [], route: "", preset: "", team: [], ai: "", automations: [], key: "", work_mode: "", money_ask: null, notify: "", quiet: null };

/** Naam of rol van een template in de gekozen taal (de kern bewaart Nederlands). */
export function useAgentText() {
  const { t, lang } = useT();
  return (templateId: string, part: "name" | "role", fallback: string) => {
    const key = `agent.${templateId}.${part}`;
    return lang !== "nl" && hasKey(key) ? t(key) : fallback;
  };
}

function nextSlot(team: TeamSlot[]): string {
  let n = team.length + 1;
  while (team.some((s) => s.slot === `s${n}`)) n++;
  return `s${n}`;
}

function profileFor(name: string): AgentProfile {
  return { name, specialism: "", purpose: "", avatar: "", color: "", language: "", style: "" };
}

export function Onboarding({ settings }: { settings: Settings }) {
  const { backend, weergave, setWeergave, reloadSettings, navigate, onChange } = useApp();
  const { t, tErr, lang, dir } = useT();
  const agentText = useAgentText();
  const ai = useAiStatus();
  const [draft, setDraft] = useState<OnboardingDraft | null>(null);
  const [resumed, setResumed] = useState(false);
  const [templates, setTemplates] = useState<TeamTemplate[]>([]);
  const [ideas, setIdeas] = useState<{ suggestions: TeamSuggestion[]; presets: TeamPreset[] } | null>(null);
  const [autoIdeas, setAutoIdeas] = useState<AutomationIdea[]>([]);
  const [addRole, setAddRole] = useState("");
  const [avatarSlot, setAvatarSlot] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [companyError, setCompanyError] = useState(false);
  const [accountReady, setAccountReady] = useState<boolean | null>(null);
  const companyRef = useRef<HTMLInputElement>(null);
  const [done, setDone] = useState<OnboardingFinished | null>(null);
  const suggested = useMemo(systemLang, []);

  useEffect(() => {
    backend
      .onboardingLoad()
      .then((s) => {
        // Een afgeronde ronde opnieuw doorlopen ("Mijn team personaliseren"): bij het begin, zonder oude sleutel.
        const d = s.finished ? { ...s.draft, step: 0, key: "" } : s.draft;
        setResumed(!s.finished && s.draft.step > 0);
        setDraft({ ...EMPTY, ...d, company: d.company || settings.company_name });
      })
      .catch(() => setDraft({ ...EMPTY, company: settings.company_name }));
    backend.teamTemplates().then(setTemplates).catch(() => setTemplates([]));
    // B260 (klantsimulatie UX-001): is het ARNET-account op deze computer niet ingesteld, dan valt er in de
    // stap "Account" niets te doen en slaat de wizard hem over. Bij een fout tonen we de stap gewoon.
    backend.accountOptions().then((o) => setAccountReady(o.configured)).catch(() => setAccountReady(true));
  }, [backend, settings.company_name]);

  useEffect(() => {
    if (!draft) return;
    if (draft.step === 4) backend.onboardingIdeas(draft.kinds, draft.goals).then(setIdeas).catch(() => setIdeas(null));
    if (draft.step === 5 || draft.step === 6)
      backend
        .onboardingAutomations(draft.team.map((s) => s.template_id))
        .then(setAutoIdeas)
        .catch(() => setAutoIdeas([]));
  }, [backend, draft?.step]); // eslint-disable-line react-hooks/exhaustive-deps

  if (!draft) return <p className="muted">{t("common.loading")}</p>;

  const set = (patch: Partial<OnboardingDraft>) => setDraft({ ...draft, ...patch });
  const workMode = draft.work_mode || "gewoon";
  const tplName = (id: string) => {
    const tp = templates.find((x) => x.id === id);
    return agentText(id, "name", tp?.name ?? id);
  };

  // Bewaren na elke stap (hervatten na een onderbreking).
  const go = async (wanted: number) => {
    setError(null);
    setCompanyError(false);
    if (!draft) return;
    let step = wanted;
    if (wanted === 1) {
      // Nog niet bekend (meteen doorgeklikt)? Dan nu vragen, zodat de lege stap nooit even in beeld komt.
      const ready = accountReady ?? (await backend.accountOptions().then((o) => o.configured).catch(() => true));
      if (!ready) step = wanted > draft.step ? 2 : 0;
    }
    // De voorgestelde taal wordt een echte keuze zodra je verder gaat.
    if (draft.step === 0 && !weergave.ui_language) setWeergave({ ui_language: suggested });
    if (step > draft.step && draft.step === 2 && !draft.company.trim()) {
      // B260 (UX-002): de melding staat bij het veld en het veld komt in beeld, met de cursor erin.
      setCompanyError(true);
      companyRef.current?.focus();
      companyRef.current?.scrollIntoView?.({ block: "center" });
      return;
    }
    // Wie "Stel een team voor mij samen" koos en het voorstel ziet, hoeft niet nog apart op
    // "Gebruik dit voorstel" te tikken: Verder neemt het getoonde voorstel over.
    let current = draft;
    if (step > draft.step && draft.step === 4 && draft.team.length === 0 && draft.route === "voorstel" && ideas?.suggestions.length) {
      const team: TeamSlot[] = [];
      for (const s of ideas.suggestions) team.push({ slot: nextSlot(team), template_id: s.template_id, profile: profileFor(tplName(s.template_id)) });
      current = { ...draft, team };
    }
    if (step > draft.step && draft.step === 4 && current.team.length === 0) return setError(t("wiz.err.team"));
    setBusy(true);
    try {
      const s = await backend.onboardingSave({ ...current, step });
      setDraft(s.draft);
      setResumed(false);
    } catch (e) {
      setError(tErr(errorText(e)));
    } finally {
      setBusy(false);
    }
  };

  const chooseLang = (l: UiLang) => setWeergave({ ui_language: l });

  const fillTeam = (ids: string[], route: OnboardingDraft["route"], preset = "") => {
    const team: TeamSlot[] = [];
    for (const id of ids) team.push({ slot: nextSlot(team), template_id: id, profile: profileFor(tplName(id)) });
    set({ team, route, preset });
    setError(null);
  };

  const addSlot = (templateId: string) => {
    if (!templateId) return;
    const same = draft.team.filter((s) => s.template_id === templateId).length;
    const base = tplName(templateId);
    set({ team: [...draft.team, { slot: nextSlot(draft.team), template_id: templateId, profile: profileFor(same ? `${base} ${same + 1}` : base) }] });
  };

  const updateSlot = (slot: string, patch: Partial<AgentProfile>) =>
    set({ team: draft.team.map((s) => (s.slot === slot ? { ...s, profile: { ...s.profile, ...patch } } : s)) });

  const finish = async () => {
    setBusy(true);
    setError(null);
    try {
      // Werkwijze en geld: wat je ziet, is wat geldt (standaard "gewoon" en geld altijd vragen).
      const saved = await backend.onboardingSave({ ...draft, step: 6, work_mode: draft.work_mode || "gewoon", money_ask: draft.money_ask ?? true });
      setDraft(saved.draft);
      const r = await backend.onboardingFinish(saved.draft);
      setDone(r);
      // Wizard open houden voor de uitleg van ARIA (ook als hij als nieuwe gebruiker vanzelf opende).
      navigate("welkom");
      await reloadSettings();
    } catch (e) {
      setError(tErr(errorText(e)));
    } finally {
      setBusy(false);
    }
  };

  const skip = async () => {
    setBusy(true);
    try {
      if (!settings.welcome_done) await backend.patchSettings({ welcome_done: true, revision: settings.revision ?? "" });
      await reloadSettings();
      navigate("dashboard");
    } catch (e) {
      setError(tErr(errorText(e)));
      setBusy(false);
    }
  };

  const schedText = (i: AutomationIdea) => {
    const s = i.schedule;
    const days = s.days.map((d) => (hasKey(`day.${d}`) ? t(`day.${d}` as Key) : String(d))).join(", ");
    const key = `sched.${s.kind}` as Key;
    return `${t(key, { time: s.time, days, day: s.day_of_month, date: s.date })} (${weergave.timezone || Intl.DateTimeFormat().resolvedOptions().timeZone})`;
  };
  const autoTitle = (i: AutomationIdea) => (hasKey(`auto.${i.id}`) ? t(`auto.${i.id}` as Key) : i.title);
  const ownerOf = (i: AutomationIdea) => {
    const s = draft.team.find((x) => x.template_id === i.template_id);
    return s ? s.profile.name : "ARIA";
  };
  const templatesInTeam = draft.team.map((s) => s.template_id);
  const connections: Key[] = [
    ...(templatesInTeam.some((x) => x === "shopify" || x === "finance") ? (["conn.shopify"] as Key[]) : []),
    ...(templatesInTeam.some((x) => x === "klantenservice" || x === "facturatie") ? (["conn.email"] as Key[]) : []),
    ...(templatesInTeam.includes("marketing") ? (["conn.meta"] as Key[]) : []),
    ...(templatesInTeam.includes("stream") ? (["conn.obs"] as Key[]) : []),
  ];
  const specialists = draft.team.length;

  if (done) {
    const names = done.agents.map((a) => a.name).join(", ");
    const ready = [t("wiz.review.teamValue", { n: done.agents.length }), ...(done.automations.length ? [`${done.automations.length} × ${t("wiz.review.automations").toLowerCase()}`] : [])];
    const todo = [...(ai.aiReady ? [] : [t("wiz.review.aiMissing")]), ...done.missing];
    const hasBriefing = done.automations.length > 0 || done.agents.some((a) => a.template_id === "assistent" || a.id === "assistent");
    return (
      <section className="card stack onboarding" role="dialog" aria-label={t("wiz.title")} dir={dir}>
        <h2 className="section-title">
          <Check size={18} aria-hidden /> {t("wiz.done.title")}
        </h2>
        <div className="onb-aria" role="status">
          <img src={`${import.meta.env.BASE_URL}brand/aria-teamleider.webp`} alt="" />
          <div className="stack">
            <p>{t("wiz.done.aria", { n: done.agents.length, names })}</p>
            <p className="small-text">{t("wiz.done.ready", { list: ready.join(" · ") })}</p>
            {todo.length > 0 && <p className="small-text">{t("wiz.done.todo", { list: todo.join(" · ") })}</p>}
            {done.set_aside.length > 0 && <p className="muted small-text">{t("wiz.done.asideNote")}</p>}
          </div>
        </div>
        <div className="row">
          {hasBriefing && (
            <button className="btn" onClick={() => navigate("agents")}>
              {t("wiz.done.firstTask")}
            </button>
          )}
          <button
            className="btn primary"
            onClick={() => {
              onChange();
              navigate("dashboard");
            }}
          >
            {t("wiz.done.toDashboard")}
          </button>
        </div>
      </section>
    );
  }

  const step = draft.step;
  // B260: zonder ingesteld account telt de overgeslagen stap "Account" niet mee in de voortgang.
  const shown = STEP_KEYS.map((_, i) => i).filter((i) => i !== 1 || accountReady !== false || step === 1);
  const uiLang = (weergave.ui_language || "") as "" | UiLang;
  const chosenLang = uiLang || suggested;

  return (
    <section className="card stack onboarding" role="dialog" aria-label={t("wiz.title")} dir={dir}>
      <div className="row between">
        <h2 className="section-title">
          <Sparkles size={18} aria-hidden /> {t("wiz.title")}
        </h2>
        <button className="btn ghost" disabled={busy} onClick={() => void skip()}>
          {t("common.skip")}
        </button>
      </div>
      {step === 0 && <p className="muted">{t("wiz.intro")}</p>}
      {resumed && <p className="small-text" role="status">{t("wiz.resumed")}</p>}
      <ol className="onb-steps" aria-label={t("wiz.progress")}>
        {shown.map((i, n) => (
          <li key={STEP_KEYS[i]} className={i < step ? "done" : i === step ? "now" : ""} aria-current={i === step ? "step" : undefined}>
            <span aria-hidden>{i < step ? <Check size={12} /> : n + 1}</span>
            <b>{t(STEP_KEYS[i])}</b>
          </li>
        ))}
      </ol>
      <p className="muted small-text">
        {t("common.step", { n: Math.max(shown.indexOf(step), 0) + 1, total: shown.length })}: <strong>{t(STEP_KEYS[step])}</strong>
      </p>

      {step === 0 && (
        <fieldset className="stack onb-fieldset">
          <legend>{t("wiz.lang.question")}</legend>
          <div className="onb-choices" role="radiogroup" aria-label={t("wiz.lang.question")}>
            {LANGS.map((l) => (
              <label key={l} className={`onb-choice${chosenLang === l ? " on" : ""}`} lang={l} dir={l === "ar" ? "rtl" : "ltr"}>
                <input type="radio" name="ui-lang" checked={chosenLang === l} onChange={() => chooseLang(l)} onClick={() => chooseLang(l)} />
                <b>{t(`lang.${l}` as Key)}</b>
                {l === suggested && <small>{t("wiz.lang.suggested")}</small>}
              </label>
            ))}
          </div>
          <p className="small-text muted">{t("wiz.lang.follow")}</p>
          <p className="small-text muted">{t("wiz.lang.timezone", { zone: weergave.timezone || Intl.DateTimeFormat().resolvedOptions().timeZone || "?" })}</p>
        </fieldset>
      )}
      {step === 0 && <AriaAvatarWizard />}

      {step === 1 && <AccountPanel compact />}

      {step === 2 && (
        <div className="stack">
          <label className="field">
            <span>{t("wiz.company.name")}</span>
            <input
              ref={companyRef}
              aria-label={t("wiz.company.name")}
              aria-invalid={companyError}
              placeholder={t("wiz.company.namePh")}
              value={draft.company}
              maxLength={60}
              onChange={(e) => {
                setCompanyError(false);
                set({ company: e.target.value });
              }}
            />
            {companyError && (
              <span className="error-text" role="alert">
                {t("wiz.err.company")}
              </span>
            )}
          </label>
          <label className="field">
            <span>{t("wiz.company.about")}</span>
            <textarea aria-label={t("wiz.company.about")} rows={2} value={draft.about} maxLength={1000} onChange={(e) => set({ about: e.target.value })} />
          </label>
          <label className="field">
            <span>{t("wiz.company.aim")}</span>
            <textarea aria-label={t("wiz.company.aim")} rows={2} value={draft.aim} maxLength={1000} onChange={(e) => set({ aim: e.target.value })} />
          </label>
          <fieldset className="onb-fieldset">
            <legend>{t("wiz.company.works")}</legend>
            <div className="row">
              {(["alleen", "samen"] as const).map((w) => (
                <label key={w} className={`onb-choice${draft.works === w ? " on" : ""}`}>
                  <input type="radio" name="works" checked={draft.works === w} onChange={() => set({ works: w })} />
                  {t(w === "alleen" ? "wiz.company.alone" : "wiz.company.together")}
                </label>
              ))}
            </div>
          </fieldset>
          <label className="field">
            <span>{t("wiz.company.timeSinks")}</span>
            <textarea aria-label={t("wiz.company.timeSinks")} rows={2} value={draft.time_sinks} maxLength={1000} onChange={(e) => set({ time_sinks: e.target.value })} />
          </label>
          <fieldset className="onb-fieldset">
            <legend>{t("wiz.company.kinds")}</legend>
            <div className="onb-chips">
              {KINDS.map((k) => (
                <label key={k} className={`onb-chip${draft.kinds.includes(k) ? " on" : ""}`}>
                  <input type="checkbox" checked={draft.kinds.includes(k)} onChange={(e) => set({ kinds: e.target.checked ? [...draft.kinds, k] : draft.kinds.filter((x) => x !== k) })} />
                  {t(`kind.${k}` as Key)}
                </label>
              ))}
            </div>
          </fieldset>
        </div>
      )}

      {step === 3 && (
        <fieldset className="onb-fieldset">
          <legend>{t("wiz.goals.question")}</legend>
          <div className="onb-chips">
            {GOALS.map((g) => (
              <label key={g} className={`onb-chip${draft.goals.includes(g) ? " on" : ""}`}>
                <input type="checkbox" checked={draft.goals.includes(g)} onChange={(e) => set({ goals: e.target.checked ? [...draft.goals, g] : draft.goals.filter((x) => x !== g) })} />
                {t(`goal.${g}` as Key)}
              </label>
            ))}
          </div>
        </fieldset>
      )}

      {step === 4 && (
        <div className="stack">
          <h3 className="onb-q">{t("wiz.team.question")}</h3>
          <fieldset className="onb-fieldset">
            <legend>{t("wiz.team.route")}</legend>
            <div className="onb-choices">
              {(
                [
                  ["voorstel", "wiz.team.routeA", "wiz.team.routeAHelp"],
                  ["startteam", "wiz.team.routeB", "wiz.team.routeBHelp"],
                  ["zelf", "wiz.team.routeC", "wiz.team.routeCHelp"],
                ] as const
              ).map(([id, label, help]) => (
                <label key={id} className={`onb-choice${draft.route === id ? " on" : ""}`}>
                  <input type="radio" name="route" checked={draft.route === id} onChange={() => set({ route: id })} />
                  <b>{t(label)}</b>
                  <small>{t(help)}</small>
                </label>
              ))}
            </div>
          </fieldset>
          {draft.route === "voorstel" && ideas && (
            <div className="card onb-proposal">
              <ul className="onb-list">
                {ideas.suggestions.map((s) => (
                  <li key={s.template_id}>
                    <b>{tplName(s.template_id)}</b> — {agentText(s.template_id, "role", s.why)}
                  </li>
                ))}
              </ul>
              <button className="btn" onClick={() => fillTeam(ideas.suggestions.map((s) => s.template_id), "voorstel")}>
                {t("wiz.team.useProposal")}
              </button>
            </div>
          )}
          {draft.route === "startteam" && ideas && (
            <div className="onb-chips">
              {ideas.presets.map((p) => {
                const name = t(`preset.${p.id}` as Key);
                return (
                  <button key={p.id} className={`btn${draft.preset === p.id ? " primary" : ""}`} onClick={() => fillTeam(p.templates, "startteam", p.id)} title={p.templates.map(tplName).join(", ")}>
                    {t("wiz.team.usePreset", { name })}
                  </button>
                );
              })}
            </div>
          )}
          <div className="row">
            <label className="field" style={{ flex: 1 }}>
              <span>{t("wiz.team.addRole")}</span>
              <select aria-label={t("wiz.team.addRole")} value={addRole} onChange={(e) => setAddRole(e.target.value)}>
                <option value="">{t("wiz.team.chooseRole")}</option>
                {templates
                  .filter((x) => x.id !== "ceo")
                  .map((x) => (
                    <option key={x.id} value={x.id}>
                      {agentText(x.id, "name", x.name)} — {agentText(x.id, "role", x.role)}
                    </option>
                  ))}
              </select>
            </label>
            <button
              className="btn"
              disabled={!addRole}
              onClick={() => {
                addSlot(addRole);
                if (!draft.route) set({ route: "zelf" });
                setAddRole("");
              }}
            >
              <Plus size={15} aria-hidden /> {t("wiz.team.add")}
            </button>
          </div>
          <h3 className="onb-q">{t("wiz.team.yours")}</h3>
          <p className="small-text" role="note">
            {t("wiz.team.aria", { n: specialists })}
          </p>
          {draft.team.length === 0 ? (
            <p className="muted">{t("wiz.team.empty")}</p>
          ) : (
            <ul className="onb-team">
              {draft.team.map((s) => (
                <li key={s.slot} className="card onb-member" aria-label={s.profile.name || tplName(s.template_id)}>
                  <div className="row between">
                    <span className="badge planned">{tplName(s.template_id)}</span>
                    <div className="row">
                      <button className="btn ghost small" onClick={() => addSlot(s.template_id)}>
                        <Plus size={14} aria-hidden /> {t("wiz.team.again", { role: tplName(s.template_id) })}
                      </button>
                      <button className="icon-btn" aria-label={t("wiz.team.removeAgent", { name: s.profile.name })} onClick={() => set({ team: draft.team.filter((x) => x.slot !== s.slot) })}>
                        <Trash2 size={15} aria-hidden />
                      </button>
                    </div>
                  </div>
                  <div className="row" style={{ marginTop: 8 }}>
                    <button className="btn ghost small" onClick={() => setAvatarSlot(s.slot)}>Kies avatar</button>
                    {getAvatarPreset(s.profile.avatar) && <AvatarPortrait avatarId={s.profile.avatar} size={38} />}
                    <span className="small-text muted">{getAvatarPreset(s.profile.avatar)?.name ?? "Standaardportret"}</span>
                  </div>
                  <div className="onb-grid">
                    <label className="field">
                      <span>{t("wiz.team.name")}</span>
                      <input aria-label={`${t("wiz.team.name")} ${s.slot}`} value={s.profile.name} maxLength={40} onChange={(e) => updateSlot(s.slot, { name: e.target.value })} />
                    </label>
                    <label className="field">
                      <span>{t("wiz.team.specialism")}</span>
                      <input aria-label={`${t("wiz.team.specialism")} ${s.slot}`} value={s.profile.specialism} maxLength={80} onChange={(e) => updateSlot(s.slot, { specialism: e.target.value })} />
                    </label>
                  </div>
                  <label className="field">
                    <span>{t("wiz.team.purpose")}</span>
                    <textarea aria-label={`${t("wiz.team.purpose")} ${s.slot}`} rows={2} value={s.profile.purpose} maxLength={1000} onChange={(e) => updateSlot(s.slot, { purpose: e.target.value })} />
                  </label>
                  <details>
                    <summary className="small-text">{t("wiz.team.advanced")}</summary>
                    <div className="onb-grid">
                      <label className="field">
                        <span>{t("wiz.team.style")}</span>
                        <select value={s.profile.style} onChange={(e) => updateSlot(s.slot, { style: e.target.value as AgentProfile["style"] })}>
                          {(["", "zakelijk", "vriendelijk", "kort"] as const).map((x) => (
                            <option key={x} value={x}>
                              {t(`style.${x}` as Key)}
                            </option>
                          ))}
                        </select>
                      </label>
                      <label className="field">
                        <span>{t("wiz.team.language")}</span>
                        <select value={s.profile.language} onChange={(e) => updateSlot(s.slot, { language: e.target.value as AgentProfile["language"] })}>
                          <option value="">{t("wiz.team.langFollow")}</option>
                          {LANGS.map((l) => (
                            <option key={l} value={l}>
                              {t(`lang.${l}` as Key)}
                            </option>
                          ))}
                        </select>
                      </label>
                      <label className="field">
                        <span>{t("wiz.team.color")}</span>
                        <input type="color" value={s.profile.color || "#6366f1"} onChange={(e) => updateSlot(s.slot, { color: e.target.value })} />
                      </label>
                    </div>
                  </details>
                </li>
              ))}
            </ul>
          )}
          {avatarSlot && <AvatarPicker value={draft.team.find((s) => s.slot === avatarSlot)?.profile.avatar ?? ""} onChoose={(id) => { updateSlot(avatarSlot, { avatar: id }); setAvatarSlot(null); }} onCancel={() => setAvatarSlot(null)} />}
          <p className="small-text muted">{t("wiz.team.rights")}</p>
          <p className="small-text muted">{t("wiz.team.limit")}</p>
        </div>
      )}

      {step === 5 && (
        <div className="stack">
          <fieldset className="onb-fieldset">
            <legend>{t("wiz.ai.question")}</legend>
            <div className="onb-choices">
              {(
                [
                  ["lokaal", "wiz.ai.local", "wiz.ai.localHelp"],
                  ["aanbieder", "wiz.ai.provider", "wiz.ai.providerHelp"],
                  ["later", "wiz.ai.later", "wiz.ai.laterHelp"],
                ] as const
              ).map(([id, label, help]) => (
                <label key={id} className={`onb-choice${draft.ai === id ? " on" : ""}`}>
                  <input type="radio" name="ai" checked={draft.ai === id} onChange={() => set({ ai: id })} />
                  <b>{t(label)}</b>
                  <small>{t(help)}</small>
                </label>
              ))}
            </div>
          </fieldset>
          <fieldset className="onb-fieldset">
            <legend>{t("wiz.rules.title")}</legend>
            <div className="onb-choices" role="radiogroup" aria-label={t("wiz.rules.title")}>
              {(["voorzichtig", "gewoon", "zelfstandig"] as const).map((id) => (
                <label key={id} className={`onb-choice${workMode === id ? " on" : ""}`}>
                  <input type="radio" name="work-mode" checked={workMode === id} onChange={() => set({ work_mode: id })} />
                  <b>{t(`wiz.rules.${id}` as Key)}</b>
                  <small>{t(`wiz.rules.${id}Help` as Key)}</small>
                </label>
              ))}
            </div>
            <label className="row">
              <input type="checkbox" checked={draft.money_ask ?? true} onChange={(e) => set({ money_ask: e.target.checked })} />
              <span>
                <b>{t("wiz.rules.money")}</b>
                <br />
                <small className="muted">{t("wiz.rules.moneyHelp")}</small>
              </span>
            </label>
          </fieldset>
          <fieldset className="onb-fieldset">
            <legend>{t("wiz.rules.notify")}</legend>
            <div className="onb-choices" role="radiogroup" aria-label={t("wiz.rules.notify")}>
              {(
                [
                  ["alles", "wiz.rules.notifyAll", null],
                  ["belangrijk", "wiz.rules.notifyImportant", "wiz.rules.notifyImportantHelp"],
                  ["geen", "wiz.rules.notifyNone", "wiz.rules.notifyNoneHelp"],
                ] as const
              ).map(([id, label, help]) => (
                <label key={id} className={`onb-choice${draft.notify === id ? " on" : ""}`}>
                  <input type="radio" name="notify" checked={draft.notify === id} onChange={() => set({ notify: id })} />
                  <b>{t(label)}</b>
                  {help && <small>{t(help)}</small>}
                </label>
              ))}
            </div>
            <label className="row">
              <input type="checkbox" checked={!!draft.quiet} onChange={(e) => set({ quiet: e.target.checked ? [22, 7] : null })} />
              <span>{t("wiz.rules.quiet")}</span>
            </label>
          </fieldset>
          <h3 className="onb-q">{t("wiz.ai.connections")}</h3>
          {connections.length === 0 ? (
            <p className="muted small-text">{t("wiz.ai.noConnections")}</p>
          ) : (
            <ul className="onb-list">
              {connections.map((c) => (
                <li key={c}>{t(c)}</li>
              ))}
            </ul>
          )}
          <h3 className="onb-q">{t("wiz.ai.automations")}</h3>
          <p className="small-text muted">{t("wiz.ai.automationsHelp")}</p>
          <ul className="onb-team">
            {autoIdeas.map((i) => (
              <li key={i.id} className="card onb-member">
                <label className="row">
                  <input
                    type="checkbox"
                    aria-label={autoTitle(i)}
                    checked={draft.automations.includes(i.id)}
                    onChange={(e) => set({ automations: e.target.checked ? [...draft.automations, i.id] : draft.automations.filter((x) => x !== i.id) })}
                  />
                  <b>{autoTitle(i)}</b>
                </label>
                <span className="small-text">{t("wiz.ai.who", { agent: ownerOf(i) })}</span>
                <span className="small-text">{t("wiz.ai.when", { when: schedText(i) })}</span>
                <span className="small-text">{t("wiz.ai.needs", { needs: i.needs })}</span>
              </li>
            ))}
          </ul>
          <p className="small-text muted">{t("wiz.ai.rules")}</p>
          <p className="small-text muted">{t("wiz.ai.local_note")}</p>
        </div>
      )}

      {step === 6 && (
        <div className="stack">
          <h3 className="onb-q">{t("wiz.review.title")}</h3>
          <dl className="onb-review">
            <dt>{t("wiz.review.workspace")}</dt>
            <dd>{draft.company || "—"}</dd>
            <dt>{t("wiz.review.aim")}</dt>
            <dd>{draft.aim || "—"}</dd>
            <dt>{t("wiz.review.languages")}</dt>
            <dd>{t("wiz.review.languagesValue", { ui: t(`lang.${lang}` as Key), chat: t(`lang.${(weergave.chat_language || lang) as UiLang}` as Key) })}</dd>
            <dt>{t("wiz.review.team")}</dt>
            <dd>
              {t("wiz.review.teamValue", { n: specialists })}: {draft.team.map((s) => (s.profile.name === tplName(s.template_id) ? s.profile.name : `${s.profile.name} (${tplName(s.template_id)})`)).join(", ") || t("wiz.review.none")}
            </dd>
            <dt>{t("wiz.review.ai")}</dt>
            <dd>{draft.ai === "lokaal" ? t("wiz.ai.local") : draft.ai === "aanbieder" ? t("wiz.ai.provider") : t("wiz.ai.later")}</dd>
            <dt>{t("wiz.review.rights")}</dt>
            <dd>{t("wiz.review.rightsValue")}</dd>
            <dt>{t("wiz.review.rules")}</dt>
            <dd>
              {[
                t(`wiz.rules.${workMode}` as Key),
                t(draft.money_ask ?? true ? "wiz.review.money" : "wiz.review.moneyOwn"),
                draft.notify === "alles" ? t("wiz.rules.notifyAll") : draft.notify === "belangrijk" ? t("wiz.rules.notifyImportant") : draft.notify === "geen" ? t("wiz.rules.notifyNone") : t("wiz.review.notifyKeep"),
                ...(draft.quiet ? [t("wiz.rules.quiet")] : []),
              ].join(" · ")}
            </dd>
            <dt>{t("wiz.review.automations")}</dt>
            <dd>{autoIdeas.filter((i) => draft.automations.includes(i.id)).map(autoTitle).join(", ") || t("wiz.review.none")}</dd>
            {(connections.length > 0 || ai.aiReady === false) && (
              <>
                <dt>{t("wiz.review.missing")}</dt>
                <dd>{[...(ai.aiReady === false ? [t("wiz.review.aiMissing")] : []), ...connections.map((c) => t(c))].join(" · ")}</dd>
              </>
            )}
          </dl>
        </div>
      )}

      {error && (
        <p className="error-text" role="alert">
          {error}
        </p>
      )}
      <div className="row between onb-nav">
        <button className="btn ghost" disabled={busy || step === 0} onClick={() => void go(step - 1)}>
          {t("common.back")}
        </button>
        {step < 6 ? (
          <button className="btn primary" disabled={busy} onClick={() => void go(step + 1)}>
            {t("common.next")}
          </button>
        ) : (
          <button className="btn primary" disabled={busy || draft.team.length === 0} onClick={() => void finish()}>
            {busy ? t("wiz.starting") : t("wiz.start")}
          </button>
        )}
      </div>
    </section>
  );
}
