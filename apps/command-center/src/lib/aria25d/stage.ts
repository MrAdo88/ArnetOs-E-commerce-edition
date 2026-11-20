import { createAnimator, seedFor, type AvatarActivity } from "../avatarAnimator";
import type { Viseme } from "../viseme";
import { createAvatarFrameLoop } from "./frameLoop";
import { preparePortrait } from "./gpu";

export interface PortraitInput {
  activity: AvatarActivity;
  level: number | null;
  viseme: Viseme | null;
  animated: boolean;
  target: Element | null;
}

/** One owner for visibility, GPU resources and the existing ARIA pose animator. */
export function mountPortrait(canvas: HTMLCanvasElement, hand: HTMLImageElement,
  base: string, read: () => PortraitInput, ready: (value: boolean) => void) {
  let dead=false, visible=false, time=0, hair=0, reach=0, direction=0;
  let frames=0, slow=0, density=Math.min(window.devicePixelRatio || 1,2);
  let previousFrame: number | null=null;
  let renderer: Awaited<ReturnType<typeof preparePortrait>> | undefined;
  const lifetime=new AbortController();
  const motion=window.matchMedia("(prefers-reduced-motion: reduce)");
  const animator=createAnimator(seedFor("aria-premium"));
  let side=1;
  function resize() {
    const px=Math.max(1,Math.round(side*density));
    if(canvas.width!==px) canvas.width=canvas.height=px;
  }
  function draw(dt:number) {
    if (!renderer) return;
    const input=read();
    time+=dt;
    const pose=animator.step(input.activity,time,input.level,true,input.viseme);
    hair+=(pose.headYaw*38-hair)*(1-Math.exp(-5*dt));
    renderer.draw(pose,hair-pose.headYaw*20);
    reach+=((input.target ? 1 : 0)-reach)*(1-Math.exp(-7*dt));
    if(input.target && reach>.01) {
      const source=canvas.getBoundingClientRect(), goal=input.target.getBoundingClientRect();
      const dx=goal.left+goal.width/2-(source.left+source.width*.66);
      const dy=goal.top+goal.height/2-(source.top+source.height*.96);
      // The reconstructed forearm enters from the right, with its index pointing down.
      const desired=Math.max(-.72, Math.min(.72, Math.atan2(-dx,dy)));
      direction+=Math.atan2(Math.sin(desired-direction),Math.cos(desired-direction))*(1-Math.exp(-9*dt));
    }
    hand.style.opacity=String(reach);
    // Register the fingertip near the bottom of the portrait for an external
    // target. Rotation around the cuff otherwise lifts the whole forearm.
    const fingertipY = -.80 * (1672/941) * Math.sin(direction) + .64 * Math.cos(direction);
    const lift = (.64-fingertipY)*100 - 16;
    hand.style.transform=`translateY(${lift+(1-reach)*70}%) rotate(${direction}rad)`;
    const now=performance.now();
    if(previousFrame!==null) {
      frames++; if(now-previousFrame>24) slow++;
      if(frames===90) {
        if(slow>30 && density>.75) { density=Math.max(.75,density*.75); resize(); }
        frames=slow=0;
      }
    }
    previousFrame=now;
  }
  const loop=createAvatarFrameLoop(draw);
  function sync() {
    const animate=!!renderer && read().animated && !motion.matches;
    const active=animate && visible && !document.hidden && !dead;
    ready(animate && !dead);
    loop.setActive(active);
    if(!active) { previousFrame=null; frames=slow=0; hand.style.opacity="0"; }
  }
  const intersection=new IntersectionObserver(entries=>{visible=entries[0]?.isIntersecting ?? false;sync();});
  const observer=new ResizeObserver(entries=>{side=entries[0]?.contentRect.width || 1;resize();});
  intersection.observe(canvas); observer.observe(canvas);
  function lost(event:Event) {event.preventDefault();renderer?.dispose();renderer=undefined;sync();}
  canvas.addEventListener("webglcontextlost",lost);
  motion.addEventListener("change",sync);
  document.addEventListener("visibilitychange",sync);
  preparePortrait(canvas,base,lifetime.signal).then(gpu=>{
    if(dead) {gpu.dispose();return;}
    renderer=gpu;
    gpu.draw(animator.step("rust",0,null,false),0);
    sync();
  }).catch(()=>{if(!dead) ready(false);});
  return {sync,dispose(){
    dead=true;lifetime.abort();loop.dispose();intersection.disconnect();observer.disconnect();
    motion.removeEventListener("change",sync);
    document.removeEventListener("visibilitychange",sync);
    canvas.removeEventListener("webglcontextlost",lost);
    renderer?.dispose();
  }};
}
