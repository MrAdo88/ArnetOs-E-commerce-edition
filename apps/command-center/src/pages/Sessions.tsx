import { useCallback, useEffect, useRef, useState } from "react";
import { Archive, ArchiveRestore, Copy, Folder, FolderOpen, FolderPlus, FolderX, Loader2, MessageSquarePlus, MoreHorizontal, PanelRightClose, PanelRightOpen, Pencil, Pin, PinOff, Search, Trash2 } from "lucide-react";
import { useApp } from "../App";
import { Chat } from "../components/Chat";
import { SessionActivityPanel } from "../components/SessionActivityPanel";
import { currentTurn, say as speechSay } from "../lib/ariaSpeech";
import { splitSentences } from "../lib/sentences";
import { errorText } from "../lib/api";
import { formatDateTime } from "../lib/format";
import { usePolled } from "../lib/hooks";
import { useT } from "../i18n";
import type { AssistantConversation, AssistantView, SessieStatus } from "../lib/types";

/**
 * Sessies (B263, Universal Agent Workspace): de bestaande gesprekken als losse werksessies.
 * Links de sessies (zoeken, vastpinnen, archiveren, kopiëren, hernoemen, wissen), in het midden het
 * gesprek (dezelfde Chat met dezelfde regels), rechts wat er in deze sessie echt gebeurt: het werk van
 * de specialisten (live, met stoppen en opnieuw proberen) en wat op jouw akkoord wacht.
 * Geen tweede brein of tweede opslag (B208): alles loopt via assistent.rs en werk.rs.
 */
