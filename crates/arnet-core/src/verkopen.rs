//! Verkopen op bol.com en WooCommerce (B223), voor het aanvulvoorstel (`aanvullen`). Alleen lezen.
//!
//! - WooCommerce: `GET /orders?after=...` (30 dagen terug). Geannuleerd, terugbetaald, mislukt, concept en
//!   wachtend op betaling tellen niet.
//! - bol.com: `GET /retailer/orders?status=ALL&fulfilment-method=ALL` (Orders API v10). bol.com toont afgehandelde
//!   bestellingen maar 48 uur; daarom bewaart ARNET elke ronde wat het ziet. De bol.com-verkoop telt dus mee vanaf
//!   het moment dat bol.com gekoppeld is, niet 30 dagen terug (eerlijk vermeld in het voorstel).
//! - Elke orderregel wordt één keer bewaard (kanaal + regel-ID); geannuleerde aantallen tellen niet.

use crate::store::now;
use rusqlite::{params, Connection};
use serde_json::Value;

fn err(e: rusqlite::Error) -> String {
    e.to_string()
}

/// Eén orderregel.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub line_id: String,
    pub order_id: String,
    /// UTC-tijdstip van de bestelling.
    pub at: String,
    pub sku: String,
    pub ean: String,
    pub quantity: i64,
}

fn local_day(at: &str) -> String {
    chrono::DateTime::parse_from_rfc3339(at).map(|d| d.with_timezone(&chrono::Local).format("%Y-%m-%d").to_string()).unwrap_or_default()
}

/// Bewaart regels van één kanaal (bol of woo); een bekende regel wordt bijgewerkt (bijv. later geannuleerd).
pub fn store(conn: &Connection, channel: &str, lines: &[Line]) -> Result<usize, String> {
    let tx = conn.unchecked_transaction().map_err(err)?;
    for l in lines {
        tx.execute(
            "INSERT INTO channel_sales (channel, line_id, order_id, at, day, sku, ean, quantity, seen_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
             ON CONFLICT(channel, line_id) DO UPDATE SET quantity = ?8, sku = ?6, seen_at = ?9",
            params![channel, l.line_id, l.order_id, l.at, local_day(&l.at), l.sku, l.ean, l.quantity.max(0), now()],
        )
        .map_err(err)?;
    }
    tx.commit().map_err(err)?;
    Ok(lines.len())
}

/// WooCommerce-bestellingen opslaan: echte verkopen bewaren, en eerder opgeslagen regels van
/// bestellingen die inmiddels geannuleerd, terugbetaald of mislukt zijn op 0 zetten.
pub fn store_woo_orders(conn: &Connection, orders: &[Value]) -> Result<usize, String> {
    let lines = woo_lines(orders);
    let n = store(conn, "woo", &lines)?;
    let tx = conn.unchecked_transaction().map_err(err)?;
    for o in orders {
        if matches!(o["status"].as_str(), Some("processing" | "completed" | "on-hold")) {
            continue;
        }
        let oid = o["id"].as_i64().unwrap_or(0).to_string();
        if oid != "0" {
            tx.execute("UPDATE channel_sales SET quantity = 0, seen_at = ?1 WHERE channel = 'woo' AND order_id = ?2", params![now(), oid]).map_err(err)?;
        }
    }
    tx.commit().map_err(err)?;
    Ok(n)
}

/// WooCommerce-bestellingen → regels (alleen statussen die een echte verkoop zijn).
pub fn woo_lines(orders: &[Value]) -> Vec<Line> {
    let mut out = Vec::new();
    for o in orders {
        if !matches!(o["status"].as_str(), Some("processing" | "completed" | "on-hold")) {
            continue;
        }
        let at = o["date_created_gmt"].as_str().map(|d| if d.ends_with('Z') { d.to_string() } else { format!("{d}Z") }).unwrap_or_default();
        let oid = o["id"].as_i64().unwrap_or(0);
        for li in o["line_items"].as_array().into_iter().flatten() {
            out.push(Line {
                line_id: li["id"].as_i64().unwrap_or(0).to_string(),
                order_id: oid.to_string(),
                at: at.clone(),
                sku: li["sku"].as_str().unwrap_or_default().to_string(),
                ean: String::new(),
                quantity: li["quantity"].as_i64().unwrap_or(0),
            });
        }
    }
    out
}

/// bol.com-bestellingen → regels; het aantal is besteld min geannuleerd. De SKU volgt uit je referentie (EAN → aanbieding).
pub fn bol_lines(conn: &Connection, orders: &[Value]) -> Result<Vec<Line>, String> {
    let refs: std::collections::HashMap<String, String> = crate::bol::offers(conn)?.into_iter().map(|o| (o.ean, o.reference)).collect();
    let mut out = Vec::new();
    for o in orders {
        let at = o["orderPlacedDateTime"].as_str().unwrap_or_default().to_string();
        let at = chrono::DateTime::parse_from_rfc3339(&at).map(|d| d.with_timezone(&chrono::Utc).to_rfc3339_opts(chrono::SecondsFormat::Secs, true)).unwrap_or(at);
        let oid = o["orderId"].as_str().unwrap_or_default().to_string();
        for it in o["orderItems"].as_array().into_iter().flatten() {
            let ean = it["ean"].as_str().unwrap_or_default().to_string();
            out.push(Line {
                line_id: it["orderItemId"].as_str().map(str::to_string).unwrap_or_else(|| it["orderItemId"].to_string()),
                order_id: oid.clone(),
                at: at.clone(),
                sku: refs.get(&ean).cloned().unwrap_or_default(),
                ean,
                quantity: it["quantity"].as_i64().unwrap_or(0) - it["quantityCancelled"].as_i64().unwrap_or(0),
            });
        }
    }
    Ok(out)
}

