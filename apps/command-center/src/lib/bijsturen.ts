// Fase D (ronde 3): ARIA leert van bijsturen in de chat. Zelfde regels als `crates/arnet-core/src/bijsturen.rs`
// (de demo-backend volgt de kern): "ik bedoelde …" met iets bruikbaars erna, of vrijwel dezelfde vraag binnen
// KORT_MINUTEN minuten met een paar woorden erbij. Alleen een voorstel (wacht op ja); niets verzonnen.

export const KORT_MINUTEN = 10;
/** Review M4: zo lang na de vorige vraag telt "ik bedoelde …" nog als correctie. */
export const CORRECTIE_MINUTEN = 30;
const VRAAGWOORDEN = new Set([
  "wat", "hoe", "hoeveel", "waar", "wanneer", "waarom", "welke", "welk", "wie", "kun", "kan", "kunnen", "wil", "mag", "moet", "is", "zijn",
  "heb", "heeft", "hebben", "what", "how", "where", "when", "why", "which", "who", "can", "could", "would", "will", "do", "does", "did",
  "are", "should", "shall", "may",
]);
// Review K9: alleen deze woorden met een hoofdletter midden in een zin zijn geen mogelijke naam van een klant of persoon.
const NAMEN_TOEGESTAAN = new Set([
  "instagram", "facebook", "tiktok", "shopify", "whatsapp", "youtube", "pinterest", "google", "linkedin", "bol", "bol.com", "amazon",
  "woocommerce", "etsy", "meta", "aria", "arnet", "x", "i", "ik", "nederland", "belgië", "belgie", "europa", "january", "february",
  "march", "april", "may", "june", "july", "august", "september", "october", "november", "december", "monday", "tuesday",
  "wednesday", "thursday", "friday", "saturday", "sunday", "black", "cyber", "kerst", "pasen", "sinterklaas",
]);

export type Bijsturing = { soort: "correctie"; bedoeld: string } | { soort: "herhaling"; erbij: string[] };

const KOPPEN = [
  "wat ik bedoelde was", "wat ik bedoel is", "what i meant was", "what i mean is", "ik bedoelde eigenlijk", "ik bedoel eigenlijk",
  "i actually meant", "ik bedoelde", "ik bedoel", "i meant", "i mean",
];
const AANLOOP = ["nee", "neen", "no", "nope", "sorry", "excuus", "oeps", "oh", "nou", "nah"];
const LEEG = new Set([
  "het", "een", "dat", "dit", "die", "deze", "niet", "wel", "geen", "ook", "maar", "eigenlijk", "gewoon", "juist", "anders", "iets",
  "niets", "goed", "echt", "sorry", "jij", "jou", "dus", "nou", "toch", "zoals", "wat", "mij", "mijn", "was", "ben", "bedoel",
  "bedoelde", "precies", "helemaal", "meer", "minder", "hier", "daar", "zei", "zeg", "zo'n", "van", "had", "voor", "met", "naar",
  "uit", "the", "that", "this", "not", "like", "just", "something", "nothing", "else", "actually", "what", "you", "mean", "meant",
  "really", "thing", "and", "but", "said", "say", "all", "for", "with", "from",
]);
const ONTKENNING = new Set(["niet", "geen", "nooit", "not", "no", "never", "zonder", "without"]);
// Zelfde sleutelpatronen als `geheugen::looks_secret`.
const GEHEIM = ["sk-", "sk_live", "ghp_", "github_pat_", "xoxb-", "akia", "-----begin", "shpat_", "shpss_", "wachtwoord:", "password:", "api key:", "api-sleutel:"];

