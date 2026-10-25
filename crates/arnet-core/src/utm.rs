//! Campagnelinks met UTM-codes (Fase 8, Marketing Edition, B33). Een UTM-link is een gewone link
//! met extra codes (`utm_source`, `utm_medium`, `utm_campaign`, …), zodat Google Analytics en andere
//! statistieken laten zien via welke campagne een bezoeker kwam. Alles lokaal; er wordt niets verstuurd.

use crate::db::err;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};

const MAX_LINKS: i64 = 200;

#[derive(Debug, Clone, Deserialize)]
pub struct NewLink {
    /// De pagina, bijv. https://jouwwinkel.nl/zomer
    pub base: String,
    /// Waar de link staat: instagram, nieuwsbrief, google …
    pub source: String,
    /// Soort verkeer: social, email, cpc …
    pub medium: String,
    /// Naam van de campagne, bijv. zomeractie-2026
    pub campaign: String,
    #[serde(default)]
    pub term: String,
    #[serde(default)]
    pub content: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Link {
    pub id: i64,
    pub url: String,
    pub base: String,
    pub source: String,
    pub medium: String,
    pub campaign: String,
    pub created_at: String,
}

/// Waarde van een code: kleine letters, spaties worden streepjes ("Zomer Actie" → "zomer-actie"),
/// zodat dezelfde campagne in de statistieken niet in twee varianten verschijnt.
pub fn clean_value(v: &str) -> String {
    let lower = v.trim().to_lowercase();
    let mut out = String::new();
    for word in lower.split_whitespace() {
        if !out.is_empty() {
            out.push('-');
        }
        out.push_str(word);
    }
    out
}

/// Procent-codering voor een waarde in de querystring (alleen letters, cijfers en -._~ blijven).
pub(crate) fn encode(v: &str) -> String {
    let mut out = String::new();
    for b in v.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Maakt de campagnelink. Bestaande parameters van de pagina blijven staan (oude utm_-codes worden
/// vervangen), een #anker blijft achteraan.
pub fn build(link: &NewLink) -> Result<String, String> {
    let base = link.base.trim();
    let lower = base.to_ascii_lowercase();
    if !(lower.starts_with("https://") || lower.starts_with("http://")) {
        return Err("De link moet beginnen met https:// (of http://)".into());
    }
    let host = base.split("://").nth(1).unwrap_or("").split(['/', '?', '#']).next().unwrap_or("");
    if host.is_empty() || !host.contains('.') {
        return Err("Dat is geen volledige link (er ontbreekt een websitenaam zoals jouwwinkel.nl)".into());
    }
    if base.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("Er staan spaties in de link".into());
    }
    let required = [("bron (source)", &link.source), ("medium", &link.medium), ("campagne", &link.campaign)];
    for (name, value) in required {
        if clean_value(value).is_empty() {
            return Err(format!("Vul de {name} in"));
        }
    }

    let (without_fragment, fragment) = match base.split_once('#') {
        Some((a, f)) => (a, Some(f)),
        None => (base, None),
    };
    let (path, query) = match without_fragment.split_once('?') {
        Some((p, q)) => (p, q),
        None => (without_fragment, ""),
    };
    let mut params: Vec<String> = query
        .split('&')
        .filter(|p| !p.is_empty() && !p.to_ascii_lowercase().starts_with("utm_"))
        .map(str::to_string)
        .collect();
    for (key, value) in [
        ("utm_source", &link.source),
        ("utm_medium", &link.medium),
        ("utm_campaign", &link.campaign),
        ("utm_term", &link.term),
        ("utm_content", &link.content),
    ] {
        let v = clean_value(value);
        if !v.is_empty() {
            params.push(format!("{key}={}", encode(&v)));
        }
    }
    let mut url = format!("{path}?{}", params.join("&"));
    if let Some(f) = fragment {
        url.push('#');
        url.push_str(f);
    }
    Ok(url)
}

/// Maakt de link en bewaart hem in de lijst met recente campagnelinks.
pub fn create(conn: &Connection, link: &NewLink) -> Result<Link, String> {
    let url = build(link)?;
    let now = chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string();
    conn.execute(
        "INSERT INTO utm_links (url, base, source, medium, campaign, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        rusqlite::params![
            url,
            link.base.trim(),
            clean_value(&link.source),
            clean_value(&link.medium),
            clean_value(&link.campaign),
            now
        ],
    )
    .map_err(err)?;
    let id = conn.last_insert_rowid();
    // Lijst begrenzen: alleen de nieuwste bewaren
    conn.execute(
        "DELETE FROM utm_links WHERE id NOT IN (SELECT id FROM utm_links ORDER BY id DESC LIMIT ?1)",
        [MAX_LINKS],
    )
    .map_err(err)?;
    Ok(Link {
        id,
        url,
        base: link.base.trim().to_string(),
        source: clean_value(&link.source),
        medium: clean_value(&link.medium),
        campaign: clean_value(&link.campaign),
        created_at: now,
    })
}

pub fn recent(conn: &Connection, limit: i64) -> Result<Vec<Link>, String> {
    let mut stmt = conn
        .prepare("SELECT id, url, base, source, medium, campaign, created_at FROM utm_links ORDER BY id DESC LIMIT ?1")
        .map_err(err)?;
    let rows = stmt
        .query_map([limit], |r| {
            Ok(Link {
                id: r.get(0)?,
                url: r.get(1)?,
                base: r.get(2)?,
                source: r.get(3)?,
                medium: r.get(4)?,
                campaign: r.get(5)?,
                created_at: r.get(6)?,
            })
        })
        .map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

pub fn delete(conn: &Connection, id: i64) -> Result<(), String> {
    conn.execute("DELETE FROM utm_links WHERE id = ?1", [id]).map_err(err)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn link(base: &str) -> NewLink {
        NewLink {
            base: base.into(),
            source: "Instagram".into(),
            medium: "social".into(),
            campaign: "Zomer Actie 2026".into(),
            term: String::new(),
            content: String::new(),
        }
    }

    #[test]
    fn builds_a_clean_link() {
        assert_eq!(
            build(&link("https://jouwwinkel.nl/zomer")).unwrap(),
            "https://jouwwinkel.nl/zomer?utm_source=instagram&utm_medium=social&utm_campaign=zomer-actie-2026"
        );
    }

    #[test]
    fn keeps_existing_parameters_and_anchor_and_replaces_old_utm_codes() {
        let url = build(&link("https://shop.nl/p?id=7&utm_source=oud&kleur=rood#reviews")).unwrap();
        assert_eq!(
            url,
            "https://shop.nl/p?id=7&kleur=rood&utm_source=instagram&utm_medium=social&utm_campaign=zomer-actie-2026#reviews"
        );
    }

    #[test]
    fn optional_codes_and_special_characters_are_encoded() {
        let mut l = link("https://shop.nl");
        l.term = "hardloop schoenen".into();
        l.content = "knop&rood".into();
        l.campaign = "black friday €50".into();
        let url = build(&l).unwrap();
        assert!(url.contains("utm_campaign=black-friday-%E2%82%AC50"), "{url}");
        assert!(url.ends_with("&utm_term=hardloop-schoenen&utm_content=knop%26rood"), "{url}");
    }

    #[test]
    fn refuses_bad_input() {
        assert!(build(&link("jouwwinkel.nl")).unwrap_err().contains("https://"));
        assert!(build(&link("https://localhost")).unwrap_err().contains("websitenaam"));
        assert!(build(&link("https://shop.nl/a b")).unwrap_err().contains("spaties"));
        let mut l = link("https://shop.nl");
        l.campaign = "   ".into();
        assert!(build(&l).unwrap_err().contains("campagne"));
    }

    #[test]
    fn stores_recent_links_newest_first() {
        let conn = crate::db::open_in_memory().unwrap();
        let a = create(&conn, &link("https://shop.nl/a")).unwrap();
        let b = create(&conn, &link("https://shop.nl/b")).unwrap();
        assert_eq!(a.campaign, "zomer-actie-2026");
        let list = recent(&conn, 10).unwrap();
        assert_eq!(list.iter().map(|l| l.id).collect::<Vec<_>>(), vec![b.id, a.id]);
        delete(&conn, a.id).unwrap();
        assert_eq!(recent(&conn, 10).unwrap().len(), 1);
        assert!(create(&conn, &link("geen-link")).is_err());
        assert_eq!(recent(&conn, 10).unwrap().len(), 1);
    }
}
