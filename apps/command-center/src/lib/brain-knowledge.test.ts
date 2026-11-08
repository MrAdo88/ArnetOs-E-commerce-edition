import { describe, expect, it } from "vitest";
import { createMockBackend } from "./mock";

describe("ARNET Brain V61 openbare kennis", () => {
  it("toont meegeleverde kennis zonder internet of provider", async () => {
    const backend = createMockBackend();
    const items = await backend.brainSearch("");
    expect(items).toHaveLength(20);
    expect(items.every((x) => x.origin === "bundled-starter")).toBe(true);
    expect(items.every((x) => x.source_url === null && x.release_id === null)).toBe(true);
    expect(items.map((x) => x.topic)).toContain("photosynthesis");
  });

  it("toont Nederlandstalige artikelen in vier categorieën en laat taal omschakelen", async () => {
    const backend = createMockBackend();
    const nl = await backend.brainSearch("zwaartekracht", "nl");
    expect(nl.length).toBeGreaterThanOrEqual(1);
    expect(nl[0].topic).toBe("gravity");
    expect(nl[0].title).toBe("Zwaartekracht");
    expect(nl[0].category).toBe("natuur");
    expect(nl[0].explanation).toContain("aantrekkingskracht");
    const en = await backend.brainSearch("gravity", "en");
    expect(en[0].title).toBe("Gravity");
    const all = await backend.brainSearch("", "nl");
    expect(new Set(all.map((hit) => hit.category))).toEqual(
      new Set(["rekenen", "natuur", "biologie", "technologie"]),
    );
    expect(all.every((hit) => hit.source_url === null)).toBe(true);
    await expect(backend.brainSearch("zwaartekracht", "fr" as "nl")).rejects.toBeTruthy();
  });

  it("gebruikt dezelfde Nederlandstalige uitleg voor alle gebundelde feiten", async () => {
    const backend = createMockBackend();
    const items = await backend.brainSearch("", "nl");
    expect(items).toHaveLength(20);
    expect(items.find((x) => x.topic === "photosynthesis")?.explanation).toContain("Planten");
    expect(items.find((x) => x.topic === "algorithms")?.title).toBe("Algoritmen");
    expect(items.find((x) => x.topic === "encryption")?.category).toBe("technologie");
  });

  it("rangschikt titelmatches voor losse woorden in uitleg", async () => {
    const backend = createMockBackend();
    const results = await backend.brainSearch("Wat is energie en energiebehoud?", "nl");
    expect(results.length).toBeGreaterThan(0);
    expect(results[0].topic).toBe("energy");
    expect(results[0].title).toBe("Behoud van energie");
    const plants = await backend.brainSearch("Hoe werkt FOTOSYNTHESE?", "nl");
    expect(plants[0].topic).toBe("photosynthesis");
  });

  it("vindt verkorte trefwoorden maar geen langere vervalste woorden", async () => {
    const backend = createMockBackend();
    expect((await backend.brainSearch("algoritm", "nl"))[0].topic).toBe("algorithms");
    expect((await backend.brainSearch("photosyn", "en"))[0].topic).toBe("photosynthesis");
    expect(await backend.brainSearch("phosynth", "en")).toEqual([]);
    expect(await backend.brainSearch("binarytree", "en")).toEqual([]);
    expect(await backend.brainSearch("wat is het", "nl")).toEqual([]);
  });

  it("vindt dezelfde onderwerpen bij Nederlandse en Engelse vragen", async () => {
    const backend = createMockBackend();
    const nl = await backend.brainSearch("elektrische stroom", "en");
    expect(nl[0].topic).toBe("electric-circuits");
    const en = await backend.brainSearch("electric", "nl");
    expect(en[0].topic).toBe("electric-circuits");
    expect(en[0].title).toBe("Elektrische stroomkringen");
    const all = await backend.brainSearch("", "nl");
    expect(all).toHaveLength(20);
    expect(all.every((hit) => hit.origin === "bundled-starter" && hit.source_url === null)).toBe(true);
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
