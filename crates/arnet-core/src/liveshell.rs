//! Live Shell (B159): wat ARNET OS op dit moment doet, als regels tekst in het neurale web.
//!
//! Alleen-lezen: de gebruiker kijkt mee, er valt niets te klikken of uit te voeren. Elke regel komt
//! uit iets wat ARNET al echt vastlegt, nooit uit een animatie of een gok:
//! - het actielogboek (wie/wat/wanneer, `store::append_log`);
//! - de stappen van agents (`work_steps`: gereedschap, controles, fouten);
//! - de stand van werkstromen (`work_items`, laatste stand met het tijdstip ervan);
//! - goedkeuringen (aangevraagd en beslist).
//!
//! Alles staat al in de database of het logbestand, dus de geschiedenis blijft na verversen of
//! herstarten gewoon zichtbaar. Vóór het tonen wordt elke regel schoongemaakt: geheimen en
//! persoonsgegevens afgeschermd (`gevoelig::afschermen`), stuurtekens en terminal-escapes eruit,
//! en ingekort. Het aantal regels is begrensd ([`MAX_LINES`]).

use crate::gevoelig;
use crate::store::{read_log, Paths};
use rusqlite::{params, Connection};
use serde::Serialize;

/// Nooit meer regels dan dit in één antwoord (begrensd geheugen in de app).
pub const MAX_LINES: usize = 300;
/// Een regel is nooit langer dan dit (in tekens).
pub const MAX_CHARS: usize = 180;

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct ShellLine {
    /// Vaste sleutel per gebeurtenis (bron + id), zodat de app regels niet dubbel toont.
    pub key: String,
    /// UTC-tijdstip zoals in de database (`store::now()`).
    pub at: String,
    /// De regel zelf: al afgeschermd en schoongemaakt.
    pub text: String,
}

fn err(e: rusqlite::Error) -> String {
    e.to_string()
}

/// Stuurtekens en ANSI/terminal-escapes weg, witruimte tot één spatie, en ingekort.
pub fn clean(text: &str) -> String {
    let mut out = String::with_capacity(text.len().min(MAX_CHARS * 4));
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' || c == '\u{9b}' {
            // ESC [ ... letter (CSI), ESC ] ... BEL/ST (OSC), of ESC + één teken.
            match chars.peek() {
                Some('[') => {
                    chars.next();
                    for n in chars.by_ref() {
                        if ('@'..='~').contains(&n) {
                            break;
                        }
                    }
                }
                Some(']') => {
                    chars.next();
                    while let Some(n) = chars.next() {
                        if n == '\u{7}' || n == '\u{9c}' {
                            break;
                        }
                        if n == '\u{1b}' {
                            chars.next();
                            break;
                        }
                    }
                }
                _ => {
                    chars.next();
                }
            }
            continue;
        }
        if c.is_whitespace() {
            if !out.ends_with(' ') && !out.is_empty() {
                out.push(' ');
            }
            continue;
        }
        // Overige stuurtekens en tekens die de leesrichting omdraaien (bidi-trucs) weglaten.
        if c.is_control() || matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{feff}') {
            continue;
        }
        out.push(c);
    }
    let out = out.trim_end();
    if out.chars().count() > MAX_CHARS {
        let cut: String = out.chars().take(MAX_CHARS - 1).collect();
        format!("{}…", cut.trim_end())
    } else {
        out.to_string()
    }
}

/// Eerst afschermen (op de volledige tekst, zodat een sleutel niet half blijft staan), dan schoonmaken.
fn line(key: String, at: String, text: &str, sleutels: &[String]) -> ShellLine {
    ShellLine { key, at, text: clean(&gevoelig::afschermen(text, sleutels)) }
}

fn state_text(state: &str) -> &'static str {
    match state {
        "QUEUED" => "in de wachtrij",
        "RUNNING" => "bezig",
        "BLOCKED" => "geblokkeerd",
        "VERIFYING" => "wordt gecontroleerd",
        "FAILED" => "mislukt",
        "COMPLETED" => "klaar",
        "APPROVAL_REQUIRED" => "wacht op jouw akkoord",
        "CANCELLED" => "geannuleerd",
        _ => "onbekende stand",
    }
}

fn first_line(s: &str) -> &str {
    s.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("")
}

