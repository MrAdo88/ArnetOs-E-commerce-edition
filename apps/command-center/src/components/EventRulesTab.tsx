import { useCallback, useState } from "react";
import { Pause, Play, Plus, RefreshCw, ShieldCheck, Sparkles, Trash2, Zap } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { formatDateTime, parseEuroInput } from "../lib/format";
import { usePolled } from "../lib/hooks";
import type { EventActionKind, EventTriggerKind, NewEventRule } from "../lib/types";

const TRIGGERS: { id: EventTriggerKind; label: string; unit: "stuks" | "dagen" | "euro" | "geen"; defaultVal: string }[] = [
  { id: "factuur_vervallen", label: "Verkoopfactuur te laat (dagen)", unit: "dagen", defaultVal: "7" },
  { id: "inkoop_vervallen", label: "Inkoopfactuur te laat (dagen)", unit: "dagen", defaultVal: "1" },
  { id: "voorraad_laag", label: "Productvoorraad laag (stuks)", unit: "stuks", defaultVal: "5" },
  { id: "saldo_laag", label: "Vrij besteedbaar saldo onder (€)", unit: "euro", defaultVal: "1500" },
  { id: "crm_opvolging", label: "Verstuurde offerte verloopt", unit: "geen", defaultVal: "0" },
  { id: "dagomzet_doel", label: "Webshop-dagomzet bereikt (€)", unit: "euro", defaultVal: "500" },
];

const ACTIONS: { id: EventActionKind; label: string }[] = [
  { id: "melding", label: "Melding sturen" },
  { id: "taak", label: "Interne agent-taak aanmaken" },
  { id: "goedkeuring", label: "Voorstel klaarzetten bij Goedkeuringen" },
];

const PRESETS: { label: string; rule: NewEventRule }[] = [
  {
    label: "Factuur > 7 dagen te laat → Goedkeuring",
    rule: {
      title: "Vervallen factuur opvolgen",
      trigger_kind: "factuur_vervallen",
      threshold_value: 7,
      action_kind: "goedkeuring",
      target_agent_id: "finance",
      action_note: "Zet een vriendelijke betalingsherinnering klaar voor akkoord.",
      cooldown_hours: 72,
    },
  },
  {
    label: "Vrij saldo < €1.500 → Melding",
    rule: {
      title: "Cashflow-buffer bewaken",
      trigger_kind: "saldo_laag",
      threshold_value: 150_000,
      action_kind: "melding",
      target_agent_id: "ceo",
      action_note: "Controleer open facturen en vaste lasten in de Cashflow-radar.",
      cooldown_hours: 48,
    },
  },
  {
    label: "Voorraad ≤ 5 stuks → Taak Dropshipping",
    rule: {
      title: "Lage voorraad signaleren",
      trigger_kind: "voorraad_laag",
      threshold_value: 5,
      action_kind: "taak",
      target_agent_id: "dropshipping",
      action_note: "Maak een intern bijbestel-advies zonder te bestellen.",
      cooldown_hours: 48,
    },
  },
  {
    label: "Offerte verloopt → Melding",
    rule: {
      title: "Verlopen offerte opvolgen",
      trigger_kind: "crm_opvolging",
      threshold_value: 0,
      action_kind: "melding",
      target_agent_id: "ceo",
      action_note: "Neem contact op met de klant over de verstuurde offerte.",
      cooldown_hours: 24,
    },
  },
];

