//! Growth Commander, fase 10.3: de eerste advertentie-actie — een Meta-campagne **pauzeren**.
//!
//! - Alleen pauzeren: deze module kan geen budget verhogen, geen campagne maken of aanzetten. Pauzeren
//!   stopt uitgaven en is in Meta Advertentiebeheer met één klik terug te draaien.
//! - Een aparte sleutel met `ads_management` (keyring: `meta_manage_token`); de Marketing-agent houdt
//!   zijn sleutel met alleen leesrechten.
//! - Elke pauze vraagt eerst goedkeuring, behalve als de gebruiker bij de stop-loss vooraf heeft
//!   toegestaan dat ARNET meteen pauzeert. Ook dan: actielogboek en melding.
//! - Stop-loss: een actieve campagne die in 7 dagen minstens het ingestelde bedrag uitgaf met een
//!   opbrengst per euro (volgens Meta) onder de ingestelde grens.
//! - Uitgevoerd telt pas als Meta daarna "gepauzeerd" terugmeldt; anders "onzeker".
//! - Hooguit één open actie per campagne (unieke index); een uitgevoerde goedkeuring wordt nooit
//!   nog eens uitgevoerd.

use crate::approvals::{self, Approval};
use crate::db::{err, money, Cents};
use crate::growth::AGENT_ID;
use crate::store::{append_log, load_emergency_stop, now, Paths, Settings};
use crate::tasks;
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use serde_json::Value;
use std::time::Duration;

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct AdAction {
    pub id: i64,
    pub campaign_id: String,
    pub campaign_name: String,
    pub action: String,
    pub reason: String,
    /// gebruiker | stop_loss
    pub trigger: String,
    /// Zonder goedkeuring uitgevoerd (vooraf toegestaan bij stop-loss)
    pub auto: bool,
    /// wacht_op_goedkeuring | afgewezen | bezig | uitgevoerd | mislukt | onzeker
    pub status: String,
    pub approval_id: Option<i64>,
    pub verified_status: Option<String>,
    pub error: Option<String>,
    pub created_at: String,
    pub executed_at: Option<String>,
}

const COLS: &str = "id, campaign_id, campaign_name, action, reason, trigger, auto, status, approval_id, verified_status, error, created_at, executed_at";

fn row(r: &rusqlite::Row) -> rusqlite::Result<AdAction> {
    Ok(AdAction {
        id: r.get(0)?,
        campaign_id: r.get(1)?,
        campaign_name: r.get(2)?,
        action: r.get(3)?,
        reason: r.get(4)?,
        trigger: r.get(5)?,
        auto: r.get(6)?,
        status: r.get(7)?,
        approval_id: r.get(8)?,
        verified_status: r.get(9)?,
        error: r.get(10)?,
        created_at: r.get(11)?,
        executed_at: r.get(12)?,
    })
}

pub fn list(conn: &Connection) -> Result<Vec<AdAction>, String> {
    let mut stmt = conn.prepare(&format!("SELECT {COLS} FROM ad_actions ORDER BY id DESC LIMIT 50")).map_err(err)?;
    let rows = stmt.query_map([], row).map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

fn get(conn: &Connection, id: i64) -> Result<AdAction, String> {
    conn.query_row(&format!("SELECT {COLS} FROM ad_actions WHERE id = ?1"), [id], row).map_err(err)
}

/// Wat ARNET bij Meta mag: pauzeren en de status lezen (in tests nagebootst).
pub trait AdWriter {
    fn pause(&self, campaign_id: &str) -> Result<(), String>;
    fn status(&self, campaign_id: &str) -> Result<String, String>;
}

pub struct MetaWriter {
    base: String,
    token: String,
}

fn meta_err(e: ureq::Error) -> String {
    match e {
        ureq::Error::Status(code, r) => {
            let body: Value = r.into_json().unwrap_or(Value::Null);
            let msg = body["error"]["message"].as_str().unwrap_or("onbekende fout");
            if code == 401 || body["error"]["code"].as_i64() == Some(190) {
                "De Meta-sleutel om te pauzeren is ongeldig of verlopen — maak een nieuwe aan".into()
            } else if code == 403 || body["error"]["code"].as_i64() == Some(200) {
                "Meta weigert: de sleutel mist het recht ads_management voor dit account".into()
            } else {
                format!("Meta gaf foutcode {code}: {msg}")
            }
        }
        ureq::Error::Transport(t) => format!("Meta is niet bereikbaar — controleer je internet (technisch: {})", t.kind()),
    }
}

fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 30 && id.chars().all(|c| c.is_ascii_digit())
}

