import { afterEach, describe, expect, it } from "vitest";
import { cleanup, render, screen } from "@testing-library/react";
import { VoiceOrb } from "./VoiceOrb";

afterEach(cleanup);

describe("Concept B voice orb DOM integration", () => {
  it("renders an accessible visualizer with 64 radial audio segments", () => {
    const { container } = render(
      <VoiceOrb levels={[0.4, 0.8, 0.2]} mode="listening" label="Stemweergave: Luistert" />,
    );
    const orb = screen.getByRole("img", { name: "Stemweergave: Luistert" });
    expect(orb.getAttribute("data-audio-active")).toBe("true");
    expect(orb.classList.contains("voice-orb--listening")).toBe(true);
    expect(container.querySelectorAll(".voice-orb-art line")).toHaveLength(64);
    expect(container.querySelector(".voice-orb-halo")?.getAttribute("d")).toContain(" C ");
  });

  it("drops stale audio immediately without removing the orb or controls", () => {
    const { rerender } = render(<VoiceOrb levels={[0.9, 0.7, 0.5]} label="Live" mode="speaking" />);
    expect(screen.getByRole("img", { name: "Live" }).getAttribute("data-audio-active")).toBe("true");
    rerender(<VoiceOrb levels={[0.9, 0.7, 0.5]} label="Live" mode="idle" signalActive={false} />);
    const orb = screen.getByRole("img", { name: "Live" });
    expect(orb.getAttribute("data-audio-active")).toBe("false");
    expect(orb.classList.contains("voice-orb--idle")).toBe(true);
  });

  it("generates different SVG gradient IDs for simultaneous voice orbs", () => {
    const { container } = render(
      <>
        <VoiceOrb levels={[0, 0, 0]} label="Eerste" />
        <VoiceOrb levels={[0, 0, 0]} label="Tweede" />
      </>,
    );
    const ids = [...container.querySelectorAll("linearGradient, radialGradient")]
      .map((element) => element.id);
    expect(ids).toHaveLength(6);
    expect(new Set(ids).size).toBe(6);
  });
});
