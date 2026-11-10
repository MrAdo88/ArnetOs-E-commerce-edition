import { act, cleanup, renderHook, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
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
