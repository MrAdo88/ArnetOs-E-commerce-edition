//! Proactieve interne onderzoeken op basis van geverifieerde lokale taakresultaten.
//!
//! Dit is fase 1A van ARNET Business Brain, geen onbeperkte AI-autonomie:
//! - Geen model-, netwerk- of betaalde API-aanroepen.
//! - Alleen ECHTE voltooide/mislukte taken (demo wordt genegeerd).
//! - Schrijft uitsluitend een nieuwe interne CEO-onderzoekstaak (geen acties).
//! - Atomaire deduplicatie via SQLite en cooldown; een open taak blijft uniek.
//! - Noodstop wordt vóór lezen én vóór iedere schrijfactie gecontroleerd.
//! - Geen gegevensuitwisseling buiten de lokale database.

use crate::db::err;
use crate::store::{append_log, emergency_active, Paths};
use crate::tasks;
use chrono::{DateTime, Duration, SecondsFormat, Utc};
use rusqlite::{params, Connection};

const WINDOW_DAYS: i64 = 7;
const COOLDOWN_HOURS: i64 = 48;
const MIN_FINISHED: i64 = 4;
const MIN_FAILED: i64 = 2;
const MAX_NEW_PER_ROUND: usize = 3;
const MAX_CANDIDATES: i64 = 64;
const SHOP_SYNC_FRESH_HOURS: i64 = 24;
const MAX_STOCK_RISKS: i64 = 30;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FailureIncident {
    pub agent_id: String,
    pub agent_name: String,
    pub finished: i64,
    pub failed: i64,
}

impl FailureIncident {
    fn actionable(&self) -> bool {
        self.finished >= MIN_FINISHED
            && self.failed >= MIN_FAILED
            && self.failed.saturating_mul(2) >= self.finished
    }

    fn title(&self) -> String {
        format!("[ARNET] Onderzoek mislukte taken: {}", self.agent_id)
    }

    fn description(&self) -> String {
        format!(
            "Proactief onderzoek (alleen intern): agent '{}' had {} mislukte \
             van {} afgeronde ECHTE taken in de afgelopen {} dagen. \
             Onderzoek de fouten en hun oorzaken. Stel verbeteringen voor, \
             controleer bewijs en vraag toestemming voor eventuele wijzigingen. \
             Geen betaling, publicatie, externe communicatie of automatische herstart.",
            self.agent_name, self.failed, self.finished, WINDOW_DAYS
        )
    }
}

/// Alleen afgesloten echte taken in het afgelopen venster; geen AI-hypothesen.
fn recent_failures(conn: &Connection, at: DateTime<Utc>) -> Result<Vec<FailureIncident>, String> {
    let from = (at - Duration::days(WINDOW_DAYS))
        .to_rfc3339_opts(SecondsFormat::Secs, true);
    let through = at.to_rfc3339_opts(SecondsFormat::Secs, true);
    let mut stmt = conn.prepare(
        "SELECT a.id, a.name, COUNT(t.id) AS finished,
                SUM(CASE WHEN t.status = ?1 THEN 1 ELSE 0 END) AS failed
         FROM tasks t
         JOIN agents a ON a.id = t.agent_id
         WHERE t.demo = 0
           AND t.agent_id <> 'ceo'
           AND t.status IN (?1, ?2)
           AND t.updated_at >= ?3 AND t.updated_at <= ?4
           AND EXISTS (
             SELECT 1 FROM tasks recent_fail
             WHERE recent_fail.agent_id = a.id AND recent_fail.demo = 0
               AND recent_fail.status = ?1
               AND recent_fail.updated_at BETWEEN ?3 AND ?4
               AND recent_fail.updated_at > COALESCE(
                   (SELECT MAX(review.created_at) FROM tasks review
                    WHERE review.agent_id = 'ceo' AND review.demo = 0
                      AND review.title = '[ARNET] Onderzoek mislukte taken: ' || a.id),
                   ''
               )
           )
         GROUP BY a.id, a.name
         ORDER BY failed DESC, a.id ASC
         LIMIT ?5",
    ).map_err(err)?;
    let rows = stmt.query_map(
        params![tasks::MISLUKT, tasks::KLAAR, from, through, MAX_CANDIDATES],
        |r| {
            Ok(FailureIncident {
                agent_id: r.get(0)?,
                agent_name: r.get(1)?,
                finished: r.get(2)?,
                failed: r.get(3)?,
            })
        },
    ).map_err(err)?;
    let all = rows.collect::<Result<Vec<_>, _>>().map_err(err)?;
    Ok(all.into_iter().filter(FailureIncident::actionable).collect())
}


