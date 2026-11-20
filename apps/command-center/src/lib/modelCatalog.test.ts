import { describe, expect, it } from "vitest";
import { classifyModels, modelsFor } from "./modelCatalog";

describe("modelkiezer: indeling van echte modelnamen (B190)", () => {
  it("Ollama: lokaal en gratis, aanbevolen volgens voorkeur, nooit een verzonnen model", () => {
    const m = classifyModels("ollama", ["llama3.2:3b", "qwen2.5:7b", "nomic-embed-text"]);
    expect(m.map((x) => x.id)).toEqual(["llama3.2:3b", "qwen2.5:7b", "nomic-embed-text"]);
    expect(m.find((x) => x.recommended)?.id).toBe("qwen2.5:7b");
    expect(m.every((x) => x.cost === "gratis" && x.tags.includes("lokaal"))).toBe(true);
    expect(m.find((x) => x.id === "nomic-embed-text")?.chat).toBe(false);
    expect(modelsFor("aanbevolen", m).map((x) => x.id)).toEqual(["qwen2.5:7b"]);
    // Niet-chatmodellen alleen onder "Alle".
    expect(modelsFor("lokaal", m).some((x) => x.id === "nomic-embed-text")).toBe(false);
    expect(modelsFor("alle", m)).toHaveLength(3);
  });

  it("betaalde aanbieder: kosten per gebruik, snel/slim/premium op naam, 'models/'-voorvoegsel weg, dubbel eruit", () => {
    const m = classifyModels("openai", ["gpt-4o-mini", "gpt-4o", "models/gpt-4o", "text-embedding-3-small", "whisper-1"]);
    expect(m.map((x) => x.id)).toEqual(["gpt-4o-mini", "gpt-4o", "text-embedding-3-small", "whisper-1"]);
    expect(m.every((x) => x.cost === "per-gebruik")).toBe(true);
    const mini = m.find((x) => x.id === "gpt-4o-mini")!;
    expect(mini.recommended && mini.tags.includes("snel") && !mini.tags.includes("premium")).toBe(true);
    expect(m.find((x) => x.id === "gpt-4o")!.tags).toEqual(expect.arrayContaining(["slim", "premium"]));
    expect(modelsFor("spraak", m).map((x) => x.id)).toEqual(["whisper-1"]);
  });

  it("nieuwere OpenAI-modellen (gpt-5, gpt-6-luna) tellen als slim/premium, mini/nano als snel", () => {
    const m = classifyModels("openai", ["gpt-6-luna", "gpt-6-mini", "gpt-5.1"]);
    expect(m.find((x) => x.id === "gpt-6-luna")!.tags).toEqual(expect.arrayContaining(["slim", "premium"]));
    expect(m.find((x) => x.id === "gpt-6-mini")!.tags).toEqual(expect.arrayContaining(["snel"]));
    expect(m.find((x) => x.id === "gpt-6-mini")!.tags).not.toContain("premium");
    expect(m.find((x) => x.id === "gpt-5.1")!.tags).toContain("slim");
  });

  it("geen treffer in de voorkeurslijst = niets aanbevolen (behalve lokaal: het eerste chatmodel)", () => {
    expect(classifyModels("mistral", ["open-mixtral-8x22b"]).some((x) => x.recommended)).toBe(false);
    expect(classifyModels("compatibel", ["mijn-model"])[0].cost).toBe("eigen-server");
    expect(classifyModels("ollama", ["phi3:mini"])[0].recommended).toBe(true);
  });
});
