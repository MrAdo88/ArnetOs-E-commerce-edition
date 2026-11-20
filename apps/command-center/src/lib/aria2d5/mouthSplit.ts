// ARIA 2.5D — de afbeelding van ARIA splitsen bij de liplijn (B230). Eén keer bij het laden, niet per beeld.
//
// Het kaakmasker (public/aria2d5/kaakmasker.png, zelfde grootte als het mondvak) heeft twee kanalen:
// - rood  = het hele deel onder de liplijn (de onderlip en kin; zakt mee als de mond opengaat);
// - groen = hetzelfde, maar iets kleiner aan de onder- en zijkant.
// "Boven" = de hele afbeelding met een gat waar groen is; "onder" = alleen het mondvak, met rood als
// doorzichtigheid. In rust vallen ze precies over elkaar en is het beeld de master zelf. Gaat de mond open,
// dan zakt "onder" en wordt de binnenkant van de mond zichtbaar door het gat.

/**
 * Past de doorzichtigheid aan in een RGBA-beeld (gewone, niet-voorvermenigvuldigde waarden).
 * `keep` = welk maskerkanaal bepaalt wat blijft: "boven" houdt (1 − groen), "onder" houdt rood.
 */
export function applyMouthMask(pixels: Uint8ClampedArray, mask: Uint8ClampedArray, keep: "boven" | "onder"): void {
  if (pixels.length !== mask.length) throw new Error("Masker en beeld moeten even groot zijn");
  for (let i = 0; i < pixels.length; i += 4) {
    const factor = keep === "boven" ? 255 - mask[i + 1] : mask[i];
    pixels[i + 3] = Math.round((pixels[i + 3] * factor) / 255);
  }
}
