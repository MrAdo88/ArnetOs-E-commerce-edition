import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { AVATAR_PRESETS, getAvatarPreset } from "../lib/avatarCatalog";
import { AvatarPicker } from "./AvatarPicker";

afterEach(cleanup);

describe("ARNET Avatar Collection fase 2", () => {
  it("heeft exact 13 mannelijke en 13 vrouwelijke presets met unieke ID's", () => {
    expect(AVATAR_PRESETS).toHaveLength(26);
    expect(AVATAR_PRESETS.filter((a) => a.gender === "man")).toHaveLength(13);
    expect(AVATAR_PRESETS.filter((a) => a.gender === "vrouw")).toHaveLength(13);
    expect(new Set(AVATAR_PRESETS.map((a) => a.id)).size).toBe(26);
    expect(getAvatarPreset("bestaat-niet")).toBeUndefined();
  });

  it("toont 26 previews en bevestigt de gekozen avatar pas na opslaan", () => {
    const choose = vi.fn();
    render(<AvatarPicker value="" onChoose={choose} onCancel={vi.fn()} />);
    expect(screen.getAllByRole("button", { name: /^Selecteer / })).toHaveLength(26);
    fireEvent.click(screen.getByRole("button", { name: "Selecteer Malik" }));
    expect(choose).not.toHaveBeenCalled();
    fireEvent.click(screen.getByRole("button", { name: "Keuze bewaren" }));
    expect(choose).toHaveBeenCalledWith("malik");
  });

  it("filtert op man/vrouw en kan terug naar het standaardportret", () => {
    const choose = vi.fn();
    render(<AvatarPicker value="atlas" onChoose={choose} onCancel={vi.fn()} />);
    fireEvent.click(screen.getByRole("button", { name: "Vrouwelijk" }));
    expect(screen.getAllByRole("button", { name: /^Selecteer / })).toHaveLength(13);
    fireEvent.click(screen.getByRole("button", { name: "Standaardportret" }));
    fireEvent.click(screen.getByRole("button", { name: "Keuze bewaren" }));
    expect(choose).toHaveBeenCalledWith("");
  });
});
