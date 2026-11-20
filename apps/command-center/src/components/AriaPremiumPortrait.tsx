import { useEffect, useRef, useState } from "react";
import { mountPortrait, type PortraitInput } from "../lib/aria25d/stage";

export const portraitBase = "./aria25d/";
export function AriaPremiumPortrait({size, input, still=false}: {
  size:number; input:()=>PortraitInput; still?:boolean;
}) {
  const canvas=useRef<HTMLCanvasElement>(null);
  const hand=useRef<HTMLImageElement>(null);
  const live=useRef(input);
  live.current=input;
  const [ready,setReady]=useState(false);
  const animate=!still && input().animated;
  useEffect(()=>{
    setReady(false);
    if(!animate || !canvas.current || !hand.current || !window.IntersectionObserver || !window.ResizeObserver) return;
    const stage=mountPortrait(canvas.current,hand.current,portraitBase,()=>live.current(),setReady);
    return ()=>stage.dispose();
  },[animate]);
  const layer={position:"absolute",inset:0,width:"100%",height:"100%"} as const;
  return <span role="img" aria-label="ARIA" style={{position:"relative",display:"block",width:size,maxWidth:"100%",aspectRatio:"1",borderRadius:12,overflow:"hidden",pointerEvents:"none"}}>
    <img alt="" src={portraitBase+(ready && animate ? "room.webp" : "portrait.webp")} style={layer}/>
    {animate && <>
      <canvas ref={canvas} aria-hidden style={{...layer,opacity:ready?1:0}}/>
      <img ref={hand} alt="" src={portraitBase+"arm.webp"} style={{position:"absolute",width:"46%",right:"-3%",bottom:"0%",transformOrigin:"100% 32%",opacity:0}}/>
    </>}
  </span>;
}
