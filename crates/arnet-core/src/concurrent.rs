//! Concurrentie- & Prijsbewaker (Markt-radar):
//!
//! Volgt door de gebruiker ingestelde openbare concurrent-URL's (strikt `http://` of `https://`,
//! met SSRF-bescherming tegen lokale en privé-netwerkadressen), haalt op aanvraag de actuele prijs
//! en voorraadstatus op, slaat prijshistorie op en zet bij een prijsverschil met 1 klik een veilig
//! tegenvoorstel klaar bij `approvals.rs`.
//!
//! Veiligheid:
//! - Gebruikt altijd `crate::http::agent` (proxy en systeemcertificaten).
//! - Controleert altijd eerst de noodstop (`emergency_active`) bij ophalen en voorstellen.
//! - Blokkeert localhost, 127.0.0.0/8, 10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16, 169.254.0.0/16, ::1.
//! - Verandert nooit automatisch eigen webshopprijzen: alleen voorstel via Goedkeuringen.
//! - Eerlijk: geen prijs op de pagina gevonden = `None`, nooit `€0,00`.

use crate::approvals::{self, Request, ACTIE};
use crate::db::{err, euro, Cents};
use crate::store::{append_log, emergency_active, now, Paths};
use crate::tasks;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::io::Read;
use std::net::IpAddr;
use std::time::Duration;

const ACTOR: &str = "Concurrentie-radar";
const MAX_WATCHES: i64 = 50;
const MAX_BODY_BYTES: u64 = 512 * 1024;

#[derive(Clone, Debug, Deserialize)]
pub struct NewCompetitorWatch {
    pub name: String,
    pub url: String,
    #[serde(default)]
    pub our_price_cents: Option<Cents>,
    #[serde(default)]
    pub notes: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct CompetitorWatch {
    pub id: i64,
    pub name: String,
    pub url: String,
    pub our_price_cents: Option<Cents>,
    pub last_price_cents: Option<Cents>,
    pub prev_price_cents: Option<Cents>,
    /// Verschil t.o.v. vorige controle (negatief = concurrent werd goedkoper).
    pub price_delta_cents: Option<Cents>,
    /// Verschil tussen onze prijs en concurrent (positief = wij zijn duurder).
    pub gap_vs_us_cents: Option<Cents>,
    /// "" | "op_voorraad" | "uitverkocht" | "onbekend"
    pub last_stock_status: String,
    pub last_checked_at: Option<String>,
    pub last_error: String,
    pub active: bool,
    pub notes: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct CompetitorSnapshot {
    pub id: i64,
    pub watch_id: i64,
    pub price_cents: Option<Cents>,
    pub stock_status: String,
    pub title_snippet: String,
    pub checked_at: String,
}

fn is_private_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            let o = v4.octets();
            v4.is_loopback()
                || v4.is_private()
                || v4.is_link_local()
                || v4.is_unspecified()
                || o[0] == 100 && (64..=127).contains(&o[1])
        }
        IpAddr::V6(v6) => {
            v6.is_loopback()
                || v6.is_unspecified()
                || (v6.segments()[0] & 0xfe00) == 0xfc00
                || (v6.segments()[0] & 0xffc0) == 0xfe80
        }
    }
}

/// Valideert een openbare http(s)-URL en blokkeert privé-/loopback-adressen (SSRF-bescherming).
pub fn validate_public_url(raw: &str, allow_loopback_for_test: bool) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("Vul een geldig webadres in (bijv. https://concurrent.nl/product)".into());
    }
    let lower = trimmed.to_ascii_lowercase();
    let rest = if lower.starts_with("https://") {
        &trimmed[8..]
    } else if lower.starts_with("http://") {
        &trimmed[7..]
    } else {
        return Err("Alleen http:// of https:// adressen zijn toegestaan".into());
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if authority.is_empty() {
        return Err("Webadres mist een domeinnaam".into());
    }
    if authority.contains('@') {
        return Err("Gebruikersnaam of wachtwoord in het webadres is niet toegestaan".into());
    }
    let host_raw = if authority.starts_with('[') {
        let end = authority.find(']').ok_or("Ongeldig IPv6-adres in webadres")?;
        &authority[1..end]
    } else {
        authority.split(':').next().unwrap_or("")
    };
    let host = host_raw.to_ascii_lowercase();
    if host.is_empty() {
        return Err("Webadres mist een domeinnaam".into());
    }
    if !allow_loopback_for_test {
        if host == "localhost"
            || host.ends_with(".localhost")
            || host.ends_with(".local")
            || host.ends_with(".internal")
            || host == "0.0.0.0"
        {
            return Err("Lokale of interne netwerkadressen zijn geblokkeerd voor je veiligheid".into());
        }
        if let Ok(ip) = host.parse::<IpAddr>() {
            if is_private_ip(ip) {
                return Err("Privé-IP-adressen zijn geblokkeerd voor je veiligheid".into());
            }
        } else if !host.contains('.') {
            return Err("Vul een volledig openbaar webadres in (bijv. https://concurrent.nl/product)".into());
        }
    }
    Ok(trimmed.to_string())
}

