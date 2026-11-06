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
    ["slack", "slack"], ["trello", "trello"],
    ["github", "github"], ["discord", "discord"],
    ["Shopify", "shopify"], ["gmail", "gmail"], ["twitch", "twitch"], ["youtube", "youtube"], ["obs", "obs"],
  ])("uses a local logo for %s", (name, filename) => {
    const markup = renderToStaticMarkup(<BrandIcon name={name} />);
    expect(markup).toContain(`/brand-icons/${filename}.svg`);
    // Altijd via de basis van de app (in Tauri en tests is dat niet per se "/").
    expect(markup).toContain(`src="${import.meta.env.BASE_URL}brand-icons/${filename}.svg"`);
    expect(markup).not.toContain("https://");
    expect(markup).toContain('aria-hidden="true"');
  });

  it("shows a generic icon for unrecognised software", () => {
    const markup = renderToStaticMarkup(<BrandIcon name="custom-provider" />);
    expect(markup).not.toContain("<img");
    expect(markup).toContain("<svg");
  });
});

describe("BrandIcon-bestanden", () => {
  // Alle logo's zoals ze worden meegeleverd (Vite leest ze bij de test in).
  const raw = import.meta.glob("../../public/brand-icons/*.svg", { query: "?raw", import: "default", eager: true }) as Record<string, string>;
  const svgs = Object.fromEntries(Object.entries(raw).map(([k, v]) => [k.split("/").pop()!.replace(".svg", ""), v]));

  it("elk logo bestaat lokaal, zonder scripts of externe links, met een vaste kleur", () => {
    for (const name of ["google", "microsoft", "shopify", "facebook", "instagram", "notion", "zapier", "make", "n8n", "slack", "trello", "github", "discord", "openai", "claude", "gemini", "deepseek", "grok"]) {
      expect(Object.keys(svgs), name).toContain(name);
    }
    for (const [f, svg] of Object.entries(svgs)) {
      expect(svg.startsWith("<svg"), f).toBe(true);
      expect(svg, f).not.toMatch(/<script|\son[a-z]+=|href="http|xlink:href="http/i);
    }
    // Merklogo's die zonder kleur zwart zouden worden, hebben hun merkkleur.
    for (const [f, hex] of [["shopify", "7AB55C"], ["zapier", "FF4F00"], ["facebook", "0866FF"], ["instagram", "FF0069"], ["slack", "4A154B"], ["trello", "0052CC"], ["discord", "5865F2"]]) {
      expect(svgs[f], f).toContain(`fill="#${hex}"`);
    }
    // Een echt logo, geen los streepje (het eerste Zapier-bestand was alleen een balk).
    expect(svgs.zapier.length).toBeGreaterThan(500);
  });
});
