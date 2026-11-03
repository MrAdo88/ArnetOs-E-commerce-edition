import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, expect, it } from "vitest";
import { BrainAdviceReport, parseBrainAdviceReport } from "./BrainAdviceReport";

afterEach(cleanup);
const SOURCE = "ARNET INTERNE GEDELEGEERDE BEVINDINGEN\n[shopify] voorraad=2 stuks\n[finance] verschil=1499 cent";
const MARKER = "\n\nARNET LOCAL AI ADVIES (niet uitgevoerd):\n";
function report(warnings: string[] = []) {
  return SOURCE + MARKER + JSON.stringify({
    analysis: {
      vragen: [{ vraag: "Wat is de voorraad?", bewijs: "voorraad=2 stuks" }],
      antwoorden: [{ vraag: "Wat is de voorraad?", antwoord: "Twee stuks in voorraad.",
        bewijs: "voorraad=2 stuks", onzekerheid: "middel" }],
      advies: { hypothese: "Voorraad kan opraken", zekerheid: "laag",
        bewijs: ["verschil=1499 cent"], alternatieven: ["Vraag leverancier"],
        aanbevelingen: ["Controleer leverdatum"] },
      model_aanroepen: 2,
      status: "Conceptadvies",
    },
    quality: { beoordeling: "Bronnen gecontroleerd, menselijke controle blijft nodig",
      aantal_vragen: 1, aantal_antwoorden: 1, unieke_bewijsfragmenten: 2,
      onderbouwende_toolbronnen: 2, waarschuwingen: warnings },
    metrics: { elapsed_ms: 1200, input_tokens: 44, output_tokens: 15 },
  });
}
it("toont waarschuwingen, bronnen en lokale metingen als conceptadvies", () => {
  render(<BrainAdviceReport result={report(["Voorraadverschil: controle vereist"])} />);
  expect(screen.getByRole("region", { name: "Lokaal AI-conceptadvies" })).toBeTruthy();
  expect(screen.getByText(/Voorraad kan opraken/)).toBeTruthy();
  expect(screen.getByRole("alert").textContent).toContain("Voorraadverschil");
  expect(screen.getByText(/44 invoer/)).toBeTruthy();
});
it("claimt geen zekerheid of uitgevoerde bedrijfsacties zonder waarschuwingen", () => {
  render(<BrainAdviceReport result={report()} />);
  expect(screen.getByText(/menselijke controle blijft nodig/)).toBeTruthy();
  expect(screen.getByText(/geen bewezen juistheid/)).toBeTruthy();
  expect(screen.getByText(/niets uitgevoerd/)).toBeTruthy();
});
it("weigert vervalste broncijfers in opgeslagen advies", () => {
  const poisoned = report().replace("verschil=1499 cent", "verschil=9999 cent");
  expect(parseBrainAdviceReport(poisoned).kind).toBe("invalid");
  render(<BrainAdviceReport result={poisoned} />);
  expect(screen.getByRole("alert").textContent).toContain("niet veilig");
  expect(screen.queryByText("Controleer leverdatum")).toBeNull();
});
it("weigert beschadigde en te grote rapporten", () => {
  expect(parseBrainAdviceReport(SOURCE + MARKER + "{").kind).toBe("invalid");
  expect(parseBrainAdviceReport(SOURCE + MARKER + "x".repeat(51_000)).kind).toBe("invalid");
  expect(parseBrainAdviceReport(SOURCE).kind).toBe("plain");
});
it("html-achtige brontekst blijft niet-uitvoerbare tekst", () => {
  const injected = SOURCE + "\n<script>steal()</script>";
  const { container } = render(<BrainAdviceReport result={injected} />);
  expect(container.querySelector("script")).toBeNull();
  expect(container.textContent).toContain("<script>");
});
