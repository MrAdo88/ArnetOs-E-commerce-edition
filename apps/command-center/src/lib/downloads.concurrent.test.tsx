import { act, cleanup, renderHook, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { Backend } from "./api";
import { resetTracked, trackDownload, useDownloads } from "./downloads";

function deferred() {
  let resolve!: () => void;
  let reject!: (error: Error) => void;
  const promise = new Promise<void>((yes, no) => {
    resolve = () => yes();
    reject = no;
  });
  return { promise, resolve, reject };
}

const backend = {
  creativeJobs: async () => [],
  ollamaPullProgress: async () => [],
  arnetLlmCatalogProgress: async () => null,
} as unknown as Backend;

afterEach(() => {
  cleanup();
  resetTracked();
});

describe("tracked downloads: concurrent runs of the same component", () => {
  it.each(["completed", "failed"] as const)(
    "does not replace the newer active run when the older run %s",
    async (outcome) => {
      const first = deferred();
      const second = deferred();
      const { result } = renderHook(() => useDownloads(backend, 60_000));
      await waitFor(() => expect(result.current.tasks).not.toBeNull());

      let oldRun!: Promise<void>;
      let newRun!: Promise<void>;
      act(() => {
        oldRun = trackDownload("same", "AI-model", "creative", () => first.promise);
        newRun = trackDownload("same", "AI-model", "creative", () => second.promise);
      });
      const state = () => result.current.tasks?.find((t) => t.id === "onderdeel:same")?.state;
      await waitFor(() => expect(state()).toBe("bezig"));

      await act(async () => {
        if (outcome === "completed") {
          first.resolve();
          await oldRun;
        } else {
          first.reject(new Error("oude download mislukt"));
          await expect(oldRun).rejects.toThrow("oude download mislukt");
        }
      });
      await waitFor(() => expect(state()).toBe("bezig"));

      await act(async () => {
        second.resolve();
        await newRun;
      });
      await waitFor(() => expect(state()).toBe("klaar"));
    },
  );
});

describe("download polling: out-of-order backend responses", () => {
  it("ignores an older response that arrives after the newest refresh", async () => {
    type Jobs = Awaited<ReturnType<Backend["creativeJobs"]>>;
    let resolveOld!: (jobs: Jobs) => void;
    let resolveNew!: (jobs: Jobs) => void;
    const oldResponse = new Promise<Jobs>((resolve) => { resolveOld = resolve; });
    const newResponse = new Promise<Jobs>((resolve) => { resolveNew = resolve; });
    let calls = 0;
    const racingBackend = {
      creativeJobs: () => (++calls === 1 ? oldResponse : newResponse),
      ollamaPullProgress: async () => [],
      arnetLlmCatalogProgress: async () => null,
    } as unknown as Backend;

    const { result } = renderHook(() => useDownloads(racingBackend, 60_000));
    await waitFor(() => expect(calls).toBe(1));
    act(() => result.current.reload());
    await waitFor(() => expect(calls).toBe(2));

    await act(async () => {
      resolveNew([]);
      await newResponse;
    });
    await waitFor(() => expect(result.current.tasks).toEqual([]));

    const staleJob = {
      id: 1, project_id: null, scene_id: null,
      kind: "model", model_id: "old", params: {}, state: "bezig",
      progress: 0.5, message: "stale backend response", outputs: [],
      created_by: "test", created_at: "2026-11-10T00:00:00Z",
      started_at: null, finished_at: null, seconds: null,
    } satisfies Jobs[number];
    await act(async () => {
      resolveOld([staleJob]);
      await oldResponse;
    });
    expect(result.current.tasks).toEqual([]);
  });
});

describe("download polling: slow backend", () => {
  it("keeps the first response instead of starving when requests exceed the polling interval", async () => {
    vi.useFakeTimers();
    try {
      type Jobs = Awaited<ReturnType<Backend["creativeJobs"]>>;
      let resolveSlow!: (jobs: Jobs) => void;
      const slowResponse = new Promise<Jobs>((resolve) => { resolveSlow = resolve; });
      let calls = 0;
      const slowBackend = {
        creativeJobs: () => (++calls === 1 ? slowResponse : Promise.resolve([])),
        ollamaPullProgress: async () => [],
        arnetLlmCatalogProgress: async () => null,
      } as unknown as Backend;

      const { result } = renderHook(() => useDownloads(slowBackend, 10));
      expect(calls).toBe(1);
      await act(async () => { vi.advanceTimersByTime(50); });
      // The old interval started five more polls, invalidating the slow result.
      expect(calls).toBe(1);

      const job = {
        id: 2, project_id: null, scene_id: null,
        kind: "model", model_id: "slow", params: {}, state: "bezig",
        progress: 0.25, message: "Downloading", outputs: [],
        created_by: "test", created_at: "2026-11-10T00:00:00Z",
        started_at: null, finished_at: null, seconds: null,
      } satisfies Jobs[number];
      await act(async () => {
        resolveSlow([job]);
        await slowResponse;
      });
      expect(result.current.tasks?.find((task) => task.id === "creative:2")?.state).toBe("bezig");
    } finally {
      vi.useRealTimers();
    }
  });
});

describe("ARNET LLM download failures", () => {
  it("shows an error and disables cancel even when a stale running flag remains true", async () => {
    const errorBackend = {
      creativeJobs: async () => [],
      ollamaPullProgress: async () => [],
      arnetLlmCatalogProgress: async () => ({
        id: "failed-model", done: 50, total: 100,
        running: true, error: "Checksum mismatch",
      }),
    } as unknown as Backend;

    const { result } = renderHook(() => useDownloads(errorBackend, 60_000));
    await waitFor(() => {
      expect(result.current.tasks?.find((task) => task.id === "arnetllm:failed-model")).toBeDefined();
    });

    const task = result.current.tasks?.find((item) => item.id === "arnetllm:failed-model");
    expect(task).toMatchObject({
      state: "mislukt",
      stage: "Mislukt",
      error: "Checksum mismatch",
    });
    expect(task?.cancel).toBeUndefined();
  });
});

describe("download progress: 100% requires a verified successful state", () => {
  it("does not show 100% while ARNET LLM is still verifying or has failed", async () => {
    let error: string | null = null;
    const progressBackend = {
      creativeJobs: async () => [],
      ollamaPullProgress: async () => [],
      arnetLlmCatalogProgress: async () => ({
        id: "verifying", done: 100, total: 100, running: true, error,
      }),
    } as unknown as Backend;
    const { result } = renderHook(() => useDownloads(progressBackend, 60_000));
    const current = () => result.current.tasks?.find((task) => task.id === "arnetllm:verifying");
    await waitFor(() => expect(current()?.state).toBe("bezig"));
    expect(current()?.fraction).toBeNull();

    error = "Checksum mismatch";
    act(() => result.current.reload());
    await waitFor(() => expect(current()?.state).toBe("mislukt"));
    expect(current()?.fraction).toBeNull();
  });

  it("does not show 100% for a failed Ollama pull or a Creative job still running", async () => {
    const progressBackend = {
      creativeJobs: async () => [{
        id: 3, project_id: null, scene_id: null,
        kind: "model", model_id: "verifying", params: {}, state: "bezig",
        progress: 1, message: "Verifying", outputs: [],
        created_by: "test", created_at: "2026-11-10T00:00:00Z",
        started_at: null, finished_at: null, seconds: null,
      }],
      ollamaPullProgress: async () => [{
        name: "broken", completed: 100, total: 100,
        done: false, error: "Download failed", status: "failed",
      }],
      arnetLlmCatalogProgress: async () => null,
    } as unknown as Backend;
    const { result } = renderHook(() => useDownloads(progressBackend, 60_000));
    await waitFor(() => expect(result.current.tasks?.length).toBe(2));
    expect(result.current.tasks?.find((task) => task.id === "creative:3")).toMatchObject({
      state: "bezig", fraction: null,
    });
    expect(result.current.tasks?.find((task) => task.id === "ollama:broken")).toMatchObject({
      state: "mislukt", fraction: null,
    });
  });

  it("still reports 100% after a successful Ollama download", async () => {
    const progressBackend = {
      creativeJobs: async () => [],
      ollamaPullProgress: async () => [{
        name: "ready", completed: 100, total: 100,
        done: true, error: null, status: "success",
      }],
      arnetLlmCatalogProgress: async () => null,
    } as unknown as Backend;
    const { result } = renderHook(() => useDownloads(progressBackend, 60_000));
    await waitFor(() => expect(result.current.tasks?.length).toBe(1));
    expect(result.current.tasks?.[0]).toMatchObject({ state: "klaar", fraction: 1 });
  });
});

describe("download polling: provider switch privacy", () => {
  it("hides the previous provider's downloads immediately while the new backend is pending", async () => {
    type Pulls = Awaited<ReturnType<Backend["ollamaPullProgress"]>>;
    let resolveNext!: (pulls: Pulls) => void;
    const nextResponse = new Promise<Pulls>((resolve) => { resolveNext = resolve; });
    const oldBackend = {
      creativeJobs: async () => [],
      ollamaPullProgress: async () => [{
        name: "private-old-account", completed: 25, total: 100,
        done: false, error: null, status: "Downloading",
      }],
      arnetLlmCatalogProgress: async () => null,
    } as unknown as Backend;
    const newBackend = {
      creativeJobs: async () => [],
      ollamaPullProgress: () => nextResponse,
      arnetLlmCatalogProgress: async () => null,
    } as unknown as Backend;

    const { result, rerender } = renderHook(
      ({ currentBackend }) => useDownloads(currentBackend, 60_000),
      { initialProps: { currentBackend: oldBackend } },
    );
    await waitFor(() => expect(result.current.tasks?.[0]?.id).toBe("ollama:private-old-account"));

    rerender({ currentBackend: newBackend });
    // A previous account's task must never remain visible during the new request.
    expect(result.current.tasks).toBeNull();

    await act(async () => {
      resolveNext([]);
      await nextResponse;
    });
    await waitFor(() => expect(result.current.tasks).toEqual([]));
  });
});


describe("download progress: invalid backend byte counters", () => {
  it("never treats infinite LLM counters as a completed download", async () => {
    const corruptBackend = {
      creativeJobs: async () => [],
      ollamaPullProgress: async () => [{
        name: "infinite-pull", completed: Infinity, total: Infinity,
        done: false, error: null, status: "Downloading",
      }],
      arnetLlmCatalogProgress: async () => ({
        id: "infinite-llm", done: Infinity, total: Infinity,
        running: false, error: null,
      }),
    } as unknown as Backend;
    const { result } = renderHook(() => useDownloads(corruptBackend, 60_000));
    await waitFor(() => expect(result.current.tasks?.length).toBe(2));
    expect(result.current.tasks?.find((t) => t.id === "arnetllm:infinite-llm")).toMatchObject({
      state: "geannuleerd", done: null, total: null, fraction: null,
    });
    expect(result.current.tasks?.find((t) => t.id === "ollama:infinite-pull")).toMatchObject({
      state: "bezig", done: null, total: null, fraction: null,
    });
  });

  it("hides negative and NaN completed bytes even with a valid total", async () => {
    const corruptBackend = {
      creativeJobs: async () => [],
      ollamaPullProgress: async () => [{
        name: "nan-pull", completed: NaN, total: 100,
        done: false, error: null, status: "Downloading",
      }],
      arnetLlmCatalogProgress: async () => ({
        id: "negative-llm", done: -5, total: 100,
        running: true, error: null,
      }),
    } as unknown as Backend;
    const { result } = renderHook(() => useDownloads(corruptBackend, 60_000));
    await waitFor(() => expect(result.current.tasks?.length).toBe(2));
    for (const task of result.current.tasks ?? []) {
      expect(task).toMatchObject({ done: null, total: 100, fraction: null });
    }
  });
});

describe("download speed: disappeared and restarted tasks", () => {
  it("does not reuse a vanished task's speed sample when its ID returns", async () => {
    let phase: "first" | "missing" | "restarted" = "first";
    let now = 1_000;
    const clock = vi.spyOn(Date, "now").mockImplementation(() => now);
    try {
      const changingBackend = {
        creativeJobs: async () => [],
        ollamaPullProgress: async () => phase === "missing" ? [] : [{
          name: "reused-id", completed: phase === "first" ? 10 : 40,
          total: 100, done: false, error: null, status: "Downloading",
        }],
        arnetLlmCatalogProgress: async () => null,
      } as unknown as Backend;
      const { result } = renderHook(() => useDownloads(changingBackend, 60_000));
      const task = () => result.current.tasks?.find((t) => t.id === "ollama:reused-id");
      await waitFor(() => expect(task()?.done).toBe(10));

      phase = "missing";
      now = 2_000;
      act(() => result.current.reload());
      await waitFor(() => expect(result.current.tasks).toEqual([]));

      phase = "restarted";
      now = 3_000;
      act(() => result.current.reload());
      await waitFor(() => expect(task()?.done).toBe(40));
      // Without pruning, the old 10-byte sample yields a fake speed and ETA.
      expect(task()?.bytesPerSecond).toBeNull();
      expect(task()?.secondsLeft).toBeNull();
    } finally {
      clock.mockRestore();
    }
  });
});

describe("download speed: completed task ID reused for a new transfer", () => {
  it("starts a fresh measurement instead of inheriting the completed transfer's ETA", async () => {
    let finished = true;
    let now = 1_000;
    const clock = vi.spyOn(Date, "now").mockImplementation(() => now);
    try {
      const restartingBackend = {
        creativeJobs: async () => [],
        ollamaPullProgress: async () => [{
          name: "same-model",
          completed: finished ? 100 : 150,
          total: finished ? 100 : 200,
          done: finished,
          error: null,
          status: finished ? "success" : "Downloading",
        }],
        arnetLlmCatalogProgress: async () => null,
      } as unknown as Backend;
      const { result } = renderHook(() => useDownloads(restartingBackend, 60_000));
      const task = () => result.current.tasks?.find((t) => t.id === "ollama:same-model");
      await waitFor(() => expect(task()?.state).toBe("klaar"));
      expect(task()?.bytesPerSecond).toBeNull();

      finished = false;
      now = 2_000;
      act(() => result.current.reload());
      await waitFor(() => expect(task()?.state).toBe("bezig"));
      // The completed 100-byte transfer must not create a bogus 50 B/s estimate
      // for a different 200-byte transfer that happens to reuse the same ID.
      expect(task()?.bytesPerSecond).toBeNull();
      expect(task()?.secondsLeft).toBeNull();
    } finally {
      clock.mockRestore();
    }
  });
});

describe("download speed: active transfer changes byte total", () => {
  it("resets both estimates on a size change, then measures the new transfer", async () => {
    let completed = 10;
    let total = 100;
    let now = 1_000;
    const clock = vi.spyOn(Date, "now").mockImplementation(() => now);
    try {
      const changingBackend = {
        creativeJobs: async () => [],
        ollamaPullProgress: async () => [{
          name: "same-model", completed, total,
          done: false, error: null, status: "Downloading",
        }],
        arnetLlmCatalogProgress: async () => null,
      } as unknown as Backend;
      const { result } = renderHook(() => useDownloads(changingBackend, 60_000));
      const task = () => result.current.tasks?.find((t) => t.id === "ollama:same-model");
      await waitFor(() => expect(task()?.done).toBe(10));

      completed = 50;
      total = 200;
      now = 2_000;
      act(() => result.current.reload());
      await waitFor(() => expect(task()?.total).toBe(200));
      expect(task()?.bytesPerSecond).toBeNull();
      expect(task()?.secondsLeft).toBeNull();

      completed = 70;
      now = 3_000;
      act(() => result.current.reload());
      await waitFor(() => expect(task()?.done).toBe(70));
      expect(task()?.bytesPerSecond).toBe(20);
      expect(task()?.secondsLeft).toBe(6.5);
    } finally {
      clock.mockRestore();
    }
  });
});
