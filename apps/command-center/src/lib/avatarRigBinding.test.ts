import { describe, it, expect } from "vitest";
import { AVATAR_PRESETS } from "./avatarCatalog";
import { buildAvatarMeshes } from "./avatar3dScene";
import { makeBustRig, restWorldPositions } from "./avatarRig";
import { bindBustMeshes, posedBustMeshes } from "./avatarRigBinding";

describe("3C rig binding", () => {
  const sample = () => {
    const avatar = AVATAR_PRESETS[0];
    return bindBustMeshes(avatar.id, buildAvatarMeshes(avatar));
  };

  it("binds all 26 models with finite offsets and preserves the original bind centers", () => {
    expect(AVATAR_PRESETS).toHaveLength(26);
    for (const avatar of AVATAR_PRESETS) {
      const source = buildAvatarMeshes(avatar);
      const parts = bindBustMeshes(avatar.id, source);
      const joints = restWorldPositions(makeBustRig(avatar.id));
      expect(parts).toHaveLength(source.length);
      expect(parts.every((p) => p.jointIndex >= 0 && p.jointIndex < joints.length && p.bindOffset.every(Number.isFinite))).toBe(true);
      expect(parts.find((p) => p.part === "mouth")?.jointIndex).toBe(4);
      for (let i = 0; i < parts.length; i++) {
        const p = parts[i], j = joints[p.jointIndex];
        for (let k = 0; k < 3; k++) expect(j[k] + p.bindOffset[k]).toBeCloseTo(source[i].center[k], 10);
      }
    }
  });

  it("keeps torso fixed and rotates the head around the actual rig head joint", () => {
    const parts = sample(), angle = .25, bob = .03;
    const posed = posedBustMeshes(parts, angle, bob);
    const pivot = restWorldPositions(makeBustRig("test"))[3];
    const face = parts.find(p => p.part === "face")!;
    const rotated = posed.find(p => p.part === "face")!;
    const dx = face.center[0] - pivot[0], dz = face.center[2] - pivot[2];
    expect(rotated.center[0]).toBeCloseTo(pivot[0] + Math.cos(angle) * dx + Math.sin(angle) * dz);
    expect(rotated.center[1]).toBeCloseTo(face.center[1] + bob);
    expect(rotated.center[2]).toBeCloseTo(pivot[2] - Math.sin(angle) * dx + Math.cos(angle) * dz);
    for (const p of parts.filter(p => p.jointIndex !== 3 && p.jointIndex !== 4)) {
      expect(posed.find(m => m.part === p.part)?.center).toEqual(p.center);
    }
  });

  it.each([NaN, Infinity, -Infinity])("defaults invalid yaw %s to neutral", yaw => {
    const parts = sample();
    const posed = posedBustMeshes(parts, yaw, 0);
    posed.forEach((p, i) => p.center.forEach((v, k) => expect(v).toBeCloseTo(parts[i].center[k], 10)));
  });

  it.each([NaN, Infinity, -Infinity])("defaults invalid bob %s to neutral", bob => {
    const parts = sample();
    const posed = posedBustMeshes(parts, 0, bob);
    posed.forEach((p, i) => p.center.forEach((v, k) => expect(v).toBeCloseTo(parts[i].center[k], 10)));
  });

  it("clamps extreme finite yaw and bob in both directions", () => {
    const parts = sample();
    for (const [yaw, bob, limitYaw, limitBob] of [
      [1e12, 1e12, .35, .06], [-1e12, -1e12, -.35, -.06],
    ]) {
      const extreme = posedBustMeshes(parts, yaw, bob);
      const bounded = posedBustMeshes(parts, limitYaw, limitBob);
      extreme.forEach((p, i) => p.center.forEach((v, k) => expect(v).toBeCloseTo(bounded[i].center[k], 10)));
    }
  });

  it("is deterministic and never mutates the input binding", () => {
    const parts = sample(), snapshot = JSON.stringify(parts);
    expect(posedBustMeshes(parts, .1, .02)).toEqual(posedBustMeshes(parts, .1, .02));
    expect(JSON.stringify(parts)).toBe(snapshot);
  });
});
