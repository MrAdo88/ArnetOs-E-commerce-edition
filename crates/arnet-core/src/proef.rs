//! Proefwijziging met de echte winkel (B351): eindtest C (wijzigen), E (uitvoeren) en H (controleren) uit het
//! plan Autonomous Business OS, in een paar klikken voor de gebruiker.
//!
//! 1. Starten: de voorraad van één gekozen Shopify-variant gaat **+1**. Dat is een gewone winkelactie
//!    (`bedrijfsacties::propose`): wacht op goedkeuring (of gaat als routine als de gebruiker dat aanzette).
//! 2. Na goedkeuring voert de agent-runtime de wijziging uit en leest Shopify terug; alleen dan "gecontroleerd".
//! 3. Terugzetten: dezelfde variant weer naar het oude aantal (verwacht +1 als huidige stand; is het intussen
//!    veranderd, dan weigert de uitvoering en gebeurt er niets).
//!
//! Geen eigen tabel: een proef herken je aan de vaste sleutel ("proef:op:…" en "proef:terug:…") in
//! `business_ops`. Eerlijk: wat niet is uitgevoerd heet "nog niet", mislukt/onzeker/afgewezen heet "nee".

use crate::shopify_schrijven::{self, AGENT_ID};
use crate::store::{Paths, Settings};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use serde_json::json;

fn err(e: rusqlite::Error) -> String {
    e.to_string()
}

pub const JA: &str = "ja";
pub const NEE: &str = "nee";
pub const NOG_NIET: &str = "nog niet";

