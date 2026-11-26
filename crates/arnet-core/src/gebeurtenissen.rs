//! Gebeurtenissen die zelf werk starten (B329, eindtest G "zelfstandig na een gebeurtenis").
//!
//! De gebruiker zet vooraf aan: "als een product bijna op raakt, zet dan het team erop". Na nieuwe winkelgegevens
//! kijkt de agent-runtime naar het aanvulvoorstel (`aanvullen`) en start per product de ingebouwde werkstroom
//! "Winkeltaak met het team" (B328) via de gewone Task Commander. Daarna gelden de gewone regels: elke agent houdt
//! zijn eigen rechten, een winkelwijziging wacht op goedkeuring of gaat als routine binnen de grenzen van de
//! gebruiker (B204), en de noodstop stopt alles.
//!
//! Veiligheid:
//! - standaard **uit**; alleen de gebruiker zet het aan;
//! - **nooit dubbel**: per product hooguit één keer per `REPEAT_DAYS` dagen;
//! - hooguit `max_per_day` starts per (lokale) dag, ingesteld door de gebruiker (1–10);
//! - niets starten bij noodstop of als winkelacties op pauze staan;
//! - alles in het actielogboek ("Gebeurtenis");
//! - het team krijgt de opdracht géén hoger voorraadaantal te zetten zonder echte nieuwe voorraad (anders verkoopt
//!   de winkel wat er niet is); bijbestellen doet de gebruiker zelf;
//! - eerst claimen, dan starten: een product dat niet kon starten, telt ook als "geprobeerd" (`root_id` 0, met de
//!   fout), zodat het logboek niet elke ronde volloopt en de andere producten wel aan de beurt komen.

use crate::store::{append_log, emergency_active, now, Paths};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;

fn err(e: rusqlite::Error) -> String {
    e.to_string()
}

pub const LAGE_VOORRAAD: &str = "lage_voorraad";
/// De werkstroom die een gebeurtenis start (ingebouwd, `data/werkstromen.json`).
pub const WORKFLOW: &str = "ingebouwd:winkeltaak-team";
/// Hetzelfde product start hooguit één keer per zoveel dagen een werkstroom.
pub const REPEAT_DAYS: i64 = 7;
pub const DEFAULT_MAX_PER_DAY: i64 = 3;
const ACTOR: &str = "Gebeurtenis";

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Config {
    pub enabled: bool,
    pub max_per_day: i64,
    pub updated_at: Option<String>,
}

/// Eén keer dat een gebeurtenis werk startte.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct EventRun {
    pub id: i64,
    pub kind: String,
    /// Waar het over gaat (bij lage voorraad: de Shopify-variant).
    pub subject: String,
    pub name: String,
    /// De hoofdopdracht van de gestarte werkstroom; 0 = niet gestart (zie `error`).
    pub root_id: i64,
    pub started_at: String,
    pub error: Option<String>,
}

pub fn config(conn: &Connection) -> Result<Config, String> {
    Ok(conn
        .query_row("SELECT enabled, max_per_day, updated_at FROM event_triggers WHERE kind = ?1", [LAGE_VOORRAAD], |r| {
            Ok(Config { enabled: r.get(0)?, max_per_day: r.get(1)?, updated_at: r.get(2)? })
        })
        .optional()
        .map_err(err)?
        .unwrap_or(Config { enabled: false, max_per_day: DEFAULT_MAX_PER_DAY, updated_at: None }))
}

pub fn set_config(conn: &Connection, paths: &Paths, enabled: bool, max_per_day: i64) -> Result<Config, String> {
    // Uitzetten lukt altijd; een ongeldig aantal houdt dan het bewaarde aantal.
    let max_per_day = if (1..=10).contains(&max_per_day) {
        max_per_day
    } else if enabled {
        return Err("Hooguit 1 tot 10 keer per dag".into());
    } else {
        config(conn)?.max_per_day
    };
    conn.execute(
        "INSERT INTO event_triggers (kind, enabled, max_per_day, updated_at) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(kind) DO UPDATE SET enabled = ?2, max_per_day = ?3, updated_at = ?4",
        params![LAGE_VOORRAAD, enabled, max_per_day, now()],
    )
    .map_err(err)?;
    append_log(
        paths,
        crate::agentconfig::USER,
        if enabled { "Gebeurtenis aangezet" } else { "Gebeurtenis uitgezet" },
        &format!("Bij lage voorraad het team inzetten (hooguit {max_per_day} per dag)"),
    )?;
    config(conn)
}

