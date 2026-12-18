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
//! - Standaard is dit één richting (leidend → rest). Dubbele SKU's in de leidende winkel worden overgeslagen
//!   (niet eenduidig).
//! - **Twee richtingen (B349, optie, standaard uit):** "Verkopen in andere winkels ook van de leidende voorraad
//!   afhalen". Staat het aan, dan telt de agent-runtime elke nieuwe verkoopregel uit `channel_sales` (bol.com,
//!   WooCommerce; besteld ná het aanzetten, kanaal ≠ leidende winkel) één keer, en zet per SKU één wijziging klaar
//!   in de leidende winkel: huidige voorraad − verkocht (niet onder 0). Wacht er voor dat product al een wijziging
//!   of is die net gedaan maar nog niet in een nieuwe momentopname te zien, dan wacht de SKU een ronde en worden
//!   de verkopen later samengeteld. Mislukt de wijziging, dan tellen de regels opnieuw mee; afgewezen = jouw keuze;
//!   onzeker blijft meegeteld (ARNET weet niet of het gelukt is: kijk zelf). Zolang een SKU nog verkopen heeft die
//!   niet af zijn, slaat het gelijk houden die SKU over (anders zou het de verkoop elders terugdraaien), en zolang de
//!   bestellingen van bol.com/WooCommerce niet minstens zo vers gelezen zijn als hun voorraad, die winkel ook.
//! - Eerlijk: een verkoopregel telt één keer; de regels worden vóór het klaarzetten vastgelegd, dus valt ARNET precies
//!   daartussen weg, dan wordt die verkoop niet afgehaald (liever te weinig dan dubbel). Een later geannuleerde
//!   bestelling komt niet vanzelf terug op de voorraad. Verkopen in Shopify en Amazon bewaart ARNET (nog) niet per
//!   regel; die tellen hier dus niet mee. Een SKU die een week niet (eenduidig) in de leidende winkel staat, en een
//!   regel die een week zonder SKU is, telt als overgeslagen. Een leidende voorraad van 0 of minder gaat nooit omhoog door een verkoop.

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
    let old_master = config(conn)?.master;
    conn.execute(
        "INSERT INTO voorraad_sync (id, enabled, master, updated_at) VALUES (1, ?1, ?2, ?3) ON CONFLICT(id) DO UPDATE SET enabled = ?1, master = ?2, updated_at = ?3",
        params![enabled, master, now()],
    )
    .map_err(err)?;
    append_log(paths, "Gebruiker", if enabled { "Voorraad gelijk houden aangezet" } else { "Voorraad gelijk houden uitgezet" }, &format!("Leidende winkel: {}", platform_name(master)))?;
    // B349: andere leidende winkel = verkopen vanaf nu tellen, niet die van toen de oude winkel leidend was.
    if old_master != master && aftrek_config(conn)?.enabled {
        conn.execute("UPDATE voorraad_aftrek SET since = ?1, updated_at = ?1 WHERE id = 1", [now()]).map_err(err)?;
    }
    config(conn)
}

/// Eén regel in een winkel: (platform, ID voor de bedrijfsactie, naam, voorraad).
#[derive(Clone, Debug, PartialEq)]
struct Row {
    platform: &'static str,
    id: String,
    name: String,
    stock: i64,
    /// Het ID zoals het in de sleutel van een voorraadwijziging staat (`op_key`; Shopify: inventory item).
    op: String,
}

fn key(sku: &str) -> String {
    sku.trim().to_lowercase()
}

