import { Fragment, useCallback, useEffect, useMemo, useRef, useState } from "react";
import { ArrowDown, Check, ChevronDown, ChevronRight, Copy, FileText, FileUp, Image as ImageIcon, MessageSquarePlus, Mic, Paperclip, Pencil, Plug, Plus, Puzzle, RotateCcw, SendHorizontal, Settings2, Square, Trash2, X } from "lucide-react";
import { useApp } from "../App";
import { AriaModelMenu } from "./AriaModelMenu";
import { AriaComposerControls } from "./AriaComposerTools";
import { errorText, type Backend } from "../lib/api";
import type { AriaTargets, AssistantAttachment, AssistantConversation, AssistantMessage, AssistantTeamTask, AssistantView, SessieOverzicht } from "../lib/types";
import { classifyReply, refersBack } from "../lib/ariaIntent";
import { SessieKaart, contextUitSessie, sessieUitContext } from "./SessieKaart";
import { herhaaldeVoorstellen } from "../lib/instellingenTekst";
import { aboutSourceCode, onlySourceActions, allowAndLaunch, ariaAnnounce, ariaRecordText, ariaSummary, confirmAction, contextFrom, mergeContext, openFoundFile, openWithProgram, parseAccessCommand, parseAriaCommand, shortcutProgram, unrunnableMessage, resumeIndex, runAriaSteps, undoCodeEdit, undoMove, websiteLabel, type AriaContext, type AriaResult, type AriaStep } from "../lib/ariaActies";
import type { AriaItem, RejectReason } from "../lib/types";
import { MemoryProposalNotice, RejectReasonPicker } from "./RejectReasonPicker";
import { isComputerRequest } from "../lib/computerVraag";
import { parseN8nDraftRequest } from "../lib/n8nDraft";
import { PAGES } from "../lib/navigatie";
import { useT } from "../i18n";
import { formatDateTime } from "../lib/format";
import { WorkProgress } from "./WorkProgress";
import { TurnActivity, type TurnRecord } from "./TurnActivity";
import { useTypewriter } from "../lib/typewriter";
import { isPhoto, photoToPng } from "../lib/photo";
import { AgentAvatar } from "./AgentAvatar";
import { InstellingenTabel, WijzigingenLijst } from "./InstellingenTabel";
import { ChatImages, IMAGE_DONE } from "./ChatImages";
import { SentenceStream } from "../lib/sentences";
import * as metrics from "../lib/voiceMetrics";
import { done as speechDone, newTurn, say as speechSay } from "../lib/ariaSpeech";
import { linkify } from "./ChatLink";
import { CodeBlock, MessageWithCode } from "./CodeBlock";
import { PromptRunContext, runMessage, type PromptRunner } from "./PromptCard";
import { isResearch, ResearchCard } from "./ChatResearch";
import { extractReportTitle, isStructuredReport, QuickReportBar, ReportCard, ReportReaderModal, RichText } from "./ReportCard";

export { RichText };

/** B382: tekst waarmee de kern één vervolgbeurt geeft (`assistent::VERVOLG`), en hoeveel per vraag. */
export const ARIA_VERVOLG = "/vervolg";
export const MAX_AUTO = 3;
/** B535: na onderzoek op internet mag ARIA doorzetten tot het bewezen is (de kern bewaakt dezelfde grens). */
export const MAX_AUTO_ONDERZOEK = 5;
/** B571: bij werk in de broncode of werkmap mag ARIA meer lees-/zoekstappen achter elkaar doen (kern: MAX_VERVOLG_CODE). */
export const MAX_AUTO_CODE = 6;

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

/** Zoveel berichten toont een lang gesprek eerst (B263); oudere op verzoek. */
const PAGE_SIZE = 60;

/** Kop van een volledig resultaat (zelfde als assistent::FULL_RESULT in de kern). */
const FULL_RESULT = "**Volledig resultaat**";

export interface ExtractedReport {
  id: string;
  title: string;
  author?: string;
  content: string;
}

/** Haalt losse rapport-/documentblokken (`**Volledig resultaat**`) uit een assistentbericht. */
export function parseDeliverables(text: string): { lead: string; reports: ExtractedReport[] } {
  const parts = text.split(`\n\n${FULL_RESULT}`);
  const lead = parts[0];
  const reports: ExtractedReport[] = [];
  for (let i = 1; i < parts.length; i++) {
    const part = parts[i];
    const nl = part.indexOf("\n");
    const rawHead = (nl < 0 ? part : part.slice(0, nl)).replace(/^\s*[—-]\s*/, "").trim();
    const body = (nl < 0 ? "" : part.slice(nl + 1)).trim();
    if (!body) continue;
    const dot = rawHead.indexOf("·");
    const author = dot >= 0 ? rawHead.slice(0, dot).trim() : rawHead || undefined;
    const explicitTitle = dot >= 0 ? rawHead.slice(dot + 1).trim() : "";
    const title = explicitTitle || extractReportTitle(body, author ? `Resultaat van ${author}` : "Volledig resultaat");
    reports.push({ id: `d-${i}`, title, author, content: body });
  }
  return { lead, reports };
}

/** Verzamelt alle duidelijke documenten en rapporten uit dit gesprek voor de snelle rapportbalk bovenaan. */
function collectConversationReports(messages: AssistantMessage[], assistantName: string): ExtractedReport[] {
  const out: ExtractedReport[] = [];
  for (const m of messages) {
    if (m.role !== "assistent") continue;
    const { reports } = parseDeliverables(m.content);
    if (reports.length > 0) {
      for (const r of reports) {
        out.push({ ...r, id: `m${m.id}-${r.id}` });
      }
    } else if (isStructuredReport(m.content)) {
      out.push({
        id: `m${m.id}-self`,
        title: extractReportTitle(m.content, `Rapport van ${assistantName}`),
        author: assistantName,
        content: m.content.trim(),
      });
    }
  }
  return out;
}

/** Antwoord van de assistent: overzichtelijke tekst + opvallende rapportkaarten voor documenten/resultaten (B88). */
export function BotText({
  text,
  backend,
  onOpenFiles,
  streaming = false,
  assistantName = "ARIA",
}: {
  text: string;
  backend?: Backend;
  onOpenFiles?: () => void;
  streaming?: boolean;
  assistantName?: string;
}) {
  const { lead, reports } = parseDeliverables(text);
  const directReport = !streaming && reports.length === 0 && isStructuredReport(lead);
  return (
    <>
      {lead.trim() && <RichText text={lead} highlightRoles={!streaming} assistantName={assistantName} />}
      {reports.map((rep) => (
        <ReportCard
          key={rep.id}
          title={rep.title}
          author={rep.author}
          content={rep.content}
          backend={backend}
          onOpenFiles={onOpenFiles}
        />
      ))}
      {directReport && (
        <QuickReportBar
          title={extractReportTitle(lead)}
          content={lead.trim()}
          backend={backend}
          onOpenFiles={onOpenFiles}
        />
      )}
    </>
  );
}

/**
 * Het antwoord woord voor woord in beeld (B280), zoals bij ChatGPT en Claude. Alleen de weergave: de tekst is al door
 * de kern gecontroleerd. `onShown` hoort hoeveel er al staat, zodat het eindantwoord daar verder kan schrijven.
 */
