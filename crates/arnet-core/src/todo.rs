//! "Mijn Taken" (B92): een eenvoudige eigen takenlijst van de gebruiker (geen agent-werk).
//! Afvinken, met een dag (vandaag, morgen of een datum). Klaar = blijft nog 7 dagen zichtbaar.

use crate::db::err;
use crate::store::{append_log, now, Paths};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Todo {
    pub id: i64,
    pub title: String,
    /// "2026-11-06" of None (geen dag).
    pub due: Option<String>,
    pub done_at: Option<String>,
    pub created_at: String,
}

fn row(r: &rusqlite::Row) -> rusqlite::Result<Todo> {
    Ok(Todo { id: r.get(0)?, title: r.get(1)?, due: r.get(2)?, done_at: r.get(3)?, created_at: r.get(4)? })
}

/// Open taken (eerst op dag) en wat de laatste 7 dagen klaar is.
pub fn list(conn: &Connection) -> Result<Vec<Todo>, String> {
    let week = (chrono::Utc::now() - chrono::Duration::days(7)).to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
    let mut stmt = conn
        .prepare(
            "SELECT id, title, due, done_at, created_at FROM todos WHERE done_at IS NULL OR done_at >= ?1 \
             ORDER BY done_at IS NOT NULL, COALESCE(due, '9999'), id",
        )
        .map_err(err)?;
    let out = stmt.query_map([week], row).map_err(err)?.collect::<Result<_, _>>().map_err(err);
    out
}

fn valid_due(due: Option<&str>) -> Result<Option<String>, String> {
    match due.map(str::trim).filter(|d| !d.is_empty()) {
        None => Ok(None),
        Some(d) => chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d").map(|_| Some(d.to_string())).map_err(|_| "Kies een geldige dag".to_string()),
    }
}

pub fn add(conn: &Connection, paths: &Paths, title: &str, due: Option<&str>) -> Result<Todo, String> {
    let title = title.trim();
    if title.is_empty() || title.chars().count() > 200 {
        return Err("Een taak is 1 tot 200 tekens".into());
    }
    let open: i64 = conn.query_row("SELECT COUNT(*) FROM todos WHERE done_at IS NULL", [], |r| r.get(0)).map_err(err)?;
    if open >= 500 {
        return Err("Je hebt al 500 open taken; vink er eerst een paar af".into());
    }
    let due = valid_due(due)?;
    conn.execute("INSERT INTO todos (title, due, created_at) VALUES (?1, ?2, ?3)", params![title, due, now()]).map_err(err)?;
    let id = conn.last_insert_rowid();
    append_log(paths, "gebruiker", "Taak toegevoegd", title)?;
    get(conn, id)
}

pub fn get(conn: &Connection, id: i64) -> Result<Todo, String> {
    conn.query_row("SELECT id, title, due, done_at, created_at FROM todos WHERE id = ?1", [id], row).optional().map_err(err)?.ok_or("Onbekende taak".into())
}

/// Afvinken of weer openzetten.
pub fn set_done(conn: &Connection, paths: &Paths, id: i64, done: bool) -> Result<Todo, String> {
    let t = get(conn, id)?;
    conn.execute("UPDATE todos SET done_at = ?2 WHERE id = ?1", params![id, if done { Some(now()) } else { None }]).map_err(err)?;
    append_log(paths, "gebruiker", if done { "Taak afgevinkt" } else { "Taak weer open" }, &t.title)?;
    get(conn, id)
}

pub fn delete(conn: &Connection, paths: &Paths, id: i64) -> Result<(), String> {
    let t = get(conn, id)?;
    conn.execute("DELETE FROM todos WHERE id = ?1", [id]).map_err(err)?;
    append_log(paths, "gebruiker", "Taak verwijderd", &t.title)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_check_and_order_todos() {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        let conn = crate::db::open(&p).unwrap();
        assert!(add(&conn, &p, "  ", None).is_err());
        assert!(add(&conn, &p, "x", Some("morgen")).is_err());
        let later = add(&conn, &p, "Voorraad controleren", Some("2026-11-07")).unwrap();
        let first = add(&conn, &p, "Productlijst uploaden", Some("2026-11-06")).unwrap();
        let none = add(&conn, &p, "Ooit", None).unwrap();
        assert_eq!(list(&conn).unwrap().iter().map(|t| t.id).collect::<Vec<_>>(), vec![first.id, later.id, none.id]);
        set_done(&conn, &p, first.id, true).unwrap();
        let l = list(&conn).unwrap();
        assert_eq!(l.last().unwrap().id, first.id, "klaar onderaan");
        assert!(l.last().unwrap().done_at.is_some());
        set_done(&conn, &p, first.id, false).unwrap();
        delete(&conn, &p, none.id).unwrap();
        assert_eq!(list(&conn).unwrap().len(), 2);
        assert!(crate::store::read_log(&p, 10).unwrap().iter().any(|e| e.action == "Taak afgevinkt"));
    }
}
