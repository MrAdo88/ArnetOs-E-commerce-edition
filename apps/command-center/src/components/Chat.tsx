import { Fragment, useCallback, useEffect, useRef, useState, type ReactNode } from "react";
import { MessageSquarePlus, SendHorizontal, Trash2 } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import type { AriaTargets, AssistantConversation, AssistantTeamTask, AssistantView } from "../lib/types";
import { classifyReply } from "../lib/ariaIntent";
import { allowAndLaunch, ariaAnnounce, ariaSummary, confirmAction, contextFrom, mergeContext, openFoundFile, openWithProgram, parseAriaCommand, resumeIndex, runAriaSteps, undoMove, type AriaContext, type AriaResult, type AriaStep } from "../lib/ariaActies";
import type { AriaItem } from "../lib/types";
import { parseN8nDraftRequest } from "../lib/n8nDraft";
import { PAGES } from "../lib/navigatie";
import { useT } from "../i18n";
import { WorkProgress } from "./WorkProgress";
import { AgentAvatar } from "./AgentAvatar";
import { SentenceStream } from "../lib/sentences";
import * as metrics from "../lib/voiceMetrics";
import { done as speechDone, newTurn, say as speechSay } from "../lib/ariaSpeech";

/** Werkstroomstatus in gewone taal (zelfde staten als werk.rs). */
const STATE_TEXT: Record<string, string> = {
  QUEUED: "staat klaar",
  RUNNING: "is bezig",
  VERIFYING: "controleert het resultaat",
  APPROVAL_REQUIRED: "wacht op jouw goedkeuring",
  BLOCKED: "heeft iets van jou nodig",
  COMPLETED: "is klaar",
  FAILED: "is niet gelukt",
  CANCELLED: "is gestopt",
};
const DONE = ["COMPLETED", "FAILED", "CANCELLED"];

/** **vet** in een regel, zonder HTML in te voegen. */
function inline(text: string): ReactNode[] {
  return text.split(/(\*\*[^*]+\*\*)/g).map((part, i) =>
    part.startsWith("**") && part.endsWith("**") && part.length > 4 ? <strong key={i}>{part.slice(2, -2)}</strong> : <Fragment key={i}>{part}</Fragment>,
  );
}

/** Alinea's en opsommingen ('- ', '• ', '1. ') als echte tekst, zoals in een chat-app. */
export function RichText({ text }: { text: string }) {
  const blocks = text.replace(/\r\n/g, "\n").split(/\n{2,}/).map((b) => b.trim()).filter(Boolean);
  return (
    <>
      {blocks.map((block, i) => {
        const lines = block.split("\n");
        const bullet = /^\s*(?:[-•*]|\d+[.)])\s+/;
        if (lines.length > 0 && lines.every((l) => bullet.test(l))) {
          const ordered = /^\s*\d/.test(lines[0]);
          const items = lines.map((l, j) => <li key={j}>{inline(l.replace(bullet, ""))}</li>);
          return ordered ? <ol key={i}>{items}</ol> : <ul key={i}>{items}</ul>;
        }
        return (
          <p key={i}>
            {lines.map((l, j) => (
              <Fragment key={j}>
                {j > 0 && <br />}
                {inline(l)}
              </Fragment>
            ))}
          </p>
        );
      })}
    </>
  );
}

/** Kop van een volledig resultaat (zelfde als assistent::FULL_RESULT in de kern). */
const FULL_RESULT = "**Volledig resultaat**";

/** Antwoord van de assistent: kort bericht, met volledige resultaten uitklapbaar (B88). */
export function BotText({ text }: { text: string }) {
  const parts = text.split(`\n\n${FULL_RESULT}`);
  return (
    <>
      <RichText text={parts[0]} />
      {parts.slice(1).map((part, i) => {
        const nl = part.indexOf("\n");
        const head = (nl < 0 ? part : part.slice(0, nl)).replace(/^\s*[—-]\s*/, "").trim();
        const body = nl < 0 ? "" : part.slice(nl + 1);
        return (
          <details key={i} className="chat-full">
            <summary>Volledig resultaat{head ? ` · ${head}` : ""}</summary>
            <RichText text={body} />
          </details>
        );
      })}
    </>
  );
}

