//! Dropshipping-agent, stap 1: bewaken en voorbereiden. Bestelt niets, verandert niets in Shopify.
//!
//! - Leveranciers per product (naam, link, verzendkosten, levertijd); de inkoopprijs is dezelfde
//!   als bij de Finance-agent (tabel product_costs).
//! - Betaalde bestellingen die nog niet verzonden zijn: wat moet waar besteld worden, en welke
//!   liggen te lang stil. De gebruiker bestelt zelf bij de leverancier en vinkt dat hier aan.
//! - Marge- en levertijdcontrole per product.

use crate::db::{err, euro, Cents};
use crate::store::{append_log, now, Paths, Settings};
use crate::tasks;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

pub const AGENT_ID: &str = "dropshipping";
/// Voor de margeberekening: prijzen in de winkel zijn inclusief 21% btw.
pub const VAT_PCT: i64 = 21;
/// Bestellingen die nog verzonden moeten worden (Shopify displayFulfillmentStatus).
const OPEN_STATUS: &str = "o.fulfillment_status NOT IN ('', 'FULFILLED', 'RESTOCKED')";
const PAID_STATUS: &str = "o.financial_status IN ('PAID', 'PARTIALLY_PAID', 'PARTIALLY_REFUNDED')";

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Supplier {
    pub supplier: String,
    pub url: String,
    pub shipping_cents: Cents,
    /// Levertijd tot bij de klant, in dagen (None = onbekend).
    pub lead_days: Option<i64>,
}

fn product_title(conn: &Connection, product_id: &str) -> Result<String, String> {
    conn.query_row(
        "SELECT title FROM shopify_products WHERE id = ?1
         UNION ALL SELECT title FROM shopify_order_lines WHERE product_id = ?1 LIMIT 1",
        [product_id],
        |r| r.get(0),
    )
    .optional()
    .map_err(err)?
    .ok_or_else(|| "Onbekend product — haal eerst de winkelgegevens op".into())
}

