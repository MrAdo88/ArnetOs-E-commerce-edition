// Agentportretten (B74): één centrale lijst van agent-ID → lokaal bestand en vaste animatiefase.
// De bestanden staan in public/agents/ en worden meegeleverd met de app: geen externe URL's.
// Gemaakt met tools/avatars-uitsnijden.py uit branding/agents/origineel.png (aangeleverd door de founder).
// `file: null` = nog geen portret; dan tekent het component een eenvoudige figuur.

export interface AvatarAsset {
  /** Bestandsnaam in public/agents/, of null zolang er geen portret is. */
  file: string | null;
  /** Vaste startverschuiving van de rustbeweging (seconden), zodat avatars niet synchroon bewegen. */
  phase: number;
  /** Duur van één rustbeweging (seconden); licht verschillend per agent. */
  period: number;
  /** Kleuren van de reservefiguur (zonder portret). */
  hue: [string, string];
}

/** De 13 bedrijfsagents met een personage (ID's zoals in arnet-core/db.rs). */
export const AGENT_AVATARS: Record<string, AvatarAsset> = {
  marketing: { file: "marketing.webp", phase: 0.0, period: 7.0, hue: ["#f472b6", "#7c3aed"] },
  dropshipping: { file: "dropshipping.webp", phase: 1.3, period: 7.6, hue: ["#22d3ee", "#0e7490"] },
  ceo: { file: "ceo.webp", phase: 2.6, period: 8.2, hue: ["#60a5fa", "#1d4ed8"] },
  creative: { file: "creative.webp", phase: 3.9, period: 6.8, hue: ["#facc15", "#a16207"] },
  growth: { file: "growth.webp", phase: 0.7, period: 7.3, hue: ["#34d399", "#047857"] },
  assistent: { file: "assistent.webp", phase: 2.0, period: 7.9, hue: ["#a78bfa", "#5b21b6"] },
  klantenservice: { file: "klantenservice.webp", phase: 3.3, period: 6.6, hue: ["#fb7185", "#be123c"] },
  facturatie: { file: "facturatie.webp", phase: 4.6, period: 8.4, hue: ["#38bdf8", "#0369a1"] },
  boekhouding: { file: "boekhouding.webp", phase: 1.0, period: 7.1, hue: ["#fb923c", "#c2410c"] },
  finance: { file: "finance.webp", phase: 2.3, period: 7.7, hue: ["#4ade80", "#15803d"] },
  shopify: { file: "shopify.webp", phase: 3.6, period: 6.9, hue: ["#a3e635", "#4d7c0f"] },
  video: { file: "video.webp", phase: 4.9, period: 8.0, hue: ["#f87171", "#b91c1c"] },
  stream: { file: "stream.webp", phase: 0.4, period: 7.4, hue: ["#c084fc", "#7e22ce"] },
};

const OTHER_HUES: [string, string][] = [
  ["#94a3b8", "#334155"],
  ["#67e8f9", "#155e75"],
  ["#fda4af", "#9f1239"],
];

/** Portret en fase voor elke agent; agents zonder personage (bijv. engineering) krijgen een rustige reserve. */
export function avatarFor(agentId: string): AvatarAsset {
  const known = AGENT_AVATARS[agentId];
  if (known) return known;
  let h = 0;
  for (const c of agentId) h = (h * 31 + c.charCodeAt(0)) >>> 0;
  return { file: null, phase: (h % 50) / 10, period: 7 + (h % 15) / 10, hue: OTHER_HUES[h % OTHER_HUES.length] };
}

/** Toestanden van een agent zoals de app ze bepaalt (zie agentState in components/AgentAvatar.tsx). */
export type AgentStatus = "bezig" | "wacht" | "letop" | "rust" | "gepauzeerd" | "voltooid";

/** Hoe een avatar beweegt. "neutraal" = stil, zonder markering (onbekende toestand). */
export type AvatarMotion = "rust" | "bezig" | "wacht" | "fout" | "voltooid" | "gepauzeerd" | "neutraal";

/** Expliciete koppeling toestand → beweging; alles wat onbekend is, blijft neutraal. */
export function avatarMotion(status: string | null | undefined): AvatarMotion {
  switch (status) {
    case "rust":
      return "rust";
    case "bezig":
      return "bezig";
    case "wacht":
      return "wacht";
    case "letop":
      return "fout";
    case "voltooid":
      return "voltooid";
    case "gepauzeerd":
      return "gepauzeerd";
    default:
      return "neutraal";
  }
}
