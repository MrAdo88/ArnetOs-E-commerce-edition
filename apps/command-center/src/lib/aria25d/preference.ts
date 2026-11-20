import {useSyncExternalStore} from "react";
type Mode="2d"|"2.5d"|"3d";
const key="arnet.aria.renderer.v1";
const event="arnet:aria-renderer";
let memory:Mode|null=null;
function snapshot():Mode|null {
  let value:string|null=memory;
  try {value=localStorage.getItem(key) ?? memory;} catch { /* Private storage. */ }
  return value==="2d" || value==="2.5d" || value==="3d" ? value : null;
}
function subscribe(notify:()=>void) {
  window.addEventListener(event,notify);
  window.addEventListener("storage",notify);
  return ()=>{window.removeEventListener(event,notify);window.removeEventListener("storage",notify);};
}
export function usePortraitMode(){return useSyncExternalStore(subscribe,snapshot,()=>null);}
export function setPortraitMode(mode:Mode|null) {
  memory=mode;
  try {if(mode) localStorage.setItem(key,mode); else localStorage.removeItem(key);} catch { /* Session fallback. */ }
  window.dispatchEvent(new Event(event));
}
