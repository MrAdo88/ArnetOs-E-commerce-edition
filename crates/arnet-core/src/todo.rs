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

/// B491: gestructureerd overzicht van "Mijn Taken" voor 0-token ARIA-chat en CEO-briefing (alleen lezen).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TodoSummary {
    pub overdue: Vec<Todo>,
    pub due_today: Vec<Todo>,
    pub upcoming: Vec<Todo>,
    pub no_due: Vec<Todo>,
    pub done_recent: usize,
}

impl TodoSummary {
    pub fn open_count(&self) -> usize {
        self.overdue.len() + self.due_today.len() + self.upcoming.len() + self.no_due.len()
    }
}

pub fn summary_on(conn: &Connection, today: chrono::NaiveDate) -> Result<TodoSummary, String> {
    let today_s = today.format("%Y-%m-%d").to_string();
    let mut out = TodoSummary::default();
    for item in list(conn)? {
        if item.done_at.is_some() {
            out.done_recent += 1;
            continue;
        }
        match item.due.as_deref() {
            Some(d) if d < today_s.as_str() => out.overdue.push(item),
            Some(d) if d == today_s.as_str() => out.due_today.push(item),
            Some(_) => out.upcoming.push(item),
            None => out.no_due.push(item),
        }
    }
    Ok(out)
}

pub fn summary_today(conn: &Connection) -> Result<TodoSummary, String> {
    summary_on(conn, chrono::Local::now().date_naive())
}

/// B491: herkent directe vragen naar de eigen takenlijst ("Mijn Taken"), zonder agent-taken,
/// gecombineerde vragen ("facturen en taken"), schrijfopdrachten of uitlegvragen te kapen.
pub fn vraagt_takenlijst(text: &str) -> bool {
    let t: String = text
        .to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() || c.is_whitespace() || c == '-' { c } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let exclude = [
        // Schrijf- en wijzigopdrachten gaan normaal door.
        "voeg ", "toevoegen", "zet op", "zet in", "maak een", "nieuwe taak", "vink", "afvinken",
        "klaar zetten", "verwijder", "wis ", "schrap", "add ", "create ", "delete ", "remove ",
        "check off", "mark ", "complete ",
        // Uitlegvragen.
        "hoe werkt", "wat is een", "uitleg", "how does", "what is a",
        // Agent-werk of gecombineerde vragen niet kapen.
        "factuur", "facturen", "omzet", "offerte", "offertes", "agent", "agents", "team",
        "specialist", "werkstroom", "goedkeuring", "automatisering", "routine", "klantvraag",
        "klantvragen",
    ];
    if exclude.iter().any(|p| t.contains(p)) {
        return false;
    }
    let direct = [
        "mijn takenlijst", "op mijn takenlijst", "takenlijst tonen", "toon mijn takenlijst",
        "wat staat er op mijn takenlijst", "mijn to-do", "mijn todo", "to-do lijst", "todo lijst",
        "to do lijst", "eigen taken", "mijn taken voor vandaag", "mijn taken van vandaag",
        "bij mijn taken", "op mijn taken", "mijn open taken", "welke taken heb ik vandaag",
        "to-do list", "todo list", "my todos", "my to-dos", "my personal tasks",
    ];
    direct.iter().any(|p| t.contains(p)) || matches!(t.as_str(), "takenlijst" | "to-do" | "todo" | "mijn taken")
}

