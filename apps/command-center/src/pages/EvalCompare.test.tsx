import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { App } from "../App";
import { createMockBackend, vraagtEvaluatieOverzicht } from "../lib/mock";

afterEach(cleanup);

describe("B427: team-evaluatieoverzicht en A/B-modelvergelijking", () => {
  it("herkent evaluatievragen in de chat en geeft teamoverzicht zonder AI", async () => {
    expect(vraagtEvaluatieOverzicht("Hoe scoren mijn agents?")).toBe(true);
    expect(vraagtEvaluatieOverzicht("Zijn er achteruitgangen bij mijn agents?")).toBe(true);
    expect(vraagtEvaluatieOverzicht("Hoe werkt een evaluatie?")).toBe(false);

    const backend = createMockBackend();
    await backend.evalAddCase("finance", "Btw hoog", "Wat is het hoge btw-tarief?", "demo", "bevat", "antwoord");
    await backend.evalRun("finance", null);

    const overview = await backend.evalTeamOverview();
    const fin = overview.find((a) => a.agent_id === "finance");
    expect(fin?.total_cases).toBe(1);
    expect(fin?.latest_score).not.toBeNull();

    const chat = await backend.assistantAsk("aria", null, "Hoe scoren mijn agents?");
    const reply = chat.messages[chat.messages.length - 1].content;
    expect(reply).toContain("Evaluatieoverzicht van je agents");
    expect(reply).toContain("Finance");
  });

  it("vergelijkt twee modellen in Agents → Evaluaties zonder de opgeslagen instellingen te wijzigen", async () => {
    const backend = createMockBackend();
    await backend.evalAddCase("finance", "Btw hoog", "Wat is het hoge btw-tarief?", "demo", "bevat", "antwoord");
    const before = (await backend.agentSettings("finance")).stored.config.model.primary;

    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const menu = screen.getByRole("navigation", { name: "Hoofdmenu" });
    fireEvent.click(within(menu).getByRole("button", { name: /^Hulpjes/ }));
    fireEvent.click(await within(menu).findByRole("button", { name: /^Opdrachten en instellingen/ }));
    fireEvent.click(await screen.findByRole("button", { name: "Instellingen Finance" }));
    const p = within(await screen.findByRole("region", { name: "Instellingen Finance" }));
    fireEvent.click(await p.findByRole("tab", { name: "Evaluaties" }));

    const modelInput = await p.findByLabelText("Model voor vergelijking");
    fireEvent.change(modelInput, { target: { value: "mule:v0.2" } });
    fireEvent.click(p.getByRole("button", { name: "Vergelijk modellen" }));

    await waitFor(() => expect(p.getByLabelText("Resultaat modelvergelijking")).toBeTruthy());
    expect(p.getByText(/Kandidaat: ollama · mule:v0\.2/)).toBeTruthy();

    // Opgeslagen model van Finance mag niet zijn aangepast.
    const after = (await backend.agentSettings("finance")).stored.config.model.primary;
    expect(after).toEqual(before);

    // Bij noodstop geblokkeerd.
    await backend.setEmergencyStop(true, "test");
    await expect(backend.evalCompareModels("finance", "ollama", "mule:v0.2")).rejects.toMatch(/Noodstop/);
  });
});
