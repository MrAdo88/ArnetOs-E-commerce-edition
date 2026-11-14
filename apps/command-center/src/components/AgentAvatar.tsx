import { useEffect, useRef, useState } from "react";
import { Check, OctagonPause, TriangleAlert } from "lucide-react";
import { useApp } from "../App";
import { avatarFor, avatarMotion, type AgentStatus } from "../lib/avatars";
import { getAvatarPreset } from "../lib/avatarCatalog";
import { AvatarPortrait } from "./AvatarPortrait";
import { Avatar3DView } from "./Avatar3DView";
import type { Agent, Approval, EmergencyStop, Task, WorkItem } from "../lib/types";

export type AgentState = AgentStatus;

export const STATE_LABEL: Record<AgentState, string> = {
  bezig: "Bezig",
  wacht: "Wacht op jou",
  letop: "Let op",
  rust: "Rust",
  gepauzeerd: "Gepauzeerd",
  voltooid: "Klaar",
};

/** Hoe lang een agent na afgerond werk "Klaar" toont (daarna rust). */
export const DONE_WINDOW_MS = 2 * 60 * 1000;

const ACTIVE: WorkItem["state"][] = ["RUNNING", "VERIFYING", "QUEUED"];

/**
 * De echte toestand van een agent (B73), afgeleid uit zijn werk, taken en goedkeuringen.
 * Nooit verzonnen: zonder werk is een agent in rust; de noodstop gaat voor alles.
 */
export function agentState(agent: Agent, work: WorkItem[], tasks: Task[], approvals: Approval[], stop: EmergencyStop | null, now = Date.now()): AgentState {
  if (stop?.active) return "gepauzeerd";
  const mine = work.filter((w) => w.agent_id === agent.id);
  if (approvals.some((a) => a.agent_id === agent.id && a.status === "wacht") || mine.some((w) => w.state === "APPROVAL_REQUIRED")) return "wacht";
  if (mine.some((w) => ACTIVE.includes(w.state)) || tasks.some((t) => t.agent_id === agent.id && t.status === "bezig")) return "bezig";
  if (agent.signal || mine.some((w) => w.state === "BLOCKED")) return "letop";
  // Net klaar: het laatste hoofdwerk is afgerond, minder dan twee minuten geleden.
  const latest = mine.filter((w) => w.parent_id === null).sort((a, b) => b.updated_at.localeCompare(a.updated_at))[0];
  if (latest?.state === "COMPLETED" && now - Date.parse(latest.updated_at) < DONE_WINDOW_MS) return "voltooid";
  return "rust";
}

/**
 * Voortgang van directe deelstappen (geen onafhankelijke acceptatie-audit).
 * 100% betekent dat ook de hoofdtaak COMPLETED is. Als alle kinderen klaar
 * zijn maar de hoofdtaak nog controleert, mag de UI geen 100% suggereren.
 * Zonder deelstappen is de voortgang onbekend zolang de hoofdtaak open is.
 */
export function workProgress(root: WorkItem, work: WorkItem[]): number | null {
  const children = work.filter((w) => w.parent_id === root.id);
  if (children.length === 0) return root.state === "COMPLETED" ? 100 : null;
  const completed = children.filter((c) => c.state === "COMPLETED").length;
  const percent = Math.round((completed / children.length) * 100);
  // Afronden mag nooit 100% opleveren zolang er nog iets open of mislukt is (bijv. 199/200 = 99,5%).
  return root.state === "COMPLETED" && completed === children.length ? percent : Math.min(percent, 99);
}

/** Huidig werk van een agent: eerst wat loopt of wacht, anders het laatste. */
export function currentWork(agentId: string, work: WorkItem[]): WorkItem | null {
  const mine = work.filter((w) => w.agent_id === agentId && w.parent_id === null);
  const busy = mine.find((w) => [...ACTIVE, "APPROVAL_REQUIRED", "BLOCKED"].includes(w.state));
  return busy ?? mine.sort((a, b) => b.updated_at.localeCompare(a.updated_at))[0] ?? null;
}

// Eén gedeelde waarnemer: avatars buiten beeld pauzeren hun animatie (data-zichtbaar="nee").
let observer: IntersectionObserver | null = null;
function watch(el: Element) {
  if (typeof IntersectionObserver === "undefined") return () => {};
  observer ??= new IntersectionObserver((entries) => {
    for (const e of entries) (e.target as HTMLElement).dataset.zichtbaar = e.isIntersecting ? "ja" : "nee";
  });
  observer.observe(el);
  return () => observer?.unobserve(el);
}