impl AdWriter for MetaWriter {
    fn pause(&self, campaign_id: &str) -> Result<(), String> {
        if !valid_id(campaign_id) {
            return Err("Ongeldig campagne-ID".into());
        }
        let r: Value = ureq::AgentBuilder::new()
            .timeout(Duration::from_secs(30))
            .build()
            .post(&format!("{}/{campaign_id}", self.base))
            .set("Authorization", &format!("Bearer {}", self.token))
            .send_form(&[("status", "PAUSED")])
            .map_err(meta_err)?
            .into_json()
            .map_err(|_| "Meta gaf een onverwacht antwoord".to_string())?;
        if r["success"].as_bool() == Some(true) {
            Ok(())
        } else {
            Err("Meta bevestigde het pauzeren niet".into())
        }
    }
    fn status(&self, campaign_id: &str) -> Result<String, String> {
        if !valid_id(campaign_id) {
            return Err("Ongeldig campagne-ID".into());
        }
        let r: Value = ureq::AgentBuilder::new()
            .timeout(Duration::from_secs(30))
            .build()
            .get(&format!("{}/{campaign_id}?fields=effective_status", self.base))
            .set("Authorization", &format!("Bearer {}", self.token))
            .call()
            .map_err(meta_err)?
            .into_json()
            .map_err(|_| "Meta gaf een onverwacht antwoord".to_string())?;
        Ok(r["effective_status"].as_str().unwrap_or("").to_string())
    }
}

pub fn meta_writer(endpoints: &crate::ai::Endpoints) -> Result<MetaWriter, String> {
    let token = crate::secrets::get("meta_manage_token")?.ok_or("Sla eerst de Meta-sleutel om te pauzeren op (Groei → Advertenties)")?;
    Ok(MetaWriter { base: endpoints.meta.clone(), token })
}

fn campaign_name(conn: &Connection, id: &str) -> Result<String, String> {
    conn.query_row("SELECT name FROM ad_campaigns WHERE id = ?1", [id], |r| r.get(0))
        .optional()
        .map_err(err)?
        .ok_or_else(|| "Onbekende campagne — haal eerst de advertentiecijfers op bij Marketing".to_string())
}

fn open_action(conn: &Connection, campaign_id: &str) -> Result<Option<AdAction>, String> {
    conn.query_row(&format!("SELECT {COLS} FROM ad_actions WHERE campaign_id = ?1 AND status IN ('wacht_op_goedkeuring', 'bezig')"), [campaign_id], row)
        .optional()
        .map_err(err)
}

/// Vraagt goedkeuring om een campagne te pauzeren.
pub fn propose_pause(conn: &Connection, paths: &Paths, campaign_id: &str, reason: &str, trigger: &str) -> Result<AdAction, String> {
    let name = campaign_name(conn, campaign_id)?;
    if let Some(a) = open_action(conn, campaign_id)? {
        return Err(format!("Voor deze campagne loopt al een actie (status: {})", a.status));
    }
    let reason = if reason.trim().is_empty() { "Op verzoek van de gebruiker".to_string() } else { reason.trim().chars().take(500).collect() };
    let task = tasks::create(conn, AGENT_ID, "Meta-campagne pauzeren", &format!("{name}: {reason}"), false)?;
    let approval = approvals::request(
        conn,
        paths,
        approvals::Request {
            task_id: task.id,
            agent_id: AGENT_ID,
            kind: approvals::ACTIE,
            title: &format!("Meta-campagne pauzeren: \"{name}\""),
            detail: &format!("{reason}. Pauzeren stopt de uitgaven; terugzetten kan in Meta Advertentiebeheer."),
            amount_cents: None,
            platform: Some("meta_ads"),
        },
    )?;
    conn.execute(
        "INSERT INTO ad_actions (campaign_id, campaign_name, action, reason, trigger, status, approval_id, task_id, created_at)
         VALUES (?1, ?2, 'pauzeren', ?3, ?4, 'wacht_op_goedkeuring', ?5, ?6, ?7)",
        params![campaign_id, name, reason, trigger, approval.id, task.id, now()],
    )
    .map_err(err)?;
    get(conn, conn.last_insert_rowid())
}

