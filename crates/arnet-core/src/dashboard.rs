//! Cijfers voor het Command Workspace-dashboard (B92). Alleen echte, lokaal bewaarde gegevens:
//! geen koppeling = `None` ("Nog niet gekoppeld"), nooit een verzonnen 0 of schatting.

use crate::db::{err, Cents};
use rusqlite::{Connection, OptionalExtension};
use serde::Serialize;

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct DayValue {
    pub day: String,
    pub cents: Cents,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Kpis {
    /// Webshop gekoppeld én minstens één keer gesynchroniseerd.
    pub shop_linked: bool,
    pub currency: Option<String>,
    pub last_shop_sync: Option<String>,
    pub revenue_30d: Option<Cents>,
    pub orders_30d: Option<i64>,
    /// De 30 dagen daarvoor; alleen als ARNET die periode echt heeft (anders geen vergelijking).
    pub revenue_prev_30d: Option<Cents>,
    pub orders_prev_30d: Option<i64>,
    /// Omzet per dag, laatste `days` dagen, oudste eerst.
    pub revenue_series: Vec<DayValue>,
    /// Google Analytics gekoppeld en gesynchroniseerd.
    pub analytics_linked: bool,
    /// Aankopen / sessies in de periode van de laatste Analytics-meting, in procenten.
    pub conversion_pct: Option<f64>,
    pub conversion_period: Option<String>,
    pub automations_active: i64,
    pub automations_total: i64,
    /// AI-kosten deze maand in eurocent (lokale AI = 0). None = onbekend (betaald zonder prijs).
    pub ai_cents_month: Option<Cents>,
    /// Ingestelde maandgrens voor alle agents samen (None = geen grens).
    pub ai_budget_month: Option<Cents>,
}

/// AI-kosten van deze kalendermaand; onbekende prijs bij betaalde AI = onbekend, nooit 0.
fn ai_month(conn: &Connection) -> Result<Option<Cents>, String> {
    let month = chrono::Local::now().format("%Y-%m").to_string();
    let mut stmt = conn.prepare("SELECT provider, cost_millicents FROM ai_usage WHERE substr(day, 1, 7) = ?1 AND kind = 'taak'").map_err(err)?;
    let rows: Vec<(String, Option<i64>)> = stmt.query_map([month], |r| Ok((r.get(0)?, r.get(1)?))).map_err(err)?.collect::<Result<_, _>>().map_err(err)?;
    let mut total = 0;
    for (provider, cost) in rows {
        match (provider.as_str(), cost) {
            ("ollama" | "arnet_llm", _) => {}
            (_, Some(mc)) => total += mc,
            (_, None) => return Ok(None),
        }
    }
    Ok(Some((total + 999) / 1000))
}

fn day(back: i64) -> String {
    (chrono::Local::now() - chrono::Duration::days(back)).format("%Y-%m-%d").to_string()
}

/// `days`: lengte van de grafiek (7, 30 of 60; de rest wordt 30).
pub fn kpis(conn: &Connection, days: i64) -> Result<Kpis, String> {
    let days = if [7, 30, 60].contains(&days) { days } else { 30 };
    let (currency, last_sync): (Option<String>, Option<String>) = conn
        .query_row("SELECT currency, last_sync FROM shopify_sync WHERE id = 1", [], |r| Ok((r.get(0)?, r.get(1)?)))
        .optional()
        .map_err(err)?
        .unwrap_or((None, None));
    let shop_linked = last_sync.is_some();
    let sum = |from: &str, to: &str| -> Result<(Cents, i64), String> {
        conn.query_row(
            "SELECT COALESCE(SUM(total_cents), 0), COUNT(*) FROM shopify_orders WHERE day >= ?1 AND day <= ?2 AND cancelled = 0",
            [from, to],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .map_err(err)
    };
    let (mut revenue_30d, mut orders_30d, mut revenue_prev_30d, mut orders_prev_30d) = (None, None, None, None);
    let mut revenue_series = Vec::new();
    if shop_linked {
        let (r, o) = sum(&day(29), &day(0))?;
        revenue_30d = Some(r);
        orders_30d = Some(o);
        // Vorige periode alleen als de bewaarde bestellingen echt zo ver teruggaan.
        let oldest: Option<String> = conn.query_row("SELECT MIN(day) FROM shopify_orders", [], |r| r.get(0)).map_err(err)?;
        if oldest.is_some_and(|d| d <= day(59)) {
            let (r, o) = sum(&day(59), &day(30))?;
            revenue_prev_30d = Some(r);
            orders_prev_30d = Some(o);
        }
        for back in (0..days).rev() {
            let d = day(back);
            revenue_series.push(DayValue { cents: sum(&d, &d)?.0, day: d });
        }
    }
    let ga: Option<(Option<String>, Option<String>, Option<String>)> = conn
        .query_row("SELECT last_sync, period_from, period_to FROM ga_sync WHERE id = 1", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .optional()
        .map_err(err)?;
    let analytics_linked = ga.as_ref().is_some_and(|g| g.0.is_some());
    let mut conversion_pct = None;
    let mut conversion_period = None;
    if analytics_linked {
        let (sessions, purchases): (i64, i64) =
            conn.query_row("SELECT COALESCE(SUM(sessions), 0), COALESCE(SUM(purchases), 0) FROM ga_traffic", [], |r| Ok((r.get(0)?, r.get(1)?))).map_err(err)?;
        if sessions > 0 {
            conversion_pct = Some((purchases as f64 / sessions as f64 * 10_000.0).round() / 100.0);
            conversion_period = ga.and_then(|g| Some(format!("{} t/m {}", g.1?, g.2?)));
        }
    }
    let (automations_active, automations_total): (i64, i64) = conn
        .query_row("SELECT COALESCE(SUM(status = 'actief'), 0), COUNT(*) FROM automations WHERE status <> 'verwijderd'", [], |r| Ok((r.get(0)?, r.get(1)?)))
        .map_err(err)?;
    Ok(Kpis {
        shop_linked,
        currency,
        last_shop_sync: last_sync,
        revenue_30d,
        orders_30d,
        revenue_prev_30d,
        orders_prev_30d,
        revenue_series,
        analytics_linked,
        conversion_pct,
        conversion_period,
        automations_active,
        automations_total,
        ai_cents_month: ai_month(conn)?,
        ai_budget_month: crate::agentconfig::finops_policy(conn)?.cents_per_month,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::params;

    #[test]
    fn nothing_linked_is_none_never_zero() {
        let conn = crate::db::open_in_memory().unwrap();
        let k = kpis(&conn, 30).unwrap();
        assert!(!k.shop_linked && !k.analytics_linked);
        assert_eq!((k.revenue_30d, k.orders_30d, k.conversion_pct), (None, None, None));
        assert!(k.revenue_series.is_empty());
        assert_eq!((k.automations_active, k.automations_total), (0, 0));
        assert_eq!((k.ai_cents_month, k.ai_budget_month), (Some(0), None), "geen gebruik = €0, geen grens");
        let today = crate::db::today();
        conn.execute("INSERT INTO ai_usage (agent_id, day, created_at, provider, model, input_tokens, output_tokens, cost_millicents, kind) VALUES ('ceo', ?1, '', 'ollama', 'q', 1, 1, NULL, 'taak'), ('ceo', ?1, '', 'openai', 'g', 1, 1, 2500, 'taak')", [&today]).unwrap();
        assert_eq!(kpis(&conn, 30).unwrap().ai_cents_month, Some(3));
        conn.execute("INSERT INTO ai_usage (agent_id, day, created_at, provider, model, input_tokens, output_tokens, cost_millicents, kind) VALUES ('ceo', ?1, '', 'openai', 'g', 1, 1, NULL, 'taak')", [&today]).unwrap();
        assert_eq!(kpis(&conn, 30).unwrap().ai_cents_month, None, "onbekende prijs = onbekend, nooit 0");
    }

    #[test]
    fn real_orders_give_totals_series_and_only_a_covered_comparison() {
        let conn = crate::db::open_in_memory().unwrap();
        conn.execute("INSERT INTO shopify_sync (id, shop_name, currency, last_sync) VALUES (1, 'Winkel', 'EUR', '2026-11-06T08:00:00Z')", []).unwrap();
        let add = |id: &str, back: i64, cents: i64, cancelled: i64| {
            conn.execute(
                "INSERT INTO shopify_orders (id, name, created_at, day, financial_status, cancelled, total_cents) VALUES (?1, ?1, '', ?2, 'paid', ?3, ?4)",
                params![id, day(back), cancelled, cents],
            )
            .unwrap();
        };
        add("a", 0, 1000, 0);
        add("b", 3, 2500, 0);
        add("c", 3, 9999, 1); // geannuleerd telt niet
        let k = kpis(&conn, 30).unwrap();
        assert_eq!((k.revenue_30d, k.orders_30d), (Some(3500), Some(2)));
        assert_eq!((k.revenue_prev_30d, k.orders_prev_30d), (None, None), "periode ervoor niet bewaard: geen vergelijking");
        assert_eq!(k.revenue_series.len(), 30);
        assert_eq!(k.revenue_series.last().unwrap().cents, 1000);
        add("d", 45, 4000, 0);
        add("e", 59, 100, 0);
        let k = kpis(&conn, 7).unwrap();
        assert_eq!((k.revenue_prev_30d, k.orders_prev_30d), (Some(4100), Some(2)));
        assert_eq!(k.revenue_series.len(), 7);
        // Analytics: conversie uit echte sessies en aankopen.
        conn.execute("INSERT INTO ga_sync (id, last_sync, period_from, period_to) VALUES (1, 'x', '2026-10-09', '2026-11-05')", []).unwrap();
        conn.execute("INSERT INTO ga_traffic VALUES ('google', 'organic', '', 400, 300, 12, 0), ('direct', '', '', 100, 50, 3, 0)", []).unwrap();
        let k = kpis(&conn, 30).unwrap();
        assert_eq!(k.conversion_pct, Some(3.0));
        assert_eq!(k.conversion_period.as_deref(), Some("2026-10-09 t/m 2026-11-05"));
    }
}