/// De laatste `limit` regels (max. [`MAX_LINES`]), oudste eerst. `sleutels` = echte sleutelwaarden
/// uit de keyring (`gevoelig::sleutels()`), zodat ook die nooit zichtbaar worden.
pub fn feed(conn: &Connection, paths: &Paths, limit: usize, sleutels: &[String]) -> Result<Vec<ShellLine>, String> {
    let limit = limit.clamp(1, MAX_LINES);
    let n = limit as i64;
    let mut lines: Vec<ShellLine> = Vec::new();

    // 1. Actielogboek. Regels hebben geen eigen id: tijdstip + volgnummer binnen dezelfde seconde.
    //    Het logboek wordt alleen aangevuld, dus die sleutel blijft gelijk.
    let mut log = read_log(paths, limit)?;
    log.reverse(); // oudste eerst
    let mut seen: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for e in log {
        let nr = seen.entry(e.time.clone()).and_modify(|x| *x += 1).or_insert(0);
        let detail = first_line(&e.detail);
        let text = if detail.is_empty() { format!("{}: {}", e.actor, e.action) } else { format!("{}: {} — {}", e.actor, e.action, detail) };
        lines.push(line(format!("log:{}:{nr}", e.time), e.time, &text, sleutels));
    }

    // 2. Stappen van agents.
    let mut stmt = conn
        .prepare(
            "SELECT s.id, s.at, s.kind, s.tool, s.output, s.ok, w.id, a.name
             FROM work_steps s JOIN work_items w ON w.id = s.item_id JOIN agents a ON a.id = w.agent_id
             ORDER BY s.id DESC LIMIT ?1",
        )
        .map_err(err)?;
    let rows = stmt
        .query_map(params![n], |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, Option<String>>(3)?, r.get::<_, String>(4)?, r.get::<_, bool>(5)?, r.get::<_, i64>(6)?, r.get::<_, String>(7)?))
        })
        .map_err(err)?;
    for row in rows {
        let (id, at, kind, tool, output, ok, item, agent) = row.map_err(err)?;
        let what = match &tool {
            Some(t) if !t.is_empty() => format!("{kind} {t}"),
            _ => kind,
        };
        let mark = if ok { "" } else { " ✕" };
        let out = first_line(&output);
        let text = if out.is_empty() { format!("#{item} {agent}: {what}{mark}") } else { format!("#{item} {agent}: {what}{mark} → {out}") };
        lines.push(line(format!("step:{id}"), at, &text, sleutels));
    }

    // 3. Stand van werkstromen (alleen hoofdwerk; de laatste stand met het tijdstip ervan).
    let mut stmt = conn
        .prepare(
            "SELECT w.id, w.updated_at, w.state, w.title, a.name FROM work_items w JOIN agents a ON a.id = w.agent_id
             WHERE w.parent_id IS NULL ORDER BY w.updated_at DESC, w.id DESC LIMIT ?1",
        )
        .map_err(err)?;
    let rows = stmt
        .query_map(params![n], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?, r.get::<_, String>(4)?)))
        .map_err(err)?;
    for row in rows {
        let (id, at, state, title, agent) = row.map_err(err)?;
        let text = format!("Werk #{id} {agent}: {} — {title}", state_text(&state));
        lines.push(line(format!("work:{id}:{state}:{at}"), at, &text, sleutels));
    }

    // 4. Goedkeuringen: aangevraagd, en (als dat al zo is) beslist.
    let mut stmt = conn
        .prepare(
            "SELECT p.id, p.created_at, p.decided_at, p.status, p.title, a.name FROM approvals p JOIN agents a ON a.id = p.agent_id
             ORDER BY p.id DESC LIMIT ?1",
        )
        .map_err(err)?;
    let rows = stmt
        .query_map(params![n], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, Option<String>>(2)?, r.get::<_, String>(3)?, r.get::<_, String>(4)?, r.get::<_, String>(5)?)))
        .map_err(err)?;
    for row in rows {
        let (id, created, decided, status, title, agent) = row.map_err(err)?;
        lines.push(line(format!("appr:{id}:new"), created, &format!("Akkoord gevraagd door {agent}: {title}"), sleutels));
        if let Some(at) = decided {
            lines.push(line(format!("appr:{id}:{status}"), at, &format!("Akkoord {status}: {title}"), sleutels));
        }
    }

    // 5. Winkelacties (B222): klaargezet → routine of wacht op jou → uitvoeren → gecontroleerd/onzeker/mislukt.
    //    Alleen wat er echt gebeurde: de stand komt uit de actie zelf, met het tijdstip van die stand.
    let mut stmt = conn
        .prepare(
            "SELECT b.op_key, b.created_at, b.routine, a.title, a.status, a.updated_at
             FROM business_ops b JOIN app_actions a ON a.id = b.action_id ORDER BY b.created_at DESC LIMIT ?1",
        )
        .map_err(err)?;
    let rows = stmt
        .query_map(params![n], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, bool>(2)?, r.get::<_, String>(3)?, r.get::<_, String>(4)?, r.get::<_, String>(5)?)))
        .map_err(err)?;
    for row in rows {
        let (key, created, routine, title, status, updated) = row.map_err(err)?;
        let start = if routine { "KLAARGEZET → ROUTINE (binnen jouw regels)" } else { "KLAARGEZET → WACHT OP JOU" };
        lines.push(line(format!("biz:{key}:new"), created, &format!("Winkel: {title} — {start}"), sleutels));
        let next = match status.as_str() {
            "bezig" => Some("UITVOEREN"),
            "gedaan" => Some("UITGEVOERD → GECONTROLEERD ✓"),
            "onzeker" => Some("ONZEKER: kijk in de winkel"),
            "mislukt" => Some("MISLUKT ✕"),
            "afgewezen" => Some("AFGEWEZEN"),
            _ => None,
        };
        if let Some(n) = next {
            lines.push(line(format!("biz:{key}:{status}"), updated, &format!("Winkel: {title} — {n}"), sleutels));
        }
    }

    // Oudste eerst; bij gelijke tijd de vaste volgorde van de sleutel. Daarna alleen de laatste `limit`.
    lines.sort_by(|a, b| a.at.cmp(&b.at).then_with(|| a.key.cmp(&b.key)));
    if lines.len() > limit {
        lines.drain(..lines.len() - limit);
    }
    Ok(lines)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;
    use crate::store::append_log;

    fn setup() -> (tempfile::TempDir, Paths, Connection) {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths { config_dir: dir.path().join("config"), data_dir: dir.path().join("data") };
        let conn = db::open_in_memory().unwrap();
        (dir, paths, conn)
    }

    fn agent(conn: &Connection) -> (String, String) {
        conn.query_row("SELECT id, name FROM agents ORDER BY id LIMIT 1", [], |r| Ok((r.get(0)?, r.get(1)?))).unwrap()
    }

    fn work(conn: &Connection, agent_id: &str, state: &str, at: &str) -> i64 {
        conn.execute(
            "INSERT INTO work_items (agent_id, title, description, state, created_by, created_at, updated_at) VALUES (?1, 'Feed repareren', '', ?2, 'gebruiker', ?3, ?3)",
            params![agent_id, state, at],
        )
        .unwrap();
        conn.last_insert_rowid()
    }

    #[test]
    fn winkelacties_met_hun_echte_stappen() {
        let (_d, paths, conn) = setup();
        crate::bedrijfsacties::tests::grant(&conn, &paths, "shopify", 3);
        crate::bedrijfsacties::tests::enable(&conn, &paths, "shopify", crate::bedrijfsacties::PRIJS);
        let ch = crate::bedrijfsacties::Change::Price { old: Some(1000), new: 1050 };
        let a = crate::bedrijfsacties::propose(&conn, &paths, "shopify", crate::bedrijfsacties::PRIJS, "shopify", "prijs", "Prijs Hoes", "", &serde_json::json!({}), ch, "k1").unwrap();
        let b = crate::bedrijfsacties::propose(&conn, &paths, "shopify", crate::bedrijfsacties::VOORRAAD, "shopify", "voorraad", "Voorraad Hoes", "", &serde_json::json!({}), crate::bedrijfsacties::Change::Stock { old: 3, new: 4 }, "k2").unwrap();
        conn.execute("UPDATE app_actions SET status = 'gedaan', updated_at = '2099-01-01T00:00:00Z' WHERE id = ?1", [a.action.id]).unwrap();
        let text: Vec<String> = feed(&conn, &paths, 300, &[]).unwrap().into_iter().map(|l| l.text).filter(|t| t.starts_with("Winkel:")).collect();
        assert!(text.contains(&"Winkel: Prijs Hoes — KLAARGEZET → ROUTINE (binnen jouw regels)".to_string()), "{text:?}");
        assert!(text.contains(&"Winkel: Prijs Hoes — UITGEVOERD → GECONTROLEERD ✓".to_string()));
        assert!(text.contains(&"Winkel: Voorraad Hoes — KLAARGEZET → WACHT OP JOU".to_string()));
        assert_eq!(text.iter().filter(|t| t.contains("Voorraad Hoes")).count(), 1, "wachtend: geen verzonnen vervolgstap");
        assert!(b.waits_because.is_some());
    }

    #[test]
    fn leeg_is_leeg_geen_verzonnen_regels() {
        let (_d, paths, conn) = setup();
        assert!(feed(&conn, &paths, 50, &[]).unwrap().is_empty());
    }

    #[test]
    fn echte_bronnen_samen_op_tijd_en_begrensd() {
        let (_d, paths, conn) = setup();
        let (aid, name) = agent(&conn);
        let item = work(&conn, &aid, "RUNNING", "2020-01-01T10:00:05Z");
        conn.execute(
            "INSERT INTO work_steps (item_id, at, kind, tool, input, output, ok) VALUES (?1, '2020-01-01T10:00:07Z', 'gereedschap', 'run_checks', NULL, 'cargo test\n24 passed', 1)",
            params![item],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO work_steps (item_id, at, kind, tool, input, output, ok) VALUES (?1, '2020-01-01T10:00:09Z', 'fout', NULL, NULL, 'build mislukt', 0)",
            params![item],
        )
        .unwrap();
        append_log(&paths, "gebruiker", "Werkstroom gestart", "#1 test").unwrap();

        let lines = feed(&conn, &paths, 50, &[]).unwrap();
        assert_eq!(lines.len(), 4);
        // Oudste eerst (het logboek is van nu, dus het laatst).
        assert_eq!(lines[0].text, format!("Werk #{item} {name}: bezig — Feed repareren"));
        assert_eq!(lines[1].text, format!("#{item} {name}: gereedschap run_checks → cargo test"));
        assert_eq!(lines[2].text, format!("#{item} {name}: fout ✕ → build mislukt"));
        assert!(lines[3].text.starts_with("gebruiker: Werkstroom gestart — #1 test"));

        // Begrensd: alleen de laatste regels.
        let two = feed(&conn, &paths, 2, &[]).unwrap();
        assert_eq!(two.len(), 2);
        assert_eq!(two[1].key, lines[3].key);
        // Sleutels zijn vast: twee keer lezen geeft dezelfde regels.
        assert_eq!(feed(&conn, &paths, 50, &[]).unwrap(), lines);
    }

    #[test]
    fn geheimen_en_persoonsgegevens_worden_afgeschermd() {
        let (_d, paths, conn) = setup();
        append_log(&paths, "agent", "Sleutel gebruikt", "token: abcdefgh12345678 en sk-abcdefghijklmnopqrstuvwxyz klant@winkel.nl").unwrap();
        append_log(&paths, "agent", "Eigen sleutel", "waarde mijnGeheim123456 gelezen").unwrap();
        let lines = feed(&conn, &paths, 50, &["mijnGeheim123456".to_string()]).unwrap();
        let all: String = lines.iter().map(|l| l.text.clone()).collect::<Vec<_>>().join("\n");
        assert!(!all.contains("abcdefgh12345678"), "{all}");
        assert!(!all.contains("sk-abcdefghijklmnopqrstuvwxyz"), "{all}");
        assert!(!all.contains("klant@winkel.nl"), "{all}");
        assert!(!all.contains("mijnGeheim123456"), "{all}");
        assert!(all.contains("••••"), "{all}");
    }

    #[test]
    fn terminal_escapes_en_stuurtekens_worden_verwijderd() {
        assert_eq!(clean("\u{1b}[31mrood\u{1b}[0m tekst"), "rood tekst");
        assert_eq!(clean("titel\u{1b}]0;nep venster\u{7} na"), "titel na");
        assert_eq!(clean("a\u{8}\u{8}b\r\nc\td"), "ab c d");
        assert_eq!(clean("links\u{202e}rechts"), "linksrechts");
        let lang = "x".repeat(500);
        let c = clean(&lang);
        assert_eq!(c.chars().count(), MAX_CHARS);
        assert!(c.ends_with('…'));
    }

    #[test]
    fn goedkeuring_aangevraagd_en_beslist() {
        let (_d, paths, conn) = setup();
        let (aid, name) = agent(&conn);
        conn.execute_batch("PRAGMA foreign_keys = OFF").unwrap();
        conn.execute(
            "INSERT INTO approvals (task_id, agent_id, kind, title, detail, status, day, created_at, decided_at) VALUES (1, ?1, 'actie', 'Bericht plaatsen', '', 'goedgekeurd', '2026-11-18', '2026-11-18T09:00:00Z', '2026-11-18T09:05:00Z')",
            params![aid],
        )
        .unwrap();
        let lines = feed(&conn, &paths, 50, &[]).unwrap();
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].text, format!("Akkoord gevraagd door {name}: Bericht plaatsen"));
        assert_eq!(lines[1].text, "Akkoord goedgekeurd: Bericht plaatsen");
    }
}