/// Pauzeert en controleert. Werkt de actie bij; geeft de nieuwe status terug.
fn run_pause(conn: &Connection, paths: &Paths, id: i64, writer: Result<Box<dyn AdWriter>, String>) -> Result<String, String> {
    let a = get(conn, id)?;
    let result = writer.and_then(|w| w.pause(&a.campaign_id).map(|_| w));
    let (status, verified, error) = match result {
        Ok(w) => match w.status(&a.campaign_id) {
            Ok(s) if s == "PAUSED" || s == "CAMPAIGN_PAUSED" => ("uitgevoerd", Some(s), None),
            Ok(s) => ("onzeker", Some(s.clone()), Some(format!("Meta meldt status {s}; kijk in Advertentiebeheer"))),
            Err(e) => ("onzeker", None, Some(format!("Gepauzeerd, maar controleren lukte niet: {e}"))),
        },
        Err(e) => ("mislukt", None, Some(e)),
    };
    conn.execute(
        "UPDATE ad_actions SET status = ?1, verified_status = ?2, error = ?3, executed_at = ?4 WHERE id = ?5",
        params![status, verified, error, now(), id],
    )
    .map_err(err)?;
    if status == "uitgevoerd" {
        conn.execute("UPDATE ad_campaigns SET status = 'PAUSED' WHERE id = ?1", [&a.campaign_id]).map_err(err)?;
    }
    let text = match status {
        "uitgevoerd" => format!("\"{}\" gepauzeerd (Meta bevestigt: {})", a.campaign_name, verified.unwrap_or_default()),
        _ => format!("\"{}\": {}", a.campaign_name, error.clone().unwrap_or_default()),
    };
    append_log(paths, AGENT_ID, if status == "uitgevoerd" { "Meta-campagne gepauzeerd" } else { "Pauzeren mislukt of onzeker" }, &text)?;
    Ok(status.into())
}

/// Voert een goedgekeurde pauze uit (agent-runtime). False als de goedkeuring hier niet bij hoort.
pub fn execute(conn: &Connection, paths: &Paths, a: &Approval, writer: &dyn Fn() -> Result<Box<dyn AdWriter>, String>) -> Result<bool, String> {
    let Some(action) = conn.query_row(&format!("SELECT {COLS} FROM ad_actions WHERE approval_id = ?1"), [a.id], row).optional().map_err(err)? else {
        return Ok(false);
    };
    approvals::mark_executed(conn, a.id)?;
    let claimed = conn
        .execute("UPDATE ad_actions SET status = 'bezig' WHERE id = ?1 AND status = 'wacht_op_goedkeuring'", [action.id])
        .map_err(err)?;
    if claimed == 0 {
        return Ok(true);
    }
    let status = run_pause(conn, paths, action.id, writer())?;
    let done = if status == "uitgevoerd" { tasks::KLAAR } else { tasks::MISLUKT };
    tasks::set_status(conn, a.task_id, done, Some(&format!("Pauzeren: {status}")))?;
    Ok(true)
}

