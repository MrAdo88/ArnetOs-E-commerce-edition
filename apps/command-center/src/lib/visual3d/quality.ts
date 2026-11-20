// ARNET Visual Engine 3D (B229) — kwaliteit: Eco / Balanced / Ultra, of automatisch.
// Automatisch kiest op grond van de echte grafische kaart en past daarna aan op de gemeten beeldsnelheid
// (dezelfde regels als ARIA 2.5D: eerst scherpte omlaag, dan 30 beelden per seconde; herstelt vanzelf).

import type { GpuCapability } from "./capability";

export type VisualQualityChoice = "auto" | "eco" | "balanced" | "ultra";
export type VisualQuality = Exclude<VisualQualityChoice, "auto">;

export interface QualityProfile {
  /** Hoogste aantal schermpunten per CSS-punt. */
  dprMax: number;
  antialias: boolean;
  /** Schaduwen tekenen. */
  shadows: boolean;
  /** Doel in beelden per seconde; 0 = zo snel als het scherm ververst. */
  maxFps: number;
  /** Detail van bollen en lijnen (0–1). */
  detail: number;
  powerPreference: "low-power" | "high-performance" | "default";
}

export const PROFILES: Record<VisualQuality, QualityProfile> = {
  eco: { dprMax: 1, antialias: false, shadows: false, maxFps: 30, detail: 0.4, powerPreference: "low-power" },
  balanced: { dprMax: 1.5, antialias: true, shadows: false, maxFps: 0, detail: 0.7, powerPreference: "default" },
  ultra: { dprMax: 2, antialias: true, shadows: true, maxFps: 0, detail: 1, powerPreference: "high-performance" },
};

export const QUALITY_LABEL: Record<VisualQualityChoice, string> = {
  auto: "Automatisch (aanbevolen)",
  eco: "Eco · zuinig",
  balanced: "Balanced",
  ultra: "Ultra",
};

/** Welke stand geldt; null = 3D kan hier niet (terugvallen op 2D/2.5D). */
export function resolveQuality(choice: VisualQualityChoice | undefined | null, gpu: GpuCapability): VisualQuality | null {
  if (!gpu.webgl2) return null;
  if (choice === "eco" || choice === "balanced" || choice === "ultra") return choice;
  // Automatisch: zonder grafische kaart (de processor tekent) zuinig; anders Balanced. Ultra alleen als je dat zelf kiest.
  return gpu.software ? "eco" : "balanced";
}

const ORDER: VisualQuality[] = ["ultra", "balanced", "eco"];

export function lower(q: VisualQuality): VisualQuality | null {
  const i = ORDER.indexOf(q);
  return i < ORDER.length - 1 ? ORDER[i + 1] : null;
}

export function higher(q: VisualQuality, ceiling: VisualQuality): VisualQuality | null {
  const i = ORDER.indexOf(q);
  return i > ORDER.indexOf(ceiling) ? ORDER[i - 1] : null;
}
