//! Finance-agent: omzet, uitgaven, winst per product en een eenvoudige prognose.
//!
//! Rekent alleen met wat ARNET al lokaal heeft: de momentopname van Shopify (laatste 30
//! dagen, alleen lezen), de inkoopprijzen die de gebruiker zelf invult en de goedgekeurde
//! uitgaven van de agents. De Finance-agent doet geen betalingen en wijzigt niets.

use crate::approvals::{AUTOMATISCH, GOEDGEKEURD, UITGAVE};
use crate::db::{err, euro, money, today, Cents};
use crate::store::{append_log, now, Paths};
use crate::{shopify, tasks};
use chrono::{Duration, Local};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;

pub const AGENT_ID: &str = "finance";
/// Aantal dagen in het overzicht (gelijk aan wat de Shopify-agent bewaart).
pub const DAYS: i64 = 30;

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct DayRow {
    pub day: String,
    pub revenue_cents: Cents,
    pub orders: i64,
    /// Goedgekeurde echte uitgaven van de agents (in euro).
    pub spend_cents: Cents,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct ProductProfit {
    /// Leeg voor orderregels zonder product (bijv. een cadeaubon of maatwerk).
    pub product_id: Option<String>,
    pub title: String,
    pub units: i64,
    pub revenue_cents: Cents,
    /// Inkoopprijs per stuk, zoals ingevuld door de gebruiker.
    pub cost_cents: Option<Cents>,
    pub profit_cents: Option<Cents>,
    pub margin_pct: Option<i64>,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct Forecast {
    /// Gemiddelde omzet per dag over de laatste 14 volledige dagen.
    pub avg_daily_cents: Cents,
    pub next_7_cents: Cents,
    pub next_30_cents: Cents,
    /// Laatste 7 dagen t.o.v. de 7 dagen daarvoor, in procenten (None als er geen vergelijking is).
    pub trend_pct: Option<i64>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Overview {
    pub currency: String,
    pub last_sync: Option<String>,
    /// Oudste dag eerst, de laatste is vandaag.
    pub days: Vec<DayRow>,
    pub revenue_cents: Cents,
    pub orders: i64,
    pub spend_cents: Cents,
    /// Brutowinst over de producten waarvan de inkoopprijs bekend is.
    pub gross_profit_cents: Option<Cents>,
    pub products: Vec<ProductProfit>,
    pub products_without_cost: usize,
    pub forecast: Forecast,
}

fn day_offset(back: i64) -> String {
    (Local::now() - Duration::days(back)).format("%Y-%m-%d").to_string()
}

fn margin(profit: Cents, revenue: Cents) -> Option<i64> {
    (revenue > 0).then(|| profit * 100 / revenue)
}

pub fn overview(conn: &Connection) -> Result<Overview, String> {
    let shop = shopify::summary(conn)?;
    let first = day_offset(DAYS - 1);

    let mut days: Vec<DayRow> = (0..DAYS)
        .rev()
        .map(|back| DayRow { day: day_offset(back), revenue_cents: 0, orders: 0, spend_cents: 0 })
        .collect();
    {
        let mut stmt = conn
            .prepare(&format!("SELECT day, SUM(total_cents), COUNT(*) FROM shopify_orders WHERE {} AND day >= ?1 GROUP BY day", shopify::COUNTED_ORDER_SQL))
            .map_err(err)?;
        let rows = stmt.query_map([&first], |r| Ok((r.get::<_, String>(0)?, r.get::<_, Cents>(1)?, r.get::<_, i64>(2)?))).map_err(err)?;
        for row in rows {
            let (day, revenue, orders) = row.map_err(err)?;
            if let Some(d) = days.iter_mut().find(|d| d.day == day) {
                d.revenue_cents = revenue;
                d.orders = orders;
            }
        }
        // Alleen echte uitgaven: demotaken tellen niet mee in de financiën.
        let mut stmt = conn
            .prepare(
                "SELECT a.day, SUM(a.amount_cents) FROM approvals a JOIN tasks t ON t.id = a.task_id
                 WHERE t.demo = 0 AND a.kind = ?1 AND a.status IN (?2, ?3) AND a.day >= ?4 GROUP BY a.day",
            )
            .map_err(err)?;
        let rows = stmt
            .query_map(params![UITGAVE, GOEDGEKEURD, AUTOMATISCH, &first], |r| Ok((r.get::<_, String>(0)?, r.get::<_, Cents>(1)?)))
            .map_err(err)?;
        for row in rows {
            let (day, spend) = row.map_err(err)?;
            if let Some(d) = days.iter_mut().find(|d| d.day == day) {
                d.spend_cents = spend;
            }
        }
    }

    let products = product_profits(conn, &first)?;
    let known: Vec<&ProductProfit> = products.iter().filter(|p| p.profit_cents.is_some()).collect();
    let gross_profit_cents = (!known.is_empty()).then(|| known.iter().filter_map(|p| p.profit_cents).sum());
    let products_without_cost = products.iter().filter(|p| p.product_id.is_some() && p.cost_cents.is_none()).count();

    Ok(Overview {
        currency: shop.currency.unwrap_or_else(|| "EUR".into()),
        last_sync: shop.last_sync,
        revenue_cents: days.iter().map(|d| d.revenue_cents).sum(),
        orders: days.iter().map(|d| d.orders).sum(),
        spend_cents: days.iter().map(|d| d.spend_cents).sum(),
        forecast: forecast(&days.iter().map(|d| d.revenue_cents).collect::<Vec<_>>()),
        days,
        gross_profit_cents,
        products,
        products_without_cost,
    })
}

fn product_profits(conn: &Connection, first: &str) -> Result<Vec<ProductProfit>, String> {
    let mut stmt = conn
        .prepare(&format!(
            "SELECT l.product_id, MAX(l.title), SUM(l.quantity), SUM(l.total_cents), c.cost_cents
             FROM shopify_order_lines l
             JOIN shopify_orders o ON o.id = l.order_id
             LEFT JOIN product_costs c ON c.product_id = l.product_id
             WHERE {} AND o.day >= ?1
             GROUP BY COALESCE(l.product_id, l.title)
             ORDER BY SUM(l.total_cents) DESC",
            shopify::COUNTED_ORDER_SQL
        ))
        .map_err(err)?;
    let rows = stmt
        .query_map([first], |r| {
            Ok((r.get::<_, Option<String>>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)?, r.get::<_, Cents>(3)?, r.get::<_, Option<Cents>>(4)?))
        })
        .map_err(err)?;
    let mut out = Vec::new();
    for row in rows {
        let (product_id, title, units, revenue, cost) = row.map_err(err)?;
        let profit = cost.map(|c| revenue - c * units);
        out.push(ProductProfit {
            product_id,
            title,
            units,
            revenue_cents: revenue,
            cost_cents: cost,
            profit_cents: profit,
            margin_pct: profit.and_then(|p| margin(p, revenue)),
        });
    }
    Ok(out)
}

/// `revenue`: omzet per dag, oudste eerst, de laatste is vandaag (nog niet compleet).
pub fn forecast(revenue: &[Cents]) -> Forecast {
    let complete = &revenue[..revenue.len().saturating_sub(1)];
    let last = |n: usize| &complete[complete.len().saturating_sub(n)..];
    let last14 = last(14);
    if last14.is_empty() {
        return Forecast::default();
    }
    let avg = last14.iter().sum::<Cents>() / last14.len() as Cents;
    let recent: Cents = last(7).iter().sum();
    let before: Cents = complete[complete.len().saturating_sub(14)..complete.len().saturating_sub(7)].iter().sum();
    Forecast {
        avg_daily_cents: avg,
        next_7_cents: avg * 7,
        next_30_cents: avg * 30,
        trend_pct: (before > 0 && complete.len() >= 14).then(|| (recent - before) * 100 / before),
    }
}

/// Inkoopprijs per stuk instellen (None = wissen). Alleen voor producten uit de winkel.
pub fn set_cost(conn: &Connection, paths: &Paths, product_id: &str, cost_cents: Option<Cents>) -> Result<(), String> {
    let title: String = conn
        .query_row(
            "SELECT title FROM shopify_products WHERE id = ?1
             UNION ALL SELECT title FROM shopify_order_lines WHERE product_id = ?1 LIMIT 1",
            [product_id],
            |r| r.get(0),
        )
        .optional()
        .map_err(err)?
        .ok_or("Onbekend product — haal eerst de winkelgegevens op")?;
    match cost_cents {
        Some(c) if c < 0 => Err("De inkoopprijs kan niet negatief zijn".into()),
        Some(c) => {
            conn.execute(
                "INSERT INTO product_costs (product_id, cost_cents, updated_at) VALUES (?1, ?2, ?3)
                 ON CONFLICT(product_id) DO UPDATE SET cost_cents = ?2, updated_at = ?3",
                params![product_id, c, now()],
            )
            .map_err(err)?;
            append_log(paths, "gebruiker", "Inkoopprijs ingesteld", &format!("{title}: {} per stuk", euro(c)))
        }
        None => {
            conn.execute("DELETE FROM product_costs WHERE product_id = ?1", [product_id]).map_err(err)?;
            append_log(paths, "gebruiker", "Inkoopprijs gewist", &title)
        }
    }
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Report {
    pub day: String,
    pub text: String,
    pub created_at: String,
}

pub fn latest_report(conn: &Connection) -> Result<Option<Report>, String> {
    conn.query_row("SELECT day, text, created_at FROM finance_reports ORDER BY day DESC LIMIT 1", [], |r| {
        Ok(Report { day: r.get(0)?, text: r.get(1)?, created_at: r.get(2)? })
    })
    .optional()
    .map_err(err)
}

/// Eén keer per dag, zodra er winkelgegevens zijn: het financiële dagoverzicht van gisteren.
/// Wordt een echte (geen demo-)taak van de Finance-agent en komt in het logboek.
pub fn daily_report(conn: &Connection, paths: &Paths) -> Result<Option<Report>, String> {
    let day = today();
    let exists: bool = conn.query_row("SELECT EXISTS(SELECT 1 FROM finance_reports WHERE day = ?1)", [&day], |r| r.get(0)).map_err(err)?;
    if exists {
        return Ok(None);
    }
    let o = overview(conn)?;
    if o.last_sync.is_none() {
        return Ok(None);
    }
    let text = report_text(&o);
    let task = tasks::create(conn, AGENT_ID, "Financieel dagoverzicht", "Omzet, winst, uitgaven en prognose (alleen lezen)", false)?;
    tasks::set_status(conn, task.id, tasks::KLAAR, Some(&text))?;
    conn.execute("INSERT INTO finance_reports (day, text, created_at) VALUES (?1, ?2, ?3)", params![day, text, now()]).map_err(err)?;
    append_log(paths, &task.agent_name, "Financieel dagoverzicht gemaakt", &text)?;
    latest_report(conn)
}

pub fn report_text(o: &Overview) -> String {
    let m = |c: Cents| money(c, &o.currency);
    let yesterday = o.days.iter().rev().nth(1);
    let mut parts = Vec::new();
    if let Some(y) = yesterday {
        parts.push(format!("Gisteren: omzet {} uit {} bestelling(en)", m(y.revenue_cents), y.orders));
    }
    parts.push(format!("Laatste 30 dagen: omzet {} uit {} bestelling(en)", m(o.revenue_cents), o.orders));
    if let Some(p) = o.gross_profit_cents {
        let covered: Cents = o.products.iter().filter(|p| p.profit_cents.is_some()).map(|p| p.revenue_cents).sum();
        let pct = margin(p, covered).map(|v| format!(" (marge {v}%)")).unwrap_or_default();
        parts.push(format!("brutowinst {}{pct}", m(p)));
    }
    if o.spend_cents > 0 {
        parts.push(format!("goedgekeurde uitgaven {}", euro(o.spend_cents)));
    }
    let f = &o.forecast;
    let trend = f.trend_pct.map(|t| format!(", trend {}{t}% t.o.v. de week ervoor", if t >= 0 { "+" } else { "" })).unwrap_or_default();
    parts.push(format!("Prognose komende 30 dagen: {}{trend}", m(f.next_30_cents)));
    if o.products_without_cost > 0 {
        parts.push(format!("{} product(en) zonder inkoopprijs — vul die in voor de winst", o.products_without_cost));
    }
    parts.join(". ") + "."
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::tests::serve;
    use crate::approvals::{self, Request};
    use crate::db::open_in_memory;
    use crate::shopify::tests::{orders_body, products_body, shop_body};
    use crate::store::read_log;

    fn synced() -> (tempfile::TempDir, Paths, Connection) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        let conn = open_in_memory().unwrap();
        let (url, h) = serve(vec![("200 OK", shop_body()), ("200 OK", products_body()), ("200 OK", orders_body())]);
        shopify::sync(&conn, &url, "tok").unwrap();
        h.join().unwrap();
        (d, p, conn)
    }

    #[test]
    fn overview_counts_revenue_without_cancelled_orders() {
        let (_d, _p, conn) = synced();
        let o = overview(&conn).unwrap();
        assert_eq!(o.days.len(), DAYS as usize);
        assert_eq!(o.days.last().unwrap().day, today());
        // #1003 vandaag €49,90 + #1001 gisteren €100; #1002 is geannuleerd.
        assert_eq!((o.revenue_cents, o.orders), (14_990, 2));
        assert_eq!(o.days[DAYS as usize - 2].revenue_cents, 10_000);
        assert_eq!(o.spend_cents, 0);
    }

    #[test]
    fn profit_per_product_uses_own_purchase_prices() {
        let (_d, p, conn) = synced();
        let o = overview(&conn).unwrap();
        assert_eq!(o.gross_profit_cents, None);
        assert_eq!(o.products_without_cost, 2, "hoes + yogamat; de regel zonder product telt niet");

        set_cost(&conn, &p, "gid://shopify/Product/2", Some(1_500)).unwrap();
        let o = overview(&conn).unwrap();
        let mat = o.products.iter().find(|x| x.title == "Yogamat Pro").unwrap();
        // Alleen de niet-geannuleerde bestelling: 2 stuks voor €78; inkoop 2 × €15.
        assert_eq!((mat.units, mat.revenue_cents, mat.profit_cents, mat.margin_pct), (2, 7_800, Some(4_800), Some(61)));
        assert_eq!(o.gross_profit_cents, Some(4_800));
        assert_eq!(o.products_without_cost, 1);
        assert!(read_log(&p, 5).unwrap().iter().any(|e| e.action == "Inkoopprijs ingesteld" && e.detail == "Yogamat Pro: €15,00 per stuk"));

        assert!(set_cost(&conn, &p, "gid://shopify/Product/2", Some(-1)).is_err());
        assert!(set_cost(&conn, &p, "gid://shopify/Product/999", Some(100)).is_err());
        set_cost(&conn, &p, "gid://shopify/Product/2", None).unwrap();
        assert_eq!(overview(&conn).unwrap().gross_profit_cents, None);
    }

    #[test]
    fn only_real_approved_spending_counts() {
        let (_d, p, conn) = synced();
        crate::agents::set_limits(&conn, &p, "marketing", 10_000, Some(10_000)).unwrap();
        for demo in [true, false] {
            let t = tasks::create(&conn, "marketing", "Campagne", "", demo).unwrap();
            let req = Request { task_id: t.id, agent_id: "marketing", kind: UITGAVE, title: "Ads", detail: "", amount_cents: Some(2_000), platform: None };
            approvals::request(&conn, &p, req).unwrap(); // automatisch goedgekeurd (onder €100)
        }
        assert_eq!(overview(&conn).unwrap().spend_cents, 2_000, "demo-uitgave telt niet mee");
    }

    #[test]
    fn forecast_from_last_two_weeks() {
        let mut days = vec![0; 16];
        days.extend([1_000; 7]); // week ervoor
        days.extend([1_500; 7]); // laatste week
        days.push(99_999); // vandaag: telt niet mee
        let f = forecast(&days);
        assert_eq!((f.avg_daily_cents, f.next_30_cents, f.trend_pct), (1_250, 37_500, Some(50)));
        assert_eq!(forecast(&[0; 30]).trend_pct, None);
    }

    #[test]
    fn daily_report_once_per_day_as_real_task() {
        let (_d, p, conn) = synced();
        let r = daily_report(&conn, &p).unwrap().unwrap();
        assert!(r.text.starts_with("Gisteren: omzet €100,00 uit 1 bestelling(en). Laatste 30 dagen: omzet €149,90 uit 2 bestelling(en)."), "{}", r.text);
        assert!(r.text.contains("2 product(en) zonder inkoopprijs"));
        assert!(daily_report(&conn, &p).unwrap().is_none(), "maar één keer per dag");
        let t = tasks::list(&conn, 1).unwrap().remove(0);
        assert_eq!((t.agent_id.as_str(), t.status.as_str(), t.demo), (AGENT_ID, tasks::KLAAR, false));
    }

    #[test]
    fn no_report_without_shop_data() {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        assert!(daily_report(&open_in_memory().unwrap(), &p).unwrap().is_none());
    }

    #[test]
    fn unpaid_voided_and_non_cancelled_refunded_orders_do_not_count_as_revenue() {
        let (_d, _p, conn) = synced();
        let day = today();
        let now_ts = chrono::Utc::now().to_rfc3339();
        for (id, name, status) in [("o-pend", "#2001", "PENDING"), ("o-void", "#2002", "VOIDED"), ("o-exp", "#2003", "EXPIRED"), ("o-ref", "#2004", "REFUNDED")] {
            conn.execute(
                "INSERT INTO shopify_orders (id, name, created_at, day, financial_status, cancelled, total_cents, tax_cents, tax_lines, fulfillment_status)
                 VALUES (?1, ?2, ?3, ?4, ?5, 0, 5000, 0, '', 'UNFULFILLED')",
                params![id, name, now_ts, day, status],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO shopify_order_lines (order_id, product_id, title, quantity, total_cents, unfulfilled, sku)
                 VALUES (?1, 'gid://shopify/Product/2', 'Yogamat Pro', 1, 5000, 1, 'YM')",
                [id],
            )
            .unwrap();
        }
        let o = overview(&conn).unwrap();
        assert_eq!((o.revenue_cents, o.orders), (14_990, 2), "onbetaalde/terugbetaalde orders tellen niet als omzet");
        let mat = o.products.iter().find(|x| x.title == "Yogamat Pro").unwrap();
        assert_eq!(mat.revenue_cents, 7_800, "ook niet in productwinst");
        assert_eq!(shopify::summary(&conn).unwrap().revenue_today_cents, 4_990);
    }
}