export function Sessions({ embedded = false }: { embedded?: boolean } = {}) {
  const { backend, weergave, dashInbox, lastSession, setLastSession } = useApp();
  const [query, setQuery] = useState("");
  const [archived, setArchived] = useState(false);
  const [list, setList] = useState<AssistantConversation[]>([]);
  // B283: terug naar de chat = de sessie die open stond, niet een lege nieuwe.
  const [selected, setSelected] = useState<number | null>(lastSession);
  useEffect(() => setLastSession(selected), [selected, setLastSession]);
  const [newAgent, setNewAgent] = useState("aria");
  const [view, setView] = useState<AssistantView | null>(null);
  const [renaming, setRenaming] = useState<{ id: number; title: string } | null>(null);
  const [confirmDelete, setConfirmDelete] = useState<number | null>(null);
  // B283: per sessie één knop met drie puntjes; de handelingen klappen daaronder open.
  const [menuFor, setMenuFor] = useState<number | null>(null);
  useEffect(() => {
    if (menuFor === null) return;
    const close = (e: MouseEvent) => {
      if (!(e.target as HTMLElement | null)?.closest?.(".ses-menu-wrap")) setMenuFor(null);
    };
    document.addEventListener("mousedown", close);
    return () => document.removeEventListener("mousedown", close);
  }, [menuFor]);
  const [error, setError] = useState<string | null>(null);
  // B420: lokale sessie starten: een bestaande map kiezen of een nieuwe map maken.
  const [localOpen, setLocalOpen] = useState(false);
  const [localName, setLocalName] = useState("");
  const [localBase, setLocalBase] = useState("");
  useEffect(() => {
    if (localOpen && !localBase) void backend.werkmapBasis().then(setLocalBase).catch(() => undefined);
  }, [localOpen, localBase, backend]);
  // Op het dashboard (B263) staat de activiteit standaard dicht, maar opent automatisch zodra agents aan het werk gaan of akkoord vragen (B390).
  const [panel, setPanel] = useState(!embedded);
  const panelManuallyClosed = useRef(false);
  const [find, setFind] = useState("");
  // Elke klik op een sessie haalt hem vers op, ook als hij al open was.
  const [reloadKey, setReloadKey] = useState(0);
  const openSession = (id: number) => {
    setSelected(id);
    setReloadKey((k) => k + 1);
  };
  const agents = usePolled(useCallback(() => backend.listAgents(), [backend]), 30_000);
  // B514: de status van elke sessie (draaiend icoontje, blauw of oranje stipje), vaak ververst want hij verandert snel.
  const { t } = useT();
  const statusPoll = usePolled(useCallback(() => backend.sessieStatussen(), [backend]), 2_000);
  const statusVan = new Map<number, SessieStatus>((statusPoll.data ?? []).map((s) => [s.id, s]));
  const markRead = useCallback(
    (id: number) => {
      void Promise.resolve()
        .then(() => backend.sessieGelezen(id))
        .then(() => statusPoll.reload())
        .catch(() => undefined);
    },
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [backend],
  );
  // De open sessie heeft niets ongelezens: komt er een antwoord binnen terwijl hij open staat, dan is het meteen gelezen.
  const selectedOngelezen = selected !== null && statusVan.get(selected)?.status === "ongelezen";
  useEffect(() => {
    if (selected !== null && selectedOngelezen) markRead(selected);
  }, [selected, selectedOngelezen, markRead]);
  const register = usePolled(useCallback(() => backend.aiRegisterOverview(), [backend]), 60_000);

  const reload = useCallback(async () => {
    try {
      setList(await backend.assistantSearch(null, query, archived));
    } catch (e) {
      setError(errorText(e));
    }
  }, [backend, query, archived]);
  useEffect(() => {
    const id = setTimeout(() => void reload(), 150);
    return () => clearTimeout(id);
  }, [reload]);

  const current = list.find((c) => c.id === selected) ?? (view && view.conversation.id === selected ? view.conversation : null);
  const agent = current?.agent_id ?? newAgent;
  const agentName = (id: string) => (id === "aria" ? weergave.assistant_name : agents.data?.find((a) => a.id === id)?.name ?? id);

  // De Chat meldt welke sessie open is; een nieuw aangemaakte sessie wordt zo vanzelf geselecteerd.
  const onConversation = useCallback(
    (v: AssistantView | null) => {
      setView(v);
      if (v && v.conversation.id !== selected) setSelected(v.conversation.id);
      if (v) void reload();
      // B514: wat je nu ziet, is gelezen (het blauwe stipje gaat weg).
      if (v) markRead(v.conversation.id);
    },
    [selected, reload, markRead],
  );

  const act = async (fn: () => Promise<unknown>) => {
    setError(null);
    try {
      await fn();
      await reload();
    } catch (e) {
      setError(errorText(e));
    }
  };

  useEffect(() => setFind(""), [selected]);

  const startNew = (agentId: string) => {
    setNewAgent(agentId);
    setSelected(null);
    setView(null);
  };

  // B420: een lokale sessie met ARIA in een map (bestaand: `map`; nieuw onder Documenten/ARNET Werk: `nieuw`).
  const startLocal = (map: string | null, nieuw: string | null) =>
    act(async () => {
      const v = await backend.assistantNewLocal(map, nieuw);
      setNewAgent("aria");
      setArchived(false);
      setLocalOpen(false);
      setLocalName("");
      openSession(v.conversation.id);
    });
  const pickFolder = async (): Promise<string | null> => {
    try {
      return await backend.werkmapKiezen();
    } catch (e) {
      setError(errorText(e));
      return null;
    }
  };

  // Alleen gekoppelde AI-diensten; betaald staat er altijd bij (B263).
  const modelOptions = (register.data ?? [])
    .filter((e) => e.status !== "UNCONFIGURED")
    .flatMap((e) => {
      const paid = e.provider === "ollama" ? " (gratis, op deze computer)" : " (betaald)";
      return e.models.length ? e.models.map((m) => ({ value: `${e.provider}|${m}`, label: `${e.label} · ${m}${paid}` })) : [{ value: `${e.provider}|`, label: `${e.label} (standaardmodel)${paid}` }];
    });
  if (current?.model_provider && !modelOptions.some((o) => o.value === `${current.model_provider}|${current.model_name ?? ""}`)) {
    modelOptions.push({ value: `${current.model_provider}|${current.model_name ?? ""}`, label: `${current.model_provider} · ${current.model_name || "standaardmodel"}` });
  }
  const pinned = list.filter((c) => c.pinned);
  const rest = list.filter((c) => !c.pinned);
  const team = view?.team ?? [];
  const running = team.filter((t) => !["COMPLETED", "FAILED", "CANCELLED"].includes(t.state));
  // Werk dat op jouw akkoord wacht (echte status uit werk.rs, via de sessie).
  const waiting = team.filter((t) => t.state === "APPROVAL_REQUIRED");
  useEffect(() => {
    if ((running.length > 0 || waiting.length > 0) && !panel && !panelManuallyClosed.current) {
      setPanel(true);
    }
  }, [running.length, waiting.length, panel]);

  // B514: het teken naast de sessienaam. Bij de open sessie geen stipje (je ziet hem al), wel het draaiende icoontje.
  const indicator = (c: AssistantConversation) => {
    const st = statusVan.get(c.id);
    if (!st || st.status === "stil") return null;
    if (st.status === "bezig") {
      return <Loader2 size={12} className="spin ses-status bezig" role="img" aria-label={t("sessie.status.bezig")} data-status="bezig" />;
    }
    if (c.id === selected) return null;
    const label = st.status === "goedkeuring" ? (st.wacht ? t("sessie.status.goedkeuringWat", { wat: st.wacht }) : t("sessie.status.goedkeuring")) : t("sessie.status.ongelezen");
    return <span className={`ses-status ${st.status}`} role="img" aria-label={label} title={label} data-status={st.status} />;
  };

  const row = (c: AssistantConversation) => (
    <li key={c.id} className={`ses-item${c.id === selected ? " on" : ""}`}>
      {renaming?.id === c.id ? (
        <form
          className="ses-rename"
          onSubmit={(e) => {
            e.preventDefault();
            void act(() => backend.assistantRename(c.id, renaming.title)).then(() => setRenaming(null));
          }}
        >
          <input aria-label="Nieuwe naam" autoFocus value={renaming.title} maxLength={120} onChange={(e) => setRenaming({ id: c.id, title: e.target.value })} onKeyDown={(e) => e.key === "Escape" && setRenaming(null)} />
          <button type="submit" className="btn small">
            Opslaan
          </button>
        </form>
      ) : (
        <button
          type="button"
          className="ses-open"
          onClick={() => openSession(c.id)}
          aria-current={c.id === selected ? "true" : undefined}
          title={`${c.title}\n${agentName(c.agent_id)} · ${formatDateTime(c.updated_at)}`}
        >
          <span className="ses-title">
            {indicator(c)} {c.pinned && <Pin size={11} aria-label="Vastgepind" />} {c.werkmap && <Folder size={11} aria-label="Lokale sessie" />} {c.title}
          </span>
          {c.agent_id !== "aria" && <span className="ses-meta">{agentName(c.agent_id)}</span>}
        </button>
      )}
      {confirmDelete === c.id ? (
        <span className="ses-confirm" role="group" aria-label="Wissen bevestigen">
          <span>Wissen?</span>
          <button
            type="button"
            className="btn small danger"
            onClick={() =>
              void act(async () => {
                await backend.assistantDelete(c.id);
                if (selected === c.id) startNew(newAgent);
              }).then(() => setConfirmDelete(null))
            }
          >
            Ja, wissen
          </button>
          <button type="button" className="btn ghost small" onClick={() => setConfirmDelete(null)}>
            Nee
          </button>
        </span>
      ) : (
        <span className="ses-menu-wrap">
          <button
            type="button"
            className={`icon-btn small ses-more${menuFor === c.id ? " open" : ""}`}
            aria-label={`Meer voor ${c.title}`}
            aria-haspopup="menu"
            aria-expanded={menuFor === c.id}
            title="Meer"
            onClick={() => setMenuFor(menuFor === c.id ? null : c.id)}
          >
            <MoreHorizontal size={15} aria-hidden />
          </button>
          {menuFor === c.id && (
            <span className="ses-menu" role="menu" aria-label={`Acties voor ${c.title}`} onKeyDown={(e) => e.key === "Escape" && setMenuFor(null)}>
              <button type="button" role="menuitem" aria-label="Hernoemen" onClick={() => { setMenuFor(null); setRenaming({ id: c.id, title: c.title }); }}>
                <Pencil size={14} aria-hidden /> Hernoemen
              </button>
              {!c.archived && (
                <button type="button" role="menuitem" aria-label={c.pinned ? "Losmaken" : "Vastpinnen"} onClick={() => { setMenuFor(null); void act(() => backend.assistantSetPinned(c.id, !c.pinned)); }}>
                  {c.pinned ? <PinOff size={14} aria-hidden /> : <Pin size={14} aria-hidden />} {c.pinned ? "Losmaken" : "Vastpinnen"}
                </button>
              )}
              {c.agent_id === "aria" && !c.archived && (
                <button
                  type="button"
                  role="menuitem"
                  aria-label={c.werkmap ? "Andere werkmap kiezen" : "Werkmap kiezen"}
                  onClick={() => {
                    setMenuFor(null);
                    void pickFolder().then((map) => (map ? act(() => backend.assistantSetWerkmap(c.id, map)).then(() => setReloadKey((k) => k + 1)) : undefined));
                  }}
                >
                  <FolderOpen size={14} aria-hidden /> {c.werkmap ? "Andere werkmap" : "Werkmap kiezen"}
                </button>
              )}
              {c.werkmap && (
                <button type="button" role="menuitem" aria-label="Werkmap loskoppelen" onClick={() => { setMenuFor(null); void act(() => backend.assistantSetWerkmap(c.id, "")).then(() => setReloadKey((k) => k + 1)); }}>
                  <FolderX size={14} aria-hidden /> Werkmap loskoppelen
                </button>
              )}
              <button
                type="button"
                role="menuitem"
                aria-label="Sessie kopiëren"
                onClick={() => {
                  setMenuFor(null);
                  void act(async () => {
                    const v = await backend.assistantDuplicate(c.id);
                    setArchived(false);
                    setSelected(v.conversation.id);
                  });
                }}
              >
                <Copy size={14} aria-hidden /> Kopiëren
              </button>
              <button type="button" role="menuitem" aria-label={c.archived ? "Terughalen" : "Archiveren"} onClick={() => { setMenuFor(null); void act(() => backend.assistantSetArchived(c.id, !c.archived)); }}>
                {c.archived ? <ArchiveRestore size={14} aria-hidden /> : <Archive size={14} aria-hidden />} {c.archived ? "Terughalen" : "Archiveren"}
              </button>
              <button type="button" role="menuitem" className="danger" aria-label="Sessie wissen" onClick={() => { setMenuFor(null); setConfirmDelete(c.id); }}>
                <Trash2 size={14} aria-hidden /> Wissen
              </button>
            </span>
          )}
        </span>
      )}
    </li>
  );

  return (
    <div className={`sessions-wrap${embedded ? " embedded" : ""}`}>
    <div className={`sessions${panel ? "" : " no-panel"}`}>
      <aside className="ses-side" aria-label="Sessies">
        <div className="ses-new">
          <label className="sr-only" htmlFor="ses-agent">
            Agent voor een nieuwe sessie
          </label>
          <select id="ses-agent" value={newAgent} onChange={(e) => setNewAgent(e.target.value)}>
            <option value="aria">{weergave.assistant_name} (met het team)</option>
            {(agents.data ?? []).map((a) => (
              <option key={a.id} value={a.id}>
                {a.name}
              </option>
            ))}
          </select>
          <button type="button" className="btn small" onClick={() => startNew(newAgent)}>
            <MessageSquarePlus size={14} aria-hidden /> Nieuwe sessie
          </button>
          <button
            type="button"
            className={`btn small ghost${localOpen ? " on" : ""}`}
            aria-expanded={localOpen}
            title="Een sessie met ARIA in een map op deze computer: ze kan daar bestanden bekijken, lezen en (na jouw klik op Toepassen) maken of aanpassen"
            onClick={() => setLocalOpen((o) => !o)}
          >
            <FolderPlus size={14} aria-hidden /> Lokale sessie
          </button>
        </div>
        {localOpen && (
          <div className="ses-local" role="group" aria-label="Lokale sessie starten">
            <p className="muted small-text">
              ARIA werkt dan in één map: bekijken, zoeken en lezen mag vrij; bestanden maken of aanpassen en terminalopdrachten alleen na jouw klik, met een back-up.
            </p>
            <button type="button" className="btn small" onClick={() => void pickFolder().then((map) => (map ? startLocal(map, null) : undefined))}>
              <FolderOpen size={14} aria-hidden /> Bestaande map kiezen…
            </button>
            <form
              className="ses-local-new"
              onSubmit={(e) => {
                e.preventDefault();
                void startLocal(null, localName);
              }}
            >
              <input aria-label="Naam van de nieuwe map" placeholder="Naam nieuwe map, bijv. Mijn website" value={localName} maxLength={60} onChange={(e) => setLocalName(e.target.value)} />
              <button type="submit" className="btn small" disabled={!localName.trim()}>
                Map maken
              </button>
            </form>
            {localBase && <p className="muted small-text">Nieuwe mappen komen in {localBase}.</p>}
          </div>
        )}
        <label className="ses-search">
          <Search size={13} aria-hidden />
          <input type="search" placeholder="Zoek in sessies…" aria-label="Zoek in sessies" value={query} onChange={(e) => setQuery(e.target.value)} />
        </label>
        <div className="ses-tabs" role="tablist" aria-label="Soort sessies">
          <button type="button" role="tab" aria-selected={!archived} className={!archived ? "on" : ""} onClick={() => setArchived(false)}>
            Actief
          </button>
          <button type="button" role="tab" aria-selected={archived} className={archived ? "on" : ""} onClick={() => setArchived(true)}>
            Archief
          </button>
        </div>
        {error && (
          <p className="error-text" role="alert">
            {error}
          </p>
        )}
        {list.length === 0 && <p className="muted small-text">{query ? "Niets gevonden." : archived ? "Nog niets gearchiveerd." : "Nog geen sessies. Begin hiernaast een gesprek."}</p>}
        {pinned.length > 0 && (
          <>
            <h3 className="ses-head">Vastgepind</h3>
            <ul className="ses-list">{pinned.map(row)}</ul>
          </>
        )}
        {rest.length > 0 && (
          <>
            {pinned.length > 0 && <h3 className="ses-head">Recent</h3>}
            <ul className="ses-list">{rest.map(row)}</ul>
          </>
        )}
      </aside>

      <section className="ses-main" aria-label="Gesprek">
        <div className="ses-main-head">
          <strong>{current?.title ?? "Nieuwe sessie"}</strong>
          <span className="muted small-text">met {agentName(agent)}</span>
          {current?.werkmap && (
            <button
              type="button"
              className="ses-werkmap"
              title={`Lokale sessie in ${current.werkmap}. Klik om de map te openen.`}
              aria-label={`Werkmap openen: ${current.werkmap}`}
              onClick={() => void act(() => backend.werkmapOpenen(current.id))}
            >
              <Folder size={13} aria-hidden /> {current.werkmap.split(/[\\/]/).filter(Boolean).pop()}
            </button>
          )}
          {current && (
            <select
              className="ses-model"
              aria-label="AI voor deze sessie"
              title="Welke AI deze sessie gebruikt. Rechten, budget en limieten van de agent blijven gelden; er neemt nooit stilletjes een andere AI over."
              value={current.model_provider ? `${current.model_provider}|${current.model_name ?? ""}` : ""}
              onChange={(e) => {
                const [provider, ...rest] = e.target.value.split("|");
                void act(() => backend.assistantSetModel(current.id, provider ?? "", rest.join("|")));
              }}
            >
              <option value="">AI: zoals de agent</option>
              {modelOptions.map((o) => (
                <option key={o.value} value={o.value}>
                  {o.label}
                </option>
              ))}
            </select>
          )}
          {current && (
            <input type="search" className="ses-find" placeholder="Zoek in deze sessie…" aria-label="Zoek in deze sessie" value={find} onChange={(e) => setFind(e.target.value)} />
          )}
          <button
            type="button"
            className="icon-btn small ses-panel-toggle"
            onClick={() =>
              setPanel((p) => {
                const next = !p;
                panelManuallyClosed.current = !next;
                return next;
              })
            }
            aria-label={panel ? "Activiteit verbergen" : "Activiteit tonen"}
            title={panel ? "Activiteit verbergen" : "Activiteit tonen"}
          >
            {panel ? <PanelRightClose size={15} aria-hidden /> : <PanelRightOpen size={15} aria-hidden />}
          </button>
        </div>
        {/* Per agent een eigen Chat (key), zodat sessies van verschillende agents nooit door elkaar lopen. */}
        <Chat
          key={agent}
          agent={agent}
          agentName={agentName(agent)}
          conversationId={selected}
          onConversation={onConversation}
          hideBar
          filter={find}
          reloadKey={reloadKey}
          // Op het dashboard komen gesproken vragen van de rechterbalk hier binnen (B263); acties van ARIA worden voorgelezen.
          injected={embedded ? dashInbox : undefined}
          starters={embedded && agent === "aria" ? ["Hoe ging de verkoop deze week?", "Welke facturen zijn te laat?", "Wat moet ik vandaag als eerste doen?"] : []}
          onAnswer={
            embedded
              ? (text) => {
                  const t = currentTurn();
                  for (const s of splitSentences(text)) speechSay(t, s);
                }
              : undefined
          }
        />
      </section>

      {panel && (
        <SessionActivityPanel
          view={view}
          agentId={agent}
          agentLabel={agentName(agent)}
          onRefreshSession={() => setReloadKey((k) => k + 1)}
        />
      )}
    </div>
    </div>
  );
}
