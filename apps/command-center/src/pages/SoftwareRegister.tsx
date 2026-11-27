import { useEffect, useMemo, useState } from "react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import type { SoftwareEntry, SoftwareRegistry } from "../lib/types";

/**
 * Softwareregister (B161): alle software die ARNET kent, met de echte stand uit de kern. Alleen
 * kijken: het register installeert of koppelt niets (dat gaat via Koppelingen en Ontdekken).
 */

export const STATUS_LABEL: Record<string, [string, string]> = {
  verbonden: ["Verbonden", "ok"],
  sleutel_aanwezig: ["Sleutel aanwezig, niet gecontroleerd", "key"],
  niet_gekoppeld: ["Niet gekoppeld", "off"],
  geblokkeerd: ["Geblokkeerd (noodstop)", "err"],
  uit: ["Uit", "off"],
  lokaal: ["Op deze computer", "ok"],
  webhook_klaar: ["Webhook klaar", "via"],
  geen_webhook: ["Nog geen webhook", "off"],
  geinstalleerd: ["Geïnstalleerd", "ok"],
  niet_gevonden: ["Niet gevonden", "off"],
  mcp_uit: ["Uit", "off"],
  mcp_lezen: ["Open: lezen", "ok"],
  mcp_akkoord: ["Open: met jouw akkoord", "via"],
};

export const ROUTE_LABEL: Record<string, string> = {
  koppeling: "ARNET-koppeling",
  webhook: "Via Zapier, Make of n8n",
  iso: "In ARNET OS",
  flathub: "Aanbevolen (Flathub)",
  computer: "Op deze computer",
  mcp: "MCP-connector",
};

const MARK: Record<string, [string, string, string]> = {
  iso: ["●", "c1", "zit in ARNET OS van deze editie"],
  koppeling: ["●", "c1", "koppeling bruikbaar in deze editie"],
  aanbevolen: ["○", "c2", "aanbevolen"],
  webhook: ["◆", "c3", "via je eigen Zapier, Make of n8n"],
};

/** Korte kolomkoppen voor de agenttabel; de volledige omschrijving staat in de tooltip. */
const TOOL_SHORT: Record<string, string> = {
  ai: "AI-model",
  web: "Internet",
  winkel: "Webshop",
  administratie: "Administratie",
  geld: "Geld",
  berichten: "Berichten",
  publiceren: "Publiceren",
  bestanden: "Bestanden",
  agents: "Agents",
  apps: "Apps",
};

const shortEdition = (name: string) => name.replace(" Edition", "");

function Status({ s }: { s: string }) {
  const [label, cls] = STATUS_LABEL[s] ?? [s, "off"];
  return <span className={`sw-st ${cls}`}>{label}</span>;
}

/** Kort: "3 agents: 2 schrijven, 1 lezen"; één agent bij naam. De namen staan in de tooltip. */
export function agentSummary(e: SoftwareEntry): string {
  if (e.agents.length === 0) return "–";
  if (e.agents.length === 1) return `${e.agents[0].name} (${e.agents[0].access})`;
  const w = e.agents.filter((a) => a.access === "schrijven").length;
  const parts = [w && `${w} schrijven`, e.agents.length - w && `${e.agents.length - w} lezen`].filter(Boolean);
  return `${e.agents.length} agents: ${parts.join(", ")}`;
}

