import { describe, expect, it } from "vitest";
import { downloadPercent } from "./downloadProgress";

describe("download progress never claims unverified completion", () => {
  it("caps measured 100% at 99% while downloading or verifying", () => {
    expect(downloadPercent(1, "bezig")).toBe(99);
    expect(downloadPercent(0.999, "bezig")).toBe(99);
    expect(downloadPercent(1, "wachtrij")).toBe(99);
  });

  it("shows 100% only for a completed download", () => {
    expect(downloadPercent(1, "klaar")).toBe(100);
    expect(downloadPercent(0.5, "bezig")).toBe(50);
    expect(downloadPercent(0, "bezig")).toBe(0);
  });

  it("never reports completed for failed or cancelled work", () => {
    expect(downloadPercent(1, "mislukt")).toBe(99);
    expect(downloadPercent(1, "geannuleerd")).toBe(99);
  });

  it("does not invent percentages for missing or invalid backend measurements", () => {
    for (const value of [null, Number.NaN, Infinity, -Infinity, -0.01, 1.01]) {
      expect(downloadPercent(value, "bezig")).toBeNull();
    }
  });
});
