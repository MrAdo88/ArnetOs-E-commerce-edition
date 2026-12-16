import { useCallback, useEffect, useState } from "react";
import { ArrowRight, AudioLines, Bell, Bot, ChevronDown, ClipboardCheck, Image, Layers, Mic, Palette, PanelRightClose, Settings, Users, Video, X } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { usePolled } from "../lib/hooks";
import { aiProvider } from "../lib/rules";
import { formatCents, formatDateTime } from "../lib/format";
import type { Agent, Approval, RejectReason, WorkItem } from "../lib/types";
import { useT } from "../i18n";
import { MemoryProposalNotice, RejectReasonPicker } from "./RejectReasonPicker";
import { AgentAvatar, agentState, currentWork, workProgress, type AgentState } from "./AgentAvatar";
import { Chat } from "./Chat";
import { VoicePanel } from "./VoicePanel";
import { AriaOutput } from "./AriaOutput";
import { ariaWorkState } from "../lib/agentState";
import { ARIA_STAGE_SLOT } from "./AriaAvatar";
import { currentTurn, say as speechSay } from "../lib/ariaSpeech";
import { splitSentences } from "../lib/sentences";
import { DevActivity } from "./DevActivity";
import { AriaFace } from "./Assistant";
import { Segmented } from "./ProfileMenu";
import { useAiStatus } from "../pages/Dashboard";
import { NeuralWeb, useNeuralSources } from "./NeuralWeb";

const ACTIVE: WorkItem["state"][] = ["QUEUED", "RUNNING", "VERIFYING"];
const READ_KEY = "arnet.rail.gelezen";

/** Wanneer de gebruiker het gesprek met een agent voor het laatst opende (alleen in deze browser). */
function readMarks(): Record<string, string> {
  try {
    return JSON.parse(localStorage.getItem(READ_KEY) ?? "{}") as Record<string, string>;
  } catch {
    return {};
  }
}
function markRead(agentId: string) {
  try {
    localStorage.setItem(READ_KEY, JSON.stringify({ ...readMarks(), [agentId]: new Date().toISOString() }));
  } catch {
    /* geen opslag: dan blijft de teller staan tot de goedkeuring of het werk verandert */
  }
}

/** Nieuw voor de gebruiker: wachtende goedkeuringen en werk dat klaar is sinds hij het gesprek opende. */
export function unreadFor(agentId: string, work: WorkItem[], approvals: Approval[], marks: Record<string, string>): number {
  const since = marks[agentId] ?? "";
  const waiting = approvals.filter((a) => a.agent_id === agentId && a.status === "wacht").length;
  const done = work.filter((w) => w.agent_id === agentId && w.parent_id === null && w.state === "COMPLETED" && w.updated_at > since).length;
  return waiting + (since ? done : 0);
}

function summary(state: AgentState, cur: WorkItem | null): string {
  if (state === "gepauzeerd") return "Gepauzeerd (noodstop)";
  if (state === "wacht") return cur?.state === "APPROVAL_REQUIRED" ? `Wacht op jouw akkoord · ${cur.title}` : "Wacht op jouw akkoord";
  if (state === "letop") return cur?.state === "BLOCKED" ? `Heeft iets van jou nodig · ${cur.title}` : "Let op";
  if (state === "bezig") return cur ? `Bezig · ${cur.title}` : "Bezig";
  if (state === "voltooid") return cur ? `Klaar · ${cur.title}` : "Klaar";
  return cur?.state === "COMPLETED" ? `Klaar · ${cur.title}` : "Rust";
}

/** Status in één woord met kleur (tekst + kleur, nooit alleen kleur). */
const PILL: Record<AgentState, [string, string]> = {
  bezig: ["Werkt", "werkt"],
  wacht: ["Wacht", "wacht"],
  letop: ["Let op", "letop"],
  rust: ["Actief", "actief"],
  gepauzeerd: ["Gepauzeerd", "uit"],
  voltooid: ["Klaar", "actief"],
};

type Tab = "aria" | "agents" | "team" | "meldingen";

