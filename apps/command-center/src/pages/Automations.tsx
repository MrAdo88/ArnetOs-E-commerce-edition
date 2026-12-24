import { useCallback, useEffect, useState } from "react";
import { CalendarClock, Zap } from "lucide-react";
import { useApp } from "../App";
import { EventRulesTab } from "../components/EventRulesTab";
import { errorText } from "../lib/api";
import { formatCents, formatDateTime } from "../lib/format";
import { usePolled } from "../lib/hooks";
import type { Automation, AutomationRun, CatchUp, ConceptKeuze, EventKind, EventMailConcept, EventMailStatus, EventMailWork, EventSuggestion, NewAutomation, RunState, ScheduleKind, WorkflowSuggestion } from "../lib/types";

// Planner (B89): terugkerende en geplande taken. Elke uitvoering is een gewone werkstroom met
// dezelfde rechten, goedkeuringen en budgetten; een planning geeft nooit extra rechten.

export const RUN_STATE: Record<RunState, { label: string; tone: string }> = {
  gepland: { label: "Gepland", tone: "planned" },
  bezig: { label: "Bezig", tone: "planned" },
  wacht_op_goedkeuring: { label: "Wacht op goedkeuring", tone: "demo" },
  geblokkeerd: { label: "Geblokkeerd", tone: "demo" },
  geslaagd: { label: "Geslaagd", tone: "ok" },
  mislukt: { label: "Niet gelukt", tone: "danger" },
  onzeker: { label: "Onzeker", tone: "demo" },
  overgeslagen: { label: "Overgeslagen", tone: "off" },
  geannuleerd: { label: "Geannuleerd", tone: "off" },
};

const KINDS: [ScheduleKind, string][] = [
  ["dagelijks", "Iedere dag"],
  ["werkdagen", "Iedere werkdag"],
  ["wekelijks", "Wekelijks"],
  ["maandelijks", "Maandelijks"],
  ["eenmalig", "Eenmalig"],
];
const DAYS = ["ma", "di", "wo", "do", "vr", "za", "zo"];
const CATCH_UP: [CatchUp, string][] = [
  ["een_keer", "Eén keer inhalen"],
  ["overslaan", "Overslaan"],
  ["beperkt", "Beperkt inhalen (max. 3, één tegelijk)"],
];

/** Kosten eerlijk: onbekend is geen €0. */
export function runCost(r: AutomationRun): string {
  return r.cost_cents === null ? "kosten onbekend" : formatCents(r.cost_cents);
}

/** Standaard de eerste actieve agent uit het eigen team (B100: geen vaste agentnaam). */
function emptyForm(timezone: string, agentId = ""): NewAutomation {
  return {
    title: "",
    instruction: "",
    agent_id: agentId,
    schedule: { kind: "werkdagen", time: "08:00", days: [1], day_of_month: 1, date: "" },
    timezone,
    catch_up: "een_keer",
    max_cost_cents: null,
    concept: GEEN_CONCEPT,
  };
}

/** B409: standaard alleen bewaren bij Taken, zoals voorheen. */
const GEEN_CONCEPT: ConceptKeuze = { soort: "", aan: "", app: "" };

function Runs({ id }: { id: number }) {
  const { backend } = useApp();
  const runs = usePolled(useCallback(() => backend.automationRuns(id), [backend, id]), 5000);
  if (!runs.data?.length) return <p className="muted">Nog geen uitvoeringen.</p>;
  return (
    <ul className="stack" aria-label="Geschiedenis">
      {runs.data.map((r) => (
        <li key={r.id}>
          <span className={`badge ${RUN_STATE[r.state].tone}`}>{RUN_STATE[r.state].label}</span>{" "}
          {r.scheduled_for.endsWith("#nu") ? `Handmatig, ${formatDateTime(r.started_at ?? "")}` : formatDateTime(r.scheduled_for)} · {runCost(r)}
          {r.error && <div className="muted">{r.error}</div>}
          {r.concept_note && (
            <div className={r.concept_action_id ? "ok-text" : "muted"} role="note" aria-label="Concept">
              Mailconcept: {r.concept_note}
            </div>
          )}
          {r.result && (
            <details>
              <summary>Resultaat</summary>
              <div style={{ whiteSpace: "pre-wrap" }}>{r.result}</div>
            </details>
          )}
        </li>
      ))}
    </ul>
  );
}

/**
 * B348: vanzelf na een gebeurtenis (factuur betaald, offerte geaccepteerd, nieuwe klant). Standaard uit; er wordt alleen een
 * conceptopdracht voor één specialist klaargezet. Versturen gaat altijd via Goedkeuringen.
 */
const MAIL_APP: Record<string, string> = { google: "Gmail", microsoft: "Outlook" };

