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

/**
 * B240/B245 (Harness 2.0, "één ingang"): gedeelde wegwijzer — zelfde regels als `crates/arnet-core/src/intentie.rs`.
 * Gebruikt door `ariaActies.ts` (zodat lokale patronen nooit een kernvraag kapen) en de demo-backend in `mock.ts`.
 */
export type IntentTopic = "facturen" | "verkoop" | "goedkeuringen" | "taken" | "logboek" | "automatiseringen";
export type IntentPeriod = "vandaag" | "week" | "maand";
export type IntentRoute =
  | { kind: "wie_doet_wat" }
  | { kind: "data_vraag"; onderwerp: IntentTopic; periode: IntentPeriod }
  /** Open vraag over een bekend onderwerp: naar de AI (in de kern `Overig`), en nooit een schermopdracht ("weer laag" is geen weer). */
  | { kind: "open_vraag" }
  | { kind: "overig" };

const WIE_DOET_WAT = [
  "wie doet wat", "wie is verantwoordelijk", "wie zijn verantwoordelijk", "welke agent doet", "welke agents doen", "wie zit er in mijn team",
  "wie zitten er in mijn team", "wie zijn mijn agents", "wat doen mijn agents", "wie van het team doet", "wie doet er wat",
  "who does what", "who is responsible", "who's responsible", "which agent does", "who is on my team", "who's on my team", "what do my agents do",
];
const STRATEGY_OR_HOWTO = [
  "hoe krijg", "hoe kan", "hoe moet", "hoe maak", "hoe verhoog", "hoe verbeter", "hoe bouw",
  "how do i", "how can i", "how to ", "how should", "how do we",
  "tips voor", "ideeen voor", "ideeën voor", "advies over",
];
/** FastPath fase 3: open vragen (waarom, mening, advies) zijn geen vraag naar de stand. Zelfde lijst als `OPEN_VRAAG` in de kern. */
const OPEN_VRAAG = [
  "waarom", "hoezo", "hoe komt", "hoe kwam", "waardoor", "hoe schrijf", "hoe stuur", "hoe werkt", "hoe werken", "hoe zorg", "hoe zou", "hoe doe ik", "hoe doe je", "hoe begin", "hoe voer",
  "wat vind", "wat denk", "wat raad", "wat zou", "wat als", "wat moet ik doen", "wat betekent", "wat zijn goede", "wat is een ", "goed genoeg", "voldoende om",
  "why", "how come", "how does a ", "how does an ", "how would", "what do you think", "what would", "what if", "what is a ", "what are good", "good enough", "enough to",
];
const vanafWoord = (t: string, deel: string) => {
  for (let i = t.indexOf(deel); i >= 0; i = t.indexOf(deel, i + 1)) if (i === 0 || !/[\p{L}\p{N}]/u.test(t[i - 1])) return true;
  return false;
};
const FILE_SEARCH_PREFIX = ["waar is ", "waar staat ", "zoek ", "vind ", "find ", "search ", "open "];
const COMPOUND_COMMAND = [
  " en maak ", " en stuur ", " en verstuur ", " en schrijf ", " en zet ",
  " and create ", " and send ", " and make ", " and write ", " and set ",
];
const QUESTION_FIRST = new Set(["hoe", "hoeveel", "wat", "welke", "wanneer", "staan", "zijn", "is", "how", "what", "which", "when", "are"]);
const COMMAND_FIRST = new Set(["maak", "stuur", "verstuur", "schrijf", "zet", "pas", "create", "send", "write", "make", "set"]);

export function routeIntent(text: string): IntentRoute {
  const t = text.trim().toLowerCase();
  if (WIE_DOET_WAT.some((p) => t.includes(p))) return { kind: "wie_doet_wat" };
  if (
    STRATEGY_OR_HOWTO.some((p) => t.includes(p)) ||
    FILE_SEARCH_PREFIX.some((p) => t.startsWith(p)) ||
    COMPOUND_COMMAND.some((p) => t.includes(p))
  ) {
    return { kind: "overig" };
  }
  const words = t.split(/[^\p{L}\p{N}]+/u).filter(Boolean);
  const first = words[0] ?? "";
  const question = text.trimEnd().endsWith("?") || QUESTION_FIRST.has(first);
  const command = COMMAND_FIRST.has(first);
  if (!question || command) return { kind: "overig" };
  const has = (list: string[]) => words.some((w) => list.some((k) => w.startsWith(k)));
  let onderwerp: IntentTopic;
  if (has(["factu", "invoice"])) onderwerp = "facturen";
  else if (has(["verkoop", "verkocht", "omzet", "bestelling", "sales", "revenue", "orders"])) onderwerp = "verkoop";
  else if (has(["goedkeuring", "approval"])) onderwerp = "goedkeuringen";
  else if (has(["taken", "taak", "tasks"])) onderwerp = "taken";
  else if (has(["logboek"])) onderwerp = "logboek";
  else if (has(["automatiser", "automation", "routine", "voorraadsync"])) onderwerp = "automatiseringen";
  else return { kind: "overig" };
  if (OPEN_VRAAG.some((p) => vanafWoord(t, p))) return { kind: "open_vraag" };
  const periode: IntentPeriod = has(["vandaag", "today"]) ? "vandaag" : has(["maand", "month"]) ? "maand" : "week";
  return { kind: "data_vraag", onderwerp, periode };
}

