import {describe,expect,it} from "vitest";
import {AVATAR_PRESETS} from "./avatarCatalog";
import {buildSkinnedBust,validateSkinnedBust} from "./avatarSkinnedBust";
describe("phase 3B procedural skinned bust",()=>{
  it("generates valid indexed mesh and four skin channels for all 26 presets",()=>{
    expect(AVATAR_PRESETS).toHaveLength(26);
    for(const preset of AVATAR_PRESETS){
      const mesh=buildSkinnedBust(preset.id);
      expect(validateSkinnedBust(mesh)).toEqual([]);
      expect(mesh.positions.length).toBeGreaterThan(0);
      expect(mesh.indices.length).toBeGreaterThan(0);
      expect(mesh.rig.meshPresetId).toBe(preset.id);
    }
  });
  it("rejects unsafe topology and malformed skinning",()=>{
    expect(()=>buildSkinnedBust("atlas",3)).toThrow();
    const mesh=buildSkinnedBust("atlas");
    expect(validateSkinnedBust({...mesh,indices:[...mesh.indices,999999,0,1]})).toContain("indices");
    expect(validateSkinnedBust({...mesh,jointWeights:[...mesh.jointWeights.slice(0,4),-1,...mesh.jointWeights.slice(5)]}).some(e=>e.startsWith("skin weights"))).toBe(true);
  });
});
