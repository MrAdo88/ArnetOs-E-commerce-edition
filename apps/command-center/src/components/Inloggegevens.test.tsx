import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { createMockBackend } from "../lib/mock";
import { InloggegevensCard } from "./Inloggegevens";

afterEach(cleanup);

let backend: ReturnType<typeof createMockBackend>;
vi.mock("../App", () => ({ useApp: () => ({ backend }) }));

describe("Inloggegevens (B545): ARIA logt zelf in", () => {
  it("slaat een login op zonder het wachtwoord terug te tonen, en kan wijzigen en verwijderen", async () => {
    backend = createMockBackend();
    const opslaan = vi.spyOn(backend, "inlogOpslaan");
    render(<InloggegevensCard />);
    fireEvent.change(screen.getByLabelText("Naam"), { target: { value: "Shopify" } });
    fireEvent.change(screen.getByLabelText(/Herkenningswoorden/), { target: { value: "shopify" } });
    fireEvent.change(screen.getByLabelText("Gebruikersnaam of e-mailadres"), { target: { value: "founder@voorbeeld.nl" } });
    fireEvent.change(screen.getByLabelText(/^Wachtwoord/), { target: { value: "Geheim 123!" } });
    fireEvent.change(screen.getByLabelText(/Authenticatorsleutel/), { target: { value: "JBSW Y3DP EHPK 3PXP" } });
    fireEvent.click(screen.getByRole("button", { name: "Login opslaan" }));
    await screen.findByText(/ARIA logt hier voortaan zelf mee in/);
    expect(opslaan).toHaveBeenCalledWith(expect.objectContaining({ naam: "Shopify", wachtwoord: "Geheim 123!", code: "JBSW Y3DP EHPK 3PXP" }));
    const lijst = screen.getByRole("list", { name: "Opgeslagen logins" });
    expect(lijst.textContent).toContain("founder@voorbeeld.nl");
    expect(lijst.textContent).toContain("met authenticatorcode");
    expect(document.body.textContent).not.toContain("Geheim 123!");
    // Wijzigen: het wachtwoord blijft leeg (= ongewijzigd).
    fireEvent.click(screen.getByRole("button", { name: "Wijzigen" }));
    expect((screen.getByLabelText(/^Wachtwoord/) as HTMLInputElement).value).toBe("");
    fireEvent.click(screen.getByRole("button", { name: "Wijziging opslaan" }));
    await waitFor(() => expect(opslaan).toHaveBeenLastCalledWith(expect.objectContaining({ id: "shopify", wachtwoord: undefined })));
    fireEvent.click(await screen.findByRole("button", { name: "Login Shopify verwijderen" }));
    await waitFor(() => expect(screen.queryByRole("list", { name: "Opgeslagen logins" })).toBeNull());
  });

  it("een nieuwe login zonder wachtwoord wordt niet opgeslagen", async () => {
    backend = createMockBackend();
    render(<InloggegevensCard />);
    fireEvent.change(screen.getByLabelText("Naam"), { target: { value: "Bol" } });
    fireEvent.change(screen.getByLabelText(/Herkenningswoorden/), { target: { value: "bol.com" } });
    fireEvent.change(screen.getByLabelText("Gebruikersnaam of e-mailadres"), { target: { value: "x@y.nl" } });
    fireEvent.click(screen.getByRole("button", { name: "Login opslaan" }));
    await screen.findByText("Vul het wachtwoord in");
  });
});