// Venster verborgen of geminimaliseerd: alle avatars pauzeren (html[data-verborgen]).
if (typeof document !== "undefined") {
  const sync = () => {
    if (document.hidden) document.documentElement.dataset.verborgen = "ja";
    else delete document.documentElement.dataset.verborgen;
  };
  document.addEventListener("visibilitychange", sync);
  sync();
}

/** Eenvoudige reservefiguur zolang er geen portret is (eigen tekening, geen foto). */
function Fallback({ agentId }: { agentId: string }) {
  const [a, b] = avatarFor(agentId).hue;
  const gid = `ag-${agentId.replace(/[^a-z0-9]/gi, "")}`;
  return (
    <svg viewBox="0 0 100 100" width="100%" height="100%" aria-hidden>
      <defs>
        <radialGradient id={gid} cx=".5" cy=".3" r=".9">
          <stop offset="0" stopColor={a} />
          <stop offset="1" stopColor={b} />
        </radialGradient>
      </defs>
      <rect width="100" height="100" fill={`url(#${gid})`} />
      <circle cx="50" cy="40" r="17" fill="#ffffff" opacity=".88" />
      <path d="M18 100 Q20 66 50 64 Q80 66 82 100 Z" fill="#0f172a" />
      <path d="M38 66 L50 78 L62 66" stroke={a} strokeWidth="3" fill="none" />
    </svg>
  );
}

export interface AgentAvatarProps {
  agentId: string;
  /** Een persoonlijke preset. Zonder keuze blijft het bestaande portret. */
  avatarId?: string;
  /** Echte toestand (agentState); onbekend = neutraal en stil. */
  status?: AgentState | string | null;
  size?: number;
  /** Bewegen toestaan (standaard: volgens de instelling Avataranimaties). */
  animated?: boolean;
  className?: string;
  /**
   * Tekst voor schermlezers als de avatar alleen staat. Laat leeg als de naam en de status er al
   * als tekst naast staan: dan is de avatar decoratief (geen dubbel label).
   */
  label?: string;
}

/**
 * Agentportret met een rustige beweging die de echte toestand volgt (B74). Alleen transform en
 * opacity, vaste fase per agent, stil buiten beeld, bij een verborgen venster, bij "minder
 * beweging" van het systeem en als Avataranimaties uit staat. Het portret beweegt als geheel:
 * ogen en mond zijn geen aparte lagen, dus er is geen knipper- of mondanimatie.
 */
export function AgentAvatar({ agentId, avatarId, status, size = 40, animated, className, label }: AgentAvatarProps) {
  const { weergave } = useApp();
  const ref = useRef<HTMLSpanElement>(null);
  const [failed, setFailed] = useState(false);
  const asset = avatarFor(agentId);
  const preset = getAvatarPreset(avatarId);
  const motion = avatarMotion(status);
  const moving = (animated ?? true) && weergave.avatar_motion && weergave.motion;

  useEffect(() => (ref.current ? watch(ref.current) : undefined), []);

  const style = {
    width: size,
    height: size,
    "--av-phase": `-${asset.phase}s`,
    "--av-period": `${asset.period}s`,
  } as React.CSSProperties;

  return (
    <span
      ref={ref}
      className={`agent-avatar motion-${motion}${moving ? "" : " still"}${className ? ` ${className}` : ""}`}
      style={style}
      data-agent={agentId}
      data-motion={motion}
      role={label ? "img" : undefined}
      aria-label={label}
      aria-hidden={label ? undefined : true}
    >
      <span className="av-ring" />
      <span className="av-face">
        {preset ? (
          size >= 140 ? <Avatar3DView avatarId={preset.id} size={size} status={motion} animated={moving} custom={weergave.avatar_custom?.[agentId]} /> : <AvatarPortrait avatarId={preset.id} size={size} custom={weergave.avatar_custom?.[agentId]} />
        ) : asset.file && !failed ? (
          <img src={`${import.meta.env.BASE_URL}agents/${asset.file}`} alt="" draggable={false} onError={() => setFailed(true)} />
        ) : (
          <Fallback agentId={agentId} />
        )}
      </span>
      {motion === "fout" && (
        <span className="av-badge fout">
          <TriangleAlert size={Math.max(10, Math.round(size * 0.24))} />
        </span>
      )}
      {motion === "voltooid" && (
        <span className="av-badge klaar">
          <Check size={Math.max(10, Math.round(size * 0.24))} />
        </span>
      )}
      {motion === "gepauzeerd" && (
        <span className="av-badge pauze">
          <OctagonPause size={Math.max(10, Math.round(size * 0.24))} />
        </span>
      )}
    </span>
  );
}