/// Verkocht per SKU (kleine letters) en kanaal sinds `since_day` (lokale dag, JJJJ-MM-DD).
pub fn sold_by_sku(conn: &Connection, since_day: &str) -> Result<Vec<(String, String, i64)>, String> {
    let mut stmt = conn
        .prepare("SELECT lower(trim(sku)), channel, SUM(quantity) FROM channel_sales WHERE day >= ?1 AND trim(sku) <> '' GROUP BY lower(trim(sku)), channel")
        .map_err(err)?;
    let rows = stmt.query_map([since_day], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

/// Sinds wanneer (eerste regel) ARNET bol.com-verkopen bewaart; None = nog niets.
pub fn first_seen(conn: &Connection, channel: &str) -> Result<Option<String>, String> {
    conn.query_row("SELECT MIN(seen_at) FROM channel_sales WHERE channel = ?1", [channel], |r| r.get(0)).map_err(err)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apps::tests::setup;
    use serde_json::json;

    #[test]
    fn woo_alleen_echte_verkopen() {
        let orders = vec![
            json!({ "id": 1, "status": "completed", "date_created_gmt": "2026-11-18T10:00:00", "line_items": [{ "id": 11, "sku": "HOES-1", "quantity": 2 }] }),
            json!({ "id": 2, "status": "cancelled", "date_created_gmt": "2026-11-18T11:00:00", "line_items": [{ "id": 21, "sku": "HOES-1", "quantity": 5 }] }),
            json!({ "id": 3, "status": "pending", "date_created_gmt": "2026-11-18T12:00:00", "line_items": [{ "id": 31, "sku": "HOES-1", "quantity": 5 }] }),
        ];
        let l = woo_lines(&orders);
        assert_eq!(l.len(), 1);
        assert_eq!((l[0].sku.as_str(), l[0].quantity, l[0].at.as_str()), ("HOES-1", 2, "2026-11-18T10:00:00Z"));
    }

    #[test]
    fn bol_op_ean_naar_referentie_min_geannuleerd_en_nooit_dubbel() {
        let (_d, _p, conn) = setup();
        conn.execute("INSERT INTO bol_offers (offer_id, ean, reference, price_cents, tiered, stock, corrected_stock, on_hold) VALUES ('b1', '8712345678906', 'HOES-1', 2495, 0, 5, 5, 0)", []).unwrap();
        let orders = vec![json!({ "orderId": "A1", "orderPlacedDateTime": "2026-11-19T10:00:00+01:00",
            "orderItems": [{ "orderItemId": "I1", "ean": "8712345678906", "quantity": 3, "quantityCancelled": 1 }, { "orderItemId": "I2", "ean": "999", "quantity": 1, "quantityCancelled": 0 }] })];
        let l = bol_lines(&conn, &orders).unwrap();
        assert_eq!((l[0].sku.as_str(), l[0].quantity, l[0].at.as_str()), ("HOES-1", 2, "2026-11-19T09:00:00Z"));
        assert_eq!(l[1].sku, "", "onbekend EAN: geen SKU, telt niet mee in het voorstel");
        store(&conn, "bol", &l).unwrap();
        store(&conn, "bol", &l).unwrap();
        let sold = sold_by_sku(&conn, "2026-11-01").unwrap();
        assert_eq!(sold, vec![("hoes-1".to_string(), "bol".to_string(), 2)], "zelfde regel twee keer gezien = één keer geteld");
        assert!(first_seen(&conn, "bol").unwrap().is_some() && first_seen(&conn, "woo").unwrap().is_none());
    }

    #[test]
    fn woo_geannuleerde_order_zet_eerdere_verkoop_op_nul() {
        let (_d, _p, conn) = setup();
        let first = vec![json!({ "id": 42, "status": "processing", "date_created_gmt": "2026-11-18T10:00:00", "line_items": [{ "id": 421, "sku": "HOES-1", "quantity": 3 }] })];
        store_woo_orders(&conn, &first).unwrap();
        assert_eq!(sold_by_sku(&conn, "2026-11-01").unwrap(), vec![("hoes-1".to_string(), "woo".to_string(), 3)]);
        let cancelled = vec![json!({ "id": 42, "status": "cancelled", "date_created_gmt": "2026-11-18T10:00:00", "line_items": [{ "id": 421, "sku": "HOES-1", "quantity": 3 }] })];
        store_woo_orders(&conn, &cancelled).unwrap();
        assert_eq!(sold_by_sku(&conn, "2026-11-01").unwrap(), vec![("hoes-1".to_string(), "woo".to_string(), 0)]);
    }
}
