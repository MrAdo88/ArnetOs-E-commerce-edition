import { useMemo, useState, type ReactNode } from "react";
import { Check, RefreshCw } from "lucide-react";
import { classifyModels, MODEL_TABS, modelsFor, type ModelCategory } from "../lib/modelCatalog";

/**
 * Modelkiezer (B179): modellen als kaarten in plaats van een modelnaam intypen.
 * De lijst komt uit echte ontdekking (zie modelCatalog.ts); zonder lijst toont hij eerlijk waarom en een knop
 * om te zoeken. Zelf een naam invullen kan nog onder "Geavanceerd" (children).
 */
export function ModelPicker({
  provider,
  providerLabel,
  models,
  message,
  ok,
  checkedAt,
  value,
  busy,
  onPick,
  onDiscover,
  children,
}: {
  provider: string;
  providerLabel: string;
  /** null = nog niet gezocht. */
  models: string[] | null;
  message: string | null;
  ok: boolean | null;
  checkedAt: Date | null;
  value: string;
  busy: boolean;
  onPick: (id: string) => void;
  onDiscover: () => void;
  children?: ReactNode;
}) {
  const info = useMemo(() => classifyModels(provider, models ?? []), [provider, models]);
  const counts = useMemo(() => Object.fromEntries(MODEL_TABS.map(([t]) => [t, modelsFor(t, info).length])) as Record<ModelCategory, number>, [info]);
  const [tab, setTab] = useState<ModelCategory | null>(null);
  const shown = tab ?? (counts.aanbevolen ? "aanbevolen" : "alle");
  const list = modelsFor(shown, info);
  const current = value.trim();
  const missing = current && models && models.length > 0 && !info.some((m) => m.id === current);
  const time = checkedAt ? checkedAt.toLocaleTimeString("nl-NL", { hour: "2-digit", minute: "2-digit" }) : null;

  return (
    <div className="mk" role="group" aria-label="Model kiezen">
      <div className="mk-head">
        <h3>Kies een model</h3>
        <span className="mk-now">
          {current ? (
            <>
              In gebruik: <b>{current}</b>
            </>
          ) : provider === "ollama" ? (
            "Standaard: het eerste model in Ollama"
          ) : (
            "Nog geen model gekozen"
          )}
        </span>
        <button type="button" className="btn primary small" disabled={busy} onClick={onDiscover}>
          <RefreshCw size={14} aria-hidden /> {models === null ? "Modellen zoeken" : "Opnieuw zoeken"}
        </button>
      </div>

      {models && models.length > 0 ? (
        <>
          <div className="mk-tabs" role="toolbar" aria-label="Soort model">
            {MODEL_TABS.map(([t, label]) => (
              <button
                key={t}
                type="button"
                className={`mk-tab${shown === t ? " on" : ""}`}
                aria-pressed={shown === t}
                disabled={counts[t] === 0}
                onClick={() => setTab(t)}
              >
                {label} <span className="mk-count">{counts[t]}</span>
              </button>
            ))}
          </div>
          <div className="mk-grid" role="radiogroup" aria-label={`Modellen van ${providerLabel}`}>
            {list.map((m) => {
              const sel = m.id === current;
              return (
                <button
                  key={m.id}
                  type="button"
                  role="radio"
                  aria-checked={sel}
                  className={`mk-card${sel ? " sel" : ""}${m.chat ? "" : " nochat"}`}
                  disabled={busy}
                  onClick={() => onPick(m.id)}
                >
                  <span className="mk-name">{m.id}</span>
                  <span className="mk-badges">
                    <span className={`mk-b ${m.cost === "gratis" ? "free" : m.cost === "per-gebruik" ? "paid" : ""}`}>
                      {m.cost === "gratis" ? "Gratis · deze computer" : m.cost === "per-gebruik" ? "Kosten per gebruik" : "Eigen server"}
                    </span>
                    {m.recommended && <span className="mk-b rec">Aanbevolen voor ARIA</span>}
                    {m.tags.includes("snel") && <span className="mk-b">Snel</span>}
                    {m.tags.includes("slim") && <span className="mk-b">Slim</span>}
                    {m.tags.includes("code") && <span className="mk-b">Code</span>}
                    {m.tags.includes("spraak") && <span className="mk-b">Spraak</span>}
                    {!m.chat && <span className="mk-b warn">Niet om mee te chatten</span>}
                  </span>
                  {sel && (
                    <span className="mk-sel">
                      <Check size={13} aria-hidden /> Gekozen
                    </span>
                  )}
                </button>
              );
            })}
          </div>
          {missing && (
            <p className="mk-missing" role="note">
              Je huidige model <b>{current}</b> staat niet in de lijst van {providerLabel}: misschien heeft je sleutel er geen toegang (meer) toe. Kies
              hierboven een model.
            </p>
          )}
          <p className="mk-src">
            <i aria-hidden /> {info.length} model(len) opgehaald bij {providerLabel}
            {time ? ` om ${time}` : ""} · alleen modellen waar je toegang toe hebt · indeling is een ARNET-schatting op de naam
          </p>
        </>
      ) : (
        <p className={`mk-empty${ok === false ? " bad" : ""}`} role="status">
          {busy ? "Modellen zoeken…" : message ?? `Nog niet gezocht. Klik op "Modellen zoeken" om de modellen van ${providerLabel} te zien.`}
        </p>
      )}

      {children && (
        <details className="mk-adv">
          <summary>Geavanceerd: modelnaam zelf invullen</summary>
          {children}
        </details>
      )}
    </div>
  );
}
