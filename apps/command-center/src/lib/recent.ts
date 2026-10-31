// Laatst geopende pagina's (zijbalk "Recent" en zoeken). Alleen een gemak per computer:
// bewaard in de webweergave; lukt dat niet (privémodus, tests), dan gewoon zonder.
import type { Page } from "./navigatie";

const KEY = "arnet.recent";
const SKIP: Page[] = ["dashboard", "workspace", "launcher", "projects", "settings"];

export function recentPages(): Page[] {
  try {
    const raw = localStorage.getItem(KEY);
    const list = raw ? (JSON.parse(raw) as unknown) : [];
    return Array.isArray(list) ? (list.filter((x) => typeof x === "string") as Page[]).slice(0, 5) : [];
  } catch {
    return [];
  }
}

export function rememberRecent(page: Page) {
  if (SKIP.includes(page)) return;
  try {
    const list = [page, ...recentPages().filter((p) => p !== page)].slice(0, 5);
    localStorage.setItem(KEY, JSON.stringify(list));
  } catch {
    // geen opslag beschikbaar: niets aan de hand
  }
}
