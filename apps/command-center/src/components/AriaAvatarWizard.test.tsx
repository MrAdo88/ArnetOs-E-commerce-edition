import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { App } from "../App";
import { createMockBackend } from "../lib/api";
import { AVATAR_PRESETS } from "../lib/avatarCatalog";
import { avatarsFor, avatarTier, editionAvatarProblems, editionAvatars, EDITION_AVATARS, PREMIUM_ITEMS } from "../lib/avatarEditions";

afterEach(cleanup);

describe("avatars per editie en wizard (B110)", () => {
  it("elke editie heeft een bestaande man en vrouw; streamers krijgen Malik en Nia", () => {
    expect(editionAvatarProblems()).toEqual([]);
    expect(editionAvatars("creators")).toEqual({ man: "malik", vrouw: "nia" });
    expect(editionAvatars("onbekend")).toEqual(editionAvatars(null));
    for (const id of ["e-commerce", "business", "creators", "marketing", "developer", "design", "education", "media", "hybrid"]) expect(EDITION_AVATARS[id], id).toBeTruthy();
    const women = avatarsFor("creators", "vrouw");
    expect(women).toHaveLength(13);
    expect(women[0].id).toBe("nia");
    expect(new Set(women.map((a) => a.id)).size).toBe(13);
    expect(avatarsFor("business", "man")[0].id).toBe("atlas");
  });

  it("de indeling gratis/premium staat centraal en sluit nu niets af", () => {
    expect(PREMIUM_ITEMS).toEqual([]);
    for (const a of AVATAR_PRESETS) expect(avatarTier(a.id)).toBe("gratis");
    expect(avatarTier("studio:kleding")).toBe("gratis");
  });

  it("nieuwe gebruiker kiest in de welkomstwizard een avatar; de aanbevolen avatar van de editie staat voorop", async () => {
    const backend = createMockBackend("creators", { newUser: true });
    render(<App backend={backend} />);
    const wizard = await screen.findByRole("region", { name: /Avatar van ARIA kiezen/ });
    expect((await backend.weergaveGet()).aria_avatar ?? "").toBe("");
    // Vrouw staat voor; de eerste kaart is Nia (streamers).
    const cards = within(wizard).getAllByRole("button", { name: /^Kies / });
    expect(cards).toHaveLength(13);
    expect(cards[0].getAttribute("aria-label")).toBe("Kies Nia");
    fireEvent.click(within(wizard).getByRole("button", { name: "Man" }));
    expect(within(wizard).getAllByRole("button", { name: /^Kies / })[0].getAttribute("aria-label")).toBe("Kies Malik");
    fireEvent.click(within(wizard).getByRole("button", { name: "Kies Malik" }));
    await waitFor(async () => expect((await backend.weergaveGet()).aria_avatar).toBe("malik"));
    expect(await within(wizard).findByRole("button", { name: "Uiterlijk aanpassen" })).toBeTruthy();
    // Terug naar het vaste portret kan ook.
    fireEvent.click(within(wizard).getByRole("button", { name: "Toch het vaste portret" }));
    await waitFor(async () => expect((await backend.weergaveGet()).aria_avatar).toBe(""));
  });
});