/// Per SKU de regels per winkel (alleen met bekende voorraad die de winkel bijhoudt).
fn rows(conn: &Connection) -> Result<HashMap<String, Vec<Row>>, String> {
    let mut out: HashMap<String, Vec<Row>> = HashMap::new();
    for v in crate::shopify_schrijven::variants(conn)? {
        if let (Some(sku), Some(stock), Some(item)) = (v.sku.as_deref().filter(|s| !s.trim().is_empty()), v.inventory, v.inventory_item_id.as_deref()) {
            out.entry(key(sku)).or_default().push(Row { platform: "shopify", id: v.id.clone(), name: v.name(), stock, op: item.to_string() });
        }
    }
    for o in crate::bol::offers(conn)? {
        if let (false, Some(stock)) = (o.reference.trim().is_empty(), o.stock) {
            out.entry(key(&o.reference)).or_default().push(Row { platform: "bol", id: o.offer_id.clone(), name: format!("{} (EAN {})", o.reference, o.ean), stock, op: o.offer_id.clone() });
        }
    }
    for i in crate::woo::items(conn)? {
        if let (false, true, Some(stock)) = (i.sku.trim().is_empty(), i.manage_stock, i.stock) {
            out.entry(key(&i.sku)).or_default().push(Row { platform: "woo", id: i.id.clone(), name: i.name.clone(), stock, op: i.id.clone() });
        }
    }
    // B312: Amazon alleen bij eigen verzending (FBA-voorraad beheert Amazon).
    for i in crate::amazon::items(conn)? {
        if let (false, Some(stock)) = (i.fba, i.quantity) {
            out.entry(key(&i.sku)).or_default().push(Row { platform: "amazon", id: i.sku.clone(), name: format!("{} (Amazon)", if i.name.is_empty() { &i.sku } else { &i.name }), stock, op: i.sku.clone() });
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

/// Eén voorraadwijziging klaarzetten via de bestaande route van dat platform (goedkeuring of routine).
fn propose_stock(conn: &Connection, paths: &Paths, settings: &crate::store::Settings, agent_id: &str, platform: &str, item: &str, target: i64) -> Result<crate::bedrijfsacties::Proposed, String> {
    match platform {
        "shopify" => crate::shopify_schrijven::propose_stock(conn, paths, settings, agent_id, item, target),
        "bol" => crate::bol::propose_stock(conn, paths, agent_id, item, target),
        "woo" => crate::woo::propose_stock(conn, paths, agent_id, item, target),
        "amazon" => crate::amazon::propose_stock(conn, paths, agent_id, item, target),
        other => Err(format!("Onbekende winkel: {other}")),
    }
}

/// Zet voor elk verschil een voorraadwijziging klaar (via de gewone regels).
pub fn run(conn: &Connection, paths: &Paths, settings: &crate::store::Settings, agent_id: &str, master: &str) -> Result<Outcome, String> {
    if crate::store::emergency_active(paths) {
        return Err("De noodstop staat aan: voorraad gelijk houden is gepauzeerd".into());
    }
    let p = plan(conn, master)?;
    let mut out = Outcome { skipped: p.skipped.clone(), ..Outcome::default() };
    // B349: staat de aftrek aan, dan zou deze ronde een verkoop elders terugdraaien (bol.com 4 → 5) zolang die verkoop
    // nog niet van de leidende voorraad af is. Zo'n SKU wacht dus tot de aftrek klaar is en in een momentopname staat.
    let diff_skus: std::collections::HashSet<String> = p.diffs.iter().map(|d| d.sku.clone()).collect();
    let hold = held_skus(conn, master, &diff_skus)?;
    let unread = if aftrek_config(conn)?.enabled { orders_behind(conn)? } else { Vec::new() };
    let (mut held, mut behind) = (0, 0);
    for d in &p.diffs {
        if hold.contains(&d.sku) {
            held += 1;
            continue;
        }
        // Zijn de bestellingen van die winkel niet minstens zo vers gelezen als zijn voorraad (bijv. de bestellingen
        // lezen mislukte), dan kan een verkoop daar nog onbekend zijn: niet terugzetten naar de leidende voorraad.
        if unread.contains(&d.platform.as_str()) {
            behind += 1;
            continue;
        }
        let k = format!("{}:{}:{}:{}", d.platform, d.item, d.current, d.target);
        if recently_tried(conn, &k)? {
            continue;
        }
        let r = propose_stock(conn, paths, settings, agent_id, &d.platform, &d.item, d.target);
        conn.execute("INSERT INTO voorraad_sync_tries (try_key, at) VALUES (?1, ?2) ON CONFLICT(try_key) DO UPDATE SET at = ?2", params![k, now()]).map_err(err)?;
        match r {
            Ok(x) if x.waits_because.is_none() => out.routine += 1,
            Ok(_) => out.waiting += 1,
            Err(e) => out.skipped.push(format!("{} ({}): {e}", d.name, platform_name(&d.platform))),
        }
    }
    if held > 0 {
        out.skipped.push(format!("{held} verschil(len) wachten tot verkopen elders van de leidende voorraad af zijn"));
    }
    if behind > 0 {
        let names: Vec<&str> = unread.iter().map(|c| platform_name(c)).collect();
        out.skipped.push(format!("{behind} verschil(len) wachten tot de bestellingen van {} opnieuw gelezen zijn", names.join(" en ")));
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
                // B566: bestellingen (35 dagen) bewaren, voor de stille week. Alleen lezen; geen klantgegevens.
                let after = (chrono::Utc::now() - chrono::Duration::days(crate::amazon::BESTELLINGEN_DAGEN)).to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
                let r = crate::amazon::client().and_then(|a| a.orders(&after)).and_then(|o| crate::verkopen::store(conn, "amazon", &crate::verkopen::amazon_lines(&o)));
                match r {
                    Ok(_) => crate::verkopen::mark_read(conn, "amazon")?,
                    Err(e) => append_log(paths, "Shopify", "Amazon-bestellingen lezen mislukt", &e)?,
                }
            }
            Err(e) => {
                crate::amazon::record_error(conn, &e)?;
                append_log(paths, "Shopify", "Amazon lezen mislukt", &e)?;
            }
        }
    }
    Ok(fresh)
}

// ---------------------------------------------------------------------------------------------------------------
// B349: verkopen in andere winkels ook van de leidende voorraad afhalen (optie, standaard uit).

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Aftrek {
    pub enabled: bool,
    /// Vanaf dit moment (UTC) tellen verkopen mee; `None` als het nooit aan stond.
    #[serde(default)]
    pub since: Option<String>,
    #[serde(default)]
    pub last_run: Option<String>,
    #[serde(default)]
    pub last_note: Option<String>,
}

pub fn aftrek_config(conn: &Connection) -> Result<Aftrek, String> {
    Ok(conn
        .query_row("SELECT enabled, since, last_run, last_note FROM voorraad_aftrek WHERE id = 1", [], |r| Ok(Aftrek { enabled: r.get(0)?, since: r.get(1)?, last_run: r.get(2)?, last_note: r.get(3)? }))
        .optional()
        .map_err(err)?
        .unwrap_or(Aftrek { enabled: false, since: None, last_run: None, last_note: None }))
}

/// Alleen de gebruiker (via het scherm) zet dit aan of uit. Aanzetten begint opnieuw te tellen vanaf nu:
/// verkopen van vóór het aanzetten gaan nooit (achteraf) van de voorraad af.
pub fn set_aftrek(conn: &Connection, paths: &Paths, enabled: bool) -> Result<Aftrek, String> {
    let was = aftrek_config(conn)?.enabled;
    let t = now();
    conn.execute(
        "INSERT INTO voorraad_aftrek (id, enabled, since, updated_at) VALUES (1, ?1, CASE WHEN ?1 THEN ?2 END, ?2)
         ON CONFLICT(id) DO UPDATE SET enabled = ?1, since = CASE WHEN ?1 AND NOT ?3 THEN ?2 ELSE since END, updated_at = ?2",
        params![enabled, t, was],
    )
    .map_err(err)?;
    let master = platform_name(&config(conn)?.master);
    append_log(
        paths,
        "Gebruiker",
        if enabled { "Verkopen elders van de leidende voorraad afhalen: aan" } else { "Verkopen elders van de leidende voorraad afhalen: uit" },
        &format!("Leidende winkel: {master}"),
    )?;
    aftrek_config(conn)
}

/// Wacht er voor dit product in de leidende winkel nog een voorraadwijziging (op goedkeuring of bezig), wordt er net
/// één klaargezet (sleutel zonder actie, jonger dan een uur; een oudere is een onderbroken poging en blokkeert niet), of
/// is er één gedaan/onzeker die nog niet in een nieuwere momentopname te zien is? Dan is de bekende voorraad niet zeker
/// en wacht de aftrek een ronde (de verkopen blijven staan en tellen later samen mee).
fn master_busy(conn: &Connection, master: &str, op: &str) -> Result<bool, String> {
    let (action, sync_table) = match master {
        "shopify" => (crate::bedrijfsacties::VOORRAAD, "shopify_sync"),
        "bol" => (crate::bedrijfsacties::BOL_VOORRAAD, "bol_sync"),
        "woo" => (crate::bedrijfsacties::WOO_VOORRAAD, "woo_sync"),
        "amazon" => (crate::bedrijfsacties::AMAZON_VOORRAAD, "amazon_sync"),
        other => return Err(format!("Onbekende winkel: {other}")),
    };
    let last_sync: Option<String> = conn.query_row(&format!("SELECT last_sync FROM {sync_table} WHERE id = 1"), [], |r| r.get(0)).optional().map_err(err)?.flatten();
    let prefix = format!("{action}:{op}:");
    let n: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM business_ops b LEFT JOIN app_actions a ON a.id = b.action_id
             WHERE b.action = ?1 AND substr(b.op_key, 1, length(?2)) = ?2
               AND ((a.id IS NULL AND b.created_at >= ?4) OR a.status IN ('wacht_op_goedkeuring', 'bezig')
                    OR (a.status IN ('gedaan', 'onzeker') AND (?3 IS NULL OR a.updated_at >= ?3)))",
            params![action, prefix, last_sync, crate::store::minutes_ago(60)],
            |r| r.get(0),
        )
        .map_err(err)?;
    Ok(n > 0)
}

