//! Voorraad gelijk houden tussen winkels (B212): Shopify, bol.com en WooCommerce.
//!
//! - De gebruiker kiest één **leidende winkel** (waar de voorraad klopt). Producten worden gekoppeld op SKU
//!   (bol.com: je eigen referentie), hoofdletters maken niet uit.
//! - Wijkt de voorraad in een andere winkel af, dan zet ARNET daar een voorraadwijziging klaar naar het aantal
//!   in de leidende winkel, via de Business Action Orchestrator (`bedrijfsacties`): goedkeuring, of routine
//!   binnen de grenzen van de gebruiker. Elke uitvoering controleert vooraf of de oude waarde nog klopt, dus
//!   een verouderde momentopname kan nooit iets overschrijven.
//! - **Vanzelf:** staat het aan, dan vergelijkt de agent-runtime na elke nieuwe momentopname (Shopify elk kwartier,
//!   bol.com en WooCommerce ook elk kwartier als ze gekoppeld zijn). Een mislukte poging voor hetzelfde product en
//!   aantal wordt 6 uur niet herhaald, zodat er geen stroom kaarten ontstaat.
//! - Eerlijk: dit is één richting (leidend → rest). Een verkoop in een andere winkel moet ook in de leidende winkel
//!   van de voorraad af (Shopify en WooCommerce doen dat zelf bij hun eigen verkopen; bol.com-verkopen niet).
//!   Dubbele SKU's in de leidende winkel worden overgeslagen (niet eenduidig).

use crate::store::{append_log, now, Paths};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

fn err(e: rusqlite::Error) -> String {
    e.to_string()
}

pub const PLATFORMS: [(&str, &str); 4] = [("shopify", "Shopify"), ("bol", "bol.com"), ("woo", "WooCommerce"), ("amazon", "Amazon")];
/// Dezelfde mislukte poging (product + aantal) niet vaker dan eens per zoveel uur.
const RETRY_HOURS: i64 = 6;

pub fn platform_name(p: &str) -> &'static str {
    PLATFORMS.iter().find(|(id, _)| *id == p).map(|(_, n)| *n).unwrap_or("onbekend")
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Config {
    pub enabled: bool,
    /// shopify, bol of woo.
    pub master: String,
    #[serde(default)]
    pub last_run: Option<String>,
    #[serde(default)]
    pub last_note: Option<String>,
}

pub fn config(conn: &Connection) -> Result<Config, String> {
    Ok(conn
        .query_row("SELECT enabled, master, last_run, last_note FROM voorraad_sync WHERE id = 1", [], |r| Ok(Config { enabled: r.get(0)?, master: r.get(1)?, last_run: r.get(2)?, last_note: r.get(3)? }))
        .optional()
        .map_err(err)?
        .unwrap_or(Config { enabled: false, master: "shopify".into(), last_run: None, last_note: None }))
}

/// Alleen de gebruiker (via het scherm) zet dit aan of uit.
pub fn set_config(conn: &Connection, paths: &Paths, enabled: bool, master: &str) -> Result<Config, String> {
    if !PLATFORMS.iter().any(|(id, _)| *id == master) {
        return Err(format!("Onbekende winkel: {master}"));
    }
    conn.execute(
        "INSERT INTO voorraad_sync (id, enabled, master, updated_at) VALUES (1, ?1, ?2, ?3) ON CONFLICT(id) DO UPDATE SET enabled = ?1, master = ?2, updated_at = ?3",
        params![enabled, master, now()],
    )
    .map_err(err)?;
    append_log(paths, "Gebruiker", if enabled { "Voorraad gelijk houden aangezet" } else { "Voorraad gelijk houden uitgezet" }, &format!("Leidende winkel: {}", platform_name(master)))?;
    config(conn)
}

/// Eén regel in een winkel: (platform, ID voor de bedrijfsactie, naam, voorraad).
#[derive(Clone, Debug, PartialEq)]
struct Row {
    platform: &'static str,
    id: String,
    name: String,
    stock: i64,
}

fn key(sku: &str) -> String {
    sku.trim().to_lowercase()
}