fn map_watch(r: &rusqlite::Row) -> rusqlite::Result<CompetitorWatch> {
    let our: Option<Cents> = r.get(3)?;
    let last: Option<Cents> = r.get(4)?;
    let prev: Option<Cents> = r.get(5)?;
    let price_delta_cents = match (last, prev) {
        (Some(l), Some(p)) => Some(l - p),
        _ => None,
    };
    let gap_vs_us_cents = match (our, last) {
        (Some(o), Some(l)) => Some(o - l),
        _ => None,
    };
    Ok(CompetitorWatch {
        id: r.get(0)?,
        name: r.get(1)?,
        url: r.get(2)?,
        our_price_cents: our,
        last_price_cents: last,
        prev_price_cents: prev,
        price_delta_cents,
        gap_vs_us_cents,
        last_stock_status: r.get(6)?,
        last_checked_at: r.get(7)?,
        last_error: r.get(8)?,
        active: r.get::<_, i64>(9)? != 0,
        notes: r.get(10)?,
        created_at: r.get(11)?,
        updated_at: r.get(12)?,
    })
}

pub fn list(conn: &Connection) -> Result<Vec<CompetitorWatch>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, name, url, our_price_cents, last_price_cents, prev_price_cents,
                    last_stock_status, last_checked_at, last_error, active, notes, created_at, updated_at
             FROM competitor_watches
             ORDER BY active DESC, id DESC",
        )
        .map_err(err)?;
    let rows = stmt.query_map([], map_watch).map_err(err)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(err)
}

pub fn get(conn: &Connection, id: i64) -> Result<CompetitorWatch, String> {
    conn.query_row(
        "SELECT id, name, url, our_price_cents, last_price_cents, prev_price_cents,
                last_stock_status, last_checked_at, last_error, active, notes, created_at, updated_at
         FROM competitor_watches WHERE id = ?1",
        [id],
        map_watch,
    )
    .optional()
    .map_err(err)?
    .ok_or_else(|| format!("Concurrent-bewaking #{id} bestaat niet"))
}

pub fn snapshots(conn: &Connection, watch_id: i64, limit: usize) -> Result<Vec<CompetitorSnapshot>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, watch_id, price_cents, stock_status, title_snippet, checked_at
             FROM competitor_snapshots WHERE watch_id = ?1 ORDER BY id DESC LIMIT ?2",
        )
        .map_err(err)?;
    let rows = stmt
        .query_map(params![watch_id, limit.clamp(1, 50) as i64], |r| {
            Ok(CompetitorSnapshot {
                id: r.get(0)?,
                watch_id: r.get(1)?,
                price_cents: r.get(2)?,
                stock_status: r.get(3)?,
                title_snippet: r.get(4)?,
                checked_at: r.get(5)?,
            })
        })
        .map_err(err)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(err)
}

pub fn create(conn: &Connection, paths: &Paths, input: &NewCompetitorWatch) -> Result<CompetitorWatch, String> {
    create_with_mode(conn, paths, input, false)
}

fn create_with_mode(conn: &Connection, paths: &Paths, input: &NewCompetitorWatch, allow_loopback: bool) -> Result<CompetitorWatch, String> {
    let count: i64 = conn.query_row("SELECT COUNT(*) FROM competitor_watches", [], |r| r.get(0)).map_err(err)?;
    if count >= MAX_WATCHES {
        return Err(format!("Maximum van {MAX_WATCHES} concurrent-pagina's bereikt"));
    }
    let name = input.name.trim();
    if name.is_empty() || name.chars().count() > 100 {
        return Err("Vul een naam in (1 tot 100 tekens)".into());
    }
    let url = validate_public_url(&input.url, allow_loopback)?;
    if input.our_price_cents.is_some_and(|c| c < 0) {
        return Err("Eigen prijs kan niet negatief zijn".into());
    }
    let notes: String = input.notes.trim().chars().take(300).collect();
    let ts = now();
    conn.execute(
        "INSERT INTO competitor_watches (name, url, our_price_cents, last_stock_status, last_error, active, notes, created_at, updated_at)
         VALUES (?1, ?2, ?3, '', '', 1, ?4, ?5, ?5)",
        params![name, url, input.our_price_cents, notes, ts],
    )
    .map_err(err)?;
    let id = conn.last_insert_rowid();
    append_log(paths, ACTOR, "Concurrent toegevoegd", &format!("{name} ({url})"))?;
    get(conn, id)
}