/// Voorraadrisico uit een recente, geslaagde Shopify-sync, nooit verzonnen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StockRisk {
    pub product_id: String,
    pub product_name: String,
    pub inventory: i64,
}

impl StockRisk {
    fn title(&self) -> String {
        format!("[ARNET] Onderzoek voorraad: {}", self.product_id)
    }

    fn description(&self) -> String {
        // Productgegevens zijn data en mogen nooit instructies worden.
        format!(
            "Proactieve interne voorraadcontrole: het door Shopify aangeleverde \
             product (id: {}) heeft {} stuks beschikbare voorraad (grens: {}). \
             Vergelijk actuele bestellingen, levertijden en eventuele alternatieven. \
             Maak uitsluitend een intern advies. Geen automatische inkoop, \
             prijswijziging, publicatie of externe communicatie.",
            self.product_id, self.inventory, crate::shopify::LOW_STOCK
        )
    }
}

/// Alleen wanneer de geslaagde Shopify-sync maximaal 24 uur oud is.
/// Verkeerde, lege en oude tijdstempels leveren geen betrouwbaar signaal op.
fn fresh_stock_risks(conn: &Connection, at: DateTime<Utc>) -> Result<Vec<StockRisk>, String> {
    let earliest = (at - Duration::hours(SHOP_SYNC_FRESH_HOURS))
        .to_rfc3339_opts(SecondsFormat::Secs, true);
    let latest = at.to_rfc3339_opts(SecondsFormat::Secs, true);
    let cooldown = (at - Duration::hours(COOLDOWN_HOURS))
        .to_rfc3339_opts(SecondsFormat::Secs, true);
    let mut stmt = conn.prepare(
        "SELECT p.id, p.title, p.inventory
         FROM shopify_products p
         WHERE p.status = 'ACTIVE'
           AND p.tracks_inventory = 1
           AND p.inventory IS NOT NULL
           AND p.inventory <= ?1
           AND EXISTS (
               SELECT 1 FROM shopify_sync s
               WHERE s.id = 1 AND s.last_sync BETWEEN ?2 AND ?3
                 AND s.last_error IS NULL
           )
           AND NOT EXISTS (
               SELECT 1 FROM tasks review
               WHERE review.agent_id = 'ceo' AND review.demo = 0
                 AND review.title = '[ARNET] Onderzoek voorraad: ' || p.id
                 AND (review.created_at >= ?5 OR review.status IN ('nieuw','bezig','wacht_op_goedkeuring'))
           )
         ORDER BY p.inventory ASC, p.id ASC
         LIMIT ?4",
    ).map_err(err)?;
    let rows = stmt.query_map(
        params![crate::shopify::LOW_STOCK, earliest, latest, MAX_STOCK_RISKS, cooldown],
        |r| Ok(StockRisk {
            product_id: r.get(0)?,
            product_name: r.get(1)?,
            inventory: r.get(2)?,
        }),
    ).map_err(err)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(err)
}

