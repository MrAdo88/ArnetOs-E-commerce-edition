//! B513: ARIA bouwt en kloont websites, voor ondernemers die websites maken voor hun klanten.
//!
//! - **Bouwen** (`website_bouwen`): ARIA maakt met haar eigen AI-model (zelfde model, rechten en budget als altijd,
//!   B208) eerst een kort plan en schrijft daarna elk bestand apart: `styles.css`, zo nodig `script.js`, en elke pagina.
//!   Per bestand een eigen aanroep, zodat een hele site niet in één te lang antwoord hoeft (en niet halverwege afbreekt).
//! - **Klonen** (`website_klonen`): ARNET haalt een openbare website op (de startpagina en een paar pagina's die daarvandaan
//!   gelinkt zijn), met stijlen, afbeeldingen en lettertypen, en zet alles lokaal neer zodat de kopie zonder internet
//!   opent. Scripts van andere partijen (statistieken, advertenties, chatknoppen) gaan eruit. Dezelfde veilige
//!   ophaalregels als ARIA's webpagina lezen: alleen openbare adressen, elke doorverwijzing opnieuw gecontroleerd.
//!
//! Beide maken altijd een NIEUWE map onder Documenten/ARNET Werk/Websites/<naam> en overschrijven nooit iets.
//! Na afloop kan de sessie aan die map gekoppeld worden (lokale sessie, B420), zodat ARIA daarna gewoon verder kan
//! met aanpassen ("maak de knoppen groen", "zet het logo van mijn klant erin") via map_lezen en map_wijzigen.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use regex::Regex;
use serde::Serialize;
use serde_json::Value;

/// Hooguit zoveel pagina's bouwt ARIA in één keer.
pub const MAX_BOUW_PAGINAS: usize = 6;
/// Hooguit zoveel pagina's kloont ARNET (de startpagina meegeteld).
pub const MAX_KLOON_PAGINAS: usize = 12;
/// Standaard aantal pagina's bij klonen.
pub const STANDAARD_KLOON_PAGINAS: usize = 8;
const MAX_ASSETS: usize = 200;
const MAX_ASSET_BYTES: u64 = 8_000_000;
const MAX_TOTAAL_BYTES: usize = 80_000_000;
const MAX_PAGINA_BYTES: u64 = 3_000_000;
const MAX_BESTAND_TEKENS: usize = 300_000;

/// Wat er gemaakt is.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct WebsiteResultaat {
    /// De nieuwe map (volledig pad).
    pub map: String,
    /// De startpagina (volledig pad naar index.html).
    pub start: String,
    /// De gemaakte bestanden (paden binnen de map).
    pub bestanden: Vec<String>,
    /// Korte uitleg in gewone taal.
    pub melding: String,
    /// Wat niet lukte of overgeslagen is.
    pub waarschuwingen: Vec<String>,
}

/// De map waaronder nieuwe websites komen: Documenten/ARNET Werk/Websites.
pub fn basis() -> PathBuf {
    crate::werkmap::basis().join("Websites")
}

/// Een nieuwe, lege map `basis/<naam>`; bestaat die al, dan `<naam> 2`, `<naam> 3`, … (nooit iets overschrijven).
pub fn nieuwe_map(basis: &Path, naam: &str) -> Result<PathBuf, String> {
    let naam = crate::werkmap::mapnaam(naam)?;
    for n in 1..=200 {
        let kandidaat = if n == 1 { basis.join(&naam) } else { basis.join(format!("{naam} {n}")) };
        if !kandidaat.exists() {
            std::fs::create_dir_all(&kandidaat).map_err(|e| format!("Kan de map voor de website niet maken: {e}"))?;
            return Ok(kandidaat);
        }
    }
    Err("Er bestaan al te veel mappen met deze naam; kies een andere naam".into())
}

/// Een veilige bestandsnaam binnen de websitemap: alleen kleine letters, cijfers, `-`, `_`, `.` en `/` voor `assets/`.
fn veilig_pad(p: &str) -> bool {
    !p.is_empty()
        && p.len() <= 120
        && !p.starts_with('/')
        && p.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "-_./".contains(c))
        && !p.split('/').any(|s| s.is_empty() || s == "." || s == "..")
}

/// Schrijft de bestanden in de (nieuwe) map. Elk pad wordt nog een keer gecontroleerd.
fn schrijf(map: &Path, bestanden: &[(String, Vec<u8>)]) -> Result<(), String> {
    for (pad, inhoud) in bestanden {
        if !veilig_pad(pad) {
            return Err(format!("Ongeldige bestandsnaam: {pad}"));
        }
        let doel = map.join(pad);
        if let Some(dir) = doel.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("Kan map niet maken: {e}"))?;
        }
        if doel.exists() {
            return Err(format!("{pad} bestaat al; ARNET overschrijft niets"));
        }
        std::fs::write(&doel, inhoud).map_err(|e| format!("Kan {pad} niet opslaan: {e}"))?;
    }
    Ok(())
}

// ---------------------------------------------------------------------------------------------------------------
// Bouwen
// ---------------------------------------------------------------------------------------------------------------

const PLAN_SYSTEM: &str = "Je bent een ervaren webdesigner en front-end ontwikkelaar. Je maakt een plan voor een statische website \
(HTML, CSS en een beetje JavaScript, zonder framework of bouwstap) op basis van de wens van een ondernemer. De ondernemer bouwt \
websites voor klanten; de site moet er professioneel, modern en verzorgd uitzien en goed werken op telefoon en computer. \
Antwoord met precies één JSON-object en niets anders: {\"titel\": \"<naam van de site>\", \"taal\": \"<taalcode, bijv. nl>\", \
\"stijl\": \"<kleuren als hex-codes, lettertypen, sfeer, in één of twee zinnen>\", \"script\": true|false, \
\"paginas\": [{\"bestand\": \"index.html\", \"titel\": \"<titel>\", \"inhoud\": \"<welke secties en wat erin staat>\"}]}. \
De eerste pagina is altijd index.html. Hooguit 6 pagina's; een onepager mag ook (alleen index.html). Bestandsnamen alleen \
kleine letters, cijfers en '-', eindigend op .html. Zet \"script\" op true als de site een mobiel menu, een slider, \
een formuliercontrole of iets anders interactiefs nodig heeft.";

const BESTAND_SYSTEM: &str = "Je bent een ervaren front-end ontwikkelaar. Je schrijft één bestand van een statische website \
(HTML5, CSS3, gewone JavaScript; geen framework, geen bouwstap, geen externe bibliotheken behalve eventueel Google Fonts). \
Regels: de site is responsive (mobiel eerst), toegankelijk (alt-teksten, labels, goede contrasten) en ziet er professioneel uit. \
Gebruik geen afbeeldingen van internet: gebruik kleurvlakken, verlopen, inline SVG-iconen of een nette placeholder met tekst \
zoals [Foto: team aan het werk]. Verzin geen feiten die alleen de ondernemer weet (adres, telefoonnummer, e-mail, prijzen, \
KvK-nummer, klantreviews, cijfers): zet daar [tussen haken] wat er ingevuld moet worden. Een contactformulier verstuurt niets \
(geen action naar een onbekende dienst); het mag alleen tonen dat het formulier nog gekoppeld moet worden. \
Antwoord met ALLEEN de volledige inhoud van het gevraagde bestand: geen uitleg, geen markdown, geen ``` eromheen.";

