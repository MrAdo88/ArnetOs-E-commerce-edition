/** ARNET original skeletal rig v0.1. Units: metres, right-handed Y-up. */
export type Vec3 = readonly [number, number, number];
export interface RigJoint { readonly name: string; readonly parent: number; readonly rest: Vec3 }
export interface RigAsset { readonly schema: "arnet-rig/1"; readonly joints: readonly RigJoint[]; readonly meshPresetId: string }
export const HUMANOID_BUST_JOINTS: readonly RigJoint[] = [
  {name:"root",parent:-1,rest:[0,-1.2,0]},
  {name:"spine",parent:0,rest:[0,.65,0]},
  {name:"neck",parent:1,rest:[0,.48,0]},
  {name:"head",parent:2,rest:[0,.53,0]},
  {name:"jaw",parent:3,rest:[0,-.27,.36]},
  {name:"shoulder.L",parent:1,rest:[-.63,.34,0]},
  {name:"shoulder.R",parent:1,rest:[.63,.34,0]},
];
export function validateRig(asset: RigAsset): string[] {
  const errors: string[]=[];
  if(asset.schema!=="arnet-rig/1") errors.push("schema");
  if(!asset.meshPresetId) errors.push("preset");
  const names=new Set<string>();
  asset.joints.forEach((j,i)=>{
    if(!j.name||names.has(j.name)) errors.push("joint name "+i);
    names.add(j.name);
    if(i===0 ? j.parent!==-1 : !Number.isInteger(j.parent)||j.parent<0||j.parent>=i) errors.push("parent "+i);
    if(j.rest.length!==3||j.rest.some(v=>!Number.isFinite(v))) errors.push("rest "+i);
  });
  if(!asset.joints.length) errors.push("empty rig");
  return errors;
}
export function makeBustRig(presetId:string): RigAsset {
  return {schema:"arnet-rig/1",meshPresetId:presetId,joints:HUMANOID_BUST_JOINTS};
}
export function restWorldPositions(rig:RigAsset): Vec3[] {
  const errors=validateRig(rig);
  if(errors.length) throw new Error("Invalid rig: "+errors.join(", "));
  return rig.joints.map(j=>{
    if(j.parent===-1) return j.rest;
    const p=rig.joints[j.parent].rest;
    // Accumulate all ancestors, not only the direct parent.
    let x=j.rest[0],y=j.rest[1],z=j.rest[2],parent=j.parent;
    while(parent!==-1) {
      const a=rig.joints[parent]; x+=a.rest[0];y+=a.rest[1];z+=a.rest[2];parent=a.parent;
    }
    void p;
    return [x,y,z] as const;
  });
}
