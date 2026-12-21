//! Goedkeuringen en uitgavenlimieten — de veiligheidsregels van ARNET OS.
//!
//! - Elke actie met geld vraagt goedkeuring van de gebruiker, tenzij een uitgave binnen
//!   de automatische daglimiet van die agent valt.
//! - Harde daglimieten per agent en per platform worden NOOIT overschreden, ook niet
//!   met goedkeuring: bij goedkeuren wordt opnieuw gecontroleerd.
//! - Bij een actieve noodstop mogen agents niets aanvragen.
//! - Alles wordt vastgelegd in het actielogboek.

use crate::agents::{self, Agent};
use crate::db::{err, euro, today, Cents};
use crate::store::{append_log, emergency_active, now, Paths};
use crate::tasks;
use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::Serialize;

pub const WACHT: &str = "wacht";
pub const GOEDGEKEURD: &str = "goedgekeurd";
pub const AUTOMATISCH: &str = "automatisch";
pub const AFGEWEZEN: &str = "afgewezen";
pub const GEBLOKKEERD: &str = "geblokkeerd";

/// Uitgave: kost geld (limieten gelden). Actie: raakt geld, maar is geen uitgave
/// (facturen versturen, prijzen wijzigen) — vraagt altijd goedkeuring.
pub const UITGAVE: &str = "uitgave";
pub const ACTIE: &str = "actie";

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Approval {
    pub id: i64,
    pub task_id: i64,
    pub agent_id: String,
    pub agent_name: String,
    pub kind: String,
    pub title: String,
    pub detail: String,
    pub amount_cents: Option<Cents>,
    pub platform: Option<String>,
    pub platform_label: Option<String>,
    pub status: String,
    pub reason: Option<String>,
    pub created_at: String,
    pub decided_at: Option<String>,
    pub decided_by: Option<String>,
    pub executed_at: Option<String>,
    /// Waarom de gebruiker afwees (vaste code uit `afwijsredenen::REDENEN`); leeg = geen reden gekozen of niet afgewezen.
    pub reject_reason: Option<String>,
    /// Korte eigen toelichting bij "Anders…" (max. 120 tekens, nooit een sleutel of wachtwoord).
    pub reject_note: Option<String>,
    /// Alleen in de uitkomst van een afwijzing: het nummer van het geheugenvoorstel dat deze afwijzing deed ontstaan
    /// (patroon in afwijsredenen). Wordt niet opgeslagen; in een lijst altijd leeg.
    pub memory_proposal: Option<i64>,
    /// ARIA kijkt concepten na (`nakijken`): de uitkomst van de nakijkronde bij een tekstconcept. Leeg = niet aangemeld
    /// (instelling uit, geen tekstconcept, of een uitgave).
    pub nakijk: Option<crate::nakijken::Nakijk>,
    /// Hoort bij een voorbeeldtaak uit de demo-modus: er gebeurt niets echt en het telt niet mee
    /// voor de echte uitgaven en limieten.
    pub demo: bool,
    /// Goedkeuren geldt voor de hele opdracht (werk op de computer), tenzij de gebruiker "alleen deze stap" kiest.
    pub hele_opdracht: bool,
    /// B520: ARNET heeft dit concept zelf gecontroleerd (vaste regels, geen AI); alleen bij wachtende mailconcepten.
    pub controle: Option<crate::conceptcontrole::Controle>,
}

pub struct Request<'a> {
    pub task_id: i64,
    pub agent_id: &'a str,
    pub kind: &'a str,
    pub title: &'a str,
    pub detail: &'a str,
    pub amount_cents: Option<Cents>,
    pub platform: Option<&'a str>,
}

const SELECT: &str = "SELECT ap.*, a.name AS agent_name, p.label AS platform_label, COALESCE(t.demo, 0) AS is_demo, CASE WHEN ap.status = 'wacht' THEN (SELECT w.pending FROM work_items w WHERE w.approval_id = ap.id) END AS work_pending FROM approvals ap \
                      JOIN agents a ON a.id = ap.agent_id LEFT JOIN platform_limits p ON p.platform = ap.platform \
                      LEFT JOIN tasks t ON t.id = ap.task_id";

