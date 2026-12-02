import { useCallback, useState } from "react";
import { AlertTriangle, Bell, CheckCircle2, Clock, Eye, FileText, Lock, Monitor, Pencil, Settings2, ShieldCheck, Sparkles, Wallet } from "lucide-react";
import { AgentSettings } from "./AgentSettings";
import { AgentAvatar, agentState, type AgentState } from "../components/AgentAvatar";
import { WorkPanel } from "./WorkPanel";
import { QuickTasks } from "./QuickTasks";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { centsToInput, formatCents, parseEuroInput } from "../lib/format";
import { usePolled } from "../lib/hooks";
import type { Page } from "../App";
import type { Agent, CommandOutcome, CommandProposal, Platform } from "../lib/types";

function limitText(cents: number | null): string {
  return cents === null ? "geen" : formatCents(cents);
}

/** Formulier voor de daglimieten van één agent. */
function LimitEditor({ agent, onDone }: { agent: Agent; onDone: () => void }) {
  const { backend } = useApp();
  const [auto, setAuto] = useState(centsToInput(agent.auto_limit_cents));
  const [hard, setHard] = useState(centsToInput(agent.hard_limit_cents));
  const [error, setError] = useState<string | null>(null);

  const save = async () => {
    const autoCents = parseEuroInput(auto);
    const hardCents = parseEuroInput(hard);
    if (autoCents === undefined || hardCents === undefined) {
      setError("Vul bedragen in als 12,50 (of laat de harde limiet leeg voor 'geen')");
      return;
    }
    try {
      await backend.setAgentLimits(agent.id, autoCents ?? 0, hardCents);
      onDone();
    } catch (e) {
      setError(errorText(e));
    }
  };

  return (
    <div className="limit-editor">
      <label className="field">
        <span>Automatisch goedkeuren tot (per dag)</span>
        <input aria-label={`Automatische limiet ${agent.name}`} value={auto} onChange={(e) => setAuto(e.target.value)} />
      </label>
      <label className="field">
        <span>Harde limiet (per dag, leeg = geen)</span>
        <input aria-label={`Harde limiet ${agent.name}`} value={hard} onChange={(e) => setHard(e.target.value)} />
      </label>
      {error && <p className="error-text">{error}</p>}
      <div className="row">
        <button className="btn primary" onClick={save}>
          Opslaan
        </button>
        <button className="btn ghost" onClick={onDone}>
          Annuleren
        </button>
      </div>
    </div>
  );
}

type Tone = "ok" | "off" | "planned" | "warn";
type RuleKind = "approval" | "readonly" | "local" | "info";
interface AgentStatus {
  tone: Tone;
  label: string;
  /** Korte regel in een bubbel; `title` geeft de volledige uitleg bij aanwijzen. */
  rule?: { kind: RuleKind; text: string; title: string };
}

const RULE_ICON: Record<RuleKind, typeof Eye> = { approval: ShieldCheck, readonly: Eye, local: Monitor, info: Bell };

