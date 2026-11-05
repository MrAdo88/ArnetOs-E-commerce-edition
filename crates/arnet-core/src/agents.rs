//! Agents, hun limieten en hun prestaties (KPI's).

use crate::approvals;
use crate::db::{err, euro, today, Cents};
use crate::store::{append_log, Paths};
use crate::tasks;
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Kpi {
    pub done: i64,
    pub failed: i64,
    pub rejected: i64,
    pub open: i64,
    /// Aandeel mislukte taken van alle afgeronde taken (0.0–1.0).
    pub failure_rate: f64,
    pub spent_today_cents: Cents,
    /// Voorbeeldtaken uit de demo-modus; die tellen hierboven niet mee (B57).
    pub demo_tasks: i64,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Agent {
    pub id: String,
    pub name: String,
    pub role: String,
    pub phase: i64,
    pub auto_limit_cents: Cents,
    pub hard_limit_cents: Option<Cents>,
    pub kpi: Kpi,
    /// Waarschuwing van de CEO-agent van vandaag, als die er is.
    pub signal: Option<String>,
    /// Persoonlijk team (B87): van welk starttemplate deze agent komt.
    pub template_id: String,
    pub template_version: i64,
    /// Zelf toegevoegd (true) of een meegeleverde agent (false).
    pub personal: bool,
    /// "actief", "gepauzeerd", "gearchiveerd" of "sjabloon" (niet in het team).
    pub status: String,
    pub specialism: String,
    /// Waarvoor de gebruiker deze agent inzet, in gewone taal.
    pub purpose: String,
    pub avatar: String,
    pub color: String,
    /// "nl", "en", "ar" of "" (taal van het gesprek volgen).
    pub language: String,
    /// "zakelijk", "vriendelijk", "kort" of "".
    pub style: String,
    pub profile_version: i64,
}

pub const STATUSES: [&str; 4] = ["actief", "gepauzeerd", "gearchiveerd", "sjabloon"];

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Platform {
    pub platform: String,
    pub label: String,
    pub hard_limit_cents: Option<Cents>,
    pub spent_today_cents: Cents,
}

pub fn kpi(conn: &Connection, agent_id: &str) -> Result<Kpi, String> {
    let count = |statuses: &[&str]| -> Result<i64, String> {
        let marks = vec!["?"; statuses.len()].join(",");
        // Alleen echte taken: voorbeeldtaken uit de demo-modus mogen geen cijfers of waarschuwingen geven.
        let sql = format!("SELECT COUNT(*) FROM tasks WHERE agent_id = ? AND demo = 0 AND status IN ({marks})");
        let mut values: Vec<&dyn rusqlite::ToSql> = vec![&agent_id];
        values.extend(statuses.iter().map(|s| s as &dyn rusqlite::ToSql));
        conn.query_row(&sql, values.as_slice(), |r| r.get(0)).map_err(err)
    };
    let done = count(&[tasks::KLAAR])?;
    let failed = count(&[tasks::MISLUKT])?;
    let rejected = count(&[tasks::AFGEWEZEN, tasks::GEBLOKKEERD])?;
    let open = count(&tasks::OPEN)?;
    let finished = done + failed;
    Ok(Kpi {
        done,
        failed,
        rejected,
        open,
        failure_rate: if finished == 0 { 0.0 } else { failed as f64 / finished as f64 },
        spent_today_cents: approvals::spent_today(conn, Some(agent_id), None)?,
        demo_tasks: conn.query_row("SELECT COUNT(*) FROM tasks WHERE agent_id = ?1 AND demo = 1", [agent_id], |r| r.get(0)).map_err(err)?,
    })
}

/// Eén agent, ook als die gearchiveerd of (nog) geen deel van het team is: oude taken en
/// gesprekken houden zo hun oorspronkelijke agent.
pub fn get(conn: &Connection, id: &str) -> Result<Agent, String> {
    query(conn, "WHERE id = ?1", &[&id])?.into_iter().next().ok_or_else(|| format!("Onbekende agent: {id}"))
}

/// Het team: actieve en gepauzeerde agents (geen gearchiveerde, geen losse templates).
pub fn list(conn: &Connection) -> Result<Vec<Agent>, String> {
    query(conn, "WHERE status IN ('actief', 'gepauzeerd')", &[])
}

/// Alle agents, ook gearchiveerde en templates (voor beheer en geschiedenis).
pub fn list_all(conn: &Connection) -> Result<Vec<Agent>, String> {
    query(conn, "", &[])
}

fn query(conn: &Connection, filter: &str, args: &[&dyn rusqlite::ToSql]) -> Result<Vec<Agent>, String> {
    let sql = format!(
        "SELECT id, name, role, phase, auto_limit_cents, hard_limit_cents, template_id, template_version, personal, status, \
         specialism, purpose, avatar, color, language, style, profile_version FROM agents {filter} ORDER BY phase, personal, name"
    );
    let mut stmt = conn.prepare(&sql).map_err(err)?;
    let base = stmt
        .query_map(args, |r| {
            Ok(Agent {
                id: r.get(0)?,
                name: r.get(1)?,
                role: r.get(2)?,
                phase: r.get(3)?,
                auto_limit_cents: r.get(4)?,
                hard_limit_cents: r.get(5)?,
                template_id: r.get(6)?,
                template_version: r.get(7)?,
                personal: r.get::<_, i64>(8)? != 0,
                status: r.get(9)?,
                specialism: r.get(10)?,
                purpose: r.get(11)?,
                avatar: r.get(12)?,
                color: r.get(13)?,
                language: r.get(14)?,
                style: r.get(15)?,
                profile_version: r.get(16)?,
                kpi: Kpi { done: 0, failed: 0, rejected: 0, open: 0, failure_rate: 0.0, spent_today_cents: 0, demo_tasks: 0 },
                signal: None,
            })
        })
        .map_err(err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(err)?;
    let day = today();
    base.into_iter()
        .map(|mut a| {
            a.signal = conn
                .query_row("SELECT message FROM signals WHERE agent_id = ?1 AND day = ?2", params![a.id, day], |r| r.get(0))
                .optional()
                .map_err(err)?;
            a.kpi = kpi(conn, &a.id)?;
            Ok(a)
        })
        .collect()
}

fn limit_text(limit: Option<Cents>) -> String {
    limit.map(euro).unwrap_or_else(|| "geen".into())
}

/// Stelt de daglimieten van een agent in. De automatische limiet mag nooit boven de harde liggen.
pub fn set_limits(
    conn: &Connection,
    paths: &Paths,
    agent_id: &str,
    auto_limit_cents: Cents,
    hard_limit_cents: Option<Cents>,
) -> Result<Agent, String> {
    if auto_limit_cents < 0 || hard_limit_cents.is_some_and(|h| h < 0) {
        return Err("Limieten kunnen niet negatief zijn".into());
    }
    if let Some(hard) = hard_limit_cents {
        if auto_limit_cents > hard {
            return Err("De automatische limiet mag niet hoger zijn dan de harde limiet".into());
        }
    }
    let old = get(conn, agent_id)?;
    conn.execute(
        "UPDATE agents SET auto_limit_cents = ?1, hard_limit_cents = ?2 WHERE id = ?3",
        params![auto_limit_cents, hard_limit_cents, agent_id],
    )
    .map_err(err)?;
    append_log(
        paths,
        "gebruiker",
        "Limieten gewijzigd",
        &format!(
            "{}: automatisch {} → {}, hard {} → {} (per dag)",
            old.name,
            euro(old.auto_limit_cents),
            euro(auto_limit_cents),
            limit_text(old.hard_limit_cents),
            limit_text(hard_limit_cents)
        ),
    )?;
    get(conn, agent_id)
}

pub fn platforms(conn: &Connection) -> Result<Vec<Platform>, String> {
    let mut stmt = conn
        .prepare("SELECT platform, label, hard_limit_cents FROM platform_limits ORDER BY label")
        .map_err(err)?;
    let rows = stmt
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, Option<Cents>>(2)?)))
        .map_err(err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(err)?;
    rows.into_iter()
        .map(|(platform, label, hard_limit_cents)| {
            Ok(Platform {
                spent_today_cents: approvals::spent_today(conn, None, Some(&platform))?,
                platform,
                label,
                hard_limit_cents,
            })
        })
        .collect()
}

