import { afterEach, describe, expect, it } from "vitest";
import { cleanup, render, screen, waitFor, within } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend } from "../lib/api";
import { ariaActivity, mouthLevel } from "./AriaAvatar";

afterEach(cleanup);

describe("avatar van ARIA (B108)", () => {
  it("volgt de echte stemtoestand en beweegt de mond alleen tijdens voorlezen", () => {
    expect(ariaActivity("luistert")).toBe("luistert");
    expect(ariaActivity("verwerkt")).toBe("denkt");
    expect(ariaActivity("spreekt")).toBe("spreekt");
    expect(ariaActivity("stil")).toBe("rust");
    expect(ariaActivity("niet_ingesteld")).toBe("rust");
    expect(ariaActivity("geen_microfoon")).toBe("fout");
    expect(mouthLevel("spreekt", [0.2, 0.7, 0.1])).toBe(0.7);
    expect(mouthLevel("spreekt", [NaN, Infinity, -1])).toBe(0);
    expect(mouthLevel("spreekt", [0, 0, 0])).toBe(0);
    // Microfoongeluid (luisteren) beweegt de mond van de avatar nooit.
    expect(mouthLevel("luistert", [0.9, 0.9, 0.9])).toBeNull();
    expect(mouthLevel("stil", [0.9, 0.9, 0.9])).toBeNull();
  });

  it("een bewaarde avatar verschijnt bij de stem; standaard het vaste portret; een ongeldige waarde wordt geweigerd", async () => {
    const backend = createMockBackend();
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const rail = screen.getByRole("complementary", { name: "Agents, stem en gesprek" });
    expect(rail.querySelector(".aria-avatar")).toBeNull(); // standaard: het vaste portret
    await backend.weergaveSave({ ...(await backend.weergaveGet()), aria_avatar: "../x" }).then(
      () => { throw new Error("ongeldige avatar bewaard"); },
      (e) => expect(String(e)).toMatch(/Onbekende avatar/),
    );
    cleanup();
    await backend.weergaveSave({ ...(await backend.weergaveGet()), aria_avatar: "maya" });
    render(<App backend={backend} />);
    await screen.findByText("Systeemstatus");
    const rail2 = screen.getByRole("complementary", { name: "Agents, stem en gesprek" });
    await waitFor(() => expect(rail2.querySelector(".aria-avatar")).not.toBeNull());
    expect(rail2.querySelector(".aria-avatar")!.getAttribute("data-activity")).toBe("rust");
    expect(within(rail2).getByRole("img", { name: /Maya/ })).toBeTruthy();
  });
});
