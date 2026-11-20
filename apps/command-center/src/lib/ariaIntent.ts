/**
 * ARIA begrijpt een antwoord op haar eigen vraag (B211). Zelfde regels als `crates/arnet-core/src/intentie.rs`
 * (pas ze samen aan; de testzinnen staan in beide). Alleen gebruiken als er een openstaande ja/nee-vraag is:
 * zonder vraag is "goed" een gewoon antwoord en nooit toestemming. Twijfel of "ja, maar …" = "anders".
 */
export type Reply = "ja" | "nee" | "anders";

export function normalize(text: string): string {
  return text
    .toLowerCase()
    .replace(/[éèë]/g, "e")
    .replace(/ï/g, "i")
    .replace(/’/g, "'")
    .replace(/[^\p{L}\p{N}']+/gu, " ")
    .split(/\s+/)
    .filter(Boolean)
    .map((w) => {
      if (["oke", "okey", "okay", "okee", "okie", "k", "kk", "oki"].includes(w)) return "ok";
      if (["yess", "yes", "yeah", "yea", "yup", "yep", "ye"].includes(w)) return "yes";
      if (w === "dont") return "don't";
      if (w.length >= 2 && /^j[ja]*a$/.test(w) && /^[ja]+$/.test(w)) return "ja";
      if (w.length >= 3 && /^ne[ne]*$/.test(w)) return "nee";
      return w;
    })
    .join(" ");
}

const YES = [
  "ja", "jazeker", "ja zeker", "zeker", "zeker weten", "prima", "goed", "is goed", "dat is goed", "ok", "doe maar", "doe dat maar",
  "ga maar door", "ga door", "ga verder", "ga je gang", "akkoord", "klopt", "helemaal goed", "dat lijkt me goed", "lijkt me goed",
  "lijkt me prima", "graag", "ja graag", "natuurlijk", "uiteraard", "top", "perfect", "prima doe maar", "ja hoor", "is prima",
  "waarom niet", "geen probleem", "yes", "sure", "go ahead", "approved", "sounds good", "of course", "please do", "do it",
  "let's do it", "lets do it", "let's go", "go for it", "absolutely", "definitely", "fine", "alright", "all right", "right",
  "correct", "great", "why not", "no problem", "yes please", "please", "agreed", "موافق", "نعم", "حسنا", "تمام", "أكيد", "طيب",
];
const NO = [
  "nee", "neen", "nope", "liever niet", "laat maar", "niet doen", "doe maar niet", "annuleren", "annuleer", "stop", "stop maar",
  "afgekeurd", "nooit", "niet nu", "nu niet", "nog niet", "hoeft niet", "no", "nah", "don't", "do not", "cancel", "not now",
  "never mind", "nevermind", "no thanks", "no thank you", "rather not", "not yet", "skip", "لا", "كلا", "لا شكرا", "ليس الآن",
];
const BUT = ["maar", "behalve", "alleen", "eerst", "wacht", "but", "except", "only", "first", "wait", "instead", "لكن", "فقط", "بدلا"];
const DOUBT = ["misschien", "weet niet", "geen idee", "denk het niet", "twijfel", "maybe", "perhaps", "not sure", "don't know", "i guess", "ربما", "لا أعرف"];
const PRAISE = ["goed gedaan", "goed zo", "goed bezig", "bedankt", "dank je", "dankjewel", "thanks", "thank you", "good job", "well done", "nice", "شكرا"];

const startsWith = (t: string, p: string) => t === p || t.startsWith(`${p} `);
const contains = (t: string, p: string) => t === p || t.startsWith(`${p} `) || t.endsWith(` ${p}`) || t.includes(` ${p} `);

function hasCondition(t: string): boolean {
  let rest = ` ${t} `;
  for (const f of [" doe dat maar ", " doe maar ", " ga maar door ", " laat maar ", " stop maar ", " gewoon maar ", " eerst maar "]) rest = rest.split(f).join(" ");
  return BUT.some((b) => rest.includes(` ${b} `));
}

export function classifyReply(text: string): Reply {
  const t = normalize(text);
  if (!t || text.trimEnd().endsWith("?")) return "anders";
  const words = t.split(" ").length;
  if (DOUBT.some((d) => contains(t, d))) return "anders";
  if (["geen probleem", "waarom niet", "why not", "no problem", "no worries"].some((p) => contains(t, p))) return "ja";
  if (PRAISE.some((p) => startsWith(t, p))) return "anders";
  const negative = NO.some((n) => contains(t, n));
  const positive = YES.some((y) => startsWith(t, y));
  if (negative && NO.some((n) => startsWith(t, n))) return hasCondition(t) ? "anders" : "nee";
  if (positive && negative) return NO.some((n) => t.endsWith(n)) ? "nee" : "anders";
  if (negative) return words <= 6 ? "nee" : "anders";
  if (positive) return hasCondition(t) || words > 8 ? "anders" : "ja";
  return "anders";
}

// Zelfde testzinnen als intentie.rs (TEST_JA, TEST_NEE, TEST_ANDERS).
export const TEST_JA = [
  "Ja", "jazeker", "Zeker!", "Prima", "Goed", "Is goed", "Oké", "oke", "OK", "Doe maar", "Ga maar door", "Akkoord", "Klopt",
  "Helemaal goed", "Sounds good", "Yes", "Sure", "Go ahead", "Approved", "موافق", "نعم", "Prima, doe maar.", "Ja hoor, ga je gang.",
  "Dat lijkt me goed.", "Yes, please.", "jaaa", "geen probleem", "ok doe maar",
];
export const TEST_NEE = [
  "Nee", "Nope", "Liever niet", "Laat maar", "Niet doen", "Annuleren", "Stop maar", "Afgekeurd", "No", "Don't", "Cancel",
  "Not now", "لا", "Nee, laat maar.", "ok, laat maar",
];
export const TEST_ANDERS = [
  "Ja, maar alleen de eerste", "Misschien", "Wat bedoel je?", "Hoe gaat het met je?", "Yes but only for Instagram",
  "Wat is het weer in Utrecht", "Hoi", "Bedankt, goed gedaan", "I don't know", "Zet eerst de prijzen goed en daarna pas de foto's",
];
