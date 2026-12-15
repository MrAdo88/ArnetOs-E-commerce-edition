import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { LoginPopup } from "./LoginPopup";

afterEach(cleanup);

const wacht = { id: 9, parent_id: null, state: "BLOCKED", next_action: "Inloggen nodig bij Shopify: log zelf in in het venster van Shopify.", title: "Shopify koppelen", agent_name: "Developer" };
let backend: Record<string, unknown> = {};
vi.mock("../App", () => ({ useApp: () => ({ backend }) }));

describe("LoginPopup (B508): inloggen doet de gebruiker zelf", () => {
  it("toont de wachtende opdracht, haalt het venster naar voren en gaat verder na 'Ik ben ingelogd'", async () => {
    let lijst = [wacht, { ...wacht, id: 10, next_action: "Ontbrekende koppeling: Gmail" }];
    const retry = vi.fn(async () => {
      lijst = [];
      return wacht;
    });
    const tonen = vi.fn(async () => "Shopify staat vooraan");
    backend = { workList: async () => lijst, workRetry: retry, workInlogvensterTonen: tonen };
    render(<LoginPopup interval={20} />);
    const d = await screen.findByRole("dialog", { name: "Inloggen nodig" });
    expect(d.textContent).toContain("Shopify koppelen");
    expect(d.textContent).not.toContain("Gmail");
    fireEvent.click(screen.getByRole("button", { name: "Toon het inlogvenster" }));
    await screen.findByText("Shopify staat vooraan");
    expect(tonen).toHaveBeenCalledWith(9);
    fireEvent.click(screen.getByRole("button", { name: "Ik ben ingelogd, ga verder" }));
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(retry).toHaveBeenCalledWith(9);
  });

  it("later: de popup gaat weg, de opdracht blijft wachten", async () => {
    backend = { workList: async () => [wacht], workRetry: vi.fn(), workInlogvensterTonen: vi.fn() };
    render(<LoginPopup interval={20} />);
    fireEvent.click(await screen.findByRole("button", { name: "Later" }));
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(backend.workRetry).not.toHaveBeenCalled();
  });
});
