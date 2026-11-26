import type { LibraryVoice, VoiceLibraryOverview, VoiceLibraryProfile, VoiceModelInfo, VoiceOpts, VoiceRoute, Weergave } from "./types";
import DATA from "../../../../crates/arnet-core/data/stemmen.json";

/**
 * Voice Library (B178): dezelfde regels als `crates/arnet-core/src/stembibliotheek.rs`. Profielen en
 * modellen komen uit hetzelfde databestand als in de kern. In de echte app maakt de kern het overzicht;
 * de spraakbalk gebruikt `voiceOptsFor` om de gekozen ElevenLabs-stem mee te sturen.
 */

export const LIB_PROFILES = DATA.profiles as VoiceLibraryProfile[];
export const LIB_MODELS = DATA.models as VoiceModelInfo[];
export const LIB_LANGS = ["nl", "en", "ar"] as const;
export const DEFAULT_LIBRARY_VOICE: LibraryVoice = { elevenlabs_voice_id: "", model: "", stability: 0.5, similarity: 0.75, style: 0, local_voice: "" };
export const DOCUMENTARY_TEST =
  "Het begon als een doodgewone avond. Niemand vermoedde op dat moment wat er enkele uren later zou gebeuren. Maar één klein detail veranderde uiteindelijk het hele onderzoek.";
const NO_IMITATION = " Original voice: avoid the recognizable vocal identity of any real broadcaster, actor or public figure.";

export const designPrompt = (p: VoiceLibraryProfile) => (p.design_prompt.includes("recognizable vocal identity") ? p.design_prompt : `${p.design_prompt}${NO_IMITATION}`);

/** Beste gratis lokale stem (Piper) voor dit profiel en deze taal; null als die niet bestaat. */
export function localVoice(p: VoiceLibraryProfile, lang: string): string | null {
  if (lang === "nl" && p.gender === "man") return p.id === "voice_01" || p.id === "voice_07" ? "nl_NL-pim-medium" : "nl_NL-ronnie-medium";
  if (lang === "nl") return "nl_BE-nathalie-medium";
  if (lang === "en" && p.gender === "man") return "en_US-joe-medium";
  if (lang === "en" && p.gender === "vrouw") return "en_GB-cori-medium";
  return null;
}

export function route(p: VoiceLibraryProfile, lang: string, cfg: LibraryVoice, elReady: string | null, installed: string[]): VoiceRoute {
  const model = cfg.model || p.model;
  const elLang = LIB_MODELS.some((m) => m.id === model && m.languages.includes(lang));
  if (cfg.elevenlabs_voice_id && elLang && elReady === null) return { provider: "elevenlabs", voice: cfg.elevenlabs_voice_id, model, reason: "ElevenLabs (betaald, door jou ingesteld)" };
  const whyNot = !cfg.elevenlabs_voice_id ? "geen ElevenLabs-stem ingesteld" : (elReady ?? "taal niet ondersteund door dit model");
  const local =
    cfg.local_voice ||
    (lang === "ar"
      ? installed.includes(p.gender === "man" ? "supertonic-m1" : "supertonic-f1")
        ? p.gender === "man"
          ? "supertonic-m1"
          : "supertonic-f1"
        : null
      : localVoice(p, lang));
  if (local && installed.includes(local)) return { provider: "lokaal", voice: local, model: "", reason: `Gratis lokale stem (${whyNot})` };
  if (local) return { provider: "geen", voice: "", model: "", reason: `Lokale stem ${local} is nog niet geïnstalleerd (${whyNot})` };
  return { provider: "geen", voice: "", model: "", reason: `Geen gratis lokale stem voor deze taal en dit profiel (${whyNot})` };
}

/** Overzicht zoals stembibliotheek::overview (voor de demo-backend). */
export function buildOverview(w: Weergave, elReady: string | null, hasKey: boolean, installed: string[], monthChars: number, maxChars: number, engine: string): VoiceLibraryOverview {
  return {
    models: LIB_MODELS,
    profiles: LIB_PROFILES.map((profile) => {
      const settings = { ...DEFAULT_LIBRARY_VOICE, ...(w.voice_library?.[profile.id] ?? {}) };
      return {
        profile,
        design_prompt: designPrompt(profile),
        settings,
        routes: LIB_LANGS.map((l) => [l, route(profile, l, settings, elReady, installed)] as [string, VoiceRoute]),
        rights:
          "Lokaal: vrije licentie, gratis en ook voor klanten bruikbaar. ElevenLabs: een stem in jouw eigen account; commercieel gebruik hangt af van je ElevenLabs-abonnement. Controleer dat vóór je de stem aan klanten levert; ARNET levert geen ElevenLabs-stem mee.",
      };
    }),
    elevenlabs_blocked: elReady,
    has_key: hasKey,
    month_chars: monthChars,
    max_chars: maxChars,
    default_profile: w.voice_default ?? "",
    local_engine: engine,
    not_supported: ["Toonhoogte: kan bij Piper, Mac-stemmen en ElevenLabs niet worden ingesteld.", "Arabisch lokaal: er is geen Piper-stem met een vrije licentie; Arabisch kan alleen via ElevenLabs."],
  };
}

/** Welk stemprofiel hoort bij deze agent ("" = geen: zoals voorheen). */
export const profileFor = (w: Weergave, agentId: string) => w.voice_profiles?.[agentId]?.library || w.voice_default || "";

/** ElevenLabs-stem en instellingen voor deze agent, of null (dan de algemene stem-ID zoals voorheen). */
export function voiceOptsFor(w: Weergave, agentId: string): VoiceOpts | null {
  const id = profileFor(w, agentId);
  const p = LIB_PROFILES.find((x) => x.id === id);
  const cfg = id ? w.voice_library?.[id] : undefined;
  if (!p || !cfg?.elevenlabs_voice_id) return null;
  return { voice_id: cfg.elevenlabs_voice_id, model: cfg.model || p.model, stability: cfg.stability, similarity: cfg.similarity, style: cfg.style };
}

/** Gratis lokale stem voor deze agent en taal uit zijn profiel, of "" (dan de gekozen/automatische stem). */
export function localFor(w: Weergave, agentId: string, lang: string): string {
  const id = profileFor(w, agentId);
  const p = LIB_PROFILES.find((x) => x.id === id);
  if (!p) return "";
  return w.voice_library?.[id]?.local_voice || localVoice(p, lang) || "";
}
