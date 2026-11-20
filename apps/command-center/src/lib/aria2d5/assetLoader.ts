// ARIA 2.5D — laadt de lagen uit public/aria2d5. Eén keer per app: elke volgende avatar krijgt dezelfde
// afbeeldingen (geen nieuwe download, geen nieuw geheugen).

import { ASSETS, type AssetName } from "./rigData";

export type AriaImages = Record<AssetName, HTMLImageElement>;

let cache: Promise<AriaImages> | null = null;

export function ariaAssetUrl(name: AssetName): string {
  return `${import.meta.env.BASE_URL}aria2d5/${ASSETS[name]}`;
}

function load(url: string): Promise<HTMLImageElement> {
  return new Promise((resolve, reject) => {
    const img = new Image();
    img.decoding = "async";
    img.onload = () => resolve(img);
    img.onerror = () => reject(new Error(`Afbeelding niet geladen: ${url}`));
    img.src = url;
  });
}

/** Mislukt het laden, dan wordt het de volgende keer opnieuw geprobeerd. */
export function loadAriaImages(): Promise<AriaImages> {
  if (!cache) {
    const names = Object.keys(ASSETS) as AssetName[];
    cache = Promise.all(names.map((n) => load(ariaAssetUrl(n)))).then((list) => {
      const out = {} as AriaImages;
      names.forEach((n, i) => (out[n] = list[i]));
      return out;
    });
    cache.catch(() => (cache = null));
  }
  return cache;
}
