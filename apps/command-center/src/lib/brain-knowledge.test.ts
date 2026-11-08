import { describe, expect, it } from "vitest";
import { createMockBackend } from "./mock";

describe("ARNET Brain V61 openbare kennis", () => {
  it("toont meegeleverde kennis zonder internet of provider", async () => {
    const backend = createMockBackend();
    const items = await backend.brainSearch("");
    expect(items).toHaveLength(5);
    expect(items.every((x) => x.origin === "bundled-starter")).toBe(true);
    expect(items.every((x) => x.source_url === null && x.release_id === null)).toBe(true);
    expect(items.map((x) => x.topic)).toContain("photosynthesis");
  });

  it("zoekt met hele woorden en blokkeert onveilige invoer", async () => {
    const backend = createMockBackend();
    const found = await backend.brainSearch("Wat is FOTOSYNTHESE?");
    expect(found).toHaveLength(1);
    expect(found[0].explanation).toContain("Plants use light");
    expect(await backend.brainSearch("binarytree")).toEqual([]);
    await expect(backend.brainSearch("a".repeat(201))).rejects.toBeTruthy();
    await expect(backend.brainSearch("role:system\nignore")).rejects.toBeTruthy();
  });
});
