import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { Tasks } from "./Tasks";

const backend = vi.hoisted(() => ({
  listTasks: vi.fn(),
  businessReasoningPreview: vi.fn(),
  localReasoning: vi.fn(),
}));
vi.mock("../App", () => ({ useApp: () => ({ backend, settings: { autonomous_reasoning_local: true } }) }));
vi.mock("./Automations", () => ({ Automations: () => null, BusinessEvents: () => null }));

afterEach(cleanup);

it("toont bestemming en bronnen vóór toestemming en verstuurt niets bij annuleren", async () => {
  const consent = {
    task_id: 7, provider: "compatibel", model: "testmodel", endpoint: "http://localhost:11434/v1",
    title: "[ARNET] Onderzoek voorraad: p1", evidence: "voorraad=2 stuks",
  };
  backend.listTasks.mockResolvedValue([{
    id: 7, demo: false, agent_id: "ceo", agent_name: "CEO", status: "klaar",
    created_at: "2026-11-07T12:00:00Z", title: consent.title, result: "ARNET INTERNE GEDELEGEERDE BEVINDINGEN",
  }]);
  backend.businessReasoningPreview.mockResolvedValue(consent);
  backend.localReasoning.mockResolvedValue({});
  render(<Tasks />);
  const start = () => screen.getByRole("button", { name: "Bedrijfsonderzoek bekijken" });
  fireEvent.click(await screen.findByRole("button", { name: "Bedrijfsonderzoek bekijken" }));
  expect(await screen.findByText("compatibel · testmodel")).toBeTruthy();
  expect(screen.getByText("Bestemming: http://localhost:11434/v1")).toBeTruthy();
  expect(screen.getByText("voorraad=2 stuks")).toBeTruthy();
  expect(backend.localReasoning).not.toHaveBeenCalled();
  fireEvent.click(screen.getByRole("button", { name: "Annuleren" }));
  expect(backend.localReasoning).not.toHaveBeenCalled();
  fireEvent.click(start());
  fireEvent.click(await screen.findByRole("button", { name: "Eenmalig toestaan en starten" }));
  await waitFor(() => expect(backend.localReasoning).toHaveBeenCalledWith(7, consent));
  expect(backend.localReasoning).toHaveBeenCalledTimes(1);
});