pub fn delete(conn: &Connection, paths: &Paths, id: i64) -> Result<(), String> {
    let old = get(conn, id)?;
    conn.execute("DELETE FROM competitor_watches WHERE id = ?1", [id]).map_err(err)?;
    append_log(paths, ACTOR, "Concurrent verwijderd", &old.name)
}

fn parse_decimal_cents(raw: &str) -> Option<Cents> {
    let cleaned = raw.trim().replace(['€', ' ', '\u{00a0}'], "");
    if cleaned.is_empty() {
        return None;
    }
    let (whole, frac) = match cleaned.rfind([',', '.']) {
        Some(i) if (1..=2).contains(&(cleaned.len() - i - 1)) => {
            (cleaned[..i].replace(['.', ','], ""), cleaned[i + 1..].to_string())
        }
        _ => (cleaned.replace(['.', ','], ""), String::new()),
    };
    if whole.is_empty() || !whole.chars().all(|c| c.is_ascii_digit()) || !frac.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let w = whole.parse::<i64>().ok()?;
    let f = format!("{frac:0<2}").parse::<i64>().ok()?;
    let total = w.checked_mul(100)?.checked_add(f)?;
    (total > 0 && total <= 100_000_000).then_some(total)
}

/// Haalt eerlijk een prijs (in centen) en voorraadstatus uit HTML (JSON-LD, meta-tags of €-prijs).
/// Vindt hij niets betrouwbaars, dan `None` (nooit €0,00 verzinnen).
pub fn extract_price_and_stock(html: &str) -> (Option<Cents>, String, String) {
    let title = extract_title(html);
    let lower = html.to_lowercase();

    // 1. Probeer gestructureerde prijs uit meta-tags of JSON-LD
    let mut found_price = None;
    for pat in [
        r#"property="product:price:amount"[^>]*content="([0-9.,]+)""#,
        r#"content="([0-9.,]+)"[^>]*property="product:price:amount""#,
        r#"itemprop="price"[^>]*content="([0-9.,]+)""#,
        r#""price"\s*:\s*"?([0-9]+(?:[.,][0-9]{1,2})?)"?"#,
        r#"€\s*([0-9]{1,5}[.,][0-9]{2})"#,
        r#"&euro;\s*([0-9]{1,5}[.,][0-9]{2})"#,
    ] {
        if let Ok(re) = regex::Regex::new(pat) {
            if let Some(cap) = re.captures(html).and_then(|c| c.get(1)) {
                if let Some(cents) = parse_decimal_cents(cap.as_str()) {
                    found_price = Some(cents);
                    break;
                }
            }
        }
    }

    // 2. Voorraadstatus (alleen als expliciet vermeld)
    let stock = if lower.contains("outofstock")
        || lower.contains("out of stock")
        || lower.contains("uitverkocht")
        || lower.contains("niet op voorraad")
        || lower.contains("tijdelijk uitverkocht")
    {
        "uitverkocht"
    } else if lower.contains("instock")
        || lower.contains("in stock")
        || lower.contains("op voorraad")
        || lower.contains("direct leverbaar")
    {
        "op_voorraad"
    } else {
        "onbekend"
    };

    (found_price, stock.into(), title)
}

fn extract_title(html: &str) -> String {
    if let Ok(re) = regex::Regex::new(r"(?is)<title[^>]*>(.*?)</title>") {
        if let Some(cap) = re.captures(html).and_then(|c| c.get(1)) {
            let clean: String = cap.as_str().split_whitespace().collect::<Vec<_>>().join(" ");
            return clean.chars().take(120).collect();
        }
    }
    String::new()
}

/// Haalt live de pagina van één concurrent op en werkt prijs/historie bij.
pub fn check_now(conn: &Connection, paths: &Paths, id: i64) -> Result<CompetitorWatch, String> {
    check_now_with_mode(conn, paths, id, false)
}