/// Per SKU de regels per winkel (alleen met bekende voorraad die de winkel bijhoudt).
fn rows(conn: &Connection) -> Result<HashMap<String, Vec<Row>>, String> {
    let mut out: HashMap<String, Vec<Row>> = HashMap::new();
    for v in crate::shopify_schrijven::variants(conn)? {
        if let (Some(sku), Some(stock), Some(_)) = (v.sku.as_deref().filter(|s| !s.trim().is_empty()), v.inventory, v.inventory_item_id.as_deref()) {
            out.entry(key(sku)).or_default().push(Row { platform: "shopify", id: v.id.clone(), name: v.name(), stock });
        }
    }
    for o in crate::bol::offers(conn)? {
        if let (false, Some(stock)) = (o.reference.trim().is_empty(), o.stock) {
            out.entry(key(&o.reference)).or_default().push(Row { platform: "bol", id: o.offer_id.clone(), name: format!("{} (EAN {})", o.reference, o.ean), stock });
        }
    }
    for i in crate::woo::items(conn)? {
        if let (false, true, Some(stock)) = (i.sku.trim().is_empty(), i.manage_stock, i.stock) {
            out.entry(key(&i.sku)).or_default().push(Row { platform: "woo", id: i.id.clone(), name: i.name.clone(), stock });
        }
    }
    // B312: Amazon alleen bij eigen verzending (FBA-voorraad beheert Amazon).
    for i in crate::amazon::items(conn)? {
        if let (false, Some(stock)) = (i.fba, i.quantity) {
            out.entry(key(&i.sku)).or_default().push(Row { platform: "amazon", id: i.sku.clone(), name: format!("{} (Amazon)", if i.name.is_empty() { &i.sku } else { &i.name }), stock });
        }
    }
    Ok(out)
}

/// Een verschil: in `platform` staat `current`, de leidende winkel zegt `target`.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Diff {
    pub sku: String,
    pub platform: String,
    pub item: String,
    pub name: String,
    pub current: i64,
    pub target: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Plan {
    pub master: String,
    pub diffs: Vec<Diff>,
    /// SKU's die gelijk zijn in alle winkels waar ze staan.
    pub in_sync: usize,
    /// Wat ARNET bewust overslaat, met de reden.
    pub skipped: Vec<String>,
}