function TeamCard({ tasks }: { tasks: AssistantTeamTask[] }) {
  const { navigate } = useApp();
  const working = tasks.filter((t) => !DONE.includes(t.state)).length;
  return (
    <div className="chat-team" role="group" aria-label="Team aan het werk">
      <div className="muted small-text">
        {working > 0 ? `${tasks.length === 1 ? "Specialist" : `${tasks.length} specialisten`} aan het werk` : "Het team is klaar"}
      </div>
      {tasks.map((t) => (
        <button key={t.work_id} className="chat-team-row" onClick={() => navigate("workspace", t.agent_id)} title="Bekijk bij AI Workspace">
          <AgentAvatar agentId={t.agent_id} size={24} status={DONE.includes(t.state) ? "rust" : t.state === "APPROVAL_REQUIRED" || t.state === "BLOCKED" ? "wacht" : "bezig"} />
          <span>
            <b>{t.agent_name}</b> {STATE_TEXT[t.state] ?? t.state.toLowerCase()}
          </span>
        </button>
      ))}
    </div>
  );
}

/**
 * Het gesprek met de assistent (B80): één aanspreekpunt, het team werkt erachter. Het gesprek is
 * bewaard en loopt door; vervolgvragen gaan over wat eerder is besproken. `compact` = op Home.
 */
