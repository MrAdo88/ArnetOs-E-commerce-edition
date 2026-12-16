//! Bedrijfscontext per winkel (B322, fase 2 van het plan Autonomous Business OS).
//!
//! Eén actueel overzicht per gekoppelde winkel (Shopify, bol.com, WooCommerce, Amazon) waarop ARIA en de agents
//! hun advies en voorstellen baseren, en dat de gebruiker in Webshop ziet. **Geen tweede geheugen** (B208):
//! - de cijfers worden telkens vers uitgerekend uit wat ARNET al heeft opgehaald (bestellingen, producten,
//!   voorraad, winkelacties, rechten); er wordt niets apart bewaard;
//! - doelen en afspraken staan in het bestaande geheugen (`geheugen`), als **goedgekeurde, gedeelde**
//!   herinnering met als project "Winkel" (alle winkels) of de naam van één winkel ("Shopify", "bol.com",
//!   "WooCommerce", "Amazon").
//!
//! Eerlijk: geen gegevens is `None` ("geen gegevens"), nooit 0. bol.com en WooCommerce hebben pas verkoopcijfers
//! als het ophalen van de bestellingen gelukt is (`verkopen::last_read`); daar staat een omzetbedrag alleen als
//! elke regel een prijs had. Shopify telt het ordertotaal (incl. verzending), WooCommerce en bol.com de
//! regelbedragen (zonder verzending); dat staat in de toelichting. Amazon-verkopen leest ARNET nog niet.

use crate::db::euro;
use crate::store::Settings;
use crate::winkelrechten::{self, Right};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;

fn err(e: rusqlite::Error) -> String {
    e.to_string()
}

/// Over hoeveel dagen (vandaag meegeteld) de verkoop wordt geteld.
pub const DAYS: i64 = 30;
/// Project in het geheugen voor doelen en afspraken die voor alle winkels gelden.
pub const PROJECT: &str = "Winkel";

/// Verkoop in de laatste `DAYS` dagen.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Sales {
    pub orders: i64,
    pub units: i64,
    /// `None` = niet van elke regel is de prijs bekend (nooit een verzonnen bedrag).
    pub revenue_cents: Option<i64>,
    pub currency: String,
}

/// Een doel of afspraak uit het geheugen.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Goal {
    pub id: i64,
    pub title: String,
    pub content: String,
}

/// De context van één winkel.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Shop {
    pub platform: String,
    pub name: String,
    pub connected: bool,
    pub last_sync: Option<String>,
    pub last_error: Option<String>,
    /// Aantal producten/aanbiedingen; `None` = nog nooit opgehaald.
    pub products: Option<usize>,
    /// `None` = geen verkoopgegevens (zie `sales_note`).
    pub sales: Option<Sales>,
    pub sales_note: String,
    /// Best verkocht (naam, stuks), hooguit 3.
    pub top: Vec<(String, i64)>,
    /// Producten met een bekende voorraad van hooguit `shopify::LOW_STOCK` (namen, hooguit 5).
    pub low_stock: Vec<String>,
    pub low_stock_count: usize,
    /// Winkelacties die op jouw goedkeuring wachten.
    pub waiting: i64,
    /// Winkelacties van de laatste 7 dagen: gecontroleerd gedaan, en mislukt of onzeker.
    pub done_7d: i64,
    pub failed_7d: i64,
    pub rights: Vec<Right>,
    pub goals: Vec<Goal>,
}

/// Het hele overzicht.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Context {
    pub shops: Vec<Shop>,
    /// Doelen en afspraken voor alle winkels (project "Winkel").
    pub goals: Vec<Goal>,
    /// Aantal aanvulvoorstellen (producten die binnenkort op raken).
    pub restock: usize,
    pub paused: bool,
}

/// Welke kanalen gekoppeld zijn (bol.com, WooCommerce, Amazon); apart zodat tests het kunnen opgeven.
#[derive(Clone, Copy, Debug, Default)]
pub struct Linked {
    pub bol: bool,
    pub woo: bool,
    pub amazon: bool,
}

fn since_day() -> String {
    (chrono::Local::now() - chrono::Duration::days(DAYS - 1)).format("%Y-%m-%d").to_string()
}