/// Vergelijkt de momentopnames (schrijft niets).
pub fn plan(conn: &Connection, master: &str) -> Result<Plan, String> {
    let mut diffs = Vec::new();
    let mut skipped = Vec::new();
    let mut in_sync = 0;
    let mut all: Vec<(String, Vec<Row>)> = rows(conn)?.into_iter().collect();
    all.sort_by(|a, b| a.0.cmp(&b.0));
    for (sku, list) in all {
        let masters: Vec<&Row> = list.iter().filter(|r| r.platform == master).collect();
        let others: Vec<&Row> = list.iter().filter(|r| r.platform != master).collect();
        if others.is_empty() || masters.is_empty() {
            continue;
        }
        if masters.len() > 1 {
            skipped.push(format!("SKU {sku} staat {} keer in {}; niet eenduidig", masters.len(), platform_name(master)));
            continue;
        }
        let m = masters[0];
        let mut same = true;
        for o in others {
            // bol.com accepteert hooguit 999 stuks.
            let target = if o.platform == "bol" { m.stock.clamp(0, 999) } else { m.stock.max(0) };
            if o.stock != target {
                same = false;
                diffs.push(Diff { sku: sku.clone(), platform: o.platform.to_string(), item: o.id.clone(), name: o.name.clone(), current: o.stock, target });
            }
        }
        if same {
            in_sync += 1;
        }
    }
    Ok(Plan { master: master.to_string(), diffs, in_sync, skipped })
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Outcome {
    /// Gaat zelf door (routine binnen de regels).
    pub routine: usize,
    /// Wacht op goedkeuring.
    pub waiting: usize,
    /// Niet klaargezet (al klaar, onlangs mislukt, of geweigerd), met reden.
    pub skipped: Vec<String>,
}

fn recently_tried(conn: &Connection, k: &str) -> Result<bool, String> {
    let since = (chrono::Utc::now() - chrono::Duration::hours(RETRY_HOURS)).to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
    Ok(conn.query_row("SELECT COUNT(*) FROM voorraad_sync_tries WHERE try_key = ?1 AND at >= ?2", params![k, since], |r| r.get::<_, i64>(0)).map_err(err)? > 0)
}

/// Zet voor elk verschil een voorraadwijziging klaar (via de gewone regels).
pub fn run(conn: &Connection, paths: &Paths, settings: &crate::store::Settings, agent_id: &str, master: &str) -> Result<Outcome, String> {
    if crate::store::emergency_active(paths) {
        return Err("De noodstop staat aan: voorraad gelijk houden is gepauzeerd".into());
    }
    let p = plan(conn, master)?;
    let mut out = Outcome { skipped: p.skipped.clone(), ..Outcome::default() };
    for d in &p.diffs {
        let k = format!("{}:{}:{}:{}", d.platform, d.item, d.current, d.target);
        if recently_tried(conn, &k)? {
            continue;
        }
        let r = match d.platform.as_str() {
            "shopify" => crate::shopify_schrijven::propose_stock(conn, paths, settings, agent_id, &d.item, d.target),
            "bol" => crate::bol::propose_stock(conn, paths, agent_id, &d.item, d.target),
            "woo" => crate::woo::propose_stock(conn, paths, agent_id, &d.item, d.target),
            "amazon" => crate::amazon::propose_stock(conn, paths, agent_id, &d.item, d.target),
            other => Err(format!("Onbekende winkel: {other}")),
        };
        conn.execute("INSERT INTO voorraad_sync_tries (try_key, at) VALUES (?1, ?2) ON CONFLICT(try_key) DO UPDATE SET at = ?2", params![k, now()]).map_err(err)?;
        match r {
            Ok(x) if x.waits_because.is_none() => out.routine += 1,
            Ok(_) => out.waiting += 1,
            Err(e) => out.skipped.push(format!("{} ({}): {e}", d.name, platform_name(&d.platform))),
        }
    }
    let note = format!("{} verschil(len): {} als routine, {} wacht op jou, {} overgeslagen", p.diffs.len(), out.routine, out.waiting, out.skipped.len());
    conn.execute("UPDATE voorraad_sync SET last_run = ?1, last_note = ?2 WHERE id = 1", params![now(), note]).map_err(err)?;
    if out.routine + out.waiting > 0 {
        append_log(paths, "Shopify", "Voorraad gelijk houden", &format!("Leidend: {}. {note}", platform_name(master)))?;
    }
    Ok(out)
}

/// Werkstroom die vanzelf start (B212): alleen als het aanstaat én er in deze ronde een nieuwe momentopname
/// is van Shopify, bol.com of WooCommerce. Nooit elke ronde zonder nieuwe gegevens.
pub fn triggered(enabled: bool, shopify_fresh: bool, channels: &[&str]) -> bool {
    enabled && (shopify_fresh || !channels.is_empty())
}

/// Moet deze winkel ("bol" / "woo") opnieuw worden gelezen? Elke `minutes` minuten één poging.
fn due(conn: &Connection, kanaal: &str, minutes: i64) -> Result<bool, String> {
    let last: Option<String> = conn.query_row("SELECT last_attempt FROM kanaal_pogingen WHERE kanaal = ?1", [kanaal], |r| r.get(0)).optional().map_err(err)?;
    Ok(last.is_none_or(|t| t < crate::store::minutes_ago(minutes)))
}

fn mark(conn: &Connection, kanaal: &str) -> Result<(), String> {
    conn.execute("INSERT INTO kanaal_pogingen (kanaal, last_attempt) VALUES (?1, ?2) ON CONFLICT(kanaal) DO UPDATE SET last_attempt = ?2", params![kanaal, now()]).map_err(err)?;
    Ok(())
}

/// Agent-runtime: bol.com en WooCommerce elk kwartier lezen als ze gekoppeld zijn (schrijft niets).
/// Geeft terug welke winkels in deze ronde een nieuwe momentopname kregen.
pub fn refresh_channels(conn: &Connection, paths: &Paths, minutes: i64) -> Result<Vec<&'static str>, String> {
    let mut fresh = Vec::new();
    if crate::bol::is_configured() && due(conn, "bol", minutes)? {
        mark(conn, "bol")?;
        match crate::bol::client().and_then(|b| crate::bol::sync(conn, &b)) {
            Ok(n) => {
                append_log(paths, "Shopify", "bol.com-aanbiedingen gelezen", &format!("{n} aanbieding(en)"))?;
                fresh.push("bol");
                // B223: bestellingen bewaren (bol.com toont afgehandelde regels maar 48 uur).
                let r = crate::bol::client().and_then(|b| b.orders()).and_then(|o| crate::verkopen::bol_lines(conn, &o)).and_then(|l| crate::verkopen::store(conn, "bol", &l));
                if r.is_ok() {
                    crate::verkopen::mark_read(conn, "bol")?;
                }
                if let Err(e) = r {
                    append_log(paths, "Shopify", "bol.com-bestellingen lezen mislukt", &e)?;
                }
            }
            Err(e) => {
                crate::bol::record_error(conn, &e)?;
                append_log(paths, "Shopify", "bol.com lezen mislukt", &e)?;
            }
        }
    }
    if crate::woo::is_configured() && due(conn, "woo", minutes)? {
        mark(conn, "woo")?;
        match crate::woo::client().and_then(|w| crate::woo::sync(conn, &w)) {
            Ok(n) => {
                append_log(paths, "Shopify", "WooCommerce-producten gelezen", &format!("{n} product(en) en variant(en)"))?;
                fresh.push("woo");
                // B223: bestellingen van 30 dagen voor het aanvulvoorstel.
                let after = (chrono::Utc::now() - chrono::Duration::days(crate::aanvullen::DAYS)).to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
                let r = crate::woo::client().and_then(|w| w.orders(&after)).and_then(|o| crate::verkopen::store_woo_orders(conn, &o));
                if r.is_ok() {
                    crate::verkopen::mark_read(conn, "woo")?;
                }
                if let Err(e) = r {
                    append_log(paths, "Shopify", "WooCommerce-bestellingen lezen mislukt", &e)?;
                }
            }
            Err(e) => {
                crate::woo::record_error(conn, &e)?;
                append_log(paths, "Shopify", "WooCommerce lezen mislukt", &e)?;
            }
        }
    }
    // B312: Amazon-listings (eigen verzending) voor voorraad gelijk houden.
    if crate::amazon::is_configured() && due(conn, "amazon", minutes)? {
        mark(conn, "amazon")?;
        match crate::amazon::client().and_then(|a| crate::amazon::sync(conn, &a)) {
            Ok(n) => {
                append_log(paths, "Shopify", "Amazon-listings gelezen", &format!("{n} listing(s)"))?;
                fresh.push("amazon");
            }
            Err(e) => {
                crate::amazon::record_error(conn, &e)?;
                append_log(paths, "Shopify", "Amazon lezen mislukt", &e)?;
            }
        }
    }
    Ok(fresh)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apps::tests::setup;
    use crate::store::Settings;

    fn seed(conn: &Connection) {
        conn.execute("INSERT INTO shopify_products (id, title, status, inventory, tracks_inventory, price_cents) VALUES ('gid://shopify/Product/1', 'Bamboe hoes', 'ACTIVE', 3, 1, 2495)", []).unwrap();
        for (id, sku, stock) in [("gid://shopify/ProductVariant/11", "HOES-1", 3), ("gid://shopify/ProductVariant/12", "MAT-1", 1500), ("gid://shopify/ProductVariant/13", "DUBBEL", 1), ("gid://shopify/ProductVariant/14", "dubbel", 2)] {
            conn.execute(
                "INSERT INTO shopify_variants (id, product_id, title, sku, price_cents, inventory, inventory_item_id) VALUES (?1, 'gid://shopify/Product/1', 'Default Title', ?2, 2495, ?3, ?1)",
                params![id, sku, stock],
            )
            .unwrap();
        }
        conn.execute("INSERT INTO bol_offers (offer_id, ean, reference, price_cents, tiered, stock, corrected_stock, on_hold) VALUES ('b1', '871', 'hoes-1', 2495, 0, 5, 5, 0)", []).unwrap();
        conn.execute("INSERT INTO bol_offers (offer_id, ean, reference, price_cents, tiered, stock, corrected_stock, on_hold) VALUES ('b2', '872', 'MAT-1', 3900, 0, 999, 999, 0)", []).unwrap();
        conn.execute("INSERT INTO woo_items (id, product_id, variation_id, name, sku, status, regular_price_cents, on_sale, manage_stock, stock) VALUES ('p:12', 12, NULL, 'Bamboe hoes', 'HOES-1', 'publish', 2495, 0, 1, 3)", []).unwrap();
        conn.execute("INSERT INTO woo_items (id, product_id, variation_id, name, sku, status, regular_price_cents, on_sale, manage_stock, stock) VALUES ('p:13', 13, NULL, 'Dubbel', 'DUBBEL', 'publish', 100, 0, 1, 7)", []).unwrap();
    }

    #[test]
    fn vergelijkt_op_sku_met_grenzen_van_bol_en_slaat_twijfel_over() {
        let (_d, _p, conn) = setup();
        seed(&conn);
        let p = plan(&conn, "shopify").unwrap();
        // HOES-1: bol 5 → 3 (woo klopt al); MAT-1: bol al 999 (max) → gelijk; DUBBEL: niet eenduidig.
        assert_eq!(p.diffs.len(), 1, "{:?}", p.diffs);
        assert_eq!((p.diffs[0].platform.as_str(), p.diffs[0].item.as_str(), p.diffs[0].current, p.diffs[0].target), ("bol", "b1", 5, 3));
        assert_eq!(p.in_sync, 1);
        assert!(p.skipped[0].contains("DUBBEL") || p.skipped[0].contains("dubbel"));
        // Met bol.com als leidende winkel: Shopify en WooCommerce moeten naar 5.
        let p = plan(&conn, "bol").unwrap();
        let targets: Vec<_> = p.diffs.iter().map(|d| (d.platform.as_str(), d.target)).collect();
        assert!(targets.contains(&("shopify", 5)) && targets.contains(&("woo", 5)) && targets.contains(&("shopify", 999)), "{targets:?}");
    }

    #[test]
    fn klaarzetten_via_de_gewone_regels_en_niet_steeds_opnieuw() {
        let (_d, p, conn) = setup();
        seed(&conn);
        set_config(&conn, &p, true, "shopify").unwrap();
        let s = Settings::default();
        let o = run(&conn, &p, &s, "shopify", "shopify").unwrap();
        assert_eq!((o.routine, o.waiting), (0, 1), "zonder routineregel wacht het op jou: {o:?}");
        assert!(crate::approvals::pending_count(&conn).unwrap() == 1);
        // Tweede ronde: niets nieuws (al klaar / onlangs geprobeerd).
        let o2 = run(&conn, &p, &s, "shopify", "shopify").unwrap();
        assert_eq!((o2.routine, o2.waiting), (0, 0));
        assert_eq!(crate::approvals::pending_count(&conn).unwrap(), 1);
        assert!(config(&conn).unwrap().last_note.unwrap().contains("1 verschil"));
        // Met routine voor bol.com-voorraad gaat een nieuw verschil zelf door.
        crate::bedrijfsacties::tests::grant(&conn, &p, "shopify", 3);
        crate::bedrijfsacties::tests::enable(&conn, &p, "shopify", crate::bedrijfsacties::BOL_VOORRAAD);
        conn.execute("UPDATE shopify_variants SET inventory = 4 WHERE sku = 'HOES-1'", []).unwrap();
        let o3 = run(&conn, &p, &s, "shopify", "shopify").unwrap();
        assert_eq!(o3.routine, 1, "{o3:?}");
        assert!(set_config(&conn, &p, true, "ebay").is_err());
    }

    #[test]
    fn start_alleen_bij_nieuwe_gegevens() {
        assert!(!triggered(false, true, &["bol"]), "uit = nooit");
        assert!(!triggered(true, false, &[]), "geen nieuwe gegevens = niets");
        assert!(triggered(true, true, &[]) && triggered(true, false, &["woo"]));
    }

    #[test]
    fn winkels_lezen_eens_per_kwartier() {
        let (_d, _p, conn) = setup();
        assert!(due(&conn, "bol", 15).unwrap());
        mark(&conn, "bol").unwrap();
        assert!(!due(&conn, "bol", 15).unwrap());
        assert!(due(&conn, "woo", 15).unwrap(), "elke winkel apart");
    }

    #[test]
    fn b249_noodstop_houdt_voorraadsync_tegen() {
        let (_d, p, conn) = setup();
        seed(&conn);
        set_config(&conn, &p, true, "shopify").unwrap();
        crate::store::set_emergency_stop(&p, true, "test").unwrap();
        assert!(run(&conn, &p, &Settings::default(), "shopify", "shopify").unwrap_err().contains("noodstop"));
        assert_eq!(crate::approvals::pending_count(&conn).unwrap(), 0);
    }
}