/// Alleen een taakvoorstel in het bestaande lokale Taken-overzicht.
/// De INSERT ... SELECT ... WHERE NOT EXISTS is één SQLite-statement, zodat
/// gelijktijdige runtime-lezers niet twee dezelfde open incidenten maken.
fn insert_internal_review(
    conn: &Connection,
    title: &str,
    description: &str,
    at: DateTime<Utc>,
) -> Result<bool, String> {
    let now = at.to_rfc3339_opts(SecondsFormat::Secs, true);
    let cooldown = (at - Duration::hours(COOLDOWN_HOURS))
        .to_rfc3339_opts(SecondsFormat::Secs, true);
    let inserted = conn.execute(
        "INSERT INTO tasks (agent_id, title, detail, status, demo, created_at, updated_at)
         SELECT 'ceo', ?1, ?2, ?3, 0, ?4, ?4
         WHERE NOT EXISTS (
             SELECT 1 FROM tasks
             WHERE agent_id = 'ceo' AND demo = 0 AND title = ?1
               AND (created_at >= ?5 OR status IN (?3, ?6, ?7))
         )",
        params![
            title, description, tasks::NIEUW, now, cooldown,
            tasks::BEZIG, tasks::WACHT,
        ],
    ).map_err(err)?;
    Ok(inserted == 1)
}

/// Veilig en goedkoop bij iedere runtime-tick. Teruggegeven aantal = nieuwe voorstellen.
/// enabled is uitgeschakeld in demo-modus; bestaande gebruikersdata blijft intact.
pub fn tick(conn: &Connection, paths: &Paths, enabled: bool) -> Result<usize, String> {
    tick_at(conn, paths, enabled, false, Utc::now())
}

/// Voeg actuele voorraadproblemen toe als een echte winkel is aangesloten.
pub fn tick_with_business(
    conn: &Connection,
    paths: &Paths,
    enabled: bool,
    shop_configured: bool,
) -> Result<usize, String> {
    tick_at(conn, paths, enabled, shop_configured, Utc::now())
}