/** Status van een agent in twee korte bubbels: aan/uit en wat hij wel of niet zelf mag. */
function agentStatus(agent: Agent, settings: ReturnType<typeof useApp>["settings"]): AgentStatus {
  const on = (kind: RuleKind, text: string, title: string): AgentStatus => ({ tone: "ok", label: "Actief", rule: { kind, text, title } });
  const off = (label: string): AgentStatus => ({ tone: "off", label });
  switch (agent.id) {
    case "assistent": {
      const channels = [settings?.whatsapp_phone && "WhatsApp", settings?.notify_desktop && "bureaublad"].filter(Boolean);
      return channels.length ? on("info", channels.join(" + "), `Meldt via ${channels.join(" en ")}`) : off("Geen meldingskanaal");
    }
    case "klantenservice":
      return settings?.support_enabled ? on("approval", "Na goedkeuring", "Antwoordt klanten alleen nadat jij het goedkeurt") : off("Staat uit");
    case "marketing":
      return settings?.meta_ad_account_id
        ? on("readonly", "Lezen + advies", "Leest je advertenties en geeft advies, wijzigt niets")
        : on("info", "SEO + concepten", "Maakt SEO-voorstellen en concepten");
    case "stream":
      return settings?.obs_enabled || settings?.twitch_channel
        ? on("readonly", "Kijkt mee, doet niets", "Kijkt en leest mee, doet niets namens jou")
        : on("info", "Planning + clips", "Helpt met planning en clips");
    case "video":
      return on("local", "Lokaal, plaatst niets", "Maakt video's op deze pc en plaatst niets");
    case "dropshipping":
      return settings?.shopify_shop ? on("readonly", "Bewaakt, bestelt niets", "Bewaakt bestellingen en bestelt zelf niets") : off("Wacht op webshop");
    case "facturatie":
      return on("approval", "Na goedkeuring", "Verstuurt facturen alleen nadat jij het goedkeurt");
    case "boekhouding":
      return on("readonly", "Boekt alleen", "Boekt alleen, verstuurt en betaalt niets");
    case "finance":
      return settings?.shopify_shop ? on("readonly", "Rekent alleen", "Rekent alleen, verandert niets") : off("Wacht op webshop");
    case "shopify":
      return settings?.shopify_shop ? on("readonly", "Alleen lezen", "Leest je winkel, verandert niets") : off("Geen winkel gekoppeld");
    default:
      return agent.phase <= 3 ? { tone: "ok", label: "Actief" } : { tone: "planned", label: `Demo · echt vanaf fase ${agent.phase}` };
  }
}

function AgentBadges({ agent }: { agent: Agent }) {
  const { settings } = useApp();
  const s = agentStatus(agent, settings);
  const Icon = s.rule ? RULE_ICON[s.rule.kind] : null;
  return (
    <div className="bubbles">
      <span className={`bubble ${s.tone}`}>
        <span className="bubble-dot" aria-hidden />
        {s.label}
      </span>
      {s.rule && Icon && (
        <span className={`bubble rule-${s.rule.kind}`} title={s.rule.title}>
          <Icon size={12} aria-hidden />
          {s.rule.text}
        </span>
      )}
    </div>
  );
}

/** Goedkeuringsstatus van één agent: wacht er iets op jou, en wat gaat vanzelf. */
function ApprovalBubbles({ agent, waiting }: { agent: Agent; waiting: number }) {
  const { navigate } = useApp();
  const hard = agent.hard_limit_cents;
  return (
    <div className="bubbles">
      {waiting > 0 ? (
        <button type="button" className="bubble warn action" onClick={() => navigate("approvals")} title="Naar Goedkeuringen">
          <Clock size={12} aria-hidden />
          {waiting} {waiting === 1 ? "wacht" : "wachten"} op jou
        </button>
      ) : (
        <span className="bubble ok">
          <CheckCircle2 size={12} aria-hidden />
          Niets te keuren
        </span>
      )}
      <span
        className={`bubble ${agent.auto_limit_cents > 0 ? "rule-approval" : "off"}`}
        title={
          agent.auto_limit_cents > 0
            ? `Uitgaven tot ${formatCents(agent.auto_limit_cents)} per dag gaan vanzelf, daarboven keur jij goed`
            : "Elke uitgave vraagt eerst jouw goedkeuring"
        }
      >
        <ShieldCheck size={12} aria-hidden />
        {agent.auto_limit_cents > 0 ? `Vanzelf tot ${formatCents(agent.auto_limit_cents)}` : "Altijd jouw akkoord"}
      </span>
      <span className="bubble off" title="Harde daglimiet: ook met jouw goedkeuring komt de agent hier nooit boven">
        <Lock size={12} aria-hidden />
        {hard === null ? "Geen max" : `Max ${limitText(hard)}`}
      </span>
    </div>
  );
}