pub fn set_platform_limit(conn: &Connection, paths: &Paths, platform: &str, hard_limit_cents: Option<Cents>) -> Result<(), String> {
    if hard_limit_cents.is_some_and(|h| h < 0) {
        return Err("Limieten kunnen niet negatief zijn".into());
    }
    let label: String = conn
        .query_row("SELECT label FROM platform_limits WHERE platform = ?1", [platform], |r| r.get(0))
        .map_err(|_| format!("Onbekend platform: {platform}"))?;
    conn.execute(
        "UPDATE platform_limits SET hard_limit_cents = ?1 WHERE platform = ?2",
        params![hard_limit_cents, platform],
    )
    .map_err(err)?;
    append_log(paths, "gebruiker", "Platformlimiet gewijzigd", &format!("{label}: hard {} per dag", limit_text(hard_limit_cents)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;

    fn paths() -> (tempfile::TempDir, Paths) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, p)
    }

    #[test]
    fn kpis_count_task_outcomes() {
        let conn = open_in_memory().unwrap();
        for status in [tasks::KLAAR, tasks::KLAAR, tasks::MISLUKT, tasks::BEZIG, tasks::AFGEWEZEN] {
            let t = tasks::create(&conn, "dropshipping", "x", "", false).unwrap();
            tasks::set_status(&conn, t.id, status, None).unwrap();
        }
        // Voorbeeldtaken uit de demo-modus tellen niet mee, maar worden apart geteld.
        for _ in 0..3 {
            let t = tasks::create(&conn, "dropshipping", "demo", "", true).unwrap();
            tasks::set_status(&conn, t.id, tasks::MISLUKT, None).unwrap();
        }
        let k = kpi(&conn, "dropshipping").unwrap();
        assert_eq!((k.done, k.failed, k.open, k.rejected, k.demo_tasks), (2, 1, 1, 1, 3));
        assert!((k.failure_rate - 1.0 / 3.0).abs() < 1e-9);
    }

    #[test]
    fn limits_are_validated_and_logged() {
        let conn = open_in_memory().unwrap();
        let (_d, p) = paths();
        assert!(set_limits(&conn, &p, "marketing", 5_000, Some(1_000)).is_err());
        assert!(set_limits(&conn, &p, "marketing", -1, None).is_err());
        let a = set_limits(&conn, &p, "marketing", 2_000, Some(15_000)).unwrap();
        assert_eq!((a.auto_limit_cents, a.hard_limit_cents), (2_000, Some(15_000)));
        let log = crate::store::read_log(&p, 1).unwrap();
        assert_eq!(log[0].detail, "Marketing: automatisch €0,00 → €20,00, hard €100,00 → €150,00 (per dag)");
        assert!(set_limits(&conn, &p, "onbekend", 0, None).is_err());
    }

    #[test]
    fn platform_limits() {
        let conn = open_in_memory().unwrap();
        let (_d, p) = paths();
        set_platform_limit(&conn, &p, "meta_ads", Some(5_000)).unwrap();
        let meta = platforms(&conn).unwrap().into_iter().find(|x| x.platform == "meta_ads").unwrap();
        assert_eq!(meta.hard_limit_cents, Some(5_000));
        assert!(set_platform_limit(&conn, &p, "onbekend", None).is_err());
    }
}