/** Kosten eerlijk: lokaal = gratis, eigen sleutel = betaald per gebruik. */
function ModelsPopover({ onClose }: { onClose: () => void }) {
  const { settings, navigate } = useApp();
  const ai = useAiStatus();
  const p = settings ? aiProvider(settings.ai_provider) : undefined;
  const local = settings?.ai_provider === "ollama";
  return (
    <div className="rail-pop" role="dialog" aria-label="Modellen">
      <b>AI van je team</b>
      <p>
        {p?.label ?? (settings?.ai_provider || "Nog niet gekozen")}
        {settings?.ai_model ? ` · ${settings.ai_model}` : ""}
      </p>
      <p className={local ? "ok-text" : "warn-text"}>
        {!settings?.ai_provider ? "Nog geen AI gekozen." : local ? "Lokaal op deze computer: gratis, geen kosten per vraag." : "Eigen API-sleutel: elke vraag kan geld kosten bij de aanbieder. Grenzen stel je in bij AI Connect."}
      </p>
      <p className="small-text">Beschikbaar: {ai.aiReady === null ? "controleren…" : ai.aiReady ? "ja" : "nee, kies of start je AI bij AI kiezen"}</p>
      <p className="small-text muted">ARNET schakelt nooit stil over naar een betaalde AI.</p>
      <div className="row">
        <button
          className="btn primary small"
          onClick={() => {
            onClose();
            navigate("aiconnect");
          }}
        >
          AI kiezen openen
        </button>
        <button className="btn ghost small" onClick={onClose}>
          Sluiten
        </button>
      </div>
    </div>
  );
}

function LookPopover({ onClose }: { onClose: () => void }) {
  const { weergave, setWeergave, navigate } = useApp();
  return (
    <div className="rail-pop" role="dialog" aria-label="Uiterlijk">
      <Segmented label="Midden" value={weergave.theme === "licht" ? "licht" : "donker"} options={[["donker", "Donker"], ["licht", "Licht"]]} onChange={(theme) => setWeergave({ theme })} />
      <Segmented label="Beweging" value={weergave.motion ? "aan" : "uit"} options={[["aan", "Aan"], ["uit", "Uit"]]} onChange={(v) => setWeergave({ motion: v === "aan" })} />
      <div className="row">
        <button
          className="btn ghost small"
          onClick={() => {
            onClose();
            navigate("settings", "weergave");
          }}
        >
          Meer weergave
        </button>
        <button className="btn ghost small" onClick={onClose}>
          Sluiten
        </button>
      </div>
    </div>
  );
}

/**
 * Aanvragen voor computertoegang in het gesprek (B264): vraagt een agent toegang tot een map, of wil hij
 * een bestand wijzigen of een programma draaien, dan staat de vraag hier, met wat het betekent, en beslist
 * de gebruiker met één tik. Niets gebeurt vóór die tik; afwijzen laat alles zoals het was.
 */
export function isComputerRequest(a: Approval): boolean {
  if (a.status !== "wacht") return false;
  // B272: ook meekijken naar een venster en bedienen met muis en toetsenbord horen in het gesprek.
  // B305: ook een programma openen en een website openen in de browser.
  return (
    a.title.startsWith("Toegang tot map ") ||
    a.title.startsWith("Meekijken naar het venster van ") ||
    a.title.includes(" bedienen met muis en toetsenbord (") ||
    a.title.startsWith("Programma openen: ") ||
    a.title.startsWith("Website openen in ") ||
    / computer\.[a-z]+ /.test(a.detail)
  );
}

