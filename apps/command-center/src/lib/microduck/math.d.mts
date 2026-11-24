// Typen voor math.mjs (alleen wat buiten aria3d gebruikt wordt).
export function mul(a: Float32Array, b: Float32Array): Float32Array;
export function identity(): Float32Array;
export function cameraMatrices(
  aspect: number,
  eye?: number[],
  target?: number[],
): { world: Float32Array; view: Float32Array; projection: Float32Array; vp: Float32Array; inverseVP: Float32Array; eye: number[] };
