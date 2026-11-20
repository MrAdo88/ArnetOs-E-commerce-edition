import {playWav, type Playback} from "../src/lib/voice";
import { mountPortrait, type PortraitInput } from "../src/lib/aria25d/stage";
import { currentViseme } from "../src/lib/viseme";
import type { AvatarActivity } from "../src/lib/avatarAnimator";
const node=<T extends HTMLElement>(id:string)=>document.getElementById(id) as T;
const canvas=document.querySelector("canvas")!;
const base="/aria25d/";
node<HTMLImageElement>("arm").src=base+"arm.webp";
node<HTMLImageElement>("poster").src=base+"portrait.webp";
canvas.style.opacity="0";
let activity:AvatarActivity="rust";
let player:Playback|undefined;
let level=0;
const actions:Record<string,AvatarActivity>={Rust:"rust",Luisteren:"luistert",Denken:"denkt",Werken:"bezig",Voltooid:"voltooid",Fout:"fout",Toestemming:"wacht"};
function select(value:AvatarActivity) {
  activity=value;node("status").textContent=value;
  document.querySelectorAll("nav button").forEach(el=>el.setAttribute("aria-pressed",String(actions[el.textContent || ""]===value)));
}
let playback=0;
function stop(){playback++;player?.stop();player=undefined;level=0;}
for(const [label,value] of Object.entries(actions)) {
  const button=document.createElement("button");button.textContent=label;button.onclick=()=>{stop();select(value);};document.querySelector("nav")!.append(button);
}
async function speak(file?:File) {
  stop();const sequence=playback;
  try {
    const bytes=file?await file.arrayBuffer():await (await fetch(base+"preview-voice.wav")).arrayBuffer();
    if(sequence!==playback)return;
    const next=await playWav(new Uint8Array(bytes),bands=>{if(sequence===playback)level=Math.max(...bands);});
    if(sequence!==playback){next.stop();return;}
    player=next;select("spreekt");await next.done;
    if(sequence===playback){player=undefined;level=0;select("rust");}
  } catch {select("fout");}
}
node("speak").onclick=()=>void speak();
node("task").onclick=()=>{stop();select("bezig");};
document.querySelector("input")!.onchange=e=>{const f=(e.target as HTMLInputElement).files?.[0];if(f)void speak(f);};
function input():PortraitInput {
  return {activity,level:activity==="spreekt"?level:null,viseme:activity==="spreekt"?currentViseme():null,animated:true,target:activity==="bezig"||activity==="wacht"?node("task"):null};
}
const stage=mountPortrait(canvas,node("arm"),base,input,value=>{
  // The static room stays in the DOM; canvas renders only animated transparent layers.
  node<HTMLImageElement>("poster").src=base+(value?"room.webp":"portrait.webp");
  canvas.style.opacity=value?"1":"0";
});
select("rust");
window.addEventListener("pagehide",()=>{stage.dispose();stop();},{once:true});
