import type {AvatarMesh} from "./avatar3dScene";
import {makeBustRig,restWorldPositions,type Vec3} from "./avatarRig";

export interface RiggedPart extends AvatarMesh {
  jointIndex: number;
  bindOffset: Vec3;
}

export function bindBustMeshes(presetId: string, meshes: readonly AvatarMesh[]): RiggedPart[] {
  const world = restWorldPositions(makeBustRig(presetId));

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
    return {...mesh, jointIndex, bindOffset};
  });
}

export function posedBustMeshes(parts: readonly RiggedPart[], yaw: number, bob: number): AvatarMesh[] {
  const angle = Number.isFinite(yaw) ? Math.max(-0.35, Math.min(0.35, yaw)) : 0;
  const lift = Number.isFinite(bob) ? Math.max(-0.06, Math.min(0.06, bob)) : 0;
  const c = Math.cos(angle);
  const s = Math.sin(angle);
  // The head joint's rest-world position is the pose pivot; do not duplicate it as a magic coordinate.
  const headPivot = restWorldPositions(makeBustRig("avatar-pose"))[3];

  return parts.map((part) => {
    if (part.jointIndex !== 3 && part.jointIndex !== 4) return {...part};

    // Reconstruct the bind position from the joint and offset, then rotate the whole head
    // (including the jaw) around the head joint. The mouth can later receive its own jaw pose.
    const world = restWorldPositions(makeBustRig("avatar-pose"));
    const joint = world[part.jointIndex];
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
