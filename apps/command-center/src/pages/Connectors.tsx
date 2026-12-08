import { useCallback, useEffect, useState } from "react";
import { useApp } from "../App";
import { Uitleg } from "../components/Uitleg";
import { errorText } from "../lib/api";
import type { ConnectorServer, Memory, NewConnector, SecretStatus } from "../lib/types";
import { SecretField } from "./SettingsPage";

/**
 * Universal Software Connector (B165): software van buiten koppelen via MCP, met een recht per tool.
 * Alles staat standaard uit; "lezen" alleen voor tools die de server als alleen-lezen aanmerkt; al het
 * andere vraagt per keer jouw goedkeuring. Tokens gaan alleen naar de keyring.
 */

type Note = { ok: boolean; text: string } | null;

const PERM_LABEL: Record<string, string> = { uit: "Uit", lezen: "Lezen (zonder goedkeuring)", akkoord: "Met jouw akkoord" };

function Server({ s, reload, setNote }: { s: ConnectorServer; reload: () => void; setNote: (n: Note) => void }) {
  const { backend } = useApp();
  const [busy, setBusy] = useState(false);
  const refresh = async () => {
    setBusy(true);
    try {
      const r = await backend.connectorRefresh(s.id);
      setNote({ ok: true, text: `${r.name}: ${r.tools.length} tool(s) opgehaald. Nieuwe tools staan uit.` });
    } catch (e) {
      setNote({ ok: false, text: `${s.name}: ${errorText(e)}` });
    } finally {
      setBusy(false);
      reload();
    }
  };
  return (
    <li className="cm-item" aria-label={`Connector ${s.name}`}>
      <div className="cm-item-head">
        <b>{s.name}</b>
        <span className="muted small">
          {s.kind === "programma" ? `Programma: ${[s.command, ...s.args].join(" ")}` : `Adres: ${s.url}${s.token_slot ? ` · token ${s.token_slot}` : ""}`}
        </span>
      </div>
      <p className="muted small">
        {s.last_checked_at ? `Laatst gecontroleerd: ${new Date(s.last_checked_at).toLocaleString("nl-NL")}` : "Nog niet verbonden."}
        {s.last_error && <span className="cn-err"> Fout: {s.last_error}</span>}
      </p>
      {s.tools.length > 0 && (
        <div className="sw-scroll">
          <table className="sw-table" aria-label={`Tools van ${s.name}`}>
            <thead>
              <tr>
                <th>Tool</th>
                <th>Omschrijving</th>
                <th>Volgens de server</th>
                <th>Agents mogen</th>
              </tr>
            </thead>
            <tbody>
              {s.tools.map((t) => (
                <tr key={t.name}>
                  <td className="sw-name">{t.name}</td>
                  <td className="small">{t.description || "–"}</td>
                  <td className="small">{t.read_only ? "alleen lezen" : "kan iets veranderen"}</td>
                  <td>
                    <select
                      aria-label={`Recht voor ${t.name}`}
                      value={t.permission}
                      onChange={async (e) => {
                        try {
                          await backend.connectorPermission(s.id, t.name, e.target.value);
                          reload();
                        } catch (err) {
                          setNote({ ok: false, text: errorText(err) });
                        }
                      }}
                    >
                      {(["uit", "lezen", "akkoord"] as const).map((p) => (
                        <option key={p} value={p} disabled={p === "lezen" && !t.read_only}>
                          {PERM_LABEL[p]}
                        </option>
                      ))}
                    </select>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
      <div className="row">
        <button className="btn small" disabled={busy} onClick={refresh}>
          {busy ? "Verbinden…" : "Verbinden en tools ophalen"}
        </button>
        <button
          className="btn small ghost"
          onClick={async () => {
            try {
              await backend.connectorDelete(s.id);
              reload();
            } catch (e) {
              setNote({ ok: false, text: errorText(e) });
            }
          }}
        >
          Verwijderen
        </button>
      </div>
    </li>
  );
}

export function Connectors() {
  const { backend, navigate } = useApp();
  const [list, setList] = useState<ConnectorServer[] | null>(null);
  const [prefs, setPrefs] = useState<Memory[] | null>(null);
  const [prefConnector, setPrefConnector] = useState("Shopify");
  const [prefTitle, setPrefTitle] = useState("");
  const [prefContent, setPrefContent] = useState("");
  const [secrets, setSecrets] = useState<SecretStatus[]>([]);
  const [note, setNote] = useState<Note>(null);
  const [form, setForm] = useState<NewConnector>({ name: "", kind: "programma", command: "", args: [], url: "", token_slot: null });
  const [argsText, setArgsText] = useState("");
  const reload = useCallback(() => void backend.connectorsList().then(setList).catch((e) => setNote({ ok: false, text: errorText(e) })), [backend]);
  const reloadPrefs = useCallback(() => void backend.connectorPreferencesList(null).then(setPrefs).catch(() => setPrefs([])), [backend]);
  const reloadSecrets = useCallback(() => void backend.secretStatus().then(setSecrets).catch(() => setSecrets([])), [backend]);
  useEffect(reload, [reload]);
  useEffect(reloadPrefs, [reloadPrefs]);
  useEffect(reloadSecrets, [reloadSecrets]);
  const savePref = async () => {
    try {
      const m = await backend.connectorPreferenceSave(prefConnector, prefTitle, prefContent);
      setNote({ ok: true, text: `Voorkeur opgeslagen voor ${m.project}: "${m.title}". ARIA en je agents nemen die voortaan automatisch mee.` });
      setPrefTitle("");
      setPrefContent("");
      reloadPrefs();
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    }
  };
  const slot = form.kind === "https" && form.token_slot ? secrets.find((x) => x.name === `connector_token_${form.token_slot}`) : undefined;
  const add = async () => {
    try {
      const s = await backend.connectorAdd({ ...form, args: argsText.split("\n").map((a) => a.trim()).filter(Boolean) });
      setNote({ ok: true, text: `${s.name} toegevoegd. Klik op "Verbinden en tools ophalen".` });
      setForm({ name: "", kind: form.kind, command: "", args: [], url: "", token_slot: null });
      setArgsText("");
      reload();
    } catch (e) {
      setNote({ ok: false, text: errorText(e) });
    }
  };
  return (
    <div className="stack" role="region" aria-label="Connectors">
      <p className="lead">
        <b>Voor gevorderden.</b> Hier geef je je hulpjes toegang tot extra programma's. Twijfel je, dan heb je dit niet nodig: de gewone koppelingen staan bij
        het tabblad <b>Apps koppelen</b>.
      </p>
      <p className="muted">
        Koppel software van buiten via MCP (Model Context Protocol), zodat je agents er tools van kunnen gebruiken. Elke tool staat standaard <b>uit</b>; jij kiest
        per tool wat mag.
        <Uitleg term="MCP">Een afgesproken manier waarop een AI-hulpje een ander programma kan gebruiken, zoals een stekker die overal in past. Het programma moet MCP ondersteunen; de maker vermeldt dat meestal op zijn website.</Uitleg>
      </p>
      <section className="card stack">
        <h2 className="section-title">Drie routes</h2>
        <ul className="small cn-routes">
          <li>
            <b>API</b>: de vaste koppelingen (Shopify, Google, Microsoft, Meta, Notion, webhooks) staan bij{" "}
            <button className="linklike" onClick={() => navigate("apps")}>
              Koppelingen
            </button>
            .
          </li>
          <li>
            <b>MCP</b>: hier. Een programma op deze computer of een https-adres.
          </li>
          <li>
            <b>Browser</b>: agents lezen openbare webpagina's. Een browser echt bedienen (klikken, formulieren) zit er nog niet in.
          </li>
        </ul>
      </section>
      {note && (
        <p className={note.ok ? "cm-ok" : "error-banner"} role={note.ok ? "status" : "alert"}>
          {note.text}
        </p>
      )}
      <section className="card stack" role="group" aria-label="Connector toevoegen">
        <h2 className="section-title">Connector toevoegen</h2>
        <input type="text" aria-label="Naam van de connector" placeholder="Naam, bijv. Documenten" value={form.name} onChange={(e) => setForm({ ...form, name: e.target.value })} />
        <select aria-label="Soort connector" value={form.kind} onChange={(e) => setForm({ ...form, kind: e.target.value as NewConnector["kind"] })}>
          <option value="programma">Programma op deze computer</option>
          <option value="https">Adres (https)</option>
        </select>
        {form.kind === "programma" ? (
          <>
            <input type="text" aria-label="Programma" placeholder="Programma, bijv. npx" value={form.command} onChange={(e) => setForm({ ...form, command: e.target.value })} />
            <textarea aria-label="Onderdelen, één per regel" rows={2} placeholder={"Onderdelen, één per regel, bijv.\n-y\n@modelcontextprotocol/server-filesystem"} value={argsText} onChange={(e) => setArgsText(e.target.value)} />
            <p className="muted small">ARNET start dit programma alleen als jij op "Verbinden" klikt of als een agent een tool gebruikt die jij hebt opengezet.</p>
          </>
        ) : (
          <>
            <input type="text" aria-label="Adres van de server" placeholder="https://…" value={form.url} onChange={(e) => setForm({ ...form, url: e.target.value })} />
            <select aria-label="Token" value={form.token_slot ?? ""} onChange={(e) => setForm({ ...form, token_slot: e.target.value ? Number(e.target.value) : null })}>
              <option value="">Geen token</option>
              {[1, 2, 3, 4, 5].map((n) => (
                <option key={n} value={n}>
                  Token {n} (keyring)
                </option>
              ))}
            </select>
            {slot && <SecretField status={slot} onChanged={reloadSecrets} />}
          </>
        )}
        <div className="row">
          <button className="btn" onClick={add}>
            Toevoegen
          </button>
        </div>
      </section>
      <section className="card stack" role="group" aria-label="Voorkeuren per koppeling">
        <h2 className="section-title">Voorkeuren per koppeling</h2>
        <p className="muted small">
          Bewaar vaste afspraken per koppeling (bijv. prijsafspraken voor Shopify of toon voor WhatsApp). ARIA en je agents nemen goedgekeurde voorkeuren automatisch mee.
          Je kunt ze ook direct in de chat opgeven: <i>“onthoud voor Shopify dat prijzen altijd op ,95 eindigen”</i>. Sleutels en wachtwoorden worden geweigerd.
        </p>
        <div className="grid three">
          <label className="field">
            <span>Koppeling</span>
            <input type="text" aria-label="Koppeling voor voorkeur" placeholder="bijv. Shopify, bol.com, WhatsApp" value={prefConnector} onChange={(e) => setPrefConnector(e.target.value)} />
          </label>
          <label className="field">
            <span>Korte naam (optioneel)</span>
            <input type="text" aria-label="Titel van voorkeur" placeholder="bijv. Prijzen" value={prefTitle} onChange={(e) => setPrefTitle(e.target.value)} />
          </label>
          <label className="field">
            <span>Voorkeur</span>
            <input type="text" aria-label="Inhoud van voorkeur" placeholder="bijv. Prijzen eindigen altijd op ,95" value={prefContent} onChange={(e) => setPrefContent(e.target.value)} />
          </label>
        </div>
        <div className="row">
          <button className="btn" disabled={!prefConnector.trim() || !prefContent.trim()} onClick={savePref}>
            Voorkeur opslaan
          </button>
        </div>
        {prefs && prefs.length === 0 && <p className="muted small">Nog geen koppelingsvoorkeuren opgeslagen.</p>}
        {prefs && prefs.length > 0 && (
          <ul className="cm-list" aria-label="Lijst koppelingsvoorkeuren">
            {prefs.map((p) => (
              <li key={p.id} className="cm-item">
                <div className="row between" style={{ gap: 8, flexWrap: "wrap" }}>
                  <div>
                    <span className="badge ok">{p.project}</span> <b>{p.title}</b>
                    {!p.approved && <span className="badge demo"> Wacht op goedkeuring</span>}
                    <div className="muted small">{p.content}</div>
                  </div>
                  <div className="row">
                    {!p.approved && (
                      <button
                        className="btn small primary"
                        onClick={async () => {
                          try {
                            await backend.memoryApprove(p.id);
                            reloadPrefs();
                          } catch (e) {
                            setNote({ ok: false, text: errorText(e) });
                          }
                        }}
                      >
                        Goedkeuren
                      </button>
                    )}
                    <button
                      className="btn small ghost"
                      onClick={async () => {
                        try {
                          await backend.memoryDelete(p.id);
                          reloadPrefs();
                        } catch (e) {
                          setNote({ ok: false, text: errorText(e) });
                        }
                      }}
                    >
                      Verwijderen
                    </button>
                  </div>
                </div>
              </li>
            ))}
          </ul>
        )}
      </section>
      <section className="card stack" role="group" aria-label="Mijn connectors">
        <h2 className="section-title">Mijn connectors</h2>
        {list === null && <p className="muted">Laden…</p>}
        {list?.length === 0 && <p className="muted">Nog geen connectors.</p>}
        <ul className="cm-list">
          {list?.map((s) => (
            <Server key={s.id} s={s} reload={reload} setNote={setNote} />
          ))}
        </ul>
        <p className="muted small">
          Een agent heeft daarnaast het recht "Gekoppelde apps" nodig (Agents → instellingen). "Met jouw akkoord" betekent: elke aanroep wacht bij Goedkeuringen. Wat een
          tool teruggeeft, wordt gecontroleerd op sturingspogingen en ingekort.
        </p>
      </section>
    </div>
  );
}