function AccessRequests({ approvals, onDecided }: { approvals: Approval[]; onDecided: () => void }) {
  const { backend, navigate } = useApp();
  const [busy, setBusy] = useState<number | null>(null);
  const [note, setNote] = useState<{ ok: boolean; text: string } | null>(null);
  const asks = approvals.filter(isComputerRequest);
  const decide = async (a: Approval, approve: boolean) => {
    setBusy(a.id);
    setNote(null);
    try {
      await backend.decideApproval(a.id, approve);
      setNote({ ok: true, text: approve ? `Goedgekeurd: ${a.title}` : `Afgewezen: ${a.title}. Er is niets veranderd.` });
      onDecided();
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    } finally {
      setBusy(null);
    }
  };
  if (asks.length === 0 && !note) return null;
  return (
    <div role="region" aria-label="Toestemming voor je computer">
      {asks.map((a) => (
        <div key={a.id} className="access-ask">
          <p>
            <b>{a.agent_name} vraagt je toestemming</b>
          </p>
          <p>{a.title}</p>
          <p className="muted small-text ask-detail">{a.detail}</p>
          <div className="row">
            <button className="btn primary small" disabled={busy !== null} onClick={() => void decide(a, true)} aria-label={`Goedkeuren: ${a.title}`}>
              Goedkeuren
            </button>
            <button className="btn ghost small" disabled={busy !== null} onClick={() => void decide(a, false)} aria-label={`Afwijzen: ${a.title}`}>
              Afwijzen
            </button>
            <button className="cw-more" onClick={() => navigate("approvals")}>
              Alle goedkeuringen
            </button>
          </div>
        </div>
      ))}
      {note && (
        <p role="status" className={note.ok ? "ok-text small-text" : "error-text small-text"}>
          {note.text}
        </p>
      )}
    </div>
  );
}

/** Hoeveel goedkeuringen de melding in de balk tegelijk toont; de rest staat op de pagina Goedkeuringen. */
const WAIT_SHOWN = 3;
const HIDDEN_KEY = "arnet.rail.verborgen";

/**
 * B307: meldingen die de gebruiker in de rechterkolom heeft gesloten (alleen in deze app op deze computer).
 * Sluiten beslist niets: een goedkeuring blijft open op de pagina Goedkeuringen, stilstaand werk blijft bij
 * Opdrachten. De sleutel bevat het tijdstip van de laatste wijziging, zodat dezelfde opdracht weer verschijnt
 * als die later opnieuw op jou wacht.
 */
function hiddenKeys(): string[] {
  try {
    return JSON.parse(localStorage.getItem(HIDDEN_KEY) ?? "[]") as string[];
  } catch {
    return [];
  }
}
const approvalKey = (a: Approval) => `a${a.id}`;
const workKey = (w: WorkItem) => `w${w.id}@${w.updated_at}`;

/**
 * "Wacht op jou" (B296): een melding boven in de rechterkolom zodra een agent een goedkeuring vraagt of werk
 * stilstaat tot de gebruiker zelf iets doet. Kiezen kan hier meteen (zelfde regels als de pagina Goedkeuringen:
 * de kern bewaakt de limieten). De melding verdwijnt vanzelf zodra er niets meer openstaat, en elke melding
 * kan de gebruiker zelf sluiten (B307); dan verschijnt alleen nog wat daarna nieuw op hem wacht.
 * Toestemming voor de computer staat in het eigen kaartje erboven (B264) en wordt hier niet herhaald.
 */
