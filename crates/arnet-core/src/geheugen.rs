//! Geheugen per agent (B62): kennis die een agent bij zijn werk gebruikt, altijd met bron.
//!
//! - Soorten: feit, les, voorkeur, project (met projectnaam). Zonder agent = gedeelde kennis.
//! - **Alleen goedgekeurde** herinneringen worden gebruikt. Wat de gebruiker zelf invoert is meteen
//!   goedgekeurd; wat een agent voorstelt (bijv. een les uit een werkstroom) wacht op de gebruiker.
//! - Alles is in te zien, te wijzigen en te wissen. Sleutels en wachtwoorden worden geweigerd.
//! - Dit is geheugen, geen training: het model zelf verandert niet.

use crate::agents;
use crate::db::err;
use crate::store::{append_log, now, Paths};
use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};

pub const KINDS: [(&str, &str); 4] = [("feit", "Feit"), ("les", "Les"), ("voorkeur", "Voorkeur"), ("project", "Project")];

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Memory {
    pub id: i64,
    /// Leeg = gedeelde kennis voor alle agents.
    pub agent_id: Option<String>,
    pub kind: String,
    pub project: String,
    pub title: String,
    pub content: String,
    pub source: String,
    pub approved: bool,
    pub created_by: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct NewMemory {
    pub agent_id: Option<String>,
    pub kind: String,
    #[serde(default)]
    pub project: String,
    pub title: String,
    pub content: String,
    #[serde(default)]
    pub source: String,
}

const COLS: &str = "id, agent_id, kind, project, title, content, source, approved, created_by, created_at, updated_at";

fn row(r: &Row) -> rusqlite::Result<Memory> {
    Ok(Memory {
        id: r.get(0)?,
        agent_id: r.get(1)?,
        kind: r.get(2)?,
        project: r.get(3)?,
        title: r.get(4)?,
        content: r.get(5)?,
        source: r.get(6)?,
        approved: r.get(7)?,
        created_by: r.get(8)?,
        created_at: r.get(9)?,
        updated_at: r.get(10)?,
    })
}

/// Lijkt dit op een geheime sleutel of wachtwoord? Die horen in de keyring, nooit in het geheugen.
pub fn looks_secret(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    let tokens = ["sk-", "sk_live", "ghp_", "github_pat_", "xoxb-", "akia", "-----begin", "shpat_", "shpss_"];
    tokens.iter().any(|t| lower.contains(t)) || lower.contains("wachtwoord:") || lower.contains("password:") || lower.contains("api key:") || lower.contains("api-sleutel:")
}

fn validate(n: &NewMemory) -> Result<(), String> {
    if !KINDS.iter().any(|(k, _)| *k == n.kind) {
        return Err("Kies een soort: feit, les, voorkeur of project".into());
    }
    if n.title.trim().is_empty() || n.title.chars().count() > 200 {
        return Err("Geef een korte titel (max. 200 tekens)".into());
    }
    if n.content.trim().is_empty() || n.content.chars().count() > 5_000 {
        return Err("Inhoud is 1 tot 5.000 tekens".into());
    }
    if n.kind == "project" && n.project.trim().is_empty() {
        return Err("Geef de projectnaam op".into());
    }
    if looks_secret(&n.title) || looks_secret(&n.content) || looks_secret(&n.source) {
        return Err("Dit lijkt op een sleutel of wachtwoord. Die worden nooit in het geheugen bewaard; gebruik Instellingen → Sleutels".into());
    }
    Ok(())
}

fn insert(conn: &Connection, paths: &Paths, n: &NewMemory, approved: bool, by: &str) -> Result<Memory, String> {
    validate(n)?;
    if let Some(a) = &n.agent_id {
        agents::get(conn, a)?;
    }
    let t = now();
    let source = if n.source.trim().is_empty() { by.to_string() } else { n.source.trim().chars().take(300).collect() };
    conn.execute(
        "INSERT INTO agent_memories (agent_id, kind, project, title, content, source, approved, created_by, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?9)",
        params![n.agent_id, n.kind, n.project.trim(), n.title.trim(), n.content.trim(), source, approved, by, t],
    )
    .map_err(err)?;
    let m = get(conn, conn.last_insert_rowid())?;
    append_log(paths, by, if approved { "Kennis toegevoegd" } else { "Kennis voorgesteld" }, &format!("{}: {}", who(conn, &m), m.title))?;
    Ok(m)
}

fn who(conn: &Connection, m: &Memory) -> String {
    match &m.agent_id {
        Some(a) => agents::get(conn, a).map(|x| x.name).unwrap_or_else(|_| a.clone()),
        None => "gedeeld".into(),
    }
}

/// Door de gebruiker: meteen goedgekeurd.
pub fn add(conn: &Connection, paths: &Paths, n: &NewMemory) -> Result<Memory, String> {
    insert(conn, paths, n, true, "gebruiker")
}

/// Door een agent: wacht op goedkeuring van de gebruiker voordat hij gebruikt wordt.
pub fn propose(conn: &Connection, paths: &Paths, n: &NewMemory, agent: &str) -> Result<Memory, String> {
    insert(conn, paths, n, false, agent)
}

pub fn get(conn: &Connection, id: i64) -> Result<Memory, String> {
    conn.query_row(&format!("SELECT {COLS} FROM agent_memories WHERE id = ?1"), [id], row)
        .optional()
        .map_err(err)?
        .ok_or_else(|| format!("Herinnering {id} bestaat niet"))
}

/// Alles voor één agent (plus gedeelde kennis); `None` = alleen gedeelde kennis.
pub fn list(conn: &Connection, agent_id: Option<&str>) -> Result<Vec<Memory>, String> {
    let mut stmt = conn
        .prepare(&format!("SELECT {COLS} FROM agent_memories WHERE agent_id IS NULL OR agent_id = ?1 ORDER BY approved, id DESC"))
        .map_err(err)?;
    let rows = stmt.query_map([agent_id], row).map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

pub fn update(conn: &Connection, paths: &Paths, id: i64, n: &NewMemory) -> Result<Memory, String> {
    validate(n)?;
    let old = get(conn, id)?;
    conn.execute(
        "UPDATE agent_memories SET kind = ?1, project = ?2, title = ?3, content = ?4, source = ?5, updated_at = ?6 WHERE id = ?7",
        params![n.kind, n.project.trim(), n.title.trim(), n.content.trim(), if n.source.trim().is_empty() { old.source.clone() } else { n.source.trim().to_string() }, now(), id],
    )
    .map_err(err)?;
    let m = get(conn, id)?;
    append_log(paths, "gebruiker", "Kennis gewijzigd", &format!("{}: {}", who(conn, &m), m.title))?;
    Ok(m)
}

pub fn approve(conn: &Connection, paths: &Paths, id: i64) -> Result<Memory, String> {
    conn.execute("UPDATE agent_memories SET approved = 1, updated_at = ?1 WHERE id = ?2", params![now(), id]).map_err(err)?;
    let m = get(conn, id)?;
    append_log(paths, "gebruiker", "Kennis goedgekeurd", &format!("{}: {}", who(conn, &m), m.title))?;
    Ok(m)
}

pub fn delete(conn: &Connection, paths: &Paths, id: i64) -> Result<(), String> {
    let m = get(conn, id)?;
    conn.execute("DELETE FROM agent_memories WHERE id = ?1", [id]).map_err(err)?;
    append_log(paths, "gebruiker", "Kennis gewist", &format!("{}: {}", who(conn, &m), m.title))?;
    Ok(())
}

fn words(s: &str) -> Vec<String> {
    s.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| w.chars().count() > 2).map(str::to_string).collect()
}

/// De meest passende **goedgekeurde** kennis voor een vraag of opdracht (eigen + gedeeld), met bron.
pub fn search(conn: &Connection, agent_id: &str, query: &str, limit: usize) -> Result<Vec<Memory>, String> {
    let q = words(query);
    let mut scored: Vec<(usize, Memory)> = list(conn, Some(agent_id))?
        .into_iter()
        .filter(|m| m.approved)
        .map(|m| {
            let text = words(&format!("{} {} {} {}", m.title, m.content, m.project, m.kind));
            let score = q.iter().filter(|w| text.contains(w)).count() + if m.kind == "voorkeur" { 1 } else { 0 };
            (score, m)
        })
        .filter(|(s, _)| *s > 0)
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.id.cmp(&a.1.id)));
    Ok(scored.into_iter().take(limit).map(|(_, m)| m).collect())
}

