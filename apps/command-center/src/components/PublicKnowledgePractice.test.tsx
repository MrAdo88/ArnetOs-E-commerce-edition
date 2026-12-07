import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { createMockBackend } from "../lib/mock";
import { PublicKnowledgePractice } from "./PublicKnowledgePractice";

afterEach(cleanup);

describe("ARNET Brain V65 offline kennisoefeningen", () => {
  it("oefent drie rekenvragen met feedback en score, zonder AI of opslag", async () => {
    const backend = createMockBackend();
    const practice = vi.spyOn(backend, "brainPractice");
    const answer = vi.spyOn(backend, "brainAnswer");
    const search = vi.spyOn(backend, "brainSearch");
    render(<PublicKnowledgePractice backend={backend} language="nl" />);
    await screen.findByRole("button", { name: "Start oefenen" });
    fireEvent.change(screen.getByLabelText("Oefencategorie"), { target: { value: "rekenen" } });
    await screen.findByText("3 vragen beschikbaar");
    fireEvent.click(screen.getByRole("button", { name: "Start oefenen" }));
    expect(screen.getByText("Welke cijfers gebruikt het binaire stelsel?")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Antwoord 1: 0 en 1" }));
    expect(screen.getByRole("status").textContent).toContain("Goed gedaan!");
    expect(screen.getByText(/Het binaire stelsel gebruikt alleen 0 en 1/)).toBeTruthy();
    expect(screen.getByText(/Voortgang: 1\/3/)).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Volgende vraag" }));
    expect(screen.getByText("Wat betekent 1 procent?")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Antwoord 2: Eén honderdste" }));
    fireEvent.click(screen.getByRole("button", { name: "Volgende vraag" }));
    expect(screen.getByText("Hoe heet het getal boven de breukstreep?")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Antwoord 3: De teller" }));
    fireEvent.click(screen.getByRole("button", { name: "Bekijk resultaat" }));
    expect(screen.getByRole("status").textContent).toContain("Je score: 3 van 3 (100%)");
    fireEvent.click(screen.getByRole("button", { name: "Opnieuw oefenen" }));
    expect(screen.getByText("Welke cijfers gebruikt het binaire stelsel?")).toBeTruthy();
    expect(screen.getByText(/Voortgang: 0\/3/)).toBeTruthy();
    expect(practice).toHaveBeenCalledWith("nl", "rekenen");
    expect(answer).not.toHaveBeenCalled();
    expect(search).not.toHaveBeenCalled();
  });

  it("legt een fout antwoord uit en laat geen extra score toe door dubbel klikken", async () => {
    const backend = createMockBackend();
    render(<PublicKnowledgePractice backend={backend} language="nl" />);
    await screen.findByRole("button", { name: "Start oefenen" });
    fireEvent.change(screen.getByLabelText("Oefencategorie"), { target: { value: "rekenen" } });
    await screen.findByText("3 vragen beschikbaar");
    fireEvent.click(screen.getByRole("button", { name: "Start oefenen" }));
    fireEvent.click(screen.getByRole("button", { name: "Antwoord 2: 1 tot en met 9" }));
    expect(screen.getByRole("status").textContent).toContain("Niet helemaal. Juiste antwoord: 0 en 1");
    expect((screen.getByRole("button", { name: "Antwoord 1: 0 en 1" }) as HTMLButtonElement).disabled).toBe(true);
    fireEvent.click(screen.getByRole("button", { name: "Volgende vraag" }));
    expect(screen.getByText(/Goed: 0/)).toBeTruthy();
    expect(screen.getByText(/Voortgang: 1\/3/)).toBeTruthy();
  });

  it("werkt in het Engels en reset de oefening bij taalwissel", async () => {
    const backend = createMockBackend();
    const { rerender } = render(<PublicKnowledgePractice backend={backend} language="en" />);
    await screen.findByRole("button", { name: "Start practice" });
    expect(screen.getByText("15 questions available")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Start practice" }));
    expect(screen.getByText("Which digits are used in the binary system?")).toBeTruthy();
    rerender(<PublicKnowledgePractice backend={backend} language="nl" />);
    await screen.findByRole("button", { name: "Start oefenen" });
    expect(screen.queryByText("Which digits are used in the binary system?")).toBeNull();
    expect(screen.getByText("15 vragen beschikbaar")).toBeTruthy();
  });
});
