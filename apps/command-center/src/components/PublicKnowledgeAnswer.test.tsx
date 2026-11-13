import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { createMockBackend } from "../lib/mock";
import { PublicKnowledgeAnswer } from "./PublicKnowledgeAnswer";

afterEach(cleanup);

describe("ARNET Brain V64 offline vraag en antwoord", () => {
  it("toont een bestaand bronfragment met herkomst, zonder AI-aanroep", async () => {
    const backend = createMockBackend();
    const qna = vi.spyOn(backend, "brainAnswer");
    const library = vi.spyOn(backend, "brainSearch");
    render(<PublicKnowledgeAnswer backend={backend} language="nl" />);
    fireEvent.change(screen.getByRole("textbox", { name: "Vraag aan ARNET Brain" }), {
      target: { value: "Wat is fotosynthese?" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Toon kennisfragment" }));
    expect((await screen.findByRole("status")).textContent).toContain("Planten gebruiken lichtenergie");
    expect(screen.getByText(/geen door AI gegenereerd antwoord/)).toBeTruthy();
    expect(screen.getByText(/Bron: meegeleverde ARNET-basiskennis/)).toBeTruthy();
    expect(qna).toHaveBeenCalledWith("Wat is fotosynthese?", "nl");
    expect(library).not.toHaveBeenCalled();
  });

  it("meldt zonder te hallucineren dat er geen passend kennisitem is", async () => {
    const backend = createMockBackend();
    render(<PublicKnowledgeAnswer backend={backend} language="en" />);
    fireEvent.change(screen.getByRole("textbox", { name: "Vraag aan ARNET Brain" }), {
      target: { value: "Does Mars have purple oceans?" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Show knowledge excerpt" }));
    const status = await screen.findByRole("status");
    expect(status.textContent).toContain("No answer was invented.");
    expect(status.textContent).not.toContain("Planten");
  });

  it("weigert lege invoer en toont geen verouderd antwoord na wijziging", async () => {
    const backend = createMockBackend();
    render(<PublicKnowledgeAnswer backend={backend} language="nl" />);
    fireEvent.click(screen.getByRole("button", { name: "Toon kennisfragment" }));
    expect(screen.getByRole("alert").textContent).toContain("Typ eerst een vraag");
    const input = screen.getByRole("textbox", { name: "Vraag aan ARNET Brain" });
    fireEvent.change(input, { target: { value: "Wat is een procent?" } });
    fireEvent.click(screen.getByRole("button", { name: "Toon kennisfragment" }));
    const status = await screen.findByRole("status");
    expect(status.textContent).toContain("Procent");
    fireEvent.change(input, { target: { value: "Onbekende vraag" } });
    expect(screen.queryByRole("status")).toBeNull();
  });
});
