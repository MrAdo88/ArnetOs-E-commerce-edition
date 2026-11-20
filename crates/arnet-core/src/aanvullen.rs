//! Aanvulvoorstel bij lage voorraad (B222). Rekent alleen; ARNET bestelt en betaalt nooit iets.
//!
//! Per Shopify-variant met voorraadbeheer:
//! - verkocht in de laatste 30 dagen (Shopify-bestellingen, geannuleerde niet; op SKU, anders per product);
//! - gemiddelde per dag, en hoeveel dagen de voorraad nog meegaat;
//! - levertijd van de leverancier (Dropshipping → leverancier), anders een aanname van 14 dagen (eerlijk vermeld);
//! - voorstel: genoeg voor de levertijd plus 14 dagen, min wat er nog is.
//!
//! Alleen producten die binnen levertijd + 7 dagen op raken (of al op zijn of op de "bijna op"-grens staan)
//! komen in de lijst. Zonder verkopen in 30 dagen: geen voorstel ("niet aanvullen tot er weer verkocht wordt").
//! Verkopen op bol.com en WooCommerce tellen mee op SKU (B223, `verkopen`); bol.com pas vanaf het koppelen.

use rusqlite::{params, Connection};
use serde::Serialize;

fn err(e: rusqlite::Error) -> String {
    e.to_string()
}

pub const DAYS: i64 = 30;
pub const DEFAULT_LEAD: i64 = 14;
/// Voorraad voor zoveel dagen na de levering.
pub const COVER: i64 = 14;
/// Waarschuwen als de voorraad binnen levertijd + zoveel dagen op is.
pub const MARGIN: i64 = 7;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Suggestion {
    pub variant_id: String,
    pub name: String,
    pub sku: Option<String>,
    pub stock: i64,
    pub sold_30d: i64,
    /// Gemiddeld verkocht per dag (×100 voor exacte weergave: 25 = 0,25 per dag).
    pub per_day_x100: i64,
    /// Dagen tot op (None = geen verkoop, dus onbekend).
    pub days_left: Option<i64>,
    pub lead_days: i64,
    /// true = levertijd is een aanname (geen leverancier ingevuld).
    pub lead_assumed: bool,
    pub supplier: Option<String>,
    pub supplier_url: Option<String>,
    /// Voorgesteld aantal om te bestellen (0 = niet nodig of geen verkoop).
    pub order_qty: i64,
    pub reason: String,
}

/// Verkocht per sleutel (SKU in kleine letters, of "product:<id>") in de laatste `DAYS` dagen.
fn sold(conn: &Connection) -> Result<std::collections::HashMap<String, i64>, String> {
    let since = (chrono::Local::now() - chrono::Duration::days(DAYS)).format("%Y-%m-%d").to_string();
    let mut stmt = conn
        .prepare(
            "SELECT l.sku, l.product_id, SUM(l.quantity) FROM shopify_order_lines l JOIN shopify_orders o ON o.id = l.order_id
             WHERE o.cancelled = 0 AND o.day >= ?1 GROUP BY l.sku, l.product_id",
        )
        .map_err(err)?;
    let rows = stmt.query_map(params![since], |r| Ok((r.get::<_, Option<String>>(0)?, r.get::<_, Option<String>>(1)?, r.get::<_, i64>(2)?))).map_err(err)?;
    let mut out = std::collections::HashMap::new();
    // B223: bol.com en WooCommerce op SKU (bol.com via de referentie van de aanbieding).
    for (sku, channel, qty) in crate::verkopen::sold_by_sku(conn, &since)? {
        *out.entry(sku.clone()).or_insert(0) += qty;
        *out.entry(format!("{channel}:{sku}")).or_insert(0) += qty;
    }
    for row in rows {
        let (sku, product, qty) = row.map_err(err)?;
        if let Some(s) = sku.filter(|s| !s.trim().is_empty()) {
            *out.entry(s.trim().to_lowercase()).or_insert(0) += qty;
        }
        if let Some(p) = product {
            *out.entry(format!("product:{p}")).or_insert(0) += qty;
        }
    }
    Ok(out)
}

