import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend } from "../lib/api";

afterEach(cleanup);

function readyBackend() {
  const b = createMockBackend();
  const origSettings = b.getSettings.bind(b);
  b.getSettings = async () => ({ ...(await origSettings()), welcome_done: true });
  return b;
}

describe("Nieuwe ARIA chat: + -> Connectors -> MCP instellingen en modelkiezer", () => {
  it("opent via + -> Connectors -> MCP instellingen direct de MCP-instellingen op AI Connect", async () => {
    const backend = readyBackend();
    render(<App backend={backend} />);

    const plusButtons = await screen.findAllByRole("button", { name: "Toevoegen" });
    fireEvent.click(plusButtons[0]);

    const menu = await screen.findByRole("menu", { name: "Toevoegen" });
    expect(within(menu).getByRole("menuitem", { name: /Foto's uploaden/i })).toBeTruthy();
    expect(within(menu).getByRole("menuitem", { name: /Bestanden uploaden/i })).toBeTruthy();
    expect(within(menu).getByRole("menuitem", { name: /Plugins/i })).toBeTruthy();

    const connectorsBtn = within(menu).getByRole("button", { name: /Connectors/i });
    fireEvent.click(connectorsBtn);

    const mcpItem = within(menu).getByRole("menuitem", { name: /MCP instellingen/i });
    fireEvent.click(mcpItem);

    const mcpHeading = await screen.findByText(/AI-apps en assistenten koppelen/i);
    expect(mcpHeading.closest("details")?.hasAttribute("open")).toBe(true);
  });

  it("toont beschikbare modellen bij ARIA chat en slaat een gekozen model op", async () => {
    const backend = readyBackend();
    backend.checkOllama = async () => ({
      ok: true,
      message: "Ollama draait",
      models: ["qwen2.5:14b", "llama3.2:latest"],
    });
    const origRegister = backend.aiRegisterOverview.bind(backend);
    backend.aiRegisterOverview = async () => {
      const base = await origRegister();
      return base.map((entry) =>
        entry.provider === "openai"
          ? { ...entry, status: "AVAILABLE" as const, message: "Verbonden", models: ["gpt-5-mini"] }
          : entry
      );
    };
    const patchSpy = vi.spyOn(backend, "patchSettings");

    render(<App backend={backend} />);

    const modelBtns = await screen.findAllByRole("button", { name: /Model voor ARIA chat/i });
    fireEvent.click(modelBtns[0]);

    const dialog = await screen.findByRole("dialog", { name: /Model kiezen voor ARIA chat/i });
    const qwenOpt = await within(dialog).findByRole("option", { name: /qwen2\.5:14b/i });
    expect(within(dialog).getByRole("option", { name: /gpt-5-mini/i })).toBeTruthy();

    fireEvent.click(qwenOpt);

    await waitFor(() => {
      expect(patchSpy).toHaveBeenCalledWith({ ai_provider: "ollama", ai_model: "qwen2.5:14b" });
    });
    await waitFor(() => {
      expect(screen.getAllByRole("button", { name: /Model voor ARIA chat: qwen2\.5:14b/i }).length).toBeGreaterThan(0);
    });
  });
});