/// Leverancier vastleggen of wissen (None). Alleen lokaal; er gaat niets naar de leverancier.
pub fn set_supplier(conn: &Connection, paths: &Paths, product_id: &str, supplier: Option<Supplier>) -> Result<(), String> {
    let title = product_title(conn, product_id)?;
    let Some(s) = supplier else {
        conn.execute("DELETE FROM suppliers WHERE product_id = ?1", [product_id]).map_err(err)?;
        return append_log(paths, "gebruiker", "Leverancier gewist", &title);
    };
    let name = s.supplier.trim();
    let url = s.url.trim();
    if name.is_empty() || name.chars().count() > 80 {
        return Err("Vul de naam van de leverancier in (hooguit 80 tekens)".into());
    }
    if !url.is_empty() && !(url.starts_with("https://") || url.starts_with("http://")) || url.chars().any(char::is_whitespace) {
        return Err("De link moet beginnen met https:// (of laat hem leeg)".into());
    }
    if s.shipping_cents < 0 {
        return Err("Verzendkosten kunnen niet negatief zijn".into());
    }
    if s.lead_days.is_some_and(|d| !(1..=90).contains(&d)) {
        return Err("Levertijd moet tussen 1 en 90 dagen liggen".into());
    }
    conn.execute(
        "INSERT INTO suppliers (product_id, supplier, url, shipping_cents, lead_days, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT(product_id) DO UPDATE SET supplier = ?2, url = ?3, shipping_cents = ?4, lead_days = ?5, updated_at = ?6",
        params![product_id, name, url, s.shipping_cents, s.lead_days, now()],
    )
    .map_err(err)?;
    let lead = s.lead_days.map(|d| format!(", levertijd {d} dagen")).unwrap_or_default();
    append_log(paths, "gebruiker", "Leverancier ingesteld", &format!("{title}: {name}, verzending {}{lead}", euro(s.shipping_cents)))
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct ProductCheck {
    pub product_id: String,
    pub title: String,
    pub price_cents: Option<Cents>,
    pub cost_cents: Option<Cents>,
    pub supplier: Option<Supplier>,
    /// Gemiddelde advertentiekosten per bestelling (laatste 7 dagen), als die bekend zijn.
    pub ad_cost_cents: Option<Cents>,
    /// Wat er per stuk overblijft van de prijs zonder btw.
    pub margin_cents: Option<Cents>,
    pub margin_pct: Option<i64>,
    pub issues: Vec<String>,
}

/// Advertentie-uitgaven van de laatste 7 dagen gedeeld door het aantal betaalde bestellingen.
pub fn ad_cost_per_order(conn: &Connection) -> Result<Option<Cents>, String> {
    let since = (chrono::Local::now() - chrono::Duration::days(7)).format("%Y-%m-%d").to_string();
    let spend: Cents = conn.query_row("SELECT COALESCE(SUM(spend_cents), 0) FROM ad_insights WHERE day >= ?1", [&since], |r| r.get(0)).map_err(err)?;
    let orders: i64 = conn
        .query_row(&format!("SELECT COUNT(*) FROM shopify_orders o WHERE o.day >= ?1 AND o.cancelled = 0 AND {PAID_STATUS}"), [&since], |r| r.get(0))
        .map_err(err)?;
    Ok((spend > 0 && orders > 0).then(|| (spend + orders / 2) / orders))
}

/// Marge per stuk: prijs zonder btw − inkoop − verzending − advertentiekosten per bestelling.
pub fn margin(price: Cents, cost: Cents, shipping: Cents, ads: Cents) -> (Cents, i64) {
    let ex_vat = (price * 100 + (100 + VAT_PCT) / 2) / (100 + VAT_PCT);
    let m = ex_vat - cost - shipping - ads;
    (m, if ex_vat > 0 { (m as f64 * 100.0 / ex_vat as f64).round() as i64 } else { 0 })
}

pub fn product_checks(conn: &Connection, settings: &Settings) -> Result<Vec<ProductCheck>, String> {
    let ads = ad_cost_per_order(conn)?;
    let mut stmt = conn
        .prepare(
            "SELECT p.id, p.title, p.price_cents, c.cost_cents, s.supplier, s.url, s.shipping_cents, s.lead_days
             FROM shopify_products p
             LEFT JOIN product_costs c ON c.product_id = p.id
             LEFT JOIN suppliers s ON s.product_id = p.id
             WHERE p.status = 'ACTIVE' ORDER BY p.title",
        )
        .map_err(err)?;
    let rows = stmt
        .query_map([], |r| {
            let supplier = r.get::<_, Option<String>>(4)?.map(|name| -> rusqlite::Result<Supplier> {
                Ok(Supplier { supplier: name, url: r.get(5)?, shipping_cents: r.get(6)?, lead_days: r.get(7)? })
            });
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, Option<Cents>>(2)?, r.get::<_, Option<Cents>>(3)?, supplier.transpose()?))
        })
        .map_err(err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(err)?;
    let mut out = Vec::new();
    for (id, title, price, cost, supplier) in rows {
        let mut issues = Vec::new();
        if supplier.is_none() {
            issues.push("Geen leverancier ingevuld".to_string());
        }
        if cost.is_none() {
            issues.push("Geen inkoopprijs ingevuld".to_string());
        }
        let (mut margin_cents, mut margin_pct) = (None, None);
        if let (Some(p), Some(c)) = (price, cost) {
            let shipping = supplier.as_ref().map(|s| s.shipping_cents).unwrap_or(0);
            let (m, pct) = margin(p, c, shipping, ads.unwrap_or(0));
            (margin_cents, margin_pct) = (Some(m), Some(pct));
            if m < 0 {
                issues.push(format!("Verlies van {} per stuk — verhoog de prijs of zoek een goedkopere leverancier", euro(-m)));
            } else if pct < settings.dropship_min_margin_pct {
                issues.push(format!("Lage marge: {pct}% (minder dan {}%)", settings.dropship_min_margin_pct));
            }
        }
        if let Some(d) = supplier.as_ref().and_then(|s| s.lead_days).filter(|d| *d > settings.promised_delivery_days) {
            issues.push(format!(
                "Levertijd {d} dagen is langer dan de {} dagen die je klanten belooft — pas je winkeltekst aan of kies een snellere leverancier",
                settings.promised_delivery_days
            ));
        }
        out.push(ProductCheck { product_id: id, title, price_cents: price, cost_cents: cost, supplier, ad_cost_cents: ads, margin_cents, margin_pct, issues });
    }
    Ok(out)
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct OpenLine {
    pub product_id: Option<String>,
    pub title: String,
    pub sku: Option<String>,
    pub quantity: i64,
    pub supplier: Option<String>,
    pub url: Option<String>,
    pub cost_cents: Option<Cents>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct OpenOrder {
    pub id: String,
    pub name: String,
    pub created_at: String,
    pub age_days: i64,
    pub fulfillment_status: String,
    pub lines: Vec<OpenLine>,
    /// Wanneer de gebruiker aangaf dat het bij de leverancier besteld is.
    pub ordered_at: Option<String>,
    pub note: String,
    /// nog_bestellen | besteld | stil (te lang niet besteld) | te_laat (besteld, levertijd voorbij)
    pub state: String,
    pub warning: Option<String>,
}

fn days_since(iso: &str) -> i64 {
    chrono::DateTime::parse_from_rfc3339(iso).map(|t| (chrono::Utc::now() - t.with_timezone(&chrono::Utc)).num_days()).unwrap_or(0)
}

fn date_text(iso: &str) -> String {
    chrono::DateTime::parse_from_rfc3339(iso).map(|t| t.with_timezone(&chrono::Local).format("%d-%m-%Y").to_string()).unwrap_or_default()
}

/// Betaalde bestellingen die nog verzonden moeten worden, oudste eerst.
pub fn open_orders(conn: &Connection, settings: &Settings) -> Result<Vec<OpenOrder>, String> {
    let mut stmt = conn
        .prepare(&format!(
            "SELECT o.id, o.name, o.created_at, o.fulfillment_status, d.ordered_at, COALESCE(d.note, '')
             FROM shopify_orders o LEFT JOIN dropship_orders d ON d.order_id = o.id
             WHERE o.cancelled = 0 AND {PAID_STATUS} AND {OPEN_STATUS} ORDER BY o.created_at"
        ))
        .map_err(err)?;
    let orders = stmt
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?, r.get::<_, Option<String>>(4)?, r.get::<_, String>(5)?)))
        .map_err(err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(err)?;
    let mut lines_stmt = conn
        .prepare(
            "SELECT l.product_id, l.title, l.sku, l.unfulfilled, s.supplier, NULLIF(s.url, ''), c.cost_cents, s.lead_days
             FROM shopify_order_lines l
             LEFT JOIN suppliers s ON s.product_id = l.product_id
             LEFT JOIN product_costs c ON c.product_id = l.product_id
             WHERE l.order_id = ?1 AND l.unfulfilled > 0",
        )
        .map_err(err)?;
    let mut out = Vec::new();
    for (id, name, created_at, status, ordered_at, note) in orders {
        let mut max_lead = None::<i64>;
        let lines = lines_stmt
            .query_map([&id], |r| {
                let lead: Option<i64> = r.get(7)?;
                Ok((
                    OpenLine { product_id: r.get(0)?, title: r.get(1)?, sku: r.get(2)?, quantity: r.get(3)?, supplier: r.get(4)?, url: r.get(5)?, cost_cents: r.get(6)? },
                    lead,
                ))
            })
            .map_err(err)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(err)?
            .into_iter()
            .map(|(l, lead)| {
                max_lead = max_lead.max(lead);
                l
            })
            .collect::<Vec<_>>();
        if lines.is_empty() {
            continue;
        }
        let age = days_since(&created_at);
        let (state, warning) = match &ordered_at {
            None if age >= settings.dropship_stale_days => {
                ("stil", Some(format!("Bestelling {name} is {age} dagen geleden betaald en nog niet bij de leverancier besteld")))
            }
            None => ("nog_bestellen", None),
            Some(at) => match max_lead {
                Some(lead) if days_since(at) > lead => (
                    "te_laat",
                    Some(format!(
                        "Bestelling {name} is op {} bij de leverancier besteld; de levertijd van {lead} dagen is voorbij en hij is nog niet verzonden — vraag de leverancier om track & trace",
                        date_text(at)
                    )),
                ),
                _ => ("besteld", None),
            },
        };
        out.push(OpenOrder { id, name, created_at, age_days: age, fulfillment_status: status, lines, ordered_at, note, state: state.into(), warning });
    }
    Ok(out)
}

