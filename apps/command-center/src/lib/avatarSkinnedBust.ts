import {makeBustRig, validateRig} from "./avatarRig";

/** Procedural, original low-poly skinned bust geometry. Units: metres, Y up. */
export interface SkinnedBust {
  positions: number[];
  normals: number[];
  indices: number[];
  jointIndices: number[];
  jointWeights: number[];
  rig: ReturnType<typeof makeBustRig>;
}
export function buildSkinnedBust(presetId: string, segments = 16): SkinnedBust {
  if (!Number.isInteger(segments) || segments < 8 || segments > 64) throw new Error("segments must be 8..64");
  const rig = makeBustRig(presetId);
  if (validateRig(rig).length) throw new Error("Invalid rig");
  const positions:number[] = [], normals:number[] = [], indices:number[] = [];
  const jointIndices:number[] = [], jointWeights:number[] = [];
  // Rings define an intentionally stylized shoulders-neck-head silhouette.
  const rings: Array<[number,number,number]> = [
    [-0.45,0.42,1],[-0.12,0.58,1],[0.10,0.38,1],
    [0.30,0.19,2],[0.48,0.20,3],[0.67,0.31,3],
    [0.92,0.33,3],[1.12,0.25,3],[1.25,0.08,3]
  ];
  for (const [y,r,joint] of rings) {
    for (let i=0;i<segments;i++) {
      const angle=2*Math.PI*i/segments, c=Math.cos(angle), s=Math.sin(angle);
      positions.push(r*c,y,r*s);
      normals.push(c,0,s);
      jointIndices.push(joint,0,0,0);
      jointWeights.push(1,0,0,0);
    }
  }
  for(let ring=0;ring<rings.length-1;ring++) for(let i=0;i<segments;i++) {
    const a=ring*segments+i,b=ring*segments+(i+1)%segments;
    const c=(ring+1)*segments+i,d=(ring+1)*segments+(i+1)%segments;
    indices.push(a,c,b,b,c,d);
  }
  return {positions,normals,indices,jointIndices,jointWeights,rig};
}
export function validateSkinnedBust(mesh:SkinnedBust):string[] {
  const errors=validateRig(mesh.rig);
  const n=mesh.positions.length/3;
  if(!Number.isInteger(n)||mesh.normals.length!==n*3||mesh.jointIndices.length!==n*4||mesh.jointWeights.length!==n*4) errors.push("attribute lengths");
  if(mesh.positions.some(x=>!Number.isFinite(x))||mesh.normals.some(x=>!Number.isFinite(x))) errors.push("non-finite geometry");
  if(mesh.indices.length%3||mesh.indices.some(i=>!Number.isInteger(i)||i<0||i>=n)) errors.push("indices");
  for(let i=0;i<n;i++) {
    const joints=mesh.jointIndices.slice(i*4,i*4+4), weights=mesh.jointWeights.slice(i*4,i*4+4);
    if(joints.some(j=>!Number.isInteger(j)||j<0||j>=mesh.rig.joints.length)||weights.some(w=>!Number.isFinite(w)||w<0)||Math.abs(weights.reduce((a,b)=>a+b,0)-1)>1e-5) {errors.push("skin weights "+i);break;}
  }
  return errors;
}
