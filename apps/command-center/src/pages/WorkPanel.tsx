import { useCallback, useEffect, useState } from "react";
import { Workflow } from "lucide-react";
import { useApp } from "../App";
import { errorText, type Backend } from "../lib/api";
import { formatDateTime } from "../lib/format";
import { usePolled } from "../lib/hooks";
import type { Agent, BoardEntry, WorkItem, WorkOverview, WorkState, WorkStep } from "../lib/types";

const STATE: Record<WorkState, { label: string; tone: string }> = {
  QUEUED: { label: "In de wachtrij", tone: "off" },
  RUNNING: { label: "Bezig", tone: "ok" },
  BLOCKED: { label: "Geblokkeerd", tone: "demo" },
  VERIFYING: { label: "Wordt gecontroleerd", tone: "ok" },
  FAILED: { label: "Mislukt", tone: "danger" },
  COMPLETED: { label: "Klaar", tone: "ok" },
  APPROVAL_REQUIRED: { label: "Wacht op goedkeuring", tone: "demo" },
  CANCELLED: { label: "Geannuleerd", tone: "off" },
};

const KIND: Record<string, string> = {
  gereedschap: "Gereedschap",
  controle: "Controle",
  fout: "Fout",
  notitie: "Notitie",
  goedkeuring: "Goedkeuring",
  delegatie: "Delegatie",
  teambord: "Teambord",
  herverdeeld: "Opnieuw toegewezen",
  model: "AI-model",
};

function formatDuration(ms?: number): string | null {
  if (!ms || ms <= 0) return null;
  if (ms < 1000) return `${ms} ms`;
  if (ms < 60_000) return `${(ms / 1000).toFixed(1).replace(".", ",")} s`;
  const mins = Math.floor(ms / 60_000);
  const secs = Math.round((ms % 60_000) / 1000);
  return `${mins}m ${secs}s`;
}

function formatWorkCost(w: WorkItem): string | null {
  const tokens = (w.input_tokens ?? 0) + (w.output_tokens ?? 0);
  if (w.cost_millicents === 0) return "€ 0,00 (lokaal)";
  if (typeof w.cost_millicents === "number" && w.cost_millicents > 0) {
    return `€ ${(w.cost_millicents / 100_000).toFixed(4).replace(".", ",")}`;
  }
  if (tokens > 0 && w.cost_millicents === null) return "kosten onbekend";
  return null;
}

/** Doorlooptijd in gewone taal: "40 s", "12 min", "3 u 5 min", "2 dagen 4 u". */
export function formatSpan(s: number | null): string {
  if (s === null) return "onbekend";
  if (s < 60) return `${s} s`;
  const min = Math.round(s / 60);
  if (min < 60) return `${min} min`;
  const u = Math.floor(min / 60);
  if (u < 24) return `${u} u ${min % 60} min`;
  return `${Math.floor(u / 24)} dag${u >= 48 ? "en" : ""} ${u % 24} u`;
}

/** Kosten van een hele opdracht; onbekend blijft onbekend, nooit € 0. */
export function formatOverviewCost(o: WorkOverview): string {
  if (o.kosten_millicents === null) return "onbekend";
  if (o.kosten_millicents === 0) return o.input_tokens + o.output_tokens > 0 ? "€ 0,00 (lokaal)" : "€ 0,00";
  return `€ ${(o.kosten_millicents / 100_000).toFixed(4).replace(".", ",")}`;
}

/** Brain Core fase 5: één overzicht van de hele opdracht (hoofdopdracht met al haar stappen). Alleen lezen. */
export function Overview({ id }: { id: number }) {
  const { backend } = useApp();
  return <OverviewView backend={backend} id={id} />;
}

