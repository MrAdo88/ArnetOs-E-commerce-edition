import {describe,expect,it} from "vitest";
import {createAvatarFrameLoop} from "./frameLoop";

describe("ARIA frame ownership",()=>{
  it("uses elapsed seconds, cancels invisible work and does not catch up after a pause",()=>{
    const pending=new Map<number,FrameRequestCallback>();
    const deltas:number[]=[];
    let id=0;
    const loop=createAvatarFrameLoop(dt=>deltas.push(dt),cb=>{pending.set(++id,cb);return id;},n=>{pending.delete(n);});
    function tick(now:number){
      expect(pending.size).toBe(1);
      const [key,cb]=Array.from(pending.entries())[0];
      pending.delete(key);cb(now);
    }
    loop.setActive(true);loop.setActive(true);
    tick(0);tick(10);tick(250);
    loop.setActive(false);expect(pending.size).toBe(0);
    loop.setActive(true);tick(9000);
    expect(deltas).toEqual([0,.01,.1,0]);
    loop.dispose();loop.setActive(true);
    expect(pending.size).toBe(0);
  });
});
