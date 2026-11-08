import {describe,it,expect} from "vitest";
import {AVATAR_PRESETS} from "./avatarCatalog";
import {buildAvatarMeshes} from "./avatar3dScene";
import {bindBustMeshes,posedBustMeshes} from "./avatarRigBinding";
describe("3C rig binding",()=>{
 it("binds all 26 models to real joints with finite bind offsets",()=>{
  for(const a of AVATAR_PRESETS){
   const m=bindBustMeshes(a.id,buildAvatarMeshes(a));
   expect(m.length).toBeGreaterThan(15);
   expect(m.every(p=>p.jointIndex>=0&&p.jointIndex<=6&&p.bindOffset.every(Number.isFinite))).toBe(true);
   expect(m.find(p=>p.part==="mouth")?.jointIndex).toBe(4);
  }
 });
 it("poses facial meshes without displacing torso",()=>{
  const a=AVATAR_PRESETS[0],original=bindBustMeshes(a.id,buildAvatarMeshes(a));
  const moved=posedBustMeshes(original,.15,.02);
  expect(moved.find(p=>p.part==="torso")?.center).toEqual(original.find(p=>p.part==="torso")?.center);
  expect(moved.find(p=>p.part==="face")?.center).not.toEqual(original.find(p=>p.part==="face")?.center);
 });
});
