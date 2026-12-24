import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { Check, ChevronDown, ChevronRight, Cpu, Plug, Plus, RefreshCw, Settings2, Sparkles } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { classifyModels } from "../lib/modelCatalog";
import { AI_PROVIDERS, aiProvider } from "../lib/rules";
import type { AiProvider, AiRegisterEntry, ConnectorServer } from "../lib/types";

interface ProviderGroup {
  provider: AiProvider;
  label: string;
  external: boolean;
  status: AiRegisterEntry["status"] | "UNKNOWN";
  message: string;
  models: string[];
}

function shortModelName(model: string, providerId: string): string {
  const clean = model.trim();
  if (clean) return clean;
  if (providerId === "ollama") return "Ollama standaard";
  return aiProvider(providerId)?.label ?? "Kies model";
}

export function AriaComposerControls({
  disabled,
  onInsertBrain,
  showModelPicker = true,
}: {
  disabled: boolean;
  onInsertBrain: () => void;
  /** Toon ook de modelkiezer. Uit als de chat al een eigen modelkiezer (AriaModelMenu) heeft. */
  showModelPicker?: boolean;
}) {
  const { backend, settings, reloadSettings, navigate } = useApp();
  const [openMenu, setOpenMenu] = useState<"plus" | "model" | null>(null);
  const [connectorsOpen, setConnectorsOpen] = useState(true);
  const [connectors, setConnectors] = useState<ConnectorServer[] | null>(null);
  const [register, setRegister] = useState<AiRegisterEntry[] | null>(null);
  const [ollamaModels, setOllamaModels] = useState<string[] | null>(null);
  const [extraModels, setExtraModels] = useState<Record<string, string[]>>({});
  const [loadingModels, setLoadingModels] = useState(false);
  const [checkingProvider, setCheckingProvider] = useState<string | null>(null);
  const [savingModel, setSavingModel] = useState(false);
  const [statusMsg, setStatusMsg] = useState<string | null>(null);
  const wrapRef = useRef<HTMLDivElement>(null);

  // Sluit popover bij klik buiten of Escape
  useEffect(() => {
    if (!openMenu) return;
    const onPointerDown = (e: MouseEvent) => {
      if (wrapRef.current && !wrapRef.current.contains(e.target as Node)) {
        setOpenMenu(null);
      }
    };
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") setOpenMenu(null);
    };
    document.addEventListener("mousedown", onPointerDown);
    document.addEventListener("keydown", onKeyDown);
    return () => {
      document.removeEventListener("mousedown", onPointerDown);
      document.removeEventListener("keydown", onKeyDown);
    };
  }, [openMenu]);

  const loadConnectors = useCallback(async () => {
    try {
      const list = await backend.connectorsList();
      setConnectors(list);
    } catch {
      setConnectors([]);
    }
  }, [backend]);

  const loadModels = useCallback(async () => {
    setLoadingModels(true);
    setStatusMsg(null);
    try {
      const [regRes, ollamaRes] = await Promise.all([
        backend.aiRegisterOverview().catch(() => [] as AiRegisterEntry[]),
        backend.checkOllama().catch(() => null),
      ]);
      setRegister(regRes);
      if (ollamaRes?.ok && Array.isArray(ollamaRes.models)) {
        setOllamaModels(ollamaRes.models);
      } else {
        setOllamaModels([]);
      }
    } catch (e) {
      setStatusMsg(errorText(e));
    } finally {
      setLoadingModels(false);
    }
  }, [backend]);

  const togglePlus = () => {
    if (openMenu === "plus") {
      setOpenMenu(null);
      return;
    }
    setOpenMenu("plus");
    setConnectorsOpen(true);
    if (connectors === null) void loadConnectors();
  };

  const toggleModel = () => {
    if (openMenu === "model") {
      setOpenMenu(null);
      return;
    }
    setOpenMenu("model");
    void loadModels();
  };

  const refreshProvider = async (providerId: AiProvider) => {
    setCheckingProvider(providerId);
    setStatusMsg(null);
    try {
      const res = providerId === "ollama" ? await backend.checkOllama() : await backend.checkAi(providerId);
      if (res.ok && res.models.length > 0) {
        if (providerId === "ollama") {
          setOllamaModels(res.models);
        } else {
          setExtraModels((prev) => ({ ...prev, [providerId]: res.models }));
        }
      } else {
        setStatusMsg(res.message || "Geen modellen gevonden bij deze aanbieder.");
      }
    } catch (e) {
      setStatusMsg(errorText(e));
    } finally {
      setCheckingProvider(null);
    }
  };

  const pickModel = async (providerId: AiProvider, modelId: string) => {
    setSavingModel(true);
    setStatusMsg(null);
    try {
      await backend.patchSettings({ ai_provider: providerId, ai_model: modelId });
      await reloadSettings();
      setOpenMenu(null);
    } catch (e) {
      setStatusMsg(errorText(e));
    } finally {
      setSavingModel(false);
    }
  };

  const groups = useMemo<ProviderGroup[]>(() => {
    const regMap = new Map((register ?? []).map((r) => [r.provider, r]));
    const activeProvider = settings?.ai_provider ?? "ollama";
    const activeModel = settings?.ai_model?.trim() ?? "";

    const out: ProviderGroup[] = [];
    for (const p of AI_PROVIDERS) {
      const entry = regMap.get(p.id);
      const fromReg = entry?.models ?? [];
      const fromExtra = p.id === "ollama" ? (ollamaModels ?? []) : (extraModels[p.id] ?? []);
      const combined = Array.from(new Set([...fromExtra, ...fromReg]));

      // Toon het huidige gekozen model altijd bij de actieve aanbieder zodat de gebruiker zijn keuze ziet
      if (p.id === activeProvider && activeModel && !combined.includes(activeModel)) {
        combined.unshift(activeModel);
      }

      const configured =
        p.id === "ollama" ||
        p.id === activeProvider ||
        combined.length > 0 ||
        (entry !== undefined && entry.status !== "UNCONFIGURED");

      if (!configured) continue;

      // Filter alleen chat-geschikte modellen als er een lijst is, behoud actief model altijd
      const classified = classifyModels(p.id, combined);
      const chatModels = classified.filter((m) => m.chat || m.id === activeModel).map((m) => m.id);

      out.push({
        provider: p.id,
        label: p.label,
        external: p.external,
        status: entry?.status ?? "UNKNOWN",
        message: entry?.message ?? "",
        models: chatModels.length > 0 ? chatModels : combined,
      });
    }

    // Zet de actieve aanbieder bovenaan, daarna Ollama (gratis), daarna overige
    out.sort((a, b) => {
      if (a.provider === activeProvider) return -1;
      if (b.provider === activeProvider) return 1;
      if (a.provider === "ollama") return -1;
      if (b.provider === "ollama") return 1;
      return a.label.localeCompare(b.label, "nl");
    });

    return out;
  }, [register, ollamaModels, extraModels, settings?.ai_provider, settings?.ai_model]);

  const currentProvider = settings?.ai_provider || "ollama";
  const currentModel = settings?.ai_model?.trim() || "";
  const currentLabel = shortModelName(currentModel, currentProvider);
  const currentIsLocal = currentProvider === "ollama";
  const connectorCount = connectors?.length ?? 0;

  return (
    <div className="aria-composer-tools" ref={wrapRef}>
      {/* + knop (zoals bij Claude en ChatGPT) */}
      <div className="aria-tool-anchor">
        <button
          type="button"
          className={`aria-plus-btn${openMenu === "plus" ? " active" : ""}`}
          disabled={disabled}
          aria-label="Acties en connectors openen"
          aria-haspopup="menu"
          aria-expanded={openMenu === "plus"}
          title="Connectors en acties"
          onClick={togglePlus}
        >
          <Plus size={16} aria-hidden />
        </button>

        {openMenu === "plus" && (
          <div className="aria-popover aria-plus-pop" role="menu" aria-label="Acties en connectors">
            <button
              type="button"
              className="aria-pop-group-btn"
              aria-expanded={connectorsOpen}
              onClick={() => setConnectorsOpen((v) => !v)}
            >
              <Plug size={15} aria-hidden />
              <span className="aria-pop-label">Connectors</span>
              <span className="aria-pop-badge">
                {settings?.mcp_enabled ? "MCP aan" : `${connectorCount}`}
              </span>
              {connectorsOpen ? <ChevronDown size={14} aria-hidden /> : <ChevronRight size={14} aria-hidden />}
            </button>

            {connectorsOpen && (
              <div className="aria-pop-sub" role="group" aria-label="Connectors opties">
                <button
                  type="button"
                  role="menuitem"
                  className="aria-pop-item"
                  onClick={() => {
                    setOpenMenu(null);
                    navigate("aiconnect", "mcp");
                  }}
                >
                  <Settings2 size={14} aria-hidden />
                  <span>
                    <strong>MCP instellingen</strong>
                    <small>Verbinding voor Gemini, Claude &amp; ChatGPT</small>
                  </span>
                </button>
                <button
                  type="button"
                  role="menuitem"
                  className="aria-pop-item"
                  onClick={() => {
                    setOpenMenu(null);
                    navigate("connectors");
                  }}
                >
                  <Plug size={14} aria-hidden />
                  <span>
                    <strong>Externe connectors</strong>
                    <small>
                      {connectorCount === 0
                        ? "MCP-servers koppelen aan ARNET"
                        : `${connectorCount} gekoppelde MCP-server(s)`}
                    </small>
                  </span>
                </button>
              </div>
            )}

            <div className="aria-pop-divider" />

            <button
              type="button"
              role="menuitem"
              className="aria-pop-item"
              onClick={() => {
                setOpenMenu(null);
                onInsertBrain();
              }}
            >
              <Sparkles size={14} aria-hidden />
              <span>
                <strong>Algemene vraag aan Brain</strong>
                <small>Start bericht met /brain</small>
              </span>
            </button>
          </div>
        )}
      </div>

      {/* Modelkiezer (zoals bij Claude en ChatGPT) */}
      {showModelPicker && (
      <div className="aria-tool-anchor">
        <button
          type="button"
          className={`aria-model-btn${openMenu === "model" ? " active" : ""}`}
          disabled={disabled || savingModel}
          aria-label={`Model voor ARIA chat: ${currentLabel}. Klik om een ander model te kiezen`}
          aria-haspopup="listbox"
          aria-expanded={openMenu === "model"}
          title={`Model voor ARIA: ${currentLabel} (${currentIsLocal ? "gratis, lokaal" : aiProvider(currentProvider)?.label ?? currentProvider})`}
          onClick={toggleModel}
        >
          <Cpu size={13} aria-hidden />
          <span className="aria-model-btn-text">{currentLabel}</span>
          <ChevronDown size={13} aria-hidden />
        </button>

        {openMenu === "model" && (
          <div className="aria-popover aria-model-pop" role="dialog" aria-label="Model kiezen voor ARIA chat">
            <div className="aria-pop-head">
              <strong>Model voor ARIA chat</strong>
              <button
                type="button"
                className="btn ghost small"
                disabled={loadingModels}
                onClick={() => void loadModels()}
                aria-label="Modellen vernieuwen"
              >
                <RefreshCw size={12} aria-hidden /> {loadingModels ? "Laden…" : "Vernieuwen"}
              </button>
            </div>

            {statusMsg && (
              <p className="aria-pop-note" role="status">
                {statusMsg}
              </p>
            )}

            <div className="aria-model-list" role="listbox" aria-label="Beschikbare modellen">
              {groups.map((g) => (
                <div key={g.provider} className="aria-model-group">
                  <div className="aria-model-group-hd">
                    <span>{g.label}</span>
                    <span className={`aria-cost-tag ${g.external ? "paid" : "free"}`}>
                      {g.external ? "Betaald" : "Gratis"}
                    </span>
                  </div>

                  {g.models.length > 0 ? (
                    g.models.slice(0, 12).map((m) => {
                      const selected = g.provider === currentProvider && m === currentModel;
                      return (
                        <button
                          key={`${g.provider}:${m}`}
                          type="button"
                          role="option"
                          aria-selected={selected}
                          className={`aria-model-opt${selected ? " selected" : ""}`}
                          disabled={savingModel}
                          onClick={() => void pickModel(g.provider, m)}
                        >
                          <span className="aria-model-opt-name">{m}</span>
                          {selected && <Check size={14} aria-hidden />}
                        </button>
                      );
                    })
                  ) : (
                    <div className="aria-model-empty">
                      <span>{g.message || "Nog geen modellen opgehaald."}</span>
                      <button
                        type="button"
                        className="btn ghost small"
                        disabled={checkingProvider === g.provider}
                        onClick={() => void refreshProvider(g.provider)}
                      >
                        {checkingProvider === g.provider ? "Zoeken…" : "Modellen ophalen"}
                      </button>
                    </div>
                  )}
                </div>
              ))}
            </div>

            <div className="aria-pop-foot">
              <button
                type="button"
                className="btn ghost small"
                onClick={() => {
                  setOpenMenu(null);
                  navigate("aiconnect");
                }}
              >
                Alle modellen &amp; aanbieders beheren
              </button>
            </div>
          </div>
        )}
      </div>
      )}
    </div>
  );
}
