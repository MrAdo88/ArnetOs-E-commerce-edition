// Stem-visualizer (B263): beweegt alleen op echt geluid, gespiegeld, kleur per toestand.
import { describe, expect, it } from "vitest";
import { render, screen } from "@testing-library/react";
import { VoiceVisualizer, waveHeights } from "./VoiceVisualizer";

describe("VoiceVisualizer (B263)", () => {
  it("geen geluid = helemaal stil (ook bij NaN of negatief); geluid = midden hoger dan de buitenkant", () => {
    expect(waveHeights([0, 0, 0]).every((h) => h === 0)).toBe(true);
    expect(waveHeights([NaN, -1, 0]).every((h) => h === 0)).toBe(true);
    const h = waveHeights([0.8, 0.5, 0.3]);
    expect(h[0]).toBeGreaterThan(h[h.length - 1]);
    expect(h.every((x) => x >= 0 && x <= 1)).toBe(true);
    // Vast (geen toeval): dezelfde invoer geeft dezelfde golf.
    expect(waveHeights([0.8, 0.5, 0.3])).toEqual(h);
  });

  it("toont de toestand met kleur en een eerlijk label", () => {
    const { rerender } = render(<VoiceVisualizer levels={[0, 0, 0]} state="stil" label="Stemweergave: stil" />);
    const el = screen.getByRole("img", { name: "Stemweergave: stil" });
    expect(el.className).toMatch(/idle/);
    expect(el.className).toMatch(/quiet/);
    rerender(<VoiceVisualizer levels={[0.6, 0.6, 0.6]} state="spreekt" label="Stemweergave: spreekt" />);
    const speaking = screen.getByRole("img", { name: "Stemweergave: spreekt" });
    expect(speaking.className).toMatch(/speak/);
    expect(speaking.className).not.toMatch(/quiet/);
  });
});
