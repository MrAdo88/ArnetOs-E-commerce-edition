/** ARIA's safe handoff to the n8n draft editor. This is only a proposal, never an API call. */
export interface N8nDraft { name: string; purpose: string }

const INTENT = /\b(?:maak|maken|aanmaken|bouw|bouwen|ontwerp|ontwerpen|configureer|opzetten|create|build|design|set up)\b/i;
const OBJECT = /\b(?:workflow|werkstroom|automatisering|automation)\b/i;
const PROVIDER = /\bn8n\b/i;
// Never turn an explicit refusal into a workflow proposal. Check the negation
// near the action verb, not anywhere in the text: "zonder e-mail" is valid.
const NEGATED_INTENT = /\b(?:do\s+not|don't|dont|never|niet|geen)\s+(?:please\s+)?(?:maak|maken|aanmaken|bouw|bouwen|ontwerp|ontwerpen|configureer|opzetten|create|build|design|set up)\b|\b(?:maak|maken|aanmaken|bouw|bouwen|ontwerp|ontwerpen|configureer|opzetten|create|build|design|set up)\s+(?:(?:alsjeblieft|please)\s+)?(?:geen|niet|no|not|never)\b|\b(?:i\s+(?:do\s+not|don't|dont)\s+want|ik\s+wil\s+niet)\b/i;

/** Only intercept an explicit request to build a *named n8n workflow*. Questions aren't commands. */
export function parseN8nDraftRequest(input: string): N8nDraft | null {
  const raw = input.trim().replace(/\s+/g, " ");
  if (raw.length < 15 || raw.length > 1000) return null;
  if (!PROVIDER.test(raw) || !OBJECT.test(raw) || !INTENT.test(raw)) return null;
  if (/^(?:wat is|what is|waarom|how does|hoe werkt|leg uit|explain)\b/i.test(raw)) return null;
  if (NEGATED_INTENT.test(raw)) return null;
  const purpose = raw.replace(/^(?:hey\s+)?aria[,:]?\s*/i, "").trim();
  const name = "ARNET-ontwerp: " + purpose.slice(0, 96);
  return { name, purpose };
}
