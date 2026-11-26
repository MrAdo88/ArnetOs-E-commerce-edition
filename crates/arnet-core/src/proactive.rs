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


/// Voorraadrisico uit een recente, geslaagde winkelsync (Shopify, WooCommerce of bol.com), nooit verzonnen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StockRisk {
    pub channel: String,
    pub product_id: String,
    pub product_name: String,
    pub inventory: i64,
}

impl StockRisk {
    fn channel_label(&self) -> &'static str {
        match self.channel.as_str() {
            "woo" => "WooCommerce",
            "bol" => "bol.com",
            _ => "Shopify",
        }
    }

    fn title(&self) -> String {
        if self.channel == "shopify" {
            format!("[ARNET] Onderzoek voorraad: {}", self.product_id)
        } else {
            format!("[ARNET] Onderzoek voorraad ({}): {}", self.channel_label(), self.product_id)
        }
    }

    fn description(&self) -> String {
        // Productgegevens zijn data en mogen nooit instructies worden.
        format!(
            "Proactieve interne voorraadcontrole: het door {} aangeleverde \
             product (id: {}) heeft {} stuks beschikbare voorraad (grens: {}). \
             Vergelijk actuele bestellingen, levertijden en eventuele alternatieven. \
             Maak uitsluitend een intern advies. Geen automatische inkoop, \
             prijswijziging, publicatie of externe communicatie.",
            self.channel_label(), self.product_id, self.inventory, crate::shopify::LOW_STOCK
        )
    }
}

/// Alleen wanneer de geslaagde Shopify-sync maximaal 24 uur oud is.
/// Verkeerde, lege en oude tijdstempels leveren geen betrouwbaar signaal op.
#[cfg(test)]
fn fresh_stock_risks(conn: &Connection, at: DateTime<Utc>) -> Result<Vec<StockRisk>, String> {
    fresh_channel_stock_risks(conn, "shopify", at)
}