fn sync_row(conn: &Connection, table: &str) -> Result<(Option<String>, Option<String>), String> {
    Ok(conn
        .query_row(&format!("SELECT last_sync, last_error FROM {table} WHERE id = 1"), [], |r| Ok((r.get(0)?, r.get(1)?)))
        .optional()
        .map_err(err)?
        .unwrap_or((None, None)))
}

/// Welk geheugenproject hoort bij welke winkel (kleine letters).
fn project_platform(project: &str) -> Option<&'static str> {
    match project.trim().to_lowercase().as_str() {
        "winkel" | "webshop" | "winkels" => Some(""),
        "shopify" => Some("shopify"),
        "bol" | "bol.com" => Some("bol"),
        "woo" | "woocommerce" => Some("woo"),
        "amazon" => Some("amazon"),
        _ => None,
    }
}

/// Goedgekeurde, gedeelde doelen en afspraken per winkel ("" = alle winkels). Na de einddatum (lokale dag) niet meer.
fn goals(conn: &Connection) -> Result<Vec<(&'static str, Goal)>, String> {
    let mut stmt = conn
        .prepare("SELECT id, project, title, content FROM agent_memories WHERE approved = 1 AND agent_id IS NULL AND (geldig_tot IS NULL OR geldig_tot >= ?1) ORDER BY id")
        .map_err(err)?;
    let rows: Vec<(i64, String, String, String)> =
        stmt.query_map([crate::db::today()], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))).map_err(err)?.collect::<Result<_, _>>().map_err(err)?;
    Ok(rows.into_iter().filter_map(|(id, project, title, content)| project_platform(&project).map(|p| (p, Goal { id, title, content }))).collect())
}

/// Winkelacties per platform: (wacht op jou, gedaan 7 dagen, mislukt/onzeker 7 dagen).
fn ops(conn: &Connection, platform: &str) -> Result<(i64, i64, i64), String> {
    let week = (chrono::Utc::now() - chrono::Duration::days(7)).to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
    conn.query_row(
        "SELECT COALESCE(SUM(a.status = 'wacht_op_goedkeuring' AND b.routine = 0), 0),
                COALESCE(SUM(a.status = 'gedaan' AND b.created_at >= ?2), 0),
                COALESCE(SUM(a.status IN ('mislukt', 'onzeker') AND b.created_at >= ?2), 0)
         FROM business_ops b JOIN app_actions a ON a.id = b.action_id WHERE b.action LIKE ?1",
        params![format!("{platform}.%"), week],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )
    .map_err(err)
}

fn shopify(conn: &Connection, settings: &Settings, start: &str) -> Result<Shop, String> {
    let s = crate::shopify::summary(conn)?;
    let connected = crate::shopify::is_configured(settings);
    let mut shop = empty("shopify", "Shopify", connected, s.last_sync.clone(), s.last_error.clone());
    if s.last_sync.is_none() {
        shop.sales_note = if connected { "Nog niet opgehaald: er zijn nog geen verkoopgegevens".into() } else { String::new() };
        return Ok(shop);
    }
    shop.products = usize::try_from(s.product_count).ok();
    let counted = crate::shopify::COUNTED_ORDER_SQL;
    let (orders, cents): (i64, i64) = conn
        .query_row(&format!("SELECT COUNT(*), COALESCE(SUM(total_cents), 0) FROM shopify_orders WHERE day >= ?1 AND {counted}"), [start], |r| Ok((r.get(0)?, r.get(1)?)))
        .map_err(err)?;
    let lines = format!("FROM shopify_order_lines l WHERE l.order_id IN (SELECT id FROM shopify_orders WHERE day >= ?1 AND {counted})");
    let units: i64 = conn.query_row(&format!("SELECT COALESCE(SUM(l.quantity), 0) {lines}"), [start], |r| r.get(0)).map_err(err)?;
    shop.sales = Some(Sales { orders, units, revenue_cents: Some(cents), currency: s.currency.clone().unwrap_or_else(|| "EUR".into()) });
    shop.sales_note = "Ordertotaal incl. verzending; geannuleerde, terugbetaalde en onbetaalde bestellingen tellen niet mee".into();
    let mut stmt = conn.prepare(&format!("SELECT l.title, SUM(l.quantity) {lines} GROUP BY COALESCE(l.product_id, l.title) ORDER BY SUM(l.quantity) DESC, l.title LIMIT 3")).map_err(err)?;
    shop.top = stmt.query_map([start], |r| Ok((r.get(0)?, r.get(1)?))).map_err(err)?.collect::<Result<_, _>>().map_err(err)?;
    let low = crate::shopify::low_stock(conn)?;
    shop.low_stock_count = low.len();
    shop.low_stock = low.into_iter().take(5).map(|p| p.title).collect();
    Ok(shop)
}

