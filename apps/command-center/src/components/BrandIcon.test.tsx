import { describe, expect, it } from "vitest";
import { renderToStaticMarkup } from "react-dom/server";
import { BrandIcon } from "./BrandIcon";

describe("BrandIcon (offline)", () => {
  it.each([
    ["google", "google"], ["microsoft", "microsoft"],
    ["instagram", "instagram"], ["facebook", "facebook"],
    ["notion", "notion"], ["ollama", "ollama"],
    ["openai", "openai"], ["anthropic", "claude"],
    ["deepseek", "deepseek"], ["xai", "grok"],
    ["chatgpt", "openai"], ["copilot", "copilot"],
    ["shopify", "shopify"], ["zapier", "zapier"],
    ["make", "make"], ["n8n", "n8n"],
  ])("uses a local logo for %s", (name, filename) => {
    const markup = renderToStaticMarkup(<BrandIcon name={name} />);
    expect(markup).toContain(`/brand-icons/${filename}.svg`);
    expect(markup).not.toContain("https://");
    expect(markup).toContain('aria-hidden="true"');
  });

  it("shows a generic icon for unrecognised software", () => {
    const markup = renderToStaticMarkup(<BrandIcon name="custom-provider" />);
    expect(markup).not.toContain("<img");
    expect(markup).toContain("<svg");
  });
});