fn check_now_with_mode(conn: &Connection, paths: &Paths, id: i64, allow_loopback: bool) -> Result<CompetitorWatch, String> {
    if emergency_active(paths) {
        return Err("Noodstop actief: concurrent-controle is gepauzeerd".into());
    }
    let watch = get(conn, id)?;
    let url = validate_public_url(&watch.url, allow_loopback)?;
    let ts = now();

    let agent = crate::http::agent(Duration::from_secs(15));
    let fetched = agent
        .get(&url)
        .set("User-Agent", "ARNET-Desktop-Marktradar/1.0")
        .call();

    match fetched {
        Ok(resp) => {
            let mut buf = String::new();
            let mut limited = resp.into_reader().take(MAX_BODY_BYTES);
            let _ = limited.read_to_string(&mut buf);
            let (price_cents, stock_status, title) = extract_price_and_stock(&buf);

            // Alleen prev_price doorschuiven als er echt een nieuwe prijs gevonden is die verschilt of een oude was.
            let prev_price = if price_cents.is_some() && watch.last_price_cents.is_some() && price_cents != watch.last_price_cents {
                watch.last_price_cents
            } else {
                watch.prev_price_cents
            };
            let next_price = price_cents.or(watch.last_price_cents);
            let err_note = if price_cents.is_none() {
                "Pagina gelezen, maar geen duidelijke prijs gevonden".to_string()
            } else {
                String::new()
            };

            conn.execute(
                "INSERT INTO competitor_snapshots (watch_id, price_cents, stock_status, title_snippet, checked_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![id, price_cents, stock_status, title, ts],
            )
            .map_err(err)?;
            conn.execute(
                "UPDATE competitor_watches
                 SET last_price_cents = ?1, prev_price_cents = ?2, last_stock_status = ?3,
                     last_checked_at = ?4, last_error = ?5, updated_at = ?4
                 WHERE id = ?6",
                params![next_price, prev_price, stock_status, ts, err_note, id],
            )
            .map_err(err)?;

            let log_detail = match price_cents {
                Some(c) => format!("{} — {} ({stock_status})", watch.name, euro(c)),
                None => format!("{} — geen prijs herkend ({stock_status})", watch.name),
            };
            append_log(paths, ACTOR, "Concurrent gecontroleerd", &log_detail)?;
            get(conn, id)
        }
        Err(e) => {
            let msg: String = format!("Ophalen mislukt: {e}").chars().take(240).collect();
            conn.execute(
                "UPDATE competitor_watches SET last_checked_at = ?1, last_error = ?2, updated_at = ?1 WHERE id = ?3",
                params![ts, msg, id],
            )
            .map_err(err)?;
            append_log(paths, ACTOR, "Concurrent-controle mislukt", &format!("{}: {msg}", watch.name))?;
            get(conn, id)
        }
    }
}

/// Zet een veilig prijs- of marketing-tegenvoorstel klaar bij Goedkeuringen (wijzigt zelf NOOIT prijzen).
pub fn propose_counter_action(conn: &Connection, paths: &Paths, id: i64, note: &str) -> Result<approvals::Approval, String> {
    if emergency_active(paths) {
        return Err("Noodstop actief: geen voorstel aangemaakt".into());
    }
    let w = get(conn, id)?;
    let price_info = match (w.our_price_cents, w.last_price_cents) {
        (Some(us), Some(them)) => format!("Onze prijs: {} · Concurrent: {} (verschil {})", euro(us), euro(them), euro(us - them)),
        (None, Some(them)) => format!("Concurrentprijs: {}", euro(them)),
        _ => "Nog geen prijs gemeten".into(),
    };
    let title = format!("Prijs-/actievoorstel t.o.v. {}", w.name);
    let detail = format!(
        "Concurrent: {} ({})\n{}\nVoorraad concurrent: {}\nActievoorstel: {}",
        w.name,
        w.url,
        price_info,
        if w.last_stock_status.is_empty() { "onbekend" } else { &w.last_stock_status },
        if note.trim().is_empty() {
            "Beoordeel of we onze prijs, bundel of advertentietekst willen aanpassen. Er is nog niets gewijzigd."
        } else {
            note.trim()
        }
    );
    let t = tasks::create(conn, "marketing", &title, &detail, false)?;
    let ap = approvals::request(
        conn,
        paths,
        Request {
            task_id: t.id,
            agent_id: "marketing",
            kind: ACTIE,
            title: &title,
            detail: &detail,
            amount_cents: None,
            platform: None,
        },
    )?;
    append_log(paths, ACTOR, "Tegenvoorstel klaargezet", &format!("{title} (goedkeuring #{})", ap.id))?;
    Ok(ap)
}

