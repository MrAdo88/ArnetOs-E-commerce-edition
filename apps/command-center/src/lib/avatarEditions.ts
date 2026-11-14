// Avatars per editie en de indeling gratis/premium, op ÉÉN centrale plek (B110).
// - Elke editie heeft een aanbevolen mannelijke en vrouwelijke avatar; alle edities delen dezelfde
//   tekenroutine en dezelfde 26 personages (geen aparte avatar-engine per editie).
// - De indeling gratis/premium staat alleen hier. Nu is alles gratis: de founder heeft nog geen
//   commerciële indeling gekozen, en er wordt nergens iets afgesloten.
import { AVATAR_PRESETS, getAvatarPreset, type AvatarGender, type AvatarPreset } from "./avatarCatalog";

export interface EditionAvatars {
  man: string;
  vrouw: string;
}

/** Sleutel = editie-id (zoals in iso/edities en de kern). "creators" is de editie voor streamers. */
export const EDITION_AVATARS: Record<string, EditionAvatars> = {
  "e-commerce": { man: "amir", vrouw: "sofia" },
  business: { man: "atlas", vrouw: "maya" },
  creators: { man: "malik", vrouw: "nia" },
  marketing: { man: "dante", vrouw: "valentina" },
  developer: { man: "kai", vrouw: "hana" },
  design: { man: "elias", vrouw: "zoe" },
  education: { man: "ravi", vrouw: "elena" },
  media: { man: "leo", vrouw: "aya" },
  hybrid: { man: "noah", vrouw: "priya" },
};

export const DEFAULT_EDITION_AVATARS: EditionAvatars = { man: "noah", vrouw: "priya" };

export function editionAvatars(editionId: string | null | undefined): EditionAvatars {
  return (editionId && EDITION_AVATARS[editionId]) || DEFAULT_EDITION_AVATARS;
}

/** De personages voor de keuze: eerst de aanbevolen avatar van de editie, dan de rest. */
export function avatarsFor(editionId: string | null | undefined, gender: AvatarGender): AvatarPreset[] {
  const first = editionAvatars(editionId)[gender];
  const list = AVATAR_PRESETS.filter((a) => a.gender === gender);
  return [...list.filter((a) => a.id === first), ...list.filter((a) => a.id !== first)];
}

export type AvatarTier = "gratis" | "premium";

/**
 * Centrale indeling. Leeg = alles gratis. Wil de founder later iets premium maken, dan komt het
 * id hier te staan (avatar-id, of een studio-onderdeel zoals "studio:kleding"); nergens anders.
 */
export const PREMIUM_ITEMS: readonly string[] = [];

export function avatarTier(item: string): AvatarTier {
  return PREMIUM_ITEMS.includes(item) ? "premium" : "gratis";
}

/** Controle voor tests: elke aanbevolen avatar bestaat en heeft het juiste geslacht. */
export function editionAvatarProblems(): string[] {
  const out: string[] = [];
  for (const [edition, pair] of Object.entries({ ...EDITION_AVATARS, standaard: DEFAULT_EDITION_AVATARS })) {
    for (const g of ["man", "vrouw"] as const) {
      const p = getAvatarPreset(pair[g]);
      if (!p || p.gender !== g) out.push(`${edition}:${g}`);
    }
  }
  return out;
}