fn empty(platform: &str, name: &str, connected: bool, last_sync: Option<String>, last_error: Option<String>) -> Shop {
    Shop {
        platform: platform.into(),
        name: name.into(),
        connected,
        last_sync,
        last_error,
        products: None,
        sales: None,
        sales_note: String::new(),
        top: vec![],
        low_stock: vec![],
        low_stock_count: 0,
        waiting: 0,
        done_7d: 0,
        failed_7d: 0,
        rights: vec![],
        goals: vec![],
    }
}

/// Verkoop uit `channel_sales` (bol.com, WooCommerce); `names` zet een SKU om in een productnaam.
fn channel_sales(conn: &Connection, shop: &mut Shop, start: &str, names: &dyn Fn(&str) -> Option<String>) -> Result<(), String> {
    let Some(read) = crate::verkopen::last_read(conn, &shop.platform)? else {
        shop.sales_note = "De bestellingen zijn nog niet gelezen (of het lezen mislukte): geen verkoopgegevens".into();
        return Ok(());
    };
    let (orders, units, cents, unknown, currency): (i64, i64, i64, i64, String) = conn
        .query_row(
            "SELECT COUNT(DISTINCT order_id), COALESCE(SUM(quantity), 0), COALESCE(SUM(line_total_cents), 0),
                    COUNT(*) - COUNT(line_total_cents), COALESCE(MAX(CASE WHEN currency <> '' THEN currency END), 'EUR')
             FROM channel_sales WHERE channel = ?1 AND day >= ?2 AND quantity > 0",
            params![shop.platform, start],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
        )
        .map_err(err)?;
    shop.sales = Some(Sales { orders, units, revenue_cents: (unknown == 0).then_some(cents), currency });
    shop.sales_note = format!("Bestellingen laatst gelezen {read} (UTC); bedrag = regelbedragen zonder verzendkosten");
    let mut stmt = conn
        .prepare(
            "SELECT CASE WHEN trim(sku) <> '' THEN sku ELSE ean END AS k, SUM(quantity) FROM channel_sales
             WHERE channel = ?1 AND day >= ?2 AND quantity > 0 AND (trim(sku) <> '' OR trim(ean) <> '') GROUP BY lower(k) ORDER BY SUM(quantity) DESC, k LIMIT 3",
        )
        .map_err(err)?;
    let rows: Vec<(String, i64)> = stmt.query_map(params![shop.platform, start], |r| Ok((r.get(0)?, r.get(1)?))).map_err(err)?.collect::<Result<_, _>>().map_err(err)?;
    shop.top = rows.into_iter().map(|(k, n)| (names(&k).unwrap_or(k), n)).collect();
    Ok(())
}

fn low<'a>(items: impl Iterator<Item = (String, Option<i64>)> + 'a, shop: &mut Shop) {
    let list: Vec<String> = items.filter(|(_, s)| s.is_some_and(|s| s <= crate::shopify::LOW_STOCK)).map(|(n, _)| n).collect();
    shop.low_stock_count = list.len();
    shop.low_stock = list.into_iter().take(5).collect();
}

