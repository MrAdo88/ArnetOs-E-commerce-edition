import { describe, expect, it } from "vitest";
import * as THREE from "three";
import { REST_POSE } from "../avatarAnimator";
import { acquireModel, disposeObject, loadedModelCount, parseGlb, releaseModel } from "./assets";
import { createAnimatedModel } from "./animatedModel";
import { detectGpu, resetGpuCapability, type GpuCapability } from "./capability";
import { higher, lower, PROFILES, resolveQuality } from "./quality";
import { buildTestFigure, toGlb } from "./testModel";

const gpu = (over: Partial<GpuCapability> = {}): GpuCapability => ({ webgl2: true, reason: null, renderer: "Test GPU", software: false, maxTextureSize: 8192, ...over });

describe("Visual Engine 3D: grafische kaart en kwaliteit", () => {
  it("zonder WebGL2 geen 3D, met een eerlijke reden; de proefcontext wordt vrijgegeven", () => {
    resetGpuCapability();
    const none = detectGpu(() => ({ getContext: () => null }) as unknown as HTMLCanvasElement);
    expect(none.webgl2).toBe(false);
    expect(none.reason).toMatch(/WebGL2/);
    resetGpuCapability();
    let released = false;
    const fake = {
      RENDERER: 1, MAX_TEXTURE_SIZE: 2,
      getExtension: (n: string) => (n === "WEBGL_lose_context" ? { loseContext: () => (released = true) } : n === "WEBGL_debug_renderer_info" ? { UNMASKED_RENDERER_WEBGL: 3 } : null),
      getParameter: (p: number) => (p === 3 ? "llvmpipe (LLVM 17.0.6, 256 bits)" : p === 2 ? 16384 : null),
    };
    const sw = detectGpu(() => ({ getContext: () => fake }) as unknown as HTMLCanvasElement);
    expect(sw).toMatchObject({ webgl2: true, software: true, maxTextureSize: 16384 });
    expect(released).toBe(true);
    resetGpuCapability();
  });

  it("automatisch: zonder grafische kaart Eco, anders Balanced; Ultra alleen als je het zelf kiest", () => {
    expect(resolveQuality("auto", gpu({ webgl2: false }))).toBeNull();
    expect(resolveQuality("ultra", gpu({ webgl2: false }))).toBeNull();
    expect(resolveQuality("auto", gpu({ software: true }))).toBe("eco");
    expect(resolveQuality("auto", gpu())).toBe("balanced");
    expect(resolveQuality(undefined, gpu())).toBe("balanced");
    expect(resolveQuality("ultra", gpu({ software: true }))).toBe("ultra");
    expect(lower("ultra")).toBe("balanced");
    expect(lower("eco")).toBeNull();
    expect(higher("eco", "balanced")).toBe("balanced");
    expect(higher("balanced", "balanced")).toBeNull(); // nooit boven wat je koos
    expect(PROFILES.eco.maxFps).toBe(30);
    expect(PROFILES.ultra.dprMax).toBeGreaterThan(PROFILES.eco.dprMax);
  });
});