function WaitingForYou({ approvals, onDecided }: { approvals: Approval[]; onDecided: () => void }) {
  const { backend, navigate, stop, onChange } = useApp();
  const todo = usePolled(useCallback(() => backend.workNeedsUser(), [backend]), 5000);
  const [busy, setBusy] = useState<number | null>(null);
  const [note, setNote] = useState<{ ok: boolean; text: string } | null>(null);
  const { t } = useT();
  // ARIA leert van afwijzen (B444, fase C): voor welke goedkeuring de keuze van een reden open staat, en of de
  // afwijzing een geheugenvoorstel opleverde (melding met knop naar Geheugen).
  const [rejecting, setRejecting] = useState<number | null>(null);
  const [proposal, setProposal] = useState(false);
  const [hidden, setHidden] = useState<string[]>(hiddenKeys);
  const hide = (keys: string[]) => {
    const next = [...new Set([...hidden, ...keys])].slice(-200);
    setHidden(next);
    try {
      localStorage.setItem(HIDDEN_KEY, JSON.stringify(next));
    } catch {
      /* geen opslag: dan verdwijnt de melding alleen tot de app opnieuw start */
    }
  };
  const allAsks = approvals.filter((a) => a.status === "wacht" && !isComputerRequest(a));
  // Alleen wat de gebruiker nog niet gesloten heeft; de teller en de pagina Goedkeuringen tellen alles.
  const asks = allAsks.filter((a) => !hidden.includes(approvalKey(a)));
  const acts = (todo.data ?? []).filter((w) => !hidden.includes(workKey(w)));
  const open = asks.length + acts.length;
  const decide = async (a: Approval, approve: boolean, reason: RejectReason | null = null, reasonNote: string | null = null) => {
    setBusy(a.id);
    setNote(null);
    try {
      const result = approve ? await backend.decideApproval(a.id, true) : await backend.decideApproval(a.id, false, reason, reasonNote);
      setRejecting(null);
      if (result.memory_proposal) setProposal(true);
      const rejected = reason ? t("reject.doneReason", { reason: t(`reject.reason.${reason}`), title: a.title }) : `Afgewezen: ${a.title}`;
      setNote(
        result.status === "geblokkeerd"
          ? { ok: false, text: `Geblokkeerd: ${result.reason}` }
          : { ok: true, text: approve ? `Goedgekeurd: ${a.title}` : `${rejected}. Er is niets veranderd.` },
      );
      onDecided();
      onChange();
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    } finally {
      setBusy(null);
    }
  };
  // Niets meer open: de melding verdwijnt meteen. Alleen een fout (bijv. geblokkeerd door een harde limiet)
  // blijft staan tot de gebruiker hem sluit, zodat die niet ongezien wegvalt.
  if (open === 0 && (!note || note.ok) && !proposal) return null;
  return (
    <section className="rail-wait" role="region" aria-label="Wacht op jou">
      {proposal && (
        <MemoryProposalNotice
          onOpen={() => {
            setProposal(false);
            navigate("settings", "geheugen");
          }}
          onClose={() => setProposal(false)}
        />
      )}
      {open > 0 && (
        <p className="rail-wait-head" aria-live="polite">
          <Bell size={15} aria-hidden /> <b>Wacht op jou ({open})</b>
          <button className="cw-more" onClick={() => hide([...asks.map(approvalKey), ...acts.map(workKey)])} title="Sluit deze meldingen. Er verandert niets: alles blijft bij Goedkeuringen en Opdrachten.">
            Alles verbergen
          </button>
        </p>
      )}
      {asks.length > 0 && stop?.active && <p className="muted small-text">De noodstop staat aan: wat je nu goedkeurt, wordt pas uitgevoerd als je de agents hervat.</p>}
      {asks.slice(0, WAIT_SHOWN).map((a) => (
        <div key={a.id} className="access-ask">
          <button className="rail-wait-x" onClick={() => hide([approvalKey(a)])} aria-label={`Melding sluiten: ${a.title}`} title="Sluiten. De goedkeuring blijft open bij Goedkeuringen.">
            <X size={14} aria-hidden />
          </button>
          <p>
            <b>{a.agent_name} vraagt je goedkeuring</b> {a.demo && <span className="badge demo">Voorbeeld (demo)</span>}
          </p>
          <p>{a.title}</p>
          {a.amount_cents !== null && (
            <p className="small-text">
              {a.kind === "uitgave" ? "Uitgave" : "Bedrag"}: <strong>{formatCents(a.amount_cents)}</strong>
              {a.platform_label && <> · {a.platform_label}</>}
            </p>
          )}
          <p className="muted small-text pre-line">{a.detail}</p>
          {rejecting === a.id ? (
            <RejectReasonPicker busy={busy === a.id} onReject={(reason, reasonNote) => void decide(a, false, reason, reasonNote)} onCancel={() => setRejecting(null)} />
          ) : (
            <div className="row">
              <button className="btn primary small" disabled={busy !== null} onClick={() => void decide(a, true)} aria-label={`Goedkeuren: ${a.title}`}>
                Goedkeuren
              </button>
              <button className="btn ghost small" disabled={busy !== null} onClick={() => setRejecting(a.id)} aria-label={`Afwijzen: ${a.title}`}>
                Afwijzen
              </button>
            </div>
          )}
        </div>
      ))}
      {asks.length > WAIT_SHOWN && (
        <button className="cw-more" onClick={() => navigate("approvals")}>
          Nog {asks.length - WAIT_SHOWN} goedkeuring(en): alle goedkeuringen
        </button>
      )}
      {acts.map((w) => (
        <div key={`w${w.id}`} className="access-ask">
          <button className="rail-wait-x" onClick={() => hide([workKey(w)])} aria-label={`Melding sluiten: ${w.title}`} title="Sluiten. De opdracht blijft bij Opdrachten.">
            <X size={14} aria-hidden />
          </button>
          <p>
            <b>Jij moet iets doen voor {w.agent_name}</b>
          </p>
          <p>{w.title}</p>
          <p className="muted small-text pre-line">{w.next_action}</p>
          <div className="row">
            <button className="btn ghost small" onClick={() => navigate("agents", "werkstromen")} aria-label={`Bekijken: ${w.title}`}>
              Bekijken
            </button>
          </div>
        </div>
      ))}
      {note && (
        <p role="status" className={note.ok ? "ok-text small-text" : "error-text small-text"}>
          {note.text}{" "}
          {!note.ok && (
            <button className="cw-more" onClick={() => setNote(null)}>
              Sluiten
            </button>
          )}
        </p>
      )}
    </section>
  );
}

