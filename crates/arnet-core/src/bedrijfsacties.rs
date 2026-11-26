//! Business Action Orchestrator (B204): echte schrijfacties naar een webwinkel, met dezelfde route
//! voor elke agent en elk platform.
//!
//! - Een agent (of ARIA) maakt een bedrijfsactie (prijs, voorraad, publiceren). Die gaat via
//!   `apps::propose_with` → goedkeuring → `apps::execute` in de agent-runtime.
//! - **Routinewerk:** alleen als de gebruiker het zelf heeft aangezet (autonomie 3 of hoger, recht
//!   "winkel: schrijven", een ingeschakelde routineregel met grenzen, en de pauzeknop niet ingedrukt)
//!   gaat de actie zonder wachtende kaart door. Anders wacht hij op de gebruiker, zoals altijd.
//! - Geld (betalen, terugbetalen), sleutels en verwijderen zijn hier nooit routine.
//! - **Nooit twee keer:** elke actie heeft een sleutel (`op_key`); dezelfde wijziging kan niet opnieuw
//!   worden klaargezet zolang de vorige wacht, bezig is, gelukt of onzeker is.
//! - De uitvoerder controleert vóór het schrijven of de oude waarde nog klopt en leest daarna terug
//!   of het platform de nieuwe waarde echt heeft. Alleen dan is het "gedaan".

use crate::apps;
use crate::db::{local_day_start, Cents};
use crate::store::{append_log, emergency_active, now, Paths};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use serde_json::Value;

fn err(e: rusqlite::Error) -> String {
    e.to_string()
}

pub const PRIJS: &str = "shopify.prijs";
pub const VOORRAAD: &str = "shopify.voorraad";
pub const STATUS: &str = "shopify.status";
pub const BOL_PRIJS: &str = "bol.prijs";
pub const BOL_VOORRAAD: &str = "bol.voorraad";
pub const WOO_PRIJS: &str = "woo.prijs";
pub const WOO_VOORRAAD: &str = "woo.voorraad";
pub const WOO_STATUS: &str = "woo.status";
pub const AMAZON_PRIJS: &str = "amazon.prijs";
pub const AMAZON_VOORRAAD: &str = "amazon.voorraad";

/// Bedrijfsacties die routinewerk kunnen zijn (id, omschrijving).
pub const ACTIONS: [(&str, &str); 10] = [
    (PRIJS, "Prijs van een variant aanpassen (Shopify)"),
    (VOORRAAD, "Voorraad van een variant aanpassen (Shopify)"),
    (STATUS, "Product publiceren of terug naar concept (Shopify)"),
    (BOL_PRIJS, "Prijs van een aanbieding aanpassen (bol.com)"),
    (BOL_VOORRAAD, "Voorraad van een aanbieding aanpassen (bol.com)"),
    (WOO_PRIJS, "Prijs van een product aanpassen (WooCommerce)"),
    (WOO_VOORRAAD, "Voorraad van een product aanpassen (WooCommerce)"),
    (WOO_STATUS, "Product publiceren of terug naar concept (WooCommerce)"),
    (AMAZON_PRIJS, "Prijs van een listing aanpassen (Amazon)"),
    (AMAZON_VOORRAAD, "Voorraad van een listing aanpassen (Amazon, eigen verzending)"),
];

pub fn label(action: &str) -> &'static str {
    ACTIONS.iter().find(|(id, _)| *id == action).map(|(_, l)| *l).unwrap_or("Onbekende actie")
}

#[derive(Clone, Debug, PartialEq, Serialize, serde::Deserialize)]
pub struct Rule {
    pub agent_id: String,
    pub action: String,
    pub enabled: bool,
    /// Prijs: hooguit zoveel procent hoger of lager.
    pub max_change_pct: i64,
    /// Voorraad: hooguit zoveel stuks erbij of eraf per actie.
    pub max_qty_delta: i64,
    /// Hooguit zoveel routineacties van deze soort per dag.
    pub max_per_day: i64,
    #[serde(default)]
    pub updated_at: String,
}