/// Elke ronde: afgewezen acties bijwerken.
pub fn step(conn: &Connection) -> Result<(), String> {
    conn.execute(
        "UPDATE ad_actions SET status = 'afgewezen' WHERE status = 'wacht_op_goedkeuring' AND approval_id IN (SELECT id FROM approvals WHERE status = ?1)",
        [approvals::AFGEWEZEN],
    )
    .map_err(err)?;
    Ok(())
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct StopLossHit {
    pub campaign_id: String,
    pub campaign_name: String,
    pub spend_cents: Cents,
    pub value_cents: Cents,
    pub roas_pct: i64,
}

/// Actieve campagnes die de stop-loss raken (laatste 7 dagen, cijfers volgens Meta).
pub fn stop_loss_hits(conn: &Connection, settings: &Settings) -> Result<Vec<StopLossHit>, String> {
    if settings.stop_loss_cents <= 0 {
        return Ok(vec![]);
    }
    let mut stmt = conn
        .prepare(
            "SELECT c.id, c.name, COALESCE(SUM(i.spend_cents), 0), COALESCE(SUM(i.purchase_value_cents), 0)
             FROM ad_campaigns c JOIN ad_insights i ON i.campaign_id = c.id WHERE c.status = 'ACTIVE' GROUP BY c.id, c.name",
        )
        .map_err(err)?;
    let rows: Vec<(String, String, Cents, Cents)> = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))).map_err(err)?.collect::<Result<_, _>>().map_err(err)?;
    Ok(rows
        .into_iter()
        .filter(|(_, _, spend, _)| *spend >= settings.stop_loss_cents)
        .map(|(id, name, spend, value)| StopLossHit { campaign_id: id, campaign_name: name, spend_cents: spend, value_cents: value, roas_pct: value * 100 / spend.max(1) })
        .filter(|h| h.roas_pct < settings.stop_loss_min_roas_pct)
        .collect())
}

