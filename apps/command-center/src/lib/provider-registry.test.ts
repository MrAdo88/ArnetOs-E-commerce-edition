import { expect, it } from "vitest";
import { AI_PROVIDERS, aiProvider } from "./rules";

it("keeps GroqCloud independent from first-class DeepSeek and xAI", () => {
  expect(aiProvider("deepseek")).toMatchObject({ secret: "deepseek_api_key", keyRequired: true, external: true });
  expect(aiProvider("xai")).toMatchObject({ secret: "xai_api_key", keyRequired: true, external: true });
  expect(aiProvider("groq")).toMatchObject({ secret: "groq_api_key", keyRequired: true, external: true });
  expect(aiProvider("ollama")?.external).toBe(false);
  expect(new Set(AI_PROVIDERS.map((p) => p.id)).size).toBe(AI_PROVIDERS.length);
});