pub fn rules(conn: &Connection) -> Result<Vec<Rule>, String> {
    let mut stmt = conn
        .prepare("SELECT agent_id, action, enabled, max_change_pct, max_qty_delta, max_per_day, updated_at FROM routine_rules ORDER BY agent_id, action")
        .map_err(err)?;
    let rows = stmt
        .query_map([], |r| Ok(Rule { agent_id: r.get(0)?, action: r.get(1)?, enabled: r.get(2)?, max_change_pct: r.get(3)?, max_qty_delta: r.get(4)?, max_per_day: r.get(5)?, updated_at: r.get(6)? }))
        .map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

fn rule(conn: &Connection, agent_id: &str, action: &str) -> Result<Option<Rule>, String> {
    Ok(rules(conn)?.into_iter().find(|r| r.agent_id == agent_id && r.action == action))
}

/// Alleen de gebruiker (via het scherm) zet regels; agents kunnen dit niet.
pub fn set_rule(conn: &Connection, paths: &Paths, r: &Rule) -> Result<Rule, String> {
    if !ACTIONS.iter().any(|(id, _)| *id == r.action) {
        return Err(format!("Onbekende bedrijfsactie: {}", r.action));
    }
    let agent = crate::agents::get(conn, &r.agent_id)?;
    if !(1..=50).contains(&r.max_change_pct) {
        return Err("Prijsgrens: tussen 1 en 50 procent".into());
    }
    if !(1..=1000).contains(&r.max_qty_delta) {
        return Err("Voorraadgrens: tussen 1 en 1000 stuks per keer".into());
    }
    if !(1..=200).contains(&r.max_per_day) {
        return Err("Hooguit 1 tot 200 routineacties per dag".into());
    }
    conn.execute(
        "INSERT INTO routine_rules (agent_id, action, enabled, max_change_pct, max_qty_delta, max_per_day, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
         ON CONFLICT(agent_id, action) DO UPDATE SET enabled = ?3, max_change_pct = ?4, max_qty_delta = ?5, max_per_day = ?6, updated_at = ?7",
        params![r.agent_id, r.action, r.enabled, r.max_change_pct, r.max_qty_delta, r.max_per_day, now()],
    )
    .map_err(err)?;
    append_log(
        paths,
        "Gebruiker",
        "Routineregel gewijzigd",
        &format!(
            "{} · {}: {} (prijs ±{}%, voorraad ±{} stuks, {}/dag)",
            agent.name,
            label(&r.action),
            if r.enabled { "aan" } else { "uit" },
            r.max_change_pct,
            r.max_qty_delta,
            r.max_per_day
        ),
    )?;
    rule(conn, &r.agent_id, &r.action)?.ok_or_else(|| "Regel niet opgeslagen".into())
}

pub fn paused(conn: &Connection) -> Result<bool, String> {
    Ok(conn.query_row("SELECT paused FROM routine_state WHERE id = 1", [], |r| r.get::<_, bool>(0)).optional().map_err(err)?.unwrap_or(false))
}

/// Eén knop: alle automatische schrijfacties stoppen (of weer toestaan). Voorstellen blijven mogelijk.
pub fn set_paused(conn: &Connection, paths: &Paths, pause: bool) -> Result<(), String> {
    conn.execute(
        "INSERT INTO routine_state (id, paused, updated_at) VALUES (1, ?1, ?2) ON CONFLICT(id) DO UPDATE SET paused = ?1, updated_at = ?2",
        params![pause, now()],
    )
    .map_err(err)?;
    append_log(paths, "Gebruiker", if pause { "Routinewerk gepauzeerd" } else { "Routinewerk weer toegestaan" }, "Automatische schrijfacties naar webwinkels")
}

/// Wat verandert er (voor de grenzen van een routineregel).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Change {
    Price { old: Option<Cents>, new: Cents },
    Stock { old: i64, new: i64 },
    Status,
}

fn routine_today(conn: &Connection, agent_id: &str, action: &str) -> Result<i64, String> {
    conn.query_row(
        "SELECT COUNT(*) FROM business_ops WHERE agent_id = ?1 AND action = ?2 AND routine = 1 AND created_at >= ?3",
        params![agent_id, action, local_day_start()],
        |r| r.get(0),
    )
    .map_err(err)
}