fn bol(conn: &Connection, connected: bool, start: &str) -> Result<Shop, String> {
    let (last_sync, last_error) = sync_row(conn, "bol_sync")?;
    let mut shop = empty("bol", "bol.com", connected, last_sync, last_error);
    if shop.last_sync.is_none() {
        return Ok(shop);
    }
    let offers = crate::bol::offers(conn)?;
    shop.products = Some(offers.len());
    let label = |o: &crate::bol::Offer| if o.reference.trim().is_empty() { o.ean.clone() } else { o.reference.clone() };
    channel_sales(conn, &mut shop, start, &|k| offers.iter().find(|o| o.ean == k || o.reference.eq_ignore_ascii_case(k)).map(label))?;
    if shop.sales.is_some() {
        let since = crate::verkopen::first_seen(conn, "bol")?.or(crate::verkopen::last_read(conn, "bol")?).unwrap_or_default();
        shop.sales_note = format!("{}; bol.com toont oude bestellingen maar 48 uur, dus ARNET telt mee sinds {}", shop.sales_note, &since[..since.len().min(10)]);
    }
    low(offers.iter().filter(|o| !o.on_hold).map(|o| (label(o), o.corrected_stock.or(o.stock))), &mut shop);
    Ok(shop)
}

fn woo(conn: &Connection, connected: bool, start: &str) -> Result<Shop, String> {
    let (last_sync, last_error) = sync_row(conn, "woo_sync")?;
    let mut shop = empty("woo", "WooCommerce", connected, last_sync, last_error);
    if shop.last_sync.is_none() {
        return Ok(shop);
    }
    let items = crate::woo::items(conn)?;
    shop.products = Some(items.len());
    channel_sales(conn, &mut shop, start, &|k| items.iter().find(|i| !i.sku.is_empty() && i.sku.eq_ignore_ascii_case(k)).map(|i| i.name.clone()))?;
    if shop.sales.is_some() {
        shop.sales_note = format!("{}; telt bestellingen die in behandeling, voltooid of in de wacht staan", shop.sales_note);
    }
    low(items.iter().filter(|i| i.manage_stock && i.status == "publish").map(|i| (i.name.clone(), i.stock)), &mut shop);
    Ok(shop)
}

fn amazon(conn: &Connection, connected: bool) -> Result<Shop, String> {
    let (last_sync, last_error) = sync_row(conn, "amazon_sync")?;
    let mut shop = empty("amazon", "Amazon", connected, last_sync, last_error);
    shop.sales_note = "Amazon-verkopen leest ARNET nog niet: geen verkoopgegevens".into();
    if shop.last_sync.is_none() {
        return Ok(shop);
    }
    let items = crate::amazon::items(conn)?;
    shop.products = Some(items.len());
    low(items.iter().filter(|i| !i.fba).map(|i| (if i.name.is_empty() { i.sku.clone() } else { i.name.clone() }, i.quantity)), &mut shop);
    Ok(shop)
}

/// Het overzicht met opgegeven koppelingen (voor tests); gebruik `context`.
pub fn build(conn: &Connection, settings: &Settings, linked: Linked) -> Result<Context, String> {
    let start = since_day();
    let mut shops = vec![shopify(conn, settings, &start)?, bol(conn, linked.bol, &start)?, woo(conn, linked.woo, &start)?, amazon(conn, linked.amazon)?];
    let rights = winkelrechten::overview(conn, settings)?;
    let all_goals = goals(conn)?;
    for s in &mut shops {
        (s.waiting, s.done_7d, s.failed_7d) = ops(conn, &s.platform)?;
        s.rights = rights.iter().find(|r| r.platform == s.platform).map(|r| r.rights.clone()).unwrap_or_default();
        s.goals = all_goals.iter().filter(|(p, _)| *p == s.platform).map(|(_, g)| g.clone()).collect();
    }
    Ok(Context {
        shops,
        goals: all_goals.into_iter().filter(|(p, _)| p.is_empty()).map(|(_, g)| g).collect(),
        restock: crate::aanvullen::suggestions(conn)?.len(),
        paused: crate::bedrijfsacties::paused(conn)?,
    })
}

/// Het overzicht voor de app, ARIA en de agents (schrijft niets).
pub fn context(conn: &Connection, settings: &Settings) -> Result<Context, String> {
    build(conn, settings, Linked { bol: crate::bol::is_configured(), woo: crate::woo::is_configured(), amazon: crate::amazon::is_configured() })
}

fn money(cents: i64, currency: &str) -> String {
    if currency.is_empty() || currency == "EUR" {
        euro(cents)
    } else {
        format!("{currency} {:.2}", cents as f64 / 100.0)
    }
}

