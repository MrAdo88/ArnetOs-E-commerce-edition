import { describe, expect, it } from "vitest";
import { INTEGRATIONS, stepsFor, statusOf } from "./integraties";
import type { Settings } from "./types";

describe("Integratieregistry (B99)", () => {
  it("elke koppeling is volledig beschreven en uniek", () => {
    const ids = new Set<string>();
    for (const m of INTEGRATIONS) {
      expect(ids.has(m.id), m.id).toBe(false);
      ids.add(m.id);
      expect(m.can.length, m.id).toBeGreaterThan(0);
      expect(m.rights.length, m.id).toBeGreaterThan(0);
      expect(m.connectHere || m.setup, `${m.id}: waar koppel je?`).toBeTruthy();
      expect(m.tip.length, m.id).toBeGreaterThan(10);
      for (const p of m.prepare) if (p.link) expect(p.link.url, m.id).toMatch(/^https:\/\//);
      // Schakelaars alleen waar de kern ze afdwingt
      for (const o of m.options ?? []) expect(["google.mail", "google.agenda", "google.bestanden", "microsoft.mail", "microsoft.agenda", "microsoft.bestanden"]).toContain(o.key);
    }
    for (const id of ["google", "microsoft", "meta", "metaads", "notion", "n8n", "webhook", "shopify", "youtube", "tiktok", "pinterest", "analytics", "twitch", "obs", "email", "whatsapp", "supabase", "ollama", "ai-openai", "ai-anthropic", "ai-mistral", "ai-compatibel"]) expect(ids.has(id), id).toBe(true);
  });

  it("stappen passen zich aan: geen inlogstap zonder OAuth, Kiezen alleen met echte schakelaars", () => {
    const by = (id: string) => INTEGRATIONS.find((m) => m.id === id)!;
    expect(stepsFor(by("google"))).toEqual(["Overzicht", "Inloggen", "Kiezen", "Controleren"]);
    expect(stepsFor(by("twitch"))).toEqual(["Overzicht", "Kanaal", "Controleren"]);
    expect(stepsFor(by("ai-mistral"))).toEqual(["Overzicht", "Sleutel", "Controleren"]);
  });

  it("n8n heeft een eigen veilige koppeling en claimt geen ongeteste verbinding", () => {
    const n8n = INTEGRATIONS.find((m) => m.id === "n8n")!;
    expect(n8n.setup?.focus).toBe("n8n");
    expect(n8n.method).toBe("sleutel");
    const src = { overview: null, settings: null, channels: [], secrets: [] };
    expect(statusOf(n8n, src).status).toBe("niet");
    const secrets = [
      { name: "n8n_base_url", label: "", stored: true },
      { name: "n8n_api_key", label: "", stored: true },
    ] as never;
    expect(statusOf(n8n, { ...src, secrets }).status).toBe("ingesteld");
  });

  it("status is eerlijk: een sleutel is 'ingesteld', pas een gekoppeld account of kanaal is 'verbonden'", () => {
    const shopify = INTEGRATIONS.find((m) => m.id === "shopify")!;
    const settings = { shopify_shop: "winkel.myshopify.com", apps_off: [] } as unknown as Settings;
    const none = { overview: null, settings, secrets: [], channels: [] };
    expect(statusOf(shopify, none).status).toBe("niet");
    const withKey = { ...none, secrets: [{ name: "shopify_access_token", label: "", stored: true }] } as never;
    expect(statusOf(shopify, withKey)).toEqual({ status: "ingesteld", account: "winkel.myshopify.com" });
    const google = INTEGRATIONS.find((m) => m.id === "google")!;
    const linked = { ...none, overview: { accounts: [{ app: "google", account: "a@gmail.com", detail: "", connected_at: "" }], actions: [], webhooks: [], instagram: null } } as never;
    expect(statusOf(google, linked)).toEqual({ status: "verbonden", account: "a@gmail.com" });
    const yt = INTEGRATIONS.find((m) => m.id === "youtube")!;
    expect(statusOf(yt, { ...none, channels: [{ id: "youtube", name: "", kind: "organisch", status: "niet_gekoppeld", note: "" }] }).status).toBe("niet");
  });
});
