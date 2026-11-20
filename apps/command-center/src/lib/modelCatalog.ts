/**
 * Modelkiezer (B190): de lijst komt ALTIJD uit echte ontdekking (Ollama /api/tags of /models bij de aanbieder,
 * met de sleutel van de gebruiker, dus alleen modellen waar die toegang toe heeft). Hier staan alleen de
 * ARNET-regels om die echte namen in te delen. Categorieën zijn een schatting op de modelnaam; dat staat ook
 * zo in het scherm. Er wordt hier nooit een model verzonnen of een prijs genoemd.
 */

export type ModelCategory = "aanbevolen" | "snel" | "slim" | "lokaal" | "premium" | "code" | "spraak" | "alle";

export const MODEL_TABS: [ModelCategory, string][] = [
  ["aanbevolen", "Aanbevolen"],
  ["snel", "Snel"],
  ["slim", "Slim"],
  ["lokaal", "Gratis / lokaal"],
  ["premium", "Premium"],
  ["code", "Code"],
  ["spraak", "Spraak"],
  ["alle", "Alle"],
];

export interface ModelInfo {
  id: string;
  /** Categorieën (zonder "alle"). */
  tags: ModelCategory[];
  /** Geschikt om mee te chatten (embeddings, moderatie, beeld en dergelijke niet). */
  chat: boolean;
  /** Aanbevolen voor ARIA bij deze aanbieder (eerste treffer uit de voorkeurslijst). */
  recommended: boolean;
  /** Gratis op deze computer (Ollama) of kosten per gebruik bij de aanbieder. */
  cost: "gratis" | "per-gebruik" | "eigen-server";
}

const NOT_CHAT = /(embed|moderation|dall-e|gpt-image|imagen|tts-|whisper|search-|davinci|babbage|rerank|guard|similarity|text-embedding)/i;
const FAST = /(mini|flash|haiku|small|nano|lite|instant|turbo|:?[0-3](\.\d)?b\b|[-:]7b|8b\b|1\.5b)/i;
const SMART = /(opus|sonnet|gpt-4o(?!-mini)|gpt-4\.1(?!-mini|-nano)|gpt-(?:[5-9]|\d{2})(?:\.\d+)?(?![\w.]*-(?:mini|nano))|\bo[134](-|$)|-pro\b|pro-|large|70b|72b|405b|reason|-r1|r1:|qwq|grok-[34](?!-mini))/i;
const CODE = /(code|coder|codestral|devstral|starcoder)/i;
const VOICE = /(whisper|tts|audio|voice|realtime|speech)/i;

/** Voorkeur per aanbieder: het eerste model in de echte lijst dat hierop past, heet "Aanbevolen voor ARIA". */
const PREFER: Record<string, RegExp[]> = {
  ollama: [/^qwen2\.5:7b/i, /^qwen3/i, /^qwen2\.5/i, /^llama3\.[12]/i, /^llama3/i, /^mistral/i, /^gemma/i],
  openai: [/^gpt-4o-mini$/i, /^gpt-4\.1-mini/i, /^gpt-4o$/i],
  anthropic: [/sonnet/i, /haiku/i],
  gemini: [/flash(?!-lite)/i, /pro/i],
  mistral: [/mistral-small-latest/i, /mistral-small/i, /mistral-medium/i],
  groq: [/llama-3\.3-70b/i, /llama/i],
  openrouter: [/sonnet/i, /gpt-4o-mini/i, /llama-3\.3-70b/i],
  deepseek: [/deepseek-chat/i],
  xai: [/grok-[34]$/i, /grok/i],
};

/** Naam van een model in de lijst van een aanbieder (OpenAI en Gemini geven soms "models/…"). */
export const cleanModelId = (id: string): string => id.replace(/^models\//, "").trim();

export function classifyModels(provider: string, ids: string[]): ModelInfo[] {
  const unique = [...new Set(ids.map(cleanModelId).filter(Boolean))];
  const local = provider === "ollama";
  const prefs = PREFER[provider] ?? [];
  let pick: string | null = null;
  for (const re of prefs) {
    pick = unique.find((id) => re.test(id) && !NOT_CHAT.test(id)) ?? null;
    if (pick) break;
  }
  if (!pick && local) pick = unique.find((id) => !NOT_CHAT.test(id)) ?? null;
  return unique.map((id) => {
    const voice = VOICE.test(id);
    const chat = !NOT_CHAT.test(id) || voice;
    const tags: ModelCategory[] = [];
    if (id === pick) tags.push("aanbevolen");
    if (FAST.test(id)) tags.push("snel");
    if (SMART.test(id)) tags.push("slim");
    if (local) tags.push("lokaal");
    if (!local && SMART.test(id)) tags.push("premium");
    if (CODE.test(id)) tags.push("code");
    if (voice) tags.push("spraak");
    return { id, tags, chat, recommended: id === pick, cost: local ? "gratis" : provider === "compatibel" ? "eigen-server" : "per-gebruik" };
  });
}

/** Modellen voor een tabblad: chatmodellen eerst, aanbevolen bovenaan; "Alle" toont ook de niet-chatmodellen. */
export function modelsFor(tab: ModelCategory, models: ModelInfo[]): ModelInfo[] {
  const list = tab === "alle" ? models : models.filter((m) => m.tags.includes(tab) && (m.chat || tab === "spraak"));
  return [...list].sort((a, b) => Number(b.recommended) - Number(a.recommended) || Number(b.chat) - Number(a.chat) || a.id.localeCompare(b.id));
}
