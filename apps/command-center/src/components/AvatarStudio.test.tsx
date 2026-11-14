import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { AVATAR_PRESETS, getAvatarPreset } from "../lib/avatarCatalog";
import { customizedPreset, isCustomized, lookUniforms, NO_CUSTOM } from "../lib/avatarLooks";
import { createMockBackend } from "../lib/api";
import { AvatarStudio, STUDIO_COLORS } from "./AvatarStudio";
import type { AvatarCustom } from "../lib/types";

afterEach(cleanup);

describe("aanpas-studio (B109)", () => {
  it("zonder keuzes is het uiterlijk precies het personage; ongeldige waarden worden genegeerd", () => {
    for (const a of AVATAR_PRESETS) {
      expect(lookUniforms(a.id, { ...NO_CUSTOM })).toEqual(lookUniforms(a.id));
      expect(lookUniforms(a.id, null)).toEqual(lookUniforms(a.id));
    }
    expect(isCustomized({ ...NO_CUSTOM })).toBe(false);
    expect(isCustomized(null)).toBe(false);
    const bad = { ...NO_CUSTOM, skin: "rood", hair: "#12", outfit: 99, hair_variant: 2.5, glasses: NaN, hair_style: "mohawk" } as unknown as AvatarCustom;
    expect(lookUniforms("atlas", bad)).toEqual(lookUniforms("atlas"));
  });

  it("past kleuren, kapsel, kleding en accessoires toe", () => {
    const c: AvatarCustom = { ...NO_CUSTOM, skin: "#603e2c", hair: "#b93a2e", eye: "#5b7f4a", cloth: "#2f7d4f", hair_style: "curly", outfit: 1, glasses: 1, headphones: 1, beard: 2 };
    const u = lookUniforms("atlas", c)!;
    const base = lookUniforms("atlas")!;
    expect(u.skin).not.toEqual(base.skin);
    expect(u.style[0]).toBe(2); // krullen
    expect(u.style[1]).toBe(0); // ander kapsel begint bij vorm 1
    expect(u.style[2]).toBe(1); // hoodie
    expect(u.acc.slice(0, 2)).toEqual([1, 1]);
    expect(u.face[2]).toBe(2);
    expect(isCustomized(c)).toBe(true);
    const p = customizedPreset(getAvatarPreset("atlas")!, c);
    expect(p).toMatchObject({ skin: "#603e2c", hairStyle: "curly", glasses: true, clothing: "#2f7d4f" });
    // Bril uitzetten bij een personage dat er een heeft.
    expect(lookUniforms("ravi", { ...NO_CUSTOM, glasses: 0 })!.acc[0]).toBe(0);
  });

  it("bewaart pas na 'Bewaren', kan alles terugzetten en annuleren", () => {
    const save = vi.fn(), cancel = vi.fn();
    render(<AvatarStudio avatarId="maya" name="ARIA" onSave={save} onCancel={cancel} />);
    expect(screen.getByRole("dialog", { name: "Avatar van ARIA aanpassen" })).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Huid 2" }));
    fireEvent.click(screen.getByRole("button", { name: "Kapsel: Krullen" }));
    fireEvent.click(screen.getByRole("button", { name: "Kleding: Hoodie" }));
    fireEvent.click(screen.getByRole("button", { name: "Bril" }));
    expect(save).not.toHaveBeenCalled();
    fireEvent.click(screen.getByRole("button", { name: "Bewaren" }));
    expect(save).toHaveBeenCalledWith({ ...NO_CUSTOM, skin: STUDIO_COLORS.skin[1], hair_style: "curly", outfit: 1, glasses: 1 });
    // Alles terugzetten = niets aangepast = null (het personage zelf).
    fireEvent.click(screen.getByRole("button", { name: "Alles terugzetten" }));
    fireEvent.click(screen.getByRole("button", { name: "Bewaren" }));
    expect(save).toHaveBeenLastCalledWith(null);
    fireEvent.click(screen.getByRole("button", { name: "Annuleren" }));
    expect(cancel).toHaveBeenCalled();
  });

  it("de demo-backend bewaart de keuzes en weigert ongeldige (zelfde regels als de kern)", async () => {
    const backend = createMockBackend();
    const w = await backend.weergaveGet();
    const good: AvatarCustom = { ...NO_CUSTOM, skin: "#8a5136", outfit: 1 };
    await backend.weergaveSave({ ...w, avatar_custom: { aria: good } });
    expect((await backend.weergaveGet()).avatar_custom?.aria).toEqual(good);
    for (const bad of [{ ...NO_CUSTOM, skin: "rood" }, { ...NO_CUSTOM, outfit: 9 }, { ...NO_CUSTOM, hair_style: "mohawk" }] as AvatarCustom[]) {
      await expect(backend.weergaveSave({ ...w, avatar_custom: { aria: bad } })).rejects.toMatch(/aanpas-studio/);
    }
    await expect(backend.weergaveSave({ ...w, avatar_custom: { "../x": good } })).rejects.toMatch(/aanpas-studio/);
  });
});
