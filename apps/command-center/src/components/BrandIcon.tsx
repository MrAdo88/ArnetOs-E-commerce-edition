import { Plug } from "lucide-react";

/**
 * Officiële logo's van andere software (B95), lokaal meegeleverd: tijdens gebruik wordt niets van
 * internet gehaald. Herkomst en licenties: docs/BRAND-ICONS-LICENSE.md. Een logo betekent geen
 * samenwerking met dat merk. Eigen ARNET-onderdelen houden hun eigen iconen.
 */
const ICONS: Readonly<Record<string, string>> = {
  google: "google", gmail: "gmail", microsoft: "microsoft", outlook: "microsoft", meta: "meta",
  facebook: "facebook", instagram: "instagram", notion: "notion",
  shopify: "shopify", zapier: "zapier", make: "make", n8n: "n8n",
  ollama: "ollama", openai: "openai", anthropic: "claude",
  claude: "claude", chatgpt: "openai", gemini: "gemini",
  mistral: "mistral", openrouter: "openrouter", groq: "groq",
  deepseek: "deepseek", xai: "grok", grok: "grok",
  perplexity: "perplexity", copilot: "copilot",
  slack: "slack", trello: "trello", github: "github", discord: "discord", apple: "apple",
  // B99: koppelingen in de integratieconsole
  twitch: "twitch", youtube: "youtube", tiktok: "tiktok", pinterest: "pinterest", whatsapp: "whatsapp",
  googleanalytics: "googleanalytics", supabase: "supabase", obs: "obs",
};

/** Is er een echt logo voor deze software? */
export function hasBrandIcon(name: string): boolean {
  return name.toLowerCase() in ICONS;
}

/** Pad naar het logo, ook als de app niet vanaf "/" draait (Tauri, tests). */
export function brandIconSrc(name: string): string | null {
  const file = ICONS[name.toLowerCase()];
  return file ? `${import.meta.env.BASE_URL}brand-icons/${file}.svg` : null;
}

/** Decorative brand identification; adjacent text remains the accessible label. */
export function BrandIcon({ name, size = 22 }: { name: string; size?: number }) {
  // App-catalogus (B101): "catalog:<bestand>" = meegeleverd Simple Icons-logo; "mono:<Naam>" = eerste letter.
  if (name.startsWith("mono:")) {
    const label = name.slice(5);
    return (
      <span className="brand-logo brand-mono" style={{ width: size + 12, height: size + 12, fontSize: Math.round(size * 0.7), background: monoColor(label), ["--mono" as string]: monoColor(label) }} aria-hidden="true">
        {label.replace(/[^\p{L}\p{N}]/gu, "").slice(0, 1).toUpperCase() || "?"}
      </span>
    );
  }
  const src = name.startsWith("catalog:") && /^catalog:[a-z0-9]{1,60}$/.test(name) ? `${import.meta.env.BASE_URL}brand-icons/catalog/${name.slice(8)}.svg` : brandIconSrc(name);
  return (
    <span className="brand-logo" style={{ width: size + 12, height: size + 12 }} aria-hidden="true">
      {src ? <img src={src} width={size} height={size} alt="" loading="lazy" draggable={false} /> : <Plug size={size} />}
    </span>
  );
}

/** Vaste, rustige kleur per naam voor de letter-logo's (geen merkkleur verzinnen). */
function monoColor(label: string): string {
  let h = 0;
  for (const c of label) h = (h * 31 + c.charCodeAt(0)) % 360;
  return `hsl(${h} 45% 42%)`;
}
