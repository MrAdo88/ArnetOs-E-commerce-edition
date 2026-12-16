//! GitHub-software, fase 1 (B550): software op GitHub **vinden en beoordelen**, alleen lezen.
//!
//! Bouwt voort op `github.rs` (zoeken, foutmeldingen, sleutel optioneel). Nieuw hier:
//! - de laatste release van een repository met de bestanden erin;
//! - per bestand herkennen voor welk systeem (Windows/macOS/Linux) en welke processor (x64/arm64) het is,
//!   en welk soort bestand (installatieprogramma, archief, controlesom, handtekening);
//! - het beste installatiebestand kiezen voor deze computer (nooit een bestand voor een andere processor);
//! - een beoordelingskaart in gewoon Nederlands met eerlijke waarschuwingen. Onbekend = "onbekend".
//!
//! Hier wordt niets gedownload of geïnstalleerd (dat is fase 2, met goedkeuring). Elke stap controleert
//! eerst de noodstop.

use crate::github::{check_repo, clip, days_since, enc, get_json, licence_kind, parse_repo, Repo, UNTRUSTED};
use crate::store::Paths;
use serde::Serialize;
use serde_json::Value;

/// Boven deze grootte vraagt de installatie (fase 2) extra bevestiging; op de kaart al een waarschuwing.
pub const GROOT: i64 = 500 * 1024 * 1024;
/// Minder sterren dan dit = "weinig gebruikers".
const WEINIG_STERREN: i64 = 50;
/// Een persoon (geen organisatie) met minder sterren dan dit = "onbekende maker".
const BEKENDE_MAKER: i64 = 1000;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Asset {
    pub naam: String,
    /// Grootte in bytes zoals GitHub die geeft.
    pub grootte: i64,
    pub url: String,
    pub downloads: i64,
    /// SHA-256 die GitHub zelf bij het bestand bewaart ("sha256:…"), als die er is.
    pub sha256: Option<String>,
    /// "windows", "macos", "linux" of "" (onbekend).
    pub os: String,
    /// "x64", "arm64", "x86", "arm32", "universal" of "" (onbekend).
    pub arch: String,
    /// msi, exe, msix, dmg, pkg, appimage, deb, rpm, flatpak, snap, tar, zip, controlesom, handtekening, overig.
    pub soort: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Release {
    pub tag: String,
    pub naam: String,
    /// UTC, zoals GitHub hem geeft; leeg = onbekend.
    pub gepubliceerd: String,
    pub url: String,
    /// Voorlopige versie (pre-release): door de maker zelf nog niet als stabiel aangemerkt.
    pub voorlopig: bool,
    pub assets: Vec<Asset>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Waarschuwing {
    pub code: String,
    pub tekst: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Kaart {
    pub repo: Repo,
    pub maker: String,
    /// "organisatie", "persoon" of "onbekend".
    pub maker_soort: String,
    pub licentie_soort: String,
    pub licentie_uitleg: String,
    pub release: Option<Release>,
    /// Een nieuwere voorlopige versie dan `release`, als die er is (los getoond, niet gekozen).
    pub testversie: Option<Release>,
    /// Het bestand uit de testversie voor dit systeem.
    pub testversie_keuze: Option<Asset>,
    /// Voor welk systeem gekozen is, leesbaar ("Linux (x64)").
    pub systeem: String,
    /// Het gekozen installatiebestand voor dit systeem, als er een is.
    pub keuze: Option<Asset>,
    /// Systemen waarvoor de release een installatiebestand heeft ("Windows", "macOS", "Linux").
    pub systemen: Vec<String>,
    pub controlesom: String,
    pub ondertekening: String,
    pub waarschuwingen: Vec<Waarschuwing>,
    /// Wanneer ARNET dit bij GitHub ophaalde (UTC).
    pub opgehaald: String,
}

// ---------------------------------------------------------------- bestanden herkennen

const INSTALLEERBAAR: [&str; 12] = ["msi", "exe", "msix", "dmg", "pkg", "appimage", "deb", "rpm", "flatpak", "snap", "tar", "zip"];

/// (os, processor, soort) uit alleen de bestandsnaam. Twijfel = leeg (onbekend), nooit een gok.
pub fn herken(naam: &str) -> (String, String, String) {
    let l = naam.to_lowercase();
    let ends = |e: &[&str]| e.iter().any(|x| l.ends_with(x));
    let soort = if ends(&[".sha256", ".sha256sum", ".sha512", ".sha512sum", ".md5", ".sha1"]) || l.contains("sha256sums") || l.contains("checksums") || l.contains("sha512sums") {
        "controlesom"
    } else if ends(&[".sig", ".asc", ".minisig", ".sigstore", ".sigstore.json", ".pem", ".crt", ".cert", ".bundle", ".intoto.jsonl"]) {
        "handtekening"
    } else if ends(&[".msi"]) {
        "msi"
    } else if ends(&[".exe"]) {
        "exe"
    } else if ends(&[".msix", ".msixbundle", ".appx"]) {
        "msix"
    } else if ends(&[".dmg"]) {
        "dmg"
    } else if ends(&[".pkg"]) {
        "pkg"
    } else if ends(&[".appimage"]) {
        "appimage"
    } else if ends(&[".deb"]) {
        "deb"
    } else if ends(&[".rpm"]) {
        "rpm"
    } else if ends(&[".flatpak", ".flatpakref"]) {
        "flatpak"
    } else if ends(&[".snap"]) {
        "snap"
    } else if ends(&[".tar.gz", ".tgz", ".tar.xz", ".txz", ".tar.bz2", ".tbz2", ".tar.zst"]) {
        "tar"
    } else if ends(&[".zip"]) {
        "zip"
    } else {
        "overig"
    };
    let tokens: Vec<&str> = l.split(|c: char| !c.is_ascii_alphanumeric()).filter(|t| !t.is_empty()).collect();
    let has = |set: &[&str]| tokens.iter().any(|t| set.contains(t));
    let os = match soort {
        "msi" | "exe" | "msix" => "windows",
        "dmg" | "pkg" => "macos",
        "appimage" | "deb" | "rpm" | "flatpak" | "snap" => "linux",
        _ if has(&["windows", "win", "win64", "win32", "msvc", "mingw", "mingw32", "mingw64"]) => "windows",
        _ if has(&["macos", "darwin", "osx", "mac", "apple", "macosx"]) => "macos",
        _ if has(&["linux", "musl"]) => "linux",
        _ => "",
    };
    let arch = if l.contains("aarch64") || l.contains("arm64") {
        "arm64"
    } else if l.contains("x86_64") || l.contains("x86-64") || l.contains("amd64") || has(&["x64", "win64"]) {
        "x64"
    } else if has(&["universal", "universal2"]) {
        "universal"
    } else if has(&["i386", "i586", "i686", "x86", "ia32", "386"]) {
        "x86"
    } else if l.contains("armv7") || l.contains("armhf") || l.contains("armv6") || l.contains("armv5") || has(&["arm", "armel"]) {
        "arm32"
    } else if ["riscv", "ppc", "powerpc", "s390", "loong", "mips", "sparc", "wasm"].iter().any(|x| l.contains(x)) {
        // Een andere, bekende processor: nooit kiezen (en niet "onbekend" noemen).
        "anders"
    } else {
        ""
    };
    (os.to_string(), arch.to_string(), soort.to_string())
}

/// Het systeem waar ARNET nu op draait: (os, processor).
pub fn dit_systeem() -> (String, String) {
    let os = match std::env::consts::OS {
        "windows" => "windows",
        "macos" => "macos",
        "linux" => "linux",
        _ => "",
    };
    let arch = match std::env::consts::ARCH {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        "x86" => "x86",
        "arm" => "arm32",
        _ => "",
    };
    (os.to_string(), arch.to_string())
}

pub fn os_naam(os: &str) -> &'static str {
    match os {
        "windows" => "Windows",
        "macos" => "macOS",
        "linux" => "Linux",
        _ => "onbekend systeem",
    }
}

/// Voorkeur per systeem: het normale installatieprogramma eerst, losse archieven als laatste.
fn rang(os: &str, soort: &str) -> Option<usize> {
    let volgorde: &[&str] = match os {
        "windows" => &["msi", "exe", "msix", "zip"],
        "macos" => &["dmg", "pkg", "zip", "tar"],
        "linux" => &["appimage", "deb", "rpm", "flatpak", "tar", "zip"],
        _ => &[],
    };
    volgorde.iter().position(|s| *s == soort)
}

/// Het beste installatiebestand voor (os, processor). Geeft ook of de processor zeker past: een bestand
/// zonder processor in de naam kan alleen als er niets met de juiste processor is. Een bestand voor een
/// andere processor wordt nooit gekozen.
pub fn kies<'a>(assets: &'a [Asset], os: &str, arch: &str) -> Option<(&'a Asset, bool)> {
    let past = |a: &Asset| a.arch == arch || a.arch == "universal" || (os == "windows" && arch == "x64" && a.arch == "x86");
    let mut kandidaten: Vec<(&Asset, bool, usize)> = assets
        .iter()
        .filter(|a| a.os == os && !arch.is_empty())
        .filter_map(|a| rang(os, &a.soort).map(|r| (a, r)))
        .filter_map(|(a, r)| if past(a) { Some((a, true, r)) } else if a.arch.is_empty() { Some((a, false, r)) } else { None })
        .collect();
    // Zeker passend gaat voor onzeker; dan het normale installatieprogramma; dan exact dezelfde processor.
    // 32-bit op een 64-bit Windows werkt, maar alleen als er geen 64-bit-bestand is.
    kandidaten.sort_by_key(|(a, zeker, r)| (!zeker, a.arch == "x86" && arch != "x86", *r, a.arch != arch));
    kandidaten.first().map(|(a, zeker, _)| (*a, *zeker))
}

/// Systemen waarvoor er een installatiebestand is.
pub fn systemen(assets: &[Asset]) -> Vec<String> {
    ["windows", "macos", "linux"]
        .iter()
        .filter(|os| assets.iter().any(|a| a.os == **os && INSTALLEERBAAR.contains(&a.soort.as_str())))
        .map(|os| os_naam(os).to_string())
        .collect()
}

pub fn grootte_tekst(bytes: i64) -> String {
    if bytes <= 0 {
        return "grootte onbekend".into();
    }
    let b = bytes as f64;
    if b >= 1024.0 * 1024.0 * 1024.0 {
        format!("{:.1} GB", b / 1024.0 / 1024.0 / 1024.0).replace('.', ",")
    } else if b >= 1024.0 * 1024.0 {
        format!("{:.1} MB", b / 1024.0 / 1024.0).replace('.', ",")
    } else {
        format!("{} KB", (b / 1024.0).ceil() as i64)
    }
}

// ---------------------------------------------------------------- GitHub ophalen

fn parse_asset(v: &Value) -> Asset {
    let naam = v["name"].as_str().unwrap_or("").to_string();
    let (os, arch, soort) = herken(&naam);
    let sha256 = v["digest"].as_str().and_then(|d| d.strip_prefix("sha256:")).filter(|h| h.len() == 64 && h.chars().all(|c| c.is_ascii_hexdigit())).map(str::to_lowercase);
    Asset {
        naam,
        grootte: v["size"].as_i64().unwrap_or(0),
        url: v["browser_download_url"].as_str().unwrap_or("").to_string(),
        downloads: v["download_count"].as_i64().unwrap_or(0),
        sha256,
        os,
        arch,
        soort,
    }
}

pub fn parse_release(v: &Value) -> Release {
    Release {
        tag: v["tag_name"].as_str().unwrap_or("").to_string(),
        naam: clip(v["name"].as_str().unwrap_or(""), 120),
        gepubliceerd: v["published_at"].as_str().unwrap_or("").to_string(),
        url: v["html_url"].as_str().unwrap_or("").to_string(),
        voorlopig: v["prerelease"].as_bool().unwrap_or(false),
        assets: v["assets"].as_array().into_iter().flatten().take(200).map(parse_asset).collect(),
    }
}

/// Hoeveel releases ARNET in één verzoek bekijkt (het maximum van GitHub).
pub const MAX_RELEASES: usize = 100;

/// De laatste releases (één verzoek, nieuwste eerst, zonder concepten), en of de lijst vol was (dan kunnen
/// er oudere zijn die ARNET niet zag).
pub fn releases(api: &str, name: &str) -> Result<(Vec<Release>, bool), String> {
    let (o, r) = check_repo(name)?;
    let n = MAX_RELEASES.to_string();
    let v = get_json(api, &format!("/repos/{}/{}/releases", enc(&o), enc(&r)), &[("per_page", &n)])?;
    let raw = v.as_array().cloned().unwrap_or_default();
    Ok((raw.iter().filter(|x| !x["draft"].as_bool().unwrap_or(false)).map(parse_release).collect(), raw.len() >= MAX_RELEASES))
}

/// (hoofdrelease, nieuwere testversie) voor dit systeem. Hoofdrelease: de nieuwste stabiele mét een bestand
/// voor dit systeem; anders de nieuwste stabiele; zonder stabiele de nieuwste voorlopige (met bestand als
/// dat kan). GitHub's eigen "latest" slaat voorlopige versies over, ook als een project alleen die publiceert,
/// en houdt geen rekening met het systeem. Testversie: een nieuwere voorlopige mét bestand voor dit systeem.
pub fn kies_release(alle: &[Release], os: &str, arch: &str) -> (Option<Release>, Option<Release>) {
    let heeft = |r: &Release| kies(&r.assets, os, arch).is_some();
    let hoofd = alle
        .iter()
        .position(|r| !r.voorlopig && heeft(r))
        .or_else(|| alle.iter().position(|r| !r.voorlopig))
        .or_else(|| alle.iter().position(heeft))
        .or(if alle.is_empty() { None } else { Some(0) });
    let test = hoofd.and_then(|h| alle[..h].iter().find(|r| r.voorlopig && heeft(r)).cloned());
    (hoofd.map(|h| alle[h].clone()), test)
}

fn noodstop(paths: &Paths) -> Result<(), String> {
    if crate::store::emergency_active(paths) {
        return Err("De noodstop staat aan: ARNET zoekt of haalt nu niets op GitHub".into());
    }
    Ok(())
}

/// Zoeken op GitHub (alleen lezen), na de noodstop-controle.
pub fn zoeken(paths: &Paths, api: &str, query: &str, taal: &str) -> Result<Vec<Repo>, String> {
    noodstop(paths)?;
    crate::github::search(api, query, taal)
}

/// De beoordelingskaart voor één repository en dit (of een gekozen) systeem. Twee verzoeken: repository en
/// laatste release.
pub fn kaart(paths: &Paths, api: &str, name: &str, os: &str, arch: &str, now: chrono::DateTime<chrono::Utc>) -> Result<Kaart, String> {
    noodstop(paths)?;
    let (o, r) = check_repo(name)?;
    let raw = get_json(api, &format!("/repos/{}/{}", enc(&o), enc(&r)), &[])?;
    let repo = parse_repo(&raw);
    // Tussen de twee verzoeken kan de noodstop aangaan.
    noodstop(paths)?;
    let (alle, vol) = releases(api, &format!("{o}/{r}"))?;
    let (release, testversie) = kies_release(&alle, os, arch);
    // Een nieuwere stabiele versie zonder bestand voor dit systeem: eerlijk noemen.
    let nieuwer = release.as_ref().and_then(|h| alle.iter().take_while(|x| x.tag != h.tag).find(|x| !x.voorlopig).map(|x| x.tag.clone()));
    let mut k = beoordeel(&raw, repo, release, os, arch, now);
    if let Some(tag) = nieuwer {
        k.waarschuwingen.push(Waarschuwing { code: "nieuwere_versie".into(), tekst: format!("Er is een nieuwere versie ({}), maar zonder installatiebestand voor {}.", if tag.is_empty() { "onbekend" } else { &tag }, k.systeem) });
    }
    if vol {
        if let Some(w) = k.waarschuwingen.iter_mut().find(|w| w.code == "voorlopig") {
            w.tekst = format!("Geen stabiele versie gevonden in de laatste {MAX_RELEASES} releases; de gekozen versie is voorlopig (pre-release). Oudere versies heeft ARNET niet bekeken.");
        }
    }
    k.testversie_keuze = testversie.as_ref().and_then(|t| kies(&t.assets, os, arch).map(|(a, _)| a.clone()));
    k.testversie = testversie;
    Ok(k)
}

/// De kaart voor deze computer, nu.
pub fn kaart_hier(paths: &Paths, api: &str, name: &str) -> Result<Kaart, String> {
    let (os, arch) = dit_systeem();
    kaart(paths, api, name, &os, &arch, chrono::Utc::now())
}

/// De kaart samenstellen uit wat GitHub gaf (los te testen, zonder internet).
pub fn beoordeel(raw: &Value, repo: Repo, release: Option<Release>, os: &str, arch: &str, now: chrono::DateTime<chrono::Utc>) -> Kaart {
    let maker = raw["owner"]["login"].as_str().unwrap_or("").to_string();
    let maker_soort = match raw["owner"]["type"].as_str() {
        Some("Organization") => "organisatie",
        Some("User") => "persoon",
        _ => "onbekend",
    };
    let spdx_raw = raw["license"]["spdx_id"].as_str().unwrap_or("");
    let (licentie_soort, licentie_uitleg) = if spdx_raw == "NOASSERTION" { ("onbekend", "er staat een licentie bij die GitHub niet herkent; lees hem zelf na") } else { licence_kind(spdx_raw) };
    let systeem = format!("{} ({})", os_naam(os), if arch.is_empty() { "processor onbekend" } else { arch });
    let mut w: Vec<Waarschuwing> = Vec::new();
    let mut add = |code: &str, tekst: String| w.push(Waarschuwing { code: code.into(), tekst });

    if repo.archived {
        add("gearchiveerd", "Gearchiveerd: de maker onderhoudt dit niet meer (geen fixes, ook niet voor beveiliging).".into());
    }
    let keuze = release.as_ref().and_then(|rel| kies(&rel.assets, os, arch).map(|(a, zeker)| (a.clone(), zeker)));
    let sys = release.as_ref().map(|r| systemen(&r.assets)).unwrap_or_default();
    match &release {
        None => add("geen_release", "Geen release: er is geen kant-en-klaar installatiebestand, alleen broncode. Bouwen vanuit broncode doet ARNET niet zomaar.".into()),
        Some(_) if keuze.is_none() => add(
            "geen_bestand",
            format!("Geen installatiebestand voor {systeem}. {}", if sys.is_empty() { "De release heeft voor geen enkel systeem een herkenbaar installatiebestand.".to_string() } else { format!("Wel voor: {}.", sys.join(", ")) }),
        ),
        _ => {}
    }
    if release.as_ref().is_some_and(|r| r.voorlopig) {
        add("voorlopig", "Alleen een voorlopige versie (pre-release): de maker noemt die zelf nog niet stabiel.".into());
    }
    if let Some((_, false)) = &keuze {
        add("processor_onbekend", format!("De bestandsnaam noemt geen processor: of het op jouw {} werkt, is onbekend.", if arch.is_empty() { "computer" } else { arch }));
    }
    match licentie_soort {
        "geen" => add("geen_licentie", "Geen licentie gevonden: wat je ermee mag, is juridisch onduidelijk.".into()),
        "onbekend" => add("licentie_onbekend", format!("Licentie {} is niet bekend bij ARNET: lees hem zelf na.", if spdx_raw.is_empty() || spdx_raw == "NOASSERTION" { "(niet herkend)" } else { spdx_raw })),
        _ => {}
    }
    let push_dagen = days_since(&repo.pushed_at, now);
    let rel_dagen = release.as_ref().and_then(|r| days_since(&r.gepubliceerd, now));
    match (push_dagen, rel_dagen) {
        (Some(p), _) if p > 365 => add("verouderd", format!("Lang niet bijgewerkt: laatste wijziging {p} dagen geleden.")),
        (_, Some(r)) if r > 730 => add("verouderd", format!("De laatste release is oud: {r} dagen geleden.")),
        (None, _) => add("verouderd", "Wanneer dit voor het laatst is bijgewerkt, is onbekend.".into()),
        _ => {}
    }
    if repo.stars < WEINIG_STERREN {
        add("weinig_gebruikers", format!("Weinig gebruikers: {} sterren op GitHub.", repo.stars));
    }
    if maker_soort != "organisatie" && repo.stars < BEKENDE_MAKER {
        add("onbekende_maker", format!("Onbekende maker: {} is {}, en GitHub controleert niet wie erachter zit.", if maker.is_empty() { "de maker".to_string() } else { maker.clone() }, if maker_soort == "persoon" { "een persoon, geen organisatie" } else { "onbekend" }));
    }
    let assets: &[Asset] = release.as_ref().map(|r| r.assets.as_slice()).unwrap_or(&[]);
    // Alleen wat bij het gekozen bestand hoort: "<bestand>.sha256"/"<bestand>.sig", of een verzamellijst (SHA256SUMS).
    let bij = |x: &Asset, k: &Asset| x.naam.to_lowercase().starts_with(&k.naam.to_lowercase()) && x.naam.len() > k.naam.len();
    let verzamel = |x: &Asset| {
        let l = x.naam.to_lowercase();
        (l.contains("sha256sums") || l.contains("checksums") || l.contains("sha512sums")) && x.soort == "controlesom"
    };
    let controlesom = match &keuze {
        Some((a, _)) if a.sha256.is_some() => "Beschikbaar: GitHub bewaart een SHA-256 van dit bestand.".to_string(),
        Some((k, _)) if assets.iter().any(|a| a.soort == "controlesom" && (bij(a, k) || verzamel(a))) => "Beschikbaar als los controlesombestand bij de release.".to_string(),
        Some(_) => "Niet te controleren: de release geeft geen controlesom (SHA-256).".to_string(),
        None => "Niet van toepassing: geen installatiebestand voor dit systeem.".to_string(),
    };
    if keuze.is_some() && controlesom.starts_with("Niet te controleren") {
        add("geen_controlesom", "Geen controlesom: ARNET kan niet nagaan of de download onderweg is veranderd.".into());
    }
    let getekend = keuze.as_ref().is_some_and(|(k, _)| assets.iter().any(|a| a.soort == "handtekening" && bij(a, k)));
    let bewaker = match os {
        "windows" => Some("Windows SmartScreen"),
        "macos" => Some("macOS Gatekeeper"),
        _ => None,
    };
    let ondertekening = match (getekend, bewaker) {
        (true, _) => "Er staat een losse handtekening bij dit bestand; ARNET controleert die (nog) niet.".to_string(),
        (false, Some(b)) => format!("Onbekend: of het installatiebestand zelf ondertekend is, zie je pas bij het installeren ({b} waarschuwt dan zelf)."),
        (false, None) => "Onbekend: er staat geen losse handtekening bij dit bestand.".to_string(),
    };
    if keuze.is_some() && !getekend {
        add(
            "geen_handtekening",
            match bewaker {
                Some(b) => format!("Geen losse handtekening bij dit bestand. Of het installatiebestand zelf ondertekend is, ziet ARNET niet vooraf; {b} kan bij installeren waarschuwen. Die waarschuwing omzeilt ARNET nooit."),
                None => "Geen handtekening bij dit bestand: wie het maakte, is niet te controleren.".into(),
            },
        );
    }
    if let Some((a, _)) = &keuze {
        if a.grootte > GROOT {
            add("groot", format!("Grote download: {}.", grootte_tekst(a.grootte)));
        }
    }
    Kaart {
        maker,
        maker_soort: maker_soort.into(),
        licentie_soort: licentie_soort.into(),
        licentie_uitleg: licentie_uitleg.into(),
        release,
        testversie: None,
        testversie_keuze: None,
        systeem,
        keuze: keuze.map(|(a, _)| a),
        systemen: sys,
        controlesom,
        ondertekening,
        waarschuwingen: w,
        opgehaald: now.format("%Y-%m-%d %H:%M UTC").to_string(),
        repo,
    }
}

/// De kaart als tekst voor ARIA: feiten met bron, waarschuwingen, en wat ARNET niet heeft nagegaan.
pub fn kaart_text(k: &Kaart) -> String {
    let r = &k.repo;
    let onb = |s: &str| if s.is_empty() { "onbekend".to_string() } else { s.to_string() };
    let mut out = vec![
        UNTRUSTED.to_string(),
        format!("{} — {}", r.full_name, if r.description.is_empty() { "geen beschrijving" } else { &r.description }),
        format!("Maker: {} ({})", onb(&k.maker), k.maker_soort),
        format!("Licentie: {} ({}: {})", if r.license.is_empty() { "geen/onbekend" } else { &r.license }, k.licentie_soort, k.licentie_uitleg),
        format!("Sterren: {} | laatste wijziging: {}{}", r.stars, onb(r.pushed_at.get(..10).unwrap_or("")), if r.archived { " | GEARCHIVEERD" } else { "" }),
    ];
    match &k.release {
        Some(rel) => out.push(format!("Gekozen release: {}{} van {} ({} bestanden)", onb(&rel.tag), if rel.voorlopig { " (voorlopig)" } else { "" }, onb(rel.gepubliceerd.get(..10).unwrap_or("")), rel.assets.len())),
        None => out.push("Gekozen release: geen".into()),
    }
    out.push(format!("Systemen met een installatiebestand: {}", if k.systemen.is_empty() { "geen".to_string() } else { k.systemen.join(", ") }));
    match &k.keuze {
        Some(a) => out.push(format!("Voor {}: {} ({})", k.systeem, a.naam, grootte_tekst(a.grootte))),
        None => out.push(format!("Voor {}: geen geschikt bestand", k.systeem)),
    }
    if let Some(t) = &k.testversie {
        out.push(format!(
            "Nieuwere voorlopige versie: {} van {}{}",
            onb(&t.tag),
            onb(t.gepubliceerd.get(..10).unwrap_or("")),
            k.testversie_keuze.as_ref().map(|a| format!(" — voor {}: {}", k.systeem, a.naam)).unwrap_or_default()
        ));
    }
    out.push(format!("Controlesom: {}", k.controlesom));
    out.push(format!("Ondertekening: {}", k.ondertekening));
    if k.waarschuwingen.is_empty() {
        out.push("Waarschuwingen: geen gevonden".into());
    } else {
        out.push("Waarschuwingen:".into());
        out.extend(k.waarschuwingen.iter().map(|w| format!("- {}", w.tekst)));
    }
    out.push(format!("Bron: {} (GitHub API, opgehaald {})", r.url, k.opgehaald));
    out.push("Niet gecontroleerd: of de software veilig is, wat hij op je computer doet, en of de maker te vertrouwen is. Installeren kan in ARNET alleen met jouw goedkeuring.".into());
    out.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::youtube::tests::server;

    fn now() -> chrono::DateTime<chrono::Utc> {
        chrono::DateTime::parse_from_rfc3339("2026-12-16T12:00:00Z").unwrap().with_timezone(&chrono::Utc)
    }

    fn paths() -> (tempfile::TempDir, Paths) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        std::fs::create_dir_all(&p.config_dir).unwrap();
        std::fs::create_dir_all(&p.data_dir).unwrap();
        crate::store::set_emergency_stop(&p, false, "").unwrap();
        (d, p)
    }

    fn asset(naam: &str) -> Asset {
        let (os, arch, soort) = herken(naam);
        Asset { naam: naam.into(), grootte: 1000, url: format!("https://github.com/a/b/releases/download/v1/{naam}"), downloads: 0, sha256: None, os, arch, soort }
    }

    #[test]
    fn bestanden_worden_herkend_per_systeem_en_processor() {
        let t = |n: &str| {
            let (o, a, s) = herken(n);
            format!("{o}/{a}/{s}")
        };
        assert_eq!(t("App-1.2.0-x64.msi"), "windows/x64/msi");
        assert_eq!(t("App_Setup_1.2.0_arm64.exe"), "windows/arm64/exe");
        assert_eq!(t("app-1.2.0-universal.dmg"), "macos/universal/dmg");
        assert_eq!(t("App-1.2.0-arm64.dmg"), "macos/arm64/dmg");
        assert_eq!(t("app_1.2.0_amd64.deb"), "linux/x64/deb");
        assert_eq!(t("app-1.2.0.aarch64.rpm"), "linux/arm64/rpm");
        assert_eq!(t("App-1.2.0.AppImage"), "linux//appimage");
        assert_eq!(t("tool-v1-x86_64-unknown-linux-musl.tar.gz"), "linux/x64/tar");
        assert_eq!(t("tool-v1-aarch64-apple-darwin.tar.gz"), "macos/arm64/tar");
        assert_eq!(t("tool-v1-x86_64-pc-windows-msvc.zip"), "windows/x64/zip");
        assert_eq!(t("tool-v1-i686-pc-windows-gnu.zip"), "windows/x86/zip");
        assert_eq!(t("tool_linux_armv7.tar.gz"), "linux/arm32/tar");
        assert_eq!(t("SHA256SUMS"), "//controlesom");
        assert_eq!(t("app.dmg.sha256"), "//controlesom");
        assert_eq!(t("app.deb.sig"), "//handtekening");
        assert_eq!(t("source.tar.gz"), "//tar");
        assert_eq!(t("README.txt"), "//overig");
    }

    #[test]
    fn juiste_bestand_kiezen_per_systeem_en_nooit_verkeerde_processor() {
        let assets: Vec<Asset> = [
            "App-1.0-x64.msi", "App-Setup-1.0-x64.exe", "App-1.0-arm64.msi", "App-1.0-universal.dmg", "App-1.0.AppImage",
            "app_1.0_amd64.deb", "app_1.0_arm64.deb", "app-1.0-x86_64.rpm", "SHA256SUMS", "app-1.0-src.tar.gz",
        ]
        .iter()
        .map(|n| asset(n))
        .collect();
        let k = |os: &str, arch: &str| kies(&assets, os, arch).map(|(a, z)| format!("{}{}", a.naam, if z { "" } else { " (onzeker)" }));
        assert_eq!(k("windows", "x64").unwrap(), "App-1.0-x64.msi", "msi gaat voor exe");
        assert_eq!(k("windows", "arm64").unwrap(), "App-1.0-arm64.msi");
        assert_eq!(k("macos", "arm64").unwrap(), "App-1.0-universal.dmg");
        assert_eq!(k("macos", "x64").unwrap(), "App-1.0-universal.dmg");
        // AppImage zonder processor in de naam: alleen als er niets zekers is; deb met de juiste processor wint.
        assert_eq!(k("linux", "x64").unwrap(), "app_1.0_amd64.deb");
        assert_eq!(k("linux", "arm64").unwrap(), "app_1.0_arm64.deb");
        assert_eq!(k("linux", "").as_deref(), None, "onbekende processor: niets kiezen");
        // Alleen een arm64-bestand: nooit kiezen voor x64.
        let arm_only = vec![asset("App-1.0-arm64.dmg")];
        assert!(kies(&arm_only, "macos", "x64").is_none());
        // Zonder processor in de naam: wel kiezen, maar gemarkeerd als onzeker.
        let vaag = vec![asset("App-1.0.AppImage"), asset("app_1.0_arm64.deb")];
        let (a, zeker) = kies(&vaag, "linux", "x64").unwrap();
        assert_eq!((a.naam.as_str(), zeker), ("App-1.0.AppImage", false));
        assert_eq!(systemen(&assets), vec!["Windows", "macOS", "Linux"]);
        assert_eq!(grootte_tekst(734_003_200), "700,0 MB");
        assert_eq!(grootte_tekst(3 * 1024 * 1024 * 1024), "3,0 GB");
    }

    fn repo_raw(stars: i64, spdx: Option<&str>, owner_type: &str, pushed: &str, archived: bool) -> Value {
        serde_json::json!({
            "full_name": "acme/tool", "description": "Een handig programma", "stargazers_count": stars, "forks_count": 1,
            "open_issues_count": 0, "language": "Rust", "license": spdx.map(|s| serde_json::json!({"spdx_id": s})), "pushed_at": pushed,
            "archived": archived, "default_branch": "main", "html_url": "https://github.com/acme/tool",
            "owner": {"login": "acme", "type": owner_type}
        })
    }

    fn release_json(assets: &[(&str, i64, Option<&str>)]) -> Value {
        release_tag("v2.1.0", false, assets)
    }

    fn release_tag(tag: &str, pre: bool, assets: &[(&str, i64, Option<&str>)]) -> Value {
        serde_json::json!({
            "tag_name": tag, "prerelease": pre, "name": "Versie 2.1", "published_at": "2026-11-20T10:00:00Z", "html_url": format!("https://github.com/acme/tool/releases/tag/{tag}"),
            "assets": assets.iter().map(|(n, size, digest)| serde_json::json!({
                "name": n, "size": size, "download_count": 12, "digest": digest,
                "browser_download_url": format!("https://github.com/acme/tool/releases/download/{tag}/{n}")
            })).collect::<Vec<_>>()
        })
    }

    #[test]
    fn kaart_zonder_waarschuwingen_voor_gezonde_release() {
        let (_d, p) = paths();
        let digest = format!("sha256:{}", "ab".repeat(32));
        let rel = release_json(&[("tool_2.1.0_amd64.deb", 5_000_000, Some(&digest)), ("tool-2.1.0-x64.msi", 6_000_000, None), ("tool_2.1.0_amd64.deb.sig", 500, None)]);
        let (url, seen) = server(vec![("200 OK", vec![], repo_raw(4200, Some("MIT"), "Organization", "2026-12-01T00:00:00Z", false).to_string()), ("200 OK", vec![], serde_json::json!([rel]).to_string())]);
        let k = kaart(&p, &url, "acme/tool", "linux", "x64", now()).unwrap();
        assert_eq!(k.keuze.as_ref().unwrap().naam, "tool_2.1.0_amd64.deb");
        assert_eq!(k.keuze.as_ref().unwrap().sha256.as_deref(), Some("ab".repeat(32).as_str()));
        assert!(k.waarschuwingen.is_empty(), "{:?}", k.waarschuwingen);
        assert_eq!(k.systemen, vec!["Windows", "Linux"]);
        assert!(k.controlesom.starts_with("Beschikbaar: GitHub bewaart een SHA-256"));
        assert_eq!((k.maker.as_str(), k.maker_soort.as_str(), k.licentie_soort.as_str()), ("acme", "organisatie", "ruim"));
        let s = seen.lock().unwrap();
        assert_eq!(s[0].1, "/repos/acme/tool");
        assert_eq!(s[1].1, "/repos/acme/tool/releases?per_page=100");
        assert!(!s[1].2.to_lowercase().contains("authorization"), "zonder login geen sleutel");
        let t = kaart_text(&k);
        assert!(t.starts_with(UNTRUSTED) && t.contains("Voor Linux (x64): tool_2.1.0_amd64.deb (4,8 MB)") && t.contains("Waarschuwingen: geen gevonden") && t.contains("Niet gecontroleerd"), "{t}");
    }

    #[test]
    fn kaart_waarschuwt_eerlijk_bij_risicos() {
        let (_d, p) = paths();
        let rel = release_json(&[("tool-2.1.0-arm64.dmg", 600 * 1024 * 1024, None), ("tool-2.1.0-x64.msi", 900 * 1024 * 1024, None)]);
        let (url, _) = server(vec![("200 OK", vec![], repo_raw(7, None, "User", "2024-06-01T00:00:00Z", true).to_string()), ("200 OK", vec![], serde_json::json!([rel]).to_string())]);
        let k = kaart(&p, &url, "acme/tool", "windows", "x64", now()).unwrap();
        let codes: Vec<&str> = k.waarschuwingen.iter().map(|w| w.code.as_str()).collect();
        for c in ["gearchiveerd", "geen_licentie", "verouderd", "weinig_gebruikers", "onbekende_maker", "geen_controlesom", "geen_handtekening", "groot"] {
            assert!(codes.contains(&c), "{c} ontbreekt in {codes:?}");
        }
        assert!(k.controlesom.starts_with("Niet te controleren"));
        // Zelfde release, maar voor Linux: geen bestand, met de systemen waarvoor wel.
        let k = beoordeel(&repo_raw(7, None, "User", "2024-06-01T00:00:00Z", true), parse_repo(&repo_raw(7, None, "User", "2024-06-01T00:00:00Z", true)), Some(parse_release(&rel)), "linux", "x64", now());
        let w = k.waarschuwingen.iter().find(|w| w.code == "geen_bestand").unwrap();
        assert!(w.tekst.contains("Linux (x64)") && w.tekst.contains("Wel voor: Windows, macOS"), "{}", w.tekst);
        assert!(k.keuze.is_none() && !k.waarschuwingen.iter().any(|w| w.code == "geen_controlesom"));
    }

    #[test]
    fn geen_release_is_een_melding_geen_fout_en_onbekende_licentie_blijft_onbekend() {
        let (_d, p) = paths();
        let (url, _) = server(vec![("200 OK", vec![], repo_raw(3000, Some("NOASSERTION"), "Organization", "2026-12-01T00:00:00Z", false).to_string()), ("200 OK", vec![], "[]".into())]);
        let k = kaart(&p, &url, "acme/tool", "macos", "arm64", now()).unwrap();
        assert!(k.release.is_none() && k.keuze.is_none());
        let codes: Vec<&str> = k.waarschuwingen.iter().map(|w| w.code.as_str()).collect();
        assert_eq!(codes, vec!["geen_release", "licentie_onbekend"]);
        assert!(kaart_text(&k).contains("Gekozen release: geen"));
    }

    #[test]
    fn voorlopige_versies_concepten_en_echte_arnet_bestandsnamen() {
        let (_d, p) = paths();
        let arnet = ["ARNET.Desktop_0.24.53_amd64.AppImage", "ARNET.Desktop_0.24.53_amd64.deb", "ARNET.Desktop_0.24.53_universal.dmg", "ARNET.Desktop_0.24.53_x64-setup.exe"];
        let a: Vec<(&str, i64, Option<&str>)> = arnet.iter().map(|n| (*n, 90_000_000, None)).collect();
        let mut concept = release_tag("v0.25.0", false, &a);
        concept["draft"] = serde_json::json!(true);
        let lijst = serde_json::json!([concept, release_tag("desktop-v0.24.53", true, &a), release_tag("v1.0.0", false, &[("arnet.iso", 3_000_000_000, None)])]);
        let (url, _) = server(vec![("200 OK", vec![], repo_raw(1, Some("MIT"), "User", "2026-12-16T00:00:00Z", false).to_string()), ("200 OK", vec![], lijst.to_string())]);
        let k = kaart(&p, &url, "acme/tool", "linux", "x64", now()).unwrap();
        assert_eq!(k.release.as_ref().unwrap().tag, "v1.0.0", "stabiel gaat voor; het concept telt niet mee");
        assert!(k.keuze.is_none());
        assert_eq!(k.testversie.as_ref().unwrap().tag, "desktop-v0.24.53");
        assert_eq!(k.testversie_keuze.as_ref().unwrap().naam, "ARNET.Desktop_0.24.53_amd64.AppImage");
        assert!(kaart_text(&k).contains("Nieuwere voorlopige versie: desktop-v0.24.53 van 2026-11-20 — voor Linux (x64): ARNET.Desktop_0.24.53_amd64.AppImage"));
        let rel = parse_release(&release_tag("desktop-v0.24.53", true, &a));
        assert_eq!(kies(&rel.assets, "windows", "x64").unwrap().0.naam, "ARNET.Desktop_0.24.53_x64-setup.exe");
        assert_eq!(kies(&rel.assets, "macos", "arm64").unwrap().0.naam, "ARNET.Desktop_0.24.53_universal.dmg");
        // Alleen voorlopige versies: die wordt de hoofdrelease, met een waarschuwing.
        let (url, _) = server(vec![("200 OK", vec![], repo_raw(5000, Some("MIT"), "Organization", "2026-12-16T00:00:00Z", false).to_string()), ("200 OK", vec![], serde_json::json!([release_tag("v0.9-beta", true, &a)]).to_string())]);
        let k = kaart(&p, &url, "acme/tool", "windows", "x64", now()).unwrap();
        assert!(k.release.as_ref().unwrap().voorlopig && k.testversie.is_none());
        assert!(k.waarschuwingen.iter().any(|w| w.code == "voorlopig"));
    }

    #[test]
    fn nooit_een_andere_processor_en_controlesom_alleen_van_het_gekozen_bestand() {
        // Een arm64-computer met alleen bestanden voor andere processors: niets kiezen.
        let vreemd: Vec<Asset> = ["tool_Linux_x86_64.tar.gz", "tool_Linux_ppc64le.tar.gz", "tool_Linux_s390x.tar.gz", "tool_linux_riscv64.tar.gz", "tool_linux_armv6l.tar.gz", "tool_linux_loong64.tar.gz"].iter().map(|n| asset(n)).collect();
        assert!(kies(&vreemd, "linux", "arm64").is_none(), "{:?}", kies(&vreemd, "linux", "arm64"));
        assert_eq!(herken("tool_linux_armv6l.tar.gz").1, "arm32");
        assert_eq!(herken("tool_linux_ppc64le.tar.gz").1, "anders");
        assert_eq!(herken("tool-win32.zip").0, "windows", "win32 = Windows, niet per se 32-bit");
        // Windows x64: een 64-bit exe gaat voor een 32-bit msi.
        let win = vec![asset("App-x86.msi"), asset("App-x64-setup.exe")];
        assert_eq!(kies(&win, "windows", "x64").unwrap().0.naam, "App-x64-setup.exe");
        assert_eq!(kies(&[asset("App-x86.msi")], "windows", "x64").unwrap().0.naam, "App-x86.msi");
        assert_eq!(grootte_tekst(0), "grootte onbekend");
        // Controlesom en handtekening van een ander bestand tellen niet mee.
        let rel = release_json(&[("app_1.0_amd64.deb", 1000, None), ("app-1.0-universal.dmg", 1000, None), ("app-1.0-universal.dmg.sha256", 64, None), ("app-1.0-universal.dmg.sig", 64, None)]);
        let raw = repo_raw(5000, Some("MIT"), "Organization", "2026-12-01T00:00:00Z", false);
        let k = beoordeel(&raw, parse_repo(&raw), Some(parse_release(&rel)), "linux", "x64", now());
        assert!(k.controlesom.starts_with("Niet te controleren"), "{}", k.controlesom);
        let codes: Vec<&str> = k.waarschuwingen.iter().map(|w| w.code.as_str()).collect();
        assert_eq!(codes, vec!["geen_controlesom", "geen_handtekening"]);
        assert!(!k.ondertekening.contains("Windows"), "op Linux geen Windows-tekst: {}", k.ondertekening);
        let k = beoordeel(&raw, parse_repo(&raw), Some(parse_release(&rel)), "macos", "arm64", now());
        assert!(k.controlesom.starts_with("Beschikbaar als los") && k.waarschuwingen.is_empty(), "{:?}", k.waarschuwingen);
        // Verzamellijst SHA256SUMS telt voor elk bestand.
        let rel = release_json(&[("app_1.0_amd64.deb", 1000, None), ("SHA256SUMS", 64, None)]);
        let k = beoordeel(&raw, parse_repo(&raw), Some(parse_release(&rel)), "linux", "x64", now());
        assert!(k.controlesom.starts_with("Beschikbaar als los"));
    }

    #[test]
    fn nieuwere_versie_zonder_bestand_en_volle_lijst_worden_eerlijk_gemeld() {
        let (_d, p) = paths();
        let lijst = serde_json::json!([release_tag("v2.0", false, &[("app-2.0-x64.msi", 1000, None)]), release_tag("v1.0", false, &[("app_1.0_amd64.deb", 1000, None)])]);
        let (url, _) = server(vec![("200 OK", vec![], repo_raw(5000, Some("MIT"), "Organization", "2026-12-01T00:00:00Z", false).to_string()), ("200 OK", vec![], lijst.to_string())]);
        let k = kaart(&p, &url, "acme/tool", "linux", "x64", now()).unwrap();
        assert_eq!(k.release.as_ref().unwrap().tag, "v1.0");
        let w = k.waarschuwingen.iter().find(|w| w.code == "nieuwere_versie").unwrap();
        assert!(w.tekst.contains("v2.0") && w.tekst.contains("Linux (x64)"), "{}", w.tekst);
        // 100 voorlopige versies: niet beweren dat er "alleen" voorlopige zijn.
        let vol: Vec<Value> = (0..100).map(|i| release_tag(&format!("nightly-{i}"), true, &[("app_amd64.deb", 1000, None)])).collect();
        let (url, _) = server(vec![("200 OK", vec![], repo_raw(5000, Some("MIT"), "Organization", "2026-12-01T00:00:00Z", false).to_string()), ("200 OK", vec![], serde_json::json!(vol).to_string())]);
        let k = kaart(&p, &url, "acme/tool", "linux", "x64", now()).unwrap();
        let w = k.waarschuwingen.iter().find(|w| w.code == "voorlopig").unwrap();
        assert!(w.tekst.contains("laatste 100 releases") && !w.tekst.starts_with("Alleen"), "{}", w.tekst);
    }

    #[test]
    fn noodstop_limiet_en_geen_internet() {
        let (_d, p) = paths();
        crate::store::set_emergency_stop(&p, true, "test").unwrap();
        // Noodstop: geen enkel verzoek (er draait geen server; een verzoek zou een andere fout geven).
        assert!(kaart(&p, "http://127.0.0.1:9", "a/b", "linux", "x64", now()).unwrap_err().contains("noodstop"));
        assert!(zoeken(&p, "http://127.0.0.1:9", "json", "").unwrap_err().contains("noodstop"));
        crate::store::set_emergency_stop(&p, false, "").unwrap();
        let reset = (chrono::Utc::now().timestamp() + 1200).to_string();
        let (url, _) = server(vec![("403 Forbidden", vec![("x-ratelimit-remaining", "0".into()), ("x-ratelimit-reset", reset)], "{}".into())]);
        let e = zoeken(&p, &url, "json parser", "").unwrap_err();
        assert!(e.contains("limiet") && e.contains("60 per uur"), "{e}");
        let e = kaart(&p, "http://127.0.0.1:9", "a/b", "linux", "x64", now()).unwrap_err();
        assert!(e.contains("niet bereikbaar"), "{e}");
        // Ongeldige naam gaat niet het internet op.
        assert!(kaart(&p, "http://127.0.0.1:9", "../etc", "linux", "x64", now()).unwrap_err().contains("Ongeldige"));
    }

    /// Echt bewijs tegen api.github.com (alleen lezen, openbaar). Draaien met
    /// `cargo test --lib github_software::tests::echt -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn echt_kaart_van_openbare_repository() {
        let (_d, p) = paths();
        let name = std::env::var("ARNET_ECHT_REPO").unwrap_or_else(|_| "BurntSushi/ripgrep".into());
        let (os, arch) = dit_systeem();
        let k = kaart(&p, crate::github::API_URL, &name, &os, &arch, chrono::Utc::now()).unwrap();
        println!("{}", kaart_text(&k));
        assert!(k.release.is_some());
    }
}
