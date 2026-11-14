// Hulpje om in een echte browser (npm run dev) een avatar te bekijken en de gekozen weergave te lezen:
//   const h = await import("/tests/avatar-glb-harness.tsx"); await h.show("malik", "spreekt");
import { createElement } from "react";
import { createRoot, type Root } from "react-dom/client";
import { Avatar3DView } from "../src/components/Avatar3DView";

let root: Root | null = null;
let host: HTMLDivElement | null = null;

export async function show(avatarId: string, status = "rust", size = 360, wait = 2500): Promise<string> {
  root?.unmount();
  host?.remove();
  host = document.createElement("div");
  host.style.cssText = "position:fixed;inset:0;z-index:99999;display:grid;place-items:center;background:#1b1830";
  document.body.appendChild(host);
  root = createRoot(host);
  // Alleen bij "spreekt" een nagebootste stem, zodat de mond beweegt.
  const audioLevel = status === "spreekt" ? () => 0.5 + 0.5 * Math.sin(performance.now() / 90) : undefined;
  root.render(createElement(Avatar3DView, { avatarId, size, status: status as "rust", audioLevel }));
  await new Promise((r) => setTimeout(r, wait));
  const c = host.querySelector("canvas");
  return c ? (c.getAttribute("data-avatar-mode") ?? "niets") : host.querySelector("svg") ? "plaatje" : "niets";
}
