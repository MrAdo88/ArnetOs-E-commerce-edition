import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { App } from "./App";
import { createMockBackend } from "./lib/api";
import { budgetPercent, formatEuro } from "./lib/format";

afterEach(cleanup);

const nav = (name: string) => fireEvent.click(screen.getByRole("button", { name }));

describe("format", () => {
  it("toont bedragen in euro's", () => {
    expect(formatEuro(1284.5).replace(/\s/g, " ")).toBe("€ 1.284,50");
  });

  it("begrenst budgetpercentages", () => {
    expect(budgetPercent(150, 100)).toBe(100);
    expect(budgetPercent(25, 100)).toBe(25);
    expect(budgetPercent(10, 0)).toBe(0);
  });
});

describe("Command Center", () => {
  it("toont systeemstatus en demo-cijfers op het dashboard", async () => {
    render(<App backend={createMockBackend()} />);
    expect(await screen.findByText("Systeemstatus")).toBeTruthy();
    expect(screen.getByText("Voorbeeldcijfers")).toBeTruthy();
    expect(screen.getByText("Nog niet geïnstalleerd")).toBeTruthy();
  });

  it("noodstop vraagt bevestiging, toont banner en komt in het logboek", async () => {
    render(<App backend={createMockBackend()} />);
    await screen.findByText("Systeemstatus");

    nav("Noodstop");
    const dialog = screen.getByRole("dialog");
    fireEvent.change(within(dialog).getByRole("textbox"), { target: { value: "Test van de noodstop" } });
    fireEvent.click(within(dialog).getByRole("button", { name: "Noodstop activeren" }));

    const banner = await screen.findByRole("alert");
    expect(banner.textContent).toContain("Noodstop actief");
    expect(banner.textContent).toContain("Test van de noodstop");

    nav("Actielogboek");
    expect(await screen.findByText("Noodstop geactiveerd")).toBeTruthy();

    nav("Agents hervatten");
    await waitFor(() => expect(screen.queryByRole("alert")).toBeNull());
    expect(await screen.findByText("Noodstop opgeheven")).toBeTruthy();
  });

  it("slaat een API-sleutel op zonder hem terug te tonen", async () => {
    const backend = createMockBackend();
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    nav("Instellingen");

    fireEvent.click(await screen.findByLabelText(/Claude \(Anthropic\)/));
    const input = (await screen.findByLabelText("Claude (Anthropic) API-sleutel")) as HTMLInputElement;
    expect(input.type).toBe("password");
    fireEvent.change(input, { target: { value: "sk-ant-geheim" } });
    fireEvent.click(within(input.closest(".secret-field") as HTMLElement).getByRole("button", { name: "Opslaan" }));

    expect(await screen.findByText("Veilig opgeslagen in de systeem-keyring")).toBeTruthy();
    expect(input.value).toBe("");
    expect(document.body.textContent).not.toContain("sk-ant-geheim");
    const log = await backend.readLog(10);
    expect(log[0].action).toBe("Sleutel opgeslagen in keyring");
    expect(JSON.stringify(log)).not.toContain("sk-ant-geheim");
  });

  it("slaat een gekozen AI-aanbieder meteen op en logt dat", async () => {
    const backend = createMockBackend();
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    nav("Instellingen");

    fireEvent.click(await screen.findByLabelText(/OpenAI/));
    await waitFor(async () => expect((await backend.getSettings()).ai_provider).toBe("openai"));
    expect((await backend.readLog(1))[0].detail).toBe("AI-aanbieder: ollama → openai");
  });

  it("legt uit wat er mis is als de keyring niet bereikbaar is", async () => {
    const backend = createMockBackend();
    backend.secretStatus = async () => {
      throw "org.freedesktop.secrets was not provided";
    };
    render(<App backend={backend} />);
    expect(await screen.findByText("Systeemstatus")).toBeTruthy();
    expect(screen.queryByRole("alert")).toBeNull();
    nav("Instellingen");
    expect(await screen.findByText("De systeem-keyring is niet bereikbaar")).toBeTruthy();
  });

  it("weigert een Supabase-adres zonder https", async () => {
    render(<App backend={createMockBackend()} />);
    await screen.findByText("Systeemstatus");
    nav("Instellingen");

    fireEvent.change(await screen.findByPlaceholderText("https://jouwproject.supabase.co"), {
      target: { value: "http://onveilig.supabase.co" },
    });
    nav("Instellingen opslaan");
    expect(await screen.findByText("Supabase-adres moet beginnen met https://")).toBeTruthy();
  });
});
