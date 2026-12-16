// GitHub-software (B550): dezelfde regels als crates/arnet-core/src/github_software.rs, voor de demo-backend
// en de weergave. Wie een regel in de kern verandert, past die hier ook aan (CLAUDE.md).
import type { GithubAsset, GithubKaart, GithubRelease, GithubRepo } from "./types";

export const GROOT = 500 * 1024 * 1024;
const WEINIG_STERREN = 50;
const BEKENDE_MAKER = 1000;
const INSTALLEERBAAR = ["msi", "exe", "msix", "dmg", "pkg", "appimage", "deb", "rpm", "flatpak", "snap", "tar", "zip"];

/** [os, processor, soort] uit alleen de bestandsnaam; twijfel = "" (onbekend). */
export function herken(naam: string): [string, string, string] {
  const l = naam.toLowerCase();
  const ends = (e: string[]) => e.some((x) => l.endsWith(x));
  const soort = ends([".sha256", ".sha256sum", ".sha512", ".sha512sum", ".md5", ".sha1"]) || l.includes("sha256sums") || l.includes("checksums") || l.includes("sha512sums")
    ? "controlesom"
    : ends([".sig", ".asc", ".minisig", ".sigstore", ".sigstore.json", ".pem", ".crt", ".cert", ".bundle", ".intoto.jsonl"])
      ? "handtekening"
      : ends([".msi"]) ? "msi"
      : ends([".exe"]) ? "exe"
      : ends([".msix", ".msixbundle", ".appx"]) ? "msix"
      : ends([".dmg"]) ? "dmg"
      : ends([".pkg"]) ? "pkg"
      : ends([".appimage"]) ? "appimage"
      : ends([".deb"]) ? "deb"
      : ends([".rpm"]) ? "rpm"
      : ends([".flatpak", ".flatpakref"]) ? "flatpak"
      : ends([".snap"]) ? "snap"
      : ends([".tar.gz", ".tgz", ".tar.xz", ".txz", ".tar.bz2", ".tbz2", ".tar.zst"]) ? "tar"
      : ends([".zip"]) ? "zip"
      : "overig";
  const tokens = l.split(/[^a-z0-9]+/).filter(Boolean);
  const has = (set: string[]) => tokens.some((t) => set.includes(t));
  const os = ["msi", "exe", "msix"].includes(soort) ? "windows"
    : ["dmg", "pkg"].includes(soort) ? "macos"
    : ["appimage", "deb", "rpm", "flatpak", "snap"].includes(soort) ? "linux"
    : has(["windows", "win", "win64", "win32", "msvc", "mingw", "mingw32", "mingw64"]) ? "windows"
    : has(["macos", "darwin", "osx", "mac", "apple", "macosx"]) ? "macos"
    : has(["linux", "musl"]) ? "linux"
    : "";
  const arch = l.includes("aarch64") || l.includes("arm64") ? "arm64"
    : l.includes("x86_64") || l.includes("x86-64") || l.includes("amd64") || has(["x64", "win64"]) ? "x64"
    : has(["universal", "universal2"]) ? "universal"
    : has(["i386", "i586", "i686", "x86", "ia32", "386"]) ? "x86"
    : l.includes("armv7") || l.includes("armhf") || l.includes("armv6") || l.includes("armv5") || has(["arm", "armel"]) ? "arm32"
    : ["riscv", "ppc", "powerpc", "s390", "loong", "mips", "sparc", "wasm"].some((x) => l.includes(x)) ? "anders"
    : "";
  return [os, arch, soort];
}

export function osNaam(os: string): string {
  return ({ windows: "Windows", macos: "macOS", linux: "Linux" } as Record<string, string>)[os] ?? "onbekend systeem";
}

function rang(os: string, soort: string): number {
  const v: Record<string, string[]> = {
    windows: ["msi", "exe", "msix", "zip"],
    macos: ["dmg", "pkg", "zip", "tar"],
    linux: ["appimage", "deb", "rpm", "flatpak", "tar", "zip"],
  };
  return (v[os] ?? []).indexOf(soort);
}

/** Het beste bestand voor (os, processor) en of de processor zeker past; nooit een andere processor. */
export function kies(assets: GithubAsset[], os: string, arch: string): [GithubAsset, boolean] | null {
  if (!arch) return null;
  const past = (a: GithubAsset) => a.arch === arch || a.arch === "universal" || (os === "windows" && arch === "x64" && a.arch === "x86");
  const k = assets
    .filter((a) => a.os === os && rang(os, a.soort) >= 0)
    .flatMap((a): [GithubAsset, boolean, number][] => (past(a) ? [[a, true, rang(os, a.soort)]] : a.arch === "" ? [[a, false, rang(os, a.soort)]] : []))
    .sort((x, y) => Number(!x[1]) - Number(!y[1]) || Number(x[0].arch === "x86" && arch !== "x86") - Number(y[0].arch === "x86" && arch !== "x86") || x[2] - y[2] || Number(x[0].arch !== arch) - Number(y[0].arch !== arch));
  return k.length ? [k[0][0], k[0][1]] : null;
}