describe("Visual Engine 3D: GLB laden, animeren en vrijgeven (zelfgemaakt proefmodel)", () => {
  it("maken → GLB → laden: skelet, gezichtsvormen en animatie komen heel aan", async () => {
    const { scene, clips } = buildTestFigure();
    const glb = await toGlb(scene, clips);
    expect(glb.byteLength).toBeGreaterThan(1000);
    expect(new TextDecoder().decode(new Uint8Array(glb, 0, 4))).toBe("glTF");
    const loaded = await parseGlb(glb);
    const model = createAnimatedModel(loaded.scene, loaded.animations);
    expect(model.can.clips).toEqual(["idle"]);
    expect(model.can.head).toBe(true);
    expect(model.can.neck).toBe(true);
    expect(model.can.face).toEqual(expect.arrayContaining(["jaw", "blinkL"]));
    expect(model.can.face).not.toContain("smileL"); // wat het model niet heeft, wordt niet beweerd
  });

  it("de animatie speelt echt: botten bewegen in de tijd, en lopen vloeiend over", async () => {
    const { scene, clips } = buildTestFigure();
    const loaded = await parseGlb(await toGlb(scene, clips));
    const model = createAnimatedModel(loaded.scene, loaded.animations);
    const neck = loaded.scene.getObjectByName("Neck")!;
    const rest = neck.quaternion.clone();
    expect(model.play("idle")).toBe(true);
    expect(model.play("bestaat-niet")).toBe(false);
    for (let i = 0; i < 45; i++) model.update(1 / 60); // 0,75 s
    expect(neck.quaternion.angleTo(rest)).toBeGreaterThan(0.01);
    // Na een lange pauze springt hij niet: hoogstens 0,1 s per stap.
    const before = neck.quaternion.clone();
    model.update(30);
    expect(neck.quaternion.angleTo(before)).toBeLessThan(0.05);
  });

  it("gezicht en hoofd volgen de houding van de bestaande animator; zonder geluid blijft de mond dicht", async () => {
    const { scene, clips } = buildTestFigure();
    const loaded = await parseGlb(await toGlb(scene, clips));
    const model = createAnimatedModel(loaded.scene, loaded.animations);
    const head = loaded.scene.getObjectByName("Hoofd") as THREE.Mesh;
    const dict = head.morphTargetDictionary!;
    model.applyPose({ ...REST_POSE, blink: 1, mouthOpen: 0.8 });
    expect(head.morphTargetInfluences![dict.eyeBlinkLeft]).toBe(1);
    expect(head.morphTargetInfluences![dict.jawOpen]).toBeCloseTo(0.8);
    model.applyPose({ ...REST_POSE });
    expect(head.morphTargetInfluences![dict.jawOpen]).toBe(0);
    const bone = loaded.scene.getObjectByName("Head")!;
    const rest = bone.quaternion.clone();
    model.applyPose({ ...REST_POSE, headYaw: 0.3 });
    expect(bone.quaternion.angleTo(rest)).toBeCloseTo(0.21, 2); // 70% van de draai in het hoofd, 30% in de hals
    model.applyPose({ ...REST_POSE });
    expect(bone.quaternion.angleTo(rest)).toBeLessThan(1e-6);
  });

  it("één bestand voor meerdere agents: één keer laden, eigen kopieën, vrijgeven bij de laatste", async () => {
    const { scene, clips } = buildTestFigure();
    const glb = await toGlb(scene, clips);
    let loads = 0;
    const load = async () => {
      loads++;
      return parseGlb(glb);
    };
    const a = await acquireModel("proef.glb", load);
    const b = await acquireModel("proef.glb", load);
    expect(loads).toBe(1);
    expect(loadedModelCount()).toBe(1);
    expect(a.scene).not.toBe(b.scene);
    // Eigen skelet per kopie: de een bewegen verandert de ander niet.
    a.scene.getObjectByName("Head")!.rotation.y = 0.5;
    expect(b.scene.getObjectByName("Head")!.rotation.y).toBe(0);
    await releaseModel("proef.glb");
    expect(loadedModelCount()).toBe(1);
    await releaseModel("proef.glb");
    expect(loadedModelCount()).toBe(0);
  });

  it("vrijgeven ruimt vormen, materialen en texturen op", () => {
    const g = new THREE.BoxGeometry(), tex = new THREE.Texture(), m = new THREE.MeshStandardMaterial({ map: tex });
    const disposed: string[] = [];
    g.addEventListener("dispose", () => disposed.push("vorm"));
    m.addEventListener("dispose", () => disposed.push("materiaal"));
    tex.addEventListener("dispose", () => disposed.push("textuur"));
    const root = new THREE.Group();
    root.add(new THREE.Mesh(g, m), new THREE.Mesh(g, m));
    expect(disposeObject(root)).toBe(3); // gedeelde onderdelen één keer
    expect(disposed.sort()).toEqual(["materiaal", "textuur", "vorm"]);
  });
});
