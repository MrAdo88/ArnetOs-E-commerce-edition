// ARIA 2.5D — gezichtsuitdrukkingen bovenop de pose van de bestaande animator (avatarAnimator.ts).
// De animator bepaalt het gezicht per echte toestand (luistert, denkt, klaar, fout …). Een uitdrukking
// hier is een extra laag die er vloeiend overheen schuift, bijvoorbeeld de glimlach bij het begroeten.

import type { AvatarPose } from "../avatarAnimator";

export type AriaExpression = "neutraal" | "blij" | "bezorgd" | "geconcentreerd" | "verward";

export const EXPRESSIONS: Record<AriaExpression, Partial<AvatarPose>> = {
  neutraal: {},
  blij: { smile: 0.9, squint: 0.3, browL: 0.45, browR: 0.45, browTilt: 0 },
  bezorgd: { smile: -0.35, browTilt: -0.75, browL: 0.25, browR: 0.25, mouthWide: 0.9, squint: 0 },
  geconcentreerd: { smile: 0.02, browTilt: 0.4, browL: -0.15, browR: -0.15, squint: 0.2, mouthWide: 0.9 },
  // Eén wenkbrauw omhoog, hoofd scheef, mond klein.
  verward: { smile: -0.08, browL: 0.7, browR: -0.25, browTilt: -0.25, headRoll: -0.1, mouthWide: 0.8, squint: 0.05 },
};

/** Mengt een uitdrukking over een pose; `weight` 0 = niets, 1 = volledig. De mond-opening blijft van het echte geluid. */
export function applyExpression(pose: AvatarPose, overlay: Partial<AvatarPose>, weight: number): AvatarPose {
  if (weight <= 0) return pose;
  const out = { ...pose };
  const w = Math.min(1, weight);
  for (const key of Object.keys(overlay) as (keyof AvatarPose)[]) {
    if (key === "mouthOpen" || key === "blink") continue;
    out[key] = pose[key] + ((overlay[key] as number) - pose[key]) * w;
  }
  return out;
}
