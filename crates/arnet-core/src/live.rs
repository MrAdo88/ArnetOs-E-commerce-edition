//! Live informatie voor ARIA: weer en nieuws (B156, ARIA Universal Assistant fase 3).
//!
//! - **Weer**: Open-Meteo (open-meteo.com), gratis en zonder sleutel; plaats via hun geocoder.
//! - **Nieuws**: RSS van NOS (algemeen en tech) en Tweakers (tech), gratis en zonder sleutel.
//!
//! Eerlijk: elk antwoord heeft een bron en het tijdstip van ophalen; nieuws heeft per bericht een link
//! en publicatietijd. Een bron die niet antwoordt, wordt genoemd (niets verzonnen). Titels en teksten van
//! buiten zijn data voor het scherm, nooit opdrachten. Alleen lezen (GET), via de gewone netwerkinstellingen
//! (`http::agent`: proxy en systeemcertificaten).

use crate::ai::Endpoints;
use serde::Serialize;
use serde_json::Value;
use std::time::Duration;

const GEO: &str = "https://geocoding-api.open-meteo.com/v1/search";
const FORECAST: &str = "https://api.open-meteo.com/v1/forecast";
/// (id, naam, adres, onderwerp)
const FEEDS: [(&str, &str, &str, &str); 3] = [
    ("nos-algemeen", "NOS", "https://feeds.nos.nl/nosnieuwsalgemeen", "algemeen"),
    ("nos-tech", "NOS Tech", "https://feeds.nos.nl/nosnieuwstech", "tech"),
    ("tweakers", "Tweakers", "https://tweakers.net/feeds/mixed.xml", "tech"),
];
/// Ouder nieuws telt niet als "laatste nieuws".
const MAX_UREN: i64 = 72;

fn http() -> crate::http::Http {
    crate::http::agent(Duration::from_secs(15))
}

fn url(endpoints: &Endpoints, prod: &str, test_path: &str) -> String {
    match &endpoints.live {
        Some(base) => format!("{}{test_path}", base.trim_end_matches('/')),
        None => prod.to_string(),
    }
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Weer {
    pub plaats: String,
    pub land: String,
    /// 0 = vandaag, 1 = morgen
    pub dag: u8,
    pub datum: String,
    /// Alleen bij vandaag: de temperatuur nu.
    pub temp_nu: Option<f64>,
    pub temp_min: Option<f64>,
    pub temp_max: Option<f64>,
    /// Kans op neerslag in procent (hoogste van de dag).
    pub regenkans: Option<i64>,
    pub omschrijving: String,
    pub bron: String,
    pub bron_url: String,
    /// Tijdstip van ophalen (UTC).
    pub opgehaald: String,
}

/// WMO-weercode in gewone taal (Open-Meteo-documentatie).
pub fn omschrijving(code: i64) -> &'static str {
    match code {
        0 => "onbewolkt",
        1 => "overwegend helder",
        2 => "half bewolkt",
        3 => "bewolkt",
        45 | 48 => "mist",
        51 | 53 | 55 => "motregen",
        56 | 57 => "ijzel (motregen)",
        61 => "lichte regen",
        63 => "regen",
        65 => "zware regen",
        66 | 67 => "ijzel",
        71 => "lichte sneeuw",
        73 => "sneeuw",
        75 => "zware sneeuw",
        77 => "sneeuwkorrels",
        80 | 81 => "regenbuien",
        82 => "zware regenbuien",
        85 | 86 => "sneeuwbuien",
        95 => "onweer",
        96 | 99 => "onweer met hagel",
        _ => "onbekend weertype",
    }
}

