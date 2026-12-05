// B417: ARIA toont foto's in de chat (bijv. van een product dat ze aanraadt), via ARNET opgehaald.
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { backend } from "../lib/api";
import { imagesIn } from "./ChatPhoto";
import { RichText } from "./ReportCard";

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
});

const ANTWOORD = [
  "De goedkoopste goede laptop is nu de Lenovo IdeaPad 3 [1].",
  "",
  "### Lenovo IdeaPad 3 — €399 bij Winkel",
  "![Lenovo IdeaPad 3](https://cdn.winkel.nl/p/ideapad-3.jpg) ![IdeaPad 3 van opzij](https://cdn.winkel.nl/p/zij.jpg)",
  "Bekijk hem op https://www.winkel.nl/ideapad",
  "",
  "- Acer Aspire 3 ![Acer Aspire 3](https://cdn.shop.nl/acer.jpg) voor €429",
].join("\n");

describe("Foto's in ARIA's antwoord (B417)", () => {
  it("toont productfoto's als galerij en midden in een opsomming, opgehaald via ARNET (data-adres)", async () => {
    const image = vi.spyOn(backend, "ariaImage").mockImplementation(async (url) => (url.includes("zij.jpg") ? null : `data:image/jpeg;base64,${btoa(url)}`));
    const open = vi.spyOn(backend, "browserOpen").mockResolvedValue(undefined as never);
    render(<RichText text={ANTWOORD} />);

    const main = await screen.findByRole("img", { name: "Lenovo IdeaPad 3" });
    expect(main.getAttribute("src")).toMatch(/^data:image\/jpeg;base64,/);
    expect(main.closest(".chat-photos")).toBeTruthy();
    // Kon ARNET de foto niet ophalen: een kaartje met de omschrijving, klikbaar.
    const missing = await screen.findByRole("button", { name: /IdeaPad 3 van opzij/ });
    expect(missing.className).toContain("missing");
    // Foto midden in een opsomming.
    expect(await screen.findByRole("img", { name: "Acer Aspire 3" })).toBeTruthy();
    expect(screen.getByText(/voor €429/)).toBeTruthy();
    // Geen losse "!" of link-tekst van de markdown.
    expect(screen.queryByText(/!\[/)).toBeNull();

    expect(image).toHaveBeenCalledWith("https://cdn.winkel.nl/p/ideapad-3.jpg");
    fireEvent.click(main);
    await waitFor(() => expect(open).toHaveBeenCalledWith("https://cdn.winkel.nl/p/ideapad-3.jpg", false, "standaard"));
  });

  it("herkent alleen http(s)-afbeeldingen", () => {
    expect(imagesIn("![a](https://x.nl/a.jpg) ![b](javascript:alert(1)) ![c](data:image/png;base64,AA)")).toEqual([{ alt: "a", url: "https://x.nl/a.jpg" }]);
  });
});
