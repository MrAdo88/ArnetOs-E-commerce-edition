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
    /// Regelomzet in centen (incl. btw waar aangeleverd); `None` als de API geen prijs meegaf (nooit €0 verzonnen, B251).
    pub line_total_cents: Option<i64>,
    /// Valutacode (bijv. "EUR") wanneer bekend, anders leeg.
    pub currency: String,
}

fn local_day(at: &str) -> String {
    chrono::DateTime::parse_from_rfc3339(at).map(|d| d.with_timezone(&chrono::Local).format("%Y-%m-%d").to_string()).unwrap_or_default()
}

/// Bewaart regels van één kanaal (bol of woo); een bekende regel wordt bijgewerkt (bijv. later geannuleerd).
pub fn store(conn: &Connection, channel: &str, lines: &[Line]) -> Result<usize, String> {
    let tx = conn.unchecked_transaction().map_err(err)?;
    for l in lines {
        tx.execute(
            "INSERT INTO channel_sales (channel, line_id, order_id, at, day, sku, ean, quantity, line_total_cents, currency, seen_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
             ON CONFLICT(channel, line_id) DO UPDATE SET
                 quantity = ?8,
                 sku = ?6,
                 line_total_cents = COALESCE(?9, channel_sales.line_total_cents),
                 currency = CASE WHEN ?10 <> '' THEN ?10 ELSE channel_sales.currency END,
                 seen_at = ?11",
            params![channel, l.line_id, l.order_id, l.at, local_day(&l.at), l.sku, l.ean, l.quantity.max(0), l.line_total_cents, l.currency, now()],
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
            tx.execute(
                "UPDATE channel_sales SET quantity = 0, line_total_cents = CASE WHEN line_total_cents IS NOT NULL THEN 0 ELSE NULL END, seen_at = ?1 WHERE channel = 'woo' AND order_id = ?2",
                params![now(), oid],
            )
            .map_err(err)?;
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
        let currency = o["currency"].as_str().map(|c| c.trim().to_ascii_uppercase()).unwrap_or_default();
        for li in o["line_items"].as_array().into_iter().flatten() {
            let line_total_cents = li["total"]
                .as_str()
                .filter(|s| !s.trim().is_empty())
                .and_then(crate::shopify::parse_money)
                .map(|net| {
                    let tax = li["total_tax"]
                        .as_str()
                        .filter(|s| !s.trim().is_empty())
                        .and_then(crate::shopify::parse_money)
                        .unwrap_or(0);
                    net + tax
                });
            out.push(Line {
                line_id: li["id"].as_i64().unwrap_or(0).to_string(),
                order_id: oid.to_string(),
                at: at.clone(),
                sku: li["sku"].as_str().unwrap_or_default().to_string(),
                ean: String::new(),
                quantity: li["quantity"].as_i64().unwrap_or(0),
                line_total_cents,
                currency: if line_total_cents.is_some() { currency.clone() } else { String::new() },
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
            let quantity = (it["quantity"].as_i64().unwrap_or(0) - it["quantityCancelled"].as_i64().unwrap_or(0)).max(0);
            let line_total_cents = it["unitPrice"]
                .as_f64()
                .filter(|p| p.is_finite() && *p >= 0.0)
                .map(|p| (p * 100.0).round() as i64 * quantity);
            out.push(Line {
                line_id: it["orderItemId"].as_str().map(str::to_string).unwrap_or_else(|| it["orderItemId"].to_string()),
                order_id: oid.clone(),
                at: at.clone(),
                sku: refs.get(&ean).cloned().unwrap_or_default(),
                ean,
                quantity,
                line_total_cents,
                currency: if line_total_cents.is_some() { "EUR".into() } else { String::new() },
            });
        }
    }
    Ok(out)
}

/// B566: Amazon-bestellingen (Orders API v0) → één regel per bestelling. De Orders API geeft per bestelling geen SKU's
/// (daarvoor is per bestelling een aparte, trage aanroep nodig), dus de SKU blijft leeg: deze regels tellen mee voor
/// "kwam er iets binnen" (stille week), niet voor verkopen per product of voorraad doortellen. Geannuleerd = aantal 0.
pub fn amazon_lines(orders: &[Value]) -> Vec<Line> {
    let mut out = Vec::new();
    for o in orders {
        let oid = o["AmazonOrderId"].as_str().unwrap_or_default().trim().to_string();
        let at = o["PurchaseDate"].as_str().and_then(|d| chrono::DateTime::parse_from_rfc3339(d).ok()).map(|d| d.with_timezone(&chrono::Utc).to_rfc3339_opts(chrono::SecondsFormat::Secs, true));
        let (Some(at), false) = (at, oid.is_empty()) else { continue };
        let geannuleerd = o["OrderStatus"].as_str() == Some("Canceled");
        let stuks = o["NumberOfItemsShipped"].as_i64().unwrap_or(0) + o["NumberOfItemsUnshipped"].as_i64().unwrap_or(0);
        let quantity = if geannuleerd { 0 } else { stuks.max(1) };
        let total = o["OrderTotal"]["Amount"].as_str().filter(|s| !s.trim().is_empty()).and_then(crate::shopify::parse_money);
        let line_total_cents = total.map(|t| if geannuleerd { 0 } else { t });
        out.push(Line {
            line_id: oid.clone(),
            order_id: oid,
            at,
            sku: String::new(),
            ean: String::new(),
            quantity,
            line_total_cents,
            currency: if line_total_cents.is_some() { o["OrderTotal"]["CurrencyCode"].as_str().unwrap_or_default().trim().to_ascii_uppercase() } else { String::new() },
        });
    }
    out
}

/// Verkocht per SKU (kleine letters) en kanaal sinds `since_day` (lokale dag, JJJJ-MM-DD).
pub fn sold_by_sku(conn: &Connection, since_day: &str) -> Result<Vec<(String, String, i64)>, String> {
    let mut stmt = conn
        .prepare("SELECT lower(trim(sku)), channel, SUM(quantity) FROM channel_sales WHERE day >= ?1 AND trim(sku) <> '' GROUP BY lower(trim(sku)), channel")
        .map_err(err)?;
    let rows = stmt.query_map([since_day], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

/// B322: het ophalen van de bestellingen van een kanaal is gelukt (ook als er niets verkocht is). Bewaard in
/// `kanaal_pogingen` onder "<kanaal>:bestellingen"; zonder deze stempel heeft ARNET geen verkoopgegevens (geen 0).
pub fn mark_read(conn: &Connection, channel: &str) -> Result<(), String> {
    conn.execute(
        "INSERT INTO kanaal_pogingen (kanaal, last_attempt) VALUES (?1, ?2) ON CONFLICT(kanaal) DO UPDATE SET last_attempt = ?2",
        params![format!("{channel}:bestellingen"), now()],
    )
    .map_err(err)?;
    Ok(())
}

/// Wanneer de bestellingen van een kanaal voor het laatst gelukt zijn te lezen (UTC); None = nooit.
pub fn last_read(conn: &Connection, channel: &str) -> Result<Option<String>, String> {
    use rusqlite::OptionalExtension;
    conn.query_row("SELECT last_attempt FROM kanaal_pogingen WHERE kanaal = ?1", [format!("{channel}:bestellingen")], |r| r.get(0)).optional().map_err(err)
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

    #[test]
    fn b251_echte_regelomzet_voor_woo_en_bol_zonder_te_verzinnen() {
        let (_d, _p, conn) = setup();
        let woo = vec![json!({
            "id": 100,
            "status": "completed",
            "currency": "EUR",
            "date_created_gmt": "2026-11-24T04:00:00",
            "line_items": [
                { "id": 1001, "sku": "HOES-1", "quantity": 2, "total": "40.00", "total_tax": "8.40" },
                { "id": 1002, "sku": "HOES-2", "quantity": 1 }
            ]
        })];
        let wl = woo_lines(&woo);
        assert_eq!((wl[0].line_total_cents, wl[0].currency.as_str()), (Some(4840), "EUR"));
        assert_eq!((wl[1].line_total_cents, wl[1].currency.as_str()), (None, ""), "zonder prijs nooit 0 verzinnen");
        store_woo_orders(&conn, &woo).unwrap();

        let bol = vec![json!({
            "orderId": "B1",
            "orderPlacedDateTime": "2026-11-24T04:00:00+01:00",
            "orderItems": [
                { "orderItemId": "BI1", "ean": "871", "quantity": 3, "quantityCancelled": 1, "unitPrice": 24.95 },
                { "orderItemId": "BI2", "ean": "872", "quantity": 1, "quantityCancelled": 0 }
            ]
        })];
        let bl = bol_lines(&conn, &bol).unwrap();
        assert_eq!((bl[0].quantity, bl[0].line_total_cents, bl[0].currency.as_str()), (2, Some(4990), "EUR"));
        assert_eq!((bl[1].line_total_cents, bl[1].currency.as_str()), (None, ""));
        store(&conn, "bol", &bl).unwrap();
        let stored_bol: Option<i64> = conn.query_row("SELECT line_total_cents FROM channel_sales WHERE channel = 'bol' AND line_id = 'BI1'", [], |r| r.get(0)).unwrap();
        assert_eq!(stored_bol, Some(4990));
    }
}
