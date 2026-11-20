import { usePortraitMode } from "../lib/aria25d/preference";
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
 * De assistent als figuur: het portret van ARIA (aangeleverd door de founder, public/agents/aria.webp).
 * `state` toont de echte toestand: rustig ademen, een gloed bij "denkt", grijs bij "offline".
 * De beweging stopt bij "minder beweging".
 */
export function AssistantFigure({ size = 220, state = "rust" }: { size?: number; state?: "rust" | "denkt" | "offline" }) {
  return (
    <span className={`aria-figure ${state}`} style={{ width: size, height: size }} aria-hidden>
      <span className="aria-halo" />
      <img className="aria-portrait" src={`${import.meta.env.BASE_URL}brand/aria-teamleider.webp`} alt="" draggable={false} />
    </span>
  );
}

/** Klein rond gezicht van ARIA (rechterbalk, gesprek). */
export function AriaFace({ size = 30 }: { size?: number }) {
  const mode=usePortraitMode();
  const image=(mode==="2d" || mode==="2.5d")?"aria25d/portrait.webp":"brand/aria-gezicht.webp";
  return <img className="aria-face" src={`${import.meta.env.BASE_URL}${image}`} alt="" width={size} height={size} draggable={false} aria-hidden />;
}
