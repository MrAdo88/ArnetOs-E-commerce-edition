import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend } from "./api";
import { CATALOG, CATALOG_CATEGORY, catalogManifest, searchCatalog } from "./appcatalogus";
import { INTEGRATIONS, statusOf } from "./integraties";

afterEach(() => cleanup());

describe("App-catalogus (B101)", () => {
  it("honderden apps, uniek, elke soort benoemd en elk logo meegeleverd", () => {
    expect(CATALOG.length).toBeGreaterThanOrEqual(250);
    const ids = CATALOG.map((a) => a.id);
    expect(new Set(ids).size).toBe(ids.length);
    for (const a of CATALOG) expect(CATALOG_CATEGORY[a.category], a.name).toBeTruthy();
    // Geen dubbel met de eigen koppelingen (die staan al bovenaan).
    const own = new Set(INTEGRATIONS.map((m) => m.name.toLowerCase()));
    expect(CATALOG.filter((a) => own.has(a.name.toLowerCase()))).toEqual([]);
    const files = import.meta.glob("../../public/brand-icons/catalog/*.svg", { query: "?raw", import: "default", eager: true }) as Record<string, string>;
    const have = new Set(Object.keys(files).map((f) => f.split("/").pop()!.replace(".svg", "")));
    for (const a of CATALOG) if (a.logo && !a.logo.startsWith("@")) expect(have.has(a.logo), a.name).toBe(true);
    for (const [f, svg] of Object.entries(files)) {
      expect(svg, f).toMatch(/^<svg fill="#[0-9A-Fa-f]{6}"/);
      expect(svg.toLowerCase(), f).not.toMatch(/<script|on\w+=|href=/);
    }
  });

  it("zoeken op naam en soort, zonder hoofdletters of accenten", () => {
    expect(searchCatalog("mollie").map((a) => a.name)).toEqual(["Mollie"]);
    expect(searchCatalog("HUBSPOT").length).toBeGreaterThan(0);
    expect(searchCatalog("", "finance").every((a) => a.category === "finance")).toBe(true);
  });

  it("eerlijke status: alleen 'ingesteld' bij een webhook met de naam van de app, nooit 'verbonden'", () => {
    const m = catalogManifest("app:mollie")!;
    expect(m.notYet).toMatch(/Lezen uit Mollie/);
    const base = { settings: null, secrets: [], channels: [] } as never;
    expect(statusOf(m, { ...(base as object), overview: { accounts: [], actions: [], webhooks: [], instagram: null } } as never).status).toBe("niet");
    const withHook = { ...(base as object), overview: { accounts: [], actions: [], webhooks: [{ slot: 1, name: "Mollie betalingen", host: "hooks.zapier.com", created_at: "" }], instagram: null } } as never;
    expect(statusOf(m, withHook)).toEqual({ status: "ingesteld", account: 'Webhook "Mollie betalingen"' });
    expect(catalogManifest("app:bestaat-niet")).toBeUndefined();
  });

  it("scherm: zoeken en openen in dezelfde console", async () => {
    render(<App backend={createMockBackend("e-commerce")} />);
    await screen.findByText("Systeemstatus");
    const menu = screen.getByRole("navigation", { name: "Hoofdmenu" });
    fireEvent.click(within(menu).getAllByRole("button", { name: /^Gereedschap/ })[0]);
    fireEvent.click(within(menu).getByRole("button", { name: "Koppelingen" }));
    const cat = within(await screen.findByRole("region", { name: "Meer apps" }));
    expect(cat.getByText(`Meer apps (${CATALOG.length})`)).toBeTruthy();
    fireEvent.change(cat.getByLabelText("Zoek een app"), { target: { value: "mollie" } });
    fireEvent.click(cat.getByRole("button", { name: "Mollie openen" }));
    const region = await screen.findByRole("region", { name: "Mollie koppelen" });
    expect(region.getAttribute("data-skin")).toBe("arnet");
    expect(within(region).getByText(/Nog niet beschikbaar: Lezen uit Mollie/)).toBeTruthy();
  });
});