/// Mag dit als routine (zonder wachtende kaart)? `Ok(reden)` of `Err(waarom niet)`.
pub fn routine_reason(conn: &Connection, paths: &Paths, agent_id: &str, action: &str, change: Change) -> Result<Result<String, String>, String> {
    if emergency_active(paths) {
        return Ok(Err("noodstop actief".into()));
    }
    if paused(conn)? {
        return Ok(Err("routinewerk staat op pauze".into()));
    }
    let agent = crate::agents::get(conn, agent_id)?;
    let level = crate::agentconfig::autonomy(conn, agent_id)?;
    if level < 3 {
        return Ok(Err(format!("autonomie van {} is {level}; routinewerk kan vanaf 3 (Zelfstandig)", agent.name)));
    }
    if !crate::agentconfig::permits(conn, agent_id, "winkel", "schrijven")? {
        return Ok(Err(format!("{} heeft geen recht \"winkel: schrijven\"", agent.name)));
    }
    let Some(r) = rule(conn, agent_id, action)?.filter(|r| r.enabled) else {
        return Ok(Err(format!("geen routineregel aan voor \"{}\"", label(action))));
    };
    if routine_today(conn, agent_id, action)? >= r.max_per_day {
        return Ok(Err(format!("daggrens van {} routineacties bereikt", r.max_per_day)));
    }
    let why = match change {
        Change::Price { old: None, .. } => return Ok(Err("huidige prijs onbekend".into())),
        Change::Price { old: Some(old), new } => {
            if old <= 0 || new <= 0 {
                return Ok(Err("prijs van 0 is nooit routine".into()));
            }
            let pct = ((new - old).abs() * 100 + old - 1) / old;
            if pct > r.max_change_pct {
                return Ok(Err(format!("prijswijziging van {pct}% is meer dan jouw grens van {}%", r.max_change_pct)));
            }
            format!("prijs ±{pct}% (grens {}%)", r.max_change_pct)
        }
        Change::Stock { old, new } => {
            let d = (new - old).abs();
            if d > r.max_qty_delta {
                return Ok(Err(format!("voorraadwijziging van {d} stuks is meer dan jouw grens van {}", r.max_qty_delta)));
            }
            format!("voorraad ±{d} (grens {})", r.max_qty_delta)
        }
        Change::Status => "publiceren/concept is aangezet als routine".into(),
    };
    Ok(Ok(why))
}

/// Uitkomst van een bedrijfsactie klaarzetten.
#[derive(Clone, Debug, Serialize)]
pub struct Proposed {
    pub action: apps::Action,
    /// Waarom het geen routine is (dan wacht het op de gebruiker); None = routine.
    pub waits_because: Option<String>,
}

/// Minimale afkoeltijd voor een al afgeronde (`gedaan`) wijziging met dezelfde sleutel:
/// voorkomt dubbele uitvoering op opeenvolgende rondes vóór een nieuwe synchronisatie, maar
/// maakt een latere terugdraai- of herhaalactie (bijv. prijs terugzetten) wel weer mogelijk.
const DONE_DEDUP_SECS: i64 = 15 * 60;

fn done_dedup_expired(created_at: &str) -> bool {
    chrono::DateTime::parse_from_rfc3339(created_at)
        .map(|t| (chrono::Utc::now() - t.with_timezone(&chrono::Utc)).num_seconds() >= DONE_DEDUP_SECS)
        .unwrap_or(false)
}