/// Aanvulvoorstellen, de meest dringende eerst. Schrijft niets.
pub fn suggestions(conn: &Connection) -> Result<Vec<Suggestion>, String> {
    let sold = sold(conn)?;
    let variants = crate::shopify_schrijven::variants(conn)?;
    // Hoeveel varianten per product (alleen dan mag een productverkoop als variantverkoop tellen).
    let mut per_product: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    for v in &variants {
        *per_product.entry(v.product_id.as_str()).or_insert(0) += 1;
    }
    let mut out = Vec::new();
    for v in &variants {
        if v.product_status != "ACTIVE" || v.inventory_item_id.is_none() {
            continue;
        }
        let Some(stock) = v.inventory else { continue };
        let by_sku = v.sku.as_deref().map(|s| s.trim().to_lowercase()).filter(|s| !s.is_empty()).and_then(|s| sold.get(&s).copied());
        let by_product = (per_product.get(v.product_id.as_str()) == Some(&1)).then(|| sold.get(&format!("product:{}", v.product_id)).copied()).flatten();
        let sold_30d = by_sku.or(by_product).unwrap_or(0);
        let (supplier, supplier_url, lead): (Option<String>, Option<String>, Option<i64>) = conn
            .query_row("SELECT supplier, url, lead_days FROM suppliers WHERE product_id = ?1", [&v.product_id], |r| Ok((Some(r.get(0)?), r.get::<_, Option<String>>(1)?, r.get(2)?)))
            .unwrap_or((None, None, None));
        let lead_days = lead.unwrap_or(DEFAULT_LEAD);
        let per_day_x100 = sold_30d * 100 / DAYS;
        let days_left = (sold_30d > 0).then(|| stock.max(0) * DAYS / sold_30d);
        let urgent = stock <= 0 || stock <= crate::shopify::LOW_STOCK || days_left.is_some_and(|d| d <= lead_days + MARGIN);
        if !urgent {
            continue;
        }
        // Uit welke winkels de verkoop komt (eerlijk: bol.com telt pas vanaf het koppelen).
        let sku_key = v.sku.as_deref().map(|s| s.trim().to_lowercase()).unwrap_or_default();
        let other: Vec<String> = [("bol", "bol.com"), ("woo", "WooCommerce")]
            .iter()
            .filter_map(|(c, n)| sold.get(&format!("{c}:{sku_key}")).filter(|q| **q > 0).map(|q| format!("{n} {q}")))
            .collect();
        let channels = if other.is_empty() { String::new() } else { format!(" (waarvan {}; bol.com telt vanaf het koppelen)", other.join(", ")) };
        let (order_qty, reason) = if sold_30d == 0 {
            (0, format!("Geen verkoop in {DAYS} dagen: niet aanvullen tot er weer verkocht wordt"))
        } else {
            let need = (sold_30d * (lead_days + COVER) + DAYS - 1) / DAYS;
            let qty = (need - stock.max(0)).max(0);
            (
                qty,
                format!(
                    "{sold_30d} verkocht in {DAYS} dagen{channels}; nog {} dag(en) voorraad; levertijd {lead_days} dagen{}; genoeg voor levertijd + {COVER} dagen",
                    days_left.unwrap_or(0),
                    if lead.is_none() { " (aanname: vul de leverancier in bij Dropshipping)" } else { "" }
                ),
            )
        };
        out.push(Suggestion {
            variant_id: v.id.clone(),
            name: v.name(),
            sku: v.sku.clone(),
            stock,
            sold_30d,
            per_day_x100,
            days_left,
            lead_days,
            lead_assumed: lead.is_none(),
            supplier,
            supplier_url: supplier_url.filter(|u| !u.is_empty()),
            order_qty,
            reason,
        });
    }
    out.sort_by_key(|s| (s.days_left.unwrap_or(i64::MAX), -s.order_qty));
    Ok(out)
}