function AgentCard({
  agent,
  state,
  waiting,
  onChanged,
  onSettings,
}: {
  agent: Agent;
  state: AgentState;
  waiting: number;
  onChanged: () => void;
  onSettings: () => void;
}) {
  const [editing, setEditing] = useState(false);
  const k = agent.kpi;
  const finished = k.done + k.failed;
  return (
    <div className={`card agent-card${agent.signal ? " flagged" : ""}${waiting > 0 ? " awaiting" : ""}`}>
      <div className="agent-head">
        <AgentAvatar agentId={agent.id} avatarId={agent.avatar} status={state} size={40} />
        <div className="grow agent-head-text">
          <h3>{agent.name}</h3>
          <AgentBadges agent={agent} />
        </div>
      </div>
      <p className="muted agent-role" title={agent.role}>
        {agent.role}
      </p>
      {agent.signal && (
        <div className="signal" role="note">
          <AlertTriangle size={16} aria-hidden /> {agent.signal}
        </div>
      )}
      <div className="kpis">
        <div>
          <strong>{k.done}</strong>
          <span>afgerond</span>
        </div>
        <div>
          <strong>{k.failed}</strong>
          <span>mislukt</span>
        </div>
        <div>
          <strong>{k.open}</strong>
          <span>open</span>
        </div>
        <div>
          <strong>{finished ? `${Math.round(k.failure_rate * 100)}%` : "–"}</strong>
          <span>foutpercentage</span>
        </div>
      </div>
      <ApprovalBubbles agent={agent} waiting={waiting} />
      {editing ? (
        <LimitEditor
          agent={agent}
          onDone={() => {
            setEditing(false);
            onChanged();
          }}
        />
      ) : (
        <div className="row between">
          <div className="bubbles">
            <span className="bubble off" title="Vandaag uitgegeven">
              <Wallet size={12} aria-hidden />
              Vandaag {formatCents(k.spent_today_cents)}
            </span>
            {k.demo_tasks > 0 && (
              <span className="bubble planned" title="Voorbeeldtaken uit de demo-modus tellen niet mee">
                +{k.demo_tasks} demo · telt niet mee
              </span>
            )}
          </div>
          <div className="row">
            <button className="btn ghost small" aria-label={`Instellingen ${agent.name}`} onClick={onSettings}>
              <Settings2 size={14} aria-hidden /> Instellingen
            </button>
            <button className="btn ghost small" aria-label={`Limieten ${agent.name} wijzigen`} onClick={() => setEditing(true)}>
              <Pencil size={14} aria-hidden /> Limieten
            </button>
          </div>
        </div>
      )}
    </div>
  );
}

/** Bovenaan: wacht er iets op jou? Plus in drie bubbels hoe goedkeuren werkt. */
function ApprovalSummary({ count }: { count: number | null }) {
  const { navigate } = useApp();
  return (
    <section className={`approval-summary ${count ? "warn" : "ok"}`} aria-label="Goedkeuringen">
      <div className="approval-summary-main">
        {count ? <Clock size={20} aria-hidden /> : <CheckCircle2 size={20} aria-hidden />}
        <strong>
          {count === null
            ? "Goedkeuringen laden…"
            : count
              ? `${count} ${count === 1 ? "actie wacht" : "acties wachten"} op jouw goedkeuring`
              : "Alles bijgewerkt: niets wacht op jou"}
        </strong>
        {!!count && (
          <button type="button" className="btn primary small" onClick={() => navigate("approvals")}>
            Nu bekijken
          </button>
        )}
      </div>
      <div className="bubbles">
        <span className="bubble rule-approval">
          <ShieldCheck size={12} aria-hidden /> Onder auto-limiet: gaat vanzelf
        </span>
        <span className="bubble warn">
          <Clock size={12} aria-hidden /> Erboven: jij keurt goed
        </span>
        <span className="bubble off">
          <Lock size={12} aria-hidden /> Harde limiet: nooit erboven
        </span>
        <span className="bubble off">
          <AlertTriangle size={12} aria-hidden /> ≥30% mislukt: waarschuwing
        </span>
      </div>
    </section>
  );
}

