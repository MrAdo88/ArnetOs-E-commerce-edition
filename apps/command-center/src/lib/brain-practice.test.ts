import { describe, expect, it } from "vitest";
import { createMockBackend } from "./mock";

describe("ARNET Brain V65 offline publieke kennisoefeningen", () => {
  it("geeft eenentwintig Nederlandstalige vragen (incl. e-commerce, administratie en marketing) zonder tokens, netwerk of privegegevens", async () => {
    const backend = createMockBackend();
    const rows = await backend.brainPractice("nl", "alle");
    expect(rows).toHaveLength(21);
    expect(rows.every((q) => q.origin === "bundled-starter")).toBe(true);
    expect(rows.every((q) => q.correct_index >= 0 && q.correct_index < 3)).toBe(true);
    expect(rows.every((q) => q.options.length === 3 && q.explanation.length > 20)).toBe(true);
    expect(rows.map((q) => q.topic)).toContain("photosynthesis");
    expect(rows.map((q) => q.topic)).toContain("break-even-roas");
    expect(rows.map((q) => q.topic)).toContain("working-capital");
    expect(rows.map((q) => q.topic)).toContain("utm-tracking");
    expect(rows[0].options[rows[0].correct_index]).toBe("0 en 1");
    expect(rows[0].category).toBe("rekenen");
  });

  it("koppelt drie vragen per rubriek aan de bestaande basiskennis", async () => {
    const backend = createMockBackend();
    for (const category of ["rekenen", "natuur", "biologie", "technologie", "ecommerce", "administratie", "marketing"]) {
      const rows = await backend.brainPractice("nl", category);
      expect(rows).toHaveLength(3);
      expect(rows.every((row) => row.category === category)).toBe(true);
    }
    const english = await backend.brainPractice("en", "biologie");
    expect(english[0].question).toContain("photosynthesis");
    expect(english[0].explanation).toContain("Plants use light energy");
  });

  it("faalt gesloten bij onbekende rubrieken en ongeldige talen", async () => {
    const backend = createMockBackend();
    await expect(backend.brainPractice("fr" as "nl", "alle")).rejects.toBeTruthy();
    await expect(backend.brainPractice("nl", "private")).rejects.toBeTruthy();
    await expect(backend.brainPractice("nl", "")).rejects.toBeTruthy();
    const before = await backend.brainPractice("nl");
    const after = await backend.brainPractice("nl");
    expect(before).toEqual(after);
  });
});
