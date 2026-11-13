// Hulpje voor tests/avatar-living.mjs: zet het echte onderdeel op de pagina en meldt de gekozen weergave.
import { createElement } from "react";
import { createRoot } from "react-dom/client";
import { Avatar3DView } from "../src/components/Avatar3DView";

export async function componentMode(avatarId: string): Promise<string> {
  const host = document.createElement("div");
  document.body.appendChild(host);
  const root = createRoot(host);
  root.render(createElement(Avatar3DView, { avatarId, size: 180, status: "luistert" }));
  await new Promise((r) => setTimeout(r, 4000));
  const c = host.querySelector("canvas");
  const out = c ? (c.getAttribute("data-avatar-mode") ?? "niets") : host.querySelector("svg") ? "plaatje" : "niets";
  root.unmount();
  host.remove();
  return out;
}
