import { useState } from "react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import type { Page } from "../lib/navigatie";
import type { CommandOutcome, CommandProposal } from "../lib/types";

/** Pagina waar een uitgevoerde opdracht zijn concept zet (zelfde als de opdrachtbalk bij Agents). */
export const OUTCOME_PAGE: Record<string, Page> = {
  Facturen: "invoices",
  Groei: "growth",
  Klantenservice: "support",
};

/**
 * Opdracht of vraag aan de assistent (B73). Zelfde kern als de opdrachtbalk (B55): eerst begrijpen,
 * dan pas na een klik uitvoeren; er wordt alleen een concept gemaakt, nooit iets verstuurd.
 */
export function useCommand() {
  const { backend } = useApp();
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
  return {
    busy,
    proposal,
    outcome,
    error,
    understand: (text: string) =>
      run(async () => {
        setOutcome(null);
        setProposal(null);
        setProposal(await backend.commandInterpret(text));
      }),
    execute: () =>
      run(async () => {
        if (!proposal?.plan) return;
        setOutcome(await backend.commandExecute(proposal.plan));
        setProposal(null);
      }),
    cancel: () => setProposal(null),
    reset: () => {
      setProposal(null);
      setOutcome(null);
      setError(null);
    },
  };
}

export function CommandResult({ cmd }: { cmd: ReturnType<typeof useCommand> }) {
  const { navigate } = useApp();
  const page = cmd.outcome ? OUTCOME_PAGE[cmd.outcome.page] : undefined;
  return (
    <>
      {cmd.error && (
        <p className="error-text" role="alert">
          {cmd.error}
        </p>
      )}
      {cmd.proposal && !cmd.proposal.plan && (
        <p className="answer" role="status">
          {cmd.proposal.summary}
        </p>
      )}
      {cmd.proposal?.plan && (
        <div className="signal" role="note">
          <div>
            <p>
              <strong>Dit gaat er gebeuren:</strong> {cmd.proposal.summary}
            </p>
            <div className="row" style={{ marginTop: 8 }}>
              <button className="btn primary small" disabled={cmd.busy} onClick={cmd.execute}>
                Uitvoeren
              </button>
              <button className="btn ghost small" disabled={cmd.busy} onClick={cmd.cancel}>
                Annuleren
              </button>
            </div>
          </div>
        </div>
      )}
      {cmd.outcome && (
        <p className="ok-text" role="status">
          {cmd.outcome.message}{" "}
          {page && (
            <button className="btn ghost small" onClick={() => navigate(page)}>
              Bekijk bij {cmd.outcome.page}
            </button>
          )}
        </p>
      )}
    </>
  );
}

/**
 * De assistent als figuur (eigen tekening, B73): een rustige, abstracte gestalte met vizier.
 * `state` toont de echte toestand; de beweging stopt bij "minder beweging".
 */
export function AssistantFigure({ size = 220, state = "rust" }: { size?: number; state?: "rust" | "denkt" | "offline" }) {
  return (
    <svg className={`aria-figure ${state}`} width={size} height={size} viewBox="0 0 300 300" aria-hidden>
      <defs>
        <radialGradient id="aria-halo" cx=".5" cy=".5" r=".5">
          <stop offset="0" stopColor="#60a5fa" stopOpacity=".42" />
          <stop offset="1" stopColor="#60a5fa" stopOpacity="0" />
        </radialGradient>
        <radialGradient id="aria-face" cx=".42" cy=".35" r=".7">
          <stop offset="0" stopColor="#e0eaff" />
          <stop offset=".6" stopColor="#a5b4fc" />
          <stop offset="1" stopColor="#6366f1" />
        </radialGradient>
        <linearGradient id="aria-body" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stopColor="#1e3a8a" />
          <stop offset="1" stopColor="#0b1220" />
        </linearGradient>
      </defs>
      <circle className="aria-halo" cx="150" cy="140" r="140" fill="url(#aria-halo)" />
      <circle cx="150" cy="140" r="112" fill="none" stroke="#60a5fa" strokeOpacity=".35" strokeWidth="1.5" />
      <circle className="aria-orbit" cx="150" cy="140" r="92" fill="none" stroke="#8b5cf6" strokeOpacity=".3" strokeWidth="1" strokeDasharray="4 6" />
      <path d="M60 300 Q66 205 150 198 Q234 205 240 300 Z" fill="url(#aria-body)" stroke="#60a5fa" strokeOpacity=".7" strokeWidth="2" />
      <path d="M150 235 L135 268 H143 L150 252 L157 268 H165 Z" fill="#93c5fd" />
      <g className="aria-head">
        <ellipse cx="150" cy="122" rx="48" ry="56" fill="url(#aria-face)" />
        <path d="M102 118 Q100 62 150 60 Q204 62 198 120 Q186 84 150 84 Q116 86 102 118Z" fill="#c7d2fe" />
        <rect x="114" y="116" width="72" height="16" rx="8" fill="#0b1b4a" />
        <rect className="aria-visor" x="120" y="121" width="60" height="6" rx="3" fill={state === "offline" ? "#64748b" : "#7dd3fc"} />
      </g>
    </svg>
  );
}