function PlatformRow({ p, onChanged }: { p: Platform; onChanged: () => void }) {
  const { backend } = useApp();
  const [value, setValue] = useState(centsToInput(p.hard_limit_cents));
  const [error, setError] = useState<string | null>(null);
  const save = async () => {
    const cents = parseEuroInput(value);
    if (cents === undefined) {
      setError("Vul een bedrag in als 150,00 of laat leeg");
      return;
    }
    try {
      await backend.setPlatformLimit(p.platform, cents);
      setError(null);
      onChanged();
    } catch (e) {
      setError(errorText(e));
    }
  };
  return (
    <tr>
      <td>{p.label}</td>
      <td>{formatCents(p.spent_today_cents)}</td>
      <td>
        <div className="row">
          <input aria-label={`Harde limiet ${p.label}`} placeholder="geen" value={value} onChange={(e) => setValue(e.target.value)} />
          <button className="btn ghost" onClick={save}>
            Opslaan
          </button>
        </div>
        {error && <p className="error-text">{error}</p>}
      </td>
    </tr>
  );
}

const OUTCOME_PAGE: Record<string, Page> = { Facturen: "invoices", Groei: "growth", Klantenservice: "support" };

const EXAMPLES = [
  "Maak een factuur voor Bakkerij De Vries: 2 uur advies à €75",
  "Maak een groeiplan voor de tandenborstel",
  "Antwoord Jan dat zijn pakket morgen meegaat",
  "Hoe ging de verkoop deze week?",
  "Welke facturen zijn te laat?",
];

/** Opdrachtbalk: typ wat er moet gebeuren; eerst zie je wat de AI begreep, pas na "Uitvoeren" gebeurt het. */
function CommandBar() {
  const { backend, navigate } = useApp();
  const [text, setText] = useState("");
  const [busy, setBusy] = useState(false);
  const [proposal, setProposal] = useState<CommandProposal | null>(null);
  const [outcome, setOutcome] = useState<CommandOutcome | null>(null);
  const [error, setError] = useState<string | null>(null);

  const run = async (f: () => Promise<void>) => {
    setBusy(true);
    setError(null);
    try {
      await f();
    } catch (e) {
      setError(errorText(e));
    } finally {
      setBusy(false);
    }
  };
  const understand = () =>
    run(async () => {
      setOutcome(null);
      setProposal(null);
      setProposal(await backend.commandInterpret(text));
    });
  const execute = () =>
    run(async () => {
      if (!proposal?.plan) return;
      setOutcome(await backend.commandExecute(proposal.plan));
      setProposal(null);
      setText("");
    });
  const page = outcome ? OUTCOME_PAGE[outcome.page] : undefined;

  return (
    <section className="card">
      <h2 className="section-title">
        <Sparkles size={16} aria-hidden /> Opdracht geven
      </h2>
      <p className="muted">Typ een opdracht of vraag. Je ziet eerst wat er gaat gebeuren.</p>
      <div className="bubbles">
        <span className="bubble rule-approval">
          <ShieldCheck size={12} aria-hidden /> Eerst jouw akkoord
        </span>
        <span className="bubble rule-readonly">
          <FileText size={12} aria-hidden /> Alleen een concept
        </span>
        <span className="bubble off">
          <Lock size={12} aria-hidden /> Niets verstuurd of geplaatst
        </span>
      </div>
      <textarea aria-label="Opdracht" rows={3} value={text} disabled={busy} onChange={(e) => setText(e.target.value)} />
      <div className="bubbles" aria-label="Voorbeelden">
        <span className="muted small-text">Probeer:</span>
        {EXAMPLES.map((ex) => (
          <button key={ex} type="button" className="bubble example" disabled={busy} onClick={() => setText(ex)}>
            {ex}
          </button>
        ))}
      </div>
      <div className="row">
        <button className="btn primary" disabled={busy || !text.trim()} onClick={understand}>
          {busy && !proposal?.plan ? "Even denken…" : "Begrijpen"}
        </button>
      </div>
      {proposal && !proposal.plan && (
        <p className="ok-text" role="status">
          {proposal.summary}
        </p>
      )}
      {proposal?.plan && (
        <div className="signal" role="note">
          <p>
            <strong>Dit gaat er gebeuren:</strong> {proposal.summary}
          </p>
          <div className="row">
            <button className="btn primary" disabled={busy} onClick={execute}>
              Uitvoeren
            </button>
            <button className="btn ghost" disabled={busy} onClick={() => setProposal(null)}>
              Annuleren
            </button>
          </div>
        </div>
      )}
      {outcome && (
        <p className="ok-text" role="status">
          {outcome.message}{" "}
          {page && (
            <button className="btn ghost" onClick={() => navigate(page)}>
              Bekijk bij {outcome.page}
            </button>
          )}
        </p>
      )}
      {error && (
        <p className="error-text" role="status">
          {error}
        </p>
      )}
    </section>
  );
}