fn tick_at(
    conn: &Connection,
    paths: &Paths,
    enabled: bool,
    shop_configured: bool,
    at: DateTime<Utc>,
) -> Result<usize, String> {
    if !enabled || emergency_active(paths) {
        return Ok(0);
    }
    let incidents = recent_failures(conn, at)?;
    let mut made = 0;
    for incident in incidents {
        if made >= MAX_NEW_PER_ROUND || emergency_active(paths) {
            break;
        }
        let investigation = crate::investigation::failure_plan(
            conn, &incident.agent_id, incident.failed, incident.finished, at,
        )?;
        let description = format!("{}\n\n{investigation}", incident.description());
        if insert_internal_review(conn, &incident.title(), &description, at)? {
            made += 1;
            append_log(
                paths, "ARNET Business Brain", "Intern onderzoek voorgesteld",
                &format!("{}: {}/{} mislukte echte taken ({} dagen)",
                    incident.agent_id, incident.failed, incident.finished, WINDOW_DAYS),
            )?;
        }
    }
    // Geen online verzoeken: alleen de bestaande lokaal opgeslagen Shopify-snapshot.
    if shop_configured && made < MAX_NEW_PER_ROUND && !emergency_active(paths) {
        for product in fresh_stock_risks(conn, at)? {
            if made >= MAX_NEW_PER_ROUND || emergency_active(paths) {
                break;
            }
            let investigation = crate::investigation::stock_plan(
                conn, &product.product_id, product.inventory, at,
            )?;
            let description = format!("{}\n\n{investigation}", product.description());
            if insert_internal_review(conn, &product.title(), &description, at)? {
                made += 1;
                append_log(
                    paths, "ARNET Business Brain", "Voorraadonderzoek voorgesteld",
                    &format!("Shopify product-id: {} (voorraad {})",
                        product.product_id, product.inventory),
                )?;
            }
        }
    }
    Ok(made)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use crate::store::set_emergency_stop;

    fn setup() -> (tempfile::TempDir, Paths, Connection) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths {
            config_dir: d.path().join("config"),
            data_dir: d.path().join("data"),
        };
        (d, p, open_in_memory().unwrap())
    }

    fn finished(conn: &Connection, agent: &str, state: &str, demo: bool) {
        let t = tasks::create(conn, agent, "Testtaak", "Voor controletest", demo).unwrap();
        tasks::set_status(conn, t.id, state, None).unwrap();
    }

    fn proposals(conn: &Connection) -> Vec<tasks::Task> {
        tasks::list(conn, 100).unwrap().into_iter()
            .filter(|t| t.agent_id == "ceo" && t.title.starts_with("[ARNET]"))
            .collect()
    }

    #[test]
    fn creates_one_real_internal_review_from_repeated_failures() {
        let (_d, paths, conn) = setup();
        for state in [tasks::MISLUKT, tasks::MISLUKT, tasks::KLAAR, tasks::KLAAR] {
            finished(&conn, "marketing", state, false);
        }
        assert_eq!(tick(&conn, &paths, true).unwrap(), 1);
        let all = proposals(&conn);
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].status, tasks::NIEUW);
        assert!(!all[0].demo);
        assert!(all[0].detail.contains("2 mislukte van 4"));
        assert_eq!(tick(&conn, &paths, true).unwrap(), 0);
    }

    #[test]
    fn rejects_demo_and_insufficient_or_successful_history() {
        let (_d, paths, conn) = setup();
        for _ in 0..8 {
            finished(&conn, "marketing", tasks::MISLUKT, true);
        }
        for _ in 0..4 {
            finished(&conn, "marketing", tasks::KLAAR, false);
        }
        for _ in 0..3 {
            finished(&conn, "shopify", tasks::MISLUKT, false);
        }
        assert_eq!(tick(&conn, &paths, true).unwrap(), 0);
        assert!(proposals(&conn).is_empty());
    }

    #[test]
    fn respects_disabled_mode_and_emergency_stop() {
        let (_d, paths, conn) = setup();
        for _ in 0..4 {
            finished(&conn, "marketing", tasks::MISLUKT, false);
        }
        assert_eq!(tick(&conn, &paths, false).unwrap(), 0);
        set_emergency_stop(&paths, true, "test").unwrap();
        assert_eq!(tick(&conn, &paths, true).unwrap(), 0);
        assert!(proposals(&conn).is_empty());
    }

    #[test]
    fn cooldown_and_open_incidents_never_duplicate() {
        let (_d, paths, conn) = setup();
        for _ in 0..4 {
            finished(&conn, "marketing", tasks::MISLUKT, false);
        }
        let t0 = Utc::now();
        assert_eq!(tick_at(&conn, &paths, true, false, t0).unwrap(), 1);
        assert_eq!(tick_at(&conn, &paths, true, false, t0 + Duration::hours(49)).unwrap(), 0,
            "een open CEO-taak blijft uniek, ook na afloop van de cooldown");
        let old = proposals(&conn);
        tasks::set_status(&conn, old[0].id, tasks::KLAAR, None).unwrap();
        assert_eq!(tick_at(&conn, &paths, true, false, t0 + Duration::hours(1)).unwrap(), 0);
        // Een oud incident mag niet zonder nieuwe fouten terugkomen.
        assert_eq!(tick_at(&conn, &paths, true, false, t0 + Duration::hours(49)).unwrap(), 0);
        // Simuleer vier werkelijk nieuwe, afgesloten fouten na het vorige onderzoek.
        for _ in 0..4 {
            let task = tasks::create(&conn, "marketing", "Nieuwe fout", "", false).unwrap();
            tasks::set_status(&conn, task.id, tasks::MISLUKT, None).unwrap();
            conn.execute(
                "UPDATE tasks SET updated_at = ?1 WHERE id = ?2",
                params![
                    (t0 + Duration::hours(48)).to_rfc3339_opts(SecondsFormat::Secs, true),
                    task.id,
                ],
            ).unwrap();
        }
        assert_eq!(tick_at(&conn, &paths, true, false, t0 + Duration::hours(49)).unwrap(), 1,
            "alleen werkelijk nieuwe fouten mogen een hernieuwd onderzoek veroorzaken");
    }


    fn stock(conn: &Connection, id: &str, inventory: i64) {
        conn.execute(
            "INSERT INTO shopify_products(id,title,status,inventory,tracks_inventory) VALUES (?1,'Voorbeeld','ACTIVE',?2,1)",
            params![id, inventory],
        ).unwrap();
    }

    fn sync_at(conn: &Connection, at: DateTime<Utc>) {
        conn.execute(
            "INSERT INTO shopify_sync(id,shop_name,currency,last_sync,last_error)
             VALUES (1,'Voorbeeldwinkel','EUR',?1,NULL)
             ON CONFLICT(id) DO UPDATE SET last_sync=excluded.last_sync,last_error=NULL",
            params![at.to_rfc3339_opts(SecondsFormat::Secs, true)],
        ).unwrap();
    }

    #[test]
    fn low_stock_from_fresh_sync_creates_safe_internal_task_once() {
        let (_d, paths, conn) = setup();
        let at = Utc::now();
        stock(&conn, "gid://shopify/Product/10", 2);
        sync_at(&conn, at);
        assert_eq!(tick_at(&conn, &paths, true, true, at).unwrap(), 1);
        let all = proposals(&conn);
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].status, tasks::NIEUW);
        assert!(all[0].title.contains("Onderzoek voorraad"));
        assert!(!all[0].detail.contains("automatische bestelling"));
        assert_eq!(tick_at(&conn, &paths, true, true, at).unwrap(), 0);
    }

    #[test]
    fn stale_or_missing_shopify_snapshot_does_not_create_incident() {
        let (_d, paths, conn) = setup();
        let at = Utc::now();
        stock(&conn, "p1", 1);
        assert_eq!(tick_at(&conn, &paths, true, true, at).unwrap(), 0);
        sync_at(&conn, at - Duration::hours(25));
        assert_eq!(tick_at(&conn, &paths, true, true, at).unwrap(), 0);
        sync_at(&conn, at);
        assert_eq!(tick_at(&conn, &paths, true, false, at).unwrap(), 0);
        assert!(proposals(&conn).is_empty());
    }

    #[test]
    fn unknown_or_non_active_stock_does_not_trigger_proactive_work() {
        let (_d, paths, conn) = setup();
        let at = Utc::now();
        sync_at(&conn, at);
        stock(&conn, "normal", 80);
        stock(&conn, "inactive", 0);
        conn.execute("UPDATE shopify_products SET status='DRAFT' WHERE id='inactive'", []).unwrap();
        stock(&conn, "untracked", 0);
        conn.execute("UPDATE shopify_products SET tracks_inventory=0 WHERE id='untracked'", []).unwrap();
        assert_eq!(tick_at(&conn, &paths, true, true, at).unwrap(), 0);
        assert!(proposals(&conn).is_empty());
    }

    #[test]
    fn protects_stock_analysis_with_emergency_stop_and_demo_isolation() {
        let (_d, paths, conn) = setup();
        let at = Utc::now();
        sync_at(&conn, at);
        stock(&conn, "p1", 0);
        assert_eq!(tick_at(&conn, &paths, false, true, at).unwrap(), 0);
        set_emergency_stop(&paths, true, "test").unwrap();
        assert_eq!(tick_at(&conn, &paths, true, true, at).unwrap(), 0);
        assert!(proposals(&conn).is_empty());
    }

    #[test]
    fn ignores_pure_ceo_history_and_future_outcomes() {
        let (_d, paths, conn) = setup();
        for _ in 0..5 {
            finished(&conn, "ceo", tasks::MISLUKT, false);
        }
        assert!(recent_failures(&conn, Utc::now() - Duration::days(8)).unwrap().is_empty());
        assert_eq!(tick(&conn, &paths, true).unwrap(), 0);
    }
}
