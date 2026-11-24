// Typen voor gltf.mjs (alleen wat buiten aria3d gebruikt wordt).
export interface ModelNode {
  index: number;
  name?: string;
  parent: number;
  mesh?: number;
  skin?: number;
  children?: number[];
  world: Float32Array;
}
export interface ModelPrimitive {
  node: number;
  base: Float32Array;
  positions: Float32Array;
  normals: Float32Array;
  joints: Float32Array;
  weights: Float32Array;
  indices: Uint32Array;
  material: {
    name?: string;
    emissiveFactor?: number[];
    extras?: Record<string, unknown>;
    extensions?: { KHR_materials_emissive_strength?: { emissiveStrength?: number } };
    pbrMetallicRoughness?: { baseColorFactor?: number[]; metallicFactor?: number; roughnessFactor?: number };
  };
  targets: Float32Array[];
}
export interface ModelSkin {
  joints: number[];
  inverses: Float32Array;
}
export interface ModelAnimation {
  name: string;
  duration: number;
}
export class AvatarModel {
  json: {
    meshes: { primitives: { attributes: Record<string, number> }[] }[];
    asset?: { extras?: Record<string, unknown> };
  };
  bin: ArrayBuffer | null;
  cache: Map<number, Float32Array>;
  actor: Float32Array;
  nodes: ModelNode[];
  skins: ModelSkin[];
  animations: ModelAnimation[];
  primitives: ModelPrimitive[];
  accessor(index: number): Float32Array;
  resetPose(): void;
  updateWorld(): void;
  node(name: string): ModelNode | undefined;
}
export function parseGLB(buffer: ArrayBuffer): AvatarModel;
export class AnimationPlayer {
  constructor(model: AvatarModel);
  model: AvatarModel;
  current: ModelAnimation | null;
  previous: unknown;
  time: number;
  elapsed: number;
  loop: boolean;
  speed: number;
  play(name: string, options?: { loop?: boolean; fade?: number; restart?: boolean }): void;
  /** Geeft true terug zodra een eenmalige clip klaar is. */
  update(dt: number): boolean;
}
