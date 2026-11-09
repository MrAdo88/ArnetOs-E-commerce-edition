import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useApp } from "../App";
import { errorText } from "../lib/api";

interface Workflow { id: string; name: string; active: boolean }
interface Execution { id: string; workflow_id: string | null; status: string; started_at: string | null; stopped_at: string | null }
interface Page<T> { data: T[]; next_cursor: string | null }
interface WorkflowInspection {
  id: string; name: string; version_id: string | null; active: boolean; node_count: number;
  potentially_effectful_count: number; node_types_to_review: string[];
}

const desktop = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

/** Native n8n management; ordinary outgoing workflow triggers use ARNET's approved webhooks. */
export function N8nPanel() {
  const { backend, navigate, n8nDraft, setN8nDraft } = useApp();
  const [address, setAddress] = useState("");
  const [apiKey, setApiKey] = useState("");
  const [saved, setSaved] = useState(false);
  const [keyStored, setKeyStored] = useState(false);
  const [urlStored, setUrlStored] = useState(false);
  const [connected, setConnected] = useState(false);
  const [workflows, setWorkflows] = useState<Workflow[]>([]);
  const [nextCursor, setNextCursor] = useState<string | null>(null);
  const [executions, setExecutions] = useState<Execution[]>([]);
  const [selected, setSelected] = useState<string | null>(null);
  const [inspection, setInspection] = useState<WorkflowInspection | null>(null);
  const [working, setWorking] = useState(false);
  const [note, setNote] = useState("");
  const [draftName, setDraftName] = useState("");
  const [draftPurpose, setDraftPurpose] = useState("");
  const [previewDraft, setPreviewDraft] = useState(false);
  const [createdDraft, setCreatedDraft] = useState<Workflow | null>(null);
  // Reuse the request ID on retry. Server-side deduplication depends on the n8n instance.
  const draftRequestId = useRef<string | null>(null);
  // ARIA can suggest a draft in natural language; only a person can confirm its creation.
  useEffect(() => {
    if (!n8nDraft) return;
    setDraftName(n8nDraft.name);
    setDraftPurpose(n8nDraft.purpose);
    setPreviewDraft(true);
    setCreatedDraft(null);
    draftRequestId.current = null;
    setN8nDraft(null);
  }, [n8nDraft, setN8nDraft]);



  const refreshSecrets = async () => {
    const s = await backend.secretStatus();
    setKeyStored(s.some((x) => x.name === "n8n_api_key" && x.stored));
    setUrlStored(s.some((x) => x.name === "n8n_base_url" && x.stored));
  };
  useEffect(() => { void refreshSecrets().catch(() => setNote("Kon de beveiligde opslag niet uitlezen")); }, [backend]); // eslint-disable-line react-hooks/exhaustive-deps

  const action = async (f: () => Promise<void>) => {
    setWorking(true);
    setNote("");
    try { await f(); }
    catch (e) { setNote(errorText(e)); }
    finally { setWorking(false); }
  };

  const test = async () => {
    const status = await invoke<{ connected: boolean; address: string }>("n8n_status");
    setConnected(status.connected);
    setNote(status.connected ? "n8n-verbinding gecontroleerd. Workflows zijn nu beschikbaar." : "n8n niet verbonden.");
  };

  const loadWorkflows = async (cursor: string | null = null) => {
    const page = await invoke<Page<Workflow>>("n8n_workflows", { cursor });
    setWorkflows(page.data);
    setNextCursor(page.next_cursor);
    setExecutions([]);
    setSelected(null);
    setInspection(null);
    setConnected(true);
    if (page.data.length === 0) setNote("Er zijn geen workflows zichtbaar voor deze n8n API-sleutel.");
  };

  const save = () => action(async () => {
    const origin = address.trim();
    const key = apiKey.trim();
    if (key && !origin) throw new Error("Vul ook het n8n-adres in dat bij deze sleutel hoort.");
    setConnected(false);
    setWorkflows([]);
    setExecutions([]);
    setInspection(null);
    setSelected(null);
    setNextCursor(null);
    if (origin) await backend.setSecret("n8n_base_url", origin);
    if (key) await backend.setSecret("n8n_api_key", JSON.stringify({ origin, key }));
    setApiKey("");
    setSaved(true);
    await refreshSecrets();
    await test();
    await loadWorkflows();
  });

  const disconnect = () => {
    if (!window.confirm("n8n ontkoppelen? ARNET verwijdert het adres en de API-sleutel uit de sleutelkluis.")) return;
    void action(async () => {
      await backend.deleteSecret("n8n_api_key");
      await backend.deleteSecret("n8n_base_url");
      setConnected(false);
      setWorkflows([]);
      setExecutions([]);
      setSelected(null);
      setInspection(null);
      setAddress("");
      setSaved(false);
      await refreshSecrets();
      setNote("n8n is ontkoppeld. De sleutels zijn uit de beveiligde opslag verwijderd.");
    });
  };

  const toggle = (w: Workflow) => {
    if (!inspection || inspection.id !== w.id || !inspection.version_id) {
      setNote("Bekijk eerst de actuele workflowcontrole. Een workflow zonder versie-ID kan ARNET niet wijzigen.");
      return;
    }
    if (inspection.active !== w.active) {
      setInspection(null);
      setNote("De status van deze workflow is veranderd. Haal de lijst opnieuw op en controleer de workflow opnieuw.");
      return;
    }
    const verb = w.active ? "deactiveren" : "activeren";
    const warning = inspection.potentially_effectful_count
      ? "\nWaarschuwing: " + inspection.potentially_effectful_count + " nodes verdienen extra controle in n8n."
      : "";
    if (!window.confirm('Wil je workflow "' + inspection.name + '" echt ' + verb + '? Dit verandert jouw n8n-server.' + warning)) return;
    void action(async () => {
      await invoke("n8n_set_active", { workflowId: w.id, expectedVersion: inspection.version_id, active: !w.active, confirmed: true });
      await loadWorkflows();
      setNote("n8n heeft de opdracht verwerkt. Controleer de bijgewerkte status.");
    });
  };

  const updateDraft = (field: "name" | "purpose", value: string) => {
    if (field === "name") setDraftName(value);
    else setDraftPurpose(value);
    setPreviewDraft(false);
    setCreatedDraft(null);
    draftRequestId.current = null;
  };

  const createDraft = () => {
    const name = draftName.trim();
    const purpose = draftPurpose.trim();
    if (!name || !purpose || name.length > 120 || purpose.length > 1000) {
      setNote("Vul een naam (max. 120 tekens) en doel (max. 1000 tekens) in.");
      return;
    }
    // Final explicit consent is separate from simply preparing a draft.
    if (!window.confirm("In n8n een NIEUW, INACTIEF concept aanmaken?\n\nNaam: " + name + "\nDoel: " + purpose + "\n\nEr worden geen klanten benaderd of andere externe acties uitgevoerd.")) return;
    void action(async () => {
      if (!draftRequestId.current) draftRequestId.current = crypto.randomUUID();
      const workflow = await invoke<Workflow>("n8n_create_draft", {
        name, purpose, confirmed: true, requestId: draftRequestId.current
      });
      setCreatedDraft(workflow);
      setPreviewDraft(false);
      draftRequestId.current = null;
      // Even if list refresh fails, don't hide the successful creation result.
      try { await loadWorkflows(); } catch { /* user can refresh manually */ }
      setNote('Concept "' + workflow.name + '" is aangemaakt met ID ' + workflow.id + ". Het is niet geactiveerd; voeg de gewenste nodes eerst handmatig toe in n8n.");
    });
  };

  return (
    <section className="ia" data-skin="n8n" role="region" aria-label="n8n koppelen" style={{ "--ia-accent": "#ed4b71", "--ia-soft": "#fff1f5" } as React.CSSProperties}>
    <div className="card stack">
      <h2>n8n koppelen aan ARNET OS</h2>
      <h3>Wat ARNET OS mag</h3>
      <p>Workflows en uitvoeringen lezen; activeren of deactiveren alleen met jouw bevestiging.</p>
      <div className="row between">
        <div>
          <h2>n8n — Workflow-automatisering</h2>
          <p>Koppel je eigen n8n Cloud of self-hosted omgeving. ARNET bewaart je API-sleutel alleen in de systeemkluis.</p>
        </div>
        <span className={connected ? "badge ok" : "badge planned"}>{connected ? "API gecontroleerd" : keyStored && urlStored ? "Ingesteld, niet getest" : "Niet verbonden"}</span>
      </div>
      {!desktop && <p role="status">De echte n8n-koppeling werkt alleen in de geïnstalleerde ARNET Desktop-app. Dit webvoorbeeld voert geen API-acties uit.</p>}
      <div className="row wrap" style={{ gap: 12 }}>
        <label style={{ flex: "1 1 230px" }}>n8n-basisadres
          <input aria-label="n8n-basisadres" type="url" placeholder="https://mijn-team.app.n8n.cloud" value={address} onChange={(e) => setAddress(e.target.value)} autoComplete="url" />
        </label>
        <label style={{ flex: "1 1 230px" }}>Persoonlijke n8n API-sleutel
          <input aria-label="n8n API-sleutel" type="password" placeholder={keyStored ? "Sleutel opgeslagen — laat leeg om te behouden" : "Plak je API-sleutel"} value={apiKey} onChange={(e) => setApiKey(e.target.value)} autoComplete="off" />
        </label>
      </div>
      <p className="muted">Gebruik HTTPS. Alleen lokaal op deze computer mag http://localhost:5678. ARNET weigert redirects, ongecontroleerde DNS-adressen en onveilige proxies.</p>
      <div className="row wrap" style={{ gap: 8 }}>
        <button className="btn primary" disabled={!desktop || working || (!address.trim() && !apiKey.trim())} onClick={() => void save()}>Opslaan en verbinding testen</button>
        <button className="btn" disabled={!desktop || working || !keyStored || !urlStored} onClick={() => void action(test)}>Verbinding opnieuw testen</button>
        <button className="btn" disabled={!desktop || working || !keyStored || !urlStored} onClick={() => void action(() => loadWorkflows())}>Workflows ophalen</button>
        <button className="btn" disabled={!desktop || working || (!keyStored && !urlStored)} onClick={disconnect}>Ontkoppelen</button>
      </div>
      <p>Maak je sleutel in n8n via <strong>Settings → n8n API</strong>. Geef zo min mogelijk rechten. De sleutel komt niet in de browser of in het actielogboek.</p>
      {saved && !connected && <p role="status">Gegevens opgeslagen; de verbinding is nog niet bevestigd.</p>}
      {note && <p role="status">{note}</p>}
      <hr />
      <h3>Nieuw workflowconcept voorbereiden</h3>
      <p>Beschrijf wat de automatisering uiteindelijk moet doen. ARNET maakt uitsluitend een <strong>inactief startconcept</strong> aan, geen complete werkende automatisering. Je voegt de echte koppelingen en stappen zelf toe in n8n.</p>
      <label>Naam van het concept
        <input aria-label="Naam nieuw n8n-concept" maxLength={120} placeholder="Bijvoorbeeld: Nieuwe webshopbestelling controleren" value={draftName} onChange={(e) => updateDraft("name", e.target.value)} />
      </label>
      <label>Wat moet de workflow uiteindelijk doen?
        <textarea aria-label="Doel nieuw n8n-concept" maxLength={1000} rows={3} placeholder="Bij een nieuwe bestelling controleren of alles klopt en een klantbericht ter goedkeuring voorbereiden." value={draftPurpose} onChange={(e) => updateDraft("purpose", e.target.value)} />
      </label>
      <button className="btn" disabled={!desktop || working || !keyStored || !urlStored || !draftName.trim() || !draftPurpose.trim()} onClick={() => setPreviewDraft(true)}>Concept bekijken</button>
      {previewDraft && (
        <div className="card stack" role="region" aria-label="Voorbeeld n8n-concept">
          <h4>Controleer vóór aanmaken</h4>
          <p><strong>Naam:</strong> {draftName.trim()}</p>
          <p><strong>Doel:</strong> {draftPurpose.trim()}</p>
          <p>De werkstroom bevat alleen een handmatige start, de omschrijving en geen externe acties. De nieuwe workflow blijft uitgeschakeld. n8n kan de conceptgegevens opslaan.</p>
          <button className="btn primary" disabled={!desktop || working || !keyStored || !urlStored} onClick={createDraft}>Bevestigen en als inactief concept aanmaken</button>
        </div>
      )}
      {createdDraft && <p role="status">Aangemaakt: {createdDraft.name} (ID {createdDraft.id}). Niet actief: open n8n om verder te bouwen.</p>}
      <hr />
      <div className="row between"><h3>Workflows ({workflows.length} op deze pagina)</h3><small>Activeren en deactiveren vereist jouw bevestiging</small></div>
      {workflows.map((w) => (
        <div key={w.id} className="row between" style={{ padding: "10px 0", borderBottom: "1px solid var(--border, #444)", gap: 12, flexWrap: "wrap" }}>
          <div><strong>{w.name}</strong><div><small>{w.active ? "Actief" : "Uitgeschakeld"} · ID: {w.id}</small></div></div>
          <div className="row" style={{ gap: 8 }}>
            <button className="btn small" disabled={working} onClick={() => void action(async () => {
              const page = await invoke<Page<Execution>>("n8n_executions", { workflowId: w.id });
              setSelected(w.id); setExecutions(page.data);
            })}>Uitvoeringen</button>
            <button className="btn small" disabled={working} onClick={() => void action(async () => {
              setInspection(null);
              const review = await invoke<WorkflowInspection>("n8n_inspect", { workflowId: w.id });
              setInspection(review);
              setNote("Workflowcontrole opgehaald. Geen inloggegevens of node-inhoud worden getoond.");
            })}>Veiligheidscontrole</button>
            <button className="btn small" disabled={working || inspection?.id !== w.id || !inspection.version_id} onClick={() => toggle(w)}>{w.active ? "Deactiveren" : "Activeren"}</button>
          </div>
        </div>
      ))}
      {inspection && <div className="card stack" role="region" aria-label="n8n veiligheidscontrole">
        <h3>Controle: {inspection.name}</h3>
        <p>Nodes: {inspection.node_count}. Mogelijk uitvoerende nodes: {inspection.potentially_effectful_count}. Versie: {inspection.version_id ?? "onbekend"}.</p>
        {inspection.potentially_effectful_count > 0 && (
          <p role="alert">Controleer de volgende node-typen en hun rechten in n8n voordat je activeert. ARNET kan hun gedrag niet garanderen.</p>
        )}
        {inspection.node_types_to_review.length > 0 && (
          <ul>{inspection.node_types_to_review.map((type) => <li key={type}>{type}</li>)}</ul>
        )}
        <p>Deze controle toont geen geheime API-sleutels, nodeparameters of klantgegevens. Een wijziging in de workflowversie blokkeert de actie.</p>
      </div>}
      {nextCursor && <button className="btn" disabled={working} onClick={() => void action(() => loadWorkflows(nextCursor))}>Volgende workflows</button>}
      {selected && <div className="stack">
        <h3>Laatste uitvoeringen van workflow {selected}</h3>
        {executions.length === 0 ? <p>Geen uitvoeringen gevonden.</p> : executions.map((e) => (
          <div key={e.id}><strong>{e.status || "Status onbekend"}</strong> · #{e.id} <small>{e.started_at || "Start onbekend"}</small></div>
        ))}
      </div>}
      <hr />
      <h3>Workflows laten uitvoeren</h3>
      <p>Gebruik een productie-webhook in n8n om een workflow vanuit ARIA of een agent te starten. Externe acties blijven via de bestaande ARNET-goedkeuringen lopen; er is geen automatische uitvoering zonder toestemming.</p>
      <button className="btn" onClick={() => navigate("apps", "webhooks")}>Webhook voor n8n instellen</button>
      <a href="https://docs.n8n.io/api/" target="_blank" rel="noreferrer">Officiële n8n API-handleiding</a>
    </div>
    </section>
  );
}