export function EventRulesTab() {
  const { backend, onChange } = useApp();
  const rules = usePolled(useCallback(() => backend.eventRulesList(), [backend]), 15000);
  const runs = usePolled(useCallback(() => backend.eventRulesRuns(30), [backend]), 15000);
  const agents = usePolled(useCallback(() => backend.listAgents(), [backend]));

  const [title, setTitle] = useState("");
  const [trigger, setTrigger] = useState<EventTriggerKind>("factuur_vervallen");
  const [thresholdInput, setThresholdInput] = useState("7");
  const [action, setAction] = useState<EventActionKind>("melding");
  const [agentId, setAgentId] = useState("ceo");
  const [note, setNote] = useState("");
  const [cooldown, setCooldown] = useState("24");
  const [busy, setBusy] = useState(false);
  const [feedback, setFeedback] = useState<{ ok: boolean; text: string } | null>(null);

  const meta = TRIGGERS.find((t) => t.id === trigger) ?? TRIGGERS[0];

  const onSelectTrigger = (next: EventTriggerKind) => {
    setTrigger(next);
    const m = TRIGGERS.find((t) => t.id === next);
    if (m) setThresholdInput(m.defaultVal);
  };

  const handleCreate = async (e: React.FormEvent) => {
    e.preventDefault();
    let thresholdValue = 0;
    if (meta.unit === "euro") {
      const parsed = parseEuroInput(thresholdInput);
      if (parsed === undefined || parsed === null || parsed < 0) {
        setFeedback({ ok: false, text: "Vul een geldig eurobedrag in (bijv. 1500 of 250,00)." });
        return;
      }
      thresholdValue = parsed;
    } else if (meta.unit !== "geen") {
      const n = Number.parseInt(thresholdInput, 10);
      if (Number.isNaN(n) || n < 0) {
        setFeedback({ ok: false, text: "Vul een geldig getal (0 of hoger) in." });
        return;
      }
      thresholdValue = n;
    }
    setBusy(true);
    setFeedback(null);
    try {
      await backend.eventRuleCreate({
        title: title.trim(),
        trigger_kind: trigger,
        threshold_value: thresholdValue,
        action_kind: action,
        target_agent_id: agentId,
        action_note: note.trim(),
        cooldown_hours: Math.max(1, Math.min(720, Number.parseInt(cooldown, 10) || 24)),
      });
      setTitle("");
      setNote("");
      setFeedback({ ok: true, text: "Als-Dan regel aangemaakt en actief in de achtergrond." });
      rules.reload();
      onChange();
    } catch (err) {
      setFeedback({ ok: false, text: errorText(err) });
    } finally {
      setBusy(false);
    }
  };

  const handlePreset = async (preset: (typeof PRESETS)[number]) => {
    setBusy(true);
    setFeedback(null);
    try {
      await backend.eventRuleCreate(preset.rule);
      setFeedback({ ok: true, text: `Sjabloon '${preset.rule.title}' geactiveerd.` });
      rules.reload();
      onChange();
    } catch (err) {
      setFeedback({ ok: false, text: errorText(err) });
    } finally {
      setBusy(false);
    }
  };

  const handleEvaluateNow = async () => {
    setBusy(true);
    setFeedback(null);
    try {
      const rep = await backend.eventRulesEvaluate();
      setFeedback({
        ok: true,
        text: `${rep.evaluated_rules} regel(s) gecontroleerd: ${rep.fired_count} geactiveerd${rep.skipped_cooldown ? `, ${rep.skipped_cooldown} overgeslagen (pauzetijd)` : ""}.`,
      });
      rules.reload();
      runs.reload();
      onChange();
    } catch (err) {
      setFeedback({ ok: false, text: errorText(err) });
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="stack" role="region" aria-label="Als-Dan Bedrijfsregels">
      <div className="row between" style={{ flexWrap: "wrap", gap: 8 }}>
        <p className="lead" style={{ margin: 0 }}>
          <ShieldCheck size={16} aria-hidden className="inline-icon" /> Laat ARNET automatisch reageren op echte gebeurtenissen
          in je bedrijf. Regels doen <strong>nooit</strong> zelf betalingen of externe berichten: ze maken alleen een melding,
          interne taak of goedkeuringsvoorstel.
        </p>
        <button type="button" className="btn primary small" disabled={busy} onClick={handleEvaluateNow}>
          <RefreshCw size={14} aria-hidden /> Regels nu controleren
        </button>
      </div>

      {feedback && (
        <p className={feedback.ok ? "cm-ok" : "error-banner"} role={feedback.ok ? "status" : "alert"}>
          {feedback.text}
        </p>
      )}

      {/* 1-Klik sjablonen */}
      <section className="card">
        <div className="card-label" style={{ marginBottom: 8 }}>
          <Sparkles size={14} aria-hidden className="inline-icon" /> Snel starten met 1 klik
        </div>
        <div className="row" style={{ flexWrap: "wrap", gap: 8 }}>
          {PRESETS.map((p) => (
            <button key={p.label} type="button" className="btn ghost small" disabled={busy} onClick={() => handlePreset(p)}>
              <Plus size={14} aria-hidden /> {p.label}
            </button>
          ))}
        </div>
      </section>

      {/* Nieuwe regel aanmaken */}
      <section className="card">
        <h2 className="section-title" style={{ marginTop: 0 }}>
          <Zap size={16} aria-hidden className="inline-icon" /> Nieuwe Als-Dan regel
        </h2>
        <form onSubmit={handleCreate} className="stack">
          <div className="grid three">
            <label className="stack" style={{ gap: 4 }}>
              <span className="card-label">Naam van de regel</span>
              <input
                aria-label="Naam Als-Dan regel"
                placeholder="bijv. Factuur 14 dagen te laat"
                value={title}
                onChange={(e) => setTitle(e.target.value)}
                required
              />
            </label>
            <label className="stack" style={{ gap: 4 }}>
              <span className="card-label">ALS (voorwaarde)</span>
              <select
                aria-label="Voorwaarde Als-Dan regel"
                value={trigger}
                onChange={(e) => onSelectTrigger(e.target.value as EventTriggerKind)}
              >
                {TRIGGERS.map((t) => (
                  <option key={t.id} value={t.id}>
                    {t.label}
                  </option>
                ))}
              </select>
            </label>
            {meta.unit !== "geen" && (
              <label className="stack" style={{ gap: 4 }}>
                <span className="card-label">
                  Drempel ({meta.unit === "euro" ? "€" : meta.unit})
                </span>
                <input
                  aria-label="Drempelwaarde regel"
                  value={thresholdInput}
                  onChange={(e) => setThresholdInput(e.target.value)}
                />
              </label>
            )}
          </div>
          <div className="grid three">
            <label className="stack" style={{ gap: 4 }}>
              <span className="card-label">DAN (veilige actie)</span>
              <select aria-label="Actie Als-Dan regel" value={action} onChange={(e) => setAction(e.target.value as EventActionKind)}>
                {ACTIONS.map((a) => (
                  <option key={a.id} value={a.id}>
                    {a.label}
                  </option>
                ))}
              </select>
            </label>
            <label className="stack" style={{ gap: 4 }}>
              <span className="card-label">Agent</span>
              <select aria-label="Agent Als-Dan regel" value={agentId} onChange={(e) => setAgentId(e.target.value)}>
                {(agents.data ?? [{ id: "ceo", name: "CEO" }]).map((a) => (
                  <option key={a.id} value={a.id}>
                    {a.name}
                  </option>
                ))}
              </select>
            </label>
            <label className="stack" style={{ gap: 4 }}>
              <span className="card-label">Pauzetijd (uur)</span>
              <input
                type="number"
                min={1}
                max={720}
                aria-label="Cooldown in uren"
                value={cooldown}
                onChange={(e) => setCooldown(e.target.value)}
              />
            </label>
          </div>
          <label className="stack" style={{ gap: 4 }}>
            <span className="card-label">Extra instructie (optioneel)</span>
            <input
              aria-label="Extra instructie regel"
              placeholder="bijv. Controleer direct het betaalgedrag van deze klant"
              value={note}
              onChange={(e) => setNote(e.target.value)}
            />
          </label>
          <div>
            <button type="submit" className="btn primary" disabled={busy}>
              <Plus size={14} aria-hidden /> Regel opslaan
            </button>
          </div>
        </form>
      </section>

      {/* Lijst van regels */}
      <section className="card">
        <h2 className="section-title" style={{ marginTop: 0 }}>
          Jouw Als-Dan regels ({rules.data?.length ?? 0})
        </h2>
        {rules.data?.length ? (
          <table className="log-table">
            <thead>
              <tr>
                <th>Regel</th>
                <th>Voorwaarde</th>
                <th>Actie</th>
                <th>Geactiveerd</th>
                <th>Status</th>
                <th />
              </tr>
            </thead>
            <tbody>
              {rules.data.map((r) => (
                <tr key={r.id}>
                  <td>
                    <strong>{r.title}</strong>
                    {r.action_note && <div className="card-note">{r.action_note}</div>}
                  </td>
                  <td>{r.condition_summary}</td>
                  <td>
                    <span className="badge off">{r.action_kind}</span> · {r.target_agent_id}
                    <div className="card-note">pauze {r.cooldown_hours}u</div>
                  </td>
                  <td>
                    {r.fire_count}×
                    {r.last_fired_at && <div className="card-note">{formatDateTime(r.last_fired_at)}</div>}
                  </td>
                  <td>
                    <span className={`badge ${r.active ? "ok" : "off"}`}>{r.active ? "Actief" : "Gepauzeerd"}</span>
                  </td>
                  <td className="row nowrap" style={{ gap: 4 }}>
                    <button
                      type="button"
                      className="btn ghost small"
                      disabled={busy}
                      aria-label={r.active ? `Pauzeer regel ${r.title}` : `Hervat regel ${r.title}`}
                      onClick={async () => {
                        setBusy(true);
                        try {
                          await backend.eventRuleToggle(r.id, !r.active);
                          rules.reload();
                          onChange();
                        } catch (err) {
                          setFeedback({ ok: false, text: errorText(err) });
                        } finally {
                          setBusy(false);
                        }
                      }}
                    >
                      {r.active ? <Pause size={14} aria-hidden /> : <Play size={14} aria-hidden />}
                    </button>
                    <button
                      type="button"
                      className="btn ghost small"
                      disabled={busy}
                      aria-label={`Verwijder regel ${r.title}`}
                      onClick={async () => {
                        setBusy(true);
                        try {
                          await backend.eventRuleDelete(r.id);
                          rules.reload();
                          onChange();
                        } catch (err) {
                          setFeedback({ ok: false, text: errorText(err) });
                        } finally {
                          setBusy(false);
                        }
                      }}
                    >
                      <Trash2 size={14} aria-hidden />
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        ) : (
          <p className="muted">Nog geen Als-Dan regels ingesteld. Kies een sjabloon hierboven of maak je eigen regel.</p>
        )}
      </section>

      {/* Recente uitvoeringen */}
      {!!runs.data?.length && (
        <section className="card">
          <h2 className="section-title" style={{ marginTop: 0 }}>
            Laatste trigger-meldingen
          </h2>
          <table className="log-table">
            <thead>
              <tr>
                <th>Tijdstip</th>
                <th>Regel</th>
                <th>Signaal</th>
                <th>Uitkomst</th>
              </tr>
            </thead>
            <tbody>
              {runs.data.map((run) => (
                <tr key={run.id}>
                  <td className="nowrap">{formatDateTime(run.fired_at)}</td>
                  <td>{run.rule_title}</td>
                  <td>{run.summary}</td>
                  <td>
                    <span className="badge ok">{run.outcome}</span>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </section>
      )}
    </div>
  );
}
