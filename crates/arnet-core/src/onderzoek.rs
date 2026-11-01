//! Bronnen zoeken voor onderwijs en onderzoek (K7, docs/KOPPELINGEN.md): OpenAlex, Crossref en
//! arXiv. Alle drie gratis en zonder sleutel; ARNET leest alleen. Daarbij:
//! - bronnen bewaren als **BibTeX** (voor Zotero, JabRef, LaTeX) in Lessen/Hand-outs;
//! - een **antwoord met bronvermelding**: de Assistent mag alleen de gevonden bronnen gebruiken en
//!   verwijst met [1], [2] …; een verwijzing naar een bron die er niet is, wordt gemeld;
//! - **flashcards voor Anki** (tekstbestand met tabs, Anki: Bestand → Importeren).
//!
//! Een bron die niet antwoordt, stopt de zoekopdracht niet: de andere bronnen tellen wel, en de app
//! zegt eerlijk welke bron niet meedeed.

use crate::ai::Endpoints;
use crate::designtools::free_name;
use crate::edutools::{handout_dir, Made};
use crate::store::{append_log, Paths, Settings};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::Path;
use std::time::Duration;

pub const OPENALEX_URL: &str = "https://api.openalex.org";
pub const CROSSREF_URL: &str = "https://api.crossref.org";
pub const ARXIV_URL: &str = "https://export.arxiv.org";
/// Agent die antwoorden en flashcards schrijft (zit in elke editie).
pub const AGENT_ID: &str = "assistent";
const MAX_RESULTS: usize = 10;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Source {
    /// "openalex", "crossref" of "arxiv"
    pub origin: String,
    pub title: String,
    pub authors: Vec<String>,
    pub year: Option<i64>,
    /// Zonder https://doi.org/ ervoor; leeg als er geen is.
    pub doi: String,
    pub url: String,
    /// Waar het blad of boek in verscheen (leeg = onbekend).
    pub venue: String,
    /// Samenvatting (ingekort); leeg als de bron er geen geeft.
    pub summary: String,
    /// Gratis te lezen (open access) volgens de bron.
    pub open_access: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SearchResult {
    pub sources: Vec<Source>,
    /// Bronnen die niet meededen, met de reden.
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Card {
    pub front: String,
    pub back: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Answer {
    pub text: String,
    /// Verwijzingen naar bronnen die niet in de lijst staan (dan klopt het antwoord niet helemaal).
    pub unknown_refs: Vec<usize>,
    pub cited: Vec<usize>,
}

fn agent() -> crate::http::Http {
    crate::http::agent(Duration::from_secs(20))
}

fn clip(s: &str, n: usize) -> String {
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.chars().count() <= n {
        s
    } else {
        format!("{}…", s.chars().take(n).collect::<String>().trim_end())
    }
}

fn strip_tags(s: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for c in s.chars() {
        match c {
            '<' => inside = true,
            '>' => inside = false,
            _ if !inside => out.push(c),
            _ => {}
        }
    }
    unescape(&out)
}

fn unescape(s: &str) -> String {
    s.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&#39;", "'").replace("&amp;", "&")
}

fn bare_doi(doi: &str) -> String {
    let d = doi.trim();
    let d = d.strip_prefix("https://doi.org/").or_else(|| d.strip_prefix("http://doi.org/")).or_else(|| d.strip_prefix("doi:")).unwrap_or(d);
    d.to_string()
}

fn error(name: &str, e: ureq::Error) -> String {
    match e {
        ureq::Error::Status(429, _) => format!("{name}: te veel verzoeken, probeer het over een minuut opnieuw"),
        ureq::Error::Status(code, _) => format!("{name} gaf foutcode {code}"),
        _ => format!("{name} is niet bereikbaar"),
    }
}

/// OpenAlex geeft de samenvatting als "omgekeerde index" (woord → posities).
fn inverted_abstract(v: &Value) -> String {
    let Some(map) = v.as_object() else { return String::new() };
    let mut words: Vec<(u64, &str)> = Vec::new();
    for (word, pos) in map {
        for p in pos.as_array().into_iter().flatten().filter_map(Value::as_u64) {
            words.push((p, word));
        }
    }
    words.sort();
    words.into_iter().map(|(_, w)| w).collect::<Vec<_>>().join(" ")
}

pub fn parse_openalex(v: &Value) -> Vec<Source> {
    v["results"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|w| {
            let title = w["display_name"].as_str().or(w["title"].as_str())?.trim().to_string();
            (!title.is_empty()).then(|| Source {
                origin: "openalex".into(),
                authors: w["authorships"].as_array().into_iter().flatten().filter_map(|a| a["author"]["display_name"].as_str()).map(str::to_string).collect(),
                year: w["publication_year"].as_i64(),
                doi: bare_doi(w["doi"].as_str().unwrap_or("")),
                url: w["primary_location"]["landing_page_url"].as_str().or(w["doi"].as_str()).or(w["id"].as_str()).unwrap_or("").to_string(),
                venue: w["primary_location"]["source"]["display_name"].as_str().unwrap_or("").to_string(),
                summary: clip(&inverted_abstract(&w["abstract_inverted_index"]), 800),
                open_access: w["open_access"]["is_oa"].as_bool().unwrap_or(false),
                title: unescape(&title),
            })
        })
        .collect()
}

pub fn parse_crossref(v: &Value) -> Vec<Source> {
    v["message"]["items"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|w| {
            let title = w["title"][0].as_str()?.trim().to_string();
            (!title.is_empty()).then(|| Source {
                origin: "crossref".into(),
                authors: w["author"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|a| format!("{} {}", a["given"].as_str().unwrap_or(""), a["family"].as_str().or(a["name"].as_str()).unwrap_or("")).trim().to_string())
                    .filter(|a| !a.is_empty())
                    .collect(),
                year: w["issued"]["date-parts"][0][0].as_i64().or(w["published"]["date-parts"][0][0].as_i64()),
                doi: bare_doi(w["DOI"].as_str().unwrap_or("")),
                url: w["URL"].as_str().unwrap_or("").to_string(),
                venue: w["container-title"][0].as_str().unwrap_or("").to_string(),
                summary: clip(&strip_tags(w["abstract"].as_str().unwrap_or("")), 800),
                open_access: false,
                title: strip_tags(&title),
            })
        })
        .collect()
}

/// Tekst van het eerste element `name` in `xml` (zonder de tags).
fn tag<'a>(xml: &'a str, name: &str) -> Option<&'a str> {
    let open = format!("<{name}");
    let mut from = 0;
    while let Some(i) = xml[from..].find(&open).map(|i| i + from) {
        let rest = &xml[i + open.len()..];
        // Precies deze tag (niet <names> bij <name>).
        if rest.starts_with('>') || rest.starts_with(' ') {
            let start = i + open.len() + rest.find('>')? + 1;
            let end = xml[start..].find(&format!("</{name}>"))? + start;
            return Some(&xml[start..end]);
        }
        from = i + open.len();
    }
    None
}

/// arXiv antwoordt met een Atom-feed (XML).
pub fn parse_arxiv(xml: &str) -> Vec<Source> {
    xml.split("<entry>")
        .skip(1)
        .filter_map(|e| {
            let e = e.split("</entry>").next()?;
            let title = clip(&unescape(tag(e, "title")?), 300);
            let url = tag(e, "id").unwrap_or("").trim().to_string();
            (!title.is_empty()).then(|| Source {
                origin: "arxiv".into(),
                authors: e.split("<author>").skip(1).filter_map(|a| tag(a, "name")).map(|n| unescape(n.trim())).collect(),
                year: tag(e, "published").and_then(|p| p.trim().get(..4)?.parse().ok()),
                doi: tag(e, "arxiv:doi").map(bare_doi).unwrap_or_default(),
                venue: "arXiv (voorpublicatie, niet altijd beoordeeld)".into(),
                summary: clip(&unescape(tag(e, "summary").unwrap_or("")), 800),
                open_access: true,
                url,
                title,
            })
        })
        .collect()
}

fn norm_title(t: &str) -> String {
    t.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect()
}

/// Zoeken in de gekozen bronnen ("openalex", "crossref", "arxiv"); dubbele titels/DOI's één keer.
pub fn search(paths: &Paths, endpoints: &Endpoints, query: &str, origins: &[String]) -> Result<SearchResult, String> {
    let query = query.trim();
    if query.chars().count() < 3 || query.chars().count() > 300 {
        return Err("Zoek op minstens 3 en hooguit 300 tekens".into());
    }
    if origins.is_empty() {
        return Err("Kies minstens één bron".into());
    }
    let n = MAX_RESULTS.to_string();
    let mut all: Vec<Source> = Vec::new();
    let mut warnings = Vec::new();
    for o in origins {
        let got: Result<Vec<Source>, String> = match o.as_str() {
            "openalex" => agent()
                .get(&format!("{}/works", endpoints.openalex.trim_end_matches('/')))
                .query("search", query)
                .query("per-page", &n)
                .call()
                .map_err(|e| error("OpenAlex", e))
                .and_then(|r| r.into_json::<Value>().map_err(|_| "OpenAlex gaf een onverwacht antwoord".to_string()))
                .map(|v| parse_openalex(&v)),
            "crossref" => agent()
                .get(&format!("{}/works", endpoints.crossref.trim_end_matches('/')))
                .query("query", query)
                .query("rows", &n)
                .call()
                .map_err(|e| error("Crossref", e))
                .and_then(|r| r.into_json::<Value>().map_err(|_| "Crossref gaf een onverwacht antwoord".to_string()))
                .map(|v| parse_crossref(&v)),
            "arxiv" => agent()
                .get(&format!("{}/api/query", endpoints.arxiv.trim_end_matches('/')))
                .query("search_query", &format!("all:{query}"))
                .query("max_results", &n)
                .call()
                .map_err(|e| error("arXiv", e))
                .and_then(|r| r.into_string().map_err(|_| "arXiv gaf een onverwacht antwoord".to_string()))
                .map(|x| parse_arxiv(&x)),
            other => Err(format!("Onbekende bron: {other}")),
        };
        match got {
            Ok(list) => {
                for s in list {
                    let dup = all.iter().any(|a| (!s.doi.is_empty() && a.doi.eq_ignore_ascii_case(&s.doi)) || norm_title(&a.title) == norm_title(&s.title));
                    if !dup {
                        all.push(s);
                    }
                }
            }
            Err(e) => warnings.push(e),
        }
    }
    if all.is_empty() && warnings.len() == origins.len() {
        return Err(warnings.join("; "));
    }
    append_log(paths, "gebruiker", "Bronnen gezocht", &format!("\"{}\": {} bron(nen){}", clip(query, 80), all.len(), if warnings.is_empty() { String::new() } else { format!(" ({})", warnings.join("; ")) }))?;
    Ok(SearchResult { sources: all, warnings })
}

fn bib_escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '&' | '%' | '$' | '#' | '_' => {
                out.push('\\');
                out.push(c);
            }
            '{' | '}' | '\\' => {}
            _ => out.push(c),
        }
    }
    out
}