/** Het overzicht zelf, met de backend als invoer (zo is het los te testen). */
export function OverviewView({ backend, id }: { backend: Backend; id: number }) {
  const o = usePolled(useCallback(() => backend.workOverview(id), [backend, id]), 5000);
  if (o.error) return <p className="error-text" role="alert">Overzicht niet beschikbaar: {errorText(o.error)}</p>;
  if (!o.data) return null;
  const v = o.data;
  const tokens = v.input_tokens + v.output_tokens;
  return (
    <section className="stack" aria-label={`Overzicht van opdracht ${v.id}`}>
      <h4>Overzicht van de hele opdracht</h4>
      <table className="log-table">
        <tbody>
          <tr>
            <th scope="row">Doorlooptijd</th>
            <td>
              <b>{formatSpan(v.doorlooptijd_s)}</b>{" "}
              <div className="card-note">{v.afgerond ? "van start tot einde" : "tot nu toe, loopt nog"}; inclusief wachten op goedkeuring</div>
            </td>
          </tr>
          <tr>
            <th scope="row">Werktijd</th>
            <td>
              <b>{formatDuration(v.werktijd_ms) ?? "nog niets gemeten"}</b> <div className="card-note">gemeten tijd van AI en gereedschap</div>
            </td>
          </tr>
          <tr>
            <th scope="row">Kosten</th>
            <td>
              <b>{formatOverviewCost(v)}</b>{" "}
              <div className="card-note">
                {tokens > 0 ? `${tokens.toLocaleString("nl-NL")} tokens (${v.input_tokens.toLocaleString("nl-NL")} in, ${v.output_tokens.toLocaleString("nl-NL")} uit)` : "nog geen AI gebruikt"}
                {v.kosten_millicents === null && "; minstens één AI-aanroep had geen bekende prijs"}
              </div>
            </td>
          </tr>
          <tr>
            <th scope="row">Stappen</th>
            <td>
              <b>{v.stappen}</b>{" "}
              <div className="card-note">
                {stappenNotitie(v)}
              </div>
            </td>
          </tr>
          <tr>
            <th scope="row">AI-modellen</th>
            <td>
              {v.modellen.length ? (
                v.modellen.map((m) => `${m.model || "onbekend model"} (${m.aanbieder}, ${m.stappen} ${m.stappen === 1 ? "stap" : "stappen"})`).join(" · ")
              ) : (
                <div className="card-note">nog geen stap met een bekend model</div>
              )}
            </td>
          </tr>
        </tbody>
      </table>
    </section>
  );
}

/** Teambord (B111): wat de agents van deze opdracht met elkaar delen. Alleen zichtbaar als er iets op staat. */
export function Board({ rootId }: { rootId: number }) {
  const { backend } = useApp();
  const board = usePolled(useCallback(() => backend.workBoard(rootId), [backend, rootId]), 5000);
  if (!board.data?.length) return null;
  return (
    <section className="stack" aria-label={`Teambord van opdracht ${rootId}`}>
      <h4>Teambord</h4>
      <p className="small-text muted">Wat de agents van deze opdracht met elkaar delen. Alleen binnen ARNET.</p>
      <ul className="stack">
        {board.data.map((e: BoardEntry) => (
          <li key={e.id}>
            <span className={`badge ${e.kind === "resultaat" ? (e.verified ? "ok" : "planned") : "neutral"}`}>
              {e.kind === "resultaat" ? (e.verified ? "Resultaat, gecontroleerd" : "Resultaat, niet gecontroleerd") : "Notitie"}
            </span>{" "}
            <b>{e.key}</b> <span className="muted">· {e.author} · versie {e.version} · {formatDateTime(e.updated_at)}</span>
            <div className="pre-line">{e.content}</div>
          </li>
        ))}
      </ul>
    </section>
  );
}

/** Uitleg onder "Stappen" in het overzicht: het getal telt de stappen van de hoofdopdracht én alle deeltaken samen. */
export function stappenNotitie(v: WorkOverview): string {
  const mislukt = v.mislukte_stappen > 0 ? `${v.mislukte_stappen} mislukt` : "niets mislukt";
  if (v.opdrachten <= 1) return `${mislukt} · 1 opdracht`;
  return `${mislukt} · samen over ${v.opdrachten} opdrachten (hoofdopdracht + ${v.opdrachten - 1} ${v.opdrachten === 2 ? "deeltaak" : "deeltaken"})`;
}

/** De stappen van deze ene opdracht zelf (niet die van haar deeltaken; die telt het overzicht hierboven mee). */
function Steps({ id, deeltaken }: { id: number; deeltaken: number }) {
  const { backend } = useApp();
  return <StepsView backend={backend} id={id} deeltaken={deeltaken} />;
}