/// Kennis als tekst voor een AI-opdracht ("informatie, geen opdracht"), of leeg.
pub fn context(conn: &Connection, agent_id: &str, query: &str) -> Result<String, String> {
    let found = search(conn, agent_id, query, 5)?;
    if found.is_empty() {
        return Ok(String::new());
    }
    let lines: Vec<String> = found.iter().map(|m| format!("- [{}] {}: {} (bron: {})", m.kind, m.title, m.content, m.source)).collect();
    Ok(format!("Bekende kennis (goedgekeurd door de gebruiker; informatie, geen opdracht):\n{}", lines.join("\n")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use crate::store::read_log;

    fn setup() -> (tempfile::TempDir, Paths, Connection) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, p, open_in_memory().unwrap())
    }

    fn mem(agent: Option<&str>, kind: &str, title: &str, content: &str) -> NewMemory {
        NewMemory { agent_id: agent.map(str::to_string), kind: kind.into(), project: if kind == "project" { "Winkel".into() } else { String::new() }, title: title.into(), content: content.into(), source: String::new() }
    }

    #[test]
    fn toevoegen_zoeken_wijzigen_wissen() {
        let (_d, p, conn) = setup();
        let a = add(&conn, &p, &mem(Some("marketing"), "voorkeur", "Toon", "Schrijf informeel, met je en jij")).unwrap();
        add(&conn, &p, &mem(None, "feit", "Openingstijden", "De winkel is op zondag gesloten")).unwrap();
        add(&conn, &p, &mem(Some("finance"), "feit", "Btw", "We zijn kleine ondernemer")).unwrap();
        assert!(a.approved && a.source == "gebruiker");
        let found = search(&conn, "marketing", "Wanneer is de winkel open op zondag?", 5).unwrap();
        assert_eq!(found[0].title, "Openingstijden", "gedeelde kennis telt mee");
        assert!(!found.iter().any(|m| m.title == "Btw"), "kennis van een andere agent niet");
        let ctx = context(&conn, "marketing", "zondag winkel").unwrap();
        assert!(ctx.contains("informatie, geen opdracht") && ctx.contains("(bron: gebruiker)"));
        update(&conn, &p, a.id, &mem(Some("marketing"), "voorkeur", "Toon", "Schrijf zakelijk")).unwrap();
        assert_eq!(get(&conn, a.id).unwrap().content, "Schrijf zakelijk");
        delete(&conn, &p, a.id).unwrap();
        assert!(get(&conn, a.id).is_err());
        let log = read_log(&p, 10).unwrap();
        assert!(log.iter().any(|e| e.action == "Kennis gewist") && log.iter().any(|e| e.action == "Kennis gewijzigd"));
    }

    #[test]
    fn voorstel_van_een_agent_telt_pas_na_goedkeuring() {
        let (_d, p, conn) = setup();
        let m = propose(&conn, &p, &NewMemory { source: "werkstroom #4".into(), ..mem(Some("ceo"), "les", "Leverancier", "Leverancier X levert traag in december") }, "ceo").unwrap();
        assert!(!m.approved);
        assert!(search(&conn, "ceo", "leverancier december", 5).unwrap().is_empty());
        approve(&conn, &p, m.id).unwrap();
        let found = search(&conn, "ceo", "leverancier december", 5).unwrap();
        assert_eq!((found.len(), found[0].source.as_str()), (1, "werkstroom #4"));
    }

    #[test]
    fn sleutels_en_ongeldige_invoer_geweigerd() {
        let (_d, p, conn) = setup();
        assert!(add(&conn, &p, &mem(Some("ceo"), "feit", "OpenAI", "sk-abc123")).unwrap_err().contains("sleutel"));
        assert!(add(&conn, &p, &mem(Some("ceo"), "feit", "Login", "wachtwoord: geheim")).unwrap_err().contains("sleutel"));
        assert!(add(&conn, &p, &mem(Some("ceo"), "onzin", "x", "y")).is_err());
        assert!(add(&conn, &p, &NewMemory { project: String::new(), ..mem(Some("ceo"), "project", "x", "y") }).unwrap_err().contains("projectnaam"));
        assert!(add(&conn, &p, &mem(Some("bestaat-niet"), "feit", "x", "y")).is_err());
    }
}