/// Eén pagina uit het plan.
#[derive(Clone, Debug, PartialEq)]
pub struct PlanPagina {
    pub bestand: String,
    pub titel: String,
    pub inhoud: String,
}

/// Het plan van de AI, gecontroleerd.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub titel: String,
    pub taal: String,
    pub stijl: String,
    pub script: bool,
    pub paginas: Vec<PlanPagina>,
}

fn tekst(v: &Value, n: usize) -> String {
    v.as_str().unwrap_or("").chars().filter(|c| !c.is_control() || *c == '\n').take(n).collect::<String>().trim().to_string()
}

/// Leest en controleert het plan. `None` als het geen bruikbaar plan is.
pub fn lees_plan(raw: &str) -> Option<Plan> {
    let v = crate::opdracht::parse_json(raw)?;
    let mut paginas: Vec<PlanPagina> = Vec::new();
    let mut gezien = HashSet::new();
    for p in v.get("paginas").and_then(Value::as_array).into_iter().flatten() {
        let mut bestand = tekst(&p["bestand"], 60).to_lowercase();
        if !bestand.ends_with(".html") {
            bestand.push_str(".html");
        }
        let ok = bestand.len() > 5
            && bestand.trim_end_matches(".html").chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
            && !bestand.starts_with('-');
        if !ok || !gezien.insert(bestand.clone()) {
            continue;
        }
        let titel = tekst(&p["titel"], 80);
        let inhoud = tekst(&p["inhoud"], 1_500);
        paginas.push(PlanPagina { titel: if titel.is_empty() { bestand.trim_end_matches(".html").to_string() } else { titel }, bestand, inhoud });
        if paginas.len() == MAX_BOUW_PAGINAS {
            break;
        }
    }
    // De startpagina is altijd index.html, en staat vooraan.
    match paginas.iter().position(|p| p.bestand == "index.html") {
        Some(0) => {}
        Some(i) => {
            let p = paginas.remove(i);
            paginas.insert(0, p);
        }
        None if !paginas.is_empty() => paginas[0].bestand = "index.html".into(),
        None => return None,
    }
    let taal = tekst(&v["taal"], 5).to_lowercase();
    Some(Plan {
        titel: tekst(&v["titel"], 80),
        taal: if taal.chars().all(|c| c.is_ascii_lowercase()) && (2..=3).contains(&taal.len()) { taal } else { "nl".into() },
        stijl: tekst(&v["stijl"], 600),
        script: v["script"].as_bool().unwrap_or(false),
        paginas,
    })
}

/// Haalt de bestandsinhoud uit het antwoord: zonder ```-blokken en uitleg eromheen.
pub fn bestand_uit_antwoord(raw: &str) -> String {
    let t = raw.trim();
    if let Some(start) = t.find("```") {
        let na = &t[start + 3..];
        let na = na.split_once('\n').map(|(_, rest)| rest).unwrap_or("");
        let inhoud = na.rfind("```").map(|eind| &na[..eind]).unwrap_or(na);
        return inhoud.trim().to_string() + "\n";
    }
    t.to_string() + "\n"
}

fn plan_tekst(plan: &Plan) -> String {
    let paginas = plan.paginas.iter().map(|p| format!("- {} ({}): {}", p.bestand, p.titel, p.inhoud)).collect::<Vec<_>>().join("\n");
    format!(
        "Website: {}\nTaal van de teksten: {}\nStijl: {}\nJavaScript-bestand script.js: {}\nPagina's (gebruik precies deze bestandsnamen in het menu):\n{paginas}",
        plan.titel,
        plan.taal,
        plan.stijl,
        if plan.script { "ja" } else { "nee" }
    )
}

/// Bouwt een website met de aangeleverde AI-functie `gen(systeem, vraag)`. Alleen de AI-aanroep is los, zodat dit te
/// testen is zonder echt model.
pub fn bouw_met(basis: &Path, naam: &str, opdracht: &str, gen: &dyn Fn(&str, &str) -> Result<String, String>) -> Result<WebsiteResultaat, String> {
    let opdracht = opdracht.trim();
    if opdracht.chars().count() < 5 || opdracht.chars().count() > 6_000 {
        return Err("Beschrijf de website in 5 tot 6.000 tekens".into());
    }
    let naam_schoon = crate::werkmap::mapnaam(naam)?;
    let plan_raw = gen(PLAN_SYSTEM, &format!("Wens van de ondernemer voor de website \"{naam_schoon}\":\n{opdracht}"))?;
    let plan = lees_plan(&plan_raw).ok_or("Het AI-model gaf geen bruikbaar plan voor de website. Probeer het nog eens of beschrijf de site wat duidelijker")?;
    let context = plan_tekst(&plan);
    let mut bestanden: Vec<(String, Vec<u8>)> = Vec::new();
    let mut waarschuwingen = Vec::new();

    let css = bestand_uit_antwoord(&gen(
        BESTAND_SYSTEM,
        &format!("{context}\n\nWens van de ondernemer:\n{opdracht}\n\nSchrijf nu styles.css: het complete ontwerp voor alle pagina's (kleuren als CSS-variabelen, typografie, header met menu en mobiel menu, secties, knoppen, kaarten, formulieren, footer). Gebruik duidelijke klassennamen."),
    )?);
    if css.trim().len() < 50 || css.contains("<html") {
        return Err("Het AI-model gaf geen bruikbare stijl (styles.css). Probeer het nog eens".into());
    }
    let css: String = css.chars().take(MAX_BESTAND_TEKENS).collect();
    let mut js = String::new();
    if plan.script {
        js = bestand_uit_antwoord(&gen(
            BESTAND_SYSTEM,
            &format!("{context}\n\nDe CSS (styles.css):\n{}\n\nSchrijf nu script.js: kleine, nette JavaScript voor de interactie die deze site nodig heeft (bijv. het mobiele menu openen en sluiten). Werk alleen met elementen die er zijn (controleer op null).", css.chars().take(8_000).collect::<String>()),
        )?);
        if js.contains("<html") || js.trim().is_empty() {
            waarschuwingen.push("script.js kon niet gemaakt worden; de site werkt zonder".into());
            js.clear();
        }
    }
    bestanden.push(("styles.css".into(), css.clone().into_bytes()));
    if !js.is_empty() {
        bestanden.push(("script.js".into(), js.chars().take(MAX_BESTAND_TEKENS).collect::<String>().into_bytes()));
    }
    for p in &plan.paginas {
        let html = bestand_uit_antwoord(&gen(
            BESTAND_SYSTEM,
            &format!(
                "{context}\n\nWens van de ondernemer:\n{opdracht}\n\nDe CSS (styles.css), gebruik deze klassennamen:\n{}\n\nSchrijf nu {} (\"{}\"): {}\nEen compleet HTML5-document met <link rel=\"stylesheet\" href=\"styles.css\">{}, een menu naar alle pagina's hierboven (de huidige pagina gemarkeerd), echte, overtuigende teksten in de taal van de site en een footer.",
                css.chars().take(10_000).collect::<String>(),
                p.bestand,
                p.titel,
                p.inhoud,
                if js.is_empty() { "" } else { " en <script src=\"script.js\" defer></script>" }
            ),
        )?);
        let lower = html.to_ascii_lowercase();
        if !(lower.contains("<html") || lower.contains("<!doctype")) {
            waarschuwingen.push(format!("{} kon niet gemaakt worden (het model gaf geen HTML)", p.bestand));
            if p.bestand == "index.html" {
                return Err("Het AI-model gaf geen bruikbare startpagina (index.html). Probeer het nog eens".into());
            }
            continue;
        }
        bestanden.push((p.bestand.clone(), html.chars().take(MAX_BESTAND_TEKENS).collect::<String>().into_bytes()));
    }
    let map = nieuwe_map(basis, &naam_schoon)?;
    schrijf(&map, &bestanden)?;
    let namen: Vec<String> = bestanden.iter().map(|(p, _)| p.clone()).collect();
    let paginas = namen.iter().filter(|n| n.ends_with(".html")).count();
    Ok(WebsiteResultaat {
        start: map.join("index.html").to_string_lossy().to_string(),
        melding: format!(
            "Website \"{}\" gebouwd: {paginas} pagina('s) met eigen ontwerp in {}. Teksten tussen [haken] vul je zelf in (adres, prijzen, reviews). Vraag me gerust om aanpassingen.",
            if plan.titel.is_empty() { naam_schoon.as_str() } else { plan.titel.as_str() },
            crate::arnet_broncode::toonpad(&map)
        ),
        map: map.to_string_lossy().to_string(),
        bestanden: namen,
        waarschuwingen,
    })
}

