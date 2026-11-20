// ARIA 2.5D — de vaste gegevens van de rig (B227). De getallen zijn plekken in de goedgekeurde
// masterafbeelding (1323 × 2020 beeldpunten; zie branding/aria-master). Ze horen bij de bestanden in
// public/aria2d5 en worden gemaakt door branding/aria-master/lagen/maak_lagen_*.py.

export const RIG_W = 1323;
export const RIG_H = 2020;

export type Point = readonly [number, number];

export interface EyeRig {
  /** Rand van de oogopening, met de klok mee, beginnend bij de buitenste hoek links. */
  opening: readonly Point[];
  iris: Point;
  straal: number;
  glans: Point;
  /** Het vak van het oogwit: x0, y0, x1, y1. */
  vak: readonly [number, number, number, number];
}

export const EYES: Record<"links" | "rechts", EyeRig> = {
  links: {
    opening: [[410, 986], [432, 957], [462, 942], [500, 937], [545, 942], [575, 959], [596, 985], [606, 1003], [585, 1016], [545, 1027], [495, 1030], [450, 1020], [420, 1002]],
    iris: [517, 978], straal: 63, glans: [538, 960], vak: [380, 907, 636, 1060],
  },
  rechts: {
    opening: [[848, 985], [858, 948], [880, 916], [912, 897], [950, 889], [985, 898], [1005, 920], [1012, 940], [998, 962], [965, 988], [920, 1000], [878, 998]],
    iris: [912, 940], straal: 63, glans: [934, 914], vak: [818, 859, 1042, 1030],
  },
};

export const MOUTH = {
  vak: [540, 1200, 960, 1420] as const,
  /** De lijn tussen boven- en onderlip, van de linker- naar de rechtermondhoek. */
  liplijn: [[566, 1280], [620, 1288], [700, 1284], [760, 1276], [830, 1268], [880, 1246], [926, 1227]] as readonly Point[],
  /** Onderrand van het deel dat met de onderlip meebeweegt, van rechts naar links. */
  onder: [[940, 1262], [905, 1345], [832, 1395], [742, 1414], [650, 1398], [588, 1352], [556, 1302]] as readonly Point[],
};

/** Draaipunt van het hoofd (onderaan de hals) en het midden van het gezicht. */
export const NECK: Point = [672, 1570];
export const FACE: Point = [690, 1010];
export const NOSE: Point = [690, 1140];
export const BROWS = { links: [470, 800] as Point, rechts: [945, 772] as Point, binnenLinks: [585, 812] as Point, binnenRechts: [830, 790] as Point };
export const CHIN: Point = [745, 1425];

/** De bestanden in public/aria2d5. */
export const ASSETS = {
  achtergrond: "achtergrond.webp", personage: "personage.webp", stil: "stil.webp", oogwitLinks: "oogwit_links.webp", oogwitRechts: "oogwit_rechts.webp",
  iris: "iris.webp", glans: "glans.webp", mond: "mond.webp", kaakmasker: "kaakmasker.png",
} as const;
export type AssetName = keyof typeof ASSETS;
