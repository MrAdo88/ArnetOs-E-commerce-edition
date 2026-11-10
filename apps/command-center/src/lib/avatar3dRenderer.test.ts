import { describe, expect, it, vi } from "vitest";
import { AVATAR_PRESETS } from "./avatarCatalog";
import { buildAvatarMeshes } from "./avatar3dScene";
import { createAvatarRenderer } from "./avatar3dRenderer";

function fakeWebGL() {
  const uniforms: Record<string, number[][]> = {};
  const gl = new Proxy({
    VERTEX_SHADER: 1, FRAGMENT_SHADER: 2, COMPILE_STATUS: 3, LINK_STATUS: 4,
    ARRAY_BUFFER: 5, ELEMENT_ARRAY_BUFFER: 6, STATIC_DRAW: 7, FLOAT: 8,
    DEPTH_TEST: 9, LEQUAL: 10, TRIANGLES: 11, UNSIGNED_SHORT: 12,
    COLOR_BUFFER_BIT: 16, DEPTH_BUFFER_BIT: 32,
    createShader: () => ({}), createProgram: () => ({}), createBuffer: () => ({}),
    getShaderParameter: () => true, getProgramParameter: () => true,
    getUniformLocation: (_: unknown, name: string) => name,
    uniform2f: (name: string, a: number, b: number) => { (uniforms[name] ??= []).push([a, b]); },
    uniform3fv: (name: string, value: number[]) => { (uniforms[name] ??= []).push([...value]); },
    isContextLost: () => false,
  }, { get(target, key) { return (target as Record<PropertyKey, unknown>)[key] ?? (() => {}); } });
  const canvas = { getContext: vi.fn(() => gl), width: 0, height: 0 } as unknown as HTMLCanvasElement;
  return { canvas, uniforms };
}

describe("WebGL2 rig renderer regression", () => {
  const meshes = () => buildAvatarMeshes(AVATAR_PRESETS[0]);

  it("falls back when WebGL2 is unavailable", () => {
    const canvas = { getContext: () => null } as unknown as HTMLCanvasElement;
    expect(createAvatarRenderer(canvas, meshes(), 128)).toBeNull();
  });

  it("keeps the torso fixed while rotating head meshes about their rig pivot", () => {
    const { canvas, uniforms } = fakeWebGL();
    const source = meshes();
    const renderer = createAvatarRenderer(canvas, source, 128);
    expect(renderer).not.toBeNull();
    renderer!.render("bezig", 1, true);
    const centers = uniforms.center;
    const rotations = uniforms.yawCS;
    expect(centers).toHaveLength(source.length);
    expect(rotations).toHaveLength(source.length);
    const torso = source.findIndex(m => m.part === "torso");
    expect(centers[torso]).toEqual(source[torso].center);
    expect(rotations[torso]).toEqual([1, 0]);
    expect(source.some((m, i) => m.head && Math.abs(rotations[i][1]) > 0)).toBe(true);
    renderer!.dispose();
  });

  it("keeps GPU transforms finite for invalid animation timestamps", () => {
    const { canvas, uniforms } = fakeWebGL();
    const renderer = createAvatarRenderer(canvas, meshes(), 128)!;
    for (const elapsed of [NaN, Infinity, -Infinity]) {
      renderer.render("bezig", elapsed, true);
    }
    expect(uniforms.center.flat().every(Number.isFinite)).toBe(true);
    expect(uniforms.yawCS.flat().every(Number.isFinite)).toBe(true);
    renderer.dispose();
  });

  it("clamps head rotation consistently for extreme elapsed times", () => {
    const { canvas, uniforms } = fakeWebGL();
    const renderer = createAvatarRenderer(canvas, meshes(), 128)!;
    renderer.render("bezig", 1e12, true);
    for (const [c, s] of uniforms.yawCS) {
      expect(Number.isFinite(c) && Number.isFinite(s)).toBe(true);
      expect(Math.abs(s)).toBeLessThanOrEqual(Math.sin(0.35) + 1e-10);
      expect(c).toBeGreaterThanOrEqual(Math.cos(0.35) - 1e-10);
    }
    renderer.dispose();
  });

  it("uses neutral transforms when animation is disabled", () => {
    const { canvas, uniforms } = fakeWebGL();
    const source = meshes();
    const renderer = createAvatarRenderer(canvas, source, 128)!;
    renderer.render("bezig", 1, false);
    expect(uniforms.yawCS.every(([c, s]) => c === 1 && s === 0)).toBe(true);
    source.forEach((mesh, i) => mesh.center.forEach((v, k) => expect(uniforms.center[i][k]).toBeCloseTo(v, 10)));
    renderer.dispose();
  });
});