export function Chat({
  compact = false,
  starters = [],
  onBusy,
  agent = "aria",
  agentName,
  rail = false,
  injected,
  onAnswer,
}: {
  /** Gesproken vraag (B83): wordt meteen verstuurd; nonce maakt elke vraag uniek. */
  /** Tekst van buiten het invoervak: gesproken (voice, antwoord wordt voorgelezen) of getypt in de Live Shell. */
  injected?: { text: string; nonce: number; voice?: boolean } | null;
  /** Het directe antwoord op een gesproken vraag (om voor te lezen). */
  onAnswer?: (text: string) => void;
  compact?: boolean;
  /** In de vaste rechterbalk: alle berichten scrollen binnen de balk, knoppen als pictogram. */
  rail?: boolean;
  starters?: string[];
  onBusy?: (busy: boolean) => void;
  /** "aria" (met het team) of het id van één agent (B82); elk heeft een eigen bewaard gesprek. */
  agent?: string;
  agentName?: string;
}) {
  const { backend, weergave, navigate, page, allPages, setWeergave, stop, setStop, settings, setN8nDraft, reloadSettings } = useApp();
  const { t, lang, label } = useT();
  const name = agent === "aria" ? weergave.assistant_name : agentName ?? agent;
  // ARIA-acties (B102): wat ARIA echt deed (lokaal in dit venster; het logboek bewaart het).
  const [fileNote, setFileNote] = useState<Record<string, string>>({});
  const [acts, setActs] = useState<{ id: number; text: string; results: AriaResult[] | null; steps?: AriaStep[]; running?: boolean }[]>([]);
  // Fase C: Stop per opdracht, en wat ARIA onthoudt voor "open het".
  const cancelled = useRef<Record<number, boolean>>({});
  const [confirmed, setConfirmed] = useState<Record<string, boolean>>({});
  const [undone, setUndone] = useState<Record<string, boolean>>({});
  const [undoItems, setUndoItems] = useState<Record<string, AriaItem[]>>({});
  const ariaCtx = useRef<AriaContext | null>(null);
  const targets = useRef<AriaTargets | null>(null);
  const pageRef = useRef(page);
  pageRef.current = page;
  const themeRef = useRef(weergave.theme);
  themeRef.current = weergave.theme;
  const [list, setList] = useState<AssistantConversation[]>([]);
  const [view, setView] = useState<AssistantView | null>(null);
  const [text, setText] = useState("");
  const [pending, setPending] = useState<string | null>(null);
  // Tekst die al zichtbaar mag zijn terwijl het model nog schrijft (B90).
  const [streamed, setStreamed] = useState("");
  const [error, setError] = useState<string | null>(null);
  const end = useRef<HTMLDivElement>(null);
  useEffect(() => onBusy?.(pending !== null), [pending, onBusy]);
  const loaded = useRef(false);

  const refreshList = useCallback(async () => {
    const l = await backend.assistantConversations(agent);
    setList(l);
    return l;
  }, [backend, agent]);

  // Bij openen: het laatste gesprek (op Home en in AI Workspace hetzelfde gesprek).
  useEffect(() => {
    if (loaded.current) return;
    loaded.current = true;
    refreshList()
      .then((l) => (l[0] ? backend.assistantView(l[0].id).then(setView) : undefined))
      .catch((e) => setError(errorText(e)));
  }, [backend, refreshList]);

  // Zolang het team werkt of de samenvatting nog moet komen: regelmatig verversen (echte status).
  const waitingForTeam =
    !!view &&
    view.team.some((t) => !DONE.includes(t.state) || !view.messages.some((m) => m.role === "assistent" && m.id > t.message_id));
  useEffect(() => {
    if (!view || !waitingForTeam) return;
    const id = setInterval(() => {
      backend.assistantView(view.conversation.id).then(setView).catch(() => undefined);
    }, 3000);
    return () => clearInterval(id);
  }, [backend, view, waitingForTeam]);

  useEffect(() => {
    end.current?.scrollIntoView?.({ block: "end" });
  }, [view?.messages.length, pending]);

  // ARIA-acties: is de zin een bekende opdracht ("open Downloads"), dan voert ARIA die uit en
  // controleert ze; anders gaat de zin gewoon naar het gesprek. Tekst en spraak gaan via deze weg.
  // B211: een gewoon antwoord ("prima, doe maar", "nee, laat maar") op ARIA's openstaande vraag (Plan uitvoeren,
  // Bevestigen). Alleen omkeerbare acties (verplaatsen of hernoemen met Ongedaan maken, een plan waarvan elke stap
  // zelf zijn regels volgt) gaan met een getypt ja; een programma sluiten of een formulier versturen blijft de knop.
  const answerPending = async (raw: string, spoken: boolean): Promise<boolean> => {
    const last = [...acts].reverse().find((a) => a.results?.some((r, i) => (r.plan && !confirmed[`${a.id}-${i}-plan`]) || (r.confirm && !confirmed[`${a.id}-${i}`])));
    if (!last?.results) return false;
    const i = last.results.findIndex((r, n) => (r.plan && !confirmed[`${last.id}-${n}-plan`]) || (r.confirm && !confirmed[`${last.id}-${n}`]));
    const r = last.results[i];
    const reply = classifyReply(raw);
    if (reply === "anders") return false;
    const key = r.plan ? `${last.id}-${i}-plan` : `${last.id}-${i}`;
    const say = (message: string, outcome: AriaResult["outcome"]) => {
      setActs((a) => [...a.slice(-5), { id: Date.now() + Math.random(), text: raw, results: [{ step: r.step, outcome, message }] }]);
      if (spoken) onAnswer?.(message);
    };
    if (reply === "nee") {
      setConfirmed((c) => ({ ...c, [key]: true }));
      say(t("aria.intent.declined"), "gestopt");
      return true;
    }
    if (r.plan) {
      setConfirmed((c) => ({ ...c, [key]: true }));
      await runPlan(r.plan, last.text);
      return true;
    }
    if (r.confirm && (r.confirm.kind === "move" || r.confirm.kind === "rename")) {
      setConfirmed((c) => ({ ...c, [key]: true }));
      const res = await confirmAction(backend, r.confirm);
      setFileNote((n) => ({ ...n, [key]: res.message }));
      if (res.undo) setUndoItems((u) => ({ ...u, [key]: res.undo! }));
      say(res.message, res.ok ? "gelukt" : "mislukt");
      return true;
    }
    say(t("aria.intent.button"), "onbekend");
    return true;
  };

  const tryAction = async (raw: string, spoken: boolean): Promise<boolean> => {
    if (agent !== "aria") return false;
    if (await answerPending(raw, spoken)) return true;
    const proposedN8n = parseN8nDraftRequest(raw);
    if (proposedN8n) {
      const permitted = !stop?.active && (settings?.aria_navigeren ?? true);
      const message = permitted
        ? "Ik heb een n8n-conceptvoorstel klaargezet. Er is nog geen workflow gemaakt of gestart. Bekijk het voorstel en bevestig zelf."
        : "ARIA kan het n8n-voorstel niet openen zolang de noodstop of navigatiebeperking aan staat.";
      const result: AriaResult = {
        step: { type: "page", page: "koppeling" },
        outcome: permitted ? "gelukt" : "geblokkeerd",
        message,
        ...(permitted ? { next: { label: "Bekijk n8n-voorstel", page: "koppeling" as const, focus: "n8n" } } : {}),
      };
      const id = Date.now() + Math.random();
      setActs((a) => [...a.slice(-5), { id, text: raw, results: [result] }]);
      if (permitted) {
        setN8nDraft(proposedN8n);
        navigate("koppeling", "n8n");
      }
      if (spoken) onAnswer?.(message);
      return true;
    }
    // B200: lukt het ophalen van mappen/programma's niet (bijv. traag of mislukt op Windows), dan nog steeds
    // weer, nieuws, zoeken en schermen; niet stil alles naar het taalmodel sturen. Mislukking niet onthouden.
    if (!targets.current) targets.current = await backend.ariaTargets().catch(() => null);
    const tg: AriaTargets = targets.current ?? { folders: [], destinations: [], apps: [] };
    const steps = parseAriaCommand(raw, allPages, tg, ariaCtx.current);
    if (!steps) return false;
    const id = Date.now() + Math.random();
    setActs((a) => [...a.slice(-5), { id, text: raw, results: null, steps, running: true }]);
    // Fase B: eerst hardop zeggen wat ARIA gaat doen; het echte resultaat volgt na de controle.
    if (spoken) onAnswer?.(ariaAnnounce(steps, lang));
    // B239: wat er ook misgaat, de actie blijft nooit op "bezig" hangen.
    let results: AriaResult[] = [];
    try {
      results = await executeSteps(id, steps, []);
    } catch (e) {
      const msg = errorText(e);
      setActs((a) => a.map((x) => (x.id === id ? { ...x, running: false, results: [...(x.results ?? []), { step: steps[0], outcome: "mislukt" as const, message: msg }] } : x)));
      if (spoken) onAnswer?.(msg);
      return true;
    }
    if (spoken) onAnswer?.(ariaSummary(results));
    return true;
  };

  /** B134: een goedgekeurd plan uitvoeren als nieuwe reeks (met voortgang, Stop en controles). */
  const runPlan = async (steps: AriaStep[], text: string) => {
    const id = Date.now() + Math.random();
    setActs((a) => [...a.slice(-5), { id, text: `${t("aria.planRun")}: ${text}`, results: null, steps, running: true }]);
    await executeSteps(id, steps, []);
  };

  /** Stappen uitvoeren met live voortgang en Stop (fase C); `prior` = al gedane stappen bij "Verder". */
  const executeSteps = async (id: number, steps: AriaStep[], prior: AriaResult[]): Promise<AriaResult[]> => {
    cancelled.current[id] = false;
    setActs((a) => a.map((x) => (x.id === id ? { ...x, running: true } : x)));
    const done = await runAriaSteps(steps, {
      backend,
      lang,
      navigate,
      currentPage: () => pageRef.current,
      setTheme: (theme) => setWeergave({ theme }),
      currentTheme: () => themeRef.current,
      stopActive: !!stop?.active,
      navigationOn: settings?.aria_navigeren ?? true,
      pageLabel: (p) => label(`nav.${p}`, PAGES[p].label),
      cancelled: () => !!cancelled.current[id],
      form: ariaCtx.current?.form ?? null,
      onProgress: (partial) => setActs((a) => a.map((x) => (x.id === id ? { ...x, results: [...prior, ...partial] } : x))),
      onStopAll: (s) => {
        // "Stop alles": ook lopende ARIA-reeksen stoppen.
        for (const k of Object.keys(cancelled.current)) cancelled.current[Number(k)] = true;
        setStop(s);
      },
    });
    const all = [...prior, ...done];
    setActs((a) => a.map((x) => (x.id === id ? { ...x, results: all, running: false } : x)));
    const next = contextFrom(all);
    if (next) ariaCtx.current = mergeContext(ariaCtx.current, next);
    return all;
  };

  // Een gesproken vraag terwijl er nog een loopt: niet kwijtraken, maar daarna versturen (B177).
  const queuedSpoken = useRef<string | null>(null);
  const send = async (raw: string, spoken = false) => {
    const t = raw.trim();
    if (!t) return;
    if (pending) {
      if (spoken) queuedSpoken.current = t;
      return;
    }
    setPending(t);
    setText("");
    setError(null);
    // Gesproken vraag (B177): elke hele, gecontroleerde zin gaat meteen naar de stem, niet pas als het
    // hele antwoord binnen is. Wat aan het eind nog ontbreekt, volgt daarna; niets dubbel.
    const turn = spoken ? newTurn() : 0;
    const stream = new SentenceStream();
    const speak = (sentences: string[]) => {
      if (!spoken || sentences.length === 0) return;
      metrics.mark("eersteZin");
      for (const s of sentences) speechSay(turn, s);
    };
    const onText = (visible: string) => {
      setStreamed(visible);
      if (!spoken) return;
      metrics.mark("eersteTekst");
      speak(stream.push(visible));
    };
    if (spoken) metrics.mark("vraagStart");
    try {
      if (!/^\/brain(?:\s|$)/.test(t) && await tryAction(t, spoken)) return;
      const v = await backend.assistantAsk(agent, view?.conversation.id ?? null, t, onText);
      // B239: het antwoord staat nu in het gesprek. Meteen de voorlopige vraag en "schrijft…" weghalen,
      // anders stonden vraag en antwoord even dubbel in beeld (tot de lijst ververst was).
      setView(v);
      setPending(null);
      setStreamed("");
      if (spoken) {
        const answer = [...v.messages].reverse().find((m) => m.role === "assistent");
        if (answer) speak(stream.finish(answer.content));
      }
      // De lijst met eerdere gesprekken bijwerken is bijzaak: mislukt dat, dan is het antwoord niet mislukt.
      await refreshList().catch(() => undefined);
    } catch (e) {
      setError(errorText(e));
      if (spoken) metrics.fail(errorText(e));
      setText(t);
    } finally {
      if (spoken) speechDone(turn);
      setPending(null);
      setStreamed("");
      const next = queuedSpoken.current;
      queuedSpoken.current = null;
      if (next) setTimeout(() => void sendRef.current(next, true), 0);
    }
  };
  const sendRef = useRef(send);
  sendRef.current = send;

  // Een gesproken vraag of een opdracht uit de Live Shell: één keer versturen. Is ARIA nog bezig,
  // dan wacht hij tot het vorige klaar is (niet stil laten vallen).
  // Bij het (opnieuw) openen van het gesprek is een tekst die er al lag oud: niet nog eens versturen.
  const lastInjected = useRef(injected?.nonce ?? 0);
  const queued = useRef<{ text: string; voice: boolean } | null>(null);
  useEffect(() => {
    if (!injected || injected.nonce === lastInjected.current) return;
    lastInjected.current = injected.nonce;
    const voice = injected.voice ?? true;
    if (pending) queued.current = { text: injected.text, voice };
    else void send(injected.text, voice);
  }, [injected]);
  useEffect(() => {
    if (pending || !queued.current) return;
    const q = queued.current;
    queued.current = null;
    void send(q.text, q.voice);
  }, [pending]);

  const open = async (id: number) => {
    setError(null);
    try {
      setView(await backend.assistantView(id));
    } catch (e) {
      setError(errorText(e));
    }
  };

  const remove = async () => {
    if (!view) return;
    try {
      await backend.assistantDelete(view.conversation.id);
      setView(null);
      await refreshList();
    } catch (e) {
      setError(errorText(e));
    }
  };

  const messages = view?.messages ?? [];
  const shown = compact ? messages.slice(-4) : messages;
  const teamFor = (messageId: number) => (view?.team ?? []).filter((t) => t.message_id === messageId);

  return (
    <div className={`chat${compact ? " compact" : ""}${rail ? " in-rail" : ""}`} role="region" aria-label={`Gesprek met ${name}`}>
      {!compact && (
        <div className="chat-bar">
          <select aria-label="Eerdere gesprekken" value={view?.conversation.id ?? ""} onChange={(e) => (e.target.value ? void open(Number(e.target.value)) : setView(null))}>
            <option value="">Nieuw gesprek</option>
            {list.map((c) => (
              <option key={c.id} value={c.id}>
                {c.title}
              </option>
            ))}
          </select>
          <button className="btn ghost small" onClick={() => setView(null)} disabled={!view}>
            <MessageSquarePlus size={15} aria-hidden /> {rail ? <span className="sr-only">Nieuw gesprek</span> : "Nieuw gesprek"}
          </button>
          <button className="btn ghost small" onClick={() => void remove()} disabled={!view} aria-label="Gesprek wissen">
            <Trash2 size={15} aria-hidden /> {rail ? null : "Wissen"}
          </button>
        </div>
      )}
      <div className="chat-log" aria-live="polite">
        {shown.length === 0 && !pending && (
          <>
            <p className="muted">
              {agent === "aria"
                ? "Stel een vraag of geef een opdracht. Ik onthoud het gesprek en zet zo nodig het team aan het werk."
                : `Praat rechtstreeks met ${name}. Werk dat bij deze agent past, pakt die zelf op; voor het hele team gebruik je ${weergave.assistant_name}.`}
            </p>
            {starters.length > 0 && (
              <div className="quick-asks">
                {starters.map((s) => (
                  <button key={s} className="btn ghost small" onClick={() => void send(s)}>
                    {s}
                  </button>
                ))}
              </div>
            )}
          </>
        )}
        {compact && messages.length > shown.length && (
          <button className="btn ghost small" onClick={() => navigate("workspace")}>
            Eerdere berichten bekijken
          </button>
        )}
        {shown.map((m) => (
          <div key={m.id} className={`chat-msg ${m.role === "gebruiker" ? "user" : "bot"}`}>
            <div className="chat-bubble" aria-label={m.role === "gebruiker" ? "Jij" : name}>
              {m.role === "gebruiker" ? <p>{m.content}</p> : <BotText text={m.content} />}
            </div>
            {m.role === "assistent" && teamFor(m.id).length > 0 && <TeamCard tasks={teamFor(m.id)} />}
          </div>
        ))}
        {acts.map((a) => (
          <div key={a.id} className="chat-msg-group">
            <div className="chat-msg user">
              <div className="chat-bubble">
                <p>{a.text}</p>
              </div>
            </div>
            <div className="chat-msg bot">
              <div className="chat-bubble aria-act" role="status" aria-label={t("aria.title")}>
                {a.running && (
                  <div className="row">
                    <span className="muted">{a.steps && a.steps.length > 1 ? t("aria.progress", { k: Math.min((a.results?.length ?? 0) + 1, a.steps.length), n: a.steps.length }) : t("aria.busy")}</span>
                    <button
                      className="btn small ghost"
                      onClick={() => {
                        cancelled.current[a.id] = true;
                      }}
                    >
                      {t("aria.stopBtn")}
                    </button>
                  </div>
                )}
                {a.results === null ? null : (
                  <ul className="aria-act-list">
                    {a.results.map((r, i) => (
                      <li key={i}>
                        <span className={`badge ${r.outcome === "gelukt" ? "ok" : r.outcome === "onbekend" || r.outcome === "inloggen" ? "planned" : "danger"}`}>{t(`aria.state.${r.outcome}`)}</span>
                        <span className="aria-act-msg">{r.message}</span>
                        {r.files && (
                          <ul className="aria-files" aria-label={r.message}>
                            {r.files.map((f) => (
                              <li key={f.path}>
                                <span className="aria-file-name" title={f.path}>{f.name}</span>
                                <button
                                  className="btn small"
                                  onClick={async () => {
                                    const res = r.openWith ? await openWithProgram(backend, r.openWith, f) : await openFoundFile(backend, f, lang);
                                    setFileNote((n) => ({ ...n, [f.path]: res.message }));
                                  }}
                                >
                                  {r.openWith ? t("aria.openIn", { name: r.openWith.name }) : t("aria.openFile")}
                                </button>
                                {fileNote[f.path] && <span className="aria-file-note" role="status">{fileNote[f.path]}</span>}
                              </li>
                            ))}
                          </ul>
                        )}
                        {r.allow && (
                          <button
                            className="btn small"
                            onClick={async () => {
                              const res = await allowAndLaunch(backend, r.allow!);
                              setFileNote((n) => ({ ...n, [r.allow!.id]: res.message }));
                              await reloadSettings();
                            }}
                          >
                            {t("aria.allowApp", { name: r.allow.name })}
                          </button>
                        )}
                        {r.allow && fileNote[r.allow.id] && <span className="aria-file-note" role="status">{fileNote[r.allow.id]}</span>}
                        {r.taskId && <span className="muted small"> {t("aria.task", { id: r.taskId })}</span>}
                        {r.step.type === "delegate" && r.work && <WorkProgress backend={backend} id={r.work} />}
                        {r.plan && !confirmed[`${a.id}-${i}-plan`] && (
                          <button
                            className="btn small"
                            onClick={() => {
                              setConfirmed((c) => ({ ...c, [`${a.id}-${i}-plan`]: true }));
                              void runPlan(r.plan!, a.text);
                            }}
                          >
                            {t("aria.planRun")}
                          </button>
                        )}
                        {r.confirm && !confirmed[`${a.id}-${i}`] && (
                          <button
                            className="btn small"
                            onClick={async () => {
                              const key = `${a.id}-${i}`;
                              setConfirmed((c) => ({ ...c, [key]: true }));
                              const res = await confirmAction(backend, r.confirm!);
                              setFileNote((n) => ({ ...n, [key]: res.message }));
                              if (res.undo) setUndoItems((u) => ({ ...u, [key]: res.undo! }));
                            }}
                          >
                            {t("aria.confirm")}
                          </button>
                        )}
                        {(r.undo ?? undoItems[`${a.id}-${i}`]) && !undone[`${a.id}-${i}`] && (
                          <button
                            className="btn small ghost"
                            onClick={async () => {
                              const key = `${a.id}-${i}`;
                              setUndone((c) => ({ ...c, [key]: true }));
                              const res = await undoMove(backend, (r.undo ?? undoItems[key])!);
                              setFileNote((n) => ({ ...n, [key]: res.message }));
                            }}
                          >
                            {t("aria.undo")}
                          </button>
                        )}
                        {fileNote[`${a.id}-${i}`] && <span className="aria-file-note" role="status">{fileNote[`${a.id}-${i}`]}</span>}
                        {r.next && (
                          <button className="btn small" onClick={() => navigate(r.next!.page, r.next!.focus ?? null)}>
                            {r.next.label}
                          </button>
                        )}
                      </li>
                    ))}
                  </ul>
                )}
                {!a.running && a.steps && a.results && resumeIndex(a.steps, a.results) !== null && (
                  <button
                    className="btn small"
                    onClick={() => {
                      const at = resumeIndex(a.steps!, a.results!)!;
                      void executeSteps(a.id, a.steps!.slice(at), a.results!.slice(0, at));
                    }}
                  >
                    {t("aria.resume")}
                  </button>
                )}
              </div>
            </div>
          </div>
        ))}
        {pending && !acts.some((a) => a.results === null || a.running) && (
          <>
            <div className="chat-msg user">
              <div className="chat-bubble">
                <p>{pending}</p>
              </div>
            </div>
            <div className="chat-msg bot">
              {streamed ? (
                <div className="chat-bubble streaming" role="status" aria-live="polite" aria-label={`${name} schrijft`}>
                  <BotText text={streamed} />
                </div>
              ) : (
                <div className="chat-bubble typing" role="status" aria-label={`${name} denkt na`}>
                  <span />
                  <span />
                  <span />
                </div>
              )}
            </div>
          </>
        )}
        <div ref={end} />
      </div>
      {error && (
        <p className="error-text" role="alert">
          {error}
        </p>
      )}
      <button type="button" className="btn ghost small" disabled={!!pending}
        onClick={() => setText((current) => /^\/brain(?:\s|$)/.test(current) ? current : `/brain ${current}`)}>
        Algemene vraag aan Brain
      </button>
      <form
        className="chat-input"
        onSubmit={(e) => {
          e.preventDefault();
          void send(text);
        }}
      >
        <textarea
          id={rail ? "rail-chat-input" : undefined}
          rows={compact || rail ? 1 : 2}
          value={text}
          placeholder={`Bericht aan ${name}…`}
          aria-label={`Bericht aan ${name}`}
          disabled={!!pending}
          onChange={(e) => setText(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Enter" && !e.shiftKey) {
              e.preventDefault();
              void send(text);
            }
          }}
        />
        <button className="icon-btn" type="submit" disabled={!!pending || !text.trim()} aria-label="Bericht versturen">
          <SendHorizontal size={17} aria-hidden />
        </button>
      </form>
    </div>
  );
}
