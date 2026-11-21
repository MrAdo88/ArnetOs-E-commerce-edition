import { act, cleanup, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { LOAD_TIMEOUT_MS } from "../lib/hooks";

const context = vi.hoisted(() => ({ current: { backend: {} as Record<string, unknown>, settings: { ai_provider: "ollama" } } }));
vi.mock("../App", () => ({ useApp: () => context.current }));
import { useAiStatus } from "./Dashboard";

beforeEach(() => {
  context.current = { backend: { checkOllama: vi.fn().mockResolvedValue({ ok: true, message: "Ollama bereikbaar", models: [] }), secretStatus: vi.fn().mockResolvedValue([]) }, settings: { ai_provider: "ollama" } };
});
afterEach(() => { cleanup(); vi.useRealTimers(); });

it("blijft na een native fout niet op Controleren staan", async () => {
  context.current.backend.checkOllama = vi.fn().mockRejectedValue(new Error("Native opdracht niet beschikbaar"));
  const { result } = renderHook(() => useAiStatus());
  await act(async () => { await Promise.resolve(); });
  expect(result.current.aiReady).toBe(false);
  expect(result.current.aiNote).toContain("AI-status niet beschikbaar");
  expect(result.current.error).toContain("Native opdracht niet beschikbaar");
});

it("toont een duidelijke onbeschikbaarheid als native status nooit antwoordt", async () => {
  vi.useFakeTimers();
  context.current.backend.checkOllama = vi.fn(() => new Promise(() => undefined));
  const { result } = renderHook(() => useAiStatus());
  await act(async () => { await Promise.resolve(); });
  expect(result.current.aiReady).toBeNull();
  await act(async () => { await vi.advanceTimersByTimeAsync(LOAD_TIMEOUT_MS + 1); });
  expect(result.current.aiReady).toBe(false);
  expect(result.current.aiNote).toContain("duurt te lang");
});

it("negeert de late status van een vervangen backend", async () => {
  let finishOld!: (value: unknown) => void;
  context.current.backend.checkOllama = vi.fn(() => new Promise((resolve) => { finishOld = resolve; }));
  const { result, rerender } = renderHook(() => useAiStatus());
  await act(async () => { await Promise.resolve(); });
  context.current = { backend: { checkOllama: vi.fn().mockRejectedValue(new Error("Nieuwe backend offline")), secretStatus: vi.fn().mockResolvedValue([]) }, settings: { ai_provider: "ollama" } };
  rerender();
  await act(async () => { await Promise.resolve(); });
  expect(result.current.aiReady).toBe(false);
  await act(async () => { finishOld({ ok: true, message: "Oude status", models: [] }); await Promise.resolve(); });
  expect(result.current.aiReady).toBe(false);
  expect(result.current.aiNote).toContain("Nieuwe backend offline");
});

it("werkt de AI-status bij zodra een sleutel is opgeslagen (geen verouderde 'nog geen sleutel')", async () => {
  const { announceSecretsChanged } = await import("../lib/events");
  const secretStatus = vi.fn().mockResolvedValue([{ name: "openai_api_key", label: "OpenAI API-sleutel", stored: false }]);
  context.current = { backend: { ...context.current.backend, secretStatus }, settings: { ai_provider: "openai" } };
  const { result } = renderHook(() => useAiStatus());
  await act(async () => { await Promise.resolve(); });
  expect(result.current.aiReady).toBe(false);
  expect(result.current.aiNote).toBe("Nog geen API-sleutel ingesteld");
  secretStatus.mockResolvedValue([{ name: "openai_api_key", label: "OpenAI API-sleutel", stored: true }]);
  await act(async () => { announceSecretsChanged(); await Promise.resolve(); await Promise.resolve(); });
  expect(result.current.aiReady).toBe(true);
  expect(result.current.aiNote).toBe("API-sleutel staat in de keyring");
});