fn goal_text(g: &Goal) -> String {
    if g.content.trim().is_empty() || g.content.trim() == g.title.trim() {
        g.title.clone()
    } else {
        format!("{}: {}", g.title, g.content)
    }
}

/// Tekst voor ARIA en de agents (gereedschap `winkel.overzicht`).
pub fn text_of(c: &Context) -> String {
    let mut out = vec![format!("Bedrijfscontext per winkel (uit ARNET zelf, verkoop over de laatste {DAYS} dagen):")];
    if !c.goals.is_empty() {
        out.push(format!("Doelen en afspraken (alle winkels): {}.", c.goals.iter().map(goal_text).collect::<Vec<_>>().join("; ")));
    }
    let mut any = false;
    for s in c.shops.iter().filter(|s| s.connected || s.last_sync.is_some()) {
        any = true;
        let mut parts = Vec::new();
        match (&s.last_sync, &s.last_error) {
            (None, Some(e)) => parts.push(format!("nog nooit opgehaald, laatste fout: {e}")),
            (None, None) => parts.push("nog niet opgehaald, dus nog geen gegevens".into()),
            (Some(t), e) => {
                parts.push(format!("laatst opgehaald {t} (UTC)"));
                if let Some(e) = e.as_deref().filter(|e| !e.trim().is_empty()) {
                    parts.push(format!("laatste poging mislukte: {e}"));
                }
            }
        }
        if let Some(n) = s.products {
            parts.push(format!("{n} product(en)"));
        }
        match &s.sales {
            Some(v) => parts.push(format!(
                "verkoop: {} bestelling(en), {} stuk(s){}",
                v.orders,
                v.units,
                v.revenue_cents.map(|c| format!(", samen {}", money(c, &v.currency))).unwrap_or_else(|| ", omzetbedrag onbekend".into())
            )),
            None if s.last_sync.is_some() => parts.push("verkoop: geen gegevens".into()),
            None => {}
        }
        if !s.sales_note.is_empty() && s.last_sync.is_some() {
            parts.push(s.sales_note.clone());
        }
        if !s.top.is_empty() {
            parts.push(format!("best verkocht: {}", s.top.iter().map(|(n, q)| format!("{n} ({q})")).collect::<Vec<_>>().join(", ")));
        }
        if s.low_stock_count > 0 {
            parts.push(format!("bijna op ({}): {}", s.low_stock_count, s.low_stock.join(", ")));
        }
        if s.waiting > 0 {
            parts.push(format!("{} winkelactie(s) wachten op goedkeuring", s.waiting));
        }
        if s.done_7d + s.failed_7d > 0 {
            parts.push(format!("winkelacties deze week: {} gedaan, {} mislukt of onzeker", s.done_7d, s.failed_7d));
        }
        if !s.rights.is_empty() {
            parts.push(format!("rechten: {}", s.rights.iter().map(|r| format!("{} {}", r.action, r.state)).collect::<Vec<_>>().join(", ")));
        }
        if !s.goals.is_empty() {
            parts.push(format!("doelen: {}", s.goals.iter().map(goal_text).collect::<Vec<_>>().join("; ")));
        }
        out.push(format!("- {}: {}.", s.name, parts.join("; ")));
    }
    for s in c.shops.iter().filter(|s| !(s.connected || s.last_sync.is_some()) && !s.goals.is_empty()) {
        out.push(format!("- {} (niet gekoppeld): doelen: {}.", s.name, s.goals.iter().map(goal_text).collect::<Vec<_>>().join("; ")));
    }
    if !any {
        out.push("Er is nog geen winkel gekoppeld, dus ARNET heeft geen winkelgegevens. Koppel een winkel bij Instellingen → Webshop.".into());
        if out.len() == 2 {
            return out[1].clone();
        }
        return out.join("\n");
    }
    if c.restock > 0 {
        out.push(format!("Aanvulvoorstel: {} product(en) raken binnenkort op (zie winkel.aanvullen).", c.restock));
    }
    if c.paused {
        out.push("Winkelacties staan op pauze: er wordt niets uitgevoerd.".into());
    }
    if c.goals.is_empty() && c.shops.iter().all(|s| s.goals.is_empty()) {
        out.push("Er zijn nog geen doelen of afspraken vastgelegd; verzin ze niet.".into());
    }
    out.join("\n")
}