/// Tekst voor een agent of ARIA (gereedschap `winkel.aanvullen`).
pub fn text(conn: &Connection) -> Result<String, String> {
    let list = suggestions(conn)?;
    if list.is_empty() {
        return Ok("Geen producten die binnenkort op raken (op basis van de Shopify-verkopen van de laatste 30 dagen). ARNET bestelt nooit zelf.".into());
    }
    let lines: Vec<String> = list
        .iter()
        .map(|s| {
            let who = s.supplier.as_deref().map(|x| format!(" bij {x}")).unwrap_or_default();
            if s.order_qty > 0 { format!("- {}: voorraad {}; bestel ongeveer {} stuks{who}. {}", s.name, s.stock, s.order_qty, s.reason) } else { format!("- {}: voorraad {}. {}", s.name, s.stock, s.reason) }
        })
        .collect();
    Ok(format!("Aanvulvoorstel (alleen advies; ARNET bestelt en betaalt niets):\n{}", lines.join("\n")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apps::tests::setup;

    fn variant(conn: &Connection, id: &str, product: &str, sku: &str, stock: i64) {
        conn.execute("INSERT OR IGNORE INTO shopify_products (id, title, status, inventory, tracks_inventory, price_cents) VALUES (?1, ?1, 'ACTIVE', 0, 1, 1000)", [product]).unwrap();
        conn.execute(
            "INSERT INTO shopify_variants (id, product_id, title, sku, price_cents, inventory, inventory_item_id) VALUES (?1, ?2, 'Default Title', ?3, 1000, ?4, 'item')",
            params![id, product, sku, stock],
        )
        .unwrap();
    }

    fn order(conn: &Connection, id: &str, days_ago: i64, product: &str, sku: &str, qty: i64, cancelled: bool) {
        let day = (chrono::Local::now() - chrono::Duration::days(days_ago)).format("%Y-%m-%d").to_string();
        conn.execute(
            "INSERT INTO shopify_orders (id, name, created_at, day, financial_status, cancelled, total_cents) VALUES (?1, ?1, ?2, ?2, 'PAID', ?3, 1000)",
            params![id, day, cancelled],
        )
        .unwrap();
        conn.execute("INSERT INTO shopify_order_lines (order_id, product_id, title, quantity, total_cents, unfulfilled, sku) VALUES (?1, ?2, 't', ?3, 1000, 0, ?4)", params![id, product, qty, sku]).unwrap();
    }

    #[test]
    fn rekent_met_verkoop_levertijd_en_eerlijke_aanname() {
        let (_d, _p, conn) = setup();
        variant(&conn, "v1", "p1", "HOES-1", 4); // 30 verkocht → 1 per dag → 4 dagen
        variant(&conn, "v2", "p2", "MAT-1", 100); // ruim genoeg
        variant(&conn, "v3", "p3", "OUD-1", 2); // geen verkoop
        order(&conn, "o1", 2, "p1", "HOES-1", 20, false);
        order(&conn, "o2", 10, "p1", "HOES-1", 10, false);
        order(&conn, "o3", 3, "p1", "HOES-1", 50, true); // geannuleerd: telt niet
        order(&conn, "o4", 40, "p1", "HOES-1", 99, false); // te oud
        order(&conn, "o5", 1, "p2", "MAT-1", 3, false);
        let list = suggestions(&conn).unwrap();
        assert_eq!(list.len(), 2, "{list:?}");
        let h = &list[0];
        assert_eq!((h.name.as_str(), h.sold_30d, h.days_left, h.lead_days, h.lead_assumed), ("p1", 30, Some(4), 14, true));
        // 30/30 per dag × (14 + 14) dagen = 28, min 4 op voorraad = 24.
        assert_eq!(h.order_qty, 24);
        assert!(h.reason.contains("aanname"));
        let o = &list[1];
        assert_eq!((o.name.as_str(), o.order_qty), ("p3", 0));
        assert!(o.reason.contains("Geen verkoop"));
        // Met een leverancier en levertijd van 3 dagen: 1 × (3 + 14) = 17 − 4 = 13.
        conn.execute("INSERT INTO suppliers (product_id, supplier, url, shipping_cents, lead_days, updated_at) VALUES ('p1', 'Bamboe BV', 'https://bamboe.nl', 0, 3, '2026-11-20T00:00:00Z')", []).unwrap();
        let h = suggestions(&conn).unwrap().remove(0);
        assert_eq!((h.order_qty, h.lead_assumed, h.supplier.as_deref()), (13, false, Some("Bamboe BV")));
        // B223: verkoop op bol.com (zelfde SKU) telt mee: 30 + 15 = 45 → 1,5 per dag × 17 = 26 − 4 = 22.
        let day = chrono::Local::now().format("%Y-%m-%d").to_string();
        conn.execute("INSERT INTO channel_sales (channel, line_id, order_id, at, day, sku, ean, quantity, seen_at) VALUES ('bol', 'I1', 'A1', '2026-01-01T00:00:00Z', ?1, 'hoes-1', '871', 15, '2026-01-01T00:00:00Z')", [&day]).unwrap();
        let h = suggestions(&conn).unwrap().remove(0);
        assert_eq!((h.sold_30d, h.order_qty), (45, 22));
        assert!(h.reason.contains("waarvan bol.com 15"), "{}", h.reason);
        conn.execute("DELETE FROM channel_sales", []).unwrap();
        let t = text(&conn).unwrap();
        assert!(t.contains("bestel ongeveer 13 stuks bij Bamboe BV") && t.contains("ARNET bestelt en betaalt niets"), "{t}");
    }
}