/// Het weer voor `plaats`, vandaag (`dag` 0) of morgen (1).
pub fn weer(endpoints: &Endpoints, plaats: &str, dag: u8) -> Result<Weer, String> {
    let plaats = plaats.trim();
    if plaats.chars().count() < 2 || plaats.chars().count() > 80 {
        return Err("Noem een plaats, bijvoorbeeld \"het weer in Utrecht\"".into());
    }
    if dag > 1 {
        return Err("Alleen vandaag en morgen".into());
    }
    let geo: Value = http()
        .get(&url(endpoints, GEO, "/geo/v1/search"))
        .query("name", plaats)
        .query("count", "1")
        .query("language", "nl")
        .call()
        .map_err(|e| net("Open-Meteo", e))?
        .into_json()
        .map_err(|_| "Open-Meteo gaf een onverwacht antwoord")?;
    let hit = geo["results"].get(0).ok_or_else(|| format!("Plaats \"{plaats}\" niet gevonden"))?;
    let (lat, lon) = (hit["latitude"].as_f64().ok_or("Onbekende plaats")?, hit["longitude"].as_f64().ok_or("Onbekende plaats")?);
    let f: Value = http()
        .get(&url(endpoints, FORECAST, "/v1/forecast"))
        .query("latitude", &lat.to_string())
        .query("longitude", &lon.to_string())
        .query("current", "temperature_2m,weather_code")
        .query("daily", "weather_code,temperature_2m_max,temperature_2m_min,precipitation_probability_max")
        .query("timezone", "auto")
        .query("forecast_days", "2")
        .call()
        .map_err(|e| net("Open-Meteo", e))?
        .into_json()
        .map_err(|_| "Open-Meteo gaf een onverwacht antwoord")?;
    let d = &f["daily"];
    let i = dag as usize;
    let datum = d["time"][i].as_str().ok_or("Open-Meteo gaf geen voorspelling")?.to_string();
    let code = if dag == 0 { f["current"]["weather_code"].as_i64().or(d["weather_code"][i].as_i64()) } else { d["weather_code"][i].as_i64() };
    Ok(Weer {
        plaats: hit["name"].as_str().unwrap_or(plaats).to_string(),
        land: hit["country_code"].as_str().unwrap_or("").to_string(),
        dag,
        datum,
        temp_nu: if dag == 0 { f["current"]["temperature_2m"].as_f64() } else { None },
        temp_min: d["temperature_2m_min"][i].as_f64(),
        temp_max: d["temperature_2m_max"][i].as_f64(),
        regenkans: d["precipitation_probability_max"][i].as_i64(),
        omschrijving: code.map(omschrijving).unwrap_or("onbekend weertype").to_string(),
        bron: "Open-Meteo".into(),
        bron_url: "https://open-meteo.com".into(),
        opgehaald: crate::store::now(),
    })
}

fn net(dienst: &str, e: ureq::Error) -> String {
    match e {
        ureq::Error::Status(code, _) => format!("{dienst} gaf foutcode {code}"),
        _ => format!("{dienst} is nu niet bereikbaar (geen internet of de dienst ligt eruit)"),
    }
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Bericht {
    pub titel: String,
    pub link: String,
    pub bron: String,
    /// Publicatietijd (RFC 3339, UTC), als de bron die geeft.
    pub tijd: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Nieuws {
    pub onderwerp: String,
    pub berichten: Vec<Bericht>,
    /// Bronnen die niet antwoordden (eerlijk melden).
    pub mislukt: Vec<String>,
    pub opgehaald: String,
}

/// Laatste nieuws: "algemeen" (NOS) of "tech" (NOS Tech en Tweakers). Hooguit `max` berichten, nieuwste eerst,
/// dubbele titels één keer, niet ouder dan 72 uur.
pub fn nieuws(endpoints: &Endpoints, onderwerp: &str, max: usize) -> Result<Nieuws, String> {
    let onderwerp = if onderwerp == "tech" { "tech" } else { "algemeen" };
    let mut berichten = Vec::new();
    let mut mislukt = Vec::new();
    for (id, naam, prod, ond) in FEEDS.iter().filter(|f| f.3 == onderwerp) {
        let _ = ond;
        match http().get(&url(endpoints, prod, &format!("/feeds/{id}"))).call().map_err(|e| net(naam, e)).and_then(|r| r.into_string().map_err(|_| format!("{naam} gaf een onverwacht antwoord"))) {
            Ok(xml) => berichten.extend(lees_rss(&xml, naam)),
            Err(e) => mislukt.push(e),
        }
    }
    if berichten.is_empty() && !mislukt.is_empty() {
        return Err(mislukt.join("; "));
    }
    let grens = chrono::Utc::now() - chrono::Duration::hours(MAX_UREN);
    berichten.retain(|b| b.tijd.as_deref().and_then(|t| chrono::DateTime::parse_from_rfc3339(t).ok()).is_none_or(|t| t >= grens));
    berichten.sort_by(|a, b| b.tijd.cmp(&a.tijd));
    let mut gezien = std::collections::HashSet::new();
    berichten.retain(|b| gezien.insert(b.titel.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect::<String>()));
    berichten.truncate(max.clamp(1, 20));
    Ok(Nieuws { onderwerp: onderwerp.into(), berichten, mislukt, opgehaald: crate::store::now() })
}

fn tag<'a>(s: &'a str, name: &str) -> Option<&'a str> {
    let start = s.find(&format!("<{name}"))?;
    let open_end = start + s[start..].find('>')? + 1;
    let close = s[open_end..].find(&format!("</{name}>"))? + open_end;
    Some(s[open_end..close].trim())
}

