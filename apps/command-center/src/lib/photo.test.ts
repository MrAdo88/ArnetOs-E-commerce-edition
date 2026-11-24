// Foto's naar de AI (B276): altijd een verkleinde PNG.
import { describe, expect, it } from "vitest";
import { fitSize, isPhoto, PHOTO_MAX_SIDE } from "./photo";

describe("Foto's (B276)", () => {
  it("herkent foto's op type of extensie", () => {
    expect(isPhoto(new File(["x"], "a.jpg", { type: "image/jpeg" }))).toBe(true);
    expect(isPhoto(new File(["x"], "scan.HEIC"))).toBe(true);
    expect(isPhoto(new File(["x"], "offerte.pdf", { type: "application/pdf" }))).toBe(false);
  });
  it("verkleint met dezelfde verhouding en maakt nooit groter", () => {
    expect(fitSize(4000, 3000)).toEqual({ w: PHOTO_MAX_SIDE, h: 1176 });
    expect(fitSize(800, 600)).toEqual({ w: 800, h: 600 });
    expect(fitSize(1000, 5000, 500)).toEqual({ w: 100, h: 500 });
  });
});
