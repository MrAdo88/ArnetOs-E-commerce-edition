// Fase D (ronde 3): ARIA leert van bijsturen in de chat. Zelfde regels als `crates/arnet-core/src/bijsturen.rs`
// (de demo-backend volgt de kern): "ik bedoelde …" met iets bruikbaars erna, of vrijwel dezelfde vraag binnen
// KORT_MINUTEN minuten met een paar woorden erbij. Alleen een voorstel (wacht op ja); niets verzonnen.

export const KORT_MINUTEN = 10;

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
  return s.includes("@") || GEHEIM.some((g) => l.includes(g));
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
  if (!inhoud(bedoeld).length || [...bedoeld].length > 160 || bedoeld.includes("\n")) return null;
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
  const getallen = (s: string) => woorden(s).filter((w) => /\d/.test(w)).sort().join(" ");
  const ontkend = (s: string) => [...new Set(woorden(s).filter((w) => ONTKENNING.has(w)))].sort().join(" ");
  if (getallen(vorige) !== getallen(nu) || ontkend(vorige) !== ontkend(nu)) return null;
  const samen = [...a].filter((w) => b.has(w)).length;
  if (samen * 10 < a.size * 8) return null;
  const erbij: string[] = [];
  for (const w of bLijst) if (!a.has(w) && !erbij.includes(w)) erbij.push(w);
  return erbij.length > 0 && erbij.length <= 4 ? erbij : null;
}

export function herken(vorige: string, nu: string, minuten: number): Bijsturing | null {
  if (gevoelig(vorige) || gevoelig(nu)) return null;
  const c = correctie(nu);
  if (c !== null) return { soort: "correctie", bedoeld: c };
  if (correctieKop(nu)) return null;
  if (minuten >= 0 && minuten <= KORT_MINUTEN) {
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
  const b = herken(vorige, nu, Math.floor((nuMs - t) / 60_000));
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
