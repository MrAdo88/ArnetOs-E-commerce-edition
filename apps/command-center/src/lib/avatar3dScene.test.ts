import { describe, expect, it } from "vitest";
import { AVATAR_PRESETS } from "./avatarCatalog";
import { buildAvatarMeshes, meshesForAvatar, poseAt } from "./avatar3dScene";
import { makeProjection } from "./avatar3dRenderer";

describe("ARNET 3D-avatararchitectuur fase 3", () => {
  it("genereert geometrie voor alle 26 presets zonder externe 3D-assets", () => {
    expect(AVATAR_PRESETS).toHaveLength(26);
    for (const avatar of AVATAR_PRESETS) {
      const meshes = buildAvatarMeshes(avatar);
      expect(meshes.length).toBeGreaterThan(15);
      expect(meshes.some((m) => m.part === "face")).toBe(true);
      expect(meshes.some((m) => m.part === "torso")).toBe(true);
      expect(meshes.some((m) => m.part === "mouth")).toBe(true);
      expect(meshes.some((m) => m.head)).toBe(true);
      expect(meshes.some((m) => !m.head)).toBe(true);
      expect(meshes.every((m) => m.center.every(Number.isFinite) && m.size.every((v) => Number.isFinite(v) && v > 0))).toBe(true);
      expect(meshes.every((m) => /^#[a-fA-F0-9]{6}$/.test(m.color))).toBe(true);
    }
    expect(meshesForAvatar("unknown")).toEqual([]);
  });
  it("respecteert systeeminstelling minder beweging en niet-actieve status", () => {
    expect(poseAt("bezig", 1, false)).toEqual({ yaw: 0, bob: 0 });
    expect(poseAt("gepauzeerd", 1, true)).toEqual({ yaw: 0, bob: 0 });
    expect(poseAt("fout", 1, true)).toEqual({ yaw: 0, bob: 0 });
    expect(poseAt("bezig", 1, true).yaw).not.toBe(0);
  });
  it("maakt geldige perspectiefmatrix voor echte 3D-diepte", () => {
    const m = makeProjection(1);
    expect(m).toHaveLength(16);
    expect(m[0]).toBeGreaterThan(0);
    expect(m[5]).toBeGreaterThan(0);
    expect(m[11]).toBe(-1);
    expect(m.every(Number.isFinite)).toBe(true);
  });
});