// ---------------------------------------------------------------------------------------------------------------
// Klonen
// ---------------------------------------------------------------------------------------------------------------

/// `scheme://host[:poort]` van een adres.
fn oorsprong(url: &str) -> Option<String> {
    let (scheme, rest) = url.split_once("://")?;
    let eind = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let host = &rest[..eind];
    (!host.is_empty()).then(|| format!("{}://{}", scheme.to_ascii_lowercase(), host.to_ascii_lowercase()))
}

/// Haalt `./` en `../` uit een pad.
fn normaliseer(pad: &str) -> String {
    let mut delen: Vec<&str> = Vec::new();
    let eindigt_op_slash = pad.ends_with('/');
    for d in pad.split('/') {
        match d {
            "" | "." => {}
            ".." => {
                delen.pop();
            }
            x => delen.push(x),
        }
    }
    let mut uit = format!("/{}", delen.join("/"));
    if eindigt_op_slash && uit != "/" {
        uit.push('/');
    }
    uit
}

/// Een (relatief) adres uit de pagina omzetten naar een volledig http(s)-adres, zonder `#…`. `None` voor `data:`,
/// `mailto:`, `javascript:` enz. (die blijven zoals ze zijn).
pub fn absoluut(basis: &str, href: &str) -> Option<String> {
    let h = href.trim().replace("&amp;", "&");
    let h = h.split('#').next().unwrap_or("").trim();
    if h.is_empty() {
        return None;
    }
    let lower = h.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") {
        return Some(h.to_string());
    }
    if lower.contains(':') && !lower.starts_with('/') && lower.split(':').next().is_some_and(|s| !s.contains('/')) {
        return None; // data:, mailto:, tel:, javascript:, …
    }
    let o = oorsprong(basis)?;
    if let Some(rest) = h.strip_prefix("//") {
        let scheme = basis.split("://").next()?.to_ascii_lowercase();
        return Some(format!("{scheme}://{rest}"));
    }
    let (pad, query) = match h.split_once('?') {
        Some((p, q)) => (p, Some(q)),
        None => (h, None),
    };
    let volledig = if pad.starts_with('/') {
        normaliseer(pad)
    } else {
        let basis_pad = basis.split_once("://").map(|(_, r)| r).unwrap_or("");
        let basis_pad = basis_pad.find('/').map(|i| &basis_pad[i..]).unwrap_or("/");
        let basis_pad = basis_pad.split(['?', '#']).next().unwrap_or("/");
        let map = &basis_pad[..basis_pad.rfind('/').map(|i| i + 1).unwrap_or(0)];
        normaliseer(&format!("{map}{pad}"))
    };
    Some(match query {
        Some(q) if !q.is_empty() => format!("{o}{volledig}?{q}"),
        _ => format!("{o}{volledig}"),
    })
}

/// Bestandsnaam voor een gekloonde pagina: `/` → index.html, `/over-ons/` → over-ons.html, `/a/b.html` → a-b.html.
fn pagina_naam(url: &str) -> String {
    let pad = url.split_once("://").map(|(_, r)| r).unwrap_or("");
    let pad = pad.find('/').map(|i| &pad[i..]).unwrap_or("/");
    let pad = pad.split(['?', '#']).next().unwrap_or("/");
    let pad = pad.trim_end_matches(".html").trim_end_matches(".htm").trim_end_matches(".php").trim_end_matches(".aspx");
    let schoon: String = pad
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    let schoon: String = schoon.chars().take(60).collect();
    if schoon.is_empty() || schoon == "index" {
        "index.html".into()
    } else {
        format!("{schoon}.html")
    }
}

/// Is dit adres waarschijnlijk een gewone pagina (en geen pdf, foto, download)?
fn lijkt_pagina(url: &str) -> bool {
    let pad = url.split(['?', '#']).next().unwrap_or("").to_ascii_lowercase();
    let laatste = pad.rsplit('/').next().unwrap_or("");
    match laatste.rsplit_once('.') {
        Some((_, ext)) => ["html", "htm", "php", "asp", "aspx"].contains(&ext),
        None => true,
    }
}

/// Bestandsnaam voor een asset onder `assets/`.
fn asset_naam(url: &str, soort: &str, bezet: &HashSet<String>) -> String {
    let pad = url.split(['?', '#']).next().unwrap_or("");
    let laatste = pad.rsplit('/').next().unwrap_or("");
    let (stam, ext) = match laatste.rsplit_once('.') {
        Some((s, e)) if !e.is_empty() && e.len() <= 5 && e.chars().all(|c| c.is_ascii_alphanumeric()) => (s.to_string(), e.to_ascii_lowercase()),
        _ => (laatste.to_string(), ext_uit_type(soort).to_string()),
    };
    let stam: String = stam
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-")
        .chars()
        .take(50)
        .collect();
    let stam = if stam.is_empty() { "bestand".to_string() } else { stam };
    let ext = if ext.is_empty() { "bin".to_string() } else { ext };
    let mut naam = format!("assets/{stam}.{ext}");
    let mut n = 2;
    while bezet.contains(&naam) {
        naam = format!("assets/{stam}-{n}.{ext}");
        n += 1;
    }
    naam
}

fn ext_uit_type(soort: &str) -> &'static str {
    let s = soort.to_ascii_lowercase();
    if s.contains("css") {
        "css"
    } else if s.contains("javascript") || s.contains("ecmascript") {
        "js"
    } else if s.contains("png") {
        "png"
    } else if s.contains("jpeg") || s.contains("jpg") {
        "jpg"
    } else if s.contains("gif") {
        "gif"
    } else if s.contains("webp") {
        "webp"
    } else if s.contains("avif") {
        "avif"
    } else if s.contains("svg") {
        "svg"
    } else if s.contains("icon") {
        "ico"
    } else if s.contains("woff2") {
        "woff2"
    } else if s.contains("woff") {
        "woff"
    } else if s.contains("ttf") || s.contains("truetype") {
        "ttf"
    } else if s.contains("mp4") {
        "mp4"
    } else if s.contains("webm") {
        "webm"
    } else {
        ""
    }
}

/// Soorten bestanden die een kloon mag meenemen (geen programma's of archieven).
fn toegestane_ext(naam: &str) -> bool {
    let ext = naam.rsplit('.').next().unwrap_or("");
    ["css", "js", "mjs", "png", "jpg", "jpeg", "gif", "webp", "avif", "svg", "ico", "woff", "woff2", "ttf", "otf", "eot", "mp4", "webm", "json", "txt", "bmp"].contains(&ext)
}

