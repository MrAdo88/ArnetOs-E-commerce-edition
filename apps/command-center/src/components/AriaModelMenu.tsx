import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { Check, ChevronDown, Cpu, RefreshCw } from "lucide-react";
import { useApp } from "../App";
import { errorText } from "../lib/api";
import { classifyModels } from "../lib/modelCatalog";
import { AI_PROVIDERS, aiProvider } from "../lib/rules";
import type { AiProvider, AiRegisterEntry } from "../lib/types";

interface ProviderGroup {
  provider: AiProvider;
  label: string;
  external: boolean;
  message: string;
  models: string[];
}

function shortModelLabel(model: string, providerId: string): string {
  const clean = model.trim();
  if (clean) return clean;
  if (providerId === "ollama") return "Ollama standaard";
  return aiProvider(providerId)?.label ?? "Kies model";
}

export function AriaModelMenu({
  disabled,
  conversationId,
  sessionProvider,
  sessionModel,
  onModelChanged,
}: {
  disabled?: boolean;
  conversationId?: number | null;
  sessionProvider?: string | null;
  sessionModel?: string | null;
  onModelChanged?: () => void;
}) {
  const { backend, settings, reloadSettings, navigate } = useApp();
  const [open, setOpen] = useState(false);
  const [register, setRegister] = useState<AiRegisterEntry[] | null>(null);
  const [ollamaModels, setOllamaModels] = useState<string[] | null>(null);
  const [extraModels, setExtraModels] = useState<Record<string, string[]>>({});
  const [loading, setLoading] = useState(false);
  const [checkingProvider, setCheckingProvider] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  const [note, setNote] = useState<string | null>(null);
  const wrapRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!open) return;
    const onDown = (e: MouseEvent) => {
      if (wrapRef.current && !wrapRef.current.contains(e.target as Node)) setOpen(false);
    };
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") setOpen(false);
    };
    document.addEventListener("mousedown", onDown);
    document.addEventListener("keydown", onKey);
    return () => {
      document.removeEventListener("mousedown", onDown);
      document.removeEventListener("keydown", onKey);
    };
  }, [open]);

  const loadModels = useCallback(async () => {
    setLoading(true);
    setNote(null);
    try {
      const [regRes, ollamaRes] = await Promise.all([
        backend.aiRegisterOverview().catch(() => [] as AiRegisterEntry[]),
        backend.checkOllama().catch(() => null),
      ]);
      setRegister(regRes);
      setOllamaModels(ollamaRes?.ok && Array.isArray(ollamaRes.models) ? ollamaRes.models : []);
    } catch (e) {
      setNote(errorText(e));
    } finally {
      setLoading(false);
    }
  }, [backend]);

  const refreshProvider = async (providerId: AiProvider) => {
    setCheckingProvider(providerId);
    setNote(null);
    try {
      const res = providerId === "ollama" ? await backend.checkOllama() : await backend.checkAi(providerId);
      if (res.ok && res.models.length > 0) {
        if (providerId === "ollama") {
          setOllamaModels(res.models);
        } else {
          setExtraModels((prev) => ({ ...prev, [providerId]: res.models }));
        }
      } else {
        setNote(res.message || "Geen modellen gevonden bij deze aanbieder.");
      }
    } catch (e) {
      setNote(errorText(e));
    } finally {
      setCheckingProvider(null);
    }
  };

  const activeProvider = (sessionProvider?.trim() || settings?.ai_provider || "ollama") as AiProvider;
  const activeModel = (sessionProvider?.trim() ? (sessionModel ?? "") : (settings?.ai_model ?? "")).trim();

  const pickModel = async (providerId: AiProvider, modelId: string) => {
    setSaving(true);
    setNote(null);
    try {
      await backend.patchSettings({ ai_provider: providerId, ai_model: modelId });
      if (conversationId) {
        await backend.assistantSetModel(conversationId, providerId, modelId).catch(() => undefined);
      }
      await reloadSettings();
      onModelChanged?.();
      setOpen(false);
    } catch (e) {
      setNote(errorText(e));
    } finally {
      setSaving(false);
    }
  };

  const groups = useMemo<ProviderGroup[]>(() => {
    const regMap = new Map((register ?? []).map((r) => [r.provider, r]));
    const out: ProviderGroup[] = [];
    for (const p of AI_PROVIDERS) {
      const entry = regMap.get(p.id);
      const fromReg = entry?.models ?? [];
      const fromLive = p.id === "ollama" ? (ollamaModels ?? []) : (extraModels[p.id] ?? []);
      const combined = Array.from(new Set([...fromLive, ...fromReg]));

      if (p.id === activeProvider && activeModel && !combined.includes(activeModel)) {
        combined.unshift(activeModel);
      }

      const configured =
        p.id === "ollama" ||
        p.id === activeProvider ||
        combined.length > 0 ||
        (entry !== undefined && entry.status !== "UNCONFIGURED");

      if (!configured) continue;

      const classified = classifyModels(p.id, combined);
      const chatModels = classified.filter((m) => m.chat || m.id === activeModel).map((m) => m.id);
      out.push({
        provider: p.id,
        label: p.label,
        external: p.external,
        message: entry?.message ?? "",
        models: chatModels.length > 0 ? chatModels : combined,
      });
    }

    out.sort((a, b) => {
      if (a.provider === activeProvider) return -1;
      if (b.provider === activeProvider) return 1;
      if (a.provider === "ollama") return -1;
      if (b.provider === "ollama") return 1;
      return a.label.localeCompare(b.label, "nl");
    });

    return out;
  }, [register, ollamaModels, extraModels, activeProvider, activeModel]);

  const currentLabel = shortModelLabel(activeModel, activeProvider);
  const currentIsLocal = activeProvider === "ollama";

  return (
    <div className="aria-model-picker" ref={wrapRef}>
      <button
        type="button"
        className={`aria-model-trigger${open ? " open" : ""}`}
        disabled={disabled || saving}
        aria-label={`Model voor ARIA chat: ${currentLabel}. Klik om een model te kiezen`}
        aria-haspopup="listbox"
        aria-expanded={open}
        title={`ARIA model: ${currentLabel} (${currentIsLocal ? "gratis, lokaal" : aiProvider(activeProvider)?.label ?? activeProvider})`}
        onClick={() => {
          const next = !open;
          setOpen(next);
          if (next) void loadModels();
        }}
      >
        <Cpu size={13} aria-hidden />
        <span className="aria-model-trigger-text">{currentLabel}</span>
        <ChevronDown size={13} aria-hidden />
      </button>

      {open && (
        <div className="aria-model-pop" role="dialog" aria-label="Model kiezen voor ARIA chat">
          <div className="aria-model-pop-hd">
            <strong>Model voor ARIA chat</strong>
            <button
              type="button"
              className="btn ghost small"
              disabled={loading}
              onClick={() => void loadModels()}
            >
              <RefreshCw size={12} aria-hidden /> {loading ? "Laden…" : "Vernieuwen"}
            </button>
          </div>

          {note && (
            <p className="aria-model-note" role="status">
              {note}
            </p>
          )}

          <div className="aria-model-list" role="listbox" aria-label="Beschikbare modellen voor ARIA">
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
                    const selected = g.provider === activeProvider && m === activeModel;
                    return (
                      <button
                        key={`${g.provider}:${m}`}
                        type="button"
                        role="option"
                        aria-selected={selected}
                        className={`aria-model-opt${selected ? " selected" : ""}`}
                        disabled={saving}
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

          <div className="aria-model-pop-ft">
            <button
              type="button"
              className="btn ghost small"
              onClick={() => {
                setOpen(false);
                navigate("aiconnect");
              }}
            >
              Alle modellen &amp; aanbieders beheren
            </button>
          </div>
        </div>
      )}
    </div>
  );
}