pub fn recent(conn: &Connection, limit: usize) -> Result<Vec<EventRun>, String> {
    let mut stmt = conn.prepare("SELECT id, kind, subject, name, root_id, started_at, error FROM event_runs ORDER BY id DESC LIMIT ?1").map_err(err)?;
    let rows = stmt
        .query_map([limit as i64], |r| Ok(EventRun { id: r.get(0)?, kind: r.get(1)?, subject: r.get(2)?, name: r.get(3)?, root_id: r.get(4)?, started_at: r.get(5)?, error: r.get(6)? }))
        .map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

/// De winkeltaak voor één product dat bijna op is (alleen echte cijfers uit het aanvulvoorstel).
fn task_text(s: &crate::aanvullen::Suggestion) -> String {
    let sku = s.sku.as_deref().filter(|k| !k.trim().is_empty()).map(|k| format!(" (SKU {k})")).unwrap_or_default();
    let state = if s.stock <= 0 {
        format!("is op in Shopify ({} op voorraad)", s.stock)
    } else {
        format!("raakt bijna op in Shopify: nog {} op voorraad{}", s.stock, s.days_left.map(|d| format!(", op in ongeveer {d} dag(en)")).unwrap_or_default())
    };
    format!(
        "{}{sku} {state}. Aanvulvoorstel: ongeveer {} stuks bijbestellen; dat doet de gebruiker zelf, ARNET bestelt en betaalt niets. Zet geen hoger voorraadaantal zonder echte nieuwe voorraad.",
        s.name, s.order_qty
    )
}

fn get_run(conn: &Connection, id: i64) -> Result<EventRun, String> {
    conn.query_row("SELECT id, kind, subject, name, root_id, started_at, error FROM event_runs WHERE id = ?1", [id], |r| {
        Ok(EventRun { id: r.get(0)?, kind: r.get(1)?, subject: r.get(2)?, name: r.get(3)?, root_id: r.get(4)?, started_at: r.get(5)?, error: r.get(6)? })
    })
    .map_err(err)
}

/// Claimt een product in één schrijftransactie (controleren + vastleggen), zodat de app en de achtergronddienst
/// hetzelfde product nooit allebei starten. None = binnen `REPEAT_DAYS` al geprobeerd.
fn claim(conn: &Connection, s: &crate::aanvullen::Suggestion, since: &str) -> Result<Option<i64>, String> {
    conn.execute_batch("BEGIN IMMEDIATE").map_err(err)?;
    let res = (|| -> Result<Option<i64>, String> {
        let seen: i64 = conn
            .query_row("SELECT COUNT(*) FROM event_runs WHERE kind = ?1 AND subject = ?2 AND started_at >= ?3", params![LAGE_VOORRAAD, s.variant_id, since], |r| r.get(0))
            .map_err(err)?;
        if seen > 0 {
            return Ok(None);
        }
        conn.execute("INSERT INTO event_runs (kind, subject, name, root_id, started_at) VALUES (?1, ?2, ?3, 0, ?4)", params![LAGE_VOORRAAD, s.variant_id, s.name, now()])
            .map_err(err)?;
        Ok(Some(conn.last_insert_rowid()))
    })();
    conn.execute_batch(if res.is_ok() { "COMMIT" } else { "ROLLBACK" }).map_err(err)?;
    res
}

/// Na nieuwe winkelgegevens (agent-runtime): start de werkstroom voor producten die bijna op zijn, als de
/// gebruiker dat aanzette. Geeft de gestarte uitvoeringen terug.
pub fn check_low_stock(conn: &Connection, paths: &Paths) -> Result<Vec<EventRun>, String> {
    let cfg = config(conn)?;
    if !cfg.enabled || emergency_active(paths) || crate::bedrijfsacties::paused(conn)? {
        return Ok(vec![]);
    }
    let today: i64 = conn
        .query_row("SELECT COUNT(*) FROM event_runs WHERE kind = ?1 AND started_at >= ?2", params![LAGE_VOORRAAD, crate::db::local_day_start()], |r| r.get(0))
        .map_err(err)?;
    let mut room = (cfg.max_per_day - today).max(0) as usize;
    let since = (chrono::Utc::now() - chrono::Duration::days(REPEAT_DAYS)).to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
    // Een werkstroom die nu niet kan (bijv. een agent niet in het team) start niets en vult het logboek niet elke ronde.
    if !crate::commander::workflows(conn)?.iter().any(|w| w.id == WORKFLOW && w.available) {
        return Ok(vec![]);
    }
    let mut out = Vec::new();
    // Alleen producten waarvoor echt iets te doen is (zonder verkoop: "niet aanvullen tot er weer verkocht wordt").
    for s in crate::aanvullen::suggestions(conn)?.into_iter().filter(|s| s.order_qty > 0) {
        if room == 0 {
            break;
        }
        let Some(id) = claim(conn, &s, &since)? else { continue };
        room -= 1;
        let values = std::collections::BTreeMap::from([("taak".to_string(), task_text(&s))]);
        match crate::commander::start_workflow(conn, paths, WORKFLOW, &values) {
            Ok(st) => {
                conn.execute("UPDATE event_runs SET root_id = ?1 WHERE id = ?2", params![st.root.id, id]).map_err(err)?;
                append_log(paths, ACTOR, "Lage voorraad: team ingezet", &format!("{} (nog {}): werkstroom #{} gestart", s.name, s.stock, st.root.id))?;
            }
            Err(e) => {
                // Geclaimd maar niet gestart: één keer in het logboek, en pas na REPEAT_DAYS opnieuw geprobeerd.
                conn.execute("UPDATE event_runs SET error = ?1 WHERE id = ?2", params![e, id]).map_err(err)?;
                append_log(paths, ACTOR, "Lage voorraad: team niet ingezet", &format!("{}: {e}", s.name))?;
            }
        }
        out.push(get_run(conn, id)?);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apps::tests::setup;

    /// Twee Shopify-producten met voorraad 2 en 3 (beide bijna op), en verkoop zodat er een aanvulvoorstel is.
    fn shop(conn: &Connection) {
        shop_named(conn, ["Bamboe Hoes", "Yogamat"]);
    }

    fn shop_named(conn: &Connection, names: [&str; 2]) {
        let t = now();
        let today = chrono::Local::now().format("%Y-%m-%d").to_string();
        conn.execute("INSERT INTO shopify_sync (id, shop_name, currency, last_sync) VALUES (1, 'T', 'EUR', ?1)", [&t]).unwrap();
        for (n, title, stock) in [(1, names[0], 2), (2, names[1], 3)] {
            conn.execute(
                "INSERT INTO shopify_products (id, title, status, inventory, tracks_inventory, price_cents) VALUES (?1, ?2, 'ACTIVE', ?3, 1, 2000)",
                params![format!("gid://shopify/Product/{n}"), title, stock],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO shopify_variants (id, product_id, title, sku, price_cents, inventory, inventory_item_id) VALUES (?1, ?2, 'Default Title', ?3, 2000, ?4, ?5)",
                params![format!("gid://shopify/ProductVariant/{n}"), format!("gid://shopify/Product/{n}"), format!("SKU-{n}"), stock, format!("gid://shopify/InventoryItem/{n}")],
            )
            .unwrap();
            conn.execute("INSERT INTO shopify_orders (id, name, created_at, day, financial_status, cancelled, total_cents) VALUES (?1, ?1, ?2, ?3, 'PAID', 0, 4000)", params![format!("o{n}"), t, today]).unwrap();
            conn.execute("INSERT INTO shopify_order_lines (order_id, product_id, title, quantity, total_cents) VALUES (?1, ?2, ?3, 20, 4000)", params![format!("o{n}"), format!("gid://shopify/Product/{n}"), title]).unwrap();
        }
    }

    #[test]
    fn standaard_uit_en_nooit_dubbel() {
        let (_d, p, conn) = setup();
        shop(&conn);
        assert_eq!(crate::aanvullen::suggestions(&conn).unwrap().len(), 2);
        // Standaard uit: niets gestart.
        assert!(!config(&conn).unwrap().enabled);
        assert!(check_low_stock(&conn, &p).unwrap().is_empty());
        assert!(set_config(&conn, &p, true, 0).is_err());
        set_config(&conn, &p, true, 1).unwrap();
        // Hooguit 1 per dag.
        let first = check_low_stock(&conn, &p).unwrap();
        assert_eq!(first.len(), 1);
        let root = crate::werk::get(&conn, first[0].root_id).unwrap();
        assert_eq!(root.agent_id, "ceo");
        assert!(root.description.contains("raakt bijna op") && root.description.contains("bijbestellen") && root.description.contains("geen hoger voorraadaantal"), "{}", root.description);
        assert!(check_low_stock(&conn, &p).unwrap().is_empty(), "daglimiet");
        // Ruimere limiet: alleen het andere product, het eerste niet opnieuw (nooit dubbel binnen 7 dagen).
        set_config(&conn, &p, true, 5).unwrap();
        let second = check_low_stock(&conn, &p).unwrap();
        assert_eq!(second.len(), 1);
        assert_ne!(second[0].subject, first[0].subject);
        assert!(check_low_stock(&conn, &p).unwrap().is_empty());
        assert_eq!(recent(&conn, 10).unwrap().len(), 2);
        // Na 7 dagen mag hetzelfde product weer.
        conn.execute("UPDATE event_runs SET started_at = '2020-01-01T00:00:00Z'", []).unwrap();
        assert_eq!(check_low_stock(&conn, &p).unwrap().len(), 2);
    }

    #[test]
    fn lange_naam_start_wel_en_een_fout_blokkeert_de_rest_niet() {
        let (_d, p, conn) = setup();
        // Een gewone lange naam: de stappentitels worden ingekort, de werkstroom start wel.
        let long = "Bamboe telefoonhoes voor iPhone 15 Pro Max - Donkergroen - met MagSafe";
        // Een onmogelijke naam (langer dan een omschrijving mag): kan niet starten.
        let huge = "x".repeat(2_100);
        shop_named(&conn, [huge.as_str(), long]);
        set_config(&conn, &p, true, 5).unwrap();
        let runs = check_low_stock(&conn, &p).unwrap();
        assert_eq!(runs.len(), 2, "{runs:?}");
        let failed = runs.iter().find(|r| r.root_id == 0).expect("één kon niet starten");
        assert!(failed.error.as_deref().is_some_and(|e| !e.is_empty()));
        let ok = runs.iter().find(|r| r.root_id > 0).expect("het andere product startte toch");
        assert_eq!(ok.name, long);
        // Geen herhaling elke ronde: het mislukte product telt als geprobeerd.
        assert!(check_low_stock(&conn, &p).unwrap().is_empty());
        // Uitzetten lukt altijd, ook met een ongeldig aantal.
        let c = set_config(&conn, &p, false, 0).unwrap();
        assert_eq!((c.enabled, c.max_per_day), (false, 5));
    }

    #[test]
    fn pauze_en_noodstop_starten_niets() {
        let (_d, p, conn) = setup();
        shop(&conn);
        set_config(&conn, &p, true, 5).unwrap();
        crate::bedrijfsacties::set_paused(&conn, &p, true).unwrap();
        assert!(check_low_stock(&conn, &p).unwrap().is_empty(), "pauze");
        crate::bedrijfsacties::set_paused(&conn, &p, false).unwrap();
        crate::store::set_emergency_stop(&p, true, "test").unwrap();
        assert!(check_low_stock(&conn, &p).unwrap().is_empty(), "noodstop");
        crate::store::set_emergency_stop(&p, false, "test").unwrap();
        assert_eq!(check_low_stock(&conn, &p).unwrap().len(), 2);
    }
}