static URL_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?i)url\(\s*(['"]?)([^'")]+)['"]?\s*\)"#).expect("regex"));
static IMPORT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?i)@import\s+(['"])([^'"]+)['"]"#).expect("regex"));
static TAG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<(a|img|script|link|source|video|audio|iframe|input|base)\b[^>]*>").expect("regex"));
static ATTR_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?is)\b(src|href|srcset|poster|data-src|data-srcset|integrity)\s*=\s*("([^"]*)"|'([^']*)'|([^\s>"']+))"#).expect("regex"));
static CROSSORIGIN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?i)\s+crossorigin(\s*=\s*("[^"]*"|'[^']*'|[^\s>]+))?"#).expect("regex"));
static REL_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?is)\brel\s*=\s*["']?([^"'>]+)"#).expect("regex"));
static STYLE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)(<style\b[^>]*>)(.*?)(</style>)").expect("regex"));
static STYLE_ATTR_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?is)\bstyle\s*=\s*"([^"]*)""#).expect("regex"));
static WEG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<!--arnet-script-weg-->\s*</script\s*>").expect("regex"));

/// Sleutel van een pagina: zonder `?…`, zonder afsluitende `/` en zonder `www.`, zodat beide schrijfwijzen dezelfde zijn.
fn pagina_sleutel(u: &str) -> String {
    u.split(['?', '#']).next().unwrap_or(u).trim_end_matches('/').replacen("://www.", "://", 1).to_ascii_lowercase()
}

type PaginaFn<'a> = &'a dyn Fn(&str) -> Result<(String, String), String>;
type BytesFn<'a> = &'a dyn Fn(&str) -> Result<(String, Vec<u8>), String>;

struct Kloner<'a> {
    oorsprong: String,
    bytes: BytesFn<'a>,
    /// Volledig adres → lokaal pad (of `None` als het niet lukte).
    assets: HashMap<String, Option<String>>,
    bezet: HashSet<String>,
    bestanden: Vec<(String, Vec<u8>)>,
    totaal: usize,
    mislukt: usize,
    te_groot: usize,
    scripts_weg: usize,
}

impl Kloner<'_> {
    fn zelfde_site(&self, url: &str) -> bool {
        let o = oorsprong(url).unwrap_or_default();
        let zonder_www = |s: &str| s.replacen("://www.", "://", 1);
        zonder_www(&o) == zonder_www(&self.oorsprong)
    }

    /// Haalt een asset op en geeft het lokale pad (`assets/…`), of `None` als het niet lukte.
    fn asset(&mut self, url: &str, diepte: usize) -> Option<String> {
        if let Some(bekend) = self.assets.get(url) {
            return bekend.clone();
        }
        if self.assets.len() >= MAX_ASSETS || self.totaal >= MAX_TOTAAL_BYTES {
            self.te_groot += 1;
            self.assets.insert(url.to_string(), None);
            return None;
        }
        let resultaat = (self.bytes)(url);
        let (soort, inhoud) = match resultaat {
            Ok(x) => x,
            Err(e) => {
                if e.contains("te groot") {
                    self.te_groot += 1;
                } else {
                    self.mislukt += 1;
                }
                self.assets.insert(url.to_string(), None);
                return None;
            }
        };
        let naam = asset_naam(url, &soort, &self.bezet);
        // Review: altijd een toegestane extensie (ook als de server "text/css" zegt), en JavaScript alleen van de site zelf.
        let is_css = naam.ends_with(".css");
        let is_js = naam.ends_with(".js") || naam.ends_with(".mjs");
        if !toegestane_ext(&naam) || (is_js && !self.zelfde_site(url)) || soort.to_ascii_lowercase().contains("text/html") {
            self.mislukt += 1;
            self.assets.insert(url.to_string(), None);
            return None;
        }
        self.bezet.insert(naam.clone());
        // Vooraf vastleggen, zodat een CSS-bestand dat zichzelf importeert geen eindeloze lus geeft.
        self.assets.insert(url.to_string(), Some(naam.clone()));
        let inhoud = if is_css && diepte < 3 {
            let css = String::from_utf8_lossy(&inhoud).to_string();
            self.css(&css, url, diepte + 1, "").into_bytes()
        } else {
            inhoud
        };
        self.totaal += inhoud.len();
        self.bestanden.push((naam.clone(), inhoud));
        Some(naam)
    }

    /// `url(...)` en `@import` in CSS omzetten naar lokale bestanden. `voorvoegsel` is "assets/" vanuit een pagina en
    /// "" vanuit een CSS-bestand (dat zelf al in assets/ staat).
    fn css(&mut self, css: &str, basis: &str, diepte: usize, voorvoegsel: &str) -> String {
        let url_re = &*URL_RE;
        let stap1 = IMPORT_RE
            .replace_all(css, |c: &regex::Captures| {
                let href = &c[2];
                match absoluut(basis, href).and_then(|u| self.asset(&u, diepte)) {
                    Some(lokaal) => format!("@import \"{}{}\"", voorvoegsel, lokaal.trim_start_matches("assets/")),
                    None => c[0].to_string(),
                }
            })
            .to_string();
        url_re
            .replace_all(&stap1, |c: &regex::Captures| {
                let href = c[2].trim();
                if href.to_ascii_lowercase().starts_with("data:") || href.starts_with('#') {
                    return c[0].to_string();
                }
                match absoluut(basis, href) {
                    Some(u) => match self.asset(&u, diepte) {
                        Some(lokaal) => format!("url(\"{}{}\")", voorvoegsel, lokaal.trim_start_matches("assets/")),
                        None => format!("url(\"{u}\")"),
                    },
                    None => c[0].to_string(),
                }
            })
            .to_string()
    }

    /// Eén pagina omzetten: assets lokaal, links naar gekloonde pagina's lokaal, andere links volledig, scripts van
    /// andere partijen eruit.
    fn pagina(&mut self, html: &str, basis: &str, paginas: &BTreeMap<String, String>) -> String {
        let (tag_re, attr_re, rel_re, style_re, style_attr_re) = (&*TAG_RE, &*ATTR_RE, &*REL_RE, &*STYLE_RE, &*STYLE_ATTR_RE);

        let mut uit = String::with_capacity(html.len());
        let mut laatste = 0;
        let tags: Vec<(usize, usize, String, String)> = tag_re.captures_iter(html).map(|c| {
            let m = c.get(0).expect("match");
            (m.start(), m.end(), c[1].to_ascii_lowercase(), m.as_str().to_string())
        }).collect();
        for (start, eind, naam, tag) in tags {
            uit.push_str(&html[laatste..start]);
            laatste = eind;
            if naam == "base" {
                continue; // de kopie gebruikt eigen, lokale adressen
            }
            let rel = rel_re.captures(&tag).map(|c| c[1].to_ascii_lowercase()).unwrap_or_default();
            if naam == "script" {
                if let Some(src) = attr_re.captures_iter(&tag).find(|c| c[1].eq_ignore_ascii_case("src")) {
                    let waarde = src.get(3).or(src.get(4)).or(src.get(5)).map(|m| m.as_str()).unwrap_or("");
                    let abs = absoluut(basis, waarde);
                    if !abs.as_deref().is_some_and(|u| self.zelfde_site(u)) {
                        self.scripts_weg += 1;
                        uit.push_str("<!--arnet-script-weg-->");
                        continue;
                    }
                }
            }
            let nieuw = attr_re.replace_all(&tag, |c: &regex::Captures| {
                let attr = c[1].to_ascii_lowercase();
                let waarde = c.get(3).or(c.get(4)).or(c.get(5)).map(|m| m.as_str()).unwrap_or("");
                if attr == "integrity" {
                    return String::new();
                }
                let nieuwe_waarde = match (naam.as_str(), attr.as_str()) {
                    ("a", "href") => match absoluut(basis, waarde) {
                        Some(u) => {
                            match paginas.get(&pagina_sleutel(&u)) {
                                Some(lokaal) => lokaal.clone(),
                                None => u,
                            }
                        }
                        None => waarde.to_string(),
                    },
                    ("link", "href") if rel.contains("stylesheet") || rel.contains("icon") => {
                        match absoluut(basis, waarde) {
                            Some(u) => self.asset(&u, 0).unwrap_or(u),
                            None => waarde.to_string(),
                        }
                    }
                    ("link", "href") | ("iframe", "src") => absoluut(basis, waarde).unwrap_or_else(|| waarde.to_string()),
                    (_, "srcset") | (_, "data-srcset") => waarde
                        // Kandidaten scheiden met komma + spatie: een komma ín een adres (beeld-CDN's) blijft heel.
                        .split(", ")
                        .map(|deel| {
                            let deel = deel.trim().trim_end_matches(',');
                            if deel.to_ascii_lowercase().starts_with("data:") {
                                return deel.to_string();
                            }
                            let (u, rest) = deel.split_once(char::is_whitespace).unwrap_or((deel, ""));
                            let lokaal = absoluut(basis, u).map(|abs| self.asset(&abs, 0).unwrap_or(abs)).unwrap_or_else(|| u.to_string());
                            if rest.is_empty() { lokaal } else { format!("{lokaal} {}", rest.trim()) }
                        })
                        .collect::<Vec<_>>()
                        .join(", "),
                    (_, "src") | (_, "poster") | (_, "data-src") => match absoluut(basis, waarde) {
                        Some(u) => self.asset(&u, 0).unwrap_or(u),
                        None => waarde.to_string(),
                    },
                    _ => waarde.to_string(),
                };
                format!("{}=\"{}\"", &c[1], nieuwe_waarde.replace('"', "&quot;"))
            });
            // Ook een kale `crossorigin` (zonder waarde): die blokkeert stijlen en lettertypen in een lokale kopie.
            uit.push_str(&CROSSORIGIN_RE.replace_all(&nieuw, ""));
        }
        uit.push_str(&html[laatste..]);
        // Een weggehaald script heeft nog een sluittag.
        // Alleen de direct volgende sluittag (een extern script is leeg); een tag binnen JavaScript-tekst blijft een commentaar.
        let uit = WEG_RE.replace_all(&uit, "").to_string();
        // Stijlen in de pagina zelf.
        let uit = style_re
            .replace_all(&uit, |c: &regex::Captures| {
                let css = self.css(&c[2], basis, 0, "assets/");
                format!("{}{}{}", &c[1], css, &c[3])
            })
            .to_string();
        style_attr_re
            .replace_all(&uit, |c: &regex::Captures| {
                let css = self.css(&c[1].replace("&quot;", "'"), basis, 0, "assets/");
                format!("style=\"{}\"", css.replace('"', "'"))
            })
            .to_string()
    }
}