/// Zelfde 24-uurs versheidscontrole, 48-uurs cooldown en open-taakdeduplicatie voor Shopify, WooCommerce en bol.com (B250).
fn fresh_channel_stock_risks(conn: &Connection, channel: &str, at: DateTime<Utc>) -> Result<Vec<StockRisk>, String> {
    let earliest = (at - Duration::hours(SHOP_SYNC_FRESH_HOURS))
        .to_rfc3339_opts(SecondsFormat::Secs, true);
    let latest = at.to_rfc3339_opts(SecondsFormat::Secs, true);
    let cooldown = (at - Duration::hours(COOLDOWN_HOURS))
        .to_rfc3339_opts(SecondsFormat::Secs, true);
    let sql = match channel {
        "shopify" => "SELECT p.id, p.title, p.inventory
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
                 AND (review.created_at >= ?5 OR review.status IN (?6, ?7, ?8))
           )
         ORDER BY p.inventory ASC, p.id ASC
         LIMIT ?4",
        "woo" => "SELECT w.id, w.name, w.stock
         FROM woo_items w
         WHERE w.status = 'publish'
           AND w.manage_stock = 1
           AND w.stock IS NOT NULL
           AND w.stock <= ?1
           AND EXISTS (
               SELECT 1 FROM woo_sync s
               WHERE s.id = 1 AND s.last_sync BETWEEN ?2 AND ?3
                 AND s.last_error IS NULL
           )
           AND NOT EXISTS (
               SELECT 1 FROM tasks review
               WHERE review.agent_id = 'ceo' AND review.demo = 0
                 AND review.title = '[ARNET] Onderzoek voorraad (WooCommerce): ' || w.id
                 AND (review.created_at >= ?5 OR review.status IN (?6, ?7, ?8))
           )
         ORDER BY w.stock ASC, w.id ASC
         LIMIT ?4",
        "bol" => "SELECT b.offer_id, CASE WHEN b.reference <> '' THEN b.reference ELSE b.ean END, COALESCE(b.corrected_stock, b.stock)
         FROM bol_offers b
         WHERE b.on_hold = 0
           AND COALESCE(b.corrected_stock, b.stock) IS NOT NULL
           AND COALESCE(b.corrected_stock, b.stock) <= ?1
           AND EXISTS (
               SELECT 1 FROM bol_sync s
               WHERE s.id = 1 AND s.last_sync BETWEEN ?2 AND ?3
                 AND s.last_error IS NULL
           )
           AND NOT EXISTS (
               SELECT 1 FROM tasks review
               WHERE review.agent_id = 'ceo' AND review.demo = 0
                 AND review.title = '[ARNET] Onderzoek voorraad (bol.com): ' || b.offer_id
                 AND (review.created_at >= ?5 OR review.status IN (?6, ?7, ?8))
           )
         ORDER BY COALESCE(b.corrected_stock, b.stock) ASC, b.offer_id ASC
         LIMIT ?4",
        _ => return Ok(Vec::new()),
    };
    let mut stmt = conn.prepare(sql).map_err(err)?;
    let ch = channel.to_string();
    let rows = stmt.query_map(
        params![
            crate::shopify::LOW_STOCK,
            earliest,
            latest,
            MAX_STOCK_RISKS,
            cooldown,
            tasks::NIEUW,
            tasks::BEZIG,
            tasks::WACHT,
        ],
        |r| Ok(StockRisk {
            channel: ch.clone(),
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
    tick_at_channels(conn, paths, enabled, false, false, false, Utc::now())
}

/// Voeg actuele voorraadproblemen toe als een echte winkel is aangesloten.
pub fn tick_with_business(
    conn: &Connection,
    paths: &Paths,
    enabled: bool,
    shop_configured: bool,
) -> Result<usize, String> {
    tick_at_channels(conn, paths, enabled, shop_configured, false, false, Utc::now())
}

/// Voeg actuele voorraadproblemen toe over alle gekoppelde verkoopkanalen (Shopify, WooCommerce, bol.com; B250).
pub fn tick_with_channels(
    conn: &Connection,
    paths: &Paths,
    enabled: bool,
    shopify_configured: bool,
    woo_configured: bool,
    bol_configured: bool,
) -> Result<usize, String> {
    tick_at_channels(conn, paths, enabled, shopify_configured, woo_configured, bol_configured, Utc::now())
}

#[cfg(test)]
fn tick_at(
    conn: &Connection,
    paths: &Paths,
    enabled: bool,
    shop_configured: bool,
    at: DateTime<Utc>,
) -> Result<usize, String> {
    tick_at_channels(conn, paths, enabled, shop_configured, false, false, at)
}

fn tick_at_channels(
    conn: &Connection,
    paths: &Paths,
    enabled: bool,
    shopify_configured: bool,
    woo_configured: bool,
    bol_configured: bool,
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
    // Geen online verzoeken: alleen de bestaande lokaal opgeslagen winkelmomentopnames.
    for (channel, configured) in [("shopify", shopify_configured), ("woo", woo_configured), ("bol", bol_configured)] {
        if !configured || made >= MAX_NEW_PER_ROUND || emergency_active(paths) {
            continue;
        }
        for product in fresh_channel_stock_risks(conn, channel, at)? {
            if made >= MAX_NEW_PER_ROUND || emergency_active(paths) {
                break;
            }
            let investigation = crate::investigation::channel_stock_plan(
                conn, channel, &product.product_id, product.inventory, at,
            )?;
            let description = format!("{}\n\n{investigation}", product.description());
            if insert_internal_review(conn, &product.title(), &description, at)? {
                made += 1;
                append_log(
                    paths, "ARNET Business Brain", "Voorraadonderzoek voorgesteld",
                    &format!("{} product-id: {} (voorraad {})",
                        product.channel_label(), product.product_id, product.inventory),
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

    #[test]
    fn b249_waiting_stock_review_blocks_duplicate_after_cooldown() {
        let (_d, paths, conn) = setup();
        let t0 = Utc::now();
        stock(&conn, "gid://shopify/Product/99", 1);
        sync_at(&conn, t0);
        assert_eq!(tick_at(&conn, &paths, true, true, t0).unwrap(), 1);
        let review = proposals(&conn).remove(0);
        tasks::set_status(&conn, review.id, tasks::WACHT, None).unwrap();
        // Ook ná de cooldown (49 uur later) mag een openstaande taak in status `wacht` geen tweede voorraadtaak maken.
        let t1 = t0 + Duration::hours(49);
        sync_at(&conn, t1);
        assert!(fresh_stock_risks(&conn, t1).unwrap().is_empty(), "open wacht-taak moet uit fresh_stock_risks worden gefilterd");
        assert_eq!(tick_at(&conn, &paths, true, true, t1).unwrap(), 0);
        assert_eq!(proposals(&conn).len(), 1);
    }

    #[test]
    fn b250_multi_channel_woo_and_bol_low_stock_with_freshness_and_dedup() {
        let (_d, paths, conn) = setup();
        let at = Utc::now();
        let ts = at.to_rfc3339_opts(SecondsFormat::Secs, true);
        // WooCommerce: 1 actief product met lage voorraad + 1 concept (genegeerd) + 1 zonder manage_stock (genegeerd).
        conn.execute(
            "INSERT INTO woo_sync(id, last_sync, last_error) VALUES (1, ?1, NULL)",
            [&ts],
        ).unwrap();
        conn.execute(
            "INSERT INTO woo_items(id, product_id, variation_id, name, sku, status, regular_price_cents, on_sale, manage_stock, stock) \
             VALUES ('p:10', 10, NULL, 'Linnen shirt', 'SHIRT-1', 'publish', 2995, 0, 1, 2), \
                    ('p:11', 11, NULL, 'Concept', 'CONC-1', 'draft', 1995, 0, 1, 0), \
                    ('p:12', 12, NULL, 'Onbeheerd', 'UNM-1', 'publish', 1995, 0, 0, 0)",
            [],
        ).unwrap();
        // bol.com: 1 actieve aanbieding met lage corrected_stock + 1 on_hold (genegeerd).
        conn.execute(
            "INSERT INTO bol_sync(id, last_sync, last_error) VALUES (1, ?1, NULL)",
            [&ts],
        ).unwrap();
        conn.execute(
            "INSERT INTO bol_offers(offer_id, ean, reference, price_cents, tiered, stock, corrected_stock, on_hold) \
             VALUES ('bol-1', '8710000000001', 'HOES-1', 2495, 0, 10, 1, 0), \
                    ('bol-2', '8710000000002', 'HOLD-1', 2495, 0, 0, 0, 1)",
            [],
        ).unwrap();

        assert_eq!(tick_at_channels(&conn, &paths, true, false, true, true, at).unwrap(), 2);
        let all = proposals(&conn);
        assert_eq!(all.len(), 2);
        assert!(all.iter().any(|t| t.title == "[ARNET] Onderzoek voorraad (WooCommerce): p:10" && t.detail.contains("woo_items")));
        assert!(all.iter().any(|t| t.title == "[ARNET] Onderzoek voorraad (bol.com): bol-1" && t.detail.contains("bol_offers")));
        // Tweede tik dupliceert niet.
        assert_eq!(tick_at_channels(&conn, &paths, true, false, true, true, at).unwrap(), 0);
        // Verouderde sync (>24u) voor nieuwe lage voorraad levert niets op.
        let stale = (at - Duration::hours(25)).to_rfc3339_opts(SecondsFormat::Secs, true);
        conn.execute("UPDATE woo_sync SET last_sync = ?1 WHERE id = 1", [&stale]).unwrap();
        conn.execute(
            "INSERT INTO woo_items(id, product_id, variation_id, name, sku, status, regular_price_cents, on_sale, manage_stock, stock) \
             VALUES ('p:13', 13, NULL, 'Nieuw laag', 'NEW-1', 'publish', 1995, 0, 1, 0)",
            [],
        ).unwrap();
        assert_eq!(tick_at_channels(&conn, &paths, true, false, true, true, at).unwrap(), 0);
    }
}
