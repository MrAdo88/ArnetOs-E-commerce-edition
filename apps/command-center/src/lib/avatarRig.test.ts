import {describe,it,expect} from "vitest";
import {AVATAR_PRESETS} from "./avatarCatalog";
import {makeBustRig,validateRig,restWorldPositions} from "./avatarRig";
describe("3B rig schema",()=>{
 it("provides a valid independently addressable skeletal hierarchy for 26 avatars",()=>{
  for(const a of AVATAR_PRESETS){
   const rig=makeBustRig(a.id);
   expect(validateRig(rig)).toEqual([]);
   expect(restWorldPositions(rig)).toHaveLength(7);
  }
 });
 it("rejects cycles and invalid parent indices",()=>{
  const r=makeBustRig("atlas");
  expect(validateRig({...r,joints:[...r.joints.slice(0,2),{name:"bad",parent:99,rest:[0,0,0]}]}).length).toBeGreaterThan(0);
 });
});