fn from_row(r: &Row) -> rusqlite::Result<Approval> {
    Ok(Approval {
        id: r.get("id")?,
        task_id: r.get("task_id")?,
        agent_id: r.get("agent_id")?,
        agent_name: r.get("agent_name")?,
        kind: r.get("kind")?,
        title: r.get("title")?,
        detail: r.get("detail")?,
        amount_cents: r.get("amount_cents")?,
        platform: r.get("platform")?,
        platform_label: r.get("platform_label")?,
        status: r.get("status")?,
        reason: r.get("reason")?,
        created_at: r.get("created_at")?,
        decided_at: r.get("decided_at")?,
        decided_by: r.get("decided_by")?,
        executed_at: r.get("executed_at")?,
        reject_reason: r.get("reject_reason")?,
        reject_note: r.get("reject_note")?,
        memory_proposal: None,
        nakijk: crate::nakijken::uit_rij(r)?,
        demo: r.get("is_demo")?,
        hele_opdracht: r.get::<_, Option<String>>("work_pending")?.is_some_and(|p| crate::werk::wachtende_stap_hele_opdracht(&p)),
        controle: None,
    })
}

/// B520: wachtende mailconcepten krijgen de uitkomst van ARNET's vaste controle mee.
fn met_controle(conn: &Connection, mut a: Approval) -> Approval {
    if a.status == WACHT {
        a.controle = crate::conceptcontrole::voor_goedkeuring(conn, a.id);
    }
    a
}

pub fn get(conn: &Connection, id: i64) -> Result<Approval, String> {
    conn.query_row(&format!("{SELECT} WHERE ap.id = ?1"), [id], from_row)
        .map(|a| met_controle(conn, a))
        .map_err(|_| format!("Goedkeuring {id} bestaat niet"))
}

/// Nieuwste eerst; optioneel alleen één status.
pub fn list(conn: &Connection, status: Option<&str>, limit: usize) -> Result<Vec<Approval>, String> {
    let mut stmt = conn
        .prepare(&format!("{SELECT} WHERE (?1 IS NULL OR ap.status = ?1) ORDER BY ap.id DESC LIMIT ?2"))
        .map_err(err)?;
    let rows = stmt.query_map(params![status, limit as i64], from_row).map_err(err)?;
    let lijst: Vec<Approval> = rows.collect::<Result<_, _>>().map_err(err)?;
    Ok(lijst.into_iter().map(|a| met_controle(conn, a)).collect())
}

pub fn pending_count(conn: &Connection) -> Result<i64, String> {
    conn.query_row("SELECT COUNT(*) FROM approvals WHERE status = ?1", [WACHT], |r| r.get(0)).map_err(err)
}

/// Hoeveel van de wachtende goedkeuringen uit de demo-modus komen.
pub fn pending_demo_count(conn: &Connection) -> Result<i64, String> {
    conn.query_row(
        &format!("SELECT COUNT(*) FROM approvals WHERE status = ?1 AND {DEMO_TASK}"),
        params![WACHT, true],
        |r| r.get(0),
    )
    .map_err(err)
}

/// Voorwaarde "hoort (niet) bij een demotaak"; de waarde staat steeds als ?2-achtige parameter `demo`.
const DEMO_TASK: &str = "task_id IN (SELECT id FROM tasks WHERE demo = ?2)";

/// Echte uitgaven van vandaag die doorgaan (goedgekeurd of automatisch), per agent en/of platform.
/// Demo-uitgaven tellen niet mee (B57).
pub fn spent_today(conn: &Connection, agent_id: Option<&str>, platform: Option<&str>) -> Result<Cents, String> {
    spent_today_in(conn, agent_id, platform, false)
}

/// Uitgaven van vandaag binnen dezelfde wereld: echt (`demo = false`) of demo.
fn spent_today_in(conn: &Connection, agent_id: Option<&str>, platform: Option<&str>, demo: bool) -> Result<Cents, String> {
    conn.query_row(
        &format!(
            "SELECT COALESCE(SUM(amount_cents), 0) FROM approvals \
             WHERE day = ?1 AND {DEMO_TASK} AND kind = ?3 AND status IN (?4, ?5) \
             AND (?6 IS NULL OR agent_id = ?6) AND (?7 IS NULL OR platform = ?7)"
        ),
        params![today(), demo, UITGAVE, GOEDGEKEURD, AUTOMATISCH, agent_id, platform],
        |r| r.get(0),
    )
    .map_err(err)
}