export function systemen(assets: GithubAsset[]): string[] {
  return ["windows", "macos", "linux"].filter((os) => assets.some((a) => a.os === os && INSTALLEERBAAR.includes(a.soort))).map(osNaam);
}

export function grootteTekst(bytes: number): string {
  if (!(bytes > 0)) return "grootte onbekend";
  const b = bytes;
  if (b >= 1024 ** 3) return `${(b / 1024 ** 3).toFixed(1).replace(".", ",")} GB`;
  if (b >= 1024 ** 2) return `${(b / 1024 ** 2).toFixed(1).replace(".", ",")} MB`;
  return `${Math.ceil(b / 1024)} KB`;
}

export function asset(naam: string, grootte: number, sha256: string | null = null): GithubAsset {
  const [os, arch, soort] = herken(naam);
  return { naam, grootte, url: `https://github.com/demo/releases/download/${naam}`, downloads: 0, sha256, os, arch, soort };
}

function licence(spdx: string): [string, string] {
  if (["MIT", "Apache-2.0", "BSD-2-Clause", "BSD-3-Clause", "ISC", "Zlib", "0BSD", "Unlicense", "BSL-1.0", "CDLA-Permissive-2.0", "Unicode-3.0"].includes(spdx)) return ["ruim", "hergebruik mag, ook in gesloten software (met naamsvermelding)"];
  if (["MPL-2.0", "LGPL-2.1", "LGPL-3.0", "EPL-2.0"].includes(spdx)) return ["beperkt copyleft", "gewijzigde bestanden van de bibliotheek zelf moeten open blijven"];
  if (["GPL-2.0", "GPL-3.0", "AGPL-3.0"].includes(spdx)) return ["streng copyleft", "je eigen software moet dan ook onder deze licentie; AGPL ook bij gebruik via internet"];
  if (spdx === "") return ["geen", "zonder licentie mag je de code niet hergebruiken"];
  return ["onbekend", "lees de licentie zelf na"];
}

const dagen = (ts: string, now: Date) => {
  const t = ts ? new Date(ts).getTime() : NaN;
  return Number.isNaN(t) ? null : Math.floor((now.getTime() - t) / 86_400_000);
};

/** (hoofdrelease, nieuwere testversie), zoals github_software::kies_release. Lijst: nieuwste eerst, zonder concepten. */
export function kiesRelease(alle: GithubRelease[], os: string, arch: string): [GithubRelease | null, GithubRelease | null] {
  const heeft = (r: GithubRelease) => kies(r.assets, os, arch) !== null;
  let h = alle.findIndex((r) => !r.voorlopig && heeft(r));
  if (h < 0) h = alle.findIndex((r) => !r.voorlopig);
  if (h < 0) h = alle.findIndex(heeft);
  if (h < 0 && alle.length) h = 0;
  if (h < 0) return [null, null];
  return [alle[h], alle.slice(0, h).find((r) => r.voorlopig && heeft(r)) ?? null];
}

/** De kaart, zoals github_software::beoordeel (+ testversie). `spdxRaw` "NOASSERTION" = licentie niet herkend. */
export const MAX_RELEASES = 100;

