//! Taken van agents.

use crate::db::err;
use crate::store::now;
use rusqlite::{params, Connection, Row};
use serde::Serialize;

pub const NIEUW: &str = "nieuw";
pub const BEZIG: &str = "bezig";
pub const WACHT: &str = "wacht_op_goedkeuring";
pub const KLAAR: &str = "klaar";
pub const MISLUKT: &str = "mislukt";
pub const AFGEWEZEN: &str = "afgewezen";
pub const GEBLOKKEERD: &str = "geblokkeerd";

/// Statussen waarin een taak nog niet af is.
pub const OPEN: [&str; 3] = [NIEUW, BEZIG, WACHT];

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Task {
    pub id: i64,
    pub agent_id: String,
    pub agent_name: String,
    pub title: String,
    pub detail: String,
    pub status: String,
    pub demo: bool,
    pub result: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

fn from_row(r: &Row) -> rusqlite::Result<Task> {
    Ok(Task {
        id: r.get("id")?,
        agent_id: r.get("agent_id")?,
        agent_name: r.get("agent_name")?,
        title: r.get("title")?,
        detail: r.get("detail")?,
        status: r.get("status")?,
        demo: r.get("demo")?,
        result: r.get("result")?,
        created_at: r.get("created_at")?,
        updated_at: r.get("updated_at")?,
    })
}

const SELECT: &str = "SELECT t.*, a.name AS agent_name FROM tasks t JOIN agents a ON a.id = t.agent_id";

pub fn create(conn: &Connection, agent_id: &str, title: &str, detail: &str, demo: bool) -> Result<Task, String> {
    let ts = now();
    conn.execute(
        "INSERT INTO tasks (agent_id, title, detail, status, demo, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)",
        params![agent_id, title, detail, NIEUW, demo, ts],
    )
    .map_err(err)?;
    get(conn, conn.last_insert_rowid())
}

pub fn get(conn: &Connection, id: i64) -> Result<Task, String> {
    conn.query_row(&format!("{SELECT} WHERE t.id = ?1"), [id], from_row)
        .map_err(|_| format!("Taak {id} bestaat niet"))
}

pub fn set_status(conn: &Connection, id: i64, status: &str, result: Option<&str>) -> Result<(), String> {
    let n = conn
        .execute(
            "UPDATE tasks SET status = ?1, result = COALESCE(?2, result), updated_at = ?3 WHERE id = ?4",
            params![status, result, now(), id],
        )
        .map_err(err)?;
    if n == 0 {
        return Err(format!("Taak {id} bestaat niet"));
    }
    Ok(())
}

/// Nieuwste eerst.
pub fn list(conn: &Connection, limit: usize) -> Result<Vec<Task>, String> {
    let mut stmt = conn.prepare(&format!("{SELECT} ORDER BY t.id DESC LIMIT ?1")).map_err(err)?;
    let rows = stmt.query_map([limit as i64], from_row).map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

/// Tijdstip van de laatst aangemaakte demotaak (voor het tempo van de demo).
pub fn last_demo_created(conn: &Connection) -> Result<Option<String>, String> {
    conn.query_row("SELECT MAX(created_at) FROM tasks WHERE demo = 1", [], |r| r.get(0)).map_err(err)
}

pub fn demo_count(conn: &Connection) -> Result<i64, String> {
    conn.query_row("SELECT COUNT(*) FROM tasks WHERE demo = 1", [], |r| r.get(0)).map_err(err)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;

    #[test]
    fn create_update_and_list() {
        let conn = open_in_memory().unwrap();
        let t = create(&conn, "marketing", "Campagne analyseren", "", true).unwrap();
        assert_eq!((t.status.as_str(), t.agent_name.as_str()), (NIEUW, "Marketing"));
        set_status(&conn, t.id, KLAAR, Some("Klaar")).unwrap();
        create(&conn, "shopify", "Voorraad checken", "", true).unwrap();
        let all = list(&conn, 10).unwrap();
        assert_eq!(all.len(), 2);
        assert_eq!(all[1].status, KLAAR);
        assert_eq!(all[1].result.as_deref(), Some("Klaar"));
        assert_eq!(demo_count(&conn).unwrap(), 2);
        assert!(set_status(&conn, 999, KLAAR, None).is_err());
    }

    #[test]
    fn unknown_agent_is_rejected() {
        let conn = open_in_memory().unwrap();
        assert!(create(&conn, "bestaat-niet", "x", "", true).is_err());
    }
}
