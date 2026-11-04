import { describe, expect, it } from "vitest";
import { arnetLlmFit, formatLlmMetrics } from "./rules";

describe("formatLlmMetrics", () => {
  it("toont gemeten waarden in gewone taal", () => {
    expect(
      formatLlmMetrics({ total_ms: 3400, first_output_ms: 1250, prompt_tokens_per_s: 812.3, generation_tokens_per_s: 95.1, peak_memory_mb: 1540 }),
    ).toBe("eerste woord na 1,3 s · 95 tokens per seconde · totaal 3,4 s · geheugen 1.540 MB");
  });

  it("zegt 'niet gemeten' in plaats van 0", () => {
    const text = formatLlmMetrics({ total_ms: 900, first_output_ms: null, prompt_tokens_per_s: null, generation_tokens_per_s: null, peak_memory_mb: null });
    expect(text).toBe("eerste woord niet gemeten · schrijfsnelheid niet gemeten · totaal 0,9 s · geheugen niet gemeten");
    expect(text).not.toMatch(/\b0 (MB|tokens)/);
    expect(formatLlmMetrics(undefined)).toBe("Snelheid en geheugen niet gemeten");
    expect(formatLlmMetrics({ total_ms: 1000, first_output_ms: 500, prompt_tokens_per_s: null, generation_tokens_per_s: 4.25, peak_memory_mb: 80 })).toContain("4,3 tokens per seconde");
  });
});

describe("arnetLlmFit (zelfde regel als arnet_llm_planner::classify)", () => {
  const phi = 2_393_231_072;
  it("rekent geheugen en past-oordeel zoals de kern", () => {
    expect(arnetLlmFit(phi, 32768)).toMatchObject({ required_mb: 3365, usable_mb: 24576, fit: "recommended", can_download: true });
    expect(arnetLlmFit(phi, 4096)).toMatchObject({ usable_mb: 2048, fit: "too_large", can_download: false });
    expect(arnetLlmFit(phi, 6144)).toMatchObject({ usable_mb: 4096, fit: "heavy", can_download: true });
    expect(arnetLlmFit(phi, null)).toMatchObject({ usable_mb: null, fit: "unknown", can_download: false });
  });
});