// Zelfde standen als gebeurtenissen::kaart_stand; bij afgewezen en mislukt mag er een nieuwe kaart.
const MAIL_STATUS: Record<EventMailStatus, { label: string; tone: string }> = {
  wordt_klaargezet: { label: "wordt klaargezet", tone: "off" },
  wacht_op_goedkeuring: { label: "wacht op goedkeuring (nog niet verstuurd)", tone: "off" },
  goedgekeurd: { label: "goedgekeurd, wordt verstuurd", tone: "off" },
  bezig: { label: "wordt verstuurd", tone: "off" },
  gedaan: { label: "verstuurd", tone: "ok" },
  onzeker: { label: "onzeker of hij verstuurd is: kijk in je verzonden mail", tone: "off" },
  mislukt: { label: "mislukt, niet verstuurd", tone: "off" },
  afgewezen: { label: "afgewezen, niet verstuurd", tone: "off" },
  onbekend: { label: "stand onbekend", tone: "off" },
};

/** B355: de mailtekst van afgerond gebeurteniswerk als goedkeuringskaart klaarzetten. Er wordt niets verstuurd. */
function EventMail() {
  const { backend } = useApp();
  const list = usePolled(useCallback(() => backend.eventMailWork(), [backend]), 10000);
  const [form, setForm] = useState<(EventMailConcept & { app: string }) | null>(null);
  const [note, setNote] = useState<{ ok: boolean; text: string } | null>(null);
  const [busy, setBusy] = useState(false);
  if (!list.data || list.data.length === 0) return null;
  const open = async (w: EventMailWork) => {
    setNote(null);
    setForm(null);
    try {
      const c = await backend.eventMailConcept(w.work_id);
      setForm({ ...c, app: c.apps[0] ?? "" });
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    }
  };
  const send = async () => {
    if (!form) return;
    setBusy(true);
    setNote(null);
    try {
      await backend.eventMailPropose(form.work_id, form.app, form.to, form.subject, form.body);
      setForm(null);
      setNote({ ok: true, text: "Staat bij Goedkeuringen; er is nog niets verstuurd." });
      list.reload();
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };
  const ready = list.data.filter((w) => w.state === "COMPLETED" && (!w.mail_status || w.mail_status === "afgewezen" || w.mail_status === "mislukt"));
  const sendBundle = async () => {
    setBusy(true);
    setNote(null);
    setForm(null);
    try {
      const res = await backend.eventMailProposeBundle();
      const parts = [
        res.queued > 0
          ? `${res.queued} concept${res.queued === 1 ? "" : "en"} klaargezet bij Goedkeuringen; er is nog niets verstuurd.`
          : "Geen volledige concepten kunnen klaarzetten.",
      ];
      if (res.skipped.length > 0) parts.push(`Overgeslagen (${res.skipped.length}): ${res.skipped.slice(0, 3).join(" · ")}`);
      setNote({ ok: res.queued > 0, text: parts.join(" ") });
      list.reload();
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };
  const stand = (w: EventMailWork) =>
    w.state === "COMPLETED" ? "klaar" : w.state === "FAILED" ? "mislukt" : w.state === "CANCELLED" ? "geannuleerd" : "nog bezig";
  return (
    <div className="stack" role="group" aria-label="Werk uit een gebeurtenis">
      <div className="row between wrap">
        <h3>Werk uit een gebeurtenis</h3>
        {ready.length >= 2 && (
          <button type="button" className="btn primary small" disabled={busy} onClick={() => void sendBundle()}>
            Alle klare concepten naar Goedkeuringen zetten ({ready.length})
          </button>
        )}
      </div>
      <p className="muted small">
        Klik op "Als mail klaarzetten" om de tekst te lezen en aan te passen. Daarna staat de mail bij Goedkeuringen en gaat hij pas weg als jij hem
        goedkeurt. Per werk staat er hooguit één mail open; is die afgewezen of mislukt, dan kun je opnieuw een mail klaarzetten.
      </p>
      <ul className="cm-list">
        {list.data.map((w) => (
          <li key={w.run_id} className="row" aria-label={`Werk ${w.name}`}>
            <strong>{w.name}</strong>
            <span className="muted small">
              werk #{w.work_id}: {stand(w)}
            </span>
            {w.mail_status && (
              <span className={`sw-st ${MAIL_STATUS[w.mail_status].tone}`}>
                mail{w.mail_action_id ? ` #${w.mail_action_id}` : ""}: {MAIL_STATUS[w.mail_status].label}
              </span>
            )}
            {w.state === "COMPLETED" && (!w.mail_status || w.mail_status === "afgewezen" || w.mail_status === "mislukt") && (
              <button className="btn" disabled={busy} onClick={() => void open(w)}>
                {w.mail_status ? "Opnieuw als mail klaarzetten" : "Als mail klaarzetten"}
              </button>
            )}
          </li>
        ))}
      </ul>
      {form && (
        <div className="card stack" role="form" aria-label="Mail klaarzetten">
          {form.apps.length > 1 && (
            <label className="field">
              <span>Versturen met</span>
              <select aria-label="Versturen met" value={form.app} onChange={(e) => setForm({ ...form, app: e.target.value })}>
                {form.apps.map((a) => (
                  <option key={a} value={a}>
                    {MAIL_APP[a] ?? a}
                  </option>
                ))}
              </select>
            </label>
          )}
          <label className="field">
            <span>Aan</span>
            <input aria-label="Ontvanger" type="email" value={form.to} onChange={(e) => setForm({ ...form, to: e.target.value })} />
          </label>
          <label className="field">
            <span>Onderwerp</span>
            <input aria-label="Onderwerp" maxLength={200} value={form.subject} onChange={(e) => setForm({ ...form, subject: e.target.value })} />
          </label>
          <label className="field">
            <span>Tekst</span>
            <textarea aria-label="Tekst van de mail" rows={8} value={form.body} onChange={(e) => setForm({ ...form, body: e.target.value })} />
          </label>
          <p className="muted small">Lees de tekst na en pas hem aan waar nodig. Woorden tussen [haken] vul je eerst zelf in.</p>
          <div className="row">
            <button className="btn primary" disabled={busy || !form.to.trim() || !form.subject.trim() || !form.body.trim()} onClick={() => void send()}>
              Klaarzetten voor goedkeuring
            </button>
            <button className="btn ghost" disabled={busy} onClick={() => setForm(null)}>
              Annuleren
            </button>
          </div>
        </div>
      )}
      {note && (
        <p className={note.ok ? "ok-text" : "error-text"} role={note.ok ? "status" : "alert"}>
          {note.text}
        </p>
      )}
    </div>
  );
}

export function BusinessEvents() {
  const { backend } = useApp();
  const agents = usePolled(useCallback(() => backend.listAgents(), [backend]));
  const selfDone = usePolled(useCallback(() => backend.selfDoneToday(), [backend]), 15000);
  const suggestions = usePolled(useCallback(() => backend.eventSuggestions(), [backend]), 15000);
  const agentName = (id: string) => (agents.data ?? []).find((a) => a.id === id)?.name ?? id;
  const [kinds, setKinds] = useState<EventKind[] | null>(null);
  const [max, setMax] = useState<Record<string, string>>({});
  const [note, setNote] = useState<{ ok: boolean; text: string } | null>(null);
  const [pauseBusy, setPauseBusy] = useState(false);
  const [recheckBusy, setRecheckBusy] = useState(false);
  const [sugBusy, setSugBusy] = useState(false);
  useEffect(() => {
    void backend
      .eventKinds()
      .then((k) => {
        setKinds(k);
        setMax(Object.fromEntries(k.map((x) => [x.kind, String(x.max_per_day)])));
      })
      .catch(() => setKinds(null));
  }, [backend]);
  if (!kinds) return null;
  const save = async (k: EventKind, enabled: boolean, onlyLimit = false) => {
    setNote(null);
    try {
      const c = await backend.eventKindSet(k.kind, enabled, Number(max[k.kind] ?? k.max_per_day));
      setKinds((all) => (all ?? []).map((x) => (x.kind === c.kind ? c : x)));
      suggestions.reload();
      setNote({
        ok: true,
        text: onlyLimit ? `${c.name}: daglimiet ${c.max_per_day} bewaard.` : enabled ? `${c.name}: aan. Vanaf nu zet ARNET daarbij een opdracht klaar.` : `${c.name}: uit.`,
      });
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    }
  };
  const activateSuggestion = async (s: EventSuggestion) => {
    setSugBusy(true);
    setNote(null);
    try {
      if (s.kind === "lage_voorraad") {
        await backend.eventConfigSet(true, s.max_per_day);
      } else {
        const c = await backend.eventKindSet(s.kind, true, s.max_per_day);
        setKinds((all) => (all ?? []).map((x) => (x.kind === c.kind ? c : x)));
      }
      suggestions.reload();
      setNote({
        ok: true,
        text: `${s.name}: aangezet (hooguit ${s.max_per_day} per dag). ARNET zet alleen concepten of voorstellen klaar; niets gaat weg zonder jouw goedkeuring.`,
      });
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    } finally {
      setSugBusy(false);
    }
  };
  const dismissSuggestion = async (s: EventSuggestion) => {
    setSugBusy(true);
    setNote(null);
    try {
      await backend.automationSuggestionDismiss(s.key);
      suggestions.reload();
      setNote({ ok: true, text: `Voorstel "${s.name}" genegeerd.` });
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    } finally {
      setSugBusy(false);
    }
  };
  return (
    <section className="card stack" role="region" aria-label="Vanzelf na een gebeurtenis">
      <h2 className="section-title">Vanzelf na een gebeurtenis</h2>
      <p className="muted">
        Kies waarbij ARNET zelf een specialist aan het werk zet. De specialist schrijft alleen een mailtekst (bijvoorbeeld een bedankmail). Is die
        klaar, dan staat het werk hieronder; met "Als mail klaarzetten" lees en verbeter je de tekst en zet je hem bij Goedkeuringen. ARNET verstuurt niets zonder jouw goedkeuring. Alleen wat
        gebeurt nadat je iets aanzet telt, per factuur, offerte of klant één keer. Werkt alleen zolang ARNET of de achtergronddienst draait; de
        noodstop geldt altijd.
      </p>
      {suggestions.data && suggestions.data.length > 0 && (
        <div className="card stack" role="region" aria-label="Voorstellen voor gebeurtenissen">
          <h3>Voorstel van ARIA om aan te zetten</h3>
          <p className="muted small">
            Gebaseerd op echte gegevens uit je winkel, facturen of recente vragen. Niets gaat vanzelf aan: jij kiest per voorstel.
          </p>
          <ul className="cm-list">
            {suggestions.data.map((s) => (
              <li key={s.key} className="row between wrap" style={{ gap: 12 }}>
                <div>
                  <strong>{s.name}</strong>
                  <div className="muted small">{s.why}</div>
                  <div className="muted small">{s.what_it_does}</div>
                </div>
                <div className="row">
                  <button type="button" className="btn primary small" disabled={sugBusy} onClick={() => void activateSuggestion(s)}>
                    Aanzetten
                  </button>
                  <button type="button" className="btn ghost small" disabled={sugBusy} onClick={() => void dismissSuggestion(s)}>
                    Negeren
                  </button>
                </div>
              </li>
            ))}
          </ul>
        </div>
      )}
      <ul className="cm-list">
        {kinds.map((k) => (
          <li key={k.kind} className="row" aria-label={`Gebeurtenis ${k.name}`}>
            <strong>{k.name}</strong>
            {k.agent ? (
              <>
                <span className="muted small">specialist: {agentName(k.agent)}</span>
                <label className="row">
                  Hooguit per dag
                  <input
                    aria-label={`Hooguit per dag: ${k.name}`}
                    type="number"
                    min={1}
                    max={10}
                    value={max[k.kind] ?? ""}
                    onChange={(e) => setMax((m) => ({ ...m, [k.kind]: e.target.value }))}
                    style={{ width: 64 }}
                  />
                </label>
                {k.enabled && String(k.max_per_day) !== (max[k.kind] ?? "") && (
                  <button className="btn" onClick={() => void save(k, true, true)}>
                    Daglimiet opslaan
                  </button>
                )}
                <button className="btn" onClick={() => void save(k, !k.enabled)}>
                  {k.enabled ? `${k.name} uitzetten` : `${k.name} aanzetten`}
                </button>
                <span className={`sw-st ${k.enabled ? "ok" : "off"}`}>{k.enabled ? `aan (hooguit ${k.max_per_day} per dag)` : "uit"}</span>
              </>
            ) : (
              <span className="muted small">niet in deze editie</span>
            )}
          </li>
        ))}
      </ul>
      {note && (
        <p className={note.ok ? "ok-text" : "error-text"} role="status">
          {note.text}
        </p>
      )}
      {selfDone.data && (
        <div className="stack" role="region" aria-label="Dit deed ARNET vandaag zelf">
          <div className="row between wrap">
            <div>
              <h3>Dit deed ARNET vandaag zelf ({selfDone.data.day})</h3>
              <p className="muted small">
                {selfDone.data.items.length
                  ? `${selfDone.data.items.length} zelfstandige actie(s) vandaag — elke stap met reden.`
                  : "Vandaag niets zelfstandig uitgevoerd; alles wacht op jouw goedkeuring of routines staan uit."}
              </p>
            </div>
            <div className="row wrap">
              <button
                type="button"
                className="btn ghost small"
                disabled={recheckBusy || selfDone.data.emergency_stop}
                onClick={async () => {
                  setRecheckBusy(true);
                  try {
                    const rep = await backend.businessRecheckNow();
                    await selfDone.reload();
                    const text =
                      rep.checked === 0
                        ? "Nacontrole klaar: geen uitgevoerde winkelacties uit de afgelopen 24 uur om opnieuw terug te lezen."
                        : `Nacontrole klaar (${rep.checked} gecontroleerd): ${rep.confirmed} bevestigd${rep.promoted ? `, ${rep.promoted} alsnog bevestigd` : ""}${rep.mismatches ? `, ${rep.mismatches} afwijking(en) gemarkeerd als onzeker` : ""}. Er is niets opnieuw gewijzigd.`;
                    setNote({ ok: rep.mismatches === 0, text });
                  } catch (e) {
                    setNote({ ok: false, text: errorText(e) });
                  } finally {
                    setRecheckBusy(false);
                  }
                }}
              >
                {recheckBusy ? "Controleren…" : "Nacontrole nu uitvoeren"}
              </button>
              <button
                type="button"
                className="btn small"
                disabled={pauseBusy}
                onClick={async () => {
                  setPauseBusy(true);
                  try {
                    const next = !selfDone.data!.paused;
                    await backend.businessPause(next);
                    await selfDone.reload();
                    setNote({
                      ok: true,
                      text: next ? "Automatische winkelroutines staan nu op pauze." : "Automatische winkelroutines zijn hervat.",
                    });
                  } catch (e) {
                    setNote({ ok: false, text: errorText(e) });
                  } finally {
                    setPauseBusy(false);
                  }
                }}
              >
                {selfDone.data.paused ? "Routines hervatten" : "Routines pauzeren"}
              </button>
            </div>
          </div>
          {selfDone.data.items.length > 0 && (
            <ul className="cm-list">
              {selfDone.data.items.slice(0, 10).map((it, idx) => (
                <li key={`${it.category}-${idx}`} className="row between wrap">
                  <div>
                    <strong>{it.title}</strong>
                    <span className="muted small block">Waarom: {it.why}</span>
                  </div>
                  <span className="muted small nowrap">
                    {it.status} · {formatDateTime(it.at)}
                  </span>
                </li>
              ))}
            </ul>
          )}
        </div>
      )}
      <EventMail />
    </section>
  );
}

export function Automations() {
  const { backend, focus } = useApp();
  const [tab, setTab] = useState<"schema" | "regels">(focus === "regels" ? "regels" : "schema");
  const list = usePolled(useCallback(() => backend.automationsList(), [backend]), 10000);
  const suggestions = usePolled(useCallback(() => backend.automationSuggestions(), [backend]), 15000);
  const agents = usePolled(useCallback(() => backend.listAgents(), [backend]));
  const firstAgent = (agents.data ?? []).find((a) => a.status === "actief")?.id ?? "";
  useEffect(() => {
    if (firstAgent) setForm((f) => (f.agent_id ? f : { ...f, agent_id: firstAgent }));
  }, [firstAgent]);
  // Eerlijk (B91): draait er nu iets dat automatiseringen kan uitvoeren?
  const background = usePolled(useCallback(() => backend.backgroundStatus(), [backend]), 30000);
  const [timezone, setTimezone] = useState("Europe/Amsterdam");
  const [form, setForm] = useState<NewAutomation>(() => emptyForm("Europe/Amsterdam"));
  const [editing, setEditing] = useState<number | null>(null);
  const [showForm, setShowForm] = useState(false);
  const [open, setOpen] = useState<number | null>(null);
  const [filter, setFilter] = useState<"alle" | "aandacht" | "gepauzeerd">("alle");
  const [message, setMessage] = useState<{ ok: boolean; text: string } | null>(null);
  const [busy, setBusy] = useState(false);
  const [requestKey, setRequestKey] = useState(() => crypto.randomUUID?.() ?? String(Date.now()));

  useEffect(() => {
    void backend.automationTimezone().then((z) => {
      setTimezone(z);
      setForm((f) => ({ ...f, timezone: z }));
    });
  }, [backend]);

  const run = async (f: () => Promise<string>) => {
    setBusy(true);
    setMessage(null);
    try {
      setMessage({ ok: true, text: await f() });
      list.reload();
      suggestions.reload();
    } catch (e) {
      setMessage({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };
  const adoptSuggestion = (sug: WorkflowSuggestion) => {
    setEditing(null);
    setForm({
      title: sug.title,
      instruction: sug.instruction,
      agent_id: sug.agent_id,
      schedule: sug.schedule,
      timezone,
      catch_up: "een_keer",
      max_cost_cents: null,
    });
    setShowForm(true);
    setMessage({ ok: true, text: `Voorstel "${sug.title}" ingevuld. Controleer het ritme en klik op "Automatisering maken" om het vast te leggen.` });
  };
  const s = form.schedule;
  const setSchedule = (patch: Partial<NewAutomation["schedule"]>) => setForm({ ...form, schedule: { ...s, ...patch } });
  const edit = (a: Automation) => {
    setEditing(a.id);
    setShowForm(true);
    setForm({
      title: a.title,
      instruction: a.instruction,
      agent_id: a.agent_id,
      schedule: a.schedule,
      timezone: a.timezone,
      catch_up: a.catch_up,
      max_cost_cents: a.max_cost_cents,
      concept: a.concept ?? GEEN_CONCEPT,
    });
  };
  const concept = form.concept ?? GEEN_CONCEPT;
  const setConcept = (patch: Partial<ConceptKeuze>) => setForm({ ...form, concept: { ...concept, ...patch } });
  const conceptOnvolledig = concept.soort === "mail" && (!concept.aan.trim() || !concept.app);
  const save = () =>
    run(async () => {
      const a = editing === null ? await backend.automationCreate(form, requestKey) : await backend.automationUpdate(editing, form);
      setForm(emptyForm(timezone, firstAgent));
      setEditing(null);
      setShowForm(false);
      setRequestKey(crypto.randomUUID?.() ?? String(Date.now()));
      return `${editing === null ? "Automatisering gemaakt" : "Opgeslagen"}: ${a.title} — ${a.description}.`;
    });

  return (
    <div className="stack">
      <div className="row" role="tablist" aria-label="Automatiseringen onderdelen" style={{ flexWrap: "wrap", gap: 8 }}>
        <button
          type="button"
          role="tab"
          aria-selected={tab === "schema"}
          className={tab === "schema" ? "btn primary small" : "btn ghost small"}
          onClick={() => setTab("schema")}
        >
          <CalendarClock size={14} aria-hidden /> Tijdschema's &amp; gebeurtenissen
        </button>
        <button
          type="button"
          role="tab"
          aria-selected={tab === "regels"}
          className={tab === "regels" ? "btn primary small" : "btn ghost small"}
          onClick={() => setTab("regels")}
        >
          <Zap size={14} aria-hidden /> Als-Dan Regels
        </button>
      </div>

      {tab === "regels" ? (
        <EventRulesTab />
      ) : (
        <section className="card stack" aria-label="Automatiseringen">
          <div className="row between">
            <h2 className="section-title">
              <CalendarClock size={16} aria-hidden /> Automatiseringen
            </h2>
            {!showForm && (
              <button className="btn primary" onClick={() => setShowForm(true)}>
                Nieuwe automatisering
              </button>
            )}
          </div>
      <p className="muted">
        Laat een agent iets op vaste momenten doen, bijvoorbeeld iedere werkdag om 08:00 een briefing. Elke uitvoering gebruikt dezelfde rechten en
        goedkeuringen als altijd: betalen en dingen naar buiten sturen gaan nooit vanzelf. Een automatisering draait alleen zolang ARNET aanstaat (de
        app of de achtergrondservice); gemiste momenten worden volgens jouw keuze ingehaald of overgeslagen, en eerlijk vastgelegd.
      </p>

      {background.data && (
        <p className={background.data.runtime === "geen" || background.data.noodstop ? "error-text" : "muted"} role="note" aria-label="Wanneer automatiseringen draaien">
          {background.data.uitleg}
          {background.data.last_gap_to && background.data.last_gap_from && (
            <> Laatst draaide ARNET niet van {formatDateTime(background.data.last_gap_from)} tot {formatDateTime(background.data.last_gap_to)}.</>
          )}
        </p>
      )}

      {suggestions.data && suggestions.data.length > 0 && (
        <section className="card stack" aria-label="Voorstellen van ARIA">
          <h3 className="section-title">Voorstellen van ARIA (terugkerende taken)</h3>
          <p className="muted small">
            Gebaseerd op jouw echte afgeronde opdrachten uit de afgelopen 30 dagen. Niets gaat vanzelf aan: jij beslist per voorstel.
          </p>
          <ul className="stack">
            {suggestions.data.map((sug) => (
              <li key={sug.key} className="row between" style={{ gap: 12, flexWrap: "wrap" }}>
                <div>
                  <strong>{sug.title}</strong> <span className="muted">({sug.agent_name})</span>
                  <div className="muted small">
                    {sug.reason} · Voorgesteld ritme: {sug.schedule_label}
                  </div>
                </div>
                <div className="row">
                  <button className="btn primary small" disabled={busy} onClick={() => adoptSuggestion(sug)}>
                    Inplannen
                  </button>
                  <button
                    className="btn ghost small"
                    disabled={busy}
                    onClick={() => void run(async () => (await backend.automationSuggestionDismiss(sug.key), `Voorstel "${sug.title}" genegeerd.`))}
                  >
                    Negeren
                  </button>
                </div>
              </li>
            ))}
          </ul>
        </section>
      )}

      {showForm && (
        <div className="card stack" role="form" aria-label={editing === null ? "Nieuwe automatisering" : "Automatisering wijzigen"}>
          <div className="grid three">
            <label className="field">
              <span>Naam</span>
              <input aria-label="Naam automatisering" maxLength={80} value={form.title} onChange={(e) => setForm({ ...form, title: e.target.value })} />
            </label>
            <label className="field">
              <span>Agent</span>
              <select aria-label="Agent voor automatisering" value={form.agent_id} onChange={(e) => setForm({ ...form, agent_id: e.target.value })}>
                {(agents.data ?? []).map((a) => (
                  <option key={a.id} value={a.id}>
                    {a.name}
                  </option>
                ))}
              </select>
            </label>
            <label className="field">
              <span>Hoe vaak</span>
              <select aria-label="Hoe vaak" value={s.kind} onChange={(e) => setSchedule({ kind: e.target.value as ScheduleKind })}>
                {KINDS.map(([k, l]) => (
                  <option key={k} value={k}>
                    {l}
                  </option>
                ))}
              </select>
            </label>
          </div>
          <label className="field">
            <span>Wat moet er gebeuren?</span>
            <textarea aria-label="Opdracht automatisering" rows={3} value={form.instruction} onChange={(e) => setForm({ ...form, instruction: e.target.value })} />
          </label>
          <div className="grid three">
            <label className="field">
              <span>Tijd ({form.timezone})</span>
              <input aria-label="Tijd" type="time" value={s.time} onChange={(e) => setSchedule({ time: e.target.value })} />
            </label>
            {s.kind === "wekelijks" && (
              <fieldset className="field">
                <legend>Dagen</legend>
                <div className="row">
                  {DAYS.map((d, i) => (
                    <label key={d}>
                      <input
                        type="checkbox"
                        aria-label={`Dag ${d}`}
                        checked={s.days.includes(i + 1)}
                        onChange={(e) => setSchedule({ days: e.target.checked ? [...s.days, i + 1].sort() : s.days.filter((x) => x !== i + 1) })}
                      />{" "}
                      {d}
                    </label>
                  ))}
                </div>
              </fieldset>
            )}
            {s.kind === "maandelijks" && (
              <label className="field">
                <span>Dag van de maand</span>
                <input aria-label="Dag van de maand" type="number" min={1} max={31} value={s.day_of_month} onChange={(e) => setSchedule({ day_of_month: Number(e.target.value) })} />
              </label>
            )}
            {s.kind === "eenmalig" && (
              <label className="field">
                <span>Datum</span>
                <input aria-label="Datum" type="date" value={s.date} onChange={(e) => setSchedule({ date: e.target.value })} />
              </label>
            )}
            <label className="field">
              <span>Gemist (computer uit of slaapstand)</span>
              <select aria-label="Gemiste momenten" value={form.catch_up} onChange={(e) => setForm({ ...form, catch_up: e.target.value as CatchUp })}>
                {CATCH_UP.map(([k, l]) => (
                  <option key={k} value={k}>
                    {l}
                  </option>
                ))}
              </select>
            </label>
            <label className="field">
              <span>Kostenlimiet per keer in € (optioneel)</span>
              <input
                aria-label="Kostenlimiet per keer"
                inputMode="decimal"
                value={form.max_cost_cents === null ? "" : String(form.max_cost_cents / 100).replace(".", ",")}
                onChange={(e) => {
                  const v = e.target.value.trim().replace(",", ".");
                  setForm({ ...form, max_cost_cents: v === "" || Number.isNaN(Number(v)) ? null : Math.round(Number(v) * 100) });
                }}
              />
            </label>
          </div>
          {form.max_cost_cents !== null && (
            <p className="muted">Met een kostenlimiet stopt een uitvoering als de kosten hoger worden, of als ze onbekend zijn (betaalde AI zonder bekende prijs).</p>
          )}
          <fieldset className="field" aria-label="Wat gebeurt er met het resultaat?">
            <legend>Wat gebeurt er met het resultaat?</legend>
            <div className="row" style={{ flexWrap: "wrap" }}>
              <label>
                <input
                  type="radio"
                  name="concept-soort"
                  aria-label="Bewaren bij Taken"
                  checked={concept.soort === ""}
                  onChange={() => setForm({ ...form, concept: GEEN_CONCEPT })}
                />{" "}
                Bewaren bij Taken
              </label>
              <label>
                <input
                  type="radio"
                  name="concept-soort"
                  aria-label="Als mail klaarzetten bij Goedkeuringen"
                  checked={concept.soort === "mail"}
                  onChange={() => setConcept({ soort: "mail", app: concept.app || "google" })}
                />{" "}
                Als mail klaarzetten bij Goedkeuringen
              </label>
            </div>
            {concept.soort === "mail" && (
              <div className="grid three">
                <label className="field">
                  <span>Aan (e-mailadres)</span>
                  <input aria-label="Concept mail aan" type="email" value={concept.aan} onChange={(e) => setConcept({ aan: e.target.value })} />
                </label>
                <label className="field">
                  <span>Versturen via</span>
                  <select aria-label="Concept mail via" value={concept.app} onChange={(e) => setConcept({ app: e.target.value as ConceptKeuze["app"] })}>
                    <option value="google">Gmail</option>
                    <option value="microsoft">Outlook</option>
                  </select>
                </label>
              </div>
            )}
            {concept.soort === "mail" && (
              <p className="muted small">
                Na elke geslaagde uitvoering zet ARNET de tekst als mail klaar bij Goedkeuringen (onder "Concepten van routines"). Er gaat niets
                vanzelf weg: pas als jij goedkeurt, wordt hij verstuurd. Begint het resultaat met "Onderwerp: …", dan wordt dat het onderwerp.
              </p>
            )}
          </fieldset>
          <div className="row">
            <button className="btn primary" disabled={busy || !form.title.trim() || !form.instruction.trim() || conceptOnvolledig} onClick={() => void save()}>
              {editing === null ? "Automatisering maken" : "Opslaan"}
            </button>
            <button
              className="btn ghost"
              onClick={() => {
                setShowForm(false);
                setEditing(null);
                setForm(emptyForm(timezone, firstAgent));
              }}
            >
              Annuleren
            </button>
          </div>
        </div>
      )}

      {message && (
        <p className={message.ok ? "ok-text" : "error-text"} role="status">
          {message.text}
        </p>
      )}
      {list.error && <div className="error-banner">{list.error}</div>}
      {list.data && list.data.length === 0 && !showForm && (
        <p className="muted">Nog geen automatiseringen. Je kunt er ook een maken door ARIA te vragen, bijvoorbeeld: "Maak iedere maandag om 9 uur een salesrapport".</p>
      )}
      {list.data && list.data.length > 0 && (() => {
        const all = list.data;
        const attention = all.filter(
          (a) => a.status === "geblokkeerd" || a.last_run?.state === "mislukt" || a.last_run?.state === "onzeker",
        );
        const paused = all.filter((a) => a.status === "gepauzeerd");
        const activeFilter =
          (filter === "aandacht" && attention.length > 0) || (filter === "gepauzeerd" && paused.length > 0) ? filter : "alle";
        const visible = activeFilter === "aandacht" ? attention : activeFilter === "gepauzeerd" ? paused : all;
        return (
          <>
            {(attention.length > 0 || paused.length > 0) && (
              <div
                className={attention.length > 0 ? "card warning stack" : "card stack"}
                role="status"
                aria-label="Status automatiseringen"
              >
                <div className="row between wrap">
                  <div>
                    <strong>
                      {[
                        attention.length > 0
                          ? `${attention.length} automatisering${attention.length === 1 ? " vraagt" : "en vragen"} aandacht`
                          : "",
                        paused.length > 0 ? `${paused.length} gepauzeerd` : "",
                      ]
                        .filter(Boolean)
                        .join(" · ")}
                    </strong>
                    <p className="muted">
                      {attention.length > 0
                        ? "Controleer geblokkeerde of mislukte automatiseringen en hervat of pas ze aan. Betalen en versturen blijven altijd via Goedkeuringen."
                        : "Gepauzeerde automatiseringen starten niet totdat je op Hervatten klikt."}
                    </p>
                  </div>
                  <div className="row wrap">
                    {attention.length > 0 && (
                      <button
                        type="button"
                        className="btn ghost"
                        onClick={() => setFilter(activeFilter === "aandacht" ? "alle" : "aandacht")}
                      >
                        {activeFilter === "aandacht" ? "Alle automatiseringen tonen" : `Alleen aandachtspunten tonen (${attention.length})`}
                      </button>
                    )}
                    {paused.length > 0 && (
                      <button
                        type="button"
                        className="btn ghost"
                        onClick={() => setFilter(activeFilter === "gepauzeerd" ? "alle" : "gepauzeerd")}
                      >
                        {activeFilter === "gepauzeerd" ? "Alle automatiseringen tonen" : `Alleen gepauzeerd tonen (${paused.length})`}
                      </button>
                    )}
                  </div>
                </div>
              </div>
            )}
            <ul className="stack" aria-label="Lijst automatiseringen">
              {visible.map((a) => (
            <li key={a.id} className="card stack">
              <div className="row between">
                <button className="btn ghost" aria-expanded={open === a.id} onClick={() => setOpen(open === a.id ? null : a.id)}>
                  <strong>{a.title}</strong>
                </button>
                <span className={`badge ${a.status === "actief" ? "ok" : "demo"}`}>{a.status === "actief" ? "Actief" : a.status === "gepauzeerd" ? "Gepauzeerd" : "Geblokkeerd"}</span>
              </div>
              <div className="muted">
                {a.agent_name} · {a.description}
              </div>
              <div>
                Volgende keer: {a.status === "gepauzeerd" ? "gepauzeerd" : a.next_run_at ? formatDateTime(a.next_run_at) : "geen (eenmalig, al gedaan)"}
                {a.last_run && (
                  <>
                    {" "}
                    · Laatst: <span className={`badge ${RUN_STATE[a.last_run.state].tone}`}>{RUN_STATE[a.last_run.state].label}</span>
                  </>
                )}
              </div>
              {a.status === "geblokkeerd" && <p className="error-text">Geblokkeerd: {a.blocked_reason}</p>}
              <div className="row">
                <button
                  className="btn ghost"
                  disabled={busy || a.status === "geblokkeerd"}
                  onClick={() => void run(async () => `${a.title}: uitvoering gestart (${RUN_STATE[(await backend.automationRunNow(a.id)).state].label.toLowerCase()}).`)}
                >
                  Nu uitvoeren
                </button>
                <button className="btn ghost" disabled={busy} onClick={() => edit(a)}>
                  Wijzigen
                </button>
                {a.status === "gepauzeerd" ? (
                  <button className="btn ghost" disabled={busy} onClick={() => void run(async () => (await backend.automationSetStatus(a.id, "actief"), `${a.title} hervat.`))}>
                    Hervatten
                  </button>
                ) : (
                  <button className="btn ghost" disabled={busy} onClick={() => void run(async () => (await backend.automationSetStatus(a.id, "gepauzeerd"), `${a.title} gepauzeerd.`))}>
                    Pauzeren
                  </button>
                )}
                <button
                  className="btn ghost"
                  disabled={busy}
                  onClick={() => {
                    if (window.confirm(`Automatisering "${a.title}" verwijderen? Een lopende uitvoering wordt geannuleerd.`))
                      void run(async () => (await backend.automationSetStatus(a.id, "verwijderd"), `${a.title} verwijderd.`));
                  }}
                >
                  Verwijderen
                </button>
              </div>
              {open === a.id && <Runs id={a.id} />}
            </li>
          ))}
            </ul>
          </>
        );
      })()}
        </section>
      )}
    </div>
  );
}