function TypedBotText({ text, startAt = 0, streaming = false, backend, onOpenFiles, onShown, assistantName = "ARIA" }: { text: string; startAt?: number; streaming?: boolean; backend?: Backend; onOpenFiles?: () => void; onShown?: (n: number) => void; assistantName?: string }) {
  const typed = useTypewriter(text, true, startAt);
  useEffect(() => onShown?.(typed.text.length), [typed.text.length, onShown]);
  if (typed.done && !streaming) return <BotText text={text} backend={backend} onOpenFiles={onOpenFiles} assistantName={assistantName} />;
  return (
    <div className="typing-text">
      <BotText text={typed.text} streaming assistantName={assistantName} />
    </div>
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
  conversationId,
  onConversation,
  hideBar = false,
  filter = "",
  reloadKey = 0,
}: {
  /** Verandert dit getal, dan wordt de gekozen sessie opnieuw opgehaald (ook als hij al open was). */
  reloadKey?: number;
  /** Alleen berichten tonen waarin deze tekst staat (zoeken in één sessie, B263). */
  filter?: string;
  /** Sessie van buitenaf gekozen (B263, werkplek): `null` = nieuwe sessie, weglaten = zelf het laatste gesprek openen. */
  conversationId?: number | null;
  /** Meldt de getoonde sessie (na openen, versturen of verversen); `null` bij een nieuwe, nog lege sessie. */
  onConversation?: (view: AssistantView | null) => void;
  /** De werkplek beheert de sessies zelf: de keuzebalk boven het gesprek niet tonen. */
  hideBar?: boolean;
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
  const { backend, weergave, navigate, page, allPages, setWeergave, stop, setStop, settings, setN8nDraft, reloadSettings, reloadWeergave, mic, requestMic, pushAriaFeed, onChange } = useApp();
  const { t, lang, label } = useT();
  const name = agent === "aria" ? weergave.assistant_name : agentName ?? agent;
  // ARIA-acties (B102): wat ARIA echt deed (lokaal in dit venster; het logboek bewaart het).
  const [fileNote, setFileNote] = useState<Record<string, string>>({});
  // ARIA leert van afwijzen (B444, fase C): de redenkeuze bij een goedkeuringsknop in de chat, en welke afwijzing een
  // geheugenvoorstel opleverde (melding met knop naar Geheugen).
  const [chatRejecting, setChatRejecting] = useState<string | null>(null);
  const [chatRejectBusy, setChatRejectBusy] = useState(false);
  const [chatProposal, setChatProposal] = useState<Record<string, boolean>>({});
  // B483: installers en scripts die ook met volledige toegang eerst een klik vragen (knop Toch openen).
  const [confirmOpen, setConfirmOpen] = useState<Record<string, boolean>>({});
  // B483: volledige toegang (tot ARNET afsluit), alleen voor ARIA.
  const [fullAccess, setFullAccess] = useState(false);
  useEffect(() => {
    if (agent !== "aria") return;
    let live = true;
    backend.ariaFullAccess().then((v) => live && setFullAccess(v)).catch(() => undefined);
    return () => {
      live = false;
    };
  }, [agent, backend, stop?.active]);
  // `after` = het laatste bericht dat er stond toen de handeling begon (B281): daar hoort hij in het gesprek.
  // B311: `fromAi` = geen getypte opdracht: de AI vroeg de handeling aan (de vraag staat al in het gesprek), of een
  // knop of plan startte hem. Dan wordt alleen de uitkomst bewaard, nooit tekst die de gebruiker niet zelf stuurde.
  // `recorded` = de berichten waarmee de handeling in het gesprek is bewaard (zolang de kaart hier staat, niet dubbel tonen).
  const [acts, setActs] = useState<{ id: number; after: number; text: string; results: AriaResult[] | null; steps?: AriaStep[]; running?: boolean; fromAi?: boolean; recorded?: number[] }[]>([]);
  const lastMsgIdRef = useRef(0);
  // Fase C: Stop per opdracht, en wat ARIA onthoudt voor "open het".
  const cancelled = useRef<Record<number, boolean>>({});
  const [confirmed, setConfirmed] = useState<Record<string, boolean>>({});
  const [undone, setUndone] = useState<Record<string, boolean>>({});
  const [undoItems, setUndoItems] = useState<Record<string, AriaItem[]>>({});
  const [undoCodeIds, setUndoCodeIds] = useState<Record<string, string>>({});
  const ariaCtx = useRef<AriaContext | null>(null);
  // FastPath fase 2: het sessieoverzicht (alleen met `fastpath_sessie`). `ctxNieuw` = er is iets gevonden dat nog niet bewaard is.
  const [sessie, setSessie] = useState<SessieOverzicht | null>(null);
  const ctxNieuw = useRef(false);
  /** Telt op bij elke wissel van sessie; ook een nieuwe sessie zonder nummer is zo te herkennen. */
  const sessieNr = useRef(0);
  const sessieAan = !!settings?.fastpath_sessie;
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
  // B280: hoeveel van het meeschrijvende antwoord al in beeld staat, en welk eindbericht nog verder schrijft.
  const shownRef = useRef(0);
  const onShown = useCallback((n: number) => {
    shownRef.current = n;
  }, []);
  const [typing, setTyping] = useState<{ id: number; from: number } | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [openReport, setOpenReport] = useState<ExtractedReport | null>(null);
  const [hasUnseenBelow, setHasUnseenBelow] = useState(false);
  const logRef = useRef<HTMLDivElement>(null);
  const end = useRef<HTMLDivElement>(null);
  const stickToBottom = useRef(true);
  // Synchrone verzend-lock en één eenduidige wachtrij (voorkomt dubbele berichten bij snel Enter/spraak).
  const sendingRef = useRef(false);
  const queuedRef = useRef<{ text: string; voice: boolean } | null>(null);
  // Bewaakt welk gesprek actief is zodat trage poll-antwoorden geen ander gesprek overschrijven.
  const activeConvIdRef = useRef<number | null>(null);
  // B311: een gesprek dat net is aangemaakt door een handeling te bewaren, maar nog niet in beeld staat.
  const createdConvRef = useRef<number | null>(null);
  activeConvIdRef.current = view?.conversation.id ?? createdConvRef.current;
  const viewReqRef = useRef(0);
  useEffect(() => onBusy?.(pending !== null), [pending, onBusy]);
  const loaded = useRef(false);

  const scrollToBottom = useCallback(() => {
    const el = logRef.current;
    if (el) el.scrollTop = el.scrollHeight;
    end.current?.scrollIntoView?.({ block: "end" });
    stickToBottom.current = true;
    setHasUnseenBelow(false);
  }, []);

  const onLogScroll = useCallback(() => {
    const el = logRef.current;
    if (!el) return;
    const distance = el.scrollHeight - el.scrollTop - el.clientHeight;
    const nearBottom = distance <= 72;
    stickToBottom.current = nearBottom;
    if (nearBottom) setHasUnseenBelow(false);
  }, []);

  const refreshList = useCallback(async () => {
    const l = await backend.assistantConversations(agent);
    setList(l);
    return l;
  }, [backend, agent]);

  /** FastPath fase 2: wat ARIA in deze sessie het laatst vond, terugzetten. Staat het uit, dan verandert er niets. */
  const herstelSessie = async (id: number, req: number) => {
    const o = await backend.sessieOverzicht(id).catch(() => null);
    // Intussen een ander gesprek geopend: niet door elkaar halen.
    if (!o || req !== viewReqRef.current) return;
    setSessie(o);
    // Vond ARIA intussen al iets nieuws, dan gaat dat voor.
    if (!ctxNieuw.current) ariaCtx.current = contextUitSessie(o.verwijzingen);
  };

  // Bij openen: het laatste gesprek (op Home en in AI Workspace hetzelfde gesprek).
  useEffect(() => {
    if (loaded.current) return;
    loaded.current = true;
    if (conversationId !== undefined) {
      void refreshList().catch(() => undefined);
      return;
    }
    const req = ++viewReqRef.current;
    refreshList()
      .then((l) => {
        if (!l[0] || req !== viewReqRef.current) return;
        return backend.assistantView(l[0].id).then((v) => {
          if (req === viewReqRef.current) setView(v);
          void herstelSessie(v.conversation.id, req);
        });
      })
      .catch((e) => setError(errorText(e)));
  }, [backend, refreshList]);

  // Zolang het team werkt of het eindrapport (`reported < 2`) nog niet in het gesprek staat:
  // regelmatig verversen. Gepauzeerd tijdens een actieve vraag (`pending`), zodat een tussentijdse
  // poll nooit je zojuist verstuurde bericht dubbel naast de `pending`-bubbel zet.
  const activeConvId = view?.conversation.id ?? null;
  const waitingForTeam =
    !!view &&
    (view.team.some(
      (t) =>
        !DONE.includes(t.state) ||
        (typeof t.reported === "number"
          ? t.reported < 2
          : !view.messages.some((m) => m.role === "assistent" && m.id > t.message_id)),
    ) ||
      // Een beeld uit de Studio kan nog lopen als de specialist al klaar is (B273).
      (view.images ?? []).some((im) => !IMAGE_DONE.includes(im.state)));
  const prevMsgCountRef = useRef(0);
  useEffect(() => {
    if (activeConvId === null || !waitingForTeam || pending !== null) return;
    let alive = true;
    const poll = () => {
      if (sendingRef.current || activeConvIdRef.current !== activeConvId) return;
      const req = viewReqRef.current;
      backend
        .assistantView(activeConvId)
        .then((next) => {
          if (!alive || sendingRef.current || req !== viewReqRef.current || activeConvIdRef.current !== activeConvId) return;
          if (next.messages.length > prevMsgCountRef.current) {
            void refreshList().catch(() => undefined);
          }
          setView(next);
        })
        .catch(() => undefined);
    };
    const id = setInterval(poll, 2500);
    return () => {
      alive = false;
      clearInterval(id);
    };
  }, [backend, activeConvId, waitingForTeam, pending, refreshList]);

  // B311: berichten waarmee een handeling in het gesprek is bewaard, staan hier al als kaart; niet dubbel tonen.
  // Na herladen zijn de kaarten weg en staan die berichten gewoon in het gesprek.
  const recordedIds = new Set(acts.flatMap((a) => a.recorded ?? []));
  const allMessages = view?.messages ?? [];
  const messages = recordedIds.size ? allMessages.filter((m) => !recordedIds.has(m.id)) : allMessages;
  lastMsgIdRef.current = messages.length ? messages[messages.length - 1].id : 0;
  prevMsgCountRef.current = allMessages.length;
  const lastMsg = messages[messages.length - 1];
  const actsSignal = acts.map((a) => `${a.id}:${a.running ? 1 : 0}:${a.results?.length ?? 0}`).join("|");
  const teamSignal =
    (view?.team ?? []).map((t) => `${t.work_id}:${t.state}:${t.reported ?? ""}`).join("|") +
    "#" +
    (view?.images ?? []).map((im) => `${im.job_id}:${im.state}`).join("|");

  // Slimme auto-scroll: volgt nieuwe berichten, streaming, acties en teamupdates zolang je onderaan staat.
  useEffect(() => {
    if (stickToBottom.current) {
      const el = logRef.current;
      if (el) el.scrollTop = el.scrollHeight;
      end.current?.scrollIntoView?.({ block: "end" });
    } else if (messages.length > 0 || streamed || acts.length > 0) {
      setHasUnseenBelow(true);
    }
  }, [messages.length, lastMsg?.id, lastMsg?.content.length, pending, streamed, actsSignal, teamSignal]);

  // ARIA-acties: is de zin een bekende opdracht ("open Downloads"), dan voert ARIA die uit en
  // controleert ze; anders gaat de zin gewoon naar het gesprek. Tekst en spraak gaan via deze weg.
  // B211: een gewoon antwoord ("prima, doe maar", "nee, laat maar") op ARIA's openstaande vraag (Plan uitvoeren,
  // Bevestigen). Alleen omkeerbare acties (verplaatsen of hernoemen met Ongedaan maken, een plan waarvan elke stap
  // zelf zijn regels volgt) gaan met een getypt ja; een programma sluiten of een formulier versturen blijft de knop.
  const answerPending = async (raw: string, spoken: boolean, fromAi = false): Promise<boolean> => {
    if (fromAi) return false;
    const herhaald = herhaaldeVoorstellen(acts);
    const last = [...acts].reverse().find((a) => !herhaald.has(a.id) && a.results?.some((r, i) => (r.plan && !confirmed[`${a.id}-${i}-plan`]) || (r.confirm && !confirmed[`${a.id}-${i}`])));
    if (!last?.results) return false;
    const i = last.results.findIndex((r, n) => (r.plan && !confirmed[`${last.id}-${n}-plan`]) || (r.confirm && !confirmed[`${last.id}-${n}`]));
    const r = last.results[i];
    const normRaw = raw.trim().toLowerCase().replace(/[.!?]+$/, "").trim();
    const explicitConfirm = /^(?:keur\s+(?:het\s+|dit\s+|deze\s+)?(?:maar\s+)?goed|accepteer(?:\s+(?:het|dit|deze))?|pas\s+(?:het\s+|dit\s+)?toe|bevestig(?:\s+(?:het|dit))?|voer\s+(?:het\s+|dit\s+|dat\s+)?(?:maar\s+)?uit)$/.test(normRaw);
    const explicitReject = /^(?:wijs\s+(?:het\s+|dit\s+|deze\s+)?af|keur\s+(?:het\s+|dit\s+|deze\s+)?af|niet\s+toepassen)$/.test(normRaw);
    const reply = explicitConfirm ? "ja" : explicitReject ? "nee" : classifyReply(raw);
    if (reply === "anders") return false;
    const key = r.plan ? `${last.id}-${i}-plan` : `${last.id}-${i}`;
    const say = (message: string, outcome: AriaResult["outcome"]) => {
      setActs((a) => [...a.slice(-5), { after: lastMsgIdRef.current, id: Date.now() + Math.random(), text: raw, fromAi, results: [{ step: r.step, outcome, message }] }]);
      if (spoken) onAnswer?.(message);
    };
    if (reply === "nee") {
      setConfirmed((c) => ({ ...c, [key]: true }));
      // B557: een getypt "nee" op een instellingsvoorstel staat als afgewezen in de geschiedenis.
      if (r.confirm?.kind === "instelling") void backend.ariaInstellingAfwijzen(r.confirm.id).catch(() => undefined);
      say(t("aria.intent.declined"), "gestopt");
      return true;
    }
    if (r.plan) {
      setConfirmed((c) => ({ ...c, [key]: true }));
      await runPlan(r.plan, last.text);
      return true;
    }
    if (r.confirm && r.confirm.kind !== "close" && r.confirm.kind !== "submit") {
      setConfirmed((c) => ({ ...c, [key]: true }));
      // B546: een getypt "ja" op ARIA's terminalvoorstel keurt de hele taak goed, net als de standaardknop.
      if (r.confirm.kind === "terminal" && r.confirm.conversation !== undefined && r.step.type === "terminalRun" && !r.step.waitReason) {
        await backend.ariaTerminalTask(r.confirm.conversation, true).catch(() => undefined);
      }
      const res = await confirmAction(backend, r.confirm);
      if (r.confirm.kind === "instelling") void naInstelling();
      setFileNote((n) => ({ ...n, [key]: res.message }));
      if (res.undo) setUndoItems((u) => ({ ...u, [key]: res.undo! }));
      if (res.codeBackupId) setUndoCodeIds((u) => ({ ...u, [key]: res.codeBackupId! }));
      onChange();
      if (last.fromAi && agent === "aria" && (r.confirm.kind === "arnetEdit" || r.confirm.kind === "arnetTest" || r.confirm.kind === "terminal" || r.confirm.kind === "website")) {
        const lbl = r.confirm.kind === "arnetEdit" ? `Toepassen: ${r.confirm.path}` : r.confirm.kind === "terminal" ? `Uitvoeren in terminal: ${r.confirm.command}` : r.confirm.kind === "website" ? websiteLabel(r.confirm) : `Tests laten draaien (${r.confirm.target})`;
        queueRecord(lbl, res.message, last.id);
        autoSteps.current = 0;
        void followUpRef.current(r.confirm.kind === "arnetEdit" || r.confirm.kind === "arnetTest" || r.confirm.kind === "terminal" ? "code" : "normaal");
      } else {
        say(res.message, res.ok ? "gelukt" : "mislukt");
      }
      return true;
    }
    say(t("aria.intent.button"), "onbekend");
    return true;
  };

  /** B483: toegang geven in de chat, met een getypte zin of "ja" op de laatste Toestaan-vraag. Alleen tekst van de
   *  gebruiker zelf: een handeling van de AI (`fromAi`) geeft nooit toegang. */
  const answerAccess = async (raw: string, spoken: boolean, fromAi: boolean): Promise<boolean> => {
    if (fromAi || agent !== "aria") return false;
    const say = (results: AriaResult[]) => {
      setActs((a) => [...a.slice(-5), { after: lastMsgIdRef.current, id: Date.now() + Math.random(), text: raw, fromAi, results }]);
      if (spoken) onAnswer?.(results.map((r) => r.message).join(" "));
    };
    const step: AriaStep = { type: "page", page: "dashboard" };
    const cmd = parseAccessCommand(raw);
    if (cmd?.kind === "full") {
      try {
        const on = await backend.ariaSetFullAccess(cmd.on, spoken ? "gesproken" : "getypt");
        setFullAccess(on);
        say([{ step, outcome: "gelukt", message: t(on ? "aria.full.on" : "aria.full.off") }]);
      } catch (e) {
        say([{ step, outcome: "geblokkeerd", message: typeof e === "string" ? e : e instanceof Error ? e.message : String(e) }]);
      }
      return true;
    }
    if (cmd?.kind === "allowApp") {
      if (!targets.current) targets.current = await backend.ariaTargets().catch(() => null);
      const wanted = cmd.name.toLowerCase();
      const app = (targets.current?.installed ?? []).find((x) => x.name.toLowerCase() === wanted || x.aliases.some((al) => al.toLowerCase() === wanted));
      // Geen programma met die naam: misschien een goedkeuring ("keur Meta Ads goed", B392); die route gaat verder.
      if (!app) return false;
      try {
        await backend.ariaAllowApp(app.id, true);
        await reloadSettings();
        say([{ step, outcome: "gelukt", message: t("aria.allowedTyped", { name: app.name }) }]);
      } catch (e) {
        say([{ step, outcome: "geblokkeerd", message: typeof e === "string" ? e : e instanceof Error ? e.message : String(e) }]);
      }
      return true;
    }
    // "ja" of "toestaan" op de laatste kaart met een Toestaan-knop die nog niet is gebruikt.
    const last = acts[acts.length - 1];
    const r = last?.results?.find((x) => x.allow && !fileNote[x.allow.id]);
    if (!last || !r?.allow) return false;
    const norm = raw.trim().toLowerCase().replace(/[.!?]+$/, "").trim();
    const yes = /^(?:toestaan|sta\s+(?:het\s+|dit\s+)?toe|keur\s+(?:het\s+|dit\s+)?goed|ik\s+keur\s+(?:het\s+|dit\s+)?goed)$/.test(norm) || classifyReply(raw) === "ja";
    if (!yes) return false;
    const res = await allowAndLaunch(backend, r.allow);
    noteResult(r.allow.id, res.message, last.id);
    await reloadSettings();
    if (spoken) onAnswer?.(res.message);
    return true;
  };
  const tryAction = async (raw: string, spoken: boolean, fromAi = false): Promise<boolean> => {
    if (agent !== "aria") return false;
    if (await answerPending(raw, spoken, fromAi)) return true;
    if (await answerAccess(raw, spoken, fromAi)) return true;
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
      setActs((a) => [...a.slice(-5), { after: lastMsgIdRef.current, id, text: raw, fromAi, results: [result] }]);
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
    // B380: gaat het gesprek over de broncode, dan zoekt "zoek naar bugs" in de code (niet in je mappen).
    const recent = (view?.messages ?? []).filter((m) => m.role === "gebruiker").slice(-3).map((m) => m.content);
    // Review B382: alleen bij getypte tekst; een handeling van de AI ("bestand_zoeken") blijft wat hij is.
    const ctx: AriaContext = { ...(ariaCtx.current ?? { files: [], openWith: null }), codeTopic: !fromAi && aboutSourceCode([...recent, raw]) };
    // B380: de AI vraagt soms meer handelingen tegelijk ("zoek …; lees …"): elk deel apart herkennen.
    const parts = fromAi && raw.includes("; ") ? raw.split("; ") : [raw];
    const parsed = parts.map((part) => parseAriaCommand(part, allPages, tg, ctx));
    const steps = parsed.every((x) => x !== null) ? (parsed as AriaStep[][]).flat() : null;
    if (!steps || steps.length === 0) return false;
    // B320: "zoek dat op internet", "waar staat dat" na een eerder bericht: de zoekterm staat in het gesprek, niet in
    // deze zin. Dan beslist de AI (die het gesprek kent en zelf een zoekopdracht met de echte term kan aanvragen).
    if (!fromAi && lastMsgIdRef.current > 0 && refersBack(raw) && steps.every((s) => s.type === "search" || s.type === "webSearch")) return false;
    // B560: "ga verder met de afbeeldingen voor Shopify" slaat meestal op het werk uit het gesprek, niet op een
    // projectbestand. Is er geen bestand dat past, dan beslist de AI (die het gesprek kent) in plaats van "Mislukt".
    if (!fromAi && steps.length === 1 && steps[0].type === "plan") {
      const plan = steps[0];
      const exts = [...new Set(plan.apps.flatMap((a) => a.project))];
      const found = await backend.ariaLatestFiles(exts, plan.query, null).catch(() => null);
      if (found !== null && found.length === 0) return false;
    }
    const id = Date.now() + Math.random();
    setActs((a) => [...a.slice(-5), { after: lastMsgIdRef.current, id, text: raw, fromAi, results: null, steps, running: true }]);
    // Fase B: eerst hardop zeggen wat ARIA gaat doen; het echte resultaat volgt na de controle.
    if (spoken) onAnswer?.(ariaAnnounce(steps, lang));
    // B239: wat er ook misgaat, de actie blijft nooit op "bezig" hangen.
    let results: AriaResult[] = [];
    try {
      results = await executeSteps(id, steps, [], fromAi);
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
    setActs((a) => [...a.slice(-5), { after: lastMsgIdRef.current, id, text: `${t("aria.planRun")}: ${text}`, fromAi: true, results: null, steps, running: true }]);
    await executeSteps(id, steps, [], true);
  };

  /** B557: na een bevestigde instelling meteen tonen wat er nu geldt (en niet later met oude gegevens overschrijven). */
  const naInstelling = async () => {
    await Promise.allSettled([reloadSettings(), reloadWeergave?.() ?? Promise.resolve()]);
    onChange();
  };

  /** B557: een klik in de instellingentabel of de geschiedenis is jouw eigen opdracht (nooit van de AI). */
  const runUserSteps = async (steps: AriaStep[], text: string) => {
    const id = Date.now() + Math.random();
    setActs((a) => [...a.slice(-5), { after: lastMsgIdRef.current, id, text, fromAi: false, results: null, steps, running: true }]);
    return executeSteps(id, steps, [], false);
  };

  /** Stappen uitvoeren met live voortgang en Stop (fase C); `prior` = al gedane stappen bij "Verder". */
  const executeSteps = async (id: number, steps: AriaStep[], prior: AriaResult[], fromAi = false): Promise<AriaResult[]> => {
    cancelled.current[id] = false;
    const bijSessie = sessieNr.current;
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
      fromAi,
      onApprovalsChanged: onChange,
      lastApprovals: ariaCtx.current?.approvals,
      conversationId: activeConvIdRef.current,
      onProgress: (partial) => setActs((a) => a.map((x) => (x.id === id ? { ...x, results: [...prior, ...partial] } : x))),
      onStopAll: (s) => {
        // "Stop alles": ook lopende ARIA-reeksen stoppen.
        for (const k of Object.keys(cancelled.current)) cancelled.current[Number(k)] = true;
        setStop(s);
      },
    });
    const all = [...prior, ...done];
    setActs((a) => a.map((x) => (x.id === id ? { ...x, results: all, running: false } : x)));
    // B284: wat ARIA ophaalde of opende, ook in de uitvoer in de balk (alleen echte uitkomsten).
    for (const r of done) {
      if (r.outcome !== "gelukt" && r.outcome !== "onbekend") continue;
      const st = r.step;
      if (st.type === "weather") pushAriaFeed({ kind: "weer", title: r.weather?.plaats ? `Weer in ${r.weather.plaats}` : "Weer", text: r.message, weather: r.weather });
      else if (st.type === "news") pushAriaFeed({ kind: "nieuws", title: st.topic === "tech" ? "Technieuws" : "Nieuws", text: r.message, news: r.news });
      else if (st.type === "webSearch" || st.type === "webResearch") pushAriaFeed({ kind: "zoeken", title: st.query, text: r.message });
      else if (st.type === "openUrl") pushAriaFeed({ kind: "link", title: st.url.includes("google.com/search") ? `Google: ${new URL(st.url).searchParams.get("q") ?? ""}` : st.host, text: r.message, url: st.url });
      else if (st.type === "site") pushAriaFeed({ kind: "link", title: st.name, text: r.message });
    }
    const next = contextFrom(all);
    // Met sessiegeheugen hoort een late uitkomst van een andere sessie niet bij deze.
    if (next && !(sessieAan && bijSessie !== sessieNr.current)) {
      ariaCtx.current = mergeContext(ariaCtx.current, next);
      ctxNieuw.current = true;
    }
    return all;
  };
  // Bewaren zodra het gesprek bestaat (een nieuwe sessie krijgt pas een nummer als de eerste uitkomst erin staat).
  useEffect(() => {
    if (!sessieAan || !ctxNieuw.current || activeConvId === null || !ariaCtx.current) return;
    ctxNieuw.current = false;
    void backend.sessieVerwijzingen(activeConvId, sessieUitContext(ariaCtx.current)).catch(() => undefined);
  }, [backend, sessieAan, activeConvId, acts]);

  // Bijlagen (B263): klaargezet in de kern, verstuurd met het volgende bericht.
  const [attached, setAttached] = useState<AssistantAttachment[]>([]);
  const attachedRef = useRef(attached);
  attachedRef.current = attached;
  const [attaching, setAttaching] = useState(false);
  const fileInput = useRef<HTMLInputElement>(null);
  const photoInput = useRef<HTMLInputElement>(null);
  const [plusOpen, setPlusOpen] = useState(false);
  const [connectorsOpen, setConnectorsOpen] = useState(false);
  // Het plusmenu sluit bij een klik ernaast.
  useEffect(() => {
    if (!plusOpen) return;
    const close = (e: MouseEvent) => {
      if (!(e.target as HTMLElement | null)?.closest?.(".chat-plus")) setPlusOpen(false);
    };
    document.addEventListener("mousedown", close);
    return () => document.removeEventListener("mousedown", close);
  }, [plusOpen]);
  const addFiles = async (files: FileList | File[] | null) => {
    const list = Array.from(files ?? []);
    if (list.length === 0) return;
    setError(null);
    setAttaching(true);
    try {
      for (const f of list) {
        if (attachedRef.current.length >= 3) {
          setError("Hooguit 3 bijlagen per bericht");
          break;
        }
        try {
          let name = f.name;
          let data: string;
          if (isPhoto(f)) {
            // B280: een foto zet de app om naar een verkleinde PNG; die gaat als beeld naar de AI.
            const png = await photoToPng(f);
            name = png.name;
            data = png.base64;
          } else {
            const bytes = new Uint8Array(await f.arrayBuffer());
            let bin = "";
            for (let i = 0; i < bytes.length; i += 0x8000) bin += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
            data = btoa(bin);
          }
          const a = await backend.assistantAttach(name, data);
          setAttached((cur) => [...cur, a]);
          attachedRef.current = [...attachedRef.current, a];
        } catch (e) {
          setError(`${f.name}: ${errorText(e)}`);
        }
      }
    } finally {
      setAttaching(false);
    }
  };

  // Werkstappen en redenering (B263): live tijdens het antwoorden, daarna bewaard bij dat antwoord (in dit venster).
  const [liveTurn, setLiveTurn] = useState<TurnRecord>({ stages: [], thinking: "", ms: 0 });
  const turnStart = useRef(0);
  const [turnLog, setTurnLog] = useState<Record<number, TurnRecord>>({});
  const onStage = (kind: string, detail: string) => {
    const at = Date.now() - turnStart.current;
    setLiveTurn((t) =>
      kind === "redenering"
        ? { ...t, thinking: t.thinking + detail }
        : t.stages.some((x) => x.kind === kind && x.detail === detail)
          ? t
          : { ...t, stages: [...t.stages, { kind, detail, at }] },
    );
  };

  // Stoppen (B263): het beurtnummer van het antwoord dat nu geschreven wordt.
  const turnRef = useRef<number | null>(null);
  const [stopping, setStopping] = useState(false);
  const [stoppable, setStoppable] = useState(false);
  const stopAnswer = () => {
    const t = turnRef.current;
    if (t === null) return;
    setStopping(true);
    void backend.assistantStop(t).catch((e) => setError(errorText(e)));
  };

  /** `direct` (B415): rechtstreeks naar de AI, niet eerst langs de vaste opdrachten (een prompt uitvoeren). */
  const send = async (raw: string, spoken = false, direct = false) => {
    const files = attachedRef.current;
    const t = raw.trim() || (files.length > 0 && !spoken ? "Wat staat er in de bijlage?" : "");
    if (!t) {
      // Lege gesproken tekst (niets verstaan): de stembalk wacht op "klaar". Zonder dit bleef hij op
      // "denkt" staan en deed de microfoon niets meer.
      if (spoken) speechDone(newTurn());
      return;
    }
    // Synchrone lock: voorkomt dubbele berichten bij snel Enter + klik of dubbele spraaktriggers.
    if (sendingRef.current) {
      if (spoken) queuedRef.current = { text: t, voice: true };
      return;
    }
    sendingRef.current = true;
    // B382: een nieuwe vraag van de gebruiker: weer hooguit MAX_AUTO automatische vervolgstappen.
    autoSteps.current = 0;
    questionSeq.current += 1;
    stickToBottom.current = true;
    setHasUnseenBelow(false);
    setPending(t);
    setStreamed("");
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
      if (!spoken || !visible) return;
      metrics.mark("eersteTekst");
      speak(stream.push(visible));
    };
    if (spoken) metrics.mark("vraagStart");
    const req = ++viewReqRef.current;
    // B311: een handeling die net in het gesprek wordt bewaard, eerst laten afronden (zelfde gesprek, op volgorde).
    await recordChain.current;
    const convId = activeConvIdRef.current;
    try {
      if (!direct && files.length === 0 && !/^\/brain(?:\s|$)/.test(t) && await tryAction(t, spoken)) return;
      const turnId = Date.now() * 1000 + Math.floor(Math.random() * 1000);
      turnRef.current = turnId;
      setStoppable(true);
      turnStart.current = Date.now();
      setLiveTurn({ stages: [], thinking: "", ms: 0 });
      let record: TurnRecord = { stages: [], thinking: "", ms: 0 };
      const v = await backend.assistantAsk(agent, convId, t, onText, files.map((a) => a.id), turnId, (k, d) => {
        onStage(k, d);
        const at = Date.now() - turnStart.current;
        record = k === "redenering" ? { ...record, thinking: record.thinking + d } : { ...record, stages: [...record.stages, { kind: k, detail: d, at }] };
      });
      const answered = [...v.messages].reverse().find((m) => m.role === "assistent");
      if (answered) setTyping({ id: answered.id, from: shownRef.current });
      shownRef.current = 0;
      if (answered && (record.stages.length || record.thinking)) {
        const done = { ...record, ms: Date.now() - turnStart.current };
        setTurnLog((log) => ({ ...log, [answered.id]: done }));
      }
      if (files.length > 0) setAttached((cur) => cur.filter((a) => !files.some((f) => f.id === a.id)));
      // B239: het antwoord staat nu in het gesprek. Meteen de voorlopige vraag en "schrijft…" weghalen,
      // anders stonden vraag en antwoord even dubbel in beeld (tot de lijst ververst was).
      if (req === viewReqRef.current) {
        activeConvIdRef.current = v.conversation.id;
        setView(v);
        // Een handeling die de AI nu aanvraagt, hoort ná dit antwoord (B281).
        if (v.messages.length) lastMsgIdRef.current = v.messages[v.messages.length - 1].id;
      }
      setPending(null);
      setStreamed("");
      await afterAnswer(v);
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
      turnRef.current = null;
      setStopping(false);
      setStoppable(false);
      sendingRef.current = false;
      setPending(null);
      setStreamed("");
      const next = queuedRef.current;
      queuedRef.current = null;
      if (next) setTimeout(() => void sendRef.current(next.text, next.voice), 0);
    }
  };
  /** Wat de AI in een antwoord aanvroeg: een handeling uit de vaste lijst, of een codevoorstel (B382). */
  const afterAnswer = async (v: AssistantView, followUpTurn = false) => {
    // Review B382: in een vervolgstap alleen broncode-handelingen (de kern filtert ook; dubbel is hier veilig).
    const action = v.action && followUpTurn ? onlySourceActions(v.action) : v.action;
    // De AI vroeg een handeling uit de vaste lijst aan (winkelgegevens ophalen, bestand openen): die loopt
    // via dezelfde route als een getypte opdracht, met dezelfde rechten, en toont de echte uitkomst.
    if (action && !(await tryAction(action, false, true))) {
      // B282: wat de AI wilde doen, kon ARIA hier niet uitvoeren: eerlijk zeggen, niet stil laten.
      const result: AriaResult = { step: { type: "page", page: "dashboard" }, outcome: "mislukt", message: unrunnableMessage(action) };
      setActs((a) => [...a.slice(-5), { after: lastMsgIdRef.current, id: Date.now() + Math.random(), text: action, fromAi: true, results: [result] }]);
    }
    // B404: een voorgestelde terminalopdracht: eerst de exacte opdracht met "Uitvoeren" / "Niet doen"; er draait nog niets.
    const term = v.terminal_opdracht;
    if (term && agent === "aria") {
      // B546: keurde de gebruiker de hele taak goed, dan draait ARIA de opdracht zelf (de kern beslist en controleert
      // opnieuw). Los van dit antwoord, zodat een opdracht van twee minuten de chat niet vasthoudt.
      const conv = v.conversation.id;
      const nee = await backend.ariaTerminalSelfAllowed(conv, term.opdracht).catch((e) => errorText(e));
      if (nee === null) {
        const step: AriaStep = { type: "terminalRun", command: term.opdracht, folder: term.map ?? null, reason: term.reden, conversation: conv };
        const id = Date.now() + Math.random();
        setActs((a) => [...a.slice(-5), { after: lastMsgIdRef.current, id, text: `Terminal (zelf): ${term.opdracht.slice(0, 80)}`, fromAi: true, results: null, steps: [step], running: true }]);
        void (async () => {
          const out = await backend.ariaTerminalSelfRun(conv, term.opdracht, term.map ?? null).catch((e) => errorText(e));
          const ok = /^Terminal: klaar/.test(out);
          const message = `ARIA voerde dit zelf uit, onder jouw goedkeuring voor deze taak (stoppen: de noodstop).\n${out}`;
          const result: AriaResult = { step, outcome: ok ? "gelukt" : "mislukt", message };
          // B549: één keer bewaren, als uitkomst van ARIA (geen klik van de gebruiker), en vóór het vervolg, zodat ARIA
          // haar eigen uitkomst ziet. De kaart telt als bewaard, anders bewaarde het effect hieronder hem nog een keer.
          recordedActs.current.set(id, 1);
          setActs((a) => a.map((x) => (x.id === id ? { ...x, running: false, results: [result] } : x)));
          queueRecord(null, ariaRecordText([result]), id);
          autoSteps.current = 0;
          void followUpRef.current();
        })();
      } else {
        const waitReason = /geen goedkeuring/.test(nee) ? null : nee;
        const steps: AriaStep[] = [{ type: "terminalRun", command: term.opdracht, folder: term.map ?? null, reason: term.reden, conversation: conv, waitReason }];
        const id = Date.now() + Math.random();
        setActs((a) => [...a.slice(-5), { after: lastMsgIdRef.current, id, text: `Terminal: ${term.opdracht.slice(0, 80)}`, fromAi: true, results: null, steps, running: true }]);
        await executeSteps(id, steps, []).catch((e) => {
          setActs((a) => a.map((x) => (x.id === id ? { ...x, running: false, results: [{ step: steps[0], outcome: "mislukt" as const, message: errorText(e) }] } : x)));
          return [];
        });
      }
    }
    // B420: in een lokale sessie: een voorgestelde wijziging in de werkmap; net als een codewijziging eerst de diff.
    const wm = v.werkmap_wijziging;
    if (wm && agent === "aria") {
      const steps: AriaStep[] = [{ type: "arnetSourceEdit", path: wm.bestand, oldText: wm.oud, newText: wm.nieuw, reason: wm.reden, werkmap: v.conversation.id }];
      const id = Date.now() + Math.random();
      setActs((a) => [...a.slice(-5), { after: lastMsgIdRef.current, id, text: `Wijziging in je werkmap: ${wm.bestand}`, fromAi: true, results: null, steps, running: true }]);
      await executeSteps(id, steps, []).catch((e) => {
        setActs((a) => a.map((x) => (x.id === id ? { ...x, running: false, results: [{ step: steps[0], outcome: "mislukt" as const, message: errorText(e) }] } : x)));
        return [];
      });
    }
    // B513: een website bouwen of klonen: eerst tonen wat ARIA maakt, met "Bevestigen" / "Niet doen".
    const site = v.website;
    if (site && agent === "aria") {
      const steps: AriaStep[] = [{ type: "website", soort: site.soort, naam: site.naam, opdracht: site.opdracht, url: site.url ?? null, paginas: site.paginas ?? null, conversation: v.conversation.id }];
      const id = Date.now() + Math.random();
      const label = site.soort === "klonen" ? `Website klonen: ${site.url ?? ""}` : `Website bouwen: ${site.naam}`;
      setActs((a) => [...a.slice(-5), { after: lastMsgIdRef.current, id, text: label, fromAi: true, results: null, steps, running: true }]);
      await executeSteps(id, steps, []).catch((e) => {
        setActs((a) => a.map((x) => (x.id === id ? { ...x, running: false, results: [{ step: steps[0], outcome: "mislukt" as const, message: errorText(e) }] } : x)));
        return [];
      });
    }
    // B382: een voorgestelde codewijziging: eerst de diff met "Toepassen" / "Niet doen"; er wordt nog niets geschreven.
    const c = v.code_wijziging;
    if (c && agent === "aria") {
      const steps: AriaStep[] = [{ type: "arnetSourceEdit", path: c.bestand, oldText: c.oud, newText: c.nieuw, reason: c.reden }];
      const id = Date.now() + Math.random();
      setActs((a) => [...a.slice(-5), { after: lastMsgIdRef.current, id, text: `Wijziging voorstellen: ${c.bestand}`, fromAi: true, results: null, steps, running: true }]);
      await executeSteps(id, steps, []).catch((e) => {
        setActs((a) => a.map((x) => (x.id === id ? { ...x, running: false, results: [{ step: steps[0], outcome: "mislukt" as const, message: errorText(e) }] } : x)));
        return [];
      });
    }
  };

  // B382: na de uitkomst van een broncode-handeling die de AI zelf vroeg (zoeken, lezen) krijgt ARIA één
  // automatische vervolgbeurt om erop te antwoorden: hooguit MAX_AUTO per vraag, nooit bij de noodstop. Er komt
  // geen bericht van de gebruiker bij (de kern beantwoordt de laatste echte vraag met de uitkomst).
  const autoSteps = useRef(0);
  const questionSeq = useRef(0);
  const followUp = async (mode: "normaal" | "onderzoek" | "code" = "normaal", vanGesprek?: number) => {
    const max = mode === "onderzoek" ? MAX_AUTO_ONDERZOEK : mode === "code" ? MAX_AUTO_CODE : MAX_AUTO;
    if (agent !== "aria" || autoSteps.current >= max || stop?.active) return;
    const question = questionSeq.current;
    await recordChain.current;
    // Het antwoord dat deze handeling aanvroeg kan nog afronden: even wachten (hooguit 10 seconden), niet overslaan.
    for (let i = 0; sendingRef.current && i < 100; i++) await new Promise((r) => setTimeout(r, 100));
    const convId = activeConvIdRef.current;
    // B547: intussen een ander gesprek open: geen vervolgstap, want die zou in het verkeerde gesprek belanden.
    if (vanGesprek !== undefined && vanGesprek !== convId) return;
    // Intussen een nieuwe vraag gesteld: die gaat voor, geen vervolgstap op de oude.
    if (convId === null || sendingRef.current || stop?.active || autoSteps.current >= max || question !== questionSeq.current) return;
    autoSteps.current += 1;
    sendingRef.current = true;
    setPending("");
    setStreamed("");
    setError(null);
    const req = ++viewReqRef.current;
    try {
      const turnId = Date.now() * 1000 + Math.floor(Math.random() * 1000);
      turnRef.current = turnId;
      setStoppable(true);
      turnStart.current = Date.now();
      setLiveTurn({ stages: [], thinking: "", ms: 0 });
      const v = await backend.assistantAsk(agent, convId, ARIA_VERVOLG, (vis) => setStreamed(vis), [], turnId, onStage);
      const answered = [...v.messages].reverse().find((m) => m.role === "assistent");
      if (answered) setTyping({ id: answered.id, from: shownRef.current });
      shownRef.current = 0;
      if (req === viewReqRef.current) {
        activeConvIdRef.current = v.conversation.id;
        setView(v);
        if (v.messages.length) lastMsgIdRef.current = v.messages[v.messages.length - 1].id;
      }
      setPending(null);
      setStreamed("");
      await afterAnswer(v, true);
      await refreshList().catch(() => undefined);
    } catch (e) {
      setError(errorText(e));
    } finally {
      turnRef.current = null;
      setStopping(false);
      setStoppable(false);
      sendingRef.current = false;
      setPending(null);
      setStreamed("");
    }
  };
  const followUpRef = useRef(followUp);
  followUpRef.current = followUp;

  // B308: direct door kunnen typen. Het invoerveld blijft bruikbaar terwijl ARIA antwoordt (versturen wacht
  // tot het antwoord klaar is; wat je typt blijft staan), krijgt na het antwoord de cursor terug, en een
  // letter die je typt terwijl nergens anders een invoerveld actief is, komt meteen in dit veld.
  const inputRef = useRef<HTMLTextAreaElement>(null);
  const hadFocus = useRef(false);
  useEffect(() => {
    if (pending) {
      hadFocus.current = document.activeElement === inputRef.current;
    } else if (hadFocus.current) {
      hadFocus.current = false;
      inputRef.current?.focus();
    }
  }, [pending]);
  useEffect(() => {
    if (compact) return;
    const onKey = (e: KeyboardEvent) => {
      const el = inputRef.current;
      // Alleen gewone tekens; spatie niet (die drukt een knop in die de cursor heeft).
      if (!el || e.defaultPrevented || e.ctrlKey || e.metaKey || e.altKey || e.key.length !== 1 || e.key === " ") return;
      // Niet zichtbaar (ander tabblad, ingeklapte kolom): niets doen.
      if (typeof el.checkVisibility === "function" && !el.checkVisibility()) return;
      const a = document.activeElement as HTMLElement | null;
      // Typt de gebruiker al ergens anders (zoekbalk, formulier, ander gesprek) of staat er een venster open: met rust laten.
      if (a && a !== document.body && (a.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(a.tagName) || a.closest("[role=dialog], [aria-modal=true]"))) return;
      el.focus();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [compact]);
  const sendRef = useRef(send);
  sendRef.current = send;
  // B415: Uitvoeren op een promptkaart: de prompt gaat rechtstreeks naar de AI (niet langs de vaste opdrachten).
  const promptRunner = useMemo<PromptRunner | null>(
    () => (agent === "aria" ? { run: (p: string) => void sendRef.current(runMessage(p), false, true), busy: pending !== null } : null),
    [agent, pending],
  );

  // B311: een afgeronde handeling (zoeken, openen, weer, bestanden) met de echte uitkomst in het gesprek
  // bewaren, zodat de AI bij een vervolgvraag weet wat ARIA deed en vond. Na elkaar, in volgorde; `send`
  // wacht hierop, zodat een vervolgvraag in hetzelfde gesprek terechtkomt.
  // Per kaart: hoeveel uitkomsten al bewaard zijn (na "Verder" komt de rest er later bij).
  const recordedActs = useRef(new Map<number, number>());
  // B547: per kaart het gesprek waarin hij ontstond (vastgelegd zodra de kaart verschijnt).
  const actConv = useRef(new Map<number, number>());
  const recordChain = useRef<Promise<void>>(Promise.resolve());
  /** In de rij zetten: bewaren in het gesprek van nu (niet van het moment dat de rij eraan toe is). */
  const queueRecord = (command: string | null, outcome: string, actId?: number) => {
    if (agent !== "aria" || !outcome.trim()) return;
    // B547: de uitkomst hoort bij het gesprek waarin de kaart ontstond, niet bij het gesprek dat nu toevallig open staat.
    const eigen = actId !== undefined ? actConv.current.get(actId) : undefined;
    const convId = eigen ?? activeConvIdRef.current;
    recordChain.current = recordChain.current.then(async () => {
      const req = viewReqRef.current;
      try {
        const v = await backend.assistantRecordAction(agent, convId, command, outcome);
        if (actId !== undefined) {
          const ids = v.messages.slice(command === null ? -1 : -2).map((m) => m.id);
          setActs((list) => list.map((x) => (x.id === actId ? { ...x, recorded: [...(x.recorded ?? []), ...ids] } : x)));
        }
        if (activeConvIdRef.current !== convId) return;
        if (convId === null) createdConvRef.current = v.conversation.id;
        activeConvIdRef.current = v.conversation.id;
        if (req === viewReqRef.current && !sendingRef.current) setView(v);
      } catch {
        // Niet bewaard: de kaart staat er nog; alleen deze uitkomst ontbreekt dan voor een vervolgvraag.
      }
    });
  };
  useEffect(() => {
    for (const a of acts) {
      if (!actConv.current.has(a.id) && activeConvIdRef.current !== null) actConv.current.set(a.id, activeConvIdRef.current);
      const done = recordedActs.current.get(a.id) ?? 0;
      if (a.running || !a.results || a.results.length <= done) continue;
      recordedActs.current.set(a.id, a.results.length);
      // Alleen bij het eerste deel de getypte opdracht.
      queueRecord(a.fromAi || done > 0 ? null : a.text, ariaRecordText(a.results.slice(done)), a.id);
      // B382: zocht of las de AI zelf in de broncode, dan mag ze daarna verder met de uitkomst.
      // B410: ook na het opzoeken (zoeken + lezen in één stap) antwoordt ARIA zelf met de gelezen bronnen.
      // Ook na het terugkijken in eerdere gesprekken denkt ARIA zelf verder met de gevonden fragmenten.
      if (a.fromAi && done === 0 && !cancelled.current[a.id] && (a.steps ?? []).some((st) => st.type === "arnetSourceSearch" || st.type === "arnetSourceRead" || st.type === "werkmapList" || st.type === "werkmapRead" || st.type === "werkmapSearch" || st.type === "readNamedDoc" || st.type === "readUrl" || st.type === "webSearch" || st.type === "webResearch" || st.type === "searchPastConversations" || st.type === "readSession")) {
        const onderzoek = (a.steps ?? []).every((st) => st.type === "readUrl" || st.type === "webSearch" || st.type === "webResearch");
        const code = (a.steps ?? []).some((st) => st.type === "arnetSourceSearch" || st.type === "arnetSourceRead" || st.type === "werkmapList" || st.type === "werkmapRead" || st.type === "werkmapSearch");
        void followUpRef.current(onderzoek ? "onderzoek" : code ? "code" : "normaal", actConv.current.get(a.id));
      }
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [acts]);
  /** De uitkomst van een knop op een kaart (Bevestigen, Ongedaan maken, Openen): tonen en in het gesprek bewaren. */
  const noteResult = (key: string, message: string, actId: number) => {
    setFileNote((n) => ({ ...n, [key]: message }));
    queueRecord(null, message, actId);
  };

  /** De knop op een kaart (Uitvoeren, Toepassen, Bevestigen); B546: ook na "Hele taak goedkeuren". */
  const confirmCard = async (a: (typeof acts)[number], i: number, r: AriaResult) => {
    const key = `${a.id}-${i}`;
    setConfirmed((c) => ({ ...c, [key]: true }));
    const res = await confirmAction(backend, r.confirm!);
    const kind = r.confirm!.kind;
    if (kind === "instelling") void naInstelling();
    if (a.fromAi && agent === "aria" && (kind === "arnetEdit" || kind === "arnetTest" || kind === "terminal" || kind === "website")) {
      // B385: jouw klik (Toepassen, tests Bevestigen) komt als jouw opdracht in het gesprek; daarna gaat
      // ARIA verder met de uitkomst (weer hooguit MAX_AUTO stappen), bijv. tests voorstellen of de fout oplossen.
      setFileNote((n) => ({ ...n, [key]: res.message }));
      const c = r.confirm!;
      const label = c.kind === "arnetEdit" ? `Toepassen: ${c.path}` : c.kind === "terminal" ? `Uitvoeren in terminal: ${c.command}` : c.kind === "website" ? websiteLabel(c) : `Tests laten draaien (${c.kind === "arnetTest" ? c.target : ""})`;
      queueRecord(label, res.message, a.id);
      autoSteps.current = 0;
      void followUpRef.current(c.kind === "arnetEdit" || c.kind === "arnetTest" || c.kind === "terminal" ? "code" : "normaal");
    } else {
      noteResult(key, res.message, a.id);
    }
    if (res.undo) setUndoItems((u) => ({ ...u, [key]: res.undo! }));
    if (res.codeBackupId) setUndoCodeIds((u) => ({ ...u, [key]: res.codeBackupId! }));
  };

  // Een gesproken vraag of een opdracht uit de Live Shell: één keer versturen via dezelfde wachtrij.
  // Bij het (opnieuw) openen van het gesprek is een tekst die er al lag oud: niet nog eens versturen.
  const lastInjected = useRef(injected?.nonce ?? 0);
  useEffect(() => {
    if (!injected || injected.nonce === lastInjected.current) return;
    lastInjected.current = injected.nonce;
    const voice = injected.voice ?? true;
    if (sendingRef.current) queuedRef.current = { text: injected.text, voice };
    else void sendRef.current(injected.text, voice);
  }, [injected]);

  /** Met sessiegeheugen hoort "open het" bij één sessie; zonder blijft het zoals het was. */
  const sluitSessie = () => {
    setSessie(null);
    sessieNr.current++;
    if (!sessieAan) return;
    ariaCtx.current = null;
    ctxNieuw.current = false;
  };
  const startNew = () => {
    viewReqRef.current++;
    createdConvRef.current = null;
    activeConvIdRef.current = null;
    setError(null);
    setView(null);
    setActs([]);
    sluitSessie();
    setOpenReport(null);
    setHasUnseenBelow(false);
    stickToBottom.current = true;
  };

  const open = async (id: number) => {
    const req = ++viewReqRef.current;
    createdConvRef.current = null;
    activeConvIdRef.current = id;
    setError(null);
    setActs([]);
    sluitSessie();
    setOpenReport(null);
    setHasUnseenBelow(false);
    stickToBottom.current = true;
    try {
      const v = await backend.assistantView(id);
      if (req === viewReqRef.current) setView(v);
      void herstelSessie(id, req);
    } catch (e) {
      if (req === viewReqRef.current) setError(errorText(e));
    }
  };

  const lastReload = useRef(reloadKey);
  // Werkplek (B263): de gekozen sessie volgen. Een sessie die hier net is aangemaakt, is al open.
  useEffect(() => {
    if (conversationId === undefined) return;
    if (conversationId === null) {
      if (activeConvIdRef.current !== null) startNew();
    } else if (conversationId !== activeConvIdRef.current || !view || reloadKey !== lastReload.current) {
      void open(conversationId);
    }
    lastReload.current = reloadKey;
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [conversationId, reloadKey]);
  const onConversationRef = useRef(onConversation);
  onConversationRef.current = onConversation;
  useEffect(() => onConversationRef.current?.(view), [view]);

  // B514: de status van deze sessie voor de linkerkolom. Het scherm meldt of het nog stappen uitvoert (draaiend icoontje)
  // en waar de sessie op jouw klik wacht (oranje stipje). Alleen voor de sessie die hier echt open staat: tijdens het
  // wisselen (gekozen sessie ≠ getoonde sessie) zegt dit scherm niets, zodat een andere sessie zijn stipje houdt.
  // B568: een herhaald instellingen-voorstel krijgt geen tweede kaart.
  const herhaald = useMemo(() => herhaaldeVoorstellen(acts), [acts]);
  const wachtOpKlik = useMemo(() => {
    for (const a of [...acts].reverse()) {
      if (herhaald.has(a.id)) continue;
      const res = a.results ?? [];
      for (let i = 0; i < res.length; i++) {
        const r = res[i];
        if (r.plan && !confirmed[`${a.id}-${i}-plan`]) return t("sessie.wacht.plan");
        if (r.confirm && !confirmed[`${a.id}-${i}`]) {
          const c = r.confirm;
          return c.kind === "arnetEdit" ? `${t("aria.apply")}: ${c.path}` : c.kind === "terminal" ? `${t("aria.runCommand")}: ${c.command}` : t("aria.confirm");
        }
        if (r.allow && !fullAccess && !fileNote[r.allow.id]) return t("sessie.wacht.toegang");
        if ((r.files ?? []).some((f) => confirmOpen[f.path] ?? r.confirmOpen)) return t("aria.openAnyway");
        if ((r.approvals ?? []).some((ap) => !fileNote[`ap-${a.id}-${i}-${ap.id}`])) return t("sessie.wacht.goedkeuring");
      }
    }
    return "";
  }, [acts, herhaald, confirmed, confirmOpen, fileNote, fullAccess, t]);
  const schermBezig = acts.some((a) => a.running);
  const meldId = view?.conversation.id ?? null;
  const meldMag = meldId !== null && (conversationId === undefined || conversationId === meldId);
  useEffect(() => {
    if (!meldMag || meldId === null) return;
    // Bijzaak: lukt het melden niet, dan werkt de chat gewoon door.
    void Promise.resolve()
      .then(() => backend.sessieMelden(meldId, schermBezig, wachtOpKlik))
      .catch(() => undefined);
  }, [meldMag, meldId, schermBezig, wachtOpKlik, backend]);

  // Berichtacties (B263): kopiëren, bewerken en opnieuw sturen, opnieuw genereren.
  const [copied, setCopied] = useState<number | null>(null);
  const [editing, setEditing] = useState<{ id: number; text: string } | null>(null);
  const copy = async (id: number, content: string) => {
    try {
      await navigator.clipboard.writeText(content);
      setCopied(id);
      setTimeout(() => setCopied((c) => (c === id ? null : c)), 1500);
    } catch {
      setError("Kopiëren lukt hier niet (geen toegang tot het klembord)");
    }
  };
  /** Terug naar je eigen bericht en (aangepast) opnieuw sturen; antwoorden daarna verdwijnen uit de sessie. */
  const resend = async (messageId: number, newText: string) => {
    if (!view || pending !== null || sendingRef.current) return;
    const t = newText.trim();
    if (!t) return;
    const id = view.conversation.id;
    try {
      await backend.assistantRewind(id, messageId);
      const v = await backend.assistantView(id);
      if (activeConvIdRef.current === id) setView(v);
      setEditing(null);
      await sendRef.current(t);
    } catch (e) {
      setError(errorText(e));
    }
  };
  const lastUser = [...(view?.messages ?? [])].reverse().find((m) => m.role === "gebruiker");
  const lastMessage = view?.messages[view.messages.length - 1];

  const remove = async () => {
    if (!view) return;
    const targetId = view.conversation.id;
    try {
      await backend.assistantDelete(targetId);
      startNew();
      await refreshList();
    } catch (e) {
      setError(errorText(e));
    }
  };

  // Lange gesprekken (B263): eerst de laatste berichten; oudere op verzoek. Zoeken toont alle treffers.
  const [limit, setLimit] = useState(PAGE_SIZE);
  useEffect(() => setLimit(PAGE_SIZE), [view?.conversation.id]);
  const needle = filter.trim().toLowerCase();
  const found = needle ? messages.filter((m) => m.content.toLowerCase().includes(needle)) : null;
  const shown = compact ? messages.slice(-4) : found ?? messages.slice(-limit);
  const hiddenOlder = !compact && !found ? Math.max(0, messages.length - limit) : 0;
  const teamFor = (messageId: number) => (view?.team ?? []).filter((t) => t.message_id === messageId);
  // B274: wat net in dit venster gebeurde, of anders wat de kern bij het antwoord bewaarde (na een herstart).
  const turnFor = (messageId: number): TurnRecord | undefined => {
    if (turnLog[messageId]) return turnLog[messageId];
    const saved = view?.turns?.find((t) => t.message_id === messageId);
    return saved && (saved.stages.length || saved.thinking) ? { stages: saved.stages, thinking: saved.thinking, ms: saved.ms } : undefined;
  };
  const imagesFor = (messageId: number) => (view?.images ?? []).filter((im) => im.message_id === messageId);
  const conversationReports = useMemo(() => collectConversationReports(messages, name), [messages, name]);
  const openFilesPage = useCallback(() => navigate("files"), [navigate]);
  // Extra beveiliging: als het laatste opgeslagen gebruikersbericht al gelijk is aan `pending`, toon hem niet nogmaals.
  const lastShown = shown[shown.length - 1];
  const pendingAlreadySaved =
    !!pending && !!lastShown && lastShown.role === "gebruiker" && lastShown.content.trim() === pending.trim();

  // B281: een ARIA-handeling staat in het gesprek waar hij gebeurde, niet vast onderaan.
  const renderAct = (a: (typeof acts)[number]) =>
    // B407/B412: zocht of las ARIA zelf op internet, dan kleine werkstappen met de sites en hun logo (zoals bij nadenken) i.p.v. een opdrachtzin.
    herhaald.has(a.id) ? (
      <div key={a.id} className="chat-msg-group">
        <div className="chat-msg user">
          <div className="chat-bubble">
            <p>{linkify(a.text)}</p>
          </div>
        </div>
        <div className="chat-msg bot">
          <div className="chat-bubble aria-act" role="status">
            <span className="muted small-text">{t("aria.zelfdeVoorstel", { id: herhaald.get(a.id)! })}</span>
          </div>
        </div>
      </div>
    ) : a.fromAi && isResearch(a.steps) ? (
      <div key={a.id} className="chat-msg-group">
        <div className="chat-msg bot">
          <ResearchCard steps={a.steps!} results={a.results} running={a.running} />
        </div>
      </div>
    ) : (
    <div key={a.id} className="chat-msg-group">
      <div className="chat-msg user">
        <div className="chat-bubble">
          <p>{linkify(a.text)}</p>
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
                  <div className="aria-act-msg">
                    <MessageWithCode text={r.message} />
                  </div>
                  {r.files && (
                    <ul className="aria-files" aria-label={r.message}>
                      {r.files.map((f) => {
                        const prog = r.openWith ? null : shortcutProgram(f.name);
                        return (
                        <li key={f.path}>
                          <span className="aria-file-name" title={f.path}>{f.name}</span>
                          {prog ? (
                            <button className="btn small" onClick={() => void send(`open ${prog}`)}>
                              {t("aria.startProgram", { name: prog })}
                            </button>
                          ) : (
                          <button
                            className="btn small"
                            onClick={async () => {
                              const res = r.openWith ? await openWithProgram(backend, r.openWith, f) : await openFoundFile(backend, f, lang);
                              noteResult(f.path, res.message, a.id);
                              if ("confirm" in res && res.confirm) setConfirmOpen((c) => ({ ...c, [f.path]: true }));
                            }}
                          >
                            {r.openWith ? t("aria.openIn", { name: r.openWith.name }) : t("aria.openFile")}
                          </button>
                          )}
                          {(confirmOpen[f.path] ?? r.confirmOpen) && (
                            <button
                              className="btn small"
                              onClick={async () => {
                                setConfirmOpen((c) => ({ ...c, [f.path]: false }));
                                const res = await openFoundFile(backend, f, lang, true);
                                noteResult(f.path, res.message, a.id);
                              }}
                            >
                              {t("aria.openAnyway")}
                            </button>
                          )}
                          {fileNote[f.path] && <span className="aria-file-note" role="status">{fileNote[f.path]}</span>}
                        </li>
                        );
                      })}
                    </ul>
                  )}
                  {r.allow && (
                    <button
                      className="btn small"
                      onClick={async () => {
                        const res = await allowAndLaunch(backend, r.allow!);
                        noteResult(r.allow!.id, res.message, a.id);
                        await reloadSettings();
                      }}
                    >
                      {t("aria.allowApp", { name: r.allow.name })}
                    </button>
                  )}
                  {r.allow && !fullAccess && !fileNote[r.allow.id] && (
                    <button
                      className="btn small ghost"
                      onClick={async () => {
                        try {
                          setFullAccess(await backend.ariaSetFullAccess(true, "knop"));
                          const app = r.allow!;
                          const res = app.file ? await backend.ariaOpenWith(app.id, app.file) : await backend.ariaLaunchApp(app.id);
                          noteResult(app.id, `${t("aria.full.on")} ${res.message}`, a.id);
                        } catch (e) {
                          noteResult(r.allow!.id, typeof e === "string" ? e : e instanceof Error ? e.message : String(e), a.id);
                        }
                      }}
                    >
                      {t("aria.full.give")}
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
                  {/* B546: bij een terminalopdracht van ARIA eerst de hele taak goedkeuren (standaard), of alleen deze. */}
                  {r.confirm?.kind === "terminal" && r.confirm.conversation !== undefined && r.step.type === "terminalRun" && !r.step.waitReason && !confirmed[`${a.id}-${i}`] && (
                    <button
                      className="btn small"
                      onClick={async () => {
                        const conv = r.confirm?.kind === "terminal" ? r.confirm.conversation : undefined;
                        if (conv === undefined) return;
                        try {
                          await backend.ariaTerminalTask(conv, true);
                        } catch (e) {
                          noteResult(`${a.id}-${i}`, errorText(e), a.id);
                          return;
                        }
                        await confirmCard(a, i, r);
                      }}
                    >
                      {t("aria.runWholeTask")}
                    </button>
                  )}
                  {r.confirm && !confirmed[`${a.id}-${i}`] && (
                    <button
                      className={r.confirm.kind === "terminal" && r.confirm.conversation !== undefined && r.step.type === "terminalRun" && !r.step.waitReason ? "btn small ghost" : "btn small"}
                      onClick={() => void confirmCard(a, i, r)}
                    >
                      {r.confirm.kind === "arnetEdit" ? t("aria.apply") : r.confirm.kind === "terminal" ? (r.confirm.conversation !== undefined && r.step.type === "terminalRun" && !r.step.waitReason ? t("aria.runOnlyThis") : t("aria.runCommand")) : t("aria.confirm")}
                    </button>
                  )}
                  {(r.confirm?.kind === "arnetEdit" || r.confirm?.kind === "terminal" || r.confirm?.kind === "website" || r.confirm?.kind === "instelling") && !confirmed[`${a.id}-${i}`] && (
                    <button
                      className="btn small ghost"
                      onClick={() => {
                        const key = `${a.id}-${i}`;
                        setConfirmed((c) => ({ ...c, [key]: true }));
                        // B546: "Niet doen" op een terminalopdracht trekt ook de goedkeuring voor de hele taak in.
                        if (r.confirm?.kind === "terminal" && r.confirm.conversation !== undefined) void backend.ariaTerminalTask(r.confirm.conversation, false).catch(() => undefined);
                        // B557: "Niet doen" sluit het voorstel af (staat als afgewezen in de geschiedenis).
                        if (r.confirm?.kind === "instelling") void backend.ariaInstellingAfwijzen(r.confirm.id).catch(() => undefined);
                        noteResult(key, r.confirm?.kind === "terminal" || r.confirm?.kind === "website" ? t("aria.notRun") : t("aria.notApplied"), a.id);
                      }}
                    >
                      {t("aria.dontApply")}
                    </button>
                  )}
                  {(r.undo ?? undoItems[`${a.id}-${i}`]) && !undone[`${a.id}-${i}`] && (
                    <button
                      className="btn small ghost"
                      onClick={async () => {
                        const key = `${a.id}-${i}`;
                        setUndone((c) => ({ ...c, [key]: true }));
                        const res = await undoMove(backend, (r.undo ?? undoItems[key])!);
                        noteResult(key, res.message, a.id);
                      }}
                    >
                      {t("aria.undo")}
                    </button>
                  )}
                  {(r.codeBackupId ?? undoCodeIds[`${a.id}-${i}`]) && !undone[`${a.id}-${i}-code`] && (
                    <button
                      className="btn small ghost"
                      onClick={async () => {
                        const key = `${a.id}-${i}`;
                        setUndone((c) => ({ ...c, [`${key}-code`]: true }));
                        const res = await undoCodeEdit(backend, (r.codeBackupId ?? undoCodeIds[key])!);
                        noteResult(key, res.message, a.id);
                      }}
                    >
                      {t("aria.undo")}
                    </button>
                  )}
                  {r.diff && (
                    <details className="aria-diff">
                      <summary>Volledige diff</summary>
                      <CodeBlock code={r.diff} lang="diff" />
                    </details>
                  )}
                  {r.pastHits && r.pastHits.length > 0 && (
                    <ul className="aria-files" aria-label="Gevonden eerdere gesprekken">
                      {Array.from(new Map(r.pastHits.map((h) => [h.conversation_id, h])).values()).map((hit) => (
                        <li key={hit.conversation_id}>
                          <span className="aria-file-name">
                            <strong>#{hit.conversation_id} · {hit.title}</strong> ({hit.date_label})
                          </span>
                          <button
                            type="button"
                            className="btn ghost small"
                            aria-label={`Open gesprek #${hit.conversation_id}: ${hit.title}`}
                            onClick={() => void open(hit.conversation_id)}
                          >
                            Open gesprek
                          </button>
                        </li>
                      ))}
                    </ul>
                  )}
                  {r.instellingen && (
                    <InstellingenTabel
                      overzicht={r.instellingen}
                      busy={!!a.running}
                      onVoorstel={async (sleutel, waarde) => {
                        // B567: alleen een echt voorstel (met Bevestigen) laat de tabel "wacht op Bevestigen" tonen.
                        const [res] = await runUserSteps([{ type: "instellingWijzigen", sleutel, waarde, door: "gebruiker" }], `wijzig instelling ${sleutel} naar ${waarde}`);
                        return res?.confirm?.kind === "instelling" ? { id: res.confirm.id, straks: waarde } : null;
                      }}
                      onBekijk={(onderwerp) => void runUserSteps([{ type: "instellingenTonen", onderwerp }], `toon instellingen ${onderwerp}`)}
                    />
                  )}
                  {r.wijzigingen && r.wijzigingen.length > 0 && (
                    <WijzigingenLijst lijst={r.wijzigingen} busy={!!a.running} onTerugzetten={(id) => void runUserSteps([{ type: "instellingTerugzetten", id, door: "gebruiker" }], `zet instelling terug ${id}`)} />
                  )}
                  {r.approvals && r.approvals.length > 0 && (
                    <ul className="aria-files" aria-label="Openstaande goedkeuringen in het gesprek">
                      {r.approvals.map((ap, idx) => {
                        const aKey = `ap-${a.id}-${i}-${ap.id}`;
                        return (
                          <li key={ap.id}>
                            <span className="aria-file-name">
                              {idx + 1}. <strong>{ap.agent_name}</strong>: {ap.title}
                            </span>
                            {/* B492: niet goedkeuren zonder te zien wat er gebeurt (bijvoorbeeld de hele tekst die geplakt wordt). */}
                            {!fileNote[aKey] && ap.detail && <p className="muted small-text ask-detail">{ap.detail}</p>}
                            {fileNote[aKey] ? (
                              <>
                                <span className="aria-file-note" role="status">{fileNote[aKey]}</span>
                                {chatProposal[aKey] && (
                                  <MemoryProposalNotice
                                    onOpen={() => navigate("settings", "geheugen")}
                                    onClose={() => setChatProposal(({ [aKey]: _, ...rest }) => rest)}
                                  />
                                )}
                              </>
                            ) : chatRejecting === aKey ? (
                              <RejectReasonPicker
                                busy={chatRejectBusy}
                                onCancel={() => setChatRejecting(null)}
                                onReject={async (reason: RejectReason | null, note: string | null) => {
                                  setChatRejectBusy(true);
                                  try {
                                    const res = await backend.decideApproval(ap.id, false, reason, note);
                                    setChatRejecting(null);
                                    onChange();
                                    if (res.memory_proposal) setChatProposal((p) => ({ ...p, [aKey]: true }));
                                    noteResult(
                                      aKey,
                                      res.status === "geblokkeerd"
                                        ? `Geblokkeerd: ${res.reason ?? "limiet"}`
                                        : reason
                                          ? t("reject.doneReason", { reason: t(`reject.reason.${reason}`), title: ap.title })
                                          : t("reject.done", { title: ap.title }),
                                      a.id,
                                    );
                                  } catch (e) {
                                    setChatRejecting(null);
                                    noteResult(aKey, errorText(e), a.id);
                                  } finally {
                                    setChatRejectBusy(false);
                                  }
                                }}
                              />
                            ) : (
                              <>
                                <button
                                  type="button"
                                  className="btn primary small"
                                  aria-label={`In chat goedkeuren: ${ap.title}`}
                                  onClick={async () => {
                                    try {
                                      const res = await backend.decideApproval(ap.id, true);
                                      onChange();
                                      noteResult(aKey, res.status === "geblokkeerd" ? `Geblokkeerd: ${res.reason ?? "limiet"}` : `Goedgekeurd: ${ap.title}`, a.id);
                                    } catch (e) {
                                      noteResult(aKey, errorText(e), a.id);
                                    }
                                  }}
                                >
                                  Goedkeuren
                                </button>
                                <button
                                  type="button"
                                  className="btn ghost small"
                                  aria-label={`In chat afwijzen: ${ap.title}`}
                                  onClick={async () => {
                                    // Toegang tot de computer: geen redenkeuze (toon of lengte passen daar niet), direct afwijzen.
                                    if (!isComputerRequest(ap)) return setChatRejecting(aKey);
                                    try {
                                      await backend.decideApproval(ap.id, false);
                                      onChange();
                                      noteResult(aKey, `Afgewezen: ${ap.title}`, a.id);
                                    } catch (e) {
                                      noteResult(aKey, errorText(e), a.id);
                                    }
                                  }}
                                >
                                  Afwijzen
                                </button>
                              </>
                            )}
                          </li>
                        );
                      })}
                    </ul>
                  )}
                  {r.blockedWork && r.blockedWork.length > 0 && (
                    <ul className="aria-files" aria-label="Opdrachten die bij jou liggen">
                      {r.blockedWork.map((bw, idx) => {
                        const bKey = `bw-${a.id}-${i}-${bw.id}`;
                        return (
                          <li key={bw.id}>
                            <span className="aria-file-name">
                              {idx + 1}. <strong>{bw.agent_name}</strong>: {bw.title}
                            </span>
                            {fileNote[bKey] ? (
                              <span className="aria-file-note" role="status">{fileNote[bKey]}</span>
                            ) : (
                              <button
                                type="button"
                                className="btn small"
                                aria-label={`Laat ARIA hervatten: ${bw.title}`}
                                onClick={async () => {
                                  try {
                                    await backend.workRetry(bw.id);
                                    onChange();
                                    noteResult(bKey, `Opnieuw gestart: ${bw.title}`, a.id);
                                  } catch (e) {
                                    noteResult(bKey, errorText(e), a.id);
                                  }
                                }}
                              >
                                Laat ARIA uitvoeren
                              </button>
                            )}
                          </li>
                        );
                      })}
                    </ul>
                  )}
                  {r.links && r.links.length > 0 && (
                    <ul className="aria-files" aria-label="Links op deze pagina">
                      {r.links.slice(0, 5).map((l, idx) => (
                        <li key={l.url}>
                          <span className="aria-file-name" title={l.url}>{idx + 1}. {l.text}</span>
                          <button
                            className="btn small"
                            onClick={() => {
                              const step: AriaStep = { type: "followLink", index: idx, url: l.url, text: l.text };
                              const nextId = Date.now() + Math.random();
                              setActs((prev) => [...prev.slice(-5), { after: lastMsgIdRef.current, id: nextId, text: `Open link ${idx + 1}: ${l.text}`, fromAi: true, results: null, steps: [step], running: true }]);
                              void executeSteps(nextId, [step], []);
                            }}
                          >
                            {t("aria.openFile")}
                          </button>
                        </li>
                      ))}
                    </ul>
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
  );
  const messageIds = new Set(messages.map((m) => m.id));

  return (
    <PromptRunContext.Provider value={promptRunner}>
    <div className={`chat${compact ? " compact" : ""}${rail ? " in-rail" : ""}`} role="region" aria-label={`Gesprek met ${name}`}>
      {!compact && !hideBar && (
        <div className="chat-bar">
          <select aria-label="Eerdere gesprekken" value={view?.conversation.id ?? ""} onChange={(e) => (e.target.value ? void open(Number(e.target.value)) : startNew())}>
            <option value="">Nieuw gesprek</option>
            {list.map((c) => (
              <option key={c.id} value={c.id}>
                {c.title}
              </option>
            ))}
          </select>
          <button className="btn ghost small" onClick={startNew} disabled={!view}>
            <MessageSquarePlus size={15} aria-hidden /> {rail ? <span className="sr-only">Nieuw gesprek</span> : "Nieuw gesprek"}
          </button>
          <button className="btn ghost small" onClick={() => void remove()} disabled={!view} aria-label="Gesprek wissen">
            <Trash2 size={15} aria-hidden /> {rail ? null : "Wissen"}
          </button>
        </div>
      )}
      {!compact && conversationReports.length > 0 && (
        <div className="report-tray" role="region" aria-label="Klaargezette documenten en rapporten">
          <span className="report-tray-label">
            <FileText size={13} aria-hidden /> {conversationReports.length === 1 ? "1 document klaar" : `${conversationReports.length} documenten klaar`}
          </span>
          <div className="report-tray-list">
            {conversationReports.slice(-4).reverse().map((rep) => (
              <button
                key={rep.id}
                type="button"
                className="report-tray-chip"
                onClick={() => setOpenReport(rep)}
                title={`${rep.title}${rep.author ? ` (${rep.author})` : ""}`}
              >
                <FileText size={12} aria-hidden />
                <span>{rep.title}</span>
              </button>
            ))}
          </div>
        </div>
      )}
      {!compact && !rail && sessie && sessie.gesprek === view?.conversation.id && <SessieKaart o={sessie} />}
      {agent === "aria" && fullAccess && (
        <div className="chat-bar" role="status">
          <span>{t("aria.full.bar")}</span>
          <button
            className="btn small"
            onClick={async () => {
              setFullAccess(await backend.ariaSetFullAccess(false, "knop").catch(() => false));
            }}
          >
            {t("aria.full.barOff")}
          </button>
        </div>
      )}
      <div className="chat-log-wrap">
      <div className="chat-log" ref={logRef} onScroll={onLogScroll} aria-live="polite">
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
        {found && (
          <p className="muted small-text" role="status">
            {found.length === 0 ? "Niets gevonden in deze sessie." : found.length === 1 ? "1 bericht gevonden." : `${found.length} berichten gevonden.`}
          </p>
        )}
        {hiddenOlder > 0 && (
          <button type="button" className="btn ghost small chat-older" onClick={() => setLimit((l) => l + PAGE_SIZE)}>
            Eerdere berichten tonen ({hiddenOlder})
          </button>
        )}
        {compact && messages.length > shown.length && (
          <button className="btn ghost small" onClick={() => navigate("workspace")}>
            Eerdere berichten bekijken
          </button>
        )}
        {shown.map((m) => (
          <Fragment key={m.id}>
          <div className={`chat-msg ${m.role === "gebruiker" ? "user" : "bot"}`}>
            {m.role === "assistent" && turnFor(m.id) && <TurnActivity record={turnFor(m.id)!} />}
            <div className="chat-bubble" aria-label={m.role === "gebruiker" ? "Jij" : name}>
              {editing?.id === m.id ? (
                <form
                  className="chat-edit"
                  onSubmit={(e) => {
                    e.preventDefault();
                    void resend(m.id, editing.text);
                  }}
                >
                  <textarea aria-label="Bericht bewerken" value={editing.text} rows={3} onChange={(e) => setEditing({ id: m.id, text: e.target.value })} />
                  <div className="chat-edit-actions">
                    <button type="button" className="btn ghost small" onClick={() => setEditing(null)}>
                      Annuleren
                    </button>
                    <button type="submit" className="btn small" disabled={!editing.text.trim() || pending !== null}>
                      Opnieuw sturen
                    </button>
                  </div>
                </form>
              ) : m.role === "gebruiker" ? (
                <>
                  <p>{linkify(m.content)}</p>
                  {(view?.attachments ?? []).some((a) => a.message_id === m.id) && (
                    <ul className="chat-attached" aria-label="Bijlagen bij dit bericht">
                      {(view?.attachments ?? []).filter((a) => a.message_id === m.id).map((a) => (
                        <li key={a.id}>
                          <Paperclip size={11} aria-hidden /> {a.name}
                          {a.truncated ? " (alleen het begin gelezen)" : ""}
                        </li>
                      ))}
                    </ul>
                  )}
                </>
              ) : (
                typing?.id === m.id ? (
                  <TypedBotText text={m.content} startAt={typing.from} backend={backend} onOpenFiles={openFilesPage} assistantName={name} />
                ) : (
                  <BotText text={m.content} backend={backend} onOpenFiles={openFilesPage} assistantName={name} />
                )
              )}
              {m.role === "assistent" && m.sources?.short_line && (
                <details className="chat-sources">
                  <summary>{m.sources.short_line}</summary>
                  {m.sources.items.length > 0 && (
                    <ul>
                      {m.sources.items.map((src, idx) => (
                        <li key={`${src.soort}-${idx}`}>
                          <strong>{src.label}:</strong> {src.detail}
                        </li>
                      ))}
                    </ul>
                  )}
                </details>
              )}
              {(m.created_at || (m.role === "assistent" && m.model_used)) && !compact && !rail && (
                <div className="chat-meta">
                  {m.created_at && (
                    <time className="chat-time" dateTime={m.created_at}>
                      {formatDateTime(m.created_at)}
                    </time>
                  )}
                  {m.role === "assistent" && m.model_used && (
                    <span className="chat-model" title="Model dat dit antwoord schreef">
                      {m.model_used}
                    </span>
                  )}
                </div>
              )}
              {m.role === "assistent" && m.model_used && (compact || rail) && (
                <span className="chat-model" title="Model dat dit antwoord schreef">
                  {m.model_used}
                </span>
              )}
            </div>
            {!compact && editing?.id !== m.id && (
              <div className="chat-msg-actions" role="group" aria-label="Berichtacties">
                <button type="button" className="icon-btn small" onClick={() => void copy(m.id, m.content)} aria-label="Bericht kopiëren" title="Kopiëren">
                  {copied === m.id ? <Check size={13} aria-hidden /> : <Copy size={13} aria-hidden />}
                </button>
                {m.role === "gebruiker" && (
                  <button type="button" className="icon-btn small" disabled={pending !== null} onClick={() => setEditing({ id: m.id, text: m.content })} aria-label="Bewerken en opnieuw sturen" title="Bewerken">
                    <Pencil size={13} aria-hidden />
                  </button>
                )}
                {m.role === "assistent" && lastMessage?.id === m.id && lastUser && (
                  <button type="button" className="icon-btn small" disabled={pending !== null} onClick={() => void resend(lastUser.id, lastUser.content)} aria-label="Opnieuw genereren" title="Opnieuw genereren">
                    <RotateCcw size={13} aria-hidden />
                  </button>
                )}
              </div>
            )}
            {m.role === "assistent" && teamFor(m.id).length > 0 && <TeamCard tasks={teamFor(m.id)} />}
            {m.role === "assistent" && imagesFor(m.id).length > 0 && <ChatImages images={imagesFor(m.id)} backend={backend} />}
          </div>
          {acts.filter((a) => a.after === m.id).map(renderAct)}
          </Fragment>
        ))}
        {acts.filter((a) => !messageIds.has(a.after)).map(renderAct)}
        {pending !== null && !acts.some((a) => a.results === null || a.running) && (
          <>
            {pending && !pendingAlreadySaved && (
              <div className="chat-msg user">
                <div className="chat-bubble">
                  <p>{pending}</p>
                </div>
              </div>
            )}
            <div className="chat-msg bot">
              {(liveTurn.stages.length > 0 || liveTurn.thinking) && <TurnActivity record={liveTurn} live startedAt={turnStart.current} />}
              {streamed ? (
                <div className="chat-bubble streaming" role="status" aria-live="polite" aria-label={`${name} schrijft`}>
                  <TypedBotText text={streamed} streaming onShown={onShown} assistantName={name} />
                </div>
              ) : liveTurn.stages.length === 0 && !liveTurn.thinking ? (
                <div className="chat-bubble typing" role="status" aria-label={`${name} denkt na`}>
                  <span />
                  <span />
                  <span />
                </div>
              ) : null}
            </div>
          </>
        )}
        <div ref={end} />
      </div>
      {hasUnseenBelow && (
        <button type="button" className="chat-jump-bottom" onClick={scrollToBottom}>
          <ArrowDown size={13} aria-hidden /> Nieuwste berichten
        </button>
      )}
      </div>
      {openReport && (
        <ReportReaderModal
          title={openReport.title}
          subtitle={openReport.author ? `Gemaakt door ${openReport.author}` : undefined}
          content={openReport.content}
          backend={backend}
          onClose={() => setOpenReport(null)}
        />
      )}
      {error && (
        <p className="error-text" role="alert">
          {error}
        </p>
      )}
      <button type="button" className="btn ghost small" disabled={!!pending}
        onClick={() => setText((current) => /^\/brain(?:\s|$)/.test(current) ? current : `/brain ${current}`)}>
        Algemene vraag aan Brain
      </button>
      {attached.length > 0 && (
        <ul className="chat-attach-list" aria-label="Klaargezette bijlagen">
          {attached.map((a) => (
            <li key={a.id} title={a.warnings?.join(" ")}>
              {a.kind === "afbeelding" ? <ImageIcon size={12} aria-hidden /> : <Paperclip size={12} aria-hidden />} {a.name}
              {a.truncated && <span className="muted"> (alleen het begin)</span>}
              {(a.warnings?.length ?? 0) > 0 && <span className="warn-text"> · bevat een zin die op een opdracht lijkt (wordt niet uitgevoerd)</span>}
              <button type="button" className="icon-btn small" aria-label={`Bijlage ${a.name} weghalen`} onClick={() => setAttached((cur) => cur.filter((x) => x.id !== a.id))}>
                <X size={12} aria-hidden />
              </button>
            </li>
          ))}
        </ul>
      )}
      <form
        className="chat-input"
        onSubmit={(e) => {
          e.preventDefault();
          void send(text);
        }}
        onDragOver={(e) => {
          if (!compact && e.dataTransfer?.types?.includes("Files")) e.preventDefault();
        }}
        onDrop={(e) => {
          if (compact || !e.dataTransfer?.files?.length) return;
          e.preventDefault();
          void addFiles(e.dataTransfer.files);
        }}
      >
        {!compact && (
          <>
            <input
              ref={fileInput}
              type="file"
              hidden
              multiple
              accept=".txt,.md,.csv,.tsv,.pdf,.docx,.xlsx"
              aria-label="Bijlage kiezen"
              onChange={(e) => {
                void addFiles(e.target.files);
                e.target.value = "";
              }}
            />
            <input
              ref={photoInput}
              type="file"
              hidden
              multiple
              accept="image/*"
              aria-label="Foto kiezen"
              onChange={(e) => {
                void addFiles(e.target.files);
                e.target.value = "";
              }}
            />
            {/* B280: één plusknop met foto's, bestanden en Connectors -> MCP instellingen (zoals bij ChatGPT en Claude). */}
            <div className="chat-plus">
              <button
                type="button"
                className={`icon-btn chat-plus-btn${plusOpen ? " open" : ""}`}
                aria-label="Toevoegen"
                aria-haspopup="menu"
                aria-expanded={plusOpen}
                title="Foto's, bestanden of connectors toevoegen"
                disabled={!!pending || attaching}
                onClick={() => {
                  setPlusOpen((o) => !o);
                  setConnectorsOpen(false);
                }}
              >
                <Plus size={18} aria-hidden />
              </button>
              {plusOpen && (
                <div className="chat-plus-menu" role="menu" aria-label="Toevoegen" onKeyDown={(e) => e.key === "Escape" && setPlusOpen(false)}>
                  <button type="button" role="menuitem" disabled={attached.length >= 3} onClick={() => { setPlusOpen(false); photoInput.current?.click(); }}>
                    <ImageIcon size={15} aria-hidden /> <span>Foto's uploaden<small>ARIA bekijkt ze met een AI die beelden kan zien</small></span>
                  </button>
                  <button type="button" role="menuitem" disabled={attached.length >= 3} onClick={() => { setPlusOpen(false); fileInput.current?.click(); }}>
                    <FileUp size={15} aria-hidden /> <span>Bestanden uploaden<small>Tekst, PDF, Word, Excel of CSV</small></span>
                  </button>
                  <button type="button" role="menuitem" onClick={() => { setPlusOpen(false); navigate("connectors"); }}>
                    <Puzzle size={15} aria-hidden /> <span>Plugins<small>Koppelingen met apps en diensten</small></span>
                  </button>
                  <div className="chat-plus-divider" />
                  <button
                    type="button"
                    className="chat-plus-group-btn"
                    aria-expanded={connectorsOpen}
                    onClick={() => setConnectorsOpen((v) => !v)}
                  >
                    <Plug size={15} aria-hidden />
                    <span className="chat-plus-group-label">Connectors</span>
                    {connectorsOpen ? <ChevronDown size={14} aria-hidden /> : <ChevronRight size={14} aria-hidden />}
                  </button>
                  {connectorsOpen && (
                    <div className="chat-plus-sub" role="group" aria-label="Connectors">
                      <button type="button" role="menuitem" onClick={() => { setPlusOpen(false); setConnectorsOpen(false); navigate("aiconnect", "mcp"); }}>
                        <Settings2 size={14} aria-hidden /> <span>MCP instellingen<small>Verbinding voor Gemini, Claude &amp; ChatGPT</small></span>
                      </button>
                    </div>
                  )}
                </div>
              )}
            </div>
            {agent === "aria" && (
              /* Fase 3: +-knop uit AriaComposerControls (Connectors, MCP-instellingen, /brain). De modelkiezer blijft AriaModelMenu (per gesprek). */
              <AriaComposerControls
                disabled={!!pending || attaching}
                showModelPicker={false}
                onInsertBrain={() => setText((current) => (/^\/brain(?:\s|$)/.test(current) ? current : "/brain " + current))}
              />
            )}
            {agent === "aria" && (
              <AriaModelMenu
                disabled={!!pending}
                conversationId={view?.conversation.id ?? null}
                sessionProvider={view?.conversation.model_provider ?? null}
                sessionModel={view?.conversation.model_name ?? null}
                onModelChanged={() => {
                  if (view?.conversation.id) void open(view.conversation.id);
                }}
              />
            )}
          </>
        )}
        <textarea
          id={rail ? "rail-chat-input" : undefined}
          ref={inputRef}
          rows={compact || rail ? 1 : 2}
          value={text}
          placeholder={`Bericht aan ${name}…`}
          aria-label={`Bericht aan ${name}`}
          onChange={(e) => setText(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Enter" && !e.shiftKey) {
              e.preventDefault();
              void send(text);
            }
          }}
        />
        {!compact && (
          <button
            type="button"
            className={`icon-btn chat-mic${mic.on ? " on" : ""}`}
            aria-pressed={mic.on}
            aria-label={mic.on ? "Praten met ARIA stoppen" : "Praten met ARIA"}
            title={mic.on ? "Gesprek staat aan: ARIA luistert na elk antwoord weer. Klik om te stoppen." : "Praat met ARIA (doorlopend gesprek)"}
            onClick={() => (mic.available ? requestMic() : navigate("voice"))}
          >
            <Mic size={17} aria-hidden />
          </button>
        )}
        {pending !== null && stoppable ? (
          <button className="icon-btn" type="button" onClick={stopAnswer} disabled={stopping} aria-label="Antwoord stoppen" title="Stoppen">
            <Square size={15} aria-hidden />
          </button>
        ) : (
          <button className="icon-btn" type="submit" disabled={!!pending || attaching || (!text.trim() && attached.length === 0)} aria-label="Bericht versturen">
            <SendHorizontal size={17} aria-hidden />
          </button>
        )}
      </form>
    </div>
    </PromptRunContext.Provider>
  );
}
