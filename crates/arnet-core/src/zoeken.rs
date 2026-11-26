//! Zoeken op internet voor ARIA (B158, ARIA Universal fase 3).
//!
//! Twee aanbieders achter één functie:
//! - **Brave Search** (web), alleen als de gebruiker zelf een sleutel heeft opgeslagen (`brave_search_api_key` in de
//!   keyring; Brave heeft een gratis abonnement). Nooit stil een betaalde dienst: zonder sleutel geen Brave.
//! - **Wikipedia** (Nederlands, en Engels als dat te weinig geeft): gratis, zonder sleutel. Dit is geen volledige
//!   zoekmachine; ARIA zegt eerlijk welke bron gebruikt is.
//!
//! Elk resultaat heeft titel, link en (waar de bron die geeft) een tijd. Teksten van buiten zijn data voor het
//! scherm, nooit opdrachten. Alleen lezen (GET) via `http::agent`; dubbele links één keer.

use crate::ai::Endpoints;
use serde::Serialize;
use serde_json::Value;
use std::time::Duration;

const BRAVE: &str = "https://api.search.brave.com/res/v1/web/search";

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Treffer {
    pub titel: String,
    pub url: String,
    pub fragment: String,
    pub tijd: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Zoekresultaat {
    pub vraag: String,
    /// "Brave Search" of "Wikipedia".
    pub aanbieder: String,
    pub treffers: Vec<Treffer>,
    pub opgehaald: String,
}

fn http() -> crate::http::Http {
    crate::http::agent(Duration::from_secs(15))
}

fn base(endpoints: &Endpoints, prod: &str, test_path: &str) -> String {
    match &endpoints.live {
        Some(b) => format!("{}{test_path}", b.trim_end_matches('/')),
        None => prod.to_string(),
    }
}

fn net(dienst: &str, e: ureq::Error) -> String {
    match e {
        ureq::Error::Status(401, _) | ureq::Error::Status(403, _) => format!("{dienst} weigert de sleutel"),
        ureq::Error::Status(429, _) => format!("{dienst}: te veel zoekopdrachten, probeer het later"),
        ureq::Error::Status(code, _) => format!("{dienst} gaf foutcode {code}"),
        _ => format!("{dienst} is nu niet bereikbaar"),
    }
}

/// HTML-tags en entiteiten uit een zoekfragment halen.
fn kaal(t: &str) -> String {
    let mut out = String::new();
    let mut tag = false;
    for c in t.chars() {
        match c {
            '<' => tag = true,
            '>' => tag = false,
            _ if !tag => out.push(c),
            _ => {}
        }
    }
    out.replace("&quot;", "\"").replace("&amp;", "&").replace("&#39;", "'").replace("&lt;", "<").replace("&gt;", ">").split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Zoek op internet. `brave_key` = de sleutel uit de keyring (of `None`).
pub fn zoek_met(endpoints: &Endpoints, vraag: &str, brave_key: Option<&str>) -> Result<Zoekresultaat, String> {
    let vraag = vraag.trim();
    if vraag.chars().count() < 2 || vraag.chars().count() > 200 {
        return Err("Zoek op 2 tot 200 tekens".into());
    }
    let (aanbieder, mut treffers) = match brave_key.filter(|k| !k.trim().is_empty()) {
        Some(key) => ("Brave Search", brave(endpoints, vraag, key)?),
        None => {
            let mut t = wikipedia(endpoints, vraag, "nl")?;
            if t.len() < 3 {
                t.extend(wikipedia(endpoints, vraag, "en").unwrap_or_default());
            }
            ("Wikipedia", t)
        }
    };
    let mut gezien = std::collections::HashSet::new();
    treffers.retain(|t| (t.url.starts_with("https://") || t.url.starts_with("http://")) && gezien.insert(t.url.clone()));
    treffers.truncate(6);
    Ok(Zoekresultaat { vraag: vraag.to_string(), aanbieder: aanbieder.into(), treffers, opgehaald: crate::store::now() })
}

/// Zoals `zoek_met`, met de sleutel uit de keyring (als die er is).
pub fn zoek(endpoints: &Endpoints, vraag: &str) -> Result<Zoekresultaat, String> {
    // In unit tests nooit de echte OS-keyring van het ontwikkelsysteem lezen (B248);
    // Brave Search wordt in tests rechtstreeks via `zoek_met` met een test-sleutel getoetst.
    #[cfg(test)]
    let key: Option<String> = None;
    #[cfg(not(test))]
    let key = crate::secrets::get("brave_search_api_key").ok().flatten();
    zoek_met(endpoints, vraag, key.as_deref())
}

fn brave(endpoints: &Endpoints, vraag: &str, key: &str) -> Result<Vec<Treffer>, String> {
    let v: Value = http()
        .get(&base(endpoints, BRAVE, "/brave/res/v1/web/search"))
        .set("Accept", "application/json")
        .set("X-Subscription-Token", key)
        .query("q", vraag)
        .query("count", "8")
        .call()
        .map_err(|e| net("Brave Search", e))?
        .into_json()
        .map_err(|_| "Brave Search gaf een onverwacht antwoord")?;
    Ok(v["web"]["results"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|r| Treffer {
                    titel: kaal(r["title"].as_str().unwrap_or("")),
                    url: r["url"].as_str().unwrap_or("").to_string(),
                    fragment: kaal(r["description"].as_str().unwrap_or("")).chars().take(300).collect(),
                    tijd: r["page_age"].as_str().or(r["age"].as_str()).map(str::to_string),
                })
                .filter(|t| !t.titel.is_empty())
                .collect()
        })
        .unwrap_or_default())
}