const woorden = (s: string) => s.toLowerCase().split(/[^\p{L}\p{N}']+/u).filter(Boolean);
const inhoud = (s: string) => woorden(s).filter((w) => [...w].length >= 3 && !LEEG.has(w));

function naKop(s: string, kop: string): string | null {
  if (s.length < kop.length || s.slice(0, kop.length).toLowerCase() !== kop) return null;
  const rest = s.slice(kop.length);
  return /^[\p{L}\p{N}]/u.test(rest) ? null : rest;
}

function gevoelig(s: string): boolean {
  let cijfers = 0;
  for (const c of s) {
    if (/[0-9]/.test(c)) {
      if (++cijfers >= 6) return true;
    } else if (!" .-".includes(c)) cijfers = 0;
  }
  const l = s.toLowerCase();
  return s.includes("@") || GEHEIM.some((g) => l.includes(g)) || eigennaam(s);
}

function eigennaam(s: string): boolean {
  let zinsbegin = true;
  for (const w of s.split(/\s+/).filter(Boolean)) {
    const schoon = w.replace(/^[^\p{L}\p{N}.]+|[^\p{L}\p{N}.]+$/gu, "").replace(/\.+$/, "");
    const eerste = [...schoon][0] ?? "";
    const hoofdletter = eerste !== "" && eerste !== eerste.toLowerCase() && eerste === eerste.toUpperCase();
    if (hoofdletter && !zinsbegin && !NAMEN_TOEGESTAAN.has(schoon.toLowerCase())) return true;
    zinsbegin = /[.!?:]$/.test(w) || !/[\p{L}\p{N}]/u.test(w);
  }
  return false;
}

/** "Ik bedoelde …": wat er bedoeld werd, of null (geen correctie of niets bruikbaars). */
export function correctie(text: string): string | null {
  let s = text.trim();
  for (let i = 0; i < 2; i++) {
    const rest = AANLOOP.map((a) => naKop(s, a)).find((r) => r !== null);
    if (rest !== undefined && rest !== null) s = rest.replace(/^[\s,!.;:-]+/, "");
  }
  const rest = KOPPEN.map((k) => naKop(s, k)).find((r) => r !== null);
  if (rest === undefined || rest === null) return null;
  const bedoeld = rest.replace(/^[\s,:;\-…]+/, "").replace(/[\s.!?…]+$/, "").replace(/^["'“”]+|["'“”]+$/g, "").trim();
  const ws = woorden(bedoeld);
  const watKorter = ws[0] === "wat" && (ws[1] ?? "").endsWith("er");
  const vraag = text.trimEnd().endsWith("?") || (VRAAGWOORDEN.has(ws[0] ?? "") && !watKorter);
  if (!inhoud(bedoeld).length || [...bedoeld].length > 160 || bedoeld.includes("\n") || vraag) return null;
  return bedoeld;
}

/** Gaat dit bericht over wat er bedoeld werd? Dan is het zelf nooit "de vorige vraag". */
export function correctieKop(text: string): boolean {
  const l = text.trim().toLowerCase();
  return l.includes("ik bedoel") || l.includes("i meant") || l.startsWith("i mean");
}

/** Vrijwel dezelfde vraag opnieuw, met een paar woorden erbij: die woorden. */
export function herhaling(vorige: string, nu: string): string[] | null {
  if (nu.includes("\n") || [...nu].length > 300) return null;
  const a = new Set(inhoud(vorige));
  const bLijst = inhoud(nu);
  const b = new Set(bLijst);
  if (a.size < 3) return null;
  const getallen = (s: string) => [...new Set(woorden(s).filter((w) => /\d/.test(w)))].sort().join(" ");
  const ontkend = (s: string) => [...new Set(woorden(s).filter((w) => ONTKENNING.has(w)))].sort().join(" ");
  if (getallen(vorige) !== getallen(nu) || ontkend(vorige) !== ontkend(nu)) return null;
  // Review M3: alle inhoudswoorden van de vorige vraag komen terug; alleen iets erbij (geen vervangen woord).
  if (![...a].every((w) => b.has(w))) return null;
  const erbij: string[] = [];
  for (const w of bLijst) if (!a.has(w) && !erbij.includes(w)) erbij.push(w);
  return erbij.length > 0 && erbij.length <= 4 ? erbij : null;
}

/** `seconden`: hoe lang de vorige vraag geleden is (review K12: seconden, geen afgekapte minuten). */
export function herken(vorige: string, nu: string, seconden: number): Bijsturing | null {
  if (gevoelig(vorige) || gevoelig(nu) || seconden < 0) return null;
  const c = correctie(nu);
  if (c !== null) return seconden <= CORRECTIE_MINUTEN * 60 ? { soort: "correctie", bedoeld: c } : null;
  if (correctieKop(nu)) return null;
  if (seconden <= KORT_MINUTEN * 60) {
    const h = herhaling(vorige, nu);
    if (h) return { soort: "herhaling", erbij: h };
  }
  return null;
}

const kort = (s: string, max: number) => {
  const t = s.split(/\s+/).filter(Boolean).join(" ");
  return [...t].length <= max ? t : `${[...t].slice(0, max).join("").trimEnd()}…`;
};

/** Titel en inhoud van het voorstel (zelfde tekst als `bijsturen::voorstel`), of null. */
export function bijsturingVoorstel(vorige: string, vorigeTijd: string, nu: string, en: boolean, nuMs = Date.now()): { title: string; content: string; hoe: string } | null {
  const t = Date.parse(vorigeTijd);
  if (Number.isNaN(t)) return null;
  const b = herken(vorige, nu, Math.floor((nuMs - t) / 1000));
  if (!b) return null;
  const vraag = kort(vorige, 80);
  if (b.soort === "correctie")
    return en
      ? { title: `With "${vraag}"`, content: `The user means: ${b.bedoeld}.`, hoe: '"I meant …"' }
      : { title: `Bij "${vraag}"`, content: `De gebruiker bedoelt: ${b.bedoeld}.`, hoe: '"ik bedoelde …"' };
  return en
    ? { title: `With "${vraag}"`, content: `The user also wants: ${b.erbij.join(", ")}.`, hoe: "asked again" }
    : { title: `Bij "${vraag}"`, content: `De gebruiker wil ook: ${b.erbij.join(", ")}.`, hoe: "opnieuw gevraagd" };
}