fn auto_spent_today(conn: &Connection, agent_id: &str, demo: bool) -> Result<Cents, String> {
    conn.query_row(
        &format!("SELECT COALESCE(SUM(amount_cents), 0) FROM approvals WHERE day = ?1 AND {DEMO_TASK} AND agent_id = ?3 AND status = ?4"),
        params![today(), demo, agent_id, AUTOMATISCH],
        |r| r.get(0),
    )
    .map_err(err)
}

/// Geeft de reden terug als deze uitgave een harde limiet zou overschrijden.
fn hard_limit_violation(conn: &Connection, agent: &Agent, platform: Option<&str>, amount: Cents, demo: bool) -> Result<Option<String>, String> {
    if let Some(limit) = agent.hard_limit_cents {
        let spent = spent_today_in(conn, Some(&agent.id), None, demo)?;
        if spent + amount > limit {
            return Ok(Some(format!(
                "Harde daglimiet van {} ({}) zou worden overschreden: al {} uitgegeven, aangevraagd {}",
                agent.name,
                euro(limit),
                euro(spent),
                euro(amount)
            )));
        }
    }
    if let Some(p) = platform {
        let (label, limit): (String, Option<Cents>) = conn
            .query_row("SELECT label, hard_limit_cents FROM platform_limits WHERE platform = ?1", [p], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .map_err(|_| format!("Onbekend platform: {p}"))?;
        if let Some(limit) = limit {
            let spent = spent_today_in(conn, None, Some(p), demo)?;
            if spent + amount > limit {
                return Ok(Some(format!(
                    "Harde daglimiet voor {label} ({}) zou worden overschreden: al {} uitgegeven, aangevraagd {}",
                    euro(limit),
                    euro(spent),
                    euro(amount)
                )));
            }
        }
    }
    Ok(None)
}

/// Logregels van demo-goedkeuringen herkenbaar maken: "Goedgekeurd (demo)".
fn demo_label(action: &str, demo: bool) -> String {
    if demo { format!("{action} (demo)") } else { action.to_string() }
}

fn amount_text(a: Option<Cents>) -> String {
    a.map(|c| format!(" ({})", euro(c))).unwrap_or_default()
}

/// Een agent vraagt toestemming. Bepaalt meteen: wachten, automatisch of geblokkeerd.
pub fn request(conn: &Connection, paths: &Paths, req: Request) -> Result<Approval, String> {
    request_with(conn, paths, req, None)
}

/// Routinewerk (B204): een actie die de gebruiker vooraf heeft toegestaan via een routineregel
/// (`bedrijfsacties::routine_reason` heeft dat al gecontroleerd). Alleen voor ACTIE, nooit voor geld.
pub fn request_routine(conn: &Connection, paths: &Paths, req: Request, reason: &str) -> Result<Approval, String> {
    if req.kind != ACTIE {
        return Err("Routinewerk geldt alleen voor acties, nooit voor uitgaven".into());
    }
    request_with(conn, paths, req, Some(reason))
}

fn request_with(conn: &Connection, paths: &Paths, req: Request, routine: Option<&str>) -> Result<Approval, String> {
    if emergency_active(paths) {
        return Err("Noodstop actief: agents mogen niets aanvragen".into());
    }
    if req.kind != UITGAVE && req.kind != ACTIE {
        return Err(format!("Onbekend soort goedkeuring: {}", req.kind));
    }
    if req.kind == UITGAVE && !req.amount_cents.is_some_and(|a| a > 0) {
        return Err("Een uitgave moet een bedrag groter dan nul hebben".into());
    }
    let agent = agents::get(conn, req.agent_id)?;
    let demo = tasks::get(conn, req.task_id)?.demo;
    // Instellingen per agent (B60): zonder geldrecht geen uitgave; onder autonomie 2 nooit automatisch.
    let may_pay = crate::agentconfig::permits(conn, &agent.id, "geld", "betalen")?;
    let auto_allowed = crate::agentconfig::autonomy(conn, &agent.id)? >= 2;

    let (status, reason) = if req.kind == UITGAVE {
        let amount = req.amount_cents.unwrap_or(0);
        if !may_pay {
            (GEBLOKKEERD, Some(format!("{} heeft geen recht om geld uit te geven (Agents → Instellingen → Rechten)", agent.name)))
        } else if let Some(why) = hard_limit_violation(conn, &agent, req.platform, amount, demo)? {
            (GEBLOKKEERD, Some(why))
        } else if auto_allowed && amount <= agent.auto_limit_cents - auto_spent_today(conn, &agent.id, demo)? {
            (AUTOMATISCH, Some(format!("Binnen de automatische daglimiet van {}", euro(agent.auto_limit_cents))))
        } else {
            (WACHT, None)
        }
    } else if let Some(why) = routine {
        (AUTOMATISCH, Some(format!("Routine binnen jouw regels: {why}")))
    } else {
        (WACHT, None)
    };

    let ts = now();
    let decided = (status != WACHT).then_some(ts.as_str());
    conn.execute(
        "INSERT INTO approvals (task_id, agent_id, kind, title, detail, amount_cents, platform, status, reason, day, created_at, decided_at, decided_by) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
        params![
            req.task_id,
            agent.id,
            req.kind,
            req.title,
            req.detail,
            req.amount_cents,
            req.platform,
            status,
            reason,
            today(),
            ts,
            decided,
            decided.map(|_| "systeem"),
        ],
    )
    .map_err(err)?;
    let approval = get(conn, conn.last_insert_rowid())?;

    let (task_status, action) = match status {
        GEBLOKKEERD => (tasks::GEBLOKKEERD, "Uitgave geblokkeerd door harde limiet"),
        AUTOMATISCH if routine.is_some() => (tasks::BEZIG, "Automatisch uitgevoerd als routine"),
        AUTOMATISCH => (tasks::BEZIG, "Automatisch goedgekeurd binnen limiet"),
        _ => (tasks::WACHT, "Goedkeuring gevraagd"),
    };
    tasks::set_status(conn, req.task_id, task_status, reason.as_deref())?;
    let mut detail = format!("{}{}", req.title, amount_text(req.amount_cents));
    if let Some(r) = &reason {
        detail.push_str(&format!(" — {r}"));
    }
    append_log(paths, &agent.name, &demo_label(action, demo), &detail)?;
    Ok(approval)
}

/// De gebruiker beslist. Bij goedkeuren van een uitgave worden de harde limieten
/// opnieuw gecontroleerd; overschrijding blokkeert alsnog.
pub fn decide(conn: &Connection, paths: &Paths, id: i64, approve: bool, by: &str) -> Result<Approval, String> {
    decide_met_reden(conn, paths, id, approve, by, None, None)
}

/// Zoals `decide`, maar bij afwijzen met een optionele reden (ARIA leert van afwijzen): een vaste code uit
/// `afwijsredenen::REDENEN` en eventueel een korte eigen toelichting. De reden komt in het actielogboek; bij een
/// herhaald patroon stelt ARNET één herinnering voor (`afwijsredenen::leer`), die altijd op de gebruiker wacht.
/// Bij goedkeuren wordt een reden genegeerd. De geldregels en harde limieten zijn dezelfde als bij `decide`.
pub fn decide_met_reden(
    conn: &Connection, paths: &Paths, id: i64, approve: bool, by: &str, reden: Option<&str>, toelichting: Option<&str>,
) -> Result<Approval, String> {
    let (reden, toelichting) = if approve { (None, None) } else { crate::afwijsredenen::controleer(reden, toelichting)? };
    let current = get(conn, id)?;
    if current.status != WACHT {
        return Err("Deze goedkeuring is al afgehandeld".into());
    }
    let (status, reason, task_status, action) = if !approve {
        (AFGEWEZEN, None, tasks::AFGEWEZEN, "Afgewezen")
    } else if current.kind == UITGAVE {
        let agent = agents::get(conn, &current.agent_id)?;
        let amount = current.amount_cents.unwrap_or(0);
        match hard_limit_violation(conn, &agent, current.platform.as_deref(), amount, current.demo)? {
            Some(why) => (GEBLOKKEERD, Some(why), tasks::GEBLOKKEERD, "Goedkeuring geblokkeerd door harde limiet"),
            None => (GOEDGEKEURD, None, tasks::BEZIG, "Goedgekeurd"),
        }
    } else {
        (GOEDGEKEURD, None, tasks::BEZIG, "Goedgekeurd")
    };

    // Alleen bijwerken als hij nog steeds wacht: zo kan niemand dubbel beslissen.
    let changed = conn
        .execute(
            "UPDATE approvals SET status = ?1, reason = ?2, decided_at = ?3, decided_by = ?4, reject_reason = ?7, reject_note = ?8 \
             WHERE id = ?5 AND status = ?6",
            params![status, reason, now(), by, id, WACHT, reden, toelichting],
        )
        .map_err(err)?;
    if changed == 0 {
        return Err("Deze goedkeuring is al afgehandeld".into());
    }
    let result = match status {
        AFGEWEZEN => Some(format!("Afgewezen door {by}")),
        _ => reason.clone(),
    };
    tasks::set_status(conn, current.task_id, task_status, result.as_deref())?;
    let mut detail = format!("{} — {}{}", current.agent_name, current.title, amount_text(current.amount_cents));
    if let Some(r) = &reason {
        detail.push_str(&format!(" — {r}"));
    }
    if status == AFGEWEZEN {
        if let Some(r) = crate::afwijsredenen::log_tekst(reden.as_deref(), toelichting.as_deref()) {
            detail.push_str(&format!(" — {r}"));
        }
    }
    append_log(paths, by, &demo_label(action, current.demo), &detail)?;
    let mut besluit = get(conn, id)?;
    if besluit.status == AFGEWEZEN && besluit.reject_reason.is_some() {
        // Leren is een extraatje: lukt het niet (bijv. bij de noodstop), dan blijft de afwijzing gewoon staan.
        match crate::afwijsredenen::leer(conn, paths, &besluit) {
            Ok(m) => besluit.memory_proposal = m.map(|m| m.id),
            Err(e) => {
                let _ = append_log(paths, "ARNET", "Leren van afwijzen niet gelukt", &e);
            }
        }
    }
    Ok(besluit)
}

/// Goedgekeurde (of automatisch goedgekeurde) aanvragen die nog uitgevoerd moeten worden.
pub fn to_execute(conn: &Connection) -> Result<Vec<Approval>, String> {
    let mut stmt = conn
        .prepare(&format!("{SELECT} WHERE ap.status IN (?1, ?2) AND ap.executed_at IS NULL ORDER BY ap.id"))
        .map_err(err)?;
    let rows = stmt.query_map(params![GOEDGEKEURD, AUTOMATISCH], from_row).map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

pub fn mark_executed(conn: &Connection, id: i64) -> Result<(), String> {
    conn.execute("UPDATE approvals SET executed_at = ?1 WHERE id = ?2 AND executed_at IS NULL", params![now(), id])
        .map_err(err)?;
    Ok(())
}

/// Openstaande goedkeuring bij een taak (voor de demo, om dubbele aanvragen te voorkomen).
pub fn for_task(conn: &Connection, task_id: i64) -> Result<Option<Approval>, String> {
    conn.query_row(&format!("{SELECT} WHERE ap.task_id = ?1 ORDER BY ap.id DESC LIMIT 1"), [task_id], from_row)
        .optional()
        .map_err(err)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use crate::store::{read_log, set_emergency_stop};

    fn setup() -> (tempfile::TempDir, Paths, Connection) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, p, open_in_memory().unwrap())
    }

    fn spend<'a>(task_id: i64, agent: &'a str, cents: Cents, platform: Option<&'a str>) -> Request<'a> {
        Request { task_id, agent_id: agent, kind: UITGAVE, title: "Budget", detail: "", amount_cents: Some(cents), platform }
    }

    fn task(conn: &Connection, agent: &str) -> i64 {
        tasks::create(conn, agent, "Taak", "", false).unwrap().id
    }

    #[test]
    fn spending_waits_for_approval_by_default() {
        let (_d, p, conn) = setup();
        let t = task(&conn, "marketing");
        let a = request(&conn, &p, spend(t, "marketing", 3_000, Some("meta_ads"))).unwrap();
        assert_eq!(a.status, WACHT);
        assert_eq!(tasks::get(&conn, t).unwrap().status, tasks::WACHT);
        assert_eq!(pending_count(&conn).unwrap(), 1);
        assert_eq!(read_log(&p, 1).unwrap()[0].action, "Goedkeuring gevraagd");
        // Wachtende aanvragen tellen niet als uitgegeven.
        assert_eq!(spent_today(&conn, Some("marketing"), None).unwrap(), 0);
    }

    #[test]
    fn auto_limit_approves_small_spending_until_used_up() {
        let (_d, p, conn) = setup();
        agents::set_limits(&conn, &p, "marketing", 5_000, Some(10_000)).unwrap();
        let a1 = request(&conn, &p, spend(task(&conn, "marketing"), "marketing", 3_000, None)).unwrap();
        assert_eq!(a1.status, AUTOMATISCH);
        // Nog €20 automatische ruimte over: €30 moet wachten.
        let a2 = request(&conn, &p, spend(task(&conn, "marketing"), "marketing", 3_000, None)).unwrap();
        assert_eq!(a2.status, WACHT);
        let a3 = request(&conn, &p, spend(task(&conn, "marketing"), "marketing", 2_000, None)).unwrap();
        assert_eq!(a3.status, AUTOMATISCH);
        assert_eq!(spent_today(&conn, Some("marketing"), None).unwrap(), 5_000);
    }

    #[test]
    fn hard_agent_limit_blocks_even_with_approval() {
        let (_d, p, conn) = setup(); // marketing: hard €100/dag
        let a1 = request(&conn, &p, spend(task(&conn, "marketing"), "marketing", 8_000, None)).unwrap();
        let a2 = request(&conn, &p, spend(task(&conn, "marketing"), "marketing", 3_000, None)).unwrap();
        assert_eq!((a1.status.as_str(), a2.status.as_str()), (WACHT, WACHT));
        assert_eq!(decide(&conn, &p, a1.id, true, "gebruiker").unwrap().status, GOEDGEKEURD);
        // €80 + €30 > €100: goedkeuren wordt alsnog geblokkeerd.
        let d2 = decide(&conn, &p, a2.id, true, "gebruiker").unwrap();
        assert_eq!(d2.status, GEBLOKKEERD);
        assert!(d2.reason.unwrap().contains("Harde daglimiet van Marketing"));
        assert_eq!(tasks::get(&conn, a2.task_id).unwrap().status, tasks::GEBLOKKEERD);
        // Direct boven de limiet aanvragen wordt meteen geblokkeerd.
        let a3 = request(&conn, &p, spend(task(&conn, "marketing"), "marketing", 2_500, None)).unwrap();
        assert_eq!(a3.status, GEBLOKKEERD);
        assert_eq!(spent_today(&conn, Some("marketing"), None).unwrap(), 8_000);
    }

    #[test]
    fn agents_without_budget_cannot_spend() {
        let (_d, p, conn) = setup(); // facturatie: hard €0
        let a = request(&conn, &p, spend(task(&conn, "facturatie"), "facturatie", 100, None)).unwrap();
        assert_eq!(a.status, GEBLOKKEERD);
    }

    #[test]
    fn platform_limit_applies_across_agents() {
        let (_d, p, conn) = setup();
        agents::set_platform_limit(&conn, &p, "meta_ads", Some(5_000)).unwrap();
        agents::set_limits(&conn, &p, "marketing", 10_000, Some(10_000)).unwrap();
        agents::set_limits(&conn, &p, "dropshipping", 10_000, Some(10_000)).unwrap();
        let a1 = request(&conn, &p, spend(task(&conn, "marketing"), "marketing", 4_000, Some("meta_ads"))).unwrap();
        let a2 = request(&conn, &p, spend(task(&conn, "dropshipping"), "dropshipping", 2_000, Some("meta_ads"))).unwrap();
        assert_eq!((a1.status.as_str(), a2.status.as_str()), (AUTOMATISCH, GEBLOKKEERD));
        assert!(a2.reason.unwrap().contains("Meta Ads"));
    }

    #[test]
    fn autonomie_en_geldrecht_per_agent() {
        let (_d, p, conn) = setup();
        agents::set_limits(&conn, &p, "marketing", 5_000, Some(10_000)).unwrap();
        // Standaard (autonomie 2): binnen de automatische limiet gaat het door.
        assert_eq!(request(&conn, &p, spend(task(&conn, "marketing"), "marketing", 1_000, None)).unwrap().status, AUTOMATISCH);
        let mut cfg = crate::agentconfig::get(&conn, "marketing").unwrap().config;
        cfg.autonomy = 1;
        crate::agentconfig::save(&conn, &p, "marketing", &cfg, "gebruiker", "").unwrap();
        assert_eq!(request(&conn, &p, spend(task(&conn, "marketing"), "marketing", 1_000, None)).unwrap().status, WACHT, "geassisteerd: altijd vragen");
        cfg.autonomy = 4;
        cfg.tools.remove("geld");
        crate::agentconfig::save(&conn, &p, "marketing", &cfg, "gebruiker", "").unwrap();
        let a = request(&conn, &p, spend(task(&conn, "marketing"), "marketing", 1_000, None)).unwrap();
        assert_eq!(a.status, GEBLOKKEERD, "ook op het hoogste niveau: zonder geldrecht geen uitgave");
        assert!(a.reason.unwrap().contains("geen recht om geld uit te geven"));
    }

    #[test]
    fn demo_uitgaven_tellen_niet_mee_voor_echte_limieten() {
        let (_d, p, conn) = setup(); // marketing: hard €100/dag
        let demo_task = tasks::create(&conn, "marketing", "Voorbeeld", "", true).unwrap().id;
        let d = request(&conn, &p, spend(demo_task, "marketing", 9_000, None)).unwrap();
        assert!(d.demo);
        assert_eq!(read_log(&p, 1).unwrap()[0].action, "Goedkeuring gevraagd (demo)");
        assert_eq!(decide(&conn, &p, d.id, true, "gebruiker").unwrap().status, GOEDGEKEURD);
        assert_eq!(read_log(&p, 1).unwrap()[0].action, "Goedgekeurd (demo)");
        // De goedgekeurde demo-uitgave van €90 is geen echte uitgave...
        assert_eq!(spent_today(&conn, Some("marketing"), None).unwrap(), 0);
        assert_eq!(agents::get(&conn, "marketing").unwrap().kpi.spent_today_cents, 0);
        // ...en houdt een echte uitgave van €80 niet tegen.
        let echt = request(&conn, &p, spend(task(&conn, "marketing"), "marketing", 8_000, None)).unwrap();
        assert!(!echt.demo);
        assert_eq!(decide(&conn, &p, echt.id, true, "gebruiker").unwrap().status, GOEDGEKEURD);
        assert_eq!(read_log(&p, 1).unwrap()[0].action, "Goedgekeurd");
        // Binnen de demo gelden de limieten ook: €90 + €20 > €100.
        let d2 = request(&conn, &p, spend(tasks::create(&conn, "marketing", "Voorbeeld", "", true).unwrap().id, "marketing", 2_000, None)).unwrap();
        assert_eq!(d2.status, GEBLOKKEERD);
        assert_eq!(pending_demo_count(&conn).unwrap(), 0);
    }

    #[test]
    fn actions_always_need_approval_and_can_be_rejected() {
        let (_d, p, conn) = setup();
        agents::set_limits(&conn, &p, "facturatie", 100_000, Some(100_000)).unwrap();
        let t = task(&conn, "facturatie");
        let req = Request { task_id: t, agent_id: "facturatie", kind: ACTIE, title: "12 facturen versturen", detail: "", amount_cents: Some(241_890), platform: None };
        let a = request(&conn, &p, req).unwrap();
        assert_eq!(a.status, WACHT);
        let d = decide(&conn, &p, a.id, false, "gebruiker").unwrap();
        assert_eq!(d.status, AFGEWEZEN);
        assert_eq!(tasks::get(&conn, t).unwrap().status, tasks::AFGEWEZEN);
        assert!(decide(&conn, &p, a.id, true, "gebruiker").is_err(), "dubbel beslissen kan niet");
        assert_eq!(read_log(&p, 1).unwrap()[0].action, "Afgewezen");
    }

    #[test]
    fn emergency_stop_blocks_requests() {
        let (_d, p, conn) = setup();
        set_emergency_stop(&p, true, "test").unwrap();
        let t = task(&conn, "marketing");
        assert!(request(&conn, &p, spend(t, "marketing", 100, None)).is_err());
        assert_eq!(pending_count(&conn).unwrap(), 0);
    }

    #[test]
    fn invalid_requests_are_refused() {
        let (_d, p, conn) = setup();
        let t = task(&conn, "marketing");
        let mut r = spend(t, "marketing", 0, None);
        assert!(request(&conn, &p, r).is_err());
        r = spend(t, "marketing", 100, Some("onbekend"));
        assert!(request(&conn, &p, r).is_err());
        let r = Request { task_id: t, agent_id: "marketing", kind: "iets", title: "", detail: "", amount_cents: None, platform: None };
        assert!(request(&conn, &p, r).is_err());
    }

    #[test]
    fn approved_items_are_executed_once() {
        let (_d, p, conn) = setup();
        agents::set_limits(&conn, &p, "marketing", 5_000, Some(10_000)).unwrap();
        let a = request(&conn, &p, spend(task(&conn, "marketing"), "marketing", 1_000, None)).unwrap();
        assert_eq!(to_execute(&conn).unwrap().len(), 1);
        mark_executed(&conn, a.id).unwrap();
        assert!(to_execute(&conn).unwrap().is_empty());
    }
}