fn wikipedia(endpoints: &Endpoints, vraag: &str, taal: &str) -> Result<Vec<Treffer>, String> {
    let prod = format!("https://{taal}.wikipedia.org/w/api.php");
    let v: Value = http()
        .get(&base(endpoints, &prod, &format!("/wiki/{taal}/w/api.php")))
        .query("action", "query")
        .query("list", "search")
        .query("srsearch", vraag)
        .query("srlimit", "5")
        .query("srprop", "snippet|timestamp")
        .query("format", "json")
        // Wikipedia vraagt een herkenbare programmanaam (anders 403/429); geen persoonlijke gegevens.
        .set("User-Agent", "ARNET-Desktop/1.0 (desktop assistant)")
        .call()
        .map_err(|e| net("Wikipedia", e))?
        .into_json()
        .map_err(|_| "Wikipedia gaf een onverwacht antwoord")?;
    Ok(v["query"]["search"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|r| {
                    let titel = r["title"].as_str()?.to_string();
                    let url = format!("https://{taal}.wikipedia.org/wiki/{}", titel.replace(' ', "_"));
                    Some(Treffer { fragment: kaal(r["snippet"].as_str().unwrap_or("")), tijd: r["timestamp"].as_str().map(str::to_string), titel, url })
                })
                .collect()
        })
        .unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Write};

    /// Nagebootste zoekdiensten: per pad een antwoord; bewaart de verzoeken (pad en headers).
    fn server(routes: Vec<(&'static str, String)>) -> (String, std::sync::Arc<std::sync::Mutex<Vec<String>>>) {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let log = seen.clone();
        std::thread::spawn(move || {
            for s in listener.incoming().flatten() {
                let mut s = s;
                let mut r = BufReader::new(s.try_clone().unwrap());
                let mut head = String::new();
                loop {
                    let mut l = String::new();
                    if r.read_line(&mut l).unwrap() == 0 || l == "\r\n" {
                        break;
                    }
                    head.push_str(&l);
                }
                let path = head.split_whitespace().nth(1).unwrap_or("").to_string();
                log.lock().unwrap().push(head.clone());
                let (status, body) = match routes.iter().find(|(p, _)| path.starts_with(p)) {
                    Some((_, b)) => ("200 OK", b.clone()),
                    None => ("404 Not Found", String::new()),
                };
                let _ = write!(s, "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
            }
        });
        (base, seen)
    }

    #[test]
    fn zonder_sleutel_wikipedia_met_links_en_zonder_html() {
        let (base, seen) = server(vec![
            ("/wiki/nl/", r#"{"query":{"search":[{"title":"Kunstmatige intelligentie","snippet":"<span class=\"searchmatch\">Kunstmatige</span> intelligentie is","timestamp":"2026-11-14T15:01:18Z"}]}}"#.into()),
            ("/wiki/en/", r#"{"query":{"search":[{"title":"Artificial intelligence","snippet":"AI is","timestamp":"2026-11-15T10:00:00Z"}]}}"#.into()),
        ]);
        let e = Endpoints { live: Some(base), ..Endpoints::default() };
        let r = zoek_met(&e, "kunstmatige intelligentie", None).unwrap();
        assert_eq!(r.aanbieder, "Wikipedia");
        assert_eq!(r.treffers[0].url, "https://nl.wikipedia.org/wiki/Kunstmatige_intelligentie");
        assert_eq!(r.treffers[0].fragment, "Kunstmatige intelligentie is", "geen HTML");
        assert_eq!(r.treffers.len(), 2, "te weinig Nederlands: Engels erbij");
        assert!(seen.lock().unwrap().iter().all(|h| !h.contains("X-Subscription-Token")), "zonder sleutel nooit Brave");
    }

    #[test]
    fn met_eigen_sleutel_brave_en_sleutel_alleen_in_header() {
        let (base, seen) = server(vec![("/brave/", r#"{"web":{"results":[{"title":"Nieuw AI-model","url":"https://example.com/ai","description":"Een <strong>nieuw</strong> model","page_age":"2026-11-17T09:00:00"},{"title":"Dubbel","url":"https://example.com/ai","description":"x"},{"title":"Onveilig","url":"javascript:alert(1)","description":"x"}]}}"#.into())]);
        let e = Endpoints { live: Some(base), ..Endpoints::default() };
        let r = zoek_met(&e, "nieuwste AI ontwikkelingen", Some("geheime-sleutel-123")).unwrap();
        assert_eq!(r.aanbieder, "Brave Search");
        assert_eq!(r.treffers.len(), 1, "dubbel en onveilige link weg");
        assert_eq!(r.treffers[0].fragment, "Een nieuw model");
        let h = seen.lock().unwrap()[0].clone();
        assert!(h.to_lowercase().contains("x-subscription-token: geheime-sleutel-123"));
        assert!(!h.lines().next().unwrap().contains("geheime-sleutel-123"), "sleutel nooit in het adres");
    }

    #[test]
    fn foute_sleutel_en_onbereikbaar_eerlijk() {
        let dicht = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
        let e = Endpoints { live: Some(format!("http://{dicht}")), ..Endpoints::default() };
        assert!(zoek_met(&e, "test", None).unwrap_err().contains("niet bereikbaar"));
        assert!(zoek_met(&e, "x", None).is_err(), "te kort");
    }

    #[test]
    #[ignore]
    fn echt_wikipedia() {
        // Handmatig: cargo test --lib echt_wikipedia -- --ignored --nocapture
        println!("{:?}", zoek_met(&Endpoints::default(), "nieuwste ontwikkelingen kunstmatige intelligentie", None));
    }
}
