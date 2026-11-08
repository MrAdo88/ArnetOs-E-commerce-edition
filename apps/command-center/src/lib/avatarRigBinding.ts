import type {AvatarMesh} from "./avatar3dScene";
import {makeBustRig,restWorldPositions,type Vec3} from "./avatarRig";
export interface RiggedPart extends AvatarMesh { jointIndex: number; bindOffset: Vec3 }
export function bindBustMeshes(presetId:string,meshes:readonly AvatarMesh[]):RiggedPart[]{
 const rig=makeBustRig(presetId), world=restWorldPositions(rig);
 return meshes.map(m=>{
  let jointIndex=1;
  if(m.part==="neck") jointIndex=2;
  else if(m.part==="mouth") jointIndex=4;
  else if(m.part==="shoulder-left") jointIndex=5;
  else if(m.part==="shoulder-right") jointIndex=6;
  else if(m.head) jointIndex=3;
  const origin=world[jointIndex];
  return {...m,jointIndex,bindOffset:[m.center[0]-origin[0],m.center[1]-origin[1],m.center[2]-origin[2]]};
 });
}
export function posedBustMeshes(parts:readonly RiggedPart[],yaw:number,bob:number):AvatarMesh[]{
 const angle=Number.isFinite(yaw)?Math.max(-.35,Math.min(.35,yaw)):0;
 const lift=Number.isFinite(bob)?Math.max(-.06,Math.min(.06,bob)):0;
 const c=Math.cos(angle),s=Math.sin(angle);
 return parts.map(p=>{
  if(![3,4].includes(p.jointIndex)) return {...p};
  // Pivot around neck, so facial features remain attached to the head.
  const pivot:[number,number,number]=[0,-.02,0];
  const dx=p.center[0]-pivot[0],dz=p.center[2]-pivot[2];
  return {...p,center:[pivot[0]+c*dx+s*dz,p.center[1]+lift,pivot[2]-s*dx+c*dz]};
 });
}
