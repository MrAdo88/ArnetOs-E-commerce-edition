import type { AvatarMesh } from "./avatar3dScene";
import { makeBustRig, restWorldPositions, type Vec3 } from "./avatarRig";

export interface RiggedPart extends AvatarMesh {
  jointIndex: number;
  bindOffset: Vec3;
}

function clamp(value: number, min: number, max: number): number {
  if (!Number.isFinite(value)) return 0;
  return Math.max(min, Math.min(max, value));
}

// Rig hierarchy and rest transforms are invariant across avatar presets.
const REST_JOINTS = restWorldPositions(makeBustRig("avatar-bust"));
const HEAD_PIVOT = REST_JOINTS[3];

export function bindBustMeshes(presetId: string, meshes: readonly AvatarMesh[]): RiggedPart[] {
  // Keep the preset ID in the public API; all presets currently share one bust rig.
  void presetId;
  const world = REST_JOINTS;

  return meshes.map((mesh) => {
    let jointIndex = 1;
    if (mesh.part === "neck") jointIndex = 2;
    else if (mesh.part === "mouth") jointIndex = 4;
    else if (mesh.part === "shoulder-left") jointIndex = 5;
    else if (mesh.part === "shoulder-right") jointIndex = 6;
    else if (mesh.head) jointIndex = 3;

    const origin = world[jointIndex];
    const bindOffset: Vec3 = [
      mesh.center[0] - origin[0],
      mesh.center[1] - origin[1],
      mesh.center[2] - origin[2],
    ];

    return { ...mesh, jointIndex, bindOffset };
  });
}

export function posedBustMeshes(parts: readonly RiggedPart[], yaw: number, bob: number): AvatarMesh[] {
  const angle = clamp(yaw, -0.35, 0.35);
  const lift = clamp(bob, -0.06, 0.06);
  const c = Math.cos(angle);
  const s = Math.sin(angle);
  const headPivot = HEAD_PIVOT;

  return parts.map((part) => {
    if (part.jointIndex !== 3 && part.jointIndex !== 4) {
      return { ...part };
    }

    const joint = REST_JOINTS[part.jointIndex];
    const bindCenter: Vec3 = [
      joint[0] + part.bindOffset[0],
      joint[1] + part.bindOffset[1],
      joint[2] + part.bindOffset[2],
    ];

    const dx = bindCenter[0] - headPivot[0];
    const dz = bindCenter[2] - headPivot[2];

    return {
      ...part,
      center: [
        headPivot[0] + c * dx + s * dz,
        bindCenter[1] + lift,
        headPivot[2] - s * dx + c * dz,
      ],
    };
  });
}