pub fn text(conn: &Connection, settings: &Settings) -> Result<String, String> {
    Ok(text_of(&context(conn, settings)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apps::tests::setup;
    use crate::geheugen::{self, NewMemory};
    use crate::verkopen::{self, Line};
    use serde_json::json;

    fn now_day() -> String {
        chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
    }

    fn goal(conn: &Connection, p: &crate::store::Paths, project: &str, title: &str) {
        geheugen::add(conn, p, &NewMemory { agent_id: None, kind: "voorkeur".into(), project: project.into(), title: title.into(), content: title.into(), source: String::new(), checked_at: None, geldig_tot: None }).unwrap();
    }

    #[test]
    fn zonder_winkel_geen_verzonnen_context() {
        let (_d, _p, conn) = setup();
        let c = build(&conn, &Settings::default(), Linked::default()).unwrap();
        assert_eq!(c.shops.len(), 4);
        assert!(c.shops.iter().all(|s| s.sales.is_none() && s.products.is_none()), "geen gegevens is geen 0");
        assert!(text_of(&c).contains("nog geen winkel gekoppeld"));
        // Gekoppeld maar nog niet opgehaald: eerlijk zeggen, geen cijfers.
        let c = build(&conn, &Settings { shopify_shop: "mijnwinkel".into(), ..Settings::default() }, Linked { bol: true, ..Linked::default() }).unwrap();
        let t = text_of(&c);
        assert!(t.contains("Shopify: nog niet opgehaald") && t.contains("bol.com: nog niet opgehaald"), "{t}");
        assert!(!t.contains("0 bestelling"), "{t}");
        assert!(t.contains("verzin ze niet"), "{t}");
    }

    #[test]
    fn verkoop_voorraad_doelen_en_acties_per_winkel() {
        let (_d, p, conn) = setup();
        let t = now_day();
        let day = chrono::Local::now().format("%Y-%m-%d").to_string();
        // Shopify: twee echte bestellingen en één geannuleerde.
        conn.execute("INSERT INTO shopify_sync (id, shop_name, currency, last_sync) VALUES (1, 'Mijn winkel', 'EUR', ?1)", [&t]).unwrap();
        for (id, cancelled, total) in [("o1", 0, 2500), ("o2", 0, 1000), ("o3", 1, 9900)] {
            conn.execute("INSERT INTO shopify_orders (id, name, created_at, day, financial_status, cancelled, total_cents) VALUES (?1, ?1, ?2, ?3, 'PAID', ?4, ?5)", params![id, t, day, cancelled, total]).unwrap();
            conn.execute("INSERT INTO shopify_order_lines (order_id, product_id, title, quantity, total_cents) VALUES (?1, 'p1', 'Bamboe hoes', 2, ?2)", params![id, total]).unwrap();
        }
        // WooCommerce: een regel zonder prijs, dus geen omzetbedrag.
        conn.execute("INSERT INTO woo_sync (id, last_sync) VALUES (1, ?1)", [&t]).unwrap();
        conn.execute("INSERT INTO woo_items (id, product_id, name, sku, status, manage_stock, stock) VALUES ('1', 1, 'Snijplank', 'SNIJ-1', 'publish', 1, 2)", []).unwrap();
        let line = Line { line_id: "l1".into(), order_id: "w1".into(), at: t.clone(), sku: "SNIJ-1".into(), ean: String::new(), quantity: 3, line_total_cents: None, currency: String::new() };
        verkopen::store(&conn, "woo", &[line]).unwrap();
        verkopen::mark_read(&conn, "woo").unwrap();
        // Doelen: één voor alle winkels, één voor WooCommerce, één niet-winkel, en één agentvoorstel (niet goedgekeurd).
        goal(&conn, &p, "Winkel", "Marge minstens 30%");
        goal(&conn, &p, "WooCommerce", "Geen korting op snijplanken");
        goal(&conn, &p, "Marketing", "Elke week een post");
        geheugen::propose(&conn, &p, &NewMemory { agent_id: None, kind: "voorkeur".into(), project: "Winkel".into(), title: "Verzonnen doel".into(), content: "Verzonnen doel".into(), source: String::new(), checked_at: None, geldig_tot: None }, "shopify").unwrap();
        // Een winkelactie die op goedkeuring wacht.
        let a = crate::apps::propose(&conn, &p, "shopify", "woo", "prijs", "Prijs Snijplank", "", &json!({}), None).unwrap();
        conn.execute("INSERT INTO business_ops (op_key, action_id, agent_id, action, routine, created_at) VALUES ('k1', ?1, 'shopify', 'woo.prijs', 0, ?2)", params![a.id, t]).unwrap();

        let c = build(&conn, &Settings { shopify_shop: "mijnwinkel".into(), ..Settings::default() }, Linked { woo: true, ..Linked::default() }).unwrap();
        let shop = &c.shops[0];
        assert_eq!(shop.sales, Some(Sales { orders: 2, units: 4, revenue_cents: Some(3500), currency: "EUR".into() }), "geannuleerd telt niet");
        assert_eq!(shop.top, vec![("Bamboe hoes".to_string(), 4)]);
        let w = &c.shops[2];
        assert_eq!(w.sales.as_ref().map(|s| (s.orders, s.units, s.revenue_cents)), Some((1, 3, None)), "zonder prijs geen bedrag");
        assert_eq!(w.top, vec![("Snijplank".to_string(), 3)]);
        assert_eq!((w.low_stock_count, w.waiting), (1, 1));
        assert_eq!(w.goals.iter().map(|g| g.title.as_str()).collect::<Vec<_>>(), vec!["Geen korting op snijplanken"]);
        assert_eq!(c.goals.iter().map(|g| g.title.as_str()).collect::<Vec<_>>(), vec!["Marge minstens 30%"], "alleen goedgekeurde winkeldoelen");
        let t = text_of(&c);
        assert!(t.contains("Shopify:") && t.contains("2 bestelling(en), 4 stuk(s), samen €35,00"), "{t}");
        assert!(t.contains("omzetbedrag onbekend") && t.contains("bijna op (1): Snijplank") && t.contains("1 winkelactie(s) wachten"), "{t}");
        assert!(!t.contains("Verzonnen doel") && !t.contains("Elke week een post") && !t.contains("Amazon"), "{t}");
    }

    /// B553 (review): een winkeldoel met een einddatum die voorbij is, telt niet meer mee.
    #[test]
    fn verlopen_winkeldoel_telt_niet() {
        let (_d, p, conn) = setup();
        goal(&conn, &p, "Winkel", "Marge minstens 30%");
        let morgen = (chrono::Local::now().date_naive() + chrono::Duration::days(1)).format("%Y-%m-%d").to_string();
        let actie = geheugen::add(&conn, &p, &NewMemory { agent_id: None, kind: "voorkeur".into(), project: "Winkel".into(), title: "Kerstactie gratis verzending".into(), content: "Kerstactie gratis verzending".into(), source: String::new(), checked_at: None, geldig_tot: Some(morgen) }).unwrap();
        let titels = |conn: &Connection| context(conn, &Settings::default()).unwrap().goals.iter().map(|g| g.title.clone()).collect::<Vec<_>>();
        assert_eq!(titels(&conn), vec!["Marge minstens 30%", "Kerstactie gratis verzending"], "vóór de einddatum telt het doel");
        let gisteren = (chrono::Local::now().date_naive() - chrono::Duration::days(1)).format("%Y-%m-%d").to_string();
        conn.execute("UPDATE agent_memories SET geldig_tot = ?1 WHERE id = ?2", params![gisteren, actie.id]).unwrap();
        assert_eq!(titels(&conn), vec!["Marge minstens 30%"], "na de einddatum niet meer");
    }

    #[test]
    fn venster_onbetaald_lege_sku_en_routine() {
        let (_d, p, conn) = setup();
        let t = now_day();
        let old = (chrono::Local::now() - chrono::Duration::days(DAYS)).format("%Y-%m-%d").to_string();
        let day = chrono::Local::now().format("%Y-%m-%d").to_string();
        conn.execute("INSERT INTO shopify_sync (id, currency, last_sync) VALUES (1, 'EUR', ?1)", [&t]).unwrap();
        // Te oud, onbetaald en terugbetaald tellen niet; alleen o4 telt.
        for (id, d, status) in [("o1", old.as_str(), "PAID"), ("o2", day.as_str(), "PENDING"), ("o3", day.as_str(), "REFUNDED"), ("o4", day.as_str(), "PAID")] {
            conn.execute("INSERT INTO shopify_orders (id, name, created_at, day, financial_status, cancelled, total_cents) VALUES (?1, ?1, ?2, ?3, ?4, 0, 1000)", params![id, t, d, status]).unwrap();
            conn.execute("INSERT INTO shopify_order_lines (order_id, title, quantity, total_cents) VALUES (?1, 'Mat', 1, 1000)", [id]).unwrap();
        }
        // bol.com: producten gelezen, bestellingen nog niet → geen verkoopgegevens (geen 0).
        conn.execute("INSERT INTO bol_sync (id, last_sync) VALUES (1, ?1)", [&t]).unwrap();
        conn.execute("INSERT INTO bol_offers (offer_id, ean, reference, stock) VALUES ('of1', '871', 'HOES', 1)", []).unwrap();
        // WooCommerce: twee producten zonder SKU worden geen verzonnen "best verkocht".
        conn.execute("INSERT INTO woo_sync (id, last_sync) VALUES (1, ?1)", [&t]).unwrap();
        let line = |id: &str, sku: &str| Line { line_id: id.into(), order_id: id.into(), at: t.clone(), sku: sku.into(), ean: String::new(), quantity: 2, line_total_cents: Some(500), currency: "EUR".into() };
        verkopen::store(&conn, "woo", &[line("a", ""), line("b", ""), line("c", "SNIJ-1")]).unwrap();
        verkopen::mark_read(&conn, "woo").unwrap();
        // Een routine-actie die nog loopt telt niet als "wacht op jou"; een gedane telt deze week.
        for (key, routine, status) in [("r1", 1, "wacht_op_goedkeuring"), ("r2", 0, "gedaan"), ("r3", 0, "onzeker")] {
            let a = crate::apps::propose(&conn, &p, "shopify", "shopify", "prijs", key, "", &json!({}), None).unwrap();
            conn.execute("UPDATE app_actions SET status = ?1 WHERE id = ?2", params![status, a.id]).unwrap();
            conn.execute("INSERT INTO business_ops (op_key, action_id, agent_id, action, routine, created_at) VALUES (?1, ?2, 'shopify', 'shopify.prijs', ?3, ?4)", params![key, a.id, routine, t]).unwrap();
        }
        let c = build(&conn, &Settings { shopify_shop: "w".into(), ..Settings::default() }, Linked { bol: true, woo: true, ..Linked::default() }).unwrap();
        let s = &c.shops[0];
        assert_eq!(s.sales.as_ref().map(|v| (v.orders, v.units, v.revenue_cents)), Some((1, 1, Some(1000))));
        assert_eq!((s.waiting, s.done_7d, s.failed_7d), (0, 1, 1));
        let b = &c.shops[1];
        assert!(b.sales.is_none() && b.sales_note.contains("nog niet gelezen"), "{}", b.sales_note);
        assert_eq!((b.products, b.low_stock.clone()), (Some(1), vec!["HOES".to_string()]));
        let w = &c.shops[2];
        assert_eq!(w.sales.as_ref().map(|v| (v.orders, v.units, v.revenue_cents)), Some((3, 6, Some(1500))));
        assert_eq!(w.top, vec![("SNIJ-1".to_string(), 2)], "regels zonder SKU worden niet samengevoegd tot één product");
        let txt = text_of(&c);
        let bol_line = txt.lines().find(|l| l.starts_with("- bol.com:")).unwrap();
        assert!(bol_line.contains("verkoop: geen gegevens") && !bol_line.contains("0 bestelling"), "{txt}");
    }

    #[test]
    fn doel_voor_niet_gekoppelde_winkel_blijft_zichtbaar() {
        let (_d, p, conn) = setup();
        goal(&conn, &p, "Amazon", "Eerst testen met 5 producten");
        let t = text(&conn, &Settings::default()).unwrap();
        assert!(t.contains("Amazon (niet gekoppeld): doelen: Eerst testen met 5 producten") && t.contains("nog geen winkel gekoppeld"), "{t}");
    }
}