export const TEST_ROUTE_OVERIG = [
  "Maak een factuur voor Jansen van 50 euro",
  "Maak een automatisering voor elke ochtend",
  "Hoe maak ik een automatisering?",
  "Schrijf een post over de zomeractie",
  "Wat is het weer in Utrecht?",
  "Hoi",
  "Ja",
  "Verkoop meer!",
  "Hoe krijg ik meer verkoop?",
  "How can I increase sales of my best-selling product?",
  "Hoe staan de facturen en maak een concept",
  "Waar is de factuur van Jansen?",
];

/** Zelfde testzinnen als `TEST_OPEN_VRAAG` in de kern. */
export const TEST_OPEN_VRAAG = [
  "waarom daalt mijn omzet?", "hoe komt het dat mijn omzet daalt?", "wat vind je van mijn verkoop?", "is mijn omzet goed genoeg om iemand aan te nemen?",
  "wat zijn goede taken voor een stagiair?", "hoe schrijf ik een factuur?", "Hoe werkt een factuur?", "Wat betekent omzet?", "Wat zou jij doen aan mijn verkoop?", "wat is een factuur?",
  "Why are my sales down?", "What do you think of my revenue?", "How does an invoice work?", "Weet je waarom de verkoop vandaag laag is?", "Wat als mijn omzet halveert?", "Is my revenue good enough to hire?",
  "Waarom is de verkoop weer laag vandaag?", "Hoe komt het dat de verkoop weer lager is?", "Waarom lukt het ophalen van mijn bestellingen niet?", "Hoe werkt het ophalen van bestellingen?", "Why did the sync of my orders fail?",
];

/**
 * B320: verwijst een bericht terug naar iets eerder in het gesprek ("zoek dat op internet", "zijn die uitverkocht?")?
 * Dan hoort het bij de AI die het gesprek kent, niet bij een vaste route die alleen naar deze zin kijkt.
 * Zelfde regels en testzinnen als `intentie::verwijst_terug` in de kern; pas ze samen aan.
 */
export function refersBack(text: string): boolean {
  const ALTIJD = ["daarvan", "daarover", "daarmee", "daaruit", "hiervan", "hierover", "ervan", "erover", "eraan", "daarnaar"];
  const VERWIJS = ["dat", "die", "dit", "deze", "that", "those", "these", "this", "it", "them"];
  const START = [
    "zoek", "vind", "open", "toon", "lees", "zijn", "is", "kost", "kosten", "heeft", "hebben", "wat", "hoeveel", "waar", "wanneer",
    "welke", "search", "find", "look", "show", "read", "are", "does", "do", "what", "how", "where", "when", "which", "google",
  ];
  const NA_HET = ["op", "online", "na", "maar", "ook", "nog", "even", "eens", "up"];
  const VOORZETSEL = ["naar", "over", "for", "about", "van", "of"];
  const words = text.toLowerCase().split(/[^\p{L}\p{N}]+/u).filter(Boolean);
  while (words.length && ["en", "and", "ok", "oke", "okay"].includes(words[0])) words.shift();
  if (!words.length) return false;
  if (words.length <= 2 && words.every((w) => VERWIJS.includes(w) || w === "het" || w === "ook")) return true;
  if (words.some((w) => ALTIJD.includes(w))) return true;
  if (START.includes(words[0])) {
    for (let i = 1; i < Math.min(words.length, 3); i++) {
      const next = words[i + 1];
      if (VERWIJS.includes(words[i]) || (words[i] === "het" && (next === undefined || NA_HET.includes(next)))) return true;
    }
  }
  return words.some((w, i) => i + 1 < words.length && VOORZETSEL.includes(w) && VERWIJS.includes(words[i + 1]));
}

export const TEST_VERWIJST = [
  "zoek dat op internet", "zoek het op internet", "zoek dat op", "zoek die op google", "zoek op internet naar dat idee",
  "zoek meer informatie daarover", "waar staat dat", "Zijn die uitverkocht?", "kost dat minder dan 20 euro?", "En die?",
  "en hoeveel kost die?", "search that on the web", "look it up online", "what does it cost?", "welke van die producten zijn uitverkocht?",
  "Wat is het?",
];

export const TEST_VERWIJST_NIET = [
  "zoek de factuur van Jansen", "zoek op internet naar racefietsen", "welke producten kosten minder dan 10 euro?", "is bestelling #1002 betaald?",
  "zoek het rapport van mei", "wat is het weer in Utrecht?", "hoeveel producten hebben we die minder dan 10 euro kosten?", "wat kost de blauwe muts?",
  "ik denk dat de mutsen op zijn", "open Downloads", "Wie doet wat in mijn team?", "Hoe gaat het?", "is het weer morgen goed?", "Hoi",
];
