import { Plug } from "lucide-react";

/** Curated local third-party logos. No third-party requests at runtime. */
const ICONS: Readonly<Record<string, string>> = {
  google: "google", microsoft: "microsoft", meta: "meta",
  facebook: "facebook", instagram: "instagram", notion: "notion",
  shopify: "shopify", zapier: "zapier", make: "make", n8n: "n8n",
  ollama: "ollama", openai: "openai", anthropic: "claude",
  claude: "claude", chatgpt: "openai", gemini: "gemini",
  mistral: "mistral", openrouter: "openrouter", groq: "groq",
  deepseek: "deepseek", xai: "grok", grok: "grok",
  perplexity: "perplexity", copilot: "copilot",
};

/** Decorative brand identification; adjacent text remains the accessible label. */
export function BrandIcon({ name, size = 22 }: { name: string; size?: number }) {
  const filename = ICONS[name];
  return (
    <span className="brand-logo" style={{ width: size + 12, height: size + 12 }} aria-hidden="true">
      {filename
        ? <img src={`/brand-icons/${filename}.svg`} width={size} height={size} alt="" loading="lazy" />
        : <Plug size={size} />}
    </span>
  );
}