pub fn summary_text(conn: &Connection) -> Result<String, String> {
    let all = list(conn)?;
    if all.is_empty() {
        return Ok("Er worden nog geen concurrent-pagina's gevolgd. Voeg er een toe bij Marketing → Concurrentie-radar.".into());
    }
    let mut lines = vec![format!("Concurrentie- & Prijsbewaker: {} gevolgde pagina('s).", all.len())];
    for w in all.iter().take(10) {
        let them = w.last_price_cents.map(euro).unwrap_or_else(|| "onbekend".into());
        let us = w.our_price_cents.map(euro).unwrap_or_else(|| "-".into());
        let delta = w
            .price_delta_cents
            .map(|d| format!(" (wijziging {}{})", if d >= 0 { "+" } else { "" }, euro(d)))
            .unwrap_or_default();
        lines.push(format!(
            "- {} — concurrent: {them}{delta} | wij: {us} | voorraad: {}",
            w.name,
            if w.last_stock_status.is_empty() { "onbekend" } else { &w.last_stock_status }
        ));
    }
    Ok(lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;

    fn test_paths() -> (tempfile::TempDir, Paths) {
        let dir = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: dir.path().join("cfg"), data_dir: dir.path().join("data") };
        (dir, p)
    }

    #[test]
    fn blocks_private_and_local_urls_for_ssrf_safety() {
        assert!(validate_public_url("http://127.0.0.1:8080/admin", false).is_err());
        assert!(validate_public_url("http://localhost/secret", false).is_err());
        assert!(validate_public_url("http://192.168.1.1/router", false).is_err());
        assert!(validate_public_url("http://169.254.169.254/latest/meta-data", false).is_err());
        assert!(validate_public_url("file:///etc/passwd", false).is_err());
        assert!(validate_public_url("https://voorbeeldshop.nl/product/mat", false).is_ok());
    }

    #[test]
    fn extracts_price_and_stock_and_checks_against_local_mock_server() {
        let (p1, s1, t1) = extract_price_and_stock(
            r#"<html><head><title>Yogamat Pro</title><meta property="product:price:amount" content="34.95"></head><body>Op voorraad</body></html>"#,
        );
        assert_eq!(p1, Some(3_495));
        assert_eq!(s1, "op_voorraad");
        assert_eq!(t1, "Yogamat Pro");

        let (p2, s2, _) = extract_price_and_stock("<html><body>Tijdelijk uitverkocht, prijs op aanvraag</body></html>");
        assert_eq!(p2, None, "geen prijs gevonden = None, nooit 0");
        assert_eq!(s2, "uitverkocht");

        let conn = db::open_in_memory().unwrap();
        let (_d, paths) = test_paths();
        let (url, handle) = crate::ai::tests::serve(vec![
            ("200 OK", r#"<html><title>Concurrent A</title><body>Nu € 29,95 — Op voorraad</body></html>"#.into()),
            ("200 OK", r#"<html><title>Concurrent A</title><body>Actie € 24,95 — Uitverkocht</body></html>"#.into()),
        ]);

        let w = create_with_mode(
            &conn,
            &paths,
            &NewCompetitorWatch {
                name: "Concurrent Yogamat".into(),
                url,
                our_price_cents: Some(3_200),
                notes: "Belangrijkste concurrent".into(),
            },
            true,
        )
        .unwrap();

        let c1 = check_now_with_mode(&conn, &paths, w.id, true).unwrap();
        assert_eq!(c1.last_price_cents, Some(2_995));
        assert_eq!(c1.gap_vs_us_cents, Some(205));
        assert_eq!(c1.last_stock_status, "op_voorraad");

        let c2 = check_now_with_mode(&conn, &paths, w.id, true).unwrap();
        assert_eq!(c2.last_price_cents, Some(2_495));
        assert_eq!(c2.prev_price_cents, Some(2_995));
        assert_eq!(c2.price_delta_cents, Some(-500));
        assert_eq!(c2.last_stock_status, "uitverkocht");
        assert_eq!(snapshots(&conn, w.id, 10).unwrap().len(), 2);

        let ap = propose_counter_action(&conn, &paths, w.id, "Overweeg bundelkorting").unwrap();
        assert_eq!(ap.status, approvals::WACHT);
        let _ = handle.join();
    }
}