export function Agents() {
  const { backend } = useApp();
  const loadAgents = useCallback(() => backend.listAgents(), [backend]);
  const loadPlatforms = useCallback(() => backend.listPlatforms(), [backend]);
  const agents = usePolled(loadAgents);
  const platforms = usePolled(loadPlatforms, 15000);
  // Echte toestand per agent voor het portret (zelfde regels als de AI Workspace)
  const { stop } = useApp();
  const work = usePolled(useCallback(() => backend.workList(), [backend]), 5000);
  const tasks = usePolled(useCallback(() => backend.listTasks(200), [backend]), 5000);
  const waiting = usePolled(useCallback(() => backend.listApprovals("wacht", 200), [backend]), 5000);
  const stateOf = (a: Agent) => agentState(a, work.data ?? [], tasks.data ?? [], waiting.data ?? [], stop);
  const [open, setOpen] = useState<string | null>(null);
  const waitingFor = (id: string) => (waiting.data ?? []).filter((w) => w.agent_id === id).length;

  return (
    <div className="stack">
      <p className="lead">De CEO-agent verdeelt taken en houdt per agent bij hoe het gaat.</p>
      <ApprovalSummary count={waiting.data ? waiting.data.length : null} />
      <CommandBar />
      {agents.data && <QuickTasks agents={agents.data} />}
      {agents.data && <WorkPanel agents={agents.data} />}
      {agents.error && <div className="error-banner">{agents.error}</div>}
      <div className="grid three">
        {agents.data?.map((a) => <AgentCard key={a.id} agent={a} state={stateOf(a)} waiting={waitingFor(a.id)} onChanged={agents.reload} onSettings={() => setOpen(a.id)} />)}
      </div>
      {open && agents.data?.find((a) => a.id === open) && (
        <AgentSettings key={open} agent={agents.data.find((a) => a.id === open)!} onClose={() => setOpen(null)} />
      )}

      <section>
        <h2 className="section-title">Harde limieten per platform</h2>
        <div className="bubbles">
          <span className="bubble off">Alle agents samen</span>
          <span className="bubble off">Per dag</span>
          <span className="bubble off">
            <Lock size={12} aria-hidden /> Ook met akkoord nooit erboven
          </span>
        </div>
        <table className="log-table">
          <thead>
            <tr>
              <th>Platform</th>
              <th>Vandaag uitgegeven</th>
              <th>Harde limiet per dag</th>
            </tr>
          </thead>
          <tbody>
            {platforms.data?.map((p) => <PlatformRow key={p.platform} p={p} onChanged={platforms.reload} />)}
          </tbody>
        </table>
      </section>
    </div>
  );
}
