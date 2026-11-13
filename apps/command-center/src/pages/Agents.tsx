import { useCallback, useState } from "react";
import { AlertTriangle, Pencil, Settings2, Sparkles } from "lucide-react";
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

function AgentBadge({ agent }: { agent: Agent }) {
  const { settings } = useApp();
  if (agent.id === "assistent") {
    const channels = [settings?.whatsapp_phone && "WhatsApp", settings?.notify_desktop && "bureaublad"].filter(Boolean);
    return channels.length ? (
      <span className="badge ok">Actief · {channels.join(" + ")}</span>
    ) : (
      <span className="badge off">Geen meldingskanaal</span>
    );
  }
  if (agent.id === "klantenservice") {
    return settings?.support_enabled ? (
      <span className="badge ok">Actief · antwoordt alleen na goedkeuring</span>
    ) : (
      <span className="badge off">Staat uit</span>
    );
  }
  if (agent.id === "marketing") {
    return settings?.meta_ad_account_id ? (
      <span className="badge ok">Actief · alleen lezen en advies</span>
    ) : (
      <span className="badge ok">Actief · SEO en concepten</span>
    );
  }
  if (agent.id === "stream") {
    return settings?.obs_enabled || settings?.twitch_channel ? (
      <span className="badge ok">Actief · kijkt en leest mee, doet niets namens jou</span>
    ) : (
      <span className="badge ok">Actief · planning en clips</span>
    );
  }
  if (agent.id === "video") return <span className="badge ok">Actief · maakt video's op deze pc, plaatst niets</span>;
  if (agent.id === "dropshipping") {
    return settings?.shopify_shop ? (
      <span className="badge ok">Actief · bewaakt, bestelt niets</span>
    ) : (
      <span className="badge off">Wacht op webshop</span>
    );
  }
  if (agent.id === "facturatie") return <span className="badge ok">Actief · verstuurt alleen na goedkeuring</span>;
  if (agent.id === "boekhouding") return <span className="badge ok">Actief · boekt alleen</span>;
  if (agent.id === "finance") {
    return settings?.shopify_shop ? (
      <span className="badge ok">Actief · rekent alleen</span>
    ) : (
      <span className="badge off">Wacht op webshop</span>
    );
  }
  if (agent.id === "shopify") {
    return settings?.shopify_shop ? (
      <span className="badge ok">Actief · alleen lezen</span>
    ) : (
      <span className="badge off">Geen winkel gekoppeld</span>
    );
  }
  return (
    <span className={`badge ${agent.phase <= 3 ? "ok" : "planned"}`}>
      {agent.phase <= 3 ? "Actief" : `Demo · echt vanaf fase ${agent.phase}`}
    </span>
  );
}

function AgentCard({ agent, state, onChanged, onSettings }: { agent: Agent; state: AgentState; onChanged: () => void; onSettings: () => void }) {
  const [editing, setEditing] = useState(false);
  const k = agent.kpi;
  const finished = k.done + k.failed;
  return (
    <div className={`card agent-card${agent.signal ? " flagged" : ""}`}>
      <div className="agent-head">
        <AgentAvatar agentId={agent.id} avatarId={agent.avatar} status={state} size={40} />
        <h3 className="grow">{agent.name}</h3>
        <AgentBadge agent={agent} />
      </div>
      <p className="muted">{agent.role}</p>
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
          <div className="card-note">
            Vandaag uitgegeven: {formatCents(k.spent_today_cents)}
            <br />
            Automatisch tot {formatCents(agent.auto_limit_cents)} · hard {limitText(agent.hard_limit_cents)} per dag
            {k.demo_tasks > 0 && (
              <>
                <br />
                Plus {k.demo_tasks} voorbeeldtaak/-taken uit de demo-modus (niet meegeteld)
              </>
            )}
          </div>
          <button className="btn ghost" aria-label={`Instellingen ${agent.name}`} onClick={onSettings}>
            <Settings2 size={14} aria-hidden /> Instellingen
          </button>
          <button className="btn ghost" aria-label={`Limieten ${agent.name} wijzigen`} onClick={() => setEditing(true)}>
            <Pencil size={14} aria-hidden /> Limieten
          </button>
        </div>
      )}
    </div>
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
      <p className="muted">
        Typ wat er moet gebeuren, bijvoorbeeld "maak een factuur voor Bakkerij De Vries: 2 uur advies à €75", "maak een
        groeiplan voor de tandenborstel" of "antwoord Jan dat zijn pakket morgen meegaat". Je ziet eerst wat er gaat
        gebeuren. Er wordt alleen een concept gemaakt, nooit iets verstuurd of geplaatst. Je kunt ook iets vragen, zoals
        "hoe ging de verkoop deze week?" of "welke facturen zijn te laat?": het antwoord komt uit je eigen gegevens. De AI
        kies je bij Instellingen.
      </p>
      <textarea aria-label="Opdracht" rows={3} value={text} disabled={busy} onChange={(e) => setText(e.target.value)} />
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

  return (
    <div className="stack">
      <p className="lead">
        De CEO-agent verdeelt taken en houdt per agent bij hoe het gaat. Mislukt bij een agent 30% of meer van de taken,
        dan krijg je een waarschuwing met een voorstel. Uitgaven vragen altijd jouw goedkeuring, tenzij je hieronder een
        automatische limiet instelt.
      </p>
      <CommandBar />
      {agents.data && <QuickTasks agents={agents.data} />}
      {agents.data && <WorkPanel agents={agents.data} />}
      {agents.error && <div className="error-banner">{agents.error}</div>}
      <div className="grid three">
        {agents.data?.map((a) => <AgentCard key={a.id} agent={a} state={stateOf(a)} onChanged={agents.reload} onSettings={() => setOpen(a.id)} />)}
      </div>
      {open && agents.data?.find((a) => a.id === open) && (
        <AgentSettings key={open} agent={agents.data.find((a) => a.id === open)!} onClose={() => setOpen(null)} />
      )}

      <section>
        <h2 className="section-title">Harde limieten per platform</h2>
        <p className="muted">Geldt voor alle agents samen, per dag. Ook met jouw goedkeuring komt een agent hier nooit boven.</p>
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