/// B491: leesbaar 0-token overzicht van "Mijn Taken" (alleen lezen; ARNET vinkt nooit zelf taken af).
pub fn summary_text(s: &TodoSummary, en: bool) -> String {
    let open = s.open_count();
    if open == 0 {
        let mut msg = if en {
            "You currently have no open tasks on **My Tasks**.".to_string()
        } else {
            "Je hebt op dit moment geen open taken op **Mijn Taken**.".to_string()
        };
        if s.done_recent > 0 {
            msg.push_str(&if en {
                format!(" ({} completed in the last 7 days.)", s.done_recent)
            } else {
                format!(" ({} afgevinkt in de afgelopen 7 dagen.)", s.done_recent)
            });
        }
        msg.push_str(if en {
            " Open **Home → My Tasks** to add tasks."
        } else {
            " Open **Start → Mijn Taken** om een taak toe te voegen."
        });
        return msg;
    }

    let mut lines = vec![
        if en {
            format!("**My Tasks ({open} open, read-only):**")
        } else {
            format!("**Mijn Taken ({open} open, alleen gelezen):**")
        },
        String::new(),
    ];

    if !s.overdue.is_empty() {
        lines.push(if en {
            format!("**Overdue ({}):**", s.overdue.len())
        } else {
            format!("**Te laat ({}):**", s.overdue.len())
        });
        for item in s.overdue.iter().take(6) {
            let due = item.due.as_deref().unwrap_or("");
            lines.push(format!("- {} ({due})", item.title));
        }
        if s.overdue.len() > 6 {
            lines.push(if en {
                format!("- … +{} more", s.overdue.len() - 6)
            } else {
                format!("- … +{} meer", s.overdue.len() - 6)
            });
        }
        lines.push(String::new());
    }

    if !s.due_today.is_empty() {
        lines.push(if en {
            format!("**Due today ({}):**", s.due_today.len())
        } else {
            format!("**Voor vandaag ({}):**", s.due_today.len())
        });
        for item in s.due_today.iter().take(6) {
            lines.push(format!("- {}", item.title));
        }
        if s.due_today.len() > 6 {
            lines.push(if en {
                format!("- … +{} more", s.due_today.len() - 6)
            } else {
                format!("- … +{} meer", s.due_today.len() - 6)
            });
        }
        lines.push(String::new());
    }

    if !s.upcoming.is_empty() {
        lines.push(if en {
            format!("**Upcoming ({}):**", s.upcoming.len())
        } else {
            format!("**Later gepland ({}):**", s.upcoming.len())
        });
        for item in s.upcoming.iter().take(5) {
            let due = item.due.as_deref().unwrap_or("");
            lines.push(format!("- {} ({due})", item.title));
        }
        if s.upcoming.len() > 5 {
            lines.push(if en {
                format!("- … +{} more", s.upcoming.len() - 5)
            } else {
                format!("- … +{} meer", s.upcoming.len() - 5)
            });
        }
        lines.push(String::new());
    }

    if !s.no_due.is_empty() {
        lines.push(if en {
            format!("**No due date ({}):**", s.no_due.len())
        } else {
            format!("**Zonder datum ({}):**", s.no_due.len())
        });
        for item in s.no_due.iter().take(5) {
            lines.push(format!("- {}", item.title));
        }
        if s.no_due.len() > 5 {
            lines.push(if en {
                format!("- … +{} more", s.no_due.len() - 5)
            } else {
                format!("- … +{} meer", s.no_due.len() - 5)
            });
        }
        lines.push(String::new());
    }

    if s.done_recent > 0 {
        lines.push(if en {
            format!("Recently completed (last 7 days): {}", s.done_recent)
        } else {
            format!("Recent afgevinkt (afgelopen 7 dagen): {}", s.done_recent)
        });
    }
    lines.push(if en {
        "ARNET never checks off your personal tasks automatically. Open **Home → My Tasks** to update them.".into()
    } else {
        "ARNET vinkt nooit zelf je eigen taken af. Open **Start → Mijn Taken** om taken af te vinken of toe te voegen.".into()
    });
    lines.join("\n")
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

    #[test]
    fn b491_chat_vraag_en_takenlijst_overzicht() {
        assert!(vraagt_takenlijst("Wat staat er op mijn takenlijst?"));
        assert!(vraagt_takenlijst("Toon mijn to-do lijst"));
        assert!(vraagt_takenlijst("Welke eigen taken heb ik?"));
        assert!(vraagt_takenlijst("Wat zijn mijn taken voor vandaag?"));
        assert!(vraagt_takenlijst("Show my to-do list"));
        assert!(vraagt_takenlijst("mijn taken"));
        // Strikt uitsluiten: gecombineerde vragen, agent-werk, schrijfopdrachten, uitleg.
        assert!(!vraagt_takenlijst("Hoe staan mijn facturen en taken?"));
        assert!(!vraagt_takenlijst("Welke taken doet mijn team?"));
        assert!(!vraagt_takenlijst("Voeg bellen met leverancier toe aan mijn takenlijst"));
        assert!(!vraagt_takenlijst("Vink mijn taak af"));
        assert!(!vraagt_takenlijst("Hoe werkt een takenlijst?"));

        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        let conn = crate::db::open_in_memory().unwrap();
        let today = chrono::NaiveDate::from_ymd_opt(2026, 12, 13).unwrap();
        let empty = summary_on(&conn, today).unwrap();
        assert!(summary_text(&empty, false).contains("geen open taken"));
        assert!(summary_text(&empty, true).contains("no open tasks"));

        add(&conn, &p, "Leverancier bellen", Some("2026-12-11")).unwrap();
        add(&conn, &p, "Facturen nalopen", Some("2026-12-13")).unwrap();
        add(&conn, &p, "Voorraad tellen", Some("2026-12-15")).unwrap();
        add(&conn, &p, "Ideeën bundelen", None).unwrap();
        let done = add(&conn, &p, "Oude klus", Some("2026-12-12")).unwrap();
        set_done(&conn, &p, done.id, true).unwrap();

        let ov = summary_on(&conn, today).unwrap();
        assert_eq!(ov.overdue.len(), 1);
        assert_eq!(ov.due_today.len(), 1);
        assert_eq!(ov.upcoming.len(), 1);
        assert_eq!(ov.no_due.len(), 1);
        assert_eq!(ov.done_recent, 1);

        let nl = summary_text(&ov, false);
        assert!(nl.contains("Te laat (1)") && nl.contains("Leverancier bellen"), "{nl}");
        assert!(nl.contains("Voor vandaag (1)") && nl.contains("Facturen nalopen"), "{nl}");
        assert!(nl.contains("Later gepland (1)") && nl.contains("Voorraad tellen"), "{nl}");
        assert!(nl.contains("Zonder datum (1)") && nl.contains("Ideeën bundelen"), "{nl}");
        assert!(nl.contains("ARNET vinkt nooit zelf je eigen taken af"), "{nl}");

        let en = summary_text(&ov, true);
        assert!(en.contains("My Tasks (4 open, read-only)") && en.contains("Overdue (1)"), "{en}");
    }
}
