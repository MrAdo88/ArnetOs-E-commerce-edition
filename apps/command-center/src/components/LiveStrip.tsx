import { useCallback } from "react";
import { useApp } from "../App";
import { usePolled } from "../lib/hooks";
import { aiProvider } from "../lib/rules";
import { useAiStatus } from "../pages/Dashboard";

/**
 * Live statusbalk bovenaan (B181, ontwerp B). Alleen echte gegevens: de gekozen AI en of die klaar is,
 * lopend werk van agents en wat op jouw akkoord wacht. Onbekend = "…", nooit een verzonnen 0.
 * Elk onderdeel is een knop naar de plek waar je er iets aan doet.
 */
export function LiveStrip() {
  const { backend, settings, pendingApprovals, navigate } = useApp();
  const ai = useAiStatus();
  const work = usePolled(useCallback(() => backend.workList(), [backend]), 4000);
  const busy = work.data ? work.data.filter((w) => w.parent_id === null && ["QUEUED", "RUNNING", "VERIFYING"].includes(w.state)).length : null;
  const label = aiProvider(ai.provider)?.label ?? ai.provider;
  const model = settings?.ai_model?.trim() || "standaardmodel";
  const aiTone = ai.aiReady === null ? "wait" : ai.aiReady ? "ok" : "warn";
  return (
    <section className="live-strip" aria-label="Live status">
      <button type="button" className={`ls-item ${aiTone}`} onClick={() => navigate("settings", "ai-aanbieder")} title={ai.aiNote}>
        <i aria-hidden /> AI: {label} · {model}
        {ai.aiReady === false && <span className="ls-note"> — {ai.aiNote}</span>}
      </button>
      <button type="button" className={`ls-item ${busy ? "ok" : "idle"}`} onClick={() => navigate("tasks")}>
        <i aria-hidden /> {busy === null ? "Werk: …" : busy === 0 ? "Geen agent bezig" : `${busy} opdracht(en) bezig`}
      </button>
      <button type="button" className={`ls-item ${pendingApprovals ? "warn" : "idle"}`} onClick={() => navigate("approvals")}>
        <i aria-hidden /> {pendingApprovals === null ? "Akkoord: …" : pendingApprovals === 0 ? "Niets wacht op jou" : `${pendingApprovals} wacht(en) op jouw akkoord`}
      </button>
    </section>
  );
}
