import { getAvatarPreset, type AvatarPreset } from "./avatarCatalog";

/** Een procedurale 3D-buste; alle coördinaten zijn echte 3D-punten in modelruimte. */
export interface AvatarMesh {
  part: string;
  center: [number, number, number];
  size: [number, number, number];
  color: string;
  head: boolean;
}

type Vec3 = AvatarMesh["center"];

function sphere(part: string, center: Vec3, size: Vec3, color: string, head = true): AvatarMesh {
  return { part, center, size, color, head };
}

function shade(hex: string, delta: number): string {
  const n = parseInt(hex.slice(1), 16);
  const rgb = [n >> 16, (n >> 8) & 255, n & 255];
  return "#" + rgb.map((c) => Math.max(0, Math.min(255, c + delta)).toString(16).padStart(2, "0")).join("");
}

/** Lichte eigen geometrie: lichaam, haar, gelaat, accessoires. Geen geleende 3D-assets. */
export function buildAvatarMeshes(avatar: AvatarPreset): AvatarMesh[] {
  const a = avatar;
  const skin = a.skin;
  const hair = a.hair;
  const jacket = a.clothing;
  const m: AvatarMesh[] = [];
  const add = (part: string, at: Vec3, size: Vec3, color: string, head = true) => m.push(sphere(part, at, size, color, head));

  // Van achter naar voor; dieptetest voorkomt dat lichaamsdelen door de huid heen verschijnen.
  add("torso", [0, -1.16, -0.12], [.91, .65, .48], jacket, false);
  add("shoulder-left", [-.74, -1.12, -.12], [.26, .42, .42], shade(jacket, -12), false);
  add("shoulder-right", [.74, -1.12, -.12], [.26, .42, .42], shade(jacket, -12), false);
  add("shirt", [0, -.88, .31], [.24, .30, .12], shade(jacket, 45), false);
  add("neck", [0, -.47, -.01], [.20, .31, .23], skin, false);
  add("collar-left", [-.22, -.80, .38], [.20, .24, .09], a.accent, false);
  add("collar-right", [.22, -.80, .38], [.20, .24, .09], shade(a.accent, -28), false);

  const longHair = ["long", "braids", "hijab"].includes(a.hairStyle);
  if (longHair) {
    add("back-hair", [0, .24, -.17], [.63, .90, .42], hair);
    add("hair-left", [-.48, -.08, -.03], [.19, .63, .34], hair);
    add("hair-right", [.48, -.08, -.03], [.19, .63, .34], hair);
  } else {
    add("back-hair", [0, .42, -.13], [.55, .66, .38], hair);
  }
  add("left-ear", [-.48, .32, .02], [.12, .20, .15], shade(skin, -8));
  add("right-ear", [.48, .32, .02], [.12, .20, .15], shade(skin, -8));
  add("face", [0, .41, .04], [.47, .59, .43], skin);

  if (a.hairStyle === "hijab") {
    add("scarf", [0, .51, -.07], [.57, .72, .39], hair);
    add("scarf-top", [0, .88, .20], [.47, .24, .32], hair);
    add("scarf-left", [-.45, -.09, .25], [.16, .68, .18], hair);
    add("scarf-right", [.45, -.09, .25], [.16, .68, .18], hair);
  } else {
    add("hair-cap", [0, .88, .03], [.50, .24, .43], hair);
    add("hair-front", [-.16, .83, .33], [.37, .12, .16], hair);
  }
  if (a.hairStyle === "bun") add("hair-bun", [.33, .88, -.40], [.28, .29, .25], hair);
  if (a.hairStyle === "curly") {
    for (let i = 0; i < 9; i++) {
      const t = (Math.PI * i) / 8;
      add("curl-" + i, [Math.cos(t) * .44, .83 + Math.sin(t) * .17, .23], [.16, .16, .18], hair);
    }
  }
  if (a.hairStyle === "braids") {
    for (const side of [-1, 1]) for (let i = 0; i < 4; i++) {
      add("braid-" + side + "-" + i, [side * (.52 + (i % 2) * .04), .18 - i * .23, .21],
        [.095, .15, .10], i % 2 ? shade(hair, 18) : hair);
    }
  }

  // Niet-fotorealistische ogen, glimlach en neus. Zonder audio geen nep-lipsync.
  for (const side of [-1, 1]) {
    add("brow-" + side, [side * .19, .55, .397], [.13, .035, .06], shade(hair, 9));
    add("eye-white-" + side, [side * .19, .43, .455], [.112, .072, .055], "#f5f6fa");
    add("iris-" + side, [side * .19, .43, .507], [.048, .052, .020], "#352e30");
    add("glint-" + side, [side * .176, .45, .526], [.015, .018, .012], "#ffffff");
  }
  add("nose", [0, .22, .49], [.071, .119, .065], shade(skin, -10));
  add("mouth", [0, .02, .439], [.136, .023, .042], "#854950");
  if (a.glasses) {
    for (const side of [-1, 1]) {
      add("glasses-upper-" + side, [side * .19, .51, .505], [.14, .020, .025], "#202b3a");
      add("glasses-lower-" + side, [side * .19, .36, .509], [.14, .018, .025], "#202b3a");
      for (const dx of [-1, 1]) add("glasses-side-" + side + dx, [side * .19 + dx * .139, .435, .510], [.018, .083, .025], "#202b3a");
    }
    add("glasses-bridge", [0, .44, .510], [.070, .014, .018], "#202b3a");
  }
  return m;
}

export function meshesForAvatar(avatarId: string): AvatarMesh[] {
  const preset = getAvatarPreset(avatarId);
  return preset ? buildAvatarMeshes(preset) : [];
}

/** Animatiebron: alleen de echte status, nooit een verzonnen AI-activiteit. */
export type Avatar3DMotion = "rust" | "bezig" | "wacht" | "fout" | "voltooid" | "gepauzeerd" | "neutraal";
export function poseAt(status: Avatar3DMotion, seconds: number, allowMotion = true): { yaw: number; bob: number } {
  if (!allowMotion || ["gepauzeerd", "fout", "neutraal"].includes(status)) return { yaw: 0, bob: 0 };
  const speed = status === "bezig" ? 1.2 : status === "voltooid" ? 1.1 : .55;
  const amplitude = status === "wacht" ? .045 : status === "bezig" ? .085 : .055;
  return {
    yaw: Math.sin(seconds * speed) * amplitude,
    bob: Math.sin(seconds * speed * 1.4) * (status === "bezig" ? .015 : .009),
  };
}