/// Stop-loss na het ophalen van de advertentiecijfers: per geraakte campagne een goedkeuring,
/// of (alleen als de gebruiker dat vooraf toestond) meteen pauzeren. Nooit twee keer per dag.
pub fn stop_loss(conn: &Connection, paths: &Paths, settings: &Settings, writer: &dyn Fn() -> Result<Box<dyn AdWriter>, String>) -> Result<Vec<AdAction>, String> {
    if load_emergency_stop(paths)?.active {
        return Ok(vec![]);
    }
    let mut out = Vec::new();
    let since = (chrono::Utc::now() - chrono::Duration::hours(24)).format("%Y-%m-%dT%H:%M:%S").to_string();
    for h in stop_loss_hits(conn, settings)? {
        let recent: i64 = conn
            .query_row("SELECT COUNT(*) FROM ad_actions WHERE campaign_id = ?1 AND trigger = 'stop_loss' AND created_at >= ?2", params![h.campaign_id, since], |r| r.get(0))
            .map_err(err)?;
        if recent > 0 || open_action(conn, &h.campaign_id)?.is_some() {
            continue;
        }
        let reason = format!(
            "Stop-loss: {} uitgegeven in 7 dagen, opbrengst volgens Meta {} (ROAS {:.2}, grens {:.2})",
            money(h.spend_cents, "EUR"),
            money(h.value_cents, "EUR"),
            h.roas_pct as f64 / 100.0,
            settings.stop_loss_min_roas_pct as f64 / 100.0
        )
        .replace('.', ",");
        if settings.stop_loss_auto_pause {
            conn.execute(
                "INSERT INTO ad_actions (campaign_id, campaign_name, action, reason, trigger, auto, status, created_at) VALUES (?1, ?2, 'pauzeren', ?3, 'stop_loss', 1, 'bezig', ?4)",
                params![h.campaign_id, h.campaign_name, reason, now()],
            )
            .map_err(err)?;
            let id = conn.last_insert_rowid();
            append_log(paths, AGENT_ID, "Stop-loss: automatisch pauzeren (vooraf toegestaan)", &format!("{}: {reason}", h.campaign_name))?;
            run_pause(conn, paths, id, writer())?;
            out.push(get(conn, id)?);
        } else {
            out.push(propose_pause(conn, paths, &h.campaign_id, &reason, "stop_loss")?);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use crate::store::{read_log, set_emergency_stop};
    use std::cell::RefCell;

    fn setup() -> (tempfile::TempDir, Paths, Connection) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        let conn = open_in_memory().unwrap();
        conn.execute("INSERT INTO ad_campaigns (id, name, status, daily_budget_cents) VALUES ('111', 'Zomeractie', 'ACTIVE', 1000)", []).unwrap();
        conn.execute("INSERT INTO ad_campaigns (id, name, status, daily_budget_cents) VALUES ('222', 'Merk', 'ACTIVE', 500)", []).unwrap();
        // Zomeractie: €60 uitgegeven, €30 opgebracht (ROAS 0,5); Merk: €60, €240 (ROAS 4)
        conn.execute("INSERT INTO ad_insights (day, campaign_id, campaign_name, spend_cents, impressions, clicks, purchases, purchase_value_cents) VALUES ('2026-10-20', '111', 'Zomeractie', 6000, 9000, 90, 1, 3000)", []).unwrap();
        conn.execute("INSERT INTO ad_insights (day, campaign_id, campaign_name, spend_cents, impressions, clicks, purchases, purchase_value_cents) VALUES ('2026-10-20', '222', 'Merk', 6000, 9000, 90, 4, 24000)", []).unwrap();
        (d, p, conn)
    }

    struct Fake {
        pause: Result<(), String>,
        status: Result<String, String>,
        calls: std::rc::Rc<RefCell<Vec<String>>>,
    }

    impl AdWriter for Fake {
        fn pause(&self, id: &str) -> Result<(), String> {
            self.calls.borrow_mut().push(format!("pause {id}"));
            self.pause.clone()
        }
        fn status(&self, _: &str) -> Result<String, String> {
            self.status.clone()
        }
    }

    fn fake(pause: Result<(), String>, status: &str, calls: &std::rc::Rc<RefCell<Vec<String>>>) -> Result<Box<dyn AdWriter>, String> {
        Ok(Box::new(Fake { pause, status: Ok(status.into()), calls: calls.clone() }))
    }

    fn settings(auto: bool) -> Settings {
        Settings { stop_loss_cents: 5_000, stop_loss_min_roas_pct: 100, stop_loss_auto_pause: auto, ..Default::default() }
    }

    #[test]
    fn pauzeren_alleen_na_goedkeuring_en_met_controle() {
        let (_d, p, conn) = setup();
        let a = propose_pause(&conn, &p, "111", "Te duur", "gebruiker").unwrap();
        assert_eq!(a.status, "wacht_op_goedkeuring");
        assert!(propose_pause(&conn, &p, "111", "nog eens", "gebruiker").unwrap_err().contains("loopt al"));
        assert!(propose_pause(&conn, &p, "999", "x", "gebruiker").unwrap_err().contains("Onbekende campagne"));
        let calls = std::rc::Rc::new(RefCell::new(vec![]));
        let ap = approvals::decide(&conn, &p, a.approval_id.unwrap(), true, "gebruiker").unwrap();
        assert!(execute(&conn, &p, &ap, &|| fake(Ok(()), "PAUSED", &calls)).unwrap());
        let done = get(&conn, a.id).unwrap();
        assert_eq!((done.status.as_str(), done.verified_status.as_deref()), ("uitgevoerd", Some("PAUSED")));
        let st: String = conn.query_row("SELECT status FROM ad_campaigns WHERE id = '111'", [], |r| r.get(0)).unwrap();
        assert_eq!(st, "PAUSED");
        // Opnieuw uitvoeren doet niets
        assert!(execute(&conn, &p, &ap, &|| fake(Ok(()), "PAUSED", &calls)).unwrap());
        assert_eq!(calls.borrow().len(), 1);
        assert!(read_log(&p, 50).unwrap().iter().any(|e| e.action == "Meta-campagne gepauzeerd"));
    }

    #[test]
    fn mislukt_of_onzeker_is_nooit_uitgevoerd() {
        let (_d, p, conn) = setup();
        let calls = std::rc::Rc::new(RefCell::new(vec![]));
        let a = propose_pause(&conn, &p, "111", "x", "gebruiker").unwrap();
        let ap = approvals::decide(&conn, &p, a.approval_id.unwrap(), true, "gebruiker").unwrap();
        execute(&conn, &p, &ap, &|| fake(Err("Meta weigert".into()), "", &calls)).unwrap();
        assert_eq!(get(&conn, a.id).unwrap().status, "mislukt");
        let b = propose_pause(&conn, &p, "111", "x", "gebruiker").unwrap();
        let bp = approvals::decide(&conn, &p, b.approval_id.unwrap(), true, "gebruiker").unwrap();
        execute(&conn, &p, &bp, &|| fake(Ok(()), "ACTIVE", &calls)).unwrap();
        assert_eq!(get(&conn, b.id).unwrap().status, "onzeker");
        let c = propose_pause(&conn, &p, "222", "x", "gebruiker").unwrap();
        let cp = approvals::decide(&conn, &p, c.approval_id.unwrap(), true, "gebruiker").unwrap();
        execute(&conn, &p, &cp, &|| Err("Sla eerst de Meta-sleutel om te pauzeren op".into())).unwrap();
        assert_eq!(get(&conn, c.id).unwrap().status, "mislukt");
        // Afgewezen
        let (_d2, p2, conn2) = setup();
        let x = propose_pause(&conn2, &p2, "111", "x", "gebruiker").unwrap();
        approvals::decide(&conn2, &p2, x.approval_id.unwrap(), false, "gebruiker").unwrap();
        step(&conn2).unwrap();
        assert_eq!(get(&conn2, x.id).unwrap().status, "afgewezen");
    }

    #[test]
    fn stop_loss_vraagt_goedkeuring_of_pauzeert_als_toegestaan() {
        let (_d, p, conn) = setup();
        let calls = std::rc::Rc::new(RefCell::new(vec![]));
        assert!(stop_loss(&conn, &p, &Settings::default(), &|| fake(Ok(()), "PAUSED", &calls)).unwrap().is_empty(), "uit = niets");
        let hits = stop_loss_hits(&conn, &settings(false)).unwrap();
        assert_eq!(hits.iter().map(|h| h.campaign_name.as_str()).collect::<Vec<_>>(), vec!["Zomeractie"]);
        // Zonder vooraf toestaan: goedkeuring, niets gepauzeerd
        let out = stop_loss(&conn, &p, &settings(false), &|| fake(Ok(()), "PAUSED", &calls)).unwrap();
        assert_eq!((out.len(), out[0].status.as_str(), out[0].trigger.as_str()), (1, "wacht_op_goedkeuring", "stop_loss"));
        assert!(out[0].reason.contains("ROAS 0,50"), "{}", out[0].reason);
        assert!(calls.borrow().is_empty());
        // Volgende ronde: niet nog een keer
        assert!(stop_loss(&conn, &p, &settings(false), &|| fake(Ok(()), "PAUSED", &calls)).unwrap().is_empty());

        // Vooraf toegestaan: meteen pauzeren, met controle
        let (_d2, p2, conn2) = setup();
        let out = stop_loss(&conn2, &p2, &settings(true), &|| fake(Ok(()), "PAUSED", &calls)).unwrap();
        assert_eq!((out[0].status.as_str(), out[0].auto), ("uitgevoerd", true));
        assert_eq!(*calls.borrow(), vec!["pause 111".to_string()]);
        assert!(read_log(&p2, 50).unwrap().iter().any(|e| e.action.contains("automatisch pauzeren")));
        // Noodstop: niets
        let (_d3, p3, conn3) = setup();
        set_emergency_stop(&p3, true, "test").unwrap();
        assert!(stop_loss(&conn3, &p3, &settings(true), &|| fake(Ok(()), "PAUSED", &calls)).unwrap().is_empty());
    }

    #[test]
    fn meta_schrijver_tegen_testserver() {
        let (url, seen) = crate::youtube::tests::server(vec![
            ("200 OK", vec![], r#"{"success":true}"#.into()),
            ("200 OK", vec![], r#"{"effective_status":"PAUSED","id":"111"}"#.into()),
            ("400 Bad Request", vec![], r#"{"error":{"code":200,"message":"Permissions error"}}"#.into()),
        ]);
        let w = MetaWriter { base: url, token: "t".into() };
        w.pause("111").unwrap();
        assert_eq!(w.status("111").unwrap(), "PAUSED");
        assert!(w.pause("111").unwrap_err().contains("ads_management"));
        assert!(w.pause("../act_1").unwrap_err().contains("Ongeldig"));
        let s = seen.lock().unwrap();
        assert_eq!((s[0].0.as_str(), s[0].1.as_str()), ("POST", "/111"));
        assert!(s[0].2.contains("status=PAUSED") && s[0].2.to_lowercase().contains("authorization: bearer t"));
        assert!(!s[0].2.contains("ACTIVE") && !s[0].2.contains("budget"));
    }
}