/// De gebruiker heeft (of heeft niet) bij de leverancier besteld. Alleen een lokale aantekening.
pub fn mark_ordered(conn: &Connection, paths: &Paths, order_id: &str, ordered: bool, note: &str) -> Result<(), String> {
    let name: String = conn
        .query_row("SELECT name FROM shopify_orders WHERE id = ?1", [order_id], |r| r.get(0))
        .optional()
        .map_err(err)?
        .ok_or("Onbekende bestelling — haal eerst de winkelgegevens op")?;
    let note = note.trim();
    if note.chars().count() > 200 {
        return Err("De aantekening is te lang (hooguit 200 tekens)".into());
    }
    if ordered {
        conn.execute(
            "INSERT INTO dropship_orders (order_id, ordered_at, note) VALUES (?1, ?2, ?3)
             ON CONFLICT(order_id) DO UPDATE SET note = ?3",
            params![order_id, now(), note],
        )
        .map_err(err)?;
        let extra = if note.is_empty() { String::new() } else { format!(" ({note})") };
        append_log(paths, "gebruiker", "Besteld bij leverancier", &format!("{name}{extra}"))
    } else {
        conn.execute("DELETE FROM dropship_orders WHERE order_id = ?1", [order_id]).map_err(err)?;
        append_log(paths, "gebruiker", "Bestelling bij leverancier teruggezet", &name)
    }
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct PurchaseLine {
    pub title: String,
    pub sku: Option<String>,
    pub quantity: i64,
    pub url: Option<String>,
    pub cost_cents: Option<Cents>,
    pub orders: Vec<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct PurchaseList {
    /// None = producten zonder leverancier
    pub supplier: Option<String>,
    pub lines: Vec<PurchaseLine>,
    /// Geschatte inkoop (alleen regels met een bekende inkoopprijs).
    pub total_cents: Cents,
}

/// Wat nog bij welke leverancier besteld moet worden (bestellingen die nog niet als besteld zijn gemarkeerd).
pub fn purchase_lists(orders: &[OpenOrder]) -> Vec<PurchaseList> {
    let mut lists: Vec<PurchaseList> = Vec::new();
    for o in orders.iter().filter(|o| o.ordered_at.is_none()) {
        for l in &o.lines {
            let idx = match lists.iter().position(|p| p.supplier == l.supplier) {
                Some(i) => i,
                None => {
                    lists.push(PurchaseList { supplier: l.supplier.clone(), lines: Vec::new(), total_cents: 0 });
                    lists.len() - 1
                }
            };
            let list = &mut lists[idx];
            list.total_cents += l.cost_cents.unwrap_or(0) * l.quantity;
            match list.lines.iter_mut().find(|p| p.title == l.title && p.sku == l.sku) {
                Some(p) => {
                    p.quantity += l.quantity;
                    p.orders.push(o.name.clone());
                }
                None => list.lines.push(PurchaseLine {
                    title: l.title.clone(),
                    sku: l.sku.clone(),
                    quantity: l.quantity,
                    url: l.url.clone(),
                    cost_cents: l.cost_cents,
                    orders: vec![o.name.clone()],
                }),
            }
        }
    }
    lists.sort_by_key(|l| (l.supplier.is_none(), l.supplier.clone()));
    lists
}

/// Meldingen voor de Executive Assistant: (sleutel, tekst). De sleutel voorkomt dubbele meldingen.
pub fn alerts(conn: &Connection, settings: &Settings) -> Result<Vec<(String, String)>, String> {
    Ok(open_orders(conn, settings)?
        .into_iter()
        .filter_map(|o| o.warning.map(|w| (format!("{}:{}", o.state, o.id), w)))
        .collect())
}

/// B481: herkent directe chatvragen naar de actuele dropshipping-status, open bestellingen of lage marges (0 tokens, alleen lezen).
pub fn vraagt_dropshipping_overzicht(text: &str) -> bool {
    let t = crate::intentie::normalize(text);
    if [
        "bestel bij", "plaats een", "zoek een leverancier", "zoek leverancier", "vind een leverancier",
        "welke producten verkopen", "niche", "hoe werkt", "wat is dropshipping", "wat is een", "uitleg", "tips",
        "order from", "find a supplier", "how does", "what is dropshipping",
    ]
    .iter()
    .any(|p| t.contains(p))
    {
        return false;
    }
    const DIRECT: &[&str] = &[
        "hoe staat mijn dropshipping",
        "hoe staat dropshipping",
        "dropshipping overzicht",
        "dropshippingoverzicht",
        "dropshipping status",
        "dropshipping bestellingen",
        "dropship bestellingen",
        "openstaande dropshipping",
        "welke bestellingen moet ik nog bestellen",
        "welke bestellingen moet ik bestellen",
        "wat moet ik bestellen bij leverancier",
        "wat moet ik nog bestellen",
        "welke producten hebben een lage marge",
        "producten met lage marge",
        "dropshipping overview",
        "dropshipping orders",
        "orders to place with supplier",
        "low margin products",
    ];
    DIRECT.iter().any(|p| t.contains(p))
}

/// B481: kant-en-klaar alleen-lezen overzicht van open dropshipping-bestellingen & margewaarschuwingen (0 tokens).
pub fn overview_text(conn: &Connection, settings: &Settings, english: bool) -> Result<String, String> {
    let synced: bool = conn
        .query_row("SELECT EXISTS(SELECT 1 FROM shopify_sync WHERE id = 1 AND last_sync IS NOT NULL)", [], |r| r.get(0))
        .map_err(err)?;
    if !synced {
        return Ok(if english {
            "Your webshop has not been synced yet. Connect your store under Shop → Webshop first to view dropshipping orders and margins (ARNET never places supplier orders automatically).".into()
        } else {
            "Je webshop is nog niet gesynchroniseerd. Koppel eerst je winkel bij Winkel → Webshop om dropshipping-bestellingen en marges te zien (ARNET bestelt nooit zelf bij leveranciers).".into()
        });
    }
    let orders = open_orders(conn, settings)?;
    let products = product_checks(conn, settings)?;
    let warned: Vec<&OpenOrder> = orders.iter().filter(|o| o.warning.is_some()).collect();
    let to_order: Vec<&OpenOrder> = orders.iter().filter(|o| o.ordered_at.is_none() && o.warning.is_none()).collect();
    let ordered_ok: Vec<&OpenOrder> = orders.iter().filter(|o| o.ordered_at.is_some() && o.warning.is_none()).collect();
    let low_margin: Vec<&ProductCheck> = products
        .iter()
        .filter(|p| p.issues.iter().any(|i| i.starts_with("Verlies") || i.starts_with("Lage marge")))
        .collect();
    let no_supplier = products.iter().filter(|p| p.supplier.is_none()).count();

    let mut lines = vec![if english {
        "Dropshipping overview (read-only):".to_string()
    } else {
        "Dropshipping-overzicht (alleen gelezen):".to_string()
    }];
    lines.push(String::new());
    if orders.is_empty() {
        lines.push(if english {
            "- **Open orders:** none waiting for shipment".into()
        } else {
            "- **Open bestellingen:** geen bestellingen wachten op verzending".into()
        });
    } else {
        lines.push(if english {
            format!(
                "- **Open orders:** {} total ({} urgent/late, {} to place with supplier, {} ordered)",
                orders.len(),
                warned.len(),
                to_order.len(),
                ordered_ok.len()
            )
        } else {
            format!(
                "- **Open bestellingen:** {} totaal ({} te laat/stil, {} nog bestellen, {} besteld)",
                orders.len(),
                warned.len(),
                to_order.len(),
                ordered_ok.len()
            )
        });
        for o in warned.iter().take(6) {
            let reason = o.warning.as_deref().unwrap_or("");
            lines.push(format!("  - **{}** ({}): {reason}", o.name, o.state));
        }
        for o in to_order.iter().take(6) {
            let items: Vec<String> = o.lines.iter().map(|l| format!("{}× {}", l.quantity, l.title)).collect();
            lines.push(if english {
                format!("  - **{}** — to order: {}", o.name, items.join(", "))
            } else {
                format!("  - **{}** — nog bestellen: {}", o.name, items.join(", "))
            });
        }
    }
    if !low_margin.is_empty() {
        lines.push(String::new());
        lines.push(if english {
            format!("**Margin / loss warnings ({}):**", low_margin.len())
        } else {
            format!("**Marge- en verlieswaarschuwingen ({}):**", low_margin.len())
        });
        for p in low_margin.iter().take(6) {
            let issue = p
                .issues
                .iter()
                .find(|i| i.starts_with("Verlies") || i.starts_with("Lage marge"))
                .map(String::as_str)
                .unwrap_or("");
            lines.push(format!("- **{}:** {issue}", p.title));
        }
    }
    if no_supplier > 0 {
        lines.push(if english {
            format!("- **Products without supplier:** {no_supplier}")
        } else {
            format!("- **Producten zonder leverancier:** {no_supplier}")
        });
    }
    lines.push(String::new());
    lines.push(if english {
        "ARNET never places orders with suppliers automatically. Open Shop → Dropshipping for purchase lists and to mark orders as placed.".into()
    } else {
        "ARNET bestelt nooit zelf bij leveranciers. Open Winkel → Dropshipping voor de inkooplijsten en om bestellingen af te vinken.".into()
    });
    Ok(lines.join("\n"))
}

/// Eén keer per dag (na het lezen van de winkel): controle vastleggen als taak en in het logboek.
pub fn daily_check(conn: &Connection, paths: &Paths, settings: &Settings) -> Result<bool, String> {
    let synced: bool = conn.query_row("SELECT EXISTS(SELECT 1 FROM shopify_sync WHERE id = 1 AND last_sync IS NOT NULL)", [], |r| r.get(0)).map_err(err)?;
    let done: bool = conn
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM tasks WHERE agent_id = ?1 AND title = 'Dropshipping-controle' AND created_at >= ?2)",
            params![AGENT_ID, crate::db::local_day_start()],
            |r| r.get(0),
        )
        .map_err(err)?;
    if !synced || done {
        return Ok(false);
    }
    let orders = open_orders(conn, settings)?;
    let products = product_checks(conn, settings)?;
    let mut parts = vec![format!("{} bestelling(en) nog te verzenden", orders.len())];
    let to_order = orders.iter().filter(|o| o.ordered_at.is_none()).count();
    if to_order > 0 {
        parts.push(format!("{to_order} nog bij de leverancier bestellen"));
    }
    let late = orders.iter().filter(|o| o.warning.is_some()).count();
    if late > 0 {
        parts.push(format!("{late} liggen te lang stil"));
    }
    let low: Vec<&str> = products
        .iter()
        .filter(|p| p.issues.iter().any(|i| i.starts_with("Lage marge") || i.starts_with("Verlies")))
        .map(|p| p.title.as_str())
        .collect();
    if !low.is_empty() {
        parts.push(format!("lage marge: {}", low.join(", ")));
    }
    let missing = products.iter().filter(|p| p.supplier.is_none()).count();
    if missing > 0 {
        parts.push(format!("{missing} product(en) zonder leverancier"));
    }
    let text = parts.join("; ");
    let task = tasks::create(conn, AGENT_ID, "Dropshipping-controle", "Bestellingen, marges en levertijden — er wordt niets besteld", false)?;
    tasks::set_status(conn, task.id, tasks::KLAAR, Some(&text))?;
    append_log(paths, &task.agent_name, "Dropshipping-controle", &text)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::tests::serve;
    use crate::db::open_in_memory;
    use crate::store::read_log;

    fn setup() -> (tempfile::TempDir, Paths, Connection) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        let conn = open_in_memory().unwrap();
        let (url, h) = serve(vec![
            ("200 OK", crate::shopify::tests::shop_body()),
            ("200 OK", crate::shopify::tests::products_body()),
            ("200 OK", crate::shopify::tests::orders_body()),
        ]);
        crate::shopify::sync(&conn, &url, "tok").unwrap();
        h.join().unwrap();
        (d, p, conn)
    }

    const HOES: &str = "gid://shopify/Product/1";
    const MAT: &str = "gid://shopify/Product/2";

    fn ali(lead: i64) -> Supplier {
        Supplier { supplier: "AliExpress".into(), url: "https://aliexpress.com/item/1".into(), shipping_cents: 250, lead_days: Some(lead) }
    }

    fn age_order(conn: &Connection, id: &str, days: i64) {
        let t = (chrono::Utc::now() - chrono::Duration::days(days)).to_rfc3339();
        conn.execute("UPDATE shopify_orders SET created_at = ?1 WHERE id = ?2", params![t, id]).unwrap();
    }

    #[test]
    fn margin_uses_price_without_vat() {
        // €24,95 incl. btw = €20,62 zonder; − €8 inkoop − €2,50 verzending − €3 ads = €7,12 (34,5% → 35%)
        assert_eq!(margin(2_495, 800, 250, 300), (712, 35));
        assert_eq!(margin(1_000, 900, 0, 0).0, -74);
    }

    #[test]
    fn supplier_input_is_checked_and_logged() {
        let (_d, p, conn) = setup();
        assert!(set_supplier(&conn, &p, HOES, Some(Supplier { supplier: " ".into(), ..ali(7) })).is_err());
        assert!(set_supplier(&conn, &p, HOES, Some(Supplier { url: "javascript:alert(1)".into(), ..ali(7) })).is_err());
        assert!(set_supplier(&conn, &p, HOES, Some(ali(0))).is_err());
        assert!(set_supplier(&conn, &p, "onbekend", Some(ali(7))).is_err());
        set_supplier(&conn, &p, HOES, Some(ali(7))).unwrap();
        assert_eq!(read_log(&p, 1).unwrap()[0].detail, "Bamboe telefoonhoes: AliExpress, verzending €2,50, levertijd 7 dagen");
        set_supplier(&conn, &p, HOES, None).unwrap();
        assert_eq!(read_log(&p, 1).unwrap()[0].action, "Leverancier gewist");
    }

    #[test]
    fn product_checks_warn_about_margin_and_lead_time() {
        let (_d, p, conn) = setup();
        let s = Settings::default();
        crate::finance::set_cost(&conn, &p, HOES, Some(1_900)).unwrap();
        set_supplier(&conn, &p, HOES, Some(ali(14))).unwrap();
        let checks = product_checks(&conn, &s).unwrap();
        let hoes = checks.iter().find(|c| c.product_id == HOES).unwrap();
        // €24,95 → €20,62 zonder btw − €19 − €2,50 = −€0,88
        assert_eq!(hoes.margin_cents, Some(-88));
        assert!(hoes.issues[0].starts_with("Verlies van €0,88 per stuk"), "{:?}", hoes.issues);
        assert!(hoes.issues[1].starts_with("Levertijd 14 dagen is langer dan de 10 dagen"));
        let mat = checks.iter().find(|c| c.product_id == MAT).unwrap();
        assert_eq!(mat.issues, vec!["Geen leverancier ingevuld", "Geen inkoopprijs ingevuld"]);

        crate::finance::set_cost(&conn, &p, HOES, Some(1_400)).unwrap();
        let hoes = product_checks(&conn, &s).unwrap().into_iter().find(|c| c.product_id == HOES).unwrap();
        assert_eq!(hoes.margin_pct, Some(20));
        let strict = Settings { dropship_min_margin_pct: 25, ..Settings::default() };
        let hoes = product_checks(&conn, &strict).unwrap().into_iter().find(|c| c.product_id == HOES).unwrap();
        assert_eq!(hoes.issues[0], "Lage marge: 20% (minder dan 25%)");
    }

    #[test]
    fn open_orders_purchase_list_and_alerts() {
        let (_d, p, conn) = setup();
        let s = Settings::default();
        crate::finance::set_cost(&conn, &p, HOES, Some(800)).unwrap();
        set_supplier(&conn, &p, HOES, Some(ali(7))).unwrap();

        // #1003 is betaald en niet verzonden; #1001 is verzonden; #1002 is geannuleerd.
        let orders = open_orders(&conn, &s).unwrap();
        assert_eq!(orders.len(), 1);
        assert_eq!((orders[0].name.as_str(), orders[0].state.as_str()), ("#1003", "nog_bestellen"));
        let lists = purchase_lists(&orders);
        assert_eq!(lists.len(), 1);
        assert_eq!(lists[0].supplier.as_deref(), Some("AliExpress"));
        assert_eq!((lists[0].lines[0].quantity, lists[0].lines[0].sku.as_deref(), lists[0].total_cents), (2, Some("BTH-01"), 1_600));
        assert!(alerts(&conn, &s).unwrap().is_empty());

        // Na 2 dagen nog niet besteld → melding.
        age_order(&conn, "gid://shopify/Order/3", 3);
        let a = alerts(&conn, &s).unwrap();
        assert_eq!(a, vec![("stil:gid://shopify/Order/3".to_string(), "Bestelling #1003 is 3 dagen geleden betaald en nog niet bij de leverancier besteld".to_string())]);

        // Gebruiker bestelt zelf → geen melding en niet meer op de inkooplijst.
        mark_ordered(&conn, &p, "gid://shopify/Order/3", true, "AE-123").unwrap();
        let orders = open_orders(&conn, &s).unwrap();
        assert_eq!((orders[0].state.as_str(), orders[0].note.as_str()), ("besteld", "AE-123"));
        assert!(purchase_lists(&orders).is_empty());
        assert!(alerts(&conn, &s).unwrap().is_empty());
        assert_eq!(read_log(&p, 1).unwrap()[0].detail, "#1003 (AE-123)");

        // Levertijd (7 dagen) voorbij en nog niet verzonden → melding om track & trace te vragen.
        let t = (chrono::Utc::now() - chrono::Duration::days(8)).to_rfc3339();
        conn.execute("UPDATE dropship_orders SET ordered_at = ?1", [t]).unwrap();
        let a = alerts(&conn, &s).unwrap();
        assert!(a[0].0.starts_with("te_laat:") && a[0].1.contains("vraag de leverancier om track & trace"), "{a:?}");

        // Via de Executive Assistant: één melding, niet dubbel.
        let n = Settings { notify_approvals: false, notify_briefing: false, notify_stock: false, ..Settings::default() };
        assert_eq!(crate::notify::collect(&conn, &n).unwrap(), 1);
        assert_eq!(crate::notify::collect(&conn, &n).unwrap(), 0);

        mark_ordered(&conn, &p, "gid://shopify/Order/3", false, "").unwrap();
        assert_eq!(open_orders(&conn, &s).unwrap()[0].state, "stil");
    }

    #[test]
    fn daily_check_once_per_day() {
        let (_d, p, conn) = setup();
        let s = Settings::default();
        assert!(daily_check(&conn, &p, &s).unwrap());
        assert!(!daily_check(&conn, &p, &s).unwrap());
        let t = tasks::list(&conn, 1).unwrap().remove(0);
        assert_eq!((t.agent_id.as_str(), t.demo), (AGENT_ID, false));
        assert_eq!(t.result.as_deref(), Some("1 bestelling(en) nog te verzenden; 1 nog bij de leverancier bestellen; 2 product(en) zonder leverancier"));
    }

    #[test]
    fn nothing_before_the_shop_is_read() {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        let conn = open_in_memory().unwrap();
        assert!(!daily_check(&conn, &p, &Settings::default()).unwrap());
        assert!(mark_ordered(&conn, &p, "x", true, "").is_err());
    }

    #[test]
    fn b481_chat_vraag_en_dropshipping_overzicht() {
        assert!(vraagt_dropshipping_overzicht("Hoe staat mijn dropshipping?"));
        assert!(vraagt_dropshipping_overzicht("Welke bestellingen moet ik nog bestellen?"));
        assert!(vraagt_dropshipping_overzicht("Welke producten hebben een lage marge?"));
        assert!(vraagt_dropshipping_overzicht("Show my dropshipping overview"));
        assert!(!vraagt_dropshipping_overzicht("Bestel bij AliExpress voor #1003"));
        assert!(!vraagt_dropshipping_overzicht("Zoek een leverancier voor telefoons"));
        assert!(!vraagt_dropshipping_overzicht("Wat is dropshipping?"));
        assert!(!vraagt_dropshipping_overzicht("Tips voor een winstgevende niche"));

        // Niet gesynchroniseerd → eerlijke melding.
        let empty_conn = open_in_memory().unwrap();
        let s = Settings::default();
        assert!(overview_text(&empty_conn, &s, false).unwrap().contains("nog niet gesynchroniseerd"));
        assert!(overview_text(&empty_conn, &s, true).unwrap().contains("has not been synced yet"));

        // Gesynchroniseerd met open bestelling en verliesproduct.
        let (_d, p, conn) = setup();
        crate::finance::set_cost(&conn, &p, HOES, Some(1_900)).unwrap();
        set_supplier(&conn, &p, HOES, Some(ali(7))).unwrap();
        age_order(&conn, "gid://shopify/Order/3", 3);

        let nl = overview_text(&conn, &s, false).unwrap();
        assert!(nl.contains("1 totaal (1 te laat/stil, 0 nog bestellen, 0 besteld)"), "{nl}");
        assert!(nl.contains("#1003"), "{nl}");
        assert!(nl.contains("Bamboe telefoonhoes") && nl.contains("Verlies van"), "{nl}");
        assert!(nl.contains("ARNET bestelt nooit zelf bij leveranciers"), "{nl}");

        let en = overview_text(&conn, &s, true).unwrap();
        assert!(en.contains("Dropshipping overview (read-only)") && en.contains("1 urgent/late"), "{en}");
    }
}