fn schoon(t: &str) -> String {
    let t = t.trim();
    let t = t.strip_prefix("<![CDATA[").and_then(|x| x.strip_suffix("]]>")).unwrap_or(t);
    t.replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#39;", "'").replace("&apos;", "'").trim().to_string()
}

/// Berichten uit een RSS-feed; alleen http(s)-links.
pub fn lees_rss(xml: &str, bron: &str) -> Vec<Bericht> {
    xml.split("<item").skip(1)
        .filter_map(|item| {
            let item = item.split("</item>").next()?;
            let titel = schoon(tag(item, "title")?);
            let link = schoon(tag(item, "link").unwrap_or(""));
            if titel.is_empty() || !(link.starts_with("https://") || link.starts_with("http://")) {
                return None;
            }
            let tijd = tag(item, "pubDate").and_then(|d| chrono::DateTime::parse_from_rfc2822(schoon(d).as_str()).ok()).map(|d| d.with_timezone(&chrono::Utc).to_rfc3339_opts(chrono::SecondsFormat::Secs, true));
            Some(Bericht { titel: titel.chars().take(200).collect(), link, bron: bron.to_string(), tijd })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Write};

    /// Nagebootste Open-Meteo en RSS-feeds: antwoord per pad.
    fn server(routes: Vec<(&'static str, String)>) -> String {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            for s in listener.incoming().flatten() {
                let mut s = s;
                let mut r = BufReader::new(s.try_clone().unwrap());
                let mut first = String::new();
                r.read_line(&mut first).unwrap();
                loop {
                    let mut l = String::new();
                    if r.read_line(&mut l).unwrap() == 0 || l == "\r\n" {
                        break;
                    }
                }
                let path = first.split_whitespace().nth(1).unwrap_or("").to_string();
                let hit = routes.iter().find(|(p, _)| path.starts_with(p));
                let (status, body) = match hit { Some((_, b)) => ("200 OK", b.clone()), None => ("404 Not Found", String::new()) };
                let _ = write!(s, "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
            }
        });
        base
    }

    #[test]
    fn weer_vandaag_en_morgen_met_bron_en_tijd() {
        let base = server(vec![
            ("/geo/v1/search", r#"{"results":[{"name":"Utrecht","latitude":52.09,"longitude":5.12,"country_code":"NL"}]}"#.into()),
            ("/v1/forecast", r#"{"current":{"temperature_2m":7.4,"weather_code":3},"daily":{"time":["2026-11-18","2026-11-19"],"weather_code":[3,61],"temperature_2m_max":[9.1,8.0],"temperature_2m_min":[4.2,3.5],"precipitation_probability_max":[20,85]}}"#.into()),
        ]);
        let e = Endpoints { live: Some(base), ..Endpoints::default() };
        let w = weer(&e, "utrecht", 0).unwrap();
        assert_eq!((w.plaats.as_str(), w.temp_nu, w.omschrijving.as_str(), w.regenkans), ("Utrecht", Some(7.4), "bewolkt", Some(20)));
        assert_eq!(w.bron, "Open-Meteo");
        assert!(!w.opgehaald.is_empty());
        let m = weer(&e, "utrecht", 1).unwrap();
        assert_eq!((m.datum.as_str(), m.temp_nu, m.omschrijving.as_str(), m.regenkans), ("2026-11-19", None, "lichte regen", Some(85)));
        assert!(weer(&e, "x", 0).is_err(), "te korte plaats");
    }

    #[test]
    fn onbekende_plaats_en_onbereikbare_dienst_eerlijk() {
        let base = server(vec![("/geo/v1/search", r#"{"generationtime_ms":0.1}"#.into())]);
        let e = Endpoints { live: Some(base), ..Endpoints::default() };
        assert!(weer(&e, "Nergenshuizen", 0).unwrap_err().contains("niet gevonden"));
        let dicht = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
        let e = Endpoints { live: Some(format!("http://{dicht}")), ..Endpoints::default() };
        assert!(weer(&e, "Utrecht", 0).unwrap_err().contains("niet bereikbaar"));
    }

    fn rss(items: &[(&str, &str, chrono::DateTime<chrono::Utc>)]) -> String {
        let body: String = items.iter().map(|(t, l, d)| format!("<item><title><![CDATA[{t}]]></title><link>{l}</link><pubDate>{}</pubDate></item>", d.to_rfc2822())).collect();
        format!("<?xml version=\"1.0\"?><rss><channel><title>X</title>{body}</channel></rss>")
    }

    #[test]
    fn nieuws_nieuwste_eerst_zonder_dubbel_en_met_bron() {
        let now = chrono::Utc::now();
        let h = chrono::Duration::hours;
        let base = server(vec![
            ("/feeds/nos-tech", rss(&[("Nieuwe AI-chip", "https://nos.nl/1", now - h(2)), ("Oud bericht", "https://nos.nl/2", now - h(200))])),
            ("/feeds/tweakers", rss(&[("Nieuwe AI-chip!", "https://tweakers.net/1", now - h(1)), ("Laptop review", "https://tweakers.net/2", now - h(3)), ("Gevaarlijk", "javascript:alert(1)", now)])),
        ]);
        let e = Endpoints { live: Some(base), ..Endpoints::default() };
        let n = nieuws(&e, "tech", 10).unwrap();
        let titels: Vec<&str> = n.berichten.iter().map(|b| b.titel.as_str()).collect();
        assert_eq!(titels, ["Nieuwe AI-chip!", "Laptop review"], "nieuwste eerst, dubbel één keer, oud en niet-http weg");
        assert_eq!(n.berichten[0].bron, "Tweakers");
        assert!(n.mislukt.is_empty());
        // Algemeen: NOS-feed ontbreekt (404) → eerlijke fout, niets verzonnen.
        assert!(nieuws(&e, "algemeen", 5).unwrap_err().contains("NOS"));
    }

    #[test]
    #[ignore]
    fn echt_weer_en_nieuws() {
        // Handmatig, met internet: cargo test --lib echt_weer -- --ignored --nocapture
        let e = Endpoints::default();
        println!("{:?}", weer(&e, "Utrecht", 0));
        println!("{:?}", weer(&e, "Utrecht", 1));
        let n = nieuws(&e, "tech", 5);
        println!("{:?}", n.as_ref().map(|n| (&n.berichten, &n.mislukt)));
        let a = nieuws(&e, "algemeen", 5);
        println!("{:?}", a.as_ref().map(|n| n.berichten.len()));
    }
}
