/** ARIA's safe handoff to the n8n draft editor. This is only a proposal, never an API call. */
export interface N8nDraft { name: string; purpose: string }

const INTENT = /\b(?:maak|maken|aanmaken|bouw|bouwen|ontwerp|ontwerpen|configureer|opzetten|create|build|design|set up)\b/i;
const OBJECT = /\b(?:workflow|werkstroom|automatisering|automation)\b/i;
const PROVIDER = /\bn8n\b/i;

/** Only intercept an explicit request to build a *named n8n workflow*. Questions aren't commands. */
export function parseN8nDraftRequest(input: string): N8nDraft | null {
  const raw = input.trim().replace(/\s+/g, " ");
  if (raw.length < 15 || raw.length > 1000) return null;
  if (!PROVIDER.test(raw) || !OBJECT.test(raw) || !INTENT.test(raw)) return null;
  if (/^(?:wat is|what is|waarom|how does|hoe werkt|leg uit|explain)\b/i.test(raw)) return null;
  const purpose = raw.replace(/^(?:hey\s+)?aria[,:]?\s*/i, "").trim();
  const name = "ARNET-ontwerp: " + purpose.slice(0, 96);
  return { name, purpose };
}