export function StepsView({ backend, id, deeltaken = 0 }: { backend: Backend; id: number; deeltaken?: number }) {
  const steps = usePolled(useCallback(() => backend.workSteps(id), [backend, id]), 5000);
  const kop = <h4 className="card-note">Stappen van #{id} zelf</h4>;
  if (!steps.data?.length)
    return (
      <>
        {kop}
        <p className="muted">
          {deeltaken > 0
            ? `#${id} zelf heeft nog geen stappen gezet: het werk gebeurt in ${deeltaken === 1 ? "de deeltaak" : `de ${deeltaken} deeltaken`}. Hun stappen staan bij die deeltaken en tellen mee in het overzicht hierboven.`
            : `#${id} heeft nog geen stappen gezet.`}
        </p>
      </>
    );
  return (
    <>
      {kop}
      <ol className="stack">
        {steps.data.map((s: WorkStep) => (
          <li key={s.id}>
            <span className={`badge ${s.ok ? "ok" : "danger"}`}>{KIND[s.kind] ?? s.kind}</span> {s.tool && <code>{s.tool}</code>}{" "}
            <span className="muted">{formatDateTime(s.at)}</span>
            <div className="pre-line">{s.output}</div>
          </li>
        ))}
      </ol>
    </>
  );
}

/** Leerlogboek (B287): jouw oordeel over een afgeronde opdracht. Blijft op deze computer. */
function Verdict({ id }: { id: number }) {
  const { backend } = useApp();
  const [saved, setSaved] = useState<{ rating: number; feedback: string } | null | undefined>(undefined);
  const [text, setText] = useState("");
  const [note, setNote] = useState<{ ok: boolean; text: string } | null>(null);
  const [busy, setBusy] = useState(false);
  useEffect(() => {
    let live = true;
    backend.workRating(id).then(
      (r) => {
        if (!live) return;
        setSaved(r);
        setText(r?.feedback ?? "");
      },
      () => live && setSaved(null),
    );
    return () => {
      live = false;
    };
  }, [backend, id]);
  const give = async (rating: number) => {
    setBusy(true);
    setNote(null);
    try {
      const r = await backend.workRate(id, rating, text);
      setSaved(r);
      setNote({ ok: true, text: `Oordeel bewaard: ${rating === 1 ? "goed" : "niet goed"}.` });
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };
  return (
    <div className="stack" role="group" aria-label={`Oordeel over opdracht ${id}`}>
      <p className="muted">
        Was dit resultaat goed? Je oordeel wordt bij deze opdracht bewaard, zodat ARNET ervan kan leren. Het blijft op deze computer.
        {saved ? ` Je oordeel nu: ${saved.rating === 1 ? "goed" : "niet goed"}.` : saved === null ? " Je hebt nog geen oordeel gegeven." : ""}
      </p>
      <input aria-label={`Toelichting bij opdracht ${id}`} placeholder="Korte toelichting (mag leeg blijven; geen sleutels of wachtwoorden)" maxLength={1000} value={text} onChange={(e) => setText(e.target.value)} />
      <div className="row">
        <button className="btn ghost" disabled={busy} onClick={() => give(1)}>
          Goed
        </button>
        <button className="btn ghost" disabled={busy} onClick={() => give(-1)}>
          Niet goed
        </button>
      </div>
      {note && <p className={note.ok ? "ok-text" : "error-text"} role={note.ok ? "status" : "alert"}>{note.text}</p>}
    </div>
  );
}

/** Takenmotor (B61): werkstromen aanmaken, volgen, annuleren en opnieuw starten. */
export function WorkPanel({ agents }: { agents: Agent[] }) {
  const { backend } = useApp();
  const items = usePolled(useCallback(() => backend.workList(), [backend]), 5000);
  const stalled = usePolled(useCallback(() => backend.workStalled(), [backend]), 30000);
  // Standaard de eerste actieve agent uit het eigen team (B100: geen vaste agentnaam).
  const firstAgent = agents.find((a) => a.status === "actief")?.id ?? agents[0]?.id ?? "";
  const [form, setForm] = useState({ agent_id: firstAgent, title: "", description: "", required_outputs: "", acceptance_criteria: "", priority: 2 });
  const [open, setOpen] = useState<number | null>(null);
  const [filter, setFilter] = useState<"alle" | "aandacht" | "actief">("alle");
  const [message, setMessage] = useState<{ ok: boolean; text: string } | null>(null);
  const [busy, setBusy] = useState(false);

  const run = async (f: () => Promise<string>) => {
    setBusy(true);
    setMessage(null);
    try {
      setMessage({ ok: true, text: await f() });
      items.reload();
    } catch (e) {
      setMessage({ ok: false, text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };

  return (
    <section className="card">
      <h2 className="section-title">
        <Workflow size={16} aria-hidden /> Werkstromen
      </h2>
      <p className="muted">
        Geef een agent een opdracht die hij zelf afwerkt: hij plant stappen, gebruikt alleen het gereedschap waarvoor hij rechten heeft,
        vraagt goedkeuring waar zijn autonomie dat vraagt en laat het resultaat controleren tegen jouw criteria. Elke stap is hieronder te
        volgen; de noodstop houdt alles tegen.
      </p>
      <div className="grid three">
        <label className="field">
          <span>Agent</span>
          <select aria-label="Agent voor werkstroom" value={form.agent_id} onChange={(e) => setForm({ ...form, agent_id: e.target.value })}>
            {agents.map((a) => (
              <option key={a.id} value={a.id}>
                {a.name}
              </option>
            ))}
          </select>
        </label>
        <label className="field">
          <span>Titel</span>
          <input aria-label="Titel werkstroom" value={form.title} onChange={(e) => setForm({ ...form, title: e.target.value })} />
        </label>
        <label className="field">
          <span>Prioriteit</span>
          <select aria-label="Prioriteit" value={form.priority} onChange={(e) => setForm({ ...form, priority: Number(e.target.value) })}>
            <option value={3}>Hoog</option>
            <option value={2}>Normaal</option>
            <option value={1}>Laag</option>
          </select>
        </label>
      </div>
      <label className="field">
        <span>Wat moet er gebeuren?</span>
        <textarea aria-label="Omschrijving werkstroom" rows={3} value={form.description} onChange={(e) => setForm({ ...form, description: e.target.value })} />
      </label>
      <div className="grid three">
        <label className="field">
          <span>Gewenst resultaat (optioneel)</span>
          <input aria-label="Gewenst resultaat" value={form.required_outputs} onChange={(e) => setForm({ ...form, required_outputs: e.target.value })} />
        </label>
        <label className="field">
          <span>Wanneer is het goed? (criteria, optioneel)</span>
          <input aria-label="Criteria" value={form.acceptance_criteria} onChange={(e) => setForm({ ...form, acceptance_criteria: e.target.value })} />
        </label>
      </div>
      <div className="row">
        <button
          className="btn primary"
          disabled={busy || !form.title.trim() || !form.description.trim()}
          onClick={() =>
            run(async () => {
              const w = await backend.workCreate(form);
              setForm({ ...form, title: "", description: "", required_outputs: "", acceptance_criteria: "" });
              return `Werkstroom #${w.id} staat in de wachtrij bij ${w.agent_name}.`;
            })
          }
        >
          Werkstroom starten
        </button>
        <button className="btn ghost" disabled={busy} onClick={() => run(async () => `${await backend.workRunNow()} werkstroom/-stromen bewerkt.`)}>
          Nu uitvoeren
        </button>
      </div>
      {message && (
        <p className={message.ok ? "ok-text" : "error-text"} role="status">
          {message.text}
        </p>
      )}

      {stalled.data && stalled.data.length > 0 && (
        <div className="card-note" role="alert" aria-label="Werk dat stil staat">
          <b>Staat stil</b>
          <ul>
            {stalled.data.map((x) => (
              <li key={x.item_id}>
                #{x.item_id} {x.title} ({x.agent_name}): {x.reason}
              </li>
            ))}
          </ul>
        </div>
      )}

      {items.data && items.data.length > 0 && (() => {
        const all = items.data;
        const attention = all.filter((w) => w.state === "APPROVAL_REQUIRED" || w.state === "BLOCKED" || w.state === "FAILED");
        const active = all.filter((w) => w.state === "RUNNING" || w.state === "QUEUED" || w.state === "VERIFYING");
        const waitingApproval = attention.filter((w) => w.state === "APPROVAL_REQUIRED").length;
        const blocked = attention.filter((w) => w.state === "BLOCKED").length;
        const failed = attention.filter((w) => w.state === "FAILED").length;
        const activeFilter =
          (filter === "aandacht" && attention.length > 0) || (filter === "actief" && active.length > 0) ? filter : "alle";
        const visible = activeFilter === "aandacht" ? attention : activeFilter === "actief" ? active : all;
        const summary = [
          waitingApproval > 0 ? `${waitingApproval} wacht op goedkeuring` : "",
          blocked > 0 ? `${blocked} geblokkeerd` : "",
          failed > 0 ? `${failed} mislukt` : "",
          active.length > 0 ? `${active.length} actief` : "",
        ]
          .filter(Boolean)
          .join(" · ");
        return (
          <>
            {(attention.length > 0 || active.length > 0) && (
              <div
                className={attention.length > 0 ? "card warning stack" : "card stack"}
                role="note"
                aria-label="Status werkstromen"
              >
                <div className="row between wrap">
                  <div>
                    <strong>{summary}</strong>
                    <p className="muted">
                      {attention.length > 0
                        ? "Bekijk geblokkeerde of mislukte werkstromen, of handel openstaande goedkeuringen af bij Goedkeuringen."
                        : "Lopende werkstromen verwerken stappen binnen de ingestelde rechten en noodstop."}
                    </p>
                  </div>
                  <div className="row wrap">
                    {attention.length > 0 && (
                      <button
                        type="button"
                        className="btn ghost"
                        onClick={() => setFilter(activeFilter === "aandacht" ? "alle" : "aandacht")}
                      >
                        {activeFilter === "aandacht" ? "Alle werkstromen tonen" : `Alleen aandachtspunten tonen (${attention.length})`}
                      </button>
                    )}
                    {active.length > 0 && (
                      <button
                        type="button"
                        className="btn ghost"
                        onClick={() => setFilter(activeFilter === "actief" ? "alle" : "actief")}
                      >
                        {activeFilter === "actief" ? "Alle werkstromen tonen" : `Alleen actief tonen (${active.length})`}
                      </button>
                    )}
                  </div>
                </div>
              </div>
            )}
            <table className="log-table" aria-label="Lijst werkstromen">
              <thead>
                <tr>
                  <th>#</th>
                  <th>Agent</th>
                  <th>Werkstroom</th>
                  <th>Status</th>
                  <th />
                </tr>
              </thead>
              <tbody>
                {visible.map((w: WorkItem) => (
                  <tr key={w.id}>
                    <td>{w.id}</td>
                    <td>{w.agent_name}</td>
                    <td>
                      <button className="btn ghost" aria-expanded={open === w.id} onClick={() => setOpen(open === w.id ? null : w.id)}>
                        {w.title}
                      </button>
                      {w.parent_id && <span className="muted"> (deeltaak van #{w.parent_id})</span>}
                      {w.result && <div className="pre-line">{w.result}</div>}
                      {w.next_action && <div className="card-note">{w.next_action}</div>}
                      {open === w.id && <Overview id={w.id} />}
                      {open === w.id && <Steps id={w.id} deeltaken={(items.data ?? []).filter((d) => d.parent_id === w.id).length} />}
                      {open === w.id && <Board rootId={w.root_id} />}
                      {open === w.id && w.parent_id == null && ["COMPLETED", "FAILED", "CANCELLED"].includes(w.state) && <Verdict id={w.id} />}
                    </td>
                    <td>
                      <span className={`badge ${STATE[w.state].tone}`}>{STATE[w.state].label}</span>
                      <div className="card-note">
                        stap {w.steps_used} · poging {w.attempts + 1}/{w.max_attempts}
                        {formatDuration(w.duration_ms) && ` · ${formatDuration(w.duration_ms)}`}
                        {formatWorkCost(w) && ` · ${formatWorkCost(w)}`}
                      </div>
                    </td>
                    <td>
                      {!["COMPLETED", "FAILED", "CANCELLED"].includes(w.state) && (
                        <button className="btn ghost" disabled={busy} onClick={() => run(async () => `Werkstroom #${(await backend.workCancel(w.id)).id} geannuleerd.`)}>
                          Annuleren
                        </button>
                      )}
                      <button className="btn ghost" disabled={busy} title="Slaat op wat er bij deze opdracht gebeurde. Sleutels, e-mailadressen, telefoonnummers en rekeningnummers worden afgeschermd; het bestand blijft op deze computer." onClick={() => run(async () => `Werkverslag opgeslagen: ${await backend.workReportExport(w.id)}`)}>
                        Werkverslag
                      </button>
                      {["FAILED", "BLOCKED"].includes(w.state) && (
                        <button className="btn ghost" disabled={busy} onClick={() => run(async () => `Werkstroom #${(await backend.workRetry(w.id)).id} staat weer in de wachtrij.`)}>
                          Opnieuw
                        </button>
                      )}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </>
        );
      })()}
    </section>
  );
}