fn bib_key(s: &Source, used: &mut Vec<String>) -> String {
    let last = s.authors.first().and_then(|a| a.split_whitespace().last()).unwrap_or("bron");
    let word = s.title.split_whitespace().find(|w| w.chars().count() > 3).unwrap_or("titel");
    let clean = |t: &str| t.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_lowercase();
    let base = format!("{}{}{}", clean(last), s.year.map(|y| y.to_string()).unwrap_or_default(), clean(word));
    let base = if base.is_empty() { "bron".to_string() } else { base };
    let mut key = base.clone();
    let mut n = 2;
    while used.contains(&key) {
        key = format!("{base}{n}");
        n += 1;
    }
    used.push(key.clone());
    key
}

/// BibTeX voor Zotero, JabRef en LaTeX.
pub fn bibtex(sources: &[Source]) -> String {
    let mut used = Vec::new();
    sources
        .iter()
        .map(|s| {
            let kind = if s.origin == "arxiv" || s.venue.is_empty() { "misc" } else { "article" };
            let mut fields = vec![format!("  title = {{{}}}", bib_escape(&s.title))];
            if !s.authors.is_empty() {
                fields.push(format!("  author = {{{}}}", bib_escape(&s.authors.join(" and "))));
            }
            if let Some(y) = s.year {
                fields.push(format!("  year = {{{y}}}"));
            }
            if kind == "article" {
                fields.push(format!("  journal = {{{}}}", bib_escape(&s.venue)));
            }
            if !s.doi.is_empty() {
                fields.push(format!("  doi = {{{}}}", bib_escape(&s.doi)));
            }
            if !s.url.is_empty() {
                fields.push(format!("  url = {{{}}}", s.url.replace(['{', '}'], "")));
            }
            format!("@{kind}{{{},\n{}\n}}\n", bib_key(s, &mut used), fields.join(",\n"))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn check_count<T>(items: &[T], what: &str) -> Result<(), String> {
    if items.is_empty() || items.len() > 200 {
        return Err(format!("Kies 1 tot 200 {what}"));
    }
    Ok(())
}

/// Bronnen bewaren als .bib in Lessen/Hand-outs (nooit iets overschrijven).
pub fn save_bibtex(paths: &Paths, base: &Path, sources: &[Source]) -> Result<Made, String> {
    check_count(sources, "bronnen")?;
    let text = bibtex(sources);
    let target = free_name(&handout_dir(base)?, "bronnen", "bib");
    std::fs::write(&target, &text).map_err(|e| format!("Kan het bronnenbestand niet bewaren: {e}"))?;
    append_log(paths, "gebruiker", "Bronnen bewaard (BibTeX)", &format!("{} bron(nen) → {}", sources.len(), target.display()))?;
    Ok(Made { path: target.display().to_string(), bytes: text.len() as u64 })
}

fn numbered(sources: &[Source]) -> String {
    sources
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let who = match s.authors.len() {
                0 => "onbekende auteur".to_string(),
                1 => s.authors[0].clone(),
                _ => format!("{} e.a.", s.authors[0]),
            };
            format!("[{}] {} ({}, {}). {}\nSamenvatting: {}", i + 1, s.title, who, s.year.map(|y| y.to_string()).unwrap_or("jaar onbekend".into()), s.venue, if s.summary.is_empty() { "(geen samenvatting beschikbaar)" } else { &s.summary })
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// Verwijzingen [n] in een tekst (ook [1, 3] en [2-4]).
pub fn refs(text: &str) -> Vec<usize> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(i) = rest.find('[') {
        rest = &rest[i + 1..];
        let Some(j) = rest.find(']') else { break };
        let inner = &rest[..j];
        if !inner.is_empty() && inner.chars().all(|c| c.is_ascii_digit() || c == ',' || c == '-' || c == ' ' || c == '–') {
            for part in inner.split(',') {
                let mut ends = part.split(['-', '–']).filter_map(|p| p.trim().parse::<usize>().ok());
                if let Some(a) = ends.next() {
                    let b = ends.next().unwrap_or(a);
                    out.extend(a..=b.min(a + 50));
                }
            }
        }
        rest = &rest[j + 1..];
    }
    out.sort();
    out.dedup();
    out
}

const ANSWER_SYSTEM: &str = "Je beantwoordt een vraag voor een docent of student, in het Nederlands. Gebruik ALLEEN de genummerde bronnen hieronder en verwijs na elke bewering met [nummer]. Staat het antwoord niet in de bronnen, zeg dat eerlijk. Verzin geen bronnen, cijfers of citaten. Een samenvatting is niet het hele artikel: wees voorzichtig met conclusies.";

/// Antwoord met bronvermelding, geschreven door de Assistent (met zijn rechten en budget).
pub fn answer(conn: &Connection, paths: &Paths, settings: &Settings, endpoints: &Endpoints, question: &str, sources: &[Source]) -> Result<Answer, String> {
    let question = question.trim();
    if question.chars().count() < 3 || question.chars().count() > 1000 {
        return Err("Stel een vraag van 3 tot 1.000 tekens".into());
    }
    if sources.is_empty() || sources.len() > 20 {
        return Err("Kies 1 tot 20 bronnen om het antwoord op te baseren".into());
    }
    let prompt = format!("Vraag: {question}\n\nBronnen:\n{}", numbered(sources));
    let text = crate::agentconfig::generate(conn, settings, endpoints, AGENT_ID, ANSWER_SYSTEM, &prompt)?;
    let cited = refs(&text);
    let unknown_refs: Vec<usize> = cited.iter().copied().filter(|n| *n == 0 || *n > sources.len()).collect();
    append_log(paths, "Assistent", "Antwoord met bronnen", &format!("{} bron(nen), {} verwijzing(en){}", sources.len(), cited.len(), if unknown_refs.is_empty() { String::new() } else { format!(", {} naar een bron die niet bestaat", unknown_refs.len()) }))?;
    Ok(Answer { text, cited: cited.into_iter().filter(|n| *n >= 1 && *n <= sources.len()).collect(), unknown_refs })
}

const CARDS_SYSTEM: &str = "Je maakt flashcards om te leren, in de taal van de tekst. Alleen feiten die in de tekst staan; niets verzinnen. Korte vraag op de voorkant, kort antwoord op de achterkant. Antwoord met precies één JSON-object: {\"kaarten\": [{\"voor\": \"...\", \"achter\": \"...\"}]} met 5 tot 20 kaarten.";

/// Flashcards uit een tekst (lesstof of samenvattingen) laten maken door de Assistent.
pub fn make_cards(conn: &Connection, settings: &Settings, endpoints: &Endpoints, text: &str) -> Result<Vec<Card>, String> {
    let text = text.trim();
    if text.chars().count() < 50 || text.chars().count() > 20_000 {
        return Err("Plak een tekst van 50 tot 20.000 tekens".into());
    }
    let out = crate::agentconfig::generate(conn, settings, endpoints, AGENT_ID, CARDS_SYSTEM, text)?;
    let v = crate::opdracht::parse_json(&out).ok_or("De AI gaf geen bruikbare kaarten (geen JSON); probeer opnieuw")?;
    let cards: Vec<Card> = v["kaarten"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|c| {
            let front = clip(c["voor"].as_str()?, 500);
            let back = clip(c["achter"].as_str()?, 1000);
            (!front.is_empty() && !back.is_empty()).then_some(Card { front, back })
        })
        .take(50)
        .collect();
    if cards.is_empty() {
        return Err("De AI gaf geen kaarten; probeer opnieuw".into());
    }
    Ok(cards)
}

/// Kaarten als Anki-tekstbestand (tab tussen voor- en achterkant; Anki: Bestand → Importeren).
pub fn anki_text(cards: &[Card]) -> String {
    let field = |s: &str| s.replace(['\t', '\r'], " ").replace('\n', "<br>");
    let mut out = String::from("#separator:tab\n#html:true\n");
    for c in cards {
        out.push_str(&format!("{}\t{}\n", field(&c.front), field(&c.back)));
    }
    out
}

pub fn save_anki(paths: &Paths, base: &Path, cards: &[Card]) -> Result<Made, String> {
    check_count(cards, "kaarten")?;
    if cards.iter().any(|c| c.front.trim().is_empty() || c.back.trim().is_empty()) {
        return Err("Elke kaart heeft een voor- en achterkant".into());
    }
    let text = anki_text(cards);
    let target = free_name(&handout_dir(base)?, "flashcards-anki", "txt");
    std::fs::write(&target, &text).map_err(|e| format!("Kan de flashcards niet bewaren: {e}"))?;
    append_log(paths, "gebruiker", "Flashcards bewaard (Anki)", &format!("{} kaart(en) → {}", cards.len(), target.display()))?;
    Ok(Made { path: target.display().to_string(), bytes: text.len() as u64 })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use crate::youtube::tests::server;
    use serde_json::json;

    fn setup() -> (tempfile::TempDir, Paths, std::path::PathBuf) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        let base = d.path().join("Lessen");
        std::fs::create_dir_all(&base).unwrap();
        (d, p, base)
    }

    fn json_resp(v: Value) -> (&'static str, Vec<(&'static str, String)>, String) {
        ("200 OK", vec![("Content-Type", "application/json".to_string())], v.to_string())
    }

    const ARXIV: &str = r#"<?xml version="1.0" encoding="UTF-8"?><feed xmlns="http://www.w3.org/2005/Atom"><title>ArXiv Query</title>
<entry><id>http://arxiv.org/abs/2101.00001v1</id><published>2021-01-01T00:00:00Z</published><title>Photosynthesis &amp; Light
 Harvesting</title><summary>We study light.</summary><author><name>Ada Lovelace</name></author><author><name>Alan Turing</name></author><arxiv:doi>10.1234/arx.1</arxiv:doi></entry>
<entry><id>http://arxiv.org/abs/2101.00002v1</id><published>2020-05-01T00:00:00Z</published><title>Een Tweede Studie</title><summary>Iets anders.</summary><author><name>Grace Hopper</name></author></entry></feed>"#;

    fn openalex() -> Value {
        json!({"results": [
            {"display_name": "Fotosynthese in bladeren", "publication_year": 2019, "doi": "https://doi.org/10.1000/ABC", "authorships": [{"author": {"display_name": "Marie Curie"}}],
             "primary_location": {"landing_page_url": "https://blad.nl/1", "source": {"display_name": "Tijdschrift voor Biologie"}}, "open_access": {"is_oa": true},
             "abstract_inverted_index": {"Bladeren": [0], "vangen": [1], "licht": [2]}},
            {"display_name": "", "publication_year": 2000}
        ]})
    }

    fn crossref() -> Value {
        json!({"message": {"items": [
            {"title": ["Fotosynthese in Bladeren!"], "DOI": "10.1000/abc", "URL": "https://doi.org/10.1000/abc", "issued": {"date-parts": [[2019]]}},
            {"title": ["Chlorofyl &amp; <i>kleur</i>"], "DOI": "10.1000/xyz", "URL": "https://doi.org/10.1000/xyz", "author": [{"given": "Rosalind", "family": "Franklin"}], "issued": {"date-parts": [[2018, 3]]},
             "container-title": ["Nature_Test"], "abstract": "<jats:p>Groen &amp; mooi.</jats:p>"}
        ]}})
    }

    #[test]
    fn lezen_van_de_drie_bronnen() {
        let a = parse_openalex(&openalex());
        assert_eq!(a.len(), 1, "lege titel overgeslagen");
        assert_eq!((a[0].doi.as_str(), a[0].summary.as_str(), a[0].venue.as_str(), a[0].open_access), ("10.1000/ABC", "Bladeren vangen licht", "Tijdschrift voor Biologie", true));
        let c = parse_crossref(&crossref());
        assert_eq!(c[1].title, "Chlorofyl & kleur");
        assert_eq!((c[1].authors[0].as_str(), c[1].year, c[1].summary.as_str()), ("Rosalind Franklin", Some(2018), "Groen & mooi."));
        let x = parse_arxiv(ARXIV);
        assert_eq!(x.len(), 2);
        assert_eq!(x[0].title, "Photosynthesis & Light Harvesting");
        assert_eq!((x[0].authors.clone(), x[0].year, x[0].doi.as_str()), (vec!["Ada Lovelace".to_string(), "Alan Turing".to_string()], Some(2021), "10.1234/arx.1"));
        assert_eq!(x[1].url, "http://arxiv.org/abs/2101.00002v1");
    }

    #[test]
    fn zoeken_zonder_dubbelen_en_eerlijk_als_een_bron_faalt() {
        let (_d, p, _) = setup();
        let (url, seen) = server(vec![
            json_resp(openalex()),
            json_resp(crossref()),
            ("503 Service Unavailable", vec![], String::new()),
        ]);
        let e = Endpoints { openalex: url.clone(), crossref: url.clone(), arxiv: url, ..Endpoints::default() };
        let r = search(&p, &e, "fotosynthese bladeren", &["openalex".into(), "crossref".into(), "arxiv".into()]).unwrap();
        assert_eq!(r.sources.len(), 2, "dezelfde DOI (hoofdletters) één keer: {:?}", r.sources);
        assert_eq!(r.warnings, vec!["arXiv gaf foutcode 503"]);
        let reqs = seen.lock().unwrap();
        assert!(reqs[0].1.starts_with("/works?search=fotosynthese") && reqs[0].1.contains("per-page=10"), "{:?}", reqs[0]);
        assert!(reqs[1].1.contains("query=fotosynthese") && reqs[2].1.starts_with("/api/query?search_query=all"));
        assert!(crate::store::read_log(&p, 5).unwrap().iter().any(|l| l.action == "Bronnen gezocht" && l.detail.contains("arXiv")));
        drop(reqs);
        assert!(search(&p, &Endpoints::default(), "ab", &["openalex".into()]).is_err());
        assert!(search(&p, &Endpoints::default(), "abc", &[]).is_err());
        // Alle bronnen falen: een fout, geen lege lijst die op "niets gevonden" lijkt.
        let (url, _) = server(vec![("500 Internal Server Error", vec![], String::new())]);
        let e = Endpoints { crossref: url, ..Endpoints::default() };
        assert_eq!(search(&p, &e, "abc", &["crossref".into()]).unwrap_err(), "Crossref gaf foutcode 500");
    }

    #[test]
    fn bibtex_en_anki_bewaren() {
        let (_d, p, base) = setup();
        let mut s = parse_crossref(&crossref());
        s.extend(parse_arxiv(ARXIV));
        let bib = bibtex(&s);
        assert!(bib.contains("@article{franklin2018chlorofyl,") && bib.contains("journal = {Nature\\_Test}"), "{bib}");
        assert!(bib.contains("@misc{lovelace2021photosynthesis,") && bib.contains("author = {Ada Lovelace and Alan Turing}") && bib.contains("Photosynthesis \\& Light"));
        assert!(bib.contains("@misc{bron2019fotosynthese,"), "zonder auteur: {bib}");
        let made = save_bibtex(&p, &base, &s).unwrap();
        assert!(made.path.ends_with("bronnen.bib"));
        assert!(save_bibtex(&p, &base, &s).unwrap().path.ends_with("bronnen-2.bib"), "nooit overschrijven");
        let cards = vec![Card { front: "Wat\tis licht?".into(), back: "Straling\nzichtbaar".into() }];
        let made = save_anki(&p, &base, &cards).unwrap();
        assert_eq!(std::fs::read_to_string(&made.path).unwrap(), "#separator:tab\n#html:true\nWat is licht?\tStraling<br>zichtbaar\n");
        assert!(save_anki(&p, &base, &[]).is_err());
    }

    #[test]
    fn verwijzingen_lezen() {
        assert_eq!(refs("Bladeren [1] en licht [2, 4] en [3-5]; niet [a] of [ ]."), vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn antwoord_met_bronnen_en_flashcards_via_de_assistent() {
        let (_d, p, _) = setup();
        let conn = open_in_memory().unwrap();
        let ollama = |text: &str| json_resp(json!({ "response": text, "prompt_eval_count": 10, "eval_count": 5 }));
        let cards = json!({"kaarten": [{"voor": "Wat vangen bladeren?", "achter": "Licht"}, {"voor": "", "achter": "x"}]}).to_string();
        let (url, seen) = server(vec![ollama("Bladeren vangen licht [1]; volgens [3] ook warmte."), ollama(&cards), ollama("geen json")]);
        let s = Settings { ai_provider: "ollama".into(), ai_model: "test".into(), ollama_url: url, ..Settings::default() };
        let sources = parse_openalex(&openalex());
        let a = answer(&conn, &p, &s, &Endpoints::default(), "Wat doen bladeren?", &sources).unwrap();
        assert_eq!((a.cited.clone(), a.unknown_refs.clone()), (vec![1], vec![3]), "[3] bestaat niet");
        let req = seen.lock().unwrap()[0].2.clone();
        assert!(req.contains("[1] Fotosynthese in bladeren (Marie Curie, 2019)") && req.contains("ALLEEN de genummerde bronnen"), "{req}");
        let c = make_cards(&conn, &s, &Endpoints::default(), &"Bladeren vangen licht met chlorofyl. ".repeat(3)).unwrap();
        assert_eq!(c, vec![Card { front: "Wat vangen bladeren?".into(), back: "Licht".into() }]);
        assert!(make_cards(&conn, &s, &Endpoints::default(), &"x".repeat(60)).unwrap_err().contains("geen bruikbare"));
        assert!(make_cards(&conn, &s, &Endpoints::default(), "te kort").is_err());
        assert!(answer(&conn, &p, &s, &Endpoints::default(), "Vraag?", &[]).is_err());
    }

    /// Echte proef tegen OpenAlex, Crossref en arXiv (internet nodig): `cargo test -- --ignored echte_bronnen`.
    #[test]
    #[ignore]
    fn echte_bronnen() {
        let (_d, p, _) = setup();
        // Elke aanbieder moet afzonderlijk slagen: één werkende bron verbergt geen storing elders.
        for provider in ["openalex", "crossref", "arxiv"] {
            let r = search(&p, &Endpoints::default(), "photosynthesis", &[provider.into()])
                .unwrap_or_else(|e| panic!("{provider} niet bevestigd: {e}"));
            assert!(r.warnings.is_empty(), "{provider}: {:?}", r.warnings);
            assert!(!r.sources.is_empty(), "{provider}: geen bronnen");
            println!("PASS {provider}: {} bronnen", r.sources.len());
        }
    }
}

