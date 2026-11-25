// MicroDucks: de 13 bedrijfsagents als 3D-personage (rig met 30 joints en 40 clips).
// De modellen staan ingepakt in public/agents/microduck/ (<agent-id>.duck.json + gedeeld.bin, B286) en delen één base-color-texture
// (public/agents/microduck/microduck-basecolor.jpg). Alles lokaal: geen externe URL's.
import type { AvatarMotion } from "../avatars";

/** Agent-ID (zoals in arnet-core) → MicroDuck-personage. */
export const MICRODUCKS: Readonly<Record<string, string>> = {
  marketing: "MARKY",
  ceo: "BOSSY",
  creative: "CREATY",
  klantenservice: "HELPY",
  boekhouding: "BOOKY",
  finance: "DATY",
  shopify: "SALEY",
  assistent: "PLANNY",
  growth: "RESEARCHY",
  dropshipping: "AUTOMY",
  facturatie: "GUARDY",
  video: "DESIGNA",
  stream: "CODDY",
};

export const MICRODUCK_TEXTURE = "microduck-basecolor.jpg";

export function hasMicroDuck(agentId: string): boolean {
  return Object.hasOwn(MICRODUCKS, agentId);
}

/** Het gedeelde bestand met elk uniek stuk modelgegevens precies één keer (B286, zie pakket.mjs). */
export const MICRODUCK_SHARED = "gedeeld.bin";

/** Het kleine pakket van één eend; samen met het gedeelde bestand levert dat het volledige model. */
export function microDuckUrl(agentId: string): string {
  return `${import.meta.env.BASE_URL}agents/microduck/${agentId}.duck.json`;
}

export interface DuckClipPlan {
  /** Clip die nu speelt. */
  clip: string;
  /** Herhalen; anders eenmalig en daarna `then`. */
  loop: boolean;
  /** Vervolgclip (herhalend) na een eenmalige clip. */
  then?: string;
}

/** Rustpose voor stilstaande weergave (instelling uit, minder beweging, gepauzeerd, onbekend). */
export const DUCK_REST_CLIP = "Idle_Breathing";

/**
 * Expliciete koppeling toestand → animatieclip. Fout en Klaar spelen hun gebaar één keer en
 * keren dan terug naar rust, net als de ring en markering eromheen.
 */
export function duckClipFor(motion: AvatarMotion): DuckClipPlan {
  switch (motion) {
    case "rust":
      return { clip: "Idle_Breathing", loop: true };
    case "bezig":
      return { clip: "Agent_Working", loop: true };
    case "wacht":
      return { clip: "Agent_Waiting", loop: true };
    case "fout":
      return { clip: "Agent_Warning", loop: false, then: "Idle_Breathing" };
    case "voltooid":
      return { clip: "Agent_Success", loop: false, then: "Idle_Breathing" };
    case "gepauzeerd":
    case "neutraal":
      return { clip: DUCK_REST_CLIP, loop: true };
  }
}

/** Gepauzeerd en neutraal bewegen nooit, ook niet als animaties aan staan. */
export function duckMoves(motion: AvatarMotion, animated: boolean): boolean {
  return animated && motion !== "gepauzeerd" && motion !== "neutraal";
}