/**
 * Vaste ARIA-balk (B92, goedgekeurd ontwerp; vervangt de indeling van B82): tabbladen ARIA, Agents,
 * Team en Meldingen; ARIA met portret, stem, modellen en instellingen; drie rode KITT-balken op echt
 * geluid; snelknoppen; Mijn AI Team; en onderaan altijd het gesprek. Klik op een agent = gesprek met
 * die agent; "Terug" = weer ARIA, de teamleider.
 */
export function RightRail({ onClose, drawer = false }: { onClose?: () => void; drawer?: boolean }) {
  const { backend, stop, weergave, setWeergave, navigate, railAgent: selected, setRailAgent, pendingApprovals, ariaCommand, claimAria, page, sendToDash } = useApp();
  // B263: op het dashboard staat het gesprek groot in het midden; de balk stuurt spraak en opdrachten daarheen.
  const onDash = page === "dashboard";
  const neural = useNeuralSources(null);
  const [chatOpen, setChatOpen] = useState(false);
  const agents = usePolled(useCallback(() => backend.listAgents(), [backend]), 5000);
  const work = usePolled(useCallback(() => backend.workList(), [backend]), 4000);
  const approvals = usePolled(useCallback(() => backend.listApprovals("wacht", 200), [backend]), 4000);
  const tasks = usePolled(useCallback(() => backend.listTasks(200), [backend]), 5000);
  const notes = usePolled(useCallback(() => backend.listNotifications(30), [backend]), 15000);
  const ai = useAiStatus();
  const [tab, setTab] = useState<Tab>("aria");
  const [pop, setPop] = useState<"modellen" | "uiterlijk" | null>(null);
  const [marks, setMarks] = useState(readMarks);
  // Spraak (B83): herkende tekst gaat naar het open gesprek; het antwoord terug om voor te lezen.
  const [spoken, setSpoken] = useState<{ text: string; nonce: number; voice?: boolean } | null>(null);
  const aria = weergave.assistant_name;
  // Modelchip (B190): de echte instelling, met een eerlijke "gratis" alleen voor Ollama.
  const { settings } = useApp();
  const modelLabel = `${settings?.ai_model?.trim() || "standaardmodel"} · ${settings?.ai_provider === "ollama" ? "lokaal, gratis" : aiProvider(settings?.ai_provider ?? "")?.label ?? "AI"}`;

  const select = (id: string) => {
    // Een eerdere gesproken vraag hoort bij het vorige gesprek, niet opnieuw versturen.
    setSpoken(null);
    setRailAgent(id);
    setTab("aria");
    markRead(id);
    setMarks(readMarks());
  };
  // Getypte opdracht uit de Live Shell (B163): alleen de zichtbare balk (lade op een klein scherm) voert hem uit, één keer.
  useEffect(() => {
    if (!ariaCommand) return;
    const small = typeof window !== "undefined" && !!window.matchMedia?.("(max-width: 1199px)").matches;
    if (small !== drawer || !claimAria(ariaCommand.nonce)) return;
    setTab("aria");
    if (onDash && selected === "aria") {
      sendToDash(ariaCommand.text, false);
      return;
    }
    setChatOpen(true);
    setSpoken({ text: ariaCommand.text, nonce: ariaCommand.nonce, voice: false });
  }, [ariaCommand]);
  // Zolang een gesprek openstaat, telt nieuw werk van die agent als gelezen.
  useEffect(() => {
    if (selected === "aria") return;
    markRead(selected);
    setMarks(readMarks());
  }, [selected, work.data]);

  const w = work.data ?? [];
  const ap = approvals.data ?? [];
  const list: Agent[] = agents.data ?? [];
  const all = list
    .map((a) => {
      const state = agentState(a, w, tasks.data ?? [], ap, stop);
      const cur = currentWork(a.id, w);
      const progress = cur && ACTIVE.includes(cur.state) ? workProgress(cur, w) : null;
      return { a, state, cur, progress, unread: unreadFor(a.id, w, ap, marks) };
    })
    .sort((x, y) => y.unread - x.unread || Number(y.state === "bezig") - Number(x.state === "bezig") || x.a.name.localeCompare(y.a.name));
  const chosen = list.find((a) => a.id === selected);
  const unreadNotes = (notes.data ?? []).filter((n) => n.status === "wacht").length + (pendingApprovals ?? 0);
  const running = w.filter((x) => x.parent_id === null && ["QUEUED", "RUNNING", "VERIFYING", "APPROVAL_REQUIRED", "BLOCKED"].includes(x.state));

  const row = ({ a, state, cur, progress, unread }: (typeof all)[number]) => (
    <li key={a.id}>
      <button className={`rail-agent${selected === a.id ? " on" : ""}`} onClick={() => select(a.id)} aria-pressed={selected === a.id} aria-label={`Gesprek met ${a.name}${unread ? `, ${unread} nieuw` : ""}`}>
        <AgentAvatar agentId={a.id} avatarId={a.avatar} status={state} size={32} />
        <span className="grow">
          <span className="rail-agent-top">
            <b>{a.name}</b>
            <span className={`cw-state ${PILL[state][1]}`}>● {PILL[state][0]}</span>
          </span>
          <small>{summary(state, cur)}</small>
        </span>
        {progress !== null && (
          <span className="rail-progress" role="progressbar" aria-valuenow={progress} aria-valuemin={0} aria-valuemax={100} aria-label={`Voortgang ${a.name}`}>
            <i style={{ width: `${progress}%` }} />
          </span>
        )}
        {unread > 0 && <span className="rail-dot">{unread > 9 ? "9+" : unread}</span>}
      </button>
    </li>
  );

  const tabs: [Tab, string, typeof Bell, number][] = [
    ["aria", aria, AudioLines, 0],
    ["agents", "Agents", Bot, 0],
    ["team", "Team", Users, running.length],
    ["meldingen", "Meldingen", Bell, unreadNotes],
  ];

  return (
    <aside className={`rail${drawer ? " drawer" : ""}`} aria-label="Agents, stem en gesprek">
      <div className="rail-tabs" role="tablist" aria-label="ARIA-balk">
        {tabs.map(([id, label, Icon, n]) => (
          <button key={id} role="tab" aria-selected={tab === id} aria-label={label} title={label} className={`rail-tab${tab === id ? " on" : ""}`} onClick={() => setTab(id)}>
            <Icon size={17} aria-hidden /> <span className="rail-tab-label">{label}</span>
            {n > 0 && <span className="rail-tab-n">{n > 9 ? "9+" : n}</span>}
          </button>
        ))}
        {drawer ? (
          <button className="icon-btn small" onClick={onClose} aria-label="Balk sluiten">
            <X size={15} aria-hidden />
          </button>
        ) : (
          <button className="icon-btn small" onClick={() => setWeergave({ rail_collapsed: true })} aria-label="Balk inklappen" title="Balk inklappen">
            <PanelRightClose size={15} aria-hidden />
          </button>
        )}
      </div>

      {/* Wat op de gebruiker wacht staat boven elk tabblad (B296): toegangsverzoeken (B264), goedkeuringen en handelingen. */}
      <AccessRequests approvals={ap} onDecided={() => void approvals.reload()} />
      <WaitingForYou approvals={ap} onDecided={() => void approvals.reload()} />

      <div className="rail-scroll">
        {tab === "aria" && (
          <>
            <section className="rail-profile" aria-label={`${aria}, jouw AI Teamleider`}>
              <img className="rail-portrait" src={`${import.meta.env.BASE_URL}brand/aria-teamleider.webp`} alt="" draggable={false} />
              {/* Plek voor ARIA 2.5D (B228): het levende personage neemt hier de plaats van het vaste portret in. */}
              <div className={ARIA_STAGE_SLOT} />
              <div className="rail-id">
                <b>{aria}</b>
                <small>Jouw AI Teamleider</small>
                <span className={`rail-online ${ai.aiReady ? "on" : ai.aiReady === false ? "off" : ""}`}>
                  <i aria-hidden /> {ai.aiReady === null ? "Controleren…" : ai.aiReady ? "Online" : "Offline: AI niet klaar"}
                </span>
              </div>
              <div className="rail-ctrls">
                <button onClick={() => navigate("voice")} aria-label="Stem" title="Stem">
                  <Mic size={15} aria-hidden />
                </button>
                <button onClick={() => setPop(pop === "uiterlijk" ? null : "uiterlijk")} aria-expanded={pop === "uiterlijk"} aria-label="Uiterlijk" title="Uiterlijk">
                  <Palette size={15} aria-hidden />
                </button>
                <button onClick={() => setPop(pop === "modellen" ? null : "modellen")} aria-expanded={pop === "modellen"} aria-label="Modellen" title="Modellen">
                  <Layers size={15} aria-hidden />
                </button>
                <button onClick={() => navigate("settings")} aria-label="Instellingen" title="Instellingen">
                  <Settings size={15} aria-hidden />
                </button>
              </div>
              {pop === "modellen" && <ModelsPopover onClose={() => setPop(null)} />}
              {pop === "uiterlijk" && <LookPopover onClose={() => setPop(null)} />}
            </section>

            <VoicePanel
              agentId={selected}
              ariaWork={ariaWorkState(w, stop)}
              agentLabel={selected === "aria" ? aria : chosen?.name ?? selected}
              onSpoken={(text) => {
                // B263: op het dashboard gaat de vraag naar de grote chat; elders klapt het gesprek hier open.
                if (onDash && selected === "aria") return sendToDash(text, true);
                setChatOpen(true);
                setSpoken({ text, nonce: Date.now(), voice: true });
              }}
              quick={
                <>
                  <button className="qa" onClick={() => navigate("creative")}>
                    <Image size={24} aria-hidden />
                    <span>Afbeelding</span>
                  </button>
                  <button className="qa" onClick={() => navigate("video")}>
                    <Video size={24} aria-hidden />
                    <span>Video</span>
                  </button>
                  <button className="qa" onClick={() => navigate("tasks")}>
                    <ClipboardCheck size={24} aria-hidden />
                    <span>Taken</span>
                  </button>
                </>
              }
            />

            <div className="rail-neural">
              <NeuralWeb src={neural} compact />
            </div>

            {/* B284: in plaats van "Mijn AI Team": wat ARIA voor je heeft (taken, live uitkomsten, documenten, links). */}
            <AriaOutput />
          </>
        )}

        {tab === "agents" && (
          <section className="rail-team" aria-label="Alle agents">
            <h3>
              <Bot size={16} aria-hidden /> Alle agents ({list.length})
              <button className="cw-more" onClick={() => navigate("agents")}>
                Beheren <ArrowRight size={13} aria-hidden />
              </button>
            </h3>
            <ul className="rail-agent-list">{all.map(row)}</ul>
          </section>
        )}

        {tab === "team" && (
          <section className="rail-team" aria-label="Teamwerk">
            <h3>
              <Users size={16} aria-hidden /> Wat het team nu doet
            </h3>
            {running.length === 0 && <p className="muted small-text rail-empty">Er loopt nu geen werk. Geef {aria} een opdracht; zij verdeelt het werk.</p>}
            <ul className="rail-work">
              {running.map((x) => {
                const p = workProgress(x, w);
                return (
                  <li key={x.id}>
                    <button onClick={() => select(x.agent_id)}>
                      <AgentAvatar agentId={x.agent_id} avatarId={list.find((a) => a.id === x.agent_id)?.avatar} size={26} />
                      <span className="grow">
                        <b>{x.title}</b>
                        <small>
                          {x.agent_name} · {x.state === "APPROVAL_REQUIRED" ? "wacht op jouw akkoord" : x.state === "BLOCKED" ? "loopt vast" : x.state === "QUEUED" ? "in de wachtrij" : "bezig"}
                        </small>
                      </span>
                      {p !== null && (
                        <span className="rail-progress" role="progressbar" aria-valuenow={p} aria-valuemin={0} aria-valuemax={100} aria-label={`Voortgang ${x.title}`}>
                          <i style={{ width: `${p}%` }} />
                        </span>
                      )}
                    </button>
                  </li>
                );
              })}
            </ul>
            {ap.length > 0 && (
              <button className="btn primary small" onClick={() => navigate("approvals")}>
                {ap.length} {ap.length === 1 ? "goedkeuring wacht" : "goedkeuringen wachten"} op jou
              </button>
            )}
          </section>
        )}
        {tab === "team" && <DevActivity backend={backend} />}

        {tab === "meldingen" && (
          <section className="rail-team" aria-label="Meldingen">
            <h3>
              <Bell size={16} aria-hidden /> Meldingen
              <button className="cw-more" onClick={() => navigate("notifications")}>
                Alles <ArrowRight size={13} aria-hidden />
              </button>
            </h3>
            {pendingApprovals ? (
              <button className="btn primary small" onClick={() => navigate("approvals")}>
                {pendingApprovals} wacht op jouw goedkeuring
              </button>
            ) : null}
            {notes.data && notes.data.length === 0 && <p className="muted small-text rail-empty">Geen meldingen.</p>}
            <ul className="rail-notes">
              {(notes.data ?? []).slice(0, 15).map((n) => (
                <li key={n.id}>
                  <span>{n.text}</span>
                  <small className="muted">{formatDateTime(n.created_at)}</small>
                </li>
              ))}
            </ul>
          </section>
        )}
      </div>

      {(!onDash || selected !== "aria") && (
      <section className={`rail-chat${chatOpen || selected !== "aria" ? " open" : " closed"}`} aria-label="Agent-gesprek">
        <h3>
          <button type="button" className="rail-chat-toggle" aria-expanded={chatOpen || selected !== "aria"} onClick={() => setChatOpen((o) => !o)} aria-label={chatOpen ? "Gesprek inklappen" : "Gesprek openen"}>
            <ChevronDown size={14} aria-hidden />
          </button>
          {selected === "aria" ? <AriaFace size={22} /> : <AgentAvatar agentId={selected} size={22} />}
          {selected === "aria" ? aria : chosen?.name ?? selected}
          <small className="muted">{selected === "aria" ? "alle agents" : chosen?.role}</small>
          {selected === "aria" && (
            <button
              type="button"
              className="model-chip"
              onClick={() => navigate("settings", "ai-aanbieder")}
              title="Model kiezen"
              aria-label={`Model: ${modelLabel}. Klik om een ander model te kiezen`}
            >
              <i aria-hidden /> {modelLabel}
            </button>
          )}
          {selected !== "aria" && (
            <button className="btn ghost small push" onClick={() => select("aria")}>
              Terug naar {aria}
            </button>
          )}
        </h3>
        <div className="rail-chat-body" hidden={!(chatOpen || selected !== "aria")}>
        <Chat
          key={selected}
          rail
          agent={selected}
          agentName={chosen?.name}
          starters={selected === "aria" ? ["Hoe ging de verkoop deze week?", "Welke facturen zijn te laat?", "Wat moet ik vandaag als eerste doen?"] : []}
          injected={spoken}
          onAnswer={(text) => {
            // Acties van ARIA ("Ik open Blender."): per zin voorlezen in de lopende beurt (B177).
            const t = currentTurn();
            for (const s of splitSentences(text)) speechSay(t, s);
          }}
        />
        </div>
      </section>
      )}
    </aside>
  );
}
