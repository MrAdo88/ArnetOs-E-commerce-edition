import { act, cleanup, renderHook } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { usePolled } from "./hooks";

afterEach(() => { cleanup(); vi.useRealTimers(); });

it("blijft bij één native aanvraag na een deadline en publiceert geen late gegevens", async () => {
  vi.useFakeTimers();
  let finish!: (value: number) => void;
  const pending = new Promise<number>((resolve) => { finish = resolve; });
  const load = vi.fn().mockReturnValueOnce(pending).mockResolvedValue(22);
  const { result } = renderHook(() => usePolled<number>(load, 100, 250));
  await act(async () => { await Promise.resolve(); });
  expect(load).toHaveBeenCalledTimes(1);
  await act(async () => { await vi.advanceTimersByTimeAsync(2000); });
  expect(result.current.error).toContain("duurt te lang");
  expect(result.current.loading).toBe(true); // de onderliggende IPC is nog niet klaar
  expect(load).toHaveBeenCalledTimes(1);
  await act(async () => { expect(await result.current.reload()).toBeNull(); });
  expect(load).toHaveBeenCalledTimes(1);
  await act(async () => { finish(11); await Promise.resolve(); });
  expect(result.current.data).toBeNull();
  expect(result.current.loading).toBe(false);
  await act(async () => { await vi.advanceTimersByTimeAsync(100); });
  expect(load).toHaveBeenCalledTimes(2);
  expect(result.current.data).toBe(22);
  expect(result.current.error).toBeNull();
});

it("vertraagt automatisch verversen na herhaalde fouten", async () => {
  vi.useFakeTimers();
  const load = vi.fn().mockRejectedValue(new Error("Database is bezet"));
  const { result } = renderHook(() => usePolled(load, 100, 1000));
  await act(async () => { await Promise.resolve(); });
  expect(load).toHaveBeenCalledTimes(1);
  expect(result.current.error).toBe("Database is bezet");
  await act(async () => { await vi.advanceTimersByTimeAsync(100); });
  expect(load).toHaveBeenCalledTimes(2);
  await act(async () => { await vi.advanceTimersByTimeAsync(100); });
  expect(load).toHaveBeenCalledTimes(2);
  await act(async () => { await vi.advanceTimersByTimeAsync(100); });
  expect(load).toHaveBeenCalledTimes(3);
  await act(async () => { await vi.advanceTimersByTimeAsync(300); });
  expect(load).toHaveBeenCalledTimes(3);
  await act(async () => { await vi.advanceTimersByTimeAsync(100); });
  expect(load).toHaveBeenCalledTimes(4);
});

it("vervangt geen nieuwe gegevens door een oude aanvraag na gewijzigde loader", async () => {
  vi.useFakeTimers();
  let finishOld!: (value: number) => void;
  const old = vi.fn(() => new Promise<number>((resolve) => { finishOld = resolve; }));
  const fresh = vi.fn().mockResolvedValue(33);
  const { result, rerender, unmount } = renderHook(({ loader }) => usePolled<number>(loader, 100, 1000), { initialProps: { loader: old } });
  await act(async () => { await Promise.resolve(); });
  rerender({ loader: fresh });
  expect(fresh).not.toHaveBeenCalled(); // geen overlap met de nog lopende opdracht
  await act(async () => { finishOld(11); await Promise.resolve(); });
  expect(result.current.data).toBeNull();
  await act(async () => { await vi.advanceTimersByTimeAsync(100); });
  expect(result.current.data).toBe(33);
  unmount();
  await act(async () => { await vi.advanceTimersByTimeAsync(5000); });
  expect(fresh).toHaveBeenCalledTimes(1);
});

it("houdt ook na loaderwijziging een deadline als het oude verzoek blijft hangen", async () => {
  vi.useFakeTimers();
  const old = vi.fn(() => new Promise<number>(() => undefined));
  const fresh = vi.fn().mockResolvedValue(44);
  const { result, rerender } = renderHook(({ loader }) => usePolled<number>(loader, 100, 250), { initialProps: { loader: old } });
  await act(async () => { await Promise.resolve(); });
  rerender({ loader: fresh });
  await act(async () => { await vi.advanceTimersByTimeAsync(2000); });
  expect(result.current.error).toContain("duurt te lang");
  expect(result.current.loading).toBe(true);
  expect(old).toHaveBeenCalledTimes(1);
  expect(fresh).not.toHaveBeenCalled();
});