/** `alle`: de releases zoals GitHub ze gaf (nieuwste eerst, zonder concepten); `vol`: de lijst had er MAX_RELEASES. */
export function beoordeel(repo: GithubRepo, maker: string, makerType: string, spdxRaw: string, alle: GithubRelease[], os: string, arch: string, now: Date, vol = false): GithubKaart {
  const [release, testversie] = kiesRelease(alle, os, arch);
  const maker_soort = makerType === "Organization" ? "organisatie" : makerType === "User" ? "persoon" : "onbekend";
  const [licentie_soort, licentie_uitleg] = spdxRaw === "NOASSERTION" ? ["onbekend", "er staat een licentie bij die GitHub niet herkent; lees hem zelf na"] : licence(spdxRaw);
  const systeem = `${osNaam(os)} (${arch || "processor onbekend"})`;
  const w: { code: string; tekst: string }[] = [];
  const add = (code: string, tekst: string) => w.push({ code, tekst });
  if (repo.archived) add("gearchiveerd", "Gearchiveerd: de maker onderhoudt dit niet meer (geen fixes, ook niet voor beveiliging).");
  const keuze = release ? kies(release.assets, os, arch) : null;
  const sys = release ? systemen(release.assets) : [];
  if (!release) add("geen_release", "Geen release: er is geen kant-en-klaar installatiebestand, alleen broncode. Bouwen vanuit broncode doet ARNET niet zomaar.");
  else if (!keuze) add("geen_bestand", `Geen installatiebestand voor ${systeem}. ${sys.length ? `Wel voor: ${sys.join(", ")}.` : "De release heeft voor geen enkel systeem een herkenbaar installatiebestand."}`);
  if (release?.voorlopig) add("voorlopig", "Alleen een voorlopige versie (pre-release): de maker noemt die zelf nog niet stabiel.");
  if (keuze && !keuze[1]) add("processor_onbekend", `De bestandsnaam noemt geen processor: of het op jouw ${arch || "computer"} werkt, is onbekend.`);
  if (licentie_soort === "geen") add("geen_licentie", "Geen licentie gevonden: wat je ermee mag, is juridisch onduidelijk.");
  if (licentie_soort === "onbekend") add("licentie_onbekend", `Licentie ${!spdxRaw || spdxRaw === "NOASSERTION" ? "(niet herkend)" : spdxRaw} is niet bekend bij ARNET: lees hem zelf na.`);
  const p = dagen(repo.pushed_at, now);
  const r = release ? dagen(release.gepubliceerd, now) : null;
  if (p !== null && p > 365) add("verouderd", `Lang niet bijgewerkt: laatste wijziging ${p} dagen geleden.`);
  else if (r !== null && r > 730) add("verouderd", `De laatste release is oud: ${r} dagen geleden.`);
  else if (p === null) add("verouderd", "Wanneer dit voor het laatst is bijgewerkt, is onbekend.");
  if (repo.stars < WEINIG_STERREN) add("weinig_gebruikers", `Weinig gebruikers: ${repo.stars} sterren op GitHub.`);
  if (maker_soort !== "organisatie" && repo.stars < BEKENDE_MAKER) add("onbekende_maker", `Onbekende maker: ${maker || "de maker"} is ${maker_soort === "persoon" ? "een persoon, geen organisatie" : "onbekend"}, en GitHub controleert niet wie erachter zit.`);
  const assets = release?.assets ?? [];
  const bij = (x: GithubAsset, k: GithubAsset) => x.naam.toLowerCase().startsWith(k.naam.toLowerCase()) && x.naam.length > k.naam.length;
  const verzamel = (x: GithubAsset) => x.soort === "controlesom" && /sha256sums|checksums|sha512sums/.test(x.naam.toLowerCase());
  const controlesom = keuze
    ? keuze[0].sha256 ? "Beschikbaar: GitHub bewaart een SHA-256 van dit bestand."
      : assets.some((a) => a.soort === "controlesom" && (bij(a, keuze[0]) || verzamel(a))) ? "Beschikbaar als los controlesombestand bij de release."
      : "Niet te controleren: de release geeft geen controlesom (SHA-256)."
    : "Niet van toepassing: geen installatiebestand voor dit systeem.";
  if (keuze && controlesom.startsWith("Niet te controleren")) add("geen_controlesom", "Geen controlesom: ARNET kan niet nagaan of de download onderweg is veranderd.");
  const getekend = !!keuze && assets.some((a) => a.soort === "handtekening" && bij(a, keuze[0]));
  const bewaker = os === "windows" ? "Windows SmartScreen" : os === "macos" ? "macOS Gatekeeper" : null;
  const ondertekening = getekend
    ? "Er staat een losse handtekening bij dit bestand; ARNET controleert die (nog) niet."
    : bewaker ? `Onbekend: of het installatiebestand zelf ondertekend is, zie je pas bij het installeren (${bewaker} waarschuwt dan zelf).`
    : "Onbekend: er staat geen losse handtekening bij dit bestand.";
  if (keuze && !getekend)
    add("geen_handtekening", bewaker
      ? `Geen losse handtekening bij dit bestand. Of het installatiebestand zelf ondertekend is, ziet ARNET niet vooraf; ${bewaker} kan bij installeren waarschuwen. Die waarschuwing omzeilt ARNET nooit.`
      : "Geen handtekening bij dit bestand: wie het maakte, is niet te controleren.");
  if (keuze && keuze[0].grootte > GROOT) add("groot", `Grote download: ${grootteTekst(keuze[0].grootte)}.`);
  const tk = testversie ? kies(testversie.assets, os, arch) : null;
  if (release) {
    const nieuwer = alle.slice(0, alle.indexOf(release)).find((x) => !x.voorlopig);
    if (nieuwer) add("nieuwere_versie", `Er is een nieuwere versie (${nieuwer.tag || "onbekend"}), maar zonder installatiebestand voor ${systeem}.`);
  }
  if (vol) {
    const v = w.find((x) => x.code === "voorlopig");
    if (v) v.tekst = `Geen stabiele versie gevonden in de laatste ${MAX_RELEASES} releases; de gekozen versie is voorlopig (pre-release). Oudere versies heeft ARNET niet bekeken.`;
  }
  return {
    repo, maker, maker_soort, licentie_soort, licentie_uitleg, release, testversie, testversie_keuze: tk ? tk[0] : null, systeem,
    keuze: keuze ? keuze[0] : null, systemen: sys, controlesom, ondertekening, waarschuwingen: w,
    opgehaald: now.toISOString().slice(0, 16).replace("T", " ") + " UTC",
  };
}