/// Eén verkoopregel: (kanaal, regel-ID, SKU, aantal, besteltijdstip).
type Line = (String, String, String, i64, String);

/// SKU's (kleine letters) die het eenrichtingsgelijkhouden nu moet overslaan omdat de aftrek aan staat: er zijn nog
/// niet-meegetelde verkopen elders, of er loopt een voorraadwijziging in de leidende winkel (`master_busy`).
fn held_skus(conn: &Connection, master: &str, only: &std::collections::HashSet<String>) -> Result<std::collections::HashSet<String>, String> {
    let mut out = std::collections::HashSet::new();
    let cfg = aftrek_config(conn)?;
    let (true, Some(since)) = (cfg.enabled, cfg.since) else {
        return Ok(out);
    };
    for l in new_lines(conn, master, &since)? {
        if !l.2.trim().is_empty() && only.contains(&key(&l.2)) {
            out.insert(key(&l.2));
        }
    }
    for (sku, list) in rows(conn)?.into_iter().filter(|(sku, _)| only.contains(sku)) {
        for r in list.iter().filter(|r| r.platform == master) {
            if master_busy(conn, master, &r.op)? {
                out.insert(sku.clone());
            }
        }
    }
    Ok(out)
}

/// Winkels (bol.com, WooCommerce) waarvan de bestellingen niet minstens zo vers zijn gelezen als de voorraad.
/// Alleen die twee: van hun verkopen haalt de aftrek iets af.
fn orders_behind(conn: &Connection) -> Result<Vec<&'static str>, String> {
    let mut out = Vec::new();
    for (ch, table) in [("bol", "bol_sync"), ("woo", "woo_sync")] {
        let stock: Option<String> = conn.query_row(&format!("SELECT last_sync FROM {table} WHERE id = 1"), [], |r| r.get(0)).optional().map_err(err)?.flatten();
        let Some(stock) = stock else { continue };
        if crate::verkopen::last_read(conn, ch)?.is_none_or(|read| read < stock) {
            out.push(ch);
        }
    }
    Ok(out)
}

/// Verkoopregels in andere winkels, besteld ná het aanzetten, die nog niet zijn meegeteld. Bewust op het
/// besteltijdstip (`at`): `seen_at` schuift bij elke leesronde op (WooCommerce leest 30 dagen terug).
fn new_lines(conn: &Connection, master: &str, since: &str) -> Result<Vec<Line>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT c.channel, c.line_id, c.sku, c.quantity, c.at FROM channel_sales c
             WHERE c.channel <> ?1 AND c.channel <> 'amazon' AND c.quantity > 0 AND c.at >= ?2 AND c.seen_at >= ?2
               AND NOT EXISTS (SELECT 1 FROM voorraad_aftrek_regels r WHERE r.channel = c.channel AND r.line_id = c.line_id)
             ORDER BY c.at, c.channel, c.line_id",
        )
        .map_err(err)?;
    let rows = stmt.query_map(params![master, since], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))).map_err(err)?.collect::<Result<Vec<_>, _>>().map_err(err)?;
    Ok(rows)
}

fn set_action(conn: &Connection, lines: &[Line], action_id: i64) -> Result<(), String> {
    let tx = conn.unchecked_transaction().map_err(err)?;
    for (channel, line_id, ..) in lines {
        tx.execute("UPDATE voorraad_aftrek_regels SET action_id = ?1 WHERE channel = ?2 AND line_id = ?3", params![action_id, channel, line_id]).map_err(err)?;
    }
    tx.commit().map_err(err)
}