/// Interne links op een pagina (zelfde site, gewone pagina's), in volgorde van voorkomen.
fn interne_links(html: &str, basis: &str, oorsprong_site: &str) -> Vec<String> {
    let re = Regex::new(r#"(?is)<a\b[^>]*?\bhref\s*=\s*("([^"]*)"|'([^']*)'|([^\s>"']+))"#).expect("regex");
    let zonder_www = |s: &str| s.replacen("://www.", "://", 1);
    let mut uit = Vec::new();
    let mut gezien = HashSet::new();
    for c in re.captures_iter(html) {
        let waarde = c.get(2).or(c.get(3)).or(c.get(4)).map(|m| m.as_str()).unwrap_or("");
        let Some(u) = absoluut(basis, waarde) else { continue };
        if oorsprong(&u).map(|o| zonder_www(&o)) != Some(zonder_www(oorsprong_site)) || !lijkt_pagina(&u) {
            continue;
        }
        if gezien.insert(pagina_sleutel(&u)) {
            uit.push(u.split('#').next().unwrap_or(&u).to_string());
        }
    }
    uit
}

/// Kloont een website met de aangeleverde ophaalfuncties (`pagina(url)` → (echt adres, html), `bytes(url)` →
/// (inhoudstype, bytes)). Zo is dit te testen zonder internet.
pub fn kloon_met(basis: &Path, url: &str, naam: &str, max_paginas: usize, pagina: PaginaFn, bytes: BytesFn) -> Result<WebsiteResultaat, String> {
    let url = url.trim();
    let lower = url.to_ascii_lowercase();
    if !(lower.starts_with("https://") || lower.starts_with("http://")) {
        return Err("Geef het volledige adres van de website (met https://)".into());
    }
    // "HTTPS://Site.nl/Pad" → "https://site.nl/Pad" (het pad zelf kan hoofdlettergevoelig zijn).
    let (scheme, rest) = url.split_once("://").unwrap_or(("https", url));
    let host_eind = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let url = format!("{}://{}{}", scheme.to_ascii_lowercase(), rest[..host_eind].to_ascii_lowercase(), &rest[host_eind..]);
    let url = url.as_str();
    let max_paginas = max_paginas.clamp(1, MAX_KLOON_PAGINAS);
    let (echt, html) = pagina(url)?;
    let o = oorsprong(&echt).ok_or("Ongeldig webadres")?;
    let naam = if naam.trim().is_empty() { crate::http::host_of(&echt).trim_start_matches("www.").to_string() } else { naam.trim().to_string() };
    let naam = crate::werkmap::mapnaam(&naam)?;

    // Welke pagina's: de startpagina en de eerste gelinkte pagina's van dezelfde site.
    let start_sleutel = pagina_sleutel(&echt);
    let mut paginas: BTreeMap<String, String> = BTreeMap::new();
    paginas.insert(start_sleutel.clone(), "index.html".into());
    let mut namen: HashSet<String> = HashSet::from(["index.html".to_string()]);
    let mut volgorde = vec![(start_sleutel.clone(), echt.clone(), html)];
    let mut waarschuwingen = Vec::new();
    let mut mislukte_paginas = 0;
    for link in interne_links(&volgorde[0].2, &echt, &o) {
        if paginas.len() >= max_paginas {
            break;
        }
        let sleutel = pagina_sleutel(&link);
        if paginas.contains_key(&sleutel) || sleutel == pagina_sleutel(&o) {
            continue;
        }
        match pagina(&link) {
            Ok((echt_adres, inhoud)) => {
                let mut bestand = pagina_naam(&echt_adres);
                if bestand == "index.html" {
                    continue; // verwijst terug naar de startpagina
                }
                let stam = bestand.trim_end_matches(".html").to_string();
                let mut n = 2;
                while namen.contains(&bestand) {
                    bestand = format!("{stam}-{n}.html");
                    n += 1;
                }
                namen.insert(bestand.clone());
                paginas.insert(sleutel.clone(), bestand);
                volgorde.push((sleutel, echt_adres, inhoud));
            }
            Err(_) => mislukte_paginas += 1,
        }
    }
    // De startpagina is ook bereikbaar als "https://site" zonder pad.
    paginas.entry(pagina_sleutel(&o)).or_insert_with(|| "index.html".into());

    let mut k = Kloner {
        oorsprong: o.clone(),
        bytes,
        assets: HashMap::new(),
        bezet: HashSet::new(),
        bestanden: Vec::new(),
        totaal: 0,
        mislukt: 0,
        te_groot: 0,
        scripts_weg: 0,
    };
    let mut pagina_bestanden: Vec<(String, Vec<u8>)> = Vec::new();
    for (sleutel, echt_adres, inhoud) in &volgorde {
        let lokaal = paginas.get(sleutel).cloned().unwrap_or_else(|| "index.html".into());
        let nieuw = k.pagina(inhoud, echt_adres, &paginas);
        pagina_bestanden.push((lokaal, nieuw.into_bytes()));
    }
    let datum = crate::store::now();
    let bron = format!(
        "Gekloond door ARNET op {datum} van {echt}\n\nPagina's:\n{}\n\nLet op: teksten, foto's, logo's en code van deze website zijn van de eigenaar. Gebruik deze kopie \
alleen voor een site waarvoor je toestemming hebt (bijvoorbeeld de bestaande site van je eigen klant), of als voorbeeld voor de \
opbouw. Vervang voor een nieuwe klant alle teksten, foto's, logo's en merknamen door die van de klant.\n",
        volgorde.iter().map(|(s, _, _)| format!("- {} → {}", s, paginas.get(s).cloned().unwrap_or_default())).collect::<Vec<_>>().join("\n")
    );
    let mut alles = pagina_bestanden;
    alles.append(&mut k.bestanden);
    alles.push(("bron.txt".into(), bron.into_bytes()));

    if k.scripts_weg > 0 {
        waarschuwingen.push(format!("{} script(s) van andere partijen weggelaten (statistieken, advertenties, chatknoppen)", k.scripts_weg));
    }
    if k.mislukt > 0 {
        waarschuwingen.push(format!("{} bestand(en) konden niet worden opgehaald; die laden nog van de oorspronkelijke site", k.mislukt));
    }
    if k.te_groot > 0 {
        waarschuwingen.push(format!("{} bestand(en) overgeslagen omdat ze te groot waren of de limiet bereikt was", k.te_groot));
    }
    if mislukte_paginas > 0 {
        waarschuwingen.push(format!("{mislukte_paginas} pagina('s) konden niet worden gelezen"));
    }
    let map = nieuwe_map(basis, &naam)?;
    schrijf(&map, &alles)?;
    let aantal_paginas = volgorde.len();
    let aantal_assets = alles.len() - aantal_paginas - 1;
    Ok(WebsiteResultaat {
        start: map.join("index.html").to_string_lossy().to_string(),
        melding: format!(
            "Website {} gekloond: {aantal_paginas} pagina('s) en {aantal_assets} bestand(en) (stijlen, afbeeldingen, lettertypen) in {}. De kopie opent zonder internet. Let op: teksten, foto's en logo's zijn van de eigenaar; gebruik ze alleen met toestemming en vervang ze voor een nieuwe klant. Vraag me gerust om de kopie aan te passen.",
            crate::http::host_of(&echt),
            crate::arnet_broncode::toonpad(&map)
        ),
        map: map.to_string_lossy().to_string(),
        bestanden: alles.iter().map(|(p, _)| p.clone()).collect(),
        waarschuwingen,
    })
}

/// Kloont een openbare website (alleen openbare adressen, elke doorverwijzing opnieuw gecontroleerd).
/// Ging de noodstop aan terwijl het werk liep, dan stopt het bij de volgende stap (er wordt dan niets geschreven).
fn noodstop(paths: &crate::store::Paths) -> Result<(), String> {
    if crate::store::emergency_active(paths) {
        return Err(crate::brain_core::ARIA_NOODSTOP.to_string());
    }
    Ok(())
}

pub fn kloon(paths: &crate::store::Paths, url: &str, naam: &str, max_paginas: usize) -> Result<WebsiteResultaat, String> {
    let pagina = |u: &str| {
        noodstop(paths)?;
        crate::werk::web_page(u, false, MAX_PAGINA_BYTES)
    };
    let bytes = |u: &str| {
        noodstop(paths)?;
        crate::werk::public_bytes(u, MAX_ASSET_BYTES)
    };
    let r = kloon_met(&basis(), url, naam, max_paginas, &pagina, &bytes)?;
    // Afgebroken door de noodstop: de half opgehaalde bestanden zijn niet geschreven.
    noodstop(paths)?;
    Ok(r)
}

/// Bouwt een website met ARIA's eigen model (zelfde rechten en budget als haar antwoorden).
pub fn bouw(conn: &rusqlite::Connection, paths: &crate::store::Paths, settings: &crate::store::Settings, naam: &str, opdracht: &str) -> Result<WebsiteResultaat, String> {
    let endpoints = crate::ai::Endpoints::default();
    let gen = |systeem: &str, vraag: &str| {
        noodstop(paths)?;
        crate::agentconfig::generate(conn, settings, &endpoints, crate::instellingen_cockpit::ARIA_AGENT, systeem, vraag)
    };
    bouw_met(&basis(), naam, opdracht, &gen)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Live test 18-12: `bouw` vroeg het model op onder de naam "aria". Zo'n agent bestaat niet (ARIA werkt met het
    /// model van de CEO-agent), dus elke echte bouw stopte met "Onbekende agent: aria". De AI is hier onbereikbaar:
    /// de bouw mislukt dus nog steeds (vóórdat er een map is gemaakt), maar niet meer op de agent.
    #[test]
    fn bouw_gebruikt_een_agent_die_in_het_team_staat() {
        let d = tempfile::tempdir().unwrap();
        let p = crate::store::Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        let conn = crate::db::open_in_memory().unwrap();
        assert!(crate::agents::get(&conn, crate::instellingen_cockpit::ARIA_AGENT).is_ok());
        assert!(crate::agents::get(&conn, crate::assistent::ARIA).is_err(), "\"aria\" is geen agent in het team");
        let s = crate::store::Settings { ai_provider: "ollama".into(), ai_model: "proef".into(), ollama_url: "http://127.0.0.1:9".into(), ..Default::default() };
        let fout = bouw(&conn, &p, &s, "Proef", "Een kleine proefsite met één pagina").unwrap_err();
        assert!(!fout.contains("Onbekende agent"), "{fout}");
    }

    fn tijdelijk(naam: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("arnet-websites-{naam}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn b513_absolute_adressen_worden_goed_opgelost() {
        let b = "https://www.voorbeeld.nl/diensten/web/index.html?x=1";
        assert_eq!(absoluut(b, "logo.png").as_deref(), Some("https://www.voorbeeld.nl/diensten/web/logo.png"));
        assert_eq!(absoluut(b, "../css/a.css").as_deref(), Some("https://www.voorbeeld.nl/diensten/css/a.css"));
        assert_eq!(absoluut(b, "/over-ons/").as_deref(), Some("https://www.voorbeeld.nl/over-ons/"));
        assert_eq!(absoluut(b, "//cdn.x.com/f.woff2").as_deref(), Some("https://cdn.x.com/f.woff2"));
        assert_eq!(absoluut(b, "https://ander.nl/a#b").as_deref(), Some("https://ander.nl/a"));
        assert_eq!(absoluut(b, "img.php?id=3&amp;s=2").as_deref(), Some("https://www.voorbeeld.nl/diensten/web/img.php?id=3&s=2"));
        assert_eq!(absoluut(b, "mailto:info@x.nl"), None);
        assert_eq!(absoluut(b, "data:image/png;base64,AAA"), None);
        assert_eq!(absoluut(b, "#top"), None);
        assert_eq!(absoluut("https://x.nl", "a.html").as_deref(), Some("https://x.nl/a.html"));
    }

    #[test]
    fn b513_paginanamen_zijn_veilig_en_plat() {
        assert_eq!(pagina_naam("https://x.nl/"), "index.html");
        assert_eq!(pagina_naam("https://x.nl/over-ons/"), "over-ons.html");
        assert_eq!(pagina_naam("https://x.nl/a/B_c.html?q=1"), "a-b-c.html");
        assert!(lijkt_pagina("https://x.nl/contact") && !lijkt_pagina("https://x.nl/folder.pdf"));
        assert!(veilig_pad("assets/logo.png") && !veilig_pad("../x.html") && !veilig_pad("/abs.html") && !veilig_pad("A.html"));
    }

    #[test]
    fn b513_plan_wordt_gecontroleerd_en_index_staat_vooraan() {
        let p = lees_plan(r#"{"titel":"Bakkerij","taal":"nl","stijl":"warm","script":true,"paginas":[{"bestand":"contact","titel":"Contact","inhoud":"formulier"},{"bestand":"index.html","titel":"Home","inhoud":"hero"},{"bestand":"../evil.html"},{"bestand":"contact.html"}]}"#).unwrap();
        assert_eq!(p.paginas.iter().map(|x| x.bestand.as_str()).collect::<Vec<_>>(), ["index.html", "contact.html"]);
        assert!(p.script);
        // Zonder index.html wordt de eerste pagina de startpagina.
        let p = lees_plan(r#"{"paginas":[{"bestand":"home.html"}]}"#).unwrap();
        assert_eq!(p.paginas[0].bestand, "index.html");
        assert!(lees_plan(r#"{"paginas":[]}"#).is_none());
        assert!(lees_plan("geen json").is_none());
    }

    #[test]
    fn b513_bestand_zonder_markdown() {
        assert_eq!(bestand_uit_antwoord("Hier:\n```html\n<!doctype html><p>x</p>\n```\nKlaar"), "<!doctype html><p>x</p>\n");
        assert_eq!(bestand_uit_antwoord("body{color:red}"), "body{color:red}\n");
    }

    #[test]
    fn b513_bouwen_maakt_een_nieuwe_map_met_alle_paginas_en_overschrijft_niets() {
        let basis = tijdelijk("bouw");
        let vragen = std::cell::RefCell::new(Vec::<String>::new());
        let gen = |systeem: &str, vraag: &str| -> Result<String, String> {
            vragen.borrow_mut().push(vraag.to_string());
            if systeem == PLAN_SYSTEM {
                return Ok(r#"{"titel":"Kapsalon Mooi","taal":"nl","stijl":"roze #e91e63","script":true,"paginas":[{"bestand":"index.html","titel":"Home","inhoud":"hero"},{"bestand":"prijzen.html","titel":"Prijzen","inhoud":"tabel"}]}"#.into());
            }
            if vraag.contains("Schrijf nu styles.css") {
                return Ok("```css\n:root{--roze:#e91e63}\nbody{font-family:sans-serif;margin:0}\n.knop{background:var(--roze)}\n```".into());
            }
            if vraag.contains("Schrijf nu script.js") {
                return Ok("document.querySelector('.menu')?.addEventListener('click',()=>{});".into());
            }
            let bestand = if vraag.contains("Schrijf nu index.html") { "index" } else { "prijzen" };
            Ok(format!("<!DOCTYPE html><html><head><link rel=\"stylesheet\" href=\"styles.css\"></head><body>{bestand}</body></html>"))
        };
        let r = bouw_met(&basis, "Kapsalon Mooi", "Een site voor een kapsalon met prijzen", &gen).unwrap();
        assert_eq!(r.bestanden, ["styles.css", "script.js", "index.html", "prijzen.html"]);
        let map = PathBuf::from(&r.map);
        assert!(map.ends_with("Kapsalon Mooi"));
        assert!(std::fs::read_to_string(map.join("index.html")).unwrap().contains("index"));
        assert!(std::fs::read_to_string(map.join("styles.css")).unwrap().starts_with(":root"));
        // De pagina's kregen de CSS en het menu mee.
        assert!(vragen.borrow().iter().any(|v| v.contains("Schrijf nu prijzen.html") && v.contains("--roze") && v.contains("- index.html (Home)")));
        // Nog een keer: een nieuwe map, de eerste blijft zoals hij was.
        let r2 = bouw_met(&basis, "Kapsalon Mooi", "Een site voor een kapsalon met prijzen", &gen).unwrap();
        assert!(PathBuf::from(&r2.map).ends_with("Kapsalon Mooi 2"));
        assert!(map.join("prijzen.html").is_file());
        let _ = std::fs::remove_dir_all(&basis);
    }

    #[test]
    fn b513_bouwen_zonder_bruikbaar_plan_of_startpagina_schrijft_niets() {
        let basis = tijdelijk("bouwfout");
        let gen = |_: &str, _: &str| -> Result<String, String> { Ok("sorry".into()) };
        assert!(bouw_met(&basis, "Test", "Een simpele site", &gen).is_err());
        let gen2 = |s: &str, v: &str| -> Result<String, String> {
            if s == PLAN_SYSTEM {
                Ok(r#"{"paginas":[{"bestand":"index.html"}]}"#.into())
            } else if v.contains("styles.css") && !v.contains("Schrijf nu index") {
                Ok("body{margin:0;padding:0;color:#111;background:#fff;font-family:sans-serif}".into())
            } else {
                Ok("Ik kan dat niet".into())
            }
        };
        assert!(bouw_met(&basis, "Test", "Een simpele site", &gen2).is_err());
        assert_eq!(std::fs::read_dir(&basis).unwrap().count(), 0, "geen halve website achtergelaten");
        let _ = std::fs::remove_dir_all(&basis);
    }

    #[test]
    fn b513_klonen_zet_paginas_stijlen_en_afbeeldingen_lokaal_en_haalt_vreemde_scripts_weg() {
        let basis = tijdelijk("kloon");
        let home = r#"<!doctype html><html><head><base href="https://shop.nl/">
<link rel="stylesheet" href="/css/site.css" integrity="sha384-x" crossorigin="anonymous">
<script src="https://www.googletagmanager.com/gtm.js?id=1"></script>
<script src="/js/menu.js"></script>
<style>.hero{background:url('img/hero.jpg')}</style></head>
<body><a href="/over-ons/">Over ons</a> <a href="https://shop.nl/contact">Contact</a> <a href="/brochure.pdf">pdf</a>
<a href="https://ander.nl/x">ander</a><img src="img/logo.png" srcset="img/logo.png 1x, img/logo@2x.png 2x" alt="Logo">
<div style="background-image:url(&quot;/img/bg.webp&quot;)"></div></body></html>"#;
        let pagina = |u: &str| -> Result<(String, String), String> {
            match u {
                "https://shop.nl/" => Ok((u.into(), home.into())),
                "https://shop.nl/over-ons/" => Ok(("https://shop.nl/over-ons/".into(), "<html><body><a href=\"/\">Home</a><img src=\"/img/logo.png\"></body></html>".into())),
                "https://shop.nl/contact" => Err("Pagina niet bereikbaar".into()),
                _ => Err(format!("onverwacht: {u}")),
            }
        };
        let bytes = |u: &str| -> Result<(String, Vec<u8>), String> {
            match u {
                "https://shop.nl/css/site.css" => Ok(("text/css".into(), b"@import \"base.css\";body{background:url(../img/bg.webp)}@font-face{src:url('/fonts/a.woff2')}".to_vec())),
                "https://shop.nl/css/base.css" => Ok(("text/css".into(), b"h1{color:red}".to_vec())),
                "https://shop.nl/js/menu.js" => Ok(("application/javascript".into(), b"console.log(1)".to_vec())),
                "https://shop.nl/img/hero.jpg" | "https://shop.nl/img/logo.png" | "https://shop.nl/img/logo@2x.png" | "https://shop.nl/img/bg.webp" | "https://shop.nl/fonts/a.woff2" => Ok(("image/png".into(), vec![1, 2, 3])),
                _ => Err(format!("Niet bereikbaar: {u}")),
            }
        };
        let r = kloon_met(&basis, "https://shop.nl/", "", 8, &pagina, &bytes).unwrap();
        let map = PathBuf::from(&r.map);
        assert!(map.ends_with("shop.nl") || map.ends_with("shop-nl"), "{}", r.map);
        let index = std::fs::read_to_string(map.join("index.html")).unwrap();
        assert!(index.contains("href=\"assets/site.css\"") && !index.contains("integrity") && !index.contains("crossorigin"), "{index}");
        assert!(!index.contains("googletagmanager") && index.contains("src=\"assets/menu.js\""), "{index}");
        assert!(!index.contains("<base"), "{index}");
        assert!(index.contains("href=\"over-ons.html\""), "{index}");
        assert!(index.contains("href=\"https://shop.nl/contact\""), "contact kon niet gelezen worden en blijft online: {index}");
        assert!(index.contains("href=\"https://ander.nl/x\""));
        assert!(index.contains("src=\"assets/logo.png\"") && index.contains("assets/logo-2x.png 2x"), "{index}");
        assert!(index.contains("url(\"assets/hero.jpg\")") && index.contains("assets/bg.webp"), "{index}");
        let css = std::fs::read_to_string(map.join("assets/site.css")).unwrap();
        assert!(css.contains("url(\"bg.webp\")") && css.contains("url(\"a.woff2\")") && css.contains("@import \"base.css\""), "{css}");
        assert!(map.join("assets/base.css").is_file());
        let over = std::fs::read_to_string(map.join("over-ons.html")).unwrap();
        assert!(over.contains("href=\"index.html\"") && over.contains("src=\"assets/logo.png\""), "{over}");
        assert!(std::fs::read_to_string(map.join("bron.txt")).unwrap().contains("toestemming"));
        assert!(r.waarschuwingen.iter().any(|w| w.contains("1 script")), "{:?}", r.waarschuwingen);
        assert!(r.waarschuwingen.iter().any(|w| w.contains("1 pagina")), "{:?}", r.waarschuwingen);
        let _ = std::fs::remove_dir_all(&basis);
    }

    /// Live: kloont een echte openbare site (internet nodig). `cargo test --lib b513_live -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn b513_live_klonen_van_een_echte_site() {
        let basis = tijdelijk("live");
        let url = std::env::var("ARNET_KLOON_URL").unwrap_or_else(|_| "https://www.python.org/".into());
        let pagina = |u: &str| crate::werk::web_page(u, false, MAX_PAGINA_BYTES);
        let bytes = |u: &str| crate::werk::public_bytes(u, MAX_ASSET_BYTES);
        let r = kloon_met(&basis, &url, "live", 3, &pagina, &bytes).unwrap();
        println!("{}\n{:?}\n{} bestanden: {:?}", r.melding, r.waarschuwingen, r.bestanden.len(), r.bestanden.iter().take(30).collect::<Vec<_>>());
        let index = std::fs::read_to_string(PathBuf::from(&r.map).join("index.html")).unwrap();
        assert!(index.contains("assets/"), "geen lokale bestanden in de kopie");
        assert!(r.bestanden.iter().any(|b| b.ends_with(".css")), "geen stijl gekloond");
        println!("kopie in {}", r.map);
    }

    #[test]
    fn b513_review_klonen_lastige_paginas() {
        let basis = tijdelijk("kloonreview");
        let home = r#"<html><head><link rel="stylesheet" href="/run.bat"><link rel="stylesheet" href="/a.css" crossorigin>
<script src="https://cdn.ander.nl/x.js"></script><script src="https://ander.nl/y.js"></script>
<script>document.write('<script src="https://cdn.x/y.js"><\/script>'); var ok = 1;</script></head>
<body><img srcset="https://shop.nl/w_400,c_fill/a.jpg 400w, data:image/gif;base64,R0lG 1x">
<a href="https://www.shop.nl/over">Over</a></body></html>"#;
        let pagina = |u: &str| -> Result<(String, String), String> {
            match u {
                "https://shop.nl/" => Ok((u.into(), home.into())),
                "https://www.shop.nl/over" => Ok((u.into(), "<html>over</html>".into())),
                _ => Err(format!("onverwacht: {u}")),
            }
        };
        let bytes = |u: &str| -> Result<(String, Vec<u8>), String> {
            match u {
                "https://shop.nl/run.bat" => Ok(("text/css".into(), b"del *".to_vec())),
                "https://shop.nl/a.css" => Ok(("text/css".into(), b"b{}".to_vec())),
                "https://shop.nl/w_400,c_fill/a.jpg" => Ok(("image/jpeg".into(), vec![1])),
                _ => Err(format!("Niet bereikbaar: {u}")),
            }
        };
        let r = kloon_met(&basis, "HTTPS://shop.nl/", "r", 4, &pagina, &bytes).unwrap();
        assert!(!r.bestanden.iter().any(|b| b.ends_with(".bat")), "{:?}", r.bestanden);
        let index = std::fs::read_to_string(PathBuf::from(&r.map).join("index.html")).unwrap();
        assert!(!index.contains("crossorigin") && index.contains("assets/a.css"), "{index}");
        assert!(index.contains("assets/a.jpg 400w") && index.contains("data:image/gif;base64,R0lG 1x"), "{index}");
        assert!(index.contains("var ok = 1;</script>"), "het inline script blijft heel: {index}");
        assert!(!index.contains("cdn.ander.nl") && !index.contains("ander.nl/y.js"), "{index}");
        assert!(index.contains("href=\"over.html\""), "www-variant wordt lokaal: {index}");
        let _ = std::fs::remove_dir_all(&basis);
    }

    #[test]
    fn b513_klonen_neemt_geen_programmas_of_html_als_bestand_mee() {
        let basis = tijdelijk("kloonveilig");
        let pagina = |u: &str| -> Result<(String, String), String> { Ok((u.into(), "<html><img src=\"/setup.exe\"><img src=\"/x.png\"></html>".into())) };
        let bytes = |u: &str| -> Result<(String, Vec<u8>), String> {
            if u.ends_with(".exe") { Ok(("application/octet-stream".into(), vec![0x4d, 0x5a])) } else { Ok(("text/html".into(), b"<html>".to_vec())) }
        };
        let r = kloon_met(&basis, "https://x.nl", "x", 1, &pagina, &bytes).unwrap();
        assert_eq!(r.bestanden, ["index.html", "bron.txt"]);
        let _ = std::fs::remove_dir_all(&basis);
    }
}