/// Eén stap (de wijziging of het terugzetten) met de echte stand van de actie.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Step {
    pub action_id: i64,
    pub approval_id: i64,
    pub title: String,
    /// wacht_op_goedkeuring, bezig, gedaan, mislukt, onzeker, afgewezen
    pub status: String,
    pub result: Option<String>,
    pub error: Option<String>,
    pub created_at: String,
    pub routine: bool,
    /// Stand van de goedkeuring: wacht, goedgekeurd, automatisch (routine) of afgewezen.
    pub approval: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Check {
    /// C, E, H of T (terugzetten).
    pub code: String,
    pub label: String,
    /// ja, nee of nog niet.
    pub state: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Proof {
    pub up: Option<Step>,
    pub back: Option<Step>,
    pub checks: Vec<Check>,
    /// Kan nu (opnieuw) een proef starten / terugzetten.
    pub can_start: bool,
    /// Eindtest D: het testproduct als concept (laatste poging).
    pub product: Option<Step>,
    pub can_start_product: bool,
    pub can_revert: bool,
    /// Tekst om als bewijs te bewaren (alleen echte uitkomsten).
    pub evidence: String,
}

fn step(conn: &Connection, prefix: &str) -> Result<Option<(String, Step)>, String> {
    conn.query_row(
        "SELECT b.op_key, a.id, a.approval_id, a.title, a.status, a.result, a.error, b.created_at, b.routine, COALESCE(g.status, '')
         FROM business_ops b JOIN app_actions a ON a.id = b.action_id LEFT JOIN approvals g ON g.id = a.approval_id
         WHERE b.op_key LIKE ?1 ORDER BY b.created_at DESC, a.id DESC LIMIT 1",
        [format!("{prefix}%")],
        |r| {
            Ok((
                r.get::<_, String>(0)?,
                Step { action_id: r.get(1)?, approval_id: r.get(2)?, title: r.get(3)?, status: r.get(4)?, result: r.get(5)?, error: r.get(6)?, created_at: r.get(7)?, routine: r.get(8)?, approval: r.get(9)? },
            ))
        },
    )
    .optional()
    .map_err(err)
}

fn done(s: &Step) -> bool {
    s.status == "gedaan" && s.result.as_deref().is_some_and(|r| r.contains("gecontroleerd"))
}

fn failed(s: &Step) -> bool {
    matches!(s.status.as_str(), "mislukt" | "onzeker" | "afgewezen") || (s.status == "gedaan" && !done(s))
}

fn state(ok: bool, bad: bool) -> String {
    if ok { JA } else if bad { NEE } else { NOG_NIET }.to_string()
}

pub fn status(conn: &Connection) -> Result<Proof, String> {
    let product = product_step(conn)?;
    let can_start_product = product.as_ref().is_none_or(|s| s.status != "wacht_op_goedkeuring" && s.status != "bezig");
    let up = step(conn, "proef:op:")?;
    // Het terugzetten hoort bij de laatste proef: zelfde sleutel-staart (variant:oud:nieuw).
    let back = match &up {
        Some((key, _)) => step(conn, &key.replacen("proef:op:", "proef:terug:", 1))?,
        None => None,
    };
    let up = up.map(|(_, s)| s);
    let back = back.map(|(_, s)| s);
    let approved = up.as_ref().is_some_and(|s| matches!(s.approval.as_str(), crate::approvals::GOEDGEKEURD | crate::approvals::AUTOMATISCH));
    let rejected = up.as_ref().is_some_and(|s| s.approval == crate::approvals::AFGEWEZEN || s.status == "afgewezen");
    let checks = vec![
        Check { code: "C".into(), label: "Wijziging klaargezet en goedgekeurd".into(), state: state(approved, rejected) },
        Check { code: "E".into(), label: "Uitgevoerd in Shopify".into(), state: state(up.as_ref().is_some_and(|s| s.status == "gedaan"), up.as_ref().is_some_and(|s| matches!(s.status.as_str(), "mislukt" | "afgewezen"))) },
        Check { code: "H".into(), label: "Teruggelezen: het nieuwe aantal staat echt in Shopify".into(), state: state(up.as_ref().is_some_and(done), up.as_ref().is_some_and(failed)) },
        Check { code: "T".into(), label: "Teruggezet naar het oude aantal (en gecontroleerd)".into(), state: state(back.as_ref().is_some_and(done), back.as_ref().is_some_and(failed)) },
        Check {
            code: "D".into(),
            label: "Testproduct als concept aangemaakt en teruggelezen".into(),
            state: state(product.as_ref().is_some_and(product_done), product.as_ref().is_some_and(|s| matches!(s.status.as_str(), "mislukt" | "onzeker" | "afgewezen") || (s.status == "gedaan" && !product_done(s)))),
        },
    ];
    let finished = |s: &Option<Step>| s.as_ref().is_none_or(|s| s.status != "wacht_op_goedkeuring" && s.status != "bezig");
    let can_revert = up.as_ref().is_some_and(done) && back.as_ref().is_none_or(|b| matches!(b.status.as_str(), "mislukt" | "afgewezen"));
    // Opnieuw starten mag als de vorige proef klaar is: teruggezet, of niet gelukt (dan valt er niets terug te zetten).
    let can_start = finished(&up) && finished(&back) && (up.is_none() || back.as_ref().is_some_and(done) || up.as_ref().is_some_and(|s| !done(s)));
    let mut lines = Vec::new();
    for (label, s) in [("Wijziging", &up), ("Terugzetten", &back), ("Testproduct", &product)] {
        if let Some(s) = s {
            let outcome = s.result.clone().or_else(|| s.error.clone()).unwrap_or_else(|| s.status.replace('_', " "));
            lines.push(format!("{label} ({} UTC, actie #{}, {}): {} — {outcome}", s.created_at, s.action_id, if s.routine { "routine" } else { "met goedkeuring" }, s.title));
        }
    }
    Ok(Proof { up, back, checks, can_start, can_revert, product, can_start_product, evidence: lines.join("\n") })
}

/// Titel van het testproduct (eindtest D); herkenbaar en "mag weg".
pub const TEST_PRODUCT: &str = "ARNET-proef (mag weg)";

fn product_done(s: &Step) -> bool {
    s.status == "gedaan" && s.result.as_deref().is_some_and(|r| r.contains("aangemaakt en gecontroleerd"))
}

fn product_step(conn: &Connection) -> Result<Option<Step>, String> {
    conn.query_row(
        "SELECT a.id, a.approval_id, a.title, a.status, a.result, a.error, a.created_at, COALESCE(g.status, '')
         FROM app_actions a LEFT JOIN approvals g ON g.id = a.approval_id WHERE a.app = ?1 AND a.kind = ?2 AND a.title = ?3 ORDER BY a.id DESC LIMIT 1",
        params![shopify_schrijven::APP, shopify_schrijven::KIND, format!("Product als concept in Shopify: {TEST_PRODUCT}")],
        |r| Ok(Step { action_id: r.get(0)?, approval_id: r.get(1)?, title: r.get(2)?, status: r.get(3)?, result: r.get(4)?, error: r.get(5)?, created_at: r.get(6)?, routine: false, approval: r.get(7)? }),
    )
    .optional()
    .map_err(err)
}

/// Eindtest D: het testproduct als concept (niet zichtbaar voor klanten; wacht altijd op goedkeuring).
/// Verwijderen doet ARNET nooit; dat doe je zelf in Shopify.
pub fn start_product(conn: &Connection, paths: &Paths, settings: &Settings) -> Result<crate::apps::Action, String> {
    if !status(conn)?.can_start_product {
        return Err("Het testproduct staat al klaar: keur het goed of af bij Goedkeuringen".into());
    }
    shopify_schrijven::propose_product(conn, paths, settings, AGENT_ID, TEST_PRODUCT, "Testproduct van ARNET voor de eindtest. Staat als concept, niet zichtbaar voor klanten; je kunt het verwijderen.", "", &[], &["arnet-proef".to_string()])
}

#[allow(clippy::too_many_arguments)]
fn propose(conn: &Connection, paths: &Paths, v: &shopify_schrijven::Variant, item: &str, old: i64, new: i64, key: String, label: &str) -> Result<crate::bedrijfsacties::Proposed, String> {
    let title = format!("{label}: voorraad {} {old} → {new}", v.name());
    let payload = json!({ "inventory_item_id": item, "name": v.name(), "old": old, "new": new, "key": key });
    crate::bedrijfsacties::propose(
        conn,
        paths,
        AGENT_ID,
        crate::bedrijfsacties::VOORRAAD,
        shopify_schrijven::APP,
        shopify_schrijven::KIND_VOORRAAD,
        &title,
        &format!("Proef met je echte winkel (in Shopify, beschikbare voorraad). {title}"),
        &payload,
        crate::bedrijfsacties::Change::Stock { old, new },
        &key,
    )
}

/// Start een proef: voorraad van de variant +1 (wacht op goedkeuring of gaat als routine).
pub fn start(conn: &Connection, paths: &Paths, settings: &Settings, variant: &str) -> Result<crate::bedrijfsacties::Proposed, String> {
    if !crate::shopify::is_configured(settings) {
        return Err("Koppel eerst je Shopify-winkel bij Instellingen → Webshop".into());
    }
    if !status(conn)?.can_start {
        return Err("Er loopt al een proef: rond die eerst af (goedkeuren of afwijzen, daarna terugzetten)".into());
    }
    let v = shopify_schrijven::find_variant(conn, variant)?;
    let item = v.inventory_item_id.clone().ok_or_else(|| format!("Shopify gaf geen voorraadgegevens voor {}", v.name()))?;
    let old = v.inventory.ok_or_else(|| format!("Huidige voorraad van {} onbekend; haal eerst de winkelgegevens op", v.name()))?;
    if old >= 1_000_000 {
        return Err("Deze voorraad is te groot voor een proef".into());
    }
    let n: i64 = conn.query_row("SELECT COUNT(*) FROM business_ops WHERE op_key LIKE 'proef:op:%'", [], |r| r.get(0)).map_err(err)?;
    propose(conn, paths, &v, &item, old, old + 1, format!("proef:op:{item}:{old}:{}:{}", old + 1, n + 1), "Proefwijziging")
}

/// Zet de laatste geslaagde proef terug (verwacht in Shopify nog het nieuwe aantal; anders gebeurt er niets).
pub fn revert(conn: &Connection, paths: &Paths, settings: &Settings) -> Result<crate::bedrijfsacties::Proposed, String> {
    if !crate::shopify::is_configured(settings) {
        return Err("Koppel eerst je Shopify-winkel bij Instellingen → Webshop".into());
    }
    if !status(conn)?.can_revert {
        return Err("Er is geen uitgevoerde en gecontroleerde proef om terug te zetten".into());
    }
    let (key, s) = step(conn, "proef:op:")?.ok_or("Geen proef gevonden")?;
    let a = crate::apps::get_action(conn, s.action_id)?;
    let item = a.payload["inventory_item_id"].as_str().unwrap_or_default().to_string();
    let (old, new) = (a.payload["old"].as_i64().ok_or("Proef zonder oud aantal")?, a.payload["new"].as_i64().ok_or("Proef zonder nieuw aantal")?);
    let v = shopify_schrijven::variants(conn)?.into_iter().find(|v| v.inventory_item_id.as_deref() == Some(item.as_str())).ok_or("De variant van de proef staat niet meer in ARNET; haal de winkelgegevens op")?;
    let tries: i64 = conn.query_row("SELECT COUNT(*) FROM business_ops WHERE op_key LIKE ?1", params![format!("{}%", key.replacen("proef:op:", "proef:terug:", 1))], |r| r.get(0)).map_err(err)?;
    let back_key = format!("{}{}", key.replacen("proef:op:", "proef:terug:", 1), if tries > 0 { format!(":{}", tries + 1) } else { String::new() });
    propose(conn, paths, &v, &item, new, old, back_key, "Proef terugzetten")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apps::tests::setup;

    fn shop(conn: &Connection) -> Settings {
        conn.execute("INSERT INTO shopify_products (id, title, status, inventory, tracks_inventory, price_cents) VALUES ('gid://shopify/Product/1', 'Testmok', 'ACTIVE', 7, 1, 995)", []).unwrap();
        conn.execute(
            "INSERT INTO shopify_variants (id, product_id, title, sku, price_cents, inventory, inventory_item_id) VALUES ('gid://shopify/ProductVariant/1', 'gid://shopify/Product/1', 'Default Title', 'MOK-1', 995, 7, 'gid://shopify/InventoryItem/1')",
            [],
        )
        .unwrap();
        Settings { shopify_shop: "testwinkel".into(), ..Settings::default() }
    }

    fn finish(conn: &Connection, id: i64, status: &str, result: Option<&str>) {
        conn.execute("UPDATE app_actions SET status = ?1, result = ?2 WHERE id = ?3", params![status, result, id]).unwrap();
        let g = if status == "afgewezen" { crate::approvals::AFGEWEZEN } else { crate::approvals::GOEDGEKEURD };
        conn.execute("UPDATE approvals SET status = ?1 WHERE id = (SELECT approval_id FROM app_actions WHERE id = ?2)", params![g, id]).unwrap();
    }

    #[test]
    fn proef_plus_een_controle_en_terugzetten() {
        let (_d, p, conn) = setup();
        assert!(start(&conn, &p, &Settings::default(), "MOK-1").is_err(), "zonder winkel");
        let s = shop(&conn);
        let st = status(&conn).unwrap();
        assert!(st.can_start && !st.can_revert && st.checks.iter().all(|c| c.state == NOG_NIET));
        let up = start(&conn, &p, &s, "MOK-1").unwrap();
        assert!(up.action.title.contains("7 → 8"), "{}", up.action.title);
        assert!(up.waits_because.is_some(), "wacht op goedkeuring (geen routine aangezet)");
        assert_eq!(up.action.payload["old"], 7);
        assert!(start(&conn, &p, &s, "MOK-1").is_err(), "niet twee proeven tegelijk");
        assert!(revert(&conn, &p, &s).is_err(), "nog niets om terug te zetten");
        // Goedgekeurd en uitgevoerd, maar niet teruggelezen: H is "nee", nooit "ja".
        finish(&conn, up.action.id, "gedaan", Some("Onzeker: kijk in Shopify"));
        let st = status(&conn).unwrap();
        assert_eq!(st.checks.iter().map(|c| c.state.as_str()).collect::<Vec<_>>(), vec![JA, JA, NEE, NOG_NIET, NOG_NIET]);
        assert!(!st.can_revert && st.can_start);
        // Echt gecontroleerd.
        finish(&conn, up.action.id, "gedaan", Some("Voorraad Testmok aangepast en gecontroleerd in Shopify (Magazijn): 7 → 8"));
        let st = status(&conn).unwrap();
        assert_eq!(st.checks[2].state, JA);
        assert!(st.can_revert && !st.can_start);
        assert!(st.evidence.contains("gecontroleerd in Shopify") && st.evidence.contains("met goedkeuring"), "{}", st.evidence);
        // Terugzetten: van 8 naar 7, ook al staat in ARNET lokaal nog 7 (Shopify is nog niet opnieuw opgehaald).
        let back = revert(&conn, &p, &s).unwrap();
        assert!(back.action.title.contains("8 → 7"), "{}", back.action.title);
        assert_eq!((back.action.payload["old"].as_i64(), back.action.payload["new"].as_i64()), (Some(8), Some(7)));
        assert!(revert(&conn, &p, &s).is_err(), "niet dubbel terugzetten");
        finish(&conn, back.action.id, "gedaan", Some("Voorraad Testmok aangepast en gecontroleerd in Shopify (Magazijn): 8 → 7"));
        let st = status(&conn).unwrap();
        assert!(st.checks.iter().filter(|c| c.code != "D").all(|c| c.state == JA), "{:?}", st.checks);
        assert!(st.can_start && !st.can_revert);
    }

    #[test]
    fn testproduct_als_concept_alleen_gecontroleerd_is_ja() {
        let (_d, p, conn) = setup();
        assert!(start_product(&conn, &p, &Settings::default()).is_err(), "zonder winkel");
        let s = shop(&conn);
        let a = start_product(&conn, &p, &s).unwrap();
        assert!(a.title.ends_with(TEST_PRODUCT));
        assert_eq!(a.status, "wacht_op_goedkeuring", "altijd met goedkeuring");
        assert!(start_product(&conn, &p, &s).is_err(), "niet twee keer tegelijk");
        let d = |conn: &Connection| status(conn).unwrap().checks.into_iter().find(|c| c.code == "D").unwrap().state;
        assert_eq!(d(&conn), NOG_NIET);
        finish(&conn, a.id, "gedaan", Some("concept aangemaakt (teruglezen lukte niet: time-out; kijk in Shopify) in Shopify: ARNET-proef (mag weg)"));
        assert_eq!(d(&conn), NEE, "niet teruggelezen is nooit ja");
        let b = start_product(&conn, &p, &s).unwrap();
        finish(&conn, b.id, "gedaan", Some("concept aangemaakt en gecontroleerd in Shopify: ARNET-proef (mag weg) (niet zichtbaar voor klanten)"));
        assert_eq!(d(&conn), JA);
        assert!(status(&conn).unwrap().evidence.contains("Testproduct"));
    }

    #[test]
    fn afgewezen_proef_is_nee_en_mag_opnieuw() {
        let (_d, p, conn) = setup();
        let s = shop(&conn);
        let up = start(&conn, &p, &s, "MOK-1").unwrap();
        finish(&conn, up.action.id, "afgewezen", None);
        let st = status(&conn).unwrap();
        assert_eq!(st.checks[0].state, NEE);
        assert!(st.can_start);
        // Een nieuwe proef krijgt een eigen sleutel (geen "staat al klaar").
        assert!(start(&conn, &p, &s, "MOK-1").is_ok());
    }
}