function AllSoftware({ reg }: { reg: SoftwareRegistry }) {
  const [q, setQ] = useState("");
  const [route, setRoute] = useState("");
  const [ed, setEd] = useState("");
  const [status, setStatus] = useState("");
  const edName = Object.fromEntries(reg.editions);
  const rows = useMemo(() => {
    const needle = q.trim().toLowerCase();
    return reg.entries.filter(
      (e) =>
        (!needle || e.name.toLowerCase().includes(needle) || e.category.toLowerCase().includes(needle)) &&
        (!route || e.route === route) &&
        (!ed || e.editions.some((m) => m.edition === ed)) &&
        (!status || e.status === status),
    );
  }, [reg, q, route, ed, status]);
  const statuses = [...new Set(reg.entries.map((e) => e.status))];
  return (
    <div className="stack">
      <div className="sw-filters">
        <input type="text" placeholder="Zoek software…" aria-label="Zoek software" value={q} onChange={(e) => setQ(e.target.value)} />
        <select aria-label="Route" value={route} onChange={(e) => setRoute(e.target.value)}>
          <option value="">Route: alle</option>
          {Object.entries(ROUTE_LABEL).map(([id, l]) => (
            <option key={id} value={id}>
              {l}
            </option>
          ))}
        </select>
        <select aria-label="Editie" value={ed} onChange={(e) => setEd(e.target.value)}>
          <option value="">Editie: alle</option>
          {reg.editions.map(([id, n]) => (
            <option key={id} value={id}>
              {n}
            </option>
          ))}
        </select>
        <select aria-label="Stand" value={status} onChange={(e) => setStatus(e.target.value)}>
          <option value="">Stand: alle</option>
          {statuses.map((s) => (
            <option key={s} value={s}>
              {STATUS_LABEL[s]?.[0] ?? s}
            </option>
          ))}
        </select>
      </div>
      <p className="muted small">
        {rows.length} van {reg.entries.length}
      </p>
      <div className="sw-scroll">
        <table className="sw-table">
          <thead>
            <tr>
              <th>Software</th>
              <th>Soort</th>
              <th>Route</th>
              <th>Stand</th>
              <th>Edities</th>
              <th>Agents</th>
              <th>Wat AI mag</th>
            </tr>
          </thead>
          <tbody>
            {rows.map((e) => (
              <tr key={e.id} data-id={e.id}>
                <td className="sw-name">{e.name}</td>
                <td>{e.category}</td>
                <td className="muted">{ROUTE_LABEL[e.route] ?? e.route}</td>
                <td title={e.detail}>
                  <Status s={e.status} />
                </td>
                <td>
                  {e.editions.length === reg.editions.length ? (
                    <span className="sw-ed">Alle</span>
                  ) : e.editions.length >= reg.editions.length - 2 && e.editions.length > 2 ? (
                    <span className="sw-ed">
                      Alle behalve{" "}
                      {reg.editions
                        .filter(([id]) => !e.editions.some((m) => m.edition === id))
                        .map(([, n]) => shortEdition(n))
                        .join(" en ")}
                    </span>
                  ) : e.editions.length === 0 ? (
                    <span className="muted">–</span>
                  ) : (
                    e.editions.map((m) => (
                      <span key={m.edition} className="sw-ed">
                        {shortEdition(edName[m.edition] ?? m.edition)}
                      </span>
                    ))
                  )}
                </td>
                <td className="muted" title={e.agents.map((a) => `${a.name}: ${a.access}`).join("\n")}>
                  {agentSummary(e)}
                </td>
                <td className="sw-ai">{e.ai}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  );
}

function PerEdition({ reg }: { reg: SoftwareRegistry }) {
  const own = reg.entries.filter((e) => e.route !== "webhook" && e.route !== "computer" && e.route !== "mcp");
  const hooks = reg.entries.filter((e) => e.route === "webhook");
  const cell = (e: SoftwareEntry, ed: string) => {
    const m = e.editions.find((x) => x.edition === ed);
    if (!m) return <span className="sw-c c0">–</span>;
    const [sym, cls, title] = MARK[m.mark] ?? ["●", "c1", m.mark];
    return (
      <span className={`sw-c ${cls}`} title={title} aria-label={title}>
        {sym}
      </span>
    );
  };
  return (
    <div className="stack">
      <div className="sw-scroll">
        <table className="sw-table sw-mx" aria-label="Software per editie">
          <thead>
            <tr>
              <th>Software</th>
              {reg.editions.map(([id, n]) => (
                <th key={id} className={id === reg.edition ? "sw-here" : undefined}>
                  {shortEdition(n)}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {own.map((e) => (
              <tr key={e.id}>
                <td className="sw-name">{e.name}</td>
                {reg.editions.map(([id]) => (
                  <td key={id} className={id === reg.edition ? "sw-here" : undefined}>
                    {cell(e, id)}
                  </td>
                ))}
              </tr>
            ))}
            {hooks.length > 0 && (
              <tr>
                <td className="sw-name">{hooks.length} apps via Zapier, Make of n8n</td>
                {reg.editions.map(([id]) => (
                  <td key={id} className={id === reg.edition ? "sw-here" : undefined}>
                    {cell(hooks[0], id)}
                  </td>
                ))}
              </tr>
            )}
          </tbody>
        </table>
      </div>
      <p className="muted small">
        <span className="sw-c c1">●</span> zit in ARNET OS van die editie of is een koppeling voor die editie · <span className="sw-c c2">○</span> aanbevolen (Flathub) ·{" "}
        <span className="sw-c c3">◆</span> via je eigen Zapier, Make of n8n · – niet bedoeld voor die editie. Programma's die alleen op deze computer zijn gevonden, staan bij
        "Alle software".
      </p>
    </div>
  );
}

function PerAgent({ reg }: { reg: SoftwareRegistry }) {
  if (reg.agents.length === 0) return <p className="muted">Geen agents in deze editie.</p>;
  const under = (tool: string) => [...new Set(reg.entries.filter((e) => e.tool === tool && e.route !== "webhook").map((e) => e.name))];
  return (
    <div className="stack">
      <div className="sw-scroll">
        <table className="sw-table sw-mx" aria-label="Rechten per agent">
          <thead>
            <tr>
              <th>Agent</th>
              {reg.tools.map(([id, label]) => (
                <th key={id} title={[label, ...under(id)].join(" · ")}>
                  {TOOL_SHORT[id] ?? label}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {reg.agents.map((a) => (
              <tr key={a.id}>
                <td className="sw-name">{a.name}</td>
                {reg.tools.map(([id]) => {
                  const x = a.tools[id];
                  return (
                    <td key={id}>
                      {x === "schrijven" ? (
                        <span className="sw-c c3" title="mag meer dan lezen: gebruiken, maken, wijzigen of versturen" aria-label="schrijven">
                          S
                        </span>
                      ) : x === "lezen" ? (
                        <span className="sw-c c1" title="mag lezen" aria-label="lezen">
                          L
                        </span>
                      ) : (
                        <span className="sw-c c0" aria-label="geen toegang">
                          –
                        </span>
                      )}
                    </td>
                  );
                })}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <p className="muted small">
        <span className="sw-c c1">L</span> mag lezen · <span className="sw-c c3">S</span> mag meer dan lezen: gebruiken, maken, wijzigen of versturen (geld, publiceren en versturen
        vragen altijd jouw akkoord) · – geen toegang. Dit zijn de echte rechten uit de instellingen van elke agent; wijzigen doe je bij Agents → instellingen.
      </p>
    </div>
  );
}

export function SoftwareRegister() {
  const { backend } = useApp();
  const [reg, setReg] = useState<SoftwareRegistry | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [tab, setTab] = useState<"alle" | "editie" | "agent">("alle");
  useEffect(() => {
    let live = true;
    backend
      .softwareRegistry()
      .then((r) => live && setReg(r))
      .catch((e) => live && setError(errorText(e)));
    return () => {
      live = false;
    };
  }, [backend]);
  const edName = reg ? (reg.editions.find(([id]) => id === reg.edition)?.[1] ?? reg.edition) : "";
  // Geen gegevens = "…", nooit een 0.
  const kpi = (label: string, v: number | undefined, cls = "") => (
    <div className="sw-k" role="group" aria-label={label}>
      <small>{label}</small>
      <b className={cls}>{v === undefined ? "…" : v}</b>
    </div>
  );
  return (
    <div className="stack" role="region" aria-label="Software-register">
      <p className="lead">
        Alle software die ARNET kent: wat op deze computer staat, wat gekoppeld is, wat via je eigen Zapier, Make of n8n kan, en wat elke agent ermee mag. Hier kijk je
        alleen; installeren en koppelen gaat via Ontdekken en Koppelingen.
      </p>
      {error && <div className="error-banner">Kon het register niet laden: {error}</div>}
      <div className="sw-kpis">
        {kpi("In het register", reg?.counts.total)}
        {kpi("Op deze computer gevonden", reg?.counts.installed)}
        {kpi("Gekoppeld (account + sleutel)", reg?.counts.connected)}
        {kpi("Sleutel aanwezig, niet gecontroleerd", reg?.counts.key_only, reg && reg.counts.key_only > 0 ? "warn" : "")}
        {kpi(`Bedoeld voor ${edName ? shortEdition(edName) : "jouw editie"}`, reg?.counts.for_edition)}
      </div>
      <div className="tabs" role="tablist" aria-label="Weergave">
        {(
          [
            ["alle", "Alle software"],
            ["editie", "Per editie"],
            ["agent", "Per agent"],
          ] as const
        ).map(([id, l]) => (
          <button key={id} role="tab" aria-selected={tab === id} className={tab === id ? "on" : undefined} onClick={() => setTab(id)}>
            {l}
          </button>
        ))}
      </div>
      {!reg && !error && <p className="muted">Laden…</p>}
      {reg && tab === "alle" && <AllSoftware reg={reg} />}
      {reg && tab === "editie" && <PerEdition reg={reg} />}
      {reg && tab === "agent" && <PerAgent reg={reg} />}
      <p className="muted small">
        "Verbonden" alleen met een gekoppeld account én een sleutel in de sleutelkluis van je computer (keyring). "Niet gevonden" = niet op deze computer aangetroffen. Via Zapier, Make of n8n kan ARNET
        alleen versturen (met jouw akkoord), niet lezen; of een app daar zit, controleer je in je eigen account.
      </p>
    </div>
  );
}
