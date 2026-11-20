import { useCallback, useState } from "react";
import { RefreshCw } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { formatDateTime } from "../lib/format";
import { usePolled } from "../lib/hooks";
import type { AiRegisterEntry, AiRegisterStatus } from "../lib/types";

/**
 * Instellingen → AI-modellen (B208 fase 3): welke AI kan ARNET nu echt gebruiken?
 * Het overzicht komt uit het modelregister in de kern en doet zelf geen netwerkverzoek. "Controleren"
 * test één aanbieder gratis (alleen de lijst met modellen; er wordt geen tekst geschreven).
 * Eerlijk: alleen "Werkt" is echt gecontroleerd. "Gekoppeld, nog niet gecontroleerd" is geen "werkt".
 */
const STATUS: Record<AiRegisterStatus, { text: string; tone: "ok" | "warn" | "" }> = {
  AVAILABLE: { text: "Werkt", tone: "ok" },
  UNVERIFIED: { text: "Gekoppeld, nog niet gecontroleerd", tone: "" },
  UNCONFIGURED: { text: "Niet gekoppeld", tone: "" },
  OFFLINE: { text: "Niet bereikbaar", tone: "warn" },
  AUTH_FAILED: { text: "Sleutel geweigerd", tone: "warn" },
  QUOTA_EXCEEDED: { text: "Tegoed of limiet op", tone: "warn" },
  BUDGET_BLOCKED: { text: "Budget bereikt", tone: "warn" },
  CAPABILITY_MISMATCH: { text: "Past niet bij de taak", tone: "warn" },
  DISABLED: { text: "Uitgezet", tone: "" },
};

export function AiRegister() {
  const { backend } = useApp();
  const list = usePolled(useCallback(() => backend.aiRegisterOverview(), [backend]), 15000);
  const [busy, setBusy] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  // Uitkomst van "Controleren" meteen tonen, ook vóór de volgende verversing.
  const [checked, setChecked] = useState<Record<string, AiRegisterEntry>>({});
  const rows = (list.data ?? []).map((e) => checked[e.provider] ?? e);
  const linked = rows.filter((e) => e.status !== "UNCONFIGURED");

  const verify = async (providers: string[]) => {
    setError(null);
    for (const p of providers) {
      setBusy(p);
      try {
        const e = await backend.aiRegisterVerify(p);
        setChecked((c) => ({ ...c, [p]: e }));
      } catch (e) {
        setError(errorText(e));
      }
    }
    setBusy(null);
    list.reload();
  };

  return (
    <section className="card" aria-label="AI-modellen">
      <h2>AI-modellen: wat werkt nu</h2>
      <p className="muted">
        Een agent krijgt alleen een taak bij een AI die gekoppeld is. Werkt de AI van een agent niet, dan neemt een andere gekoppelde AI het over: gratis Ollama en
        de AI die jij hierboven hebt gekozen altijd, een andere betaalde AI alleen als jij dat bij die agent hebt toegestaan. Heeft een agent een geldbudget, dan neemt
        geen betaalde AI het over. Controleren is gratis.
      </p>
      {list.error && <p className="error">{list.error}</p>}
      {error && <p className="error">{error}</p>}
      <ul className="plain-list" aria-label="AI-aanbieders">
        {rows.map((e) => {
          const st = STATUS[e.status] ?? STATUS.UNVERIFIED;
          return (
            <li key={e.provider} className="row" style={{ justifyContent: "space-between", gap: 12, padding: "8px 0", borderBottom: "1px solid var(--border)", flexWrap: "wrap" }}>
              <span style={{ flex: "1 1 260px", minWidth: 0 }}>
                <b>{e.label}</b> <span className={`ac-pill ${st.tone}`}>{st.text}</span>
                <br />
                <span className="muted small">
                  {e.message}
                  {e.models.length > 0 && ` · ${e.models.length} model${e.models.length === 1 ? "" : "len"}`}
                  {e.checked_at && ` · gecontroleerd ${formatDateTime(e.checked_at)}`}
                </span>
              </span>
              <button type="button" className="btn small" disabled={busy !== null || e.status === "UNCONFIGURED"} onClick={() => void verify([e.provider])} aria-label={`${e.label} controleren`}>
                <RefreshCw size={15} aria-hidden /> {busy === e.provider ? "Bezig…" : "Controleren"}
              </button>
            </li>
          );
        })}
      </ul>
      <div className="row" style={{ marginTop: 12 }}>
        <button type="button" className="btn" disabled={busy !== null || linked.length === 0} onClick={() => void verify(linked.map((e) => e.provider))}>
          <RefreshCw size={16} aria-hidden /> Alles wat gekoppeld is controleren
        </button>
      </div>
    </section>
  );
}