/// Zet een bedrijfsactie klaar: routine (meteen uitvoeren in de volgende ronde) of wachten op de
/// gebruiker. Weigert dezelfde wijziging een tweede keer (`op_key`) zolang die actief, onzeker of
/// net afgerond is.
#[allow(clippy::too_many_arguments)]
pub fn propose(conn: &Connection, paths: &Paths, agent_id: &str, action: &str, app: &str, kind: &str, title: &str, detail: &str, payload: &Value, change: Change, op_key: &str) -> Result<Proposed, String> {
    // Eerdere actie met dezelfde sleutel?
    let mut replace_expired_done = false;
    if let Some((prev, created_at)) = conn
        .query_row("SELECT action_id, created_at FROM business_ops WHERE op_key = ?1", [op_key], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))
        .optional()
        .map_err(err)?
    {
        match apps::get_action(conn, prev) {
            Ok(a) if a.status == "mislukt" || a.status == "afgewezen" => {
                conn.execute("DELETE FROM business_ops WHERE op_key = ?1", [op_key]).map_err(err)?;
            }
            Ok(a) if a.status == "gedaan" && done_dedup_expired(&created_at) => {
                // Pas verwijderen nadat `routine_reason` de daggrens heeft geteld.
                replace_expired_done = true;
            }
            Ok(a) => return Err(format!("Deze wijziging staat al klaar of is al gedaan (actie #{}, {}); er gebeurt niets dubbel", a.id, a.status)),
            // Een sleutel zonder actie (onderbroken klaarzetten): opnieuw toestaan.
            Err(_) => {
                conn.execute("DELETE FROM business_ops WHERE op_key = ?1", [op_key]).map_err(err)?;
            }
        }
    }
    let reason = routine_reason(conn, paths, agent_id, action, change)?;
    let routine = reason.is_ok();
    if replace_expired_done {
        conn.execute("DELETE FROM business_ops WHERE op_key = ?1", [op_key]).map_err(err)?;
    }
    // Sleutel eerst vastleggen: twee gelijktijdige agents kunnen niet allebei klaarzetten.
    conn.execute(
        "INSERT INTO business_ops (op_key, action_id, agent_id, action, routine, created_at) VALUES (?1, 0, ?2, ?3, ?4, ?5)",
        params![op_key, agent_id, action, routine, now()],
    )
    .map_err(|_| "Deze wijziging wordt al klaargezet; er gebeurt niets dubbel".to_string())?;
    match apps::propose_with(conn, paths, agent_id, app, kind, title, detail, payload, None, reason.as_ref().ok().map(String::as_str)) {
        Ok(a) => {
            conn.execute("UPDATE business_ops SET action_id = ?1 WHERE op_key = ?2", params![a.id, op_key]).map_err(err)?;
            Ok(Proposed { action: a, waits_because: reason.err() })
        }
        Err(e) => {
            conn.execute("DELETE FROM business_ops WHERE op_key = ?1", [op_key]).map_err(err)?;
            Err(e)
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct OpRow {
    pub op_key: String,
    pub agent_id: String,
    pub action: String,
    pub routine: bool,
    pub created_at: String,
    pub title: String,
    pub status: String,
    pub result: Option<String>,
    pub error: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Overview {
    pub paused: bool,
    pub actions: Vec<(String, String)>,
    pub rules: Vec<Rule>,
    pub recent: Vec<OpRow>,
}

pub fn overview(conn: &Connection) -> Result<Overview, String> {
    let mut stmt = conn
        .prepare(
            "SELECT b.op_key, b.agent_id, b.action, b.routine, b.created_at, a.title, a.status, a.result, a.error
             FROM business_ops b JOIN app_actions a ON a.id = b.action_id ORDER BY b.created_at DESC LIMIT 30",
        )
        .map_err(err)?;
    let recent = stmt
        .query_map([], |r| {
            Ok(OpRow { op_key: r.get(0)?, agent_id: r.get(1)?, action: r.get(2)?, routine: r.get(3)?, created_at: r.get(4)?, title: r.get(5)?, status: r.get(6)?, result: r.get(7)?, error: r.get(8)? })
        })
        .map_err(err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(err)?;
    Ok(Overview { paused: paused(conn)?, actions: ACTIONS.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect(), rules: rules(conn)?, recent })
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::agentconfig;
    use crate::apps::tests::setup;

    /// Agent op autonomie `level` met recht winkel: lezen + schrijven.
    pub fn grant(conn: &Connection, p: &Paths, agent: &str, level: u8) {
        let mut cfg = agentconfig::get(conn, agent).unwrap().config;
        cfg.autonomy = level;
        cfg.tools.insert("winkel".into(), vec!["lezen".into(), "schrijven".into()]);
        agentconfig::save(conn, p, agent, &cfg, agentconfig::USER, "test").unwrap();
    }

    pub fn enable(conn: &Connection, p: &Paths, agent: &str, action: &str) {
        set_rule(conn, p, &Rule { agent_id: agent.into(), action: action.into(), enabled: true, max_change_pct: 10, max_qty_delta: 20, max_per_day: 2, updated_at: String::new() }).unwrap();
    }

    #[test]
    fn routine_alleen_als_alles_klopt() {
        let (_d, p, conn) = setup();
        let ch = Change::Price { old: Some(1000), new: 1050 };
        // Standaard: niets is routine.
        let why = routine_reason(&conn, &p, "shopify", PRIJS, ch).unwrap().unwrap_err();
        assert!(why.contains("autonomie"), "{why}");
        grant(&conn, &p, "shopify", 3);
        assert!(routine_reason(&conn, &p, "shopify", PRIJS, ch).unwrap().unwrap_err().contains("geen routineregel"));
        enable(&conn, &p, "shopify", PRIJS);
        assert!(routine_reason(&conn, &p, "shopify", PRIJS, ch).unwrap().is_ok());
        // Grenzen.
        assert!(routine_reason(&conn, &p, "shopify", PRIJS, Change::Price { old: Some(1000), new: 1200 }).unwrap().unwrap_err().contains("20%"));
        assert!(routine_reason(&conn, &p, "shopify", PRIJS, Change::Price { old: None, new: 1200 }).unwrap().is_err());
        assert!(routine_reason(&conn, &p, "shopify", PRIJS, Change::Price { old: Some(1000), new: 0 }).unwrap().is_err());
        // Andere actie heeft een eigen regel.
        assert!(routine_reason(&conn, &p, "shopify", VOORRAAD, Change::Stock { old: 5, new: 6 }).unwrap().is_err());
        enable(&conn, &p, "shopify", VOORRAAD);
        assert!(routine_reason(&conn, &p, "shopify", VOORRAAD, Change::Stock { old: 5, new: 25 }).unwrap().is_ok());
        assert!(routine_reason(&conn, &p, "shopify", VOORRAAD, Change::Stock { old: 5, new: 26 }).unwrap().unwrap_err().contains("21 stuks"));
        // Pauze en noodstop gaan altijd voor.
        set_paused(&conn, &p, true).unwrap();
        assert!(routine_reason(&conn, &p, "shopify", PRIJS, ch).unwrap().unwrap_err().contains("pauze"));
        set_paused(&conn, &p, false).unwrap();
        crate::store::set_emergency_stop(&p, true, "test").unwrap();
        assert!(routine_reason(&conn, &p, "shopify", PRIJS, ch).unwrap().unwrap_err().contains("noodstop"));
    }

    #[test]
    fn regels_alleen_binnen_grenzen() {
        let (_d, p, conn) = setup();
        let mut r = Rule { agent_id: "shopify".into(), action: PRIJS.into(), enabled: true, max_change_pct: 60, max_qty_delta: 5, max_per_day: 5, updated_at: String::new() };
        assert!(set_rule(&conn, &p, &r).unwrap_err().contains("50"));
        r.max_change_pct = 5;
        r.action = "shopify.verwijderen".into();
        assert!(set_rule(&conn, &p, &r).unwrap_err().contains("Onbekende"));
        r.action = PRIJS.into();
        assert!(set_rule(&conn, &p, &r).unwrap().enabled);
    }

    #[test]
    fn zelfde_wijziging_nooit_dubbel_en_routine_telt_per_dag() {
        let (_d, p, conn) = setup();
        grant(&conn, &p, "shopify", 3);
        enable(&conn, &p, "shopify", PRIJS);
        let ch = Change::Price { old: Some(1000), new: 1050 };
        let a = propose(&conn, &p, "shopify", PRIJS, "shopify", "prijs", "Prijs A", "", &serde_json::json!({}), ch, "k1").unwrap();
        assert!(a.waits_because.is_none());
        let ap = crate::approvals::get(&conn, a.action.approval_id).unwrap();
        assert_eq!(ap.status, crate::approvals::AUTOMATISCH);
        assert!(ap.reason.unwrap().starts_with("Routine binnen jouw regels"));
        assert!(propose(&conn, &p, "shopify", PRIJS, "shopify", "prijs", "Prijs A", "", &serde_json::json!({}), ch, "k1").unwrap_err().contains("niets dubbel"));
        // Tweede (andere) routineactie mag nog, de derde niet meer (grens 2 per dag) maar wacht dan op de gebruiker.
        assert!(propose(&conn, &p, "shopify", PRIJS, "shopify", "prijs", "Prijs B", "", &serde_json::json!({}), ch, "k2").unwrap().waits_because.is_none());
        let c = propose(&conn, &p, "shopify", PRIJS, "shopify", "prijs", "Prijs C", "", &serde_json::json!({}), ch, "k3").unwrap();
        assert!(c.waits_because.unwrap().contains("daggrens"));
        assert_eq!(crate::approvals::get(&conn, c.action.approval_id).unwrap().status, crate::approvals::WACHT);
        // Afgewezen → mag opnieuw klaargezet worden.
        crate::approvals::decide(&conn, &p, c.action.approval_id, false, "test").unwrap();
        crate::apps::step(&conn, &p).unwrap();
        assert!(propose(&conn, &p, "shopify", PRIJS, "shopify", "prijs", "Prijs C", "", &serde_json::json!({}), ch, "k3").is_ok());
        let o = overview(&conn).unwrap();
        assert_eq!(o.recent.len(), 3);
        assert!(o.recent.iter().filter(|r| r.routine).count() == 2);
    }

    #[test]
    fn afgeronde_wijziging_mag_na_afkoeltijd_opnieuw_maar_niet_meteen() {
        let (_d, p, conn) = setup();
        grant(&conn, &p, "shopify", 3);
        enable(&conn, &p, "shopify", PRIJS);
        let ch = Change::Price { old: Some(1000), new: 1050 };
        let a = propose(&conn, &p, "shopify", PRIJS, "shopify", "prijs", "Prijs A", "", &serde_json::json!({}), ch, "k-done").unwrap();
        conn.execute("UPDATE app_actions SET status = 'gedaan' WHERE id = ?1", [a.action.id]).unwrap();
        // Meteen daarna (binnen 15 min): nog steeds geblokkeerd.
        assert!(propose(&conn, &p, "shopify", PRIJS, "shopify", "prijs", "Prijs A", "", &serde_json::json!({}), ch, "k-done").unwrap_err().contains("niets dubbel"));
        // Onzekere actie mag ook na afkoeltijd nooit automatisch opnieuw.
        let u = propose(&conn, &p, "shopify", PRIJS, "shopify", "prijs", "Prijs U", "", &serde_json::json!({}), ch, "k-uncertain").unwrap();
        let old_ts = (chrono::Utc::now() - chrono::Duration::minutes(30)).to_rfc3339();
        conn.execute("UPDATE app_actions SET status = 'onzeker' WHERE id = ?1", [u.action.id]).unwrap();
        conn.execute("UPDATE business_ops SET created_at = ?1 WHERE op_key IN ('k-done', 'k-uncertain')", [&old_ts]).unwrap();
        assert!(propose(&conn, &p, "shopify", PRIJS, "shopify", "prijs", "Prijs U", "", &serde_json::json!({}), ch, "k-uncertain").unwrap_err().contains("niets dubbel"));
        // Na 30 minuten mag de afgeronde wijziging wel opnieuw (bijv. prijs terugzetten).
        let again = propose(&conn, &p, "shopify", PRIJS, "shopify", "prijs", "Prijs A", "", &serde_json::json!({}), ch, "k-done").unwrap();
        assert_ne!(again.action.id, a.action.id);
    }
}
