// Antwoord woord voor woord (B276): alleen weergave van al gecontroleerde tekst; nooit iets erbij.
import { afterEach, describe, expect, it } from "vitest";
import { act, cleanup, render, screen, waitFor } from "@testing-library/react";
import { nextShown, useTypewriter } from "./typewriter";

afterEach(() => cleanup());

function Probe({ text, start = 0 }: { text: string; start?: number }) {
  const t = useTypewriter(text, true, start);
  return <p data-testid="out" data-done={t.done ? "ja" : "nee"}>{t.text}</p>;
}

describe("Woord voor woord (B276)", () => {
  it("schuift steeds één heel woord op, en sneller bij een grote achterstand", () => {
    expect(nextShown("Hallo daar wereld", 0)).toBe(5);
    expect(nextShown("Hallo daar wereld", 5)).toBe(10);
    expect(nextShown("Hallo daar wereld", 17)).toBe(17);
    const long = Array.from({ length: 200 }, (_, i) => `w${i}`).join(" ");
    expect(long.slice(0, nextShown(long, 0)).split(" ").length).toBe(6);
  });

  it("toont nooit meer dan de tekst, schrijft verder als er tekst bij komt en eindigt met alles", async () => {
    const { rerender } = render(<Probe text="Eén twee drie." />);
    const out = screen.getByTestId("out");
    expect(out.textContent).toBe("");
    await act(() => new Promise((r) => setTimeout(r, 40)));
    expect(out.textContent).toBe("Eén");
    rerender(<Probe text="Eén twee drie. Vier vijf." />);
    await waitFor(() => expect(out.textContent).toBe("Eén twee drie. Vier vijf."));
    expect(out.dataset.done).toBe("ja");
  });

  it("gaat verder waar het meeschrijvende antwoord was", () => {
    render(<Probe text="Eén twee drie." start={8} />);
    expect(screen.getByTestId("out").textContent).toBe("Eén twee");
  });
});