fn unmark(conn: &Connection, lines: &[Line]) -> Result<(), String> {
    let tx = conn.unchecked_transaction().map_err(err)?;
    for (channel, line_id, ..) in lines {
        tx.execute("DELETE FROM voorraad_aftrek_regels WHERE channel = ?1 AND line_id = ?2", params![channel, line_id]).map_err(err)?;
    }
    tx.commit().map_err(err)
}

/// Regels voor een SKU die niet (eenduidig) in de leidende winkel staat, tellen na zoveel dagen als overgeslagen mee.
const STALE_DAYS: i64 = 7;

fn mark_counted(conn: &Connection, lines: &[Line], master: &str, action_id: Option<i64>) -> Result<(), String> {
    let t = now();
    // Alles of niets: een halve set meegetelde regels kan niet ontstaan.
    let tx = conn.unchecked_transaction().map_err(err)?;
    for (channel, line_id, sku, qty, _) in lines {
        tx.execute(
            "INSERT OR IGNORE INTO voorraad_aftrek_regels (channel, line_id, sku, quantity, master, action_id, counted_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![channel, line_id, sku, qty, master, action_id, t],
        )
        .map_err(err)?;
    }
    tx.commit().map_err(err)
}

/// Agent-runtime (B349): nieuwe verkopen in andere winkels per SKU optellen en één voorraadwijziging in de leidende
/// winkel klaarzetten (huidig − verkocht, niet onder 0), via de gewone route: goedkeuring of routine binnen jouw grenzen.
pub fn aftrek_run(conn: &Connection, paths: &Paths, settings: &crate::store::Settings, agent_id: &str, master: &str) -> Result<Outcome, String> {
    if crate::store::emergency_active(paths) {
        return Err("De noodstop staat aan: verkopen elders van de voorraad afhalen is gepauzeerd".into());
    }
    let cfg = aftrek_config(conn)?;
    let (true, Some(since)) = (cfg.enabled, cfg.since.clone()) else {
        return Ok(Outcome::default());
    };
    if crate::bedrijfsacties::paused(conn)? {
        // Niets klaarzetten; de verkopen blijven staan en tellen mee zodra de pauze eraf is.
        return Ok(Outcome { skipped: vec!["Routinewerk staat op pauze: verkopen worden later samengeteld".into()], ..Outcome::default() });
    }
    // Een mislukte wijziging heeft niets afgehaald: die regels tellen opnieuw mee (met de nieuwste voorraad).
    conn.execute("DELETE FROM voorraad_aftrek_regels WHERE action_id IN (SELECT id FROM app_actions WHERE status = 'mislukt')", []).map_err(err)?;
    let lines = new_lines(conn, master, &since)?;
    let mut out = Outcome::default();
    if lines.is_empty() {
        return Ok(out);
    }
    let stale = (chrono::Utc::now() - chrono::Duration::days(STALE_DAYS)).to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
    let mut per_sku: HashMap<String, Vec<Line>> = HashMap::new();
    let mut no_sku_old = Vec::new();
    for l in lines {
        if !l.2.trim().is_empty() {
            per_sku.entry(key(&l.2)).or_default().push(l);
        } else if l.4 < stale {
            no_sku_old.push(l);
        }
        // Een verse regel zonder SKU wacht stil (de SKU kan nog komen, bijv. bol.com via je referentie).
    }
    if !no_sku_old.is_empty() {
        // Eén keer melden en als overgeslagen meetellen: krijgt de regel later een SKU, dan gaat een oude verkoop er niet
        // alsnog af.
        mark_counted(conn, &no_sku_old, master, None)?;
        out.skipped.push(format!("{} verkoopregel(s) zonder SKU, ouder dan {STALE_DAYS} dagen: niet afgehaald", no_sku_old.len()));
    }
    let all = rows(conn)?;
    let mut skus: Vec<_> = per_sku.into_iter().collect();
    skus.sort_by(|a, b| a.0.cmp(&b.0));
    let (mut counted, mut attempts) = (0, 0);
    for (sku, ls) in skus {
        let sold: i64 = ls.iter().map(|l| l.3).sum();
        let found: Vec<&Row> = all.get(&sku).map(|v| v.iter().filter(|r| r.platform == master).collect()).unwrap_or_default();
        let why = match found.as_slice() {
            [] => Some(format!("SKU {sku}: {sold} verkocht, maar niet (met bekende voorraad) in {}", platform_name(master))),
            [_] => None,
            more => Some(format!("SKU {sku} staat {} keer in {}; niet eenduidig", more.len(), platform_name(master))),
        };
        if let Some(why) = why {
            // Na een week tellen zulke regels als "overgeslagen" mee: wordt de SKU later gekoppeld, dan gaan oude
            // verkopen er niet alsnog allemaal af.
            let old: Vec<Line> = ls.iter().filter(|l| l.4 < stale).cloned().collect();
            if !old.is_empty() {
                mark_counted(conn, &old, master, None)?;
                out.skipped.push(format!("{why}; {} regel(s) ouder dan {STALE_DAYS} dagen niet meer afgehaald", old.len()));
            } else {
                out.skipped.push(why);
            }
            continue;
        }
        let m = found[0];
        if master_busy(conn, master, &m.op)? {
            out.skipped.push(format!("{}: er wacht al een voorraadwijziging; {sold} verkocht telt later mee", m.name));
            continue;
        }
        if m.stock <= 0 {
            // Staat al op 0 (of minder): er valt niets af te halen, en een verkoop mag de voorraad nooit verhogen.
            // Wel meegeteld, zodat het niet blijft terugkomen.
            mark_counted(conn, &ls, master, None)?;
            counted += ls.len();
            out.skipped.push(format!("{}: {sold} verkocht, maar de voorraad staat al op {}; niets afgehaald", m.name, m.stock));
            continue;
        }
        // Nooit onder 0, nooit hoger dan nu (bol.com hooguit 999).
        let mut target = m.stock.min((m.stock - sold).max(0));
        if master == "bol" {
            target = target.min(999);
        }
        let k = format!("aftrek:{master}:{}:{}:{target}", m.id, m.stock);
        if recently_tried(conn, &k)? {
            continue;
        }
        attempts += 1;
        // Eerst meetellen (action_id 0 = wordt klaargezet), dan pas klaarzetten. Valt ARNET hier weg, dan blijven de
        // regels meegeteld zonder wijziging: liever één aftrek te weinig dan dubbel.
        mark_counted(conn, &ls, master, Some(0))?;
        let r = propose_stock(conn, paths, settings, agent_id, master, &m.id, target);
        conn.execute("INSERT INTO voorraad_sync_tries (try_key, at) VALUES (?1, ?2) ON CONFLICT(try_key) DO UPDATE SET at = ?2", params![k, now()]).map_err(err)?;
        match r {
            Ok(x) => {
                set_action(conn, &ls, x.action.id)?;
                counted += ls.len();
                if x.waits_because.is_none() {
                    out.routine += 1;
                } else {
                    out.waiting += 1;
                }
            }
            Err(e) => {
                // Niets klaargezet: de regels zijn weer vrij en tellen een volgende keer mee.
                unmark(conn, &ls)?;
                out.skipped.push(format!("{} ({}): {e}", m.name, platform_name(master)));
            }
        }
    }
    let note = format!("{counted} verkoopregel(s) meegeteld: {} als routine, {} wacht op jou, {} overgeslagen", out.routine, out.waiting, out.skipped.len());
    // "Laatste keer" alleen als er echt een wijziging is klaargezet.
    if out.routine + out.waiting > 0 {
        conn.execute("UPDATE voorraad_aftrek SET last_run = ?1, last_note = ?2 WHERE id = 1", params![now(), note]).map_err(err)?;
    }
    // Alleen loggen als er echt iets gebeurde (geen regel per ronde voor een SKU die blijft wachten).
    if counted > 0 || attempts > 0 {
        append_log(paths, "Shopify", "Verkopen elders van de leidende voorraad afhalen", &format!("Leidend: {}. {note}", platform_name(master)))?;
    }
    Ok(out)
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

    // B349: verkopen in andere winkels ook van de leidende voorraad afhalen.

    const LATER: &str = "2999-01-01T00:00:00Z";

    fn shop() -> Settings {
        Settings { shopify_shop: "mijnwinkel".into(), ..Settings::default() }
    }

    fn sale(conn: &Connection, channel: &str, line: &str, sku: &str, qty: i64, at: &str) {
        conn.execute(
            "INSERT INTO channel_sales (channel, line_id, order_id, at, day, sku, ean, quantity, seen_at) VALUES (?1, ?2, 'O', ?3, '2999-01-01', ?4, '', ?5, ?6)",
            params![channel, line, at, sku, qty, LATER],
        )
        .unwrap();
    }

    fn stock_ops(conn: &Connection) -> Vec<(i64, String)> {
        let mut st = conn.prepare("SELECT a.id, a.title FROM business_ops b JOIN app_actions a ON a.id = b.action_id WHERE b.action = 'shopify.voorraad' ORDER BY a.id").unwrap();
        st.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect()
    }

    #[test]
    fn b349_uit_doet_niets_en_staat_standaard_uit() {
        let (_d, p, conn) = setup();
        seed(&conn);
        assert!(!aftrek_config(&conn).unwrap().enabled, "standaard uit");
        sale(&conn, "bol", "L1", "HOES-1", 1, LATER);
        assert_eq!(aftrek_run(&conn, &p, &shop(), "shopify", "shopify").unwrap(), Outcome::default());
        assert!(stock_ops(&conn).is_empty());
        // Aan en weer uit: niets meer.
        set_aftrek(&conn, &p, true).unwrap();
        set_aftrek(&conn, &p, false).unwrap();
        assert_eq!(aftrek_run(&conn, &p, &shop(), "shopify", "shopify").unwrap(), Outcome::default());
        assert!(stock_ops(&conn).is_empty());
    }

    #[test]
    fn b349_alleen_na_aanzetten_per_sku_samen_en_nooit_dubbel() {
        let (_d, p, conn) = setup();
        seed(&conn);
        let a = set_aftrek(&conn, &p, true).unwrap();
        assert!(a.enabled && a.since.is_some());
        // Besteld vóór het aanzetten (later opnieuw gelezen): telt niet. Leidende winkel zelf: telt niet.
        sale(&conn, "woo", "OUD", "HOES-1", 5, "2000-01-01T00:00:00Z");
        sale(&conn, "shopify", "S1", "HOES-1", 1, LATER);
        // Na het aanzetten: bol.com 1 en WooCommerce 1 (hoofdletters maken niet uit) → Shopify 3 → 1.
        sale(&conn, "bol", "L1", "hoes-1", 1, LATER);
        sale(&conn, "woo", "W1", "HOES-1", 1, LATER);
        // Dubbele SKU in de leidende winkel: overgeslagen met reden.
        sale(&conn, "bol", "L2", "DUBBEL", 1, LATER);
        let o = aftrek_run(&conn, &p, &shop(), "shopify", "shopify").unwrap();
        assert_eq!((o.routine, o.waiting), (0, 1), "{o:?}");
        assert!(o.skipped.iter().any(|s| s.contains("niet eenduidig")), "{o:?}");
        let ops = stock_ops(&conn);
        assert_eq!(ops.len(), 1);
        assert!(ops[0].1.contains("3 → 1"), "{ops:?}");
        assert!(aftrek_config(&conn).unwrap().last_note.unwrap().contains("2 verkoopregel"));
        // Tweede ronde: dezelfde regels tellen nooit opnieuw.
        let o2 = aftrek_run(&conn, &p, &shop(), "shopify", "shopify").unwrap();
        assert_eq!((o2.routine, o2.waiting), (0, 0));
        assert_eq!(stock_ops(&conn).len(), 1);
        let counted: i64 = conn.query_row("SELECT COUNT(*) FROM voorraad_aftrek_regels", [], |r| r.get(0)).unwrap();
        assert_eq!(counted, 2);
        assert!(aftrek_config(&conn).unwrap().last_note.unwrap().contains("2 verkoopregel"), "'laatste keer' alleen bij echt klaarzetten");
    }

    #[test]
    fn b349_wacht_bij_wachtende_wijziging_en_telt_later_samen() {
        let (_d, p, conn) = setup();
        seed(&conn);
        conn.execute("UPDATE shopify_variants SET inventory = 5 WHERE sku = 'HOES-1'", []).unwrap();
        set_aftrek(&conn, &p, true).unwrap();
        sale(&conn, "bol", "A", "HOES-1", 1, LATER);
        aftrek_run(&conn, &p, &shop(), "shopify", "shopify").unwrap();
        let first = stock_ops(&conn);
        assert!(first[0].1.contains("5 → 4"), "{first:?}");
        // Terwijl die wacht op goedkeuring komen er twee verkopen bij: overslaan, niets kwijt.
        sale(&conn, "bol", "B", "HOES-1", 1, LATER);
        sale(&conn, "woo", "C", "HOES-1", 2, LATER);
        let o = aftrek_run(&conn, &p, &shop(), "shopify", "shopify").unwrap();
        assert!(o.skipped.iter().any(|s| s.contains("wacht al")), "{o:?}");
        assert_eq!(stock_ops(&conn).len(), 1);
        // Uitgevoerd, maar nog niet in een nieuwe momentopname te zien: nog steeds wachten.
        conn.execute("UPDATE app_actions SET status = 'gedaan', updated_at = ?1 WHERE id = ?2", params![now(), first[0].0]).unwrap();
        aftrek_run(&conn, &p, &shop(), "shopify", "shopify").unwrap();
        assert_eq!(stock_ops(&conn).len(), 1);
        // Nieuwe momentopname (voorraad 4): de wachtende verkopen gaan samen af, 4 − 3 = 1.
        conn.execute("UPDATE shopify_variants SET inventory = 4 WHERE sku = 'HOES-1'", []).unwrap();
        conn.execute("INSERT INTO shopify_sync (id, shop_name, currency, last_sync) VALUES (1, 'Winkel', 'EUR', ?1)", [LATER]).unwrap();
        let o = aftrek_run(&conn, &p, &shop(), "shopify", "shopify").unwrap();
        assert_eq!(o.waiting, 1, "{o:?}");
        let ops = stock_ops(&conn);
        assert_eq!(ops.len(), 2);
        assert!(ops[1].1.contains("4 → 1"), "{ops:?}");
    }

    #[test]
    fn b349_mislukt_telt_opnieuw_maar_niet_elke_ronde_en_nooit_onder_nul() {
        let (_d, p, conn) = setup();
        seed(&conn);
        set_aftrek(&conn, &p, true).unwrap();
        sale(&conn, "bol", "A", "HOES-1", 10, LATER);
        aftrek_run(&conn, &p, &shop(), "shopify", "shopify").unwrap();
        let ops = stock_ops(&conn);
        assert!(ops[0].1.contains("3 → 0"), "niet onder 0: {ops:?}");
        // Mislukt: de regel telt weer mee, maar dezelfde poging pas na een tijd opnieuw.
        conn.execute("UPDATE app_actions SET status = 'mislukt' WHERE id = ?1", [ops[0].0]).unwrap();
        aftrek_run(&conn, &p, &shop(), "shopify", "shopify").unwrap();
        assert_eq!(stock_ops(&conn).len(), 1, "niet elke ronde opnieuw");
        conn.execute("DELETE FROM voorraad_sync_tries", []).unwrap();
        let o = aftrek_run(&conn, &p, &shop(), "shopify", "shopify").unwrap();
        assert_eq!(o.waiting, 1, "{o:?}");
        // Staat de leidende voorraad al op 0, dan valt er niets af te halen: meegeteld, geen kaart.
        conn.execute("UPDATE app_actions SET status = 'afgewezen'", []).unwrap();
        conn.execute("UPDATE shopify_variants SET inventory = 0 WHERE sku = 'HOES-1'", []).unwrap();
        sale(&conn, "woo", "Z", "HOES-1", 1, LATER);
        let o = aftrek_run(&conn, &p, &shop(), "shopify", "shopify").unwrap();
        assert!(o.skipped.iter().any(|s| s.contains("staat al op 0")), "{o:?}");
        let again = aftrek_run(&conn, &p, &shop(), "shopify", "shopify").unwrap();
        assert!(again.skipped.is_empty(), "{again:?}");
    }

    #[test]
    fn b349_noodstop_en_pauze_gelden() {
        let (_d, p, conn) = setup();
        seed(&conn);
        set_aftrek(&conn, &p, true).unwrap();
        sale(&conn, "bol", "A", "HOES-1", 1, LATER);
        crate::bedrijfsacties::set_paused(&conn, &p, true).unwrap();
        let o = aftrek_run(&conn, &p, &shop(), "shopify", "shopify").unwrap();
        assert!(o.skipped[0].contains("pauze") && stock_ops(&conn).is_empty());
        crate::bedrijfsacties::set_paused(&conn, &p, false).unwrap();
        crate::store::set_emergency_stop(&p, true, "test").unwrap();
        assert!(aftrek_run(&conn, &p, &shop(), "shopify", "shopify").unwrap_err().contains("noodstop"));
        assert!(stock_ops(&conn).is_empty());
        crate::store::set_emergency_stop(&p, false, "").unwrap();
        // Na de pauze gaat de verkoop alsnog af (niets kwijt).
        assert_eq!(aftrek_run(&conn, &p, &shop(), "shopify", "shopify").unwrap().waiting, 1);
    }

    #[test]
    fn b349_gelijk_houden_draait_een_verkoop_elders_niet_terug() {
        let (_d, p, conn) = setup();
        seed(&conn);
        set_config(&conn, &p, true, "shopify").unwrap();
        set_aftrek(&conn, &p, true).unwrap();
        // bol.com verkocht 1 (bol.com 5 → 4 bij bol zelf); Shopify (leidend) staat nog op 3.
        conn.execute("UPDATE bol_offers SET stock = 4 WHERE offer_id = 'b1'", []).unwrap();
        sale(&conn, "bol", "A", "HOES-1", 1, LATER);
        let o = run(&conn, &p, &shop(), "shopify", "shopify").unwrap();
        assert_eq!((o.routine, o.waiting), (0, 0), "nog niet afgehaald: bol.com niet terugzetten: {o:?}");
        assert!(o.skipped.iter().any(|s| s.contains("wachten tot verkopen elders")), "{o:?}");
        assert_eq!(crate::approvals::pending_count(&conn).unwrap(), 0);
        aftrek_run(&conn, &p, &shop(), "shopify", "shopify").unwrap();
        let ops = stock_ops(&conn);
        assert!(ops[0].1.contains("3 → 2"), "{ops:?}");
        // Wijziging wacht op goedkeuring: gelijk houden wacht nog steeds.
        assert_eq!(run(&conn, &p, &shop(), "shopify", "shopify").unwrap().waiting, 0);
        // Uitgevoerd en in een nieuwe momentopname (Shopify 2): nu gaan bol.com 4 → 2 en WooCommerce 3 → 2.
        conn.execute("UPDATE app_actions SET status = 'gedaan', updated_at = ?1 WHERE id = ?2", params![now(), ops[0].0]).unwrap();
        conn.execute("UPDATE shopify_variants SET inventory = 2 WHERE sku = 'HOES-1'", []).unwrap();
        conn.execute("INSERT INTO shopify_sync (id, shop_name, currency, last_sync) VALUES (1, 'Winkel', 'EUR', ?1)", [LATER]).unwrap();
        let o = run(&conn, &p, &shop(), "shopify", "shopify").unwrap();
        assert_eq!(o.waiting, 2, "{o:?}");
        let bol: i64 = conn.query_row("SELECT COUNT(*) FROM app_actions WHERE title LIKE 'bol.com voorraad%4 → 2'", [], |r| r.get(0)).unwrap();
        assert_eq!(bol, 1);
    }

    #[test]
    fn b349_fout_bij_klaarzetten_maakt_regels_weer_vrij_zonder_dubbel() {
        let (_d, p, conn) = setup();
        seed(&conn);
        set_aftrek(&conn, &p, true).unwrap();
        sale(&conn, "bol", "A", "HOES-1", 1, LATER);
        // Zonder gekoppelde Shopify-winkel weigert propose_stock: niets meegeteld.
        let o = aftrek_run(&conn, &p, &Settings::default(), "shopify", "shopify").unwrap();
        assert!(o.skipped.iter().any(|s| s.contains("Koppel eerst")), "{o:?}");
        let n = |c: &Connection| c.query_row("SELECT COUNT(*) FROM voorraad_aftrek_regels", [], |r| r.get::<_, i64>(0)).unwrap();
        assert_eq!(n(&conn), 0, "regels weer vrij");
        conn.execute("DELETE FROM voorraad_sync_tries", []).unwrap();
        assert_eq!(aftrek_run(&conn, &p, &shop(), "shopify", "shopify").unwrap().waiting, 1);
        assert_eq!(n(&conn), 1);
        let id: i64 = conn.query_row("SELECT action_id FROM voorraad_aftrek_regels", [], |r| r.get(0)).unwrap();
        assert_eq!(id, stock_ops(&conn)[0].0, "na het klaarzetten hoort de regel bij de wijziging");
        // Onderbroken klaarzetten (regel met action_id 0): blijft meegeteld, nooit een tweede aftrek.
        conn.execute("UPDATE voorraad_aftrek_regels SET action_id = 0", []).unwrap();
        conn.execute("DELETE FROM business_ops", []).unwrap();
        conn.execute("DELETE FROM voorraad_sync_tries", []).unwrap();
        assert_eq!(aftrek_run(&conn, &p, &shop(), "shopify", "shopify").unwrap(), Outcome::default());
        assert_eq!(stock_ops(&conn).len(), 0);
    }

    #[test]
    fn b349_negatieve_voorraad_gaat_nooit_omhoog() {
        let (_d, p, conn) = setup();
        seed(&conn);
        conn.execute("UPDATE shopify_variants SET inventory = -2 WHERE sku = 'HOES-1'", []).unwrap();
        set_aftrek(&conn, &p, true).unwrap();
        sale(&conn, "bol", "A", "HOES-1", 1, LATER);
        let o = aftrek_run(&conn, &p, &shop(), "shopify", "shopify").unwrap();
        assert_eq!((o.routine, o.waiting), (0, 0));
        assert!(o.skipped.iter().any(|s| s.contains("staat al op -2")), "{o:?}");
        assert!(stock_ops(&conn).is_empty());
        let n: i64 = conn.query_row("SELECT COUNT(*) FROM voorraad_aftrek_regels WHERE action_id IS NULL", [], |r| r.get(0)).unwrap();
        assert_eq!(n, 1, "wel meegeteld");
    }

    #[test]
    fn b349_sleutel_zonder_actie_blokkeert_alleen_kort() {
        let (_d, p, conn) = setup();
        seed(&conn);
        set_aftrek(&conn, &p, true).unwrap();
        sale(&conn, "bol", "A", "HOES-1", 1, LATER);
        // Een andere agent zet net een Shopify-voorraadwijziging klaar (sleutel vastgelegd, actie nog 0).
        conn.execute(
            "INSERT INTO business_ops (op_key, action_id, agent_id, action, routine, created_at) VALUES ('shopify.voorraad:gid://shopify/ProductVariant/11:3:9', 0, 'shopify', 'shopify.voorraad', 0, ?1)",
            [now()],
        )
        .unwrap();
        let o = aftrek_run(&conn, &p, &shop(), "shopify", "shopify").unwrap();
        assert!(o.skipped.iter().any(|s| s.contains("wacht al")), "{o:?}");
        // Ouder dan een uur: een onderbroken poging, die blokkeert niet meer.
        conn.execute("UPDATE business_ops SET created_at = '2000-01-01T00:00:00Z'", []).unwrap();
        assert_eq!(aftrek_run(&conn, &p, &shop(), "shopify", "shopify").unwrap().waiting, 1);
    }

    #[test]
    fn b349_onkoppelbare_sku_telt_na_een_week_als_overgeslagen() {
        let (_d, p, conn) = setup();
        seed(&conn);
        set_aftrek(&conn, &p, true).unwrap();
        conn.execute("UPDATE voorraad_aftrek SET since = '2000-01-01T00:00:00Z'", []).unwrap();
        sale(&conn, "bol", "OUD", "ONBEKEND", 1, "2001-01-01T00:00:00Z");
        sale(&conn, "bol", "NIEUW", "ONBEKEND", 1, LATER);
        let o = aftrek_run(&conn, &p, &shop(), "shopify", "shopify").unwrap();
        assert!(o.skipped.iter().any(|s| s.contains("ouder dan 7 dagen")), "{o:?}");
        let ids: Vec<String> = conn.prepare("SELECT line_id FROM voorraad_aftrek_regels").unwrap().query_map([], |r| r.get(0)).unwrap().map(Result::unwrap).collect();
        assert_eq!(ids, vec!["OUD".to_string()], "alleen de oude regel als overgeslagen meegeteld");
    }

    #[test]
    fn b349_niet_terugzetten_zolang_bestellingen_niet_gelezen_zijn() {
        let (_d, p, conn) = setup();
        seed(&conn);
        set_config(&conn, &p, true, "shopify").unwrap();
        set_aftrek(&conn, &p, true).unwrap();
        // bol.com-voorraad is net gelezen, de bestellingen (nog) niet: een verkoop daar kan nog onbekend zijn.
        conn.execute("INSERT INTO bol_sync (id, last_sync) VALUES (1, ?1)", [now()]).unwrap();
        let o = run(&conn, &p, &shop(), "shopify", "shopify").unwrap();
        assert_eq!((o.routine, o.waiting), (0, 0), "{o:?}");
        assert!(o.skipped.iter().any(|s| s.contains("bestellingen van bol.com")), "{o:?}");
        // Bestellingen gelezen (minstens zo vers): nu gaat bol.com 5 → 3.
        crate::verkopen::mark_read(&conn, "bol").unwrap();
        assert_eq!(run(&conn, &p, &shop(), "shopify", "shopify").unwrap().waiting, 1);
        // Met de aftrek uit verandert er niets aan het gewone gelijk houden.
        conn.execute("UPDATE bol_sync SET last_sync = ?1", [LATER]).unwrap();
        set_aftrek(&conn, &p, false).unwrap();
        assert!(!run(&conn, &p, &shop(), "shopify", "shopify").unwrap().skipped.iter().any(|s| s.contains("bestellingen")));
    }

    #[test]
    fn b349_regels_zonder_sku_na_een_week_eenmalig_overgeslagen() {
        let (_d, p, conn) = setup();
        seed(&conn);
        set_aftrek(&conn, &p, true).unwrap();
        conn.execute("UPDATE voorraad_aftrek SET since = '2000-01-01T00:00:00Z'", []).unwrap();
        sale(&conn, "bol", "OUD", "", 1, "2001-01-01T00:00:00Z");
        sale(&conn, "bol", "NIEUW", "", 1, LATER);
        let o = aftrek_run(&conn, &p, &shop(), "shopify", "shopify").unwrap();
        assert!(o.skipped.iter().any(|s| s.contains("zonder SKU, ouder dan 7 dagen")), "{o:?}");
        let ids: Vec<String> = conn.prepare("SELECT line_id FROM voorraad_aftrek_regels").unwrap().query_map([], |r| r.get(0)).unwrap().map(Result::unwrap).collect();
        assert_eq!(ids, vec!["OUD".to_string()]);
        // Volgende ronde: niet opnieuw gemeld; de verse regel wacht stil.
        assert_eq!(aftrek_run(&conn, &p, &shop(), "shopify", "shopify").unwrap(), Outcome::default());
        // Krijgt de oude regel later een SKU, dan gaat die oude verkoop er niet alsnog af.
        conn.execute("UPDATE channel_sales SET sku = 'HOES-1' WHERE line_id = 'OUD'", []).unwrap();
        aftrek_run(&conn, &p, &shop(), "shopify", "shopify").unwrap();
        assert!(stock_ops(&conn).is_empty());
    }

    #[test]
    fn b349_andere_leidende_winkel_telt_vanaf_dan() {
        let (_d, p, conn) = setup();
        set_aftrek(&conn, &p, true).unwrap();
        conn.execute("UPDATE voorraad_aftrek SET since = '2000-01-01T00:00:00Z'", []).unwrap();
        set_config(&conn, &p, false, "bol").unwrap();
        assert!(aftrek_config(&conn).unwrap().since.unwrap().as_str() > "2000-01-01T00:00:00Z");
    }
}
