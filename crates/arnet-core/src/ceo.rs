//! De CEO-agent: verdeelt taken, bewaakt de prestaties van alle agents en schrijft
//! een dagelijkse briefing voor de gebruiker.

use crate::agents;
use crate::ai::Endpoints;
use crate::approvals;
use crate::db::{err, euro, today};
use crate::store::{append_log, now, Paths, Settings};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;

/// Een agent onderpresteert bij minstens zoveel afgeronde taken...
pub const MIN_TASKS_FOR_SIGNAL: i64 = 4;
/// ...en minstens dit aandeel mislukte taken.
pub const FAILURE_THRESHOLD: f64 = 0.3;

pub const CEO: &str = "CEO";

/// Controleert alle agents; schrijft per agent hooguit één waarschuwing per dag.
/// Geeft de nieuwe waarschuwingen terug.
pub fn evaluate(conn: &Connection, paths: &Paths) -> Result<Vec<String>, String> {
    let day = today();
    let mut new = Vec::new();
    for a in agents::list(conn)? {
        let k = &a.kpi;
        if k.done + k.failed < MIN_TASKS_FOR_SIGNAL || k.failure_rate < FAILURE_THRESHOLD || a.signal.is_some() {
            continue;
        }
        let message = format!(
            "{} onderpresteert: {}% van de taken mislukt ({} van {}). Voorstel: bekijk de mislukte taken in het takenoverzicht \
             en geef deze agent minder taken tot de oorzaak is opgelost.",
            a.name,
            (k.failure_rate * 100.0).round() as i64,
            k.failed,
            k.done + k.failed
        );
        let inserted = conn
            .execute(
                "INSERT OR IGNORE INTO signals (agent_id, day, message, created_at) VALUES (?1, ?2, ?3, ?4)",
                params![a.id, day, message, now()],
            )
            .map_err(err)?;
        if inserted == 1 {
            append_log(paths, CEO, "Agent onderpresteert", &message)?;
            new.push(message);
        }
    }
    Ok(new)
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Briefing {
    pub day: String,
    /// "ai:<aanbieder>" of "sjabloon"
    pub source: String,
    pub text: String,
    pub created_at: String,
}

pub fn latest_briefing(conn: &Connection) -> Result<Option<Briefing>, String> {
    conn.query_row("SELECT day, source, text, created_at FROM briefings ORDER BY id DESC LIMIT 1", [], |r| {
        Ok(Briefing { day: r.get(0)?, source: r.get(1)?, text: r.get(2)?, created_at: r.get(3)? })
    })
    .optional()
    .map_err(err)
}

/// Feiten voor de briefing, als korte regels.
fn facts(conn: &Connection, paths: &Paths, settings: &Settings) -> Result<Vec<String>, String> {
    let all = agents::list(conn)?;
    let pending = approvals::pending_count(conn)?;
    let spent: i64 = all.iter().map(|a| a.kpi.spent_today_cents).sum();
    let done: i64 = all.iter().map(|a| a.kpi.done).sum();
    let failed: i64 = all.iter().map(|a| a.kpi.failed).sum();
    let open: i64 = all.iter().map(|a| a.kpi.open).sum();
    let demo_pending = approvals::pending_demo_count(conn)?;
    let mut lines = vec![
        if demo_pending > 0 {
            format!("Goedkeuringen die op de gebruiker wachten: {pending}, waarvan {demo_pending} voorbeelden uit de demo-modus")
        } else {
            format!("Goedkeuringen die op de gebruiker wachten: {pending}")
        },
        format!("Taken afgerond: {done}, mislukt: {failed}, nog open: {open}"),
        format!("Goedgekeurde uitgaven vandaag: {}", euro(spent)),
    ];
    let shop = crate::shopify::summary(conn)?;
    if let (Some(name), Some(_)) = (&shop.shop_name, &shop.last_sync) {
        lines.push(format!(
            "Webshop {name}: omzet vandaag {}, bestellingen vandaag {}",
            crate::db::money(shop.revenue_today_cents, shop.currency.as_deref().unwrap_or("EUR")),
            shop.orders_today
        ));
        if let Some(drop) = crate::notify::sales_drop_text(&shop.revenue_last_7_days) {
            lines.push(format!("Omzetdaling: {drop}"));
        }
        if !shop.low_stock.is_empty() {
            lines.push(format!("Bijna uitverkocht: {}", shop.low_stock.join(", ")));
        }
        if let Ok(ds_orders) = crate::dropshipping::open_orders(conn, settings) {
            if !ds_orders.is_empty() {
                let to_order = ds_orders.iter().filter(|o| o.ordered_at.is_none()).count();
                let warned = ds_orders.iter().filter(|o| o.warning.is_some()).count();
                let warn_part = if warned > 0 { format!(", {warned} te laat/stil") } else { String::new() };
                lines.push(format!(
                    "Dropshipping-bestellingen: {} open ({to_order} nog bestellen{warn_part})",
                    ds_orders.len()
                ));
            }
        }
        if let Ok(checks) = crate::dropshipping::product_checks(conn, settings) {
            let low: Vec<String> = checks
                .into_iter()
                .filter(|p| p.issues.iter().any(|i| i.starts_with("Verlies") || i.starts_with("Lage marge")))
                .map(|p| p.title)
                .collect();
            if !low.is_empty() {
                let top: Vec<&str> = low.iter().take(3).map(String::as_str).collect();
                let more = if low.len() > 3 { format!(" (+{} meer)", low.len() - 3) } else { String::new() };
                lines.push(format!("Dropshipping marge-aandacht: {} product(en) ({}{more})", low.len(), top.join(", ")));
            }
        }
    }
    let day_start = crate::db::local_day_start();
    let blocked_today = approvals::list(conn, Some(approvals::GEBLOKKEERD), 50)?
        .into_iter()
        .filter(|a| a.created_at >= day_start || a.decided_at.as_deref().unwrap_or("") >= day_start.as_str())
        .count();
    if blocked_today > 0 {
        lines.push(format!("Geblokkeerde uitgaven vandaag door budgetlimiet: {blocked_today}"));
    }
    let waiting_work = crate::werk::needs_user(conn, 10)?;
    if !waiting_work.is_empty() {
        let titles: Vec<String> = waiting_work.iter().take(3).map(|w| format!("{}: {}", w.agent_name, w.title)).collect();
        lines.push(format!("Opdrachten die op jouw input wachten: {} ({})", waiting_work.len(), titles.join("; ")));
    }
    let since_24h = crate::store::minutes_ago(24 * 60);
    let failed_actions: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM app_actions WHERE status IN ('mislukt', 'onzeker') AND updated_at >= ?1",
            [since_24h],
            |r| r.get(0),
        )
        .map_err(err)?;
    if failed_actions > 0 {
        lines.push(format!("Mislukte of onzekere goedgekeurde acties (laatste 24 uur): {failed_actions}"));
    }
    let mut adv_stmt = conn.prepare("SELECT text FROM marketing_advice WHERE day = ?1 ORDER BY campaign_id").map_err(err)?;
    let advices: Vec<String> = adv_stmt.query_map([&today()], |r| r.get(0)).map_err(err)?.collect::<Result<_, _>>().map_err(err)?;
    for adv in advices.into_iter().take(3) {
        lines.push(format!("Advertentie-advies: {adv}"));
    }
    if let Ok(sd) = crate::gebeurtenissen::self_done_today(conn, paths) {
        if !sd.items.is_empty() {
            lines.push(format!("Zelfstandig uitgevoerd vandaag (routines/automatiseringen/gebeurtenissen): {}", sd.items.len()));
        }
    }
    if let Some(r) = crate::finance::latest_report(conn)?.filter(|r| r.day == crate::db::today()) {
        lines.push(format!("Finance: {}", r.text));
    }
    for a in all.iter().filter(|a| a.signal.is_some()) {
        lines.push(format!("Waarschuwing: {}", a.signal.as_deref().unwrap_or_default()));
    }
    if let Ok(evals) = crate::evaluatie::team_overview(conn) {
        for e in evals.into_iter().filter(|e| e.regression.is_some()).take(3) {
            lines.push(format!("Evaluatie-achteruitgang bij {}: {}", e.agent_name, e.regression.unwrap_or_default()));
        }
    }
    if let Ok(stale) = crate::geheugen::stale_rules(conn) {
        if !stale.is_empty() {
            let titles: Vec<String> = stale.iter().take(3).map(|m| m.title.clone()).collect();
            let more = if stale.len() > 3 { format!(" (+{} meer)", stale.len() - 3) } else { String::new() };
            lines.push(format!(
                "Verlopen regels (langer dan {} dagen niet nagekeken, agents gebruiken ze niet): {} ({}{more})",
                crate::geheugen::RULE_STALE_DAYS,
                stale.len(),
                titles.join(", ")
            ));
        }
    }
    if let Ok(inv) = crate::facturatie::open_invoices_summary(conn) {
        if !inv.overdue.is_empty() {
            let top: Vec<String> = inv
                .overdue
                .iter()
                .take(3)
                .map(|i| format!("{} ({})", i.number.as_deref().unwrap_or("#"), i.customer_name))
                .collect();
            let more = if inv.overdue.len() > 3 { format!(" (+{} meer)", inv.overdue.len() - 3) } else { String::new() };
            lines.push(format!(
                "Te late facturen: {} (totaal {}; {}{more})",
                inv.overdue.len(),
                euro(inv.overdue_cents),
                top.join(", ")
            ));
        }
    }
    if let Ok(q) = crate::offertes::open_quotes_summary(conn) {
        if !q.expired.is_empty() {
            let top: Vec<String> = q.expired.iter().take(3).map(|x| format!("{} ({})", x.number, x.relation_name)).collect();
            let more = if q.expired.len() > 3 { format!(" (+{} meer)", q.expired.len() - 3) } else { String::new() };
            lines.push(format!("Verlopen offertes: {} (totaal {}; {}{more})", q.expired.len(), euro(q.expired_cents), top.join(", ")));
        }
        if !q.accepted_uninvoiced.is_empty() {
            let top: Vec<String> = q.accepted_uninvoiced.iter().take(3).map(|x| format!("{} ({})", x.number, x.relation_name)).collect();
            let more = if q.accepted_uninvoiced.len() > 3 { format!(" (+{} meer)", q.accepted_uninvoiced.len() - 3) } else { String::new() };
            lines.push(format!("Geaccepteerde offertes nog niet gefactureerd: {} ({}{more})", q.accepted_uninvoiced.len(), top.join(", ")));
        }
    }
    if let Ok(sup) = crate::klantenservice::open_support_summary(conn) {
        if !sup.uncertain.is_empty() || !sup.needs_review.is_empty() {
            let mut parts = Vec::new();
            if !sup.needs_review.is_empty() {
                parts.push(format!("{} wachtend op controle", sup.needs_review.len()));
            }
            if !sup.uncertain.is_empty() {
                parts.push(format!("{} met onzekere verzending", sup.uncertain.len()));
            }
            lines.push(format!("Open klantvragen: {}", parts.join(", ")));
        }
    }
    if let Ok(u) = crate::uren::summary_today(conn) {
        if u.unbilled_cents > 0 {
            let top: Vec<String> = u
                .unbilled
                .iter()
                .take(3)
                .map(|x| format!("{} ({} uur)", x.client, crate::uren::format_minutes(x.minutes)))
                .collect();
            let more = if u.unbilled.len() > 3 { format!(" (+{} meer)", u.unbilled.len() - 3) } else { String::new() };
            lines.push(format!("Nog niet gefactureerde uren: {} ({}{more})", euro(u.unbilled_cents), top.join(", ")));
        }
    }
    if let Ok(open_purchases) = crate::inkoop::list(conn, true) {
        let overdue: Vec<_> = open_purchases.into_iter().filter(|p| p.overdue).collect();
        if !overdue.is_empty() {
            let total_cents: i64 = overdue.iter().map(|p| p.total_cents).sum();
            let top: Vec<String> = overdue.iter().take(3).map(|p| format!("{} ({})", p.supplier, p.number)).collect();
            let more = if overdue.len() > 3 { format!(" (+{} meer)", overdue.len() - 3) } else { String::new() };
            lines.push(format!(
                "Te late inkoopfacturen: {} (totaal {}; {}{more})",
                overdue.len(),
                euro(total_cents),
                top.join(", ")
            ));
        }
    }
    if let Ok(bs) = crate::bank::summary(conn) {
        let open_total = bs.open_in + bs.open_out;
        if open_total > 0 {
            lines.push(format!("Onverwerkte bankmutaties: {open_total} ({} bij, {} af)", bs.open_in, bs.open_out));
        }
    }
    if let Ok(ck) = crate::contentkalender::summary_today(conn) {
        if !ck.today_concepts.is_empty() || !ck.earlier_concepts.is_empty() {
            let mut parts = Vec::new();
            if !ck.today_concepts.is_empty() {
                let mut chans: Vec<&str> = ck.today_concepts.iter().map(|p| crate::contentkalender::channel_label(&p.channel)).collect();
                chans.dedup();
                parts.push(format!("{} voor vandaag ({})", ck.today_concepts.len(), chans.join(", ")));
            }
            if !ck.earlier_concepts.is_empty() {
                parts.push(format!("{} eerder deze week nog op concept", ck.earlier_concepts.len()));
            }
            lines.push(format!("Contentkalender deze week: {}", parts.join(", ")));
        }
    }
    if let Ok(streams) = crate::stream::upcoming(conn) {
        if !streams.is_empty() {
            let top: Vec<String> = streams
                .iter()
                .take(3)
                .map(|s| {
                    let when = crate::stream::format_local_start(&s.starts_at);
                    let open = s.checklist.iter().filter(|c| !c.done).count();
                    let status = if open == 0 {
                        "checklist klaar".to_string()
                    } else {
                        format!("{open} checklistpunten open")
                    };
                    format!("{} ({when}, {status})", s.title)
                })
                .collect();
            let more = if streams.len() > 3 { format!(" (+{} meer)", streams.len() - 3) } else { String::new() };
            lines.push(format!("Geplande livestreams: {} ({}{more})", streams.len(), top.join(", ")));
        }
    }
    if let Ok(td) = crate::todo::summary_today(conn) {
        if !td.overdue.is_empty() || !td.due_today.is_empty() {
            let mut parts = Vec::new();
            if !td.overdue.is_empty() {
                parts.push(format!("{} te laat", td.overdue.len()));
            }
            if !td.due_today.is_empty() {
                parts.push(format!("{} voor vandaag", td.due_today.len()));
            }
            let top: Vec<String> = td
                .overdue
                .iter()
                .chain(td.due_today.iter())
                .take(3)
                .map(|t| t.title.clone())
                .collect();
            let total_due = td.overdue.len() + td.due_today.len();
            let more = if total_due > 3 { format!(" (+{} meer)", total_due - 3) } else { String::new() };
            lines.push(format!("Eigen taken (Mijn Taken): {} ({}{more})", parts.join(", "), top.join(", ")));
        }
    }
    if let Ok(autos) = crate::planner::list(conn) {
        let blocked: Vec<_> = autos.iter().filter(|a| a.status == "geblokkeerd").collect();
        let failed: Vec<_> = autos
            .iter()
            .filter(|a| a.status != "geblokkeerd" && a.last_run.as_ref().is_some_and(|r| r.state == "mislukt" || r.state == "onzeker"))
            .collect();
        if !blocked.is_empty() || !failed.is_empty() {
            let mut parts = Vec::new();
            if !blocked.is_empty() {
                parts.push(format!("{} geblokkeerd", blocked.len()));
            }
            if !failed.is_empty() {
                parts.push(format!("{} mislukt/onzeker", failed.len()));
            }
            let top: Vec<String> = blocked.iter().chain(failed.iter()).take(3).map(|a| a.title.clone()).collect();
            let total = blocked.len() + failed.len();
            let more = if total > 3 { format!(" (+{} meer)", total - 3) } else { String::new() };
            lines.push(format!("Automatiseringen met aandachtspunt: {} ({}{more})", parts.join(", "), top.join(", ")));
        }
    }
    // Fase C (ronde 3): een seintje vóór geheugenvoorstellen vervallen. Alleen als er zijn; de briefing is al dagelijks.
    if let Ok(Some(regel)) = crate::geheugen::bijna_vervallen_regel(conn) {
        lines.push(regel);
    }
    // Fase D (ronde 3): een stille week opmerken, of eerst de koppeling als die stuk of verouderd is. Eén keer per week.
    // Review K7: lukt dit niet, dan gaat de briefing gewoon door zonder deze regel.
    if let Ok(Some(regel)) = stille_week_regel(conn, settings, chrono::Local::now().date_naive()) {
        lines.push(regel);
    }
    // B565: hetzelfde voor WooCommerce en bol.com (uit de bewaarde verkopen), elke winkel zijn eigen "één keer per week".
    let vandaag = chrono::Local::now().date_naive();
    for (sleutel, regel) in crate::stille_week::regels(conn, vandaag, chrono::Utc::now()) {
        if let Ok(Some(regel)) = een_keer_per_week(conn, &sleutel, regel, vandaag) {
            lines.push(regel);
        }
    }
    Ok(lines)
}

/// Fase D: zoveel dagen na een melding over een stille week (of de koppeling) mag dezelfde melding pas terugkomen.
pub const STILLE_WEEK_OPNIEUW_DAGEN: i64 = 7;

/// Fase D (ronde 3): de regel over een stille week of de winkelkoppeling (`shopify::week_stand`), hooguit één keer per
/// week: op de dag van de melding blijft ze staan (ook bij "briefing vernieuwen"), daarna pas na
/// `STILLE_WEEK_OPNIEUW_DAGEN` dagen weer. Alleen lezen uit de momentopname; de markering is lokaal (`briefing_meldingen`).
fn stille_week_regel(conn: &Connection, settings: &Settings, vandaag: chrono::NaiveDate) -> Result<Option<String>, String> {
    let stand = crate::shopify::week_stand(conn, crate::shopify::is_configured(settings), vandaag, chrono::Utc::now())?;
    let Some((sleutel, regel)) = crate::shopify::week_regel(&stand) else { return Ok(None) };
    een_keer_per_week(conn, sleutel, regel, vandaag)
}

/// Een melding hooguit één keer per `STILLE_WEEK_OPNIEUW_DAGEN` dagen (per sleutel); op de dag zelf blijft ze staan.
fn een_keer_per_week(conn: &Connection, sleutel: &str, regel: String, vandaag: chrono::NaiveDate) -> Result<Option<String>, String> {
    let dag = vandaag.format("%Y-%m-%d").to_string();
    let gemeld: Option<String> = conn
        .query_row("SELECT dag FROM briefing_meldingen WHERE sleutel = ?1", [sleutel], |r| r.get(0))
        .optional()
        .map_err(err)?;
    let opnieuw = (vandaag - chrono::Duration::days(STILLE_WEEK_OPNIEUW_DAGEN)).format("%Y-%m-%d").to_string();
    match gemeld {
        Some(d) if d == dag => Ok(Some(regel)),
        Some(d) if d > opnieuw => Ok(None),
        _ => {
            conn.execute(
                "INSERT INTO briefing_meldingen (sleutel, dag) VALUES (?1, ?2) ON CONFLICT(sleutel) DO UPDATE SET dag = excluded.dag",
                params![sleutel, dag],
            )
            .map_err(err)?;
            Ok(Some(regel))
        }
    }
}

/// Seintjes die altijd in de briefing staan: laat de AI er een weg, dan komt de vaste regel er onderaan bij (de AI mag
/// kort samenvatten, maar dit mag niet wegvallen). Fase C: bijna vervallen geheugenvoorstellen; fase D: stille week en
/// koppeling controleren (anders is "één keer per week" gemeld zonder dat de gebruiker het zag).
fn met_seintje(text: String, lines: &[String]) -> String {
    const SEINTJES: [&str; 3] = ["loop de geheugenvoorstellen door", "Stille week bij ", "Koppeling controleren: "];
    let mut text = text;
    for kenmerk in SEINTJES {
        if let Some(regel) = lines.iter().find(|l| l.contains(kenmerk)) {
            let zelf = match kenmerk {
                "Stille week bij " => text.to_lowercase().contains("stille week"),
                "Koppeling controleren: " => text.contains("controleer mijn koppelingen"),
                _ => text.contains(kenmerk),
            };
            if !zelf {
                text = format!("{}\n{regel}.", text.trim_end());
            }
        }
    }
    text
}

/// Begroeting passend bij het uur van de dag (lokale tijd).
pub fn greeting(hour: u32) -> &'static str {
    match hour {
        5..=11 => "Goedemorgen",
        12..=17 => "Goedemiddag",
        _ => "Goedenavond",
    }
}

pub fn template(facts: &[String]) -> String {
    use chrono::Timelike;
    let hello = greeting(chrono::Local::now().hour());
    let mut text = format!("{hello}. Dit is de stand van je bedrijf volgens de agents:\n");
    for f in facts {
        text.push_str(&format!("• {f}\n"));
    }
    text.push_str("Acties met geld wachten altijd op jouw goedkeuring, tenzij je per agent een limiet hebt ingesteld.");
    text
}

const SYSTEM: &str = "Je bent de CEO-agent van ARNET OS, het besturingssysteem van een kleine online ondernemer. \
Schrijf een korte dagelijkse briefing in eenvoudig Nederlands (maximaal 6 zinnen). Noem eerst wat aandacht nodig heeft, \
dan wat goed ging. Verzin geen cijfers: gebruik alleen de feiten die je krijgt.";

fn build_and_save_briefing(
    conn: &Connection,
    paths: &Paths,
    settings: &Settings,
    endpoints: &Endpoints,
    log_action: &str,
) -> Result<Briefing, String> {
    let day = today();
    let lines = facts(conn, paths, settings)?;
    let prompt = format!("Feiten van vandaag ({day}):\n{}", lines.join("\n"));
    let (source, text) = match crate::agentconfig::generate(conn, settings, endpoints, "ceo", SYSTEM, &prompt) {
        Ok(text) => (format!("ai:{}", settings.ai_provider), met_seintje(text, &lines)),
        Err(why) => {
            append_log(paths, CEO, "AI niet gebruikt voor briefing", &format!("{why} — vaste tekst gebruikt"))?;
            ("sjabloon".to_string(), template(&lines))
        }
    };
    let created_at = now();
    conn.execute(
        "INSERT INTO briefings (day, source, text, created_at) VALUES (?1, ?2, ?3, ?4)",
        params![day, source, text, created_at],
    )
    .map_err(err)?;
    append_log(paths, CEO, log_action, &format!("Bron: {source}"))?;
    Ok(Briefing { day, source, text, created_at })
}

/// Maakt de briefing van vandaag als die er nog niet is. Probeert de gekozen AI;
/// lukt dat niet, dan een vaste tekst (en die keuze komt in het logboek).
pub fn daily_briefing(conn: &Connection, paths: &Paths, settings: &Settings, endpoints: &Endpoints) -> Result<Option<Briefing>, String> {
    let day = today();
    let exists: bool = conn
        .query_row("SELECT EXISTS(SELECT 1 FROM briefings WHERE day = ?1)", [&day], |r| r.get(0))
        .map_err(err)?;
    if exists {
        return Ok(None);
    }
    build_and_save_briefing(conn, paths, settings, endpoints, "Dagelijkse briefing gemaakt").map(Some)
}

/// B398: maakt op verzoek van de gebruiker direct een actuele briefing met de laatste echte feiten
/// (na een prestatiecontrole van alle agents).
pub fn refresh_briefing(conn: &Connection, paths: &Paths, settings: &Settings, endpoints: &Endpoints) -> Result<Briefing, String> {
    evaluate(conn, paths)?;
    build_and_save_briefing(conn, paths, settings, endpoints, "Briefing vernieuwd")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use crate::tasks;

    fn setup() -> (tempfile::TempDir, Paths, Connection) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, p, open_in_memory().unwrap())
    }

    fn finish(conn: &Connection, agent: &str, status: &str) {
        finish_in(conn, agent, status, false)
    }

    fn finish_in(conn: &Connection, agent: &str, status: &str, demo: bool) {
        let t = tasks::create(conn, agent, "x", "", demo).unwrap();
        tasks::set_status(conn, t.id, status, None).unwrap();
    }

    #[test]
    fn demo_taken_geven_geen_waarschuwing() {
        let (_d, p, conn) = setup();
        for _ in 0..6 {
            finish_in(&conn, "dropshipping", tasks::MISLUKT, true);
        }
        assert!(evaluate(&conn, &p).unwrap().is_empty(), "verzonnen voorbeeldtaken mogen geen echte waarschuwing geven");
        assert!(agents::get(&conn, "dropshipping").unwrap().signal.is_none());
    }

    #[test]
    fn signals_underperforming_agent_once_per_day() {
        let (_d, p, conn) = setup();
        for s in [tasks::MISLUKT, tasks::MISLUKT, tasks::KLAAR, tasks::KLAAR] {
            finish(&conn, "dropshipping", s);
        }
        for _ in 0..4 {
            finish(&conn, "shopify", tasks::KLAAR);
        }
        let new = evaluate(&conn, &p).unwrap();
        assert_eq!(new.len(), 1);
        assert!(new[0].starts_with("Dropshipping onderpresteert: 50% van de taken mislukt (2 van 4)"));
        assert!(evaluate(&conn, &p).unwrap().is_empty(), "niet twee keer op dezelfde dag");
        let a = agents::get(&conn, "dropshipping").unwrap();
        assert!(a.signal.is_some());
    }

    #[test]
    fn greeting_depends_on_time_of_day() {
        assert_eq!(greeting(8), "Goedemorgen");
        assert_eq!(greeting(14), "Goedemiddag");
        assert_eq!(greeting(23), "Goedenavond");
        assert_eq!(greeting(2), "Goedenavond");
    }

    #[test]
    fn no_signal_with_too_few_tasks() {
        let (_d, p, conn) = setup();
        for _ in 0..3 {
            finish(&conn, "video", tasks::MISLUKT);
        }
        assert!(evaluate(&conn, &p).unwrap().is_empty());
    }

    #[test]
    fn briefing_falls_back_to_template_and_is_made_once() {
        let (_d, p, conn) = setup();
        // Ollama op een adres waar niets draait → vaste tekst.
        let settings = Settings { ollama_url: "http://127.0.0.1:9".into(), ..Settings::default() };
        let b = daily_briefing(&conn, &p, &settings, &Endpoints::default()).unwrap().unwrap();
        assert_eq!(b.source, "sjabloon");
        assert!(b.text.contains("Goedkeuringen die op de gebruiker wachten: 0"));
        assert!(daily_briefing(&conn, &p, &settings, &Endpoints::default()).unwrap().is_none());
        assert_eq!(latest_briefing(&conn).unwrap().unwrap(), b);
        let log = crate::store::read_log(&p, 2).unwrap();
        assert_eq!(log[1].action, "AI niet gebruikt voor briefing");
    }

    #[test]
    fn briefing_mentions_webshop_when_synced() {
        let (_d, p, conn) = setup();
        let (url, h) = crate::ai::tests::serve(vec![
            ("200 OK", crate::shopify::tests::shop_body()),
            ("200 OK", crate::shopify::tests::products_body()),
            ("200 OK", crate::shopify::tests::orders_body()),
        ]);
        crate::shopify::sync(&conn, &url, "tok").unwrap();
        h.join().unwrap();
        let settings = Settings { ollama_url: "http://127.0.0.1:9".into(), ..Settings::default() };
        let b = daily_briefing(&conn, &p, &settings, &Endpoints::default()).unwrap().unwrap();
        assert!(b.text.contains("Webshop Testwinkel: omzet vandaag €49,90, bestellingen vandaag 1"));
        assert!(b.text.contains("Bijna uitverkocht: Bamboe telefoonhoes"));
    }

    /// Fase C (ronde 3): één regel in de briefing als er geheugenvoorstellen binnen 5 dagen vervallen; niet bij 0, en
    /// niet voor voorstellen die nog lang mogen wachten. Ook als de AI de briefing schrijft, blijft het seintje staan.
    #[test]
    fn briefing_meldt_bijna_vervallen_geheugenvoorstellen() {
        let (_d, p, conn) = setup();
        let voorstel = |titel: &str, dagen_oud: i64| {
            let m = crate::geheugen::propose(&conn, &p, &crate::geheugen::NewMemory {
                agent_id: None, kind: "voorkeur".into(), project: String::new(), title: titel.into(), content: format!("{titel} inhoud {dagen_oud}"),
                source: "test".into(), checked_at: None, geldig_tot: None,
            }, "ARIA").unwrap();
            let t = (chrono::Utc::now() - chrono::Duration::days(dagen_oud)).to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
            conn.execute("UPDATE agent_memories SET created_at = ?1 WHERE id = ?2", params![t, m.id]).unwrap();
        };
        let settings = Settings { ollama_url: "http://127.0.0.1:9".into(), ..Settings::default() };
        // Eén voorstel van 3 dagen oud: nog lang geen seintje.
        voorstel("Vers", 3);
        let regels = facts(&conn, &p, &settings).unwrap();
        assert!(!regels.iter().any(|l| l.contains("geheugenvoorstel")), "geen melding bij 0: {regels:?}");
        // Twee van 27 dagen oud: die vervallen binnen 5 dagen.
        voorstel("Oud een", 27);
        voorstel("Oud twee", 26);
        let b = daily_briefing(&conn, &p, &settings, &Endpoints::default()).unwrap().unwrap();
        assert!(b.text.contains("• 2 geheugenvoorstellen vervallen binnen 5 dagen; zeg 'loop de geheugenvoorstellen door'"), "{}", b.text);
        // De AI liet het seintje weg: dan komt de vaste regel eronder.
        let (url, _h) = crate::ai::tests::serve(vec![("200 OK", serde_json::json!({"response": "Alles loopt."}).to_string())]);
        let ai = Settings { ollama_url: url, ai_model: "llama3.2:3b".into(), ..Settings::default() };
        let b = refresh_briefing(&conn, &p, &ai, &Endpoints::default()).unwrap();
        assert_eq!(b.text, "Alles loopt.\n2 geheugenvoorstellen vervallen binnen 5 dagen; zeg 'loop de geheugenvoorstellen door'.");
        // Noemt de AI het seintje al letterlijk, dan komt de regel er niet nog eens bij.
        let zelf = "Let op: 2 geheugenvoorstellen vervallen binnen 5 dagen; zeg 'loop de geheugenvoorstellen door'.";
        let (url, _h) = crate::ai::tests::serve(vec![("200 OK", serde_json::json!({"response": zelf}).to_string())]);
        let ai = Settings { ollama_url: url, ai_model: "llama3.2:3b".into(), ..Settings::default() };
        let b = refresh_briefing(&conn, &p, &ai, &Endpoints::default()).unwrap();
        assert_eq!(b.text, zelf, "niet dubbel");
        // Goedgekeurd = geen voorstel meer: dan telt het niet.
        let ids: Vec<i64> = crate::geheugen::voorstellen(&conn).unwrap().iter().filter(|m| m.title.starts_with("Oud")).map(|m| m.id).collect();
        for id in ids {
            crate::geheugen::approve(&conn, &p, id).unwrap();
        }
        assert!(!facts(&conn, &p, &settings).unwrap().iter().any(|l| l.contains("geheugenvoorstel")));
    }

    /// Review K5: tien bestellingen in één week (bijv. één actie) is geen "normaal"; dan is een week zonder geen stille week.
    #[test]
    fn stille_week_vraagt_bestellingen_in_meerdere_weken() {
        let (_d, _p, conn) = setup();
        let vandaag = chrono::Local::now().date_naive();
        let t = chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
        conn.execute("INSERT INTO shopify_sync (id, shop_name, currency, last_sync) VALUES (1, 'Testwinkel', 'EUR', ?1)", [&t]).unwrap();
        for nr in 0..10 {
            let dag = (vandaag - chrono::Duration::days(20)).format("%Y-%m-%d").to_string();
            conn.execute(
                "INSERT INTO shopify_orders (id, name, created_at, day, financial_status, cancelled, total_cents) VALUES (?1, ?1, ?2, ?2, 'PAID', 0, 1000)",
                params![format!("o{nr}"), dag],
            )
            .unwrap();
        }
        let stand = crate::shopify::week_stand(&conn, true, vandaag, chrono::Utc::now()).unwrap();
        assert_eq!(stand, crate::shopify::WeekStand::GeenGegevens);
    }

    /// Fase D (ronde 3): een stille week opmerken. Eerst de koppeling (stuk, verouderd, niet ingesteld), dan pas "stille week";
    /// geen gegevens of te weinig bestellingen is geen stille week; hooguit één keer per week; de AI laat de regel niet weg.
    #[test]
    fn stille_week_eerst_de_koppeling_en_een_keer_per_week() {
        let (_d, p, conn) = setup();
        let vandaag = chrono::Local::now().date_naive();
        let ingesteld = Settings { shopify_shop: "testwinkel".into(), ollama_url: "http://127.0.0.1:9".into(), ..Settings::default() };
        let regel = |conn: &Connection, s: &Settings, dag: chrono::NaiveDate| stille_week_regel(conn, s, dag).unwrap();
        let bestelling = |nr: i64, dagen_terug: i64, geannuleerd: bool| {
            let dag = (vandaag - chrono::Duration::days(dagen_terug)).format("%Y-%m-%d").to_string();
            conn.execute(
                "INSERT INTO shopify_orders (id, name, created_at, day, financial_status, cancelled, total_cents) VALUES (?1, ?2, ?3, ?4, 'PAID', ?5, 2500)",
                params![format!("o{nr}"), format!("#{nr}"), format!("{dag}T12:00:00Z"), dag, geannuleerd],
            )
            .unwrap();
        };
        let sync = |uur_geleden: i64, fout: Option<&str>| {
            let t = (chrono::Utc::now() - chrono::Duration::hours(uur_geleden)).to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
            conn.execute(
                "INSERT INTO shopify_sync (id, shop_name, currency, last_sync, last_error) VALUES (1, 'Testwinkel', 'EUR', ?1, ?2) \
                 ON CONFLICT(id) DO UPDATE SET last_sync = ?1, last_error = ?2",
                params![t, fout],
            )
            .unwrap();
        };
        // Nooit gesynchroniseerd: geen gegevens, geen melding.
        assert_eq!(regel(&conn, &ingesteld, vandaag), None);
        // Gesynchroniseerd maar nooit bestellingen: ook geen stille week.
        sync(1, None);
        assert_eq!(regel(&conn, &ingesteld, vandaag), None);
        // Normaal weinig (4 in 4 weken, onder de drempel van 2 per week): een week zonder is gewoon.
        for (nr, terug) in [(1, 9), (2, 15), (3, 22), (4, 30)] {
            bestelling(nr, terug, false);
        }
        assert_eq!(regel(&conn, &ingesteld, vandaag), None);
        // Normaal 3 per week (12 in 4 weken, ook ruim vóór de 4 weken), plus één geannuleerde deze week: wel een stille week.
        for nr in 5..13 {
            bestelling(nr, 8 + (nr - 5) * 3, false);
        }
        for nr in 13..20 {
            bestelling(nr, 40 + nr, false);
        }
        bestelling(99, 2, true);
        let stil = regel(&conn, &ingesteld, vandaag).expect("stille week");
        assert!(stil.starts_with("Stille week bij Testwinkel: de afgelopen 7 dagen geen bestellingen, terwijl er de 4 weken daarvoor gemiddeld 3 per week waren (koppeling werkt"), "{stil}");
        // Eén keer per week: dezelfde dag blijft hij staan (briefing vernieuwen), de dagen erna niet, na 7 dagen weer.
        assert_eq!(regel(&conn, &ingesteld, vandaag).as_deref(), Some(stil.as_str()));
        for later in [1, 3, 6] {
            assert_eq!(regel(&conn, &ingesteld, vandaag + chrono::Duration::days(later)), None, "dag +{later}");
        }
        assert!(regel(&conn, &ingesteld, vandaag + chrono::Duration::days(7)).is_some_and(|r| r.starts_with("Stille week")), "na een week weer");
        // Terug naar vandaag (andere sleutel per soort melding): een fout bij de laatste poging → koppeling controleren,
        // geen "geen verkopen".
        conn.execute("DELETE FROM briefing_meldingen", []).unwrap();
        sync(1, Some("Shopify weigert de toegangssleutel"));
        let k = regel(&conn, &ingesteld, vandaag).expect("koppeling");
        assert!(k.starts_with("Koppeling controleren: Testwinkel toont de afgelopen 7 dagen geen nieuwe bestellingen, maar de winkelkoppeling gaf een fout"), "{k}");
        assert!(k.contains("zeg 'controleer mijn koppelingen'") && !k.contains("Stille week"), "{k}");
        assert_eq!(regel(&conn, &ingesteld, vandaag + chrono::Duration::days(2)), None, "ook dit één keer per week");
        // Verouderd (2 dagen niet gelukt) en niet meer ingesteld: ook eerst de koppeling.
        conn.execute("DELETE FROM briefing_meldingen", []).unwrap();
        sync(48, None);
        assert!(regel(&conn, &ingesteld, vandaag).is_some_and(|r| r.contains("is voor het laatst bijgewerkt op")));
        conn.execute("DELETE FROM briefing_meldingen", []).unwrap();
        sync(1, None);
        let niet = Settings { ollama_url: "http://127.0.0.1:9".into(), ..Settings::default() };
        assert!(regel(&conn, &niet, vandaag).is_some_and(|r| r.contains("staat niet meer ingesteld")));
        // Review M5: een nog niet betaalde bestelling deze week is wél een bestelling: geen stille week.
        conn.execute("DELETE FROM briefing_meldingen", []).unwrap();
        bestelling(101, 3, false);
        conn.execute("UPDATE shopify_orders SET financial_status = 'PENDING' WHERE id = 'o101'", []).unwrap();
        assert_eq!(regel(&conn, &ingesteld, vandaag), None, "PENDING telt als binnengekomen");
        conn.execute("DELETE FROM shopify_orders WHERE id = 'o101'", []).unwrap();
        // Review K4: een bestelling van 7 dagen geleden valt buiten "de afgelopen 7 dagen" (vandaag + 6 dagen ervoor).
        bestelling(102, 7, false);
        assert!(regel(&conn, &ingesteld, vandaag).is_some_and(|r| r.contains("gemiddeld 3,3 per week")), "13 in 4 weken = 3,25 → 3,3 (review K6)");
        conn.execute("DELETE FROM shopify_orders WHERE id = 'o102'", []).unwrap();
        conn.execute("DELETE FROM briefing_meldingen", []).unwrap();
        // Een bestelling deze week: geen melding meer.
        conn.execute("DELETE FROM briefing_meldingen", []).unwrap();
        bestelling(100, 0, false);
        assert_eq!(regel(&conn, &ingesteld, vandaag), None);
        conn.execute("DELETE FROM shopify_orders WHERE id = 'o100'", []).unwrap();
        // In de briefing: ook als de AI de regel weglaat, staat hij eronder.
        let (url, _h) = crate::ai::tests::serve(vec![("200 OK", serde_json::json!({"response": "Alles loopt."}).to_string())]);
        let ai = Settings { shopify_shop: "testwinkel".into(), ollama_url: url, ai_model: "llama3.2:3b".into(), ..Settings::default() };
        let b = daily_briefing(&conn, &p, &ai, &Endpoints::default()).unwrap().unwrap();
        assert!(b.text.starts_with("Alles loopt.\nStille week bij Testwinkel"), "{}", b.text);
        // Niets naar buiten: alleen de momentopname gelezen, geen synchronisatie of bericht gestart.
        let tijden: i64 = conn.query_row("SELECT COUNT(*) FROM shopify_sync WHERE last_attempt IS NOT NULL", [], |r| r.get(0)).unwrap();
        assert_eq!(tijden, 0);
    }

    #[test]
    fn briefing_uses_ai_when_available() {
        let (_d, p, conn) = setup();
        let (url, h) = crate::ai::tests::serve(vec![(
            "200 OK",
            serde_json::json!({"response": "Twee dingen vragen aandacht."}).to_string(),
        )]);
        let settings = Settings { ollama_url: url, ai_model: "llama3.2:3b".into(), ..Settings::default() };
        let b = daily_briefing(&conn, &p, &settings, &Endpoints::default()).unwrap().unwrap();
        assert_eq!((b.source.as_str(), b.text.as_str()), ("ai:ollama", "Twee dingen vragen aandacht."));
        let req = &h.join().unwrap()[0];
        assert!(req.contains("Goedkeuringen die op de gebruiker wachten"), "de AI krijgt de echte feiten");
    }

    #[test]
    fn b398_refresh_briefing_includes_blocked_work_and_budget_blocks() {
        let (_d, p, conn) = setup();
        // Budget-geblokkeerde uitgave vandaag.
        agents::set_limits(&conn, &p, "marketing", 0, Some(1_000)).unwrap();
        let t = tasks::create(&conn, "marketing", "Meta campagne", "", false).unwrap();
        approvals::request(
            &conn,
            &p,
            approvals::Request {
                task_id: t.id,
                agent_id: "marketing",
                kind: approvals::UITGAVE,
                title: "Dagbudget verhogen",
                detail: "",
                amount_cents: Some(5_000),
                platform: Some("meta_ads"),
            },
        )
        .unwrap();
        // Opdracht die op input van de gebruiker wacht.
        let w = crate::werk::create(
            &conn,
            &p,
            &crate::werk::NewWork {
                agent_id: "marketing".into(),
                title: "Nieuwsbrief goedkeuren".into(),
                description: "Concept klaarzetten".into(),
                required_outputs: String::new(),
                acceptance_criteria: String::new(),
                priority: 2,
            },
        )
        .unwrap();
        conn.execute(
            "UPDATE work_items SET state = 'BLOCKED', next_action = 'Kies de verzendlijst' WHERE id = ?1",
            [w.id],
        )
        .unwrap();
        // Onderpresterende agent → refresh_briefing voert eerst evaluate uit.
        for s in [tasks::MISLUKT, tasks::MISLUKT, tasks::KLAAR, tasks::KLAAR] {
            finish(&conn, "dropshipping", s);
        }

        let settings = Settings { ollama_url: "http://127.0.0.1:9".into(), ..Settings::default() };
        let b = refresh_briefing(&conn, &p, &settings, &Endpoints::default()).unwrap();
        assert_eq!(b.source, "sjabloon");
        assert!(b.text.contains("Geblokkeerde uitgaven vandaag door budgetlimiet: 1"), "{}", b.text);
        assert!(b.text.contains("Opdrachten die op jouw input wachten: 1 (Marketing: Nieuwsbrief goedkeuren)"), "{}", b.text);
        assert!(b.text.contains("Dropshipping onderpresteert"), "{}", b.text);
        assert_eq!(latest_briefing(&conn).unwrap().unwrap(), b);
    }

    #[test]
    fn b431_briefing_includes_stale_approved_rules() {
        let (_d, p, conn) = setup();
        let old_day = (chrono::Local::now().date_naive() - chrono::Duration::days(crate::geheugen::RULE_STALE_DAYS + 15))
            .format("%Y-%m-%d")
            .to_string();
        crate::geheugen::add(
            &conn,
            &p,
            &crate::geheugen::NewMemory {
                agent_id: None,
                kind: "feit".into(),
                project: String::new(),
                title: "Wettelijke bedenktijd".into(),
                content: "14 dagen bij verkoop op afstand".into(),
                source: "https://www.acm.nl/nl/verkoop-aan-consumenten/klantenservice/bedenktijd".into(),
                checked_at: Some(old_day),
                geldig_tot: None,
            },
        )
        .unwrap();
        let settings = Settings { ollama_url: "http://127.0.0.1:9".into(), ..Settings::default() };
        let b = refresh_briefing(&conn, &p, &settings, &Endpoints::default()).unwrap();
        assert!(b.text.contains("Verlopen regels"), "{}", b.text);
        assert!(b.text.contains("Wettelijke bedenktijd"), "{}", b.text);
    }

    #[test]
    fn b434_briefing_includes_overdue_invoices() {
        let (_d, p, conn) = setup();
        let inv = crate::facturatie::create_concept(
            &conn,
            &p,
            &crate::facturatie::NewInvoice {
                customer_name: "Jansen BV".into(),
                customer_email: "factuur@jansen.nl".into(),
                customer_address: "Kerkstraat 1".into(),
                notes: String::new(),
                lines: vec![crate::facturatie::Line {
                    description: "Consult".into(),
                    quantity: 1,
                    unit_cents: 10_000,
                    vat_code: crate::boekhouding::HOOG.into(),
                }],
                customer_vat_id: String::new(),
            },
        )
        .unwrap();
        let past = (chrono::Local::now().date_naive() - chrono::Duration::days(4)).format("%Y-%m-%d").to_string();
        conn.execute(
            "UPDATE invoices SET status = 'verstuurd', number = '2026-0042', due_date = ?1 WHERE id = ?2",
            rusqlite::params![past, inv.id],
        )
        .unwrap();
        let settings = Settings { ollama_url: "http://127.0.0.1:9".into(), ..Settings::default() };
        let b = refresh_briefing(&conn, &p, &settings, &Endpoints::default()).unwrap();
        assert!(b.text.contains("Te late facturen: 1"), "{}", b.text);
        assert!(b.text.contains("2026-0042 (Jansen BV)"), "{}", b.text);
    }

    #[test]
    fn b435_briefing_includes_expired_quotes_and_open_support() {
        let (_d, p, conn) = setup();
        let rel = crate::relaties::create(
            &conn,
            &p,
            &crate::relaties::RelationInput {
                kind: crate::relaties::KLANT.into(),
                name: "Bakkerij Noord".into(),
                contact: "Piet".into(),
                email: "piet@bakkerijnoord.nl".into(),
                address: "Dorpstraat 2".into(),
                payment_days: 14,
                ..Default::default()
            },
        )
        .unwrap();
        let q = crate::offertes::create_on(
            &conn,
            &p,
            &crate::offertes::NewQuote {
                relation_id: rel.id,
                title: "Webshop redesign".into(),
                intro: String::new(),
                valid_days: 14,
                lines: vec![crate::facturatie::Line {
                    description: "Ontwerp".into(),
                    quantity: 1,
                    unit_cents: 50_000,
                    vat_code: crate::boekhouding::HOOG.into(),
                }],
            },
            chrono::NaiveDate::from_ymd_opt(2020, 1, 1).unwrap(),
        )
        .unwrap();
        crate::offertes::set_status(&conn, &p, q.id, crate::offertes::VERSTUURD).unwrap();
        conn.execute(
            "INSERT INTO support_messages (message_key, message_id, from_addr, from_name, subject, received_at, body, category, order_ref, status, draft, created_at) VALUES (?1, ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?5)",
            rusqlite::params!["s1", "klant@test.nl", "Eva", "Levertijd vraag", "2026-12-07T08:00:00Z", "Wanneer?", "Bestelstatus", Option::<String>::None, crate::klantenservice::CONCEPT, "Concept"],
        )
        .unwrap();

        let settings = Settings { ollama_url: "http://127.0.0.1:9".into(), ..Settings::default() };
        let b = refresh_briefing(&conn, &p, &settings, &Endpoints::default()).unwrap();
        assert!(b.text.contains("Verlopen offertes: 1"), "{}", b.text);
        assert!(b.text.contains("Bakkerij Noord"), "{}", b.text);
        assert!(b.text.contains("Open klantvragen: 1 wachtend op controle"), "{}", b.text);
    }

    #[test]
    fn b457_briefing_includes_unbilled_hours() {
        let (_d, p, conn) = setup();
        crate::uren::add(
            &conn,
            &crate::uren::NewEntry {
                day: today(),
                client: "Molen Studio".into(),
                project: "Advies".into(),
                description: "Sessie".into(),
                minutes: 90,
                rate_cents: 8_000,
            },
        )
        .unwrap();
        let settings = Settings { ollama_url: "http://127.0.0.1:9".into(), ..Settings::default() };
        let b = refresh_briefing(&conn, &p, &settings, &Endpoints::default()).unwrap();
        assert!(b.text.contains("Nog niet gefactureerde uren: €120,00"), "{}", b.text);
        assert!(b.text.contains("Molen Studio (1:30 uur)"), "{}", b.text);
    }

    #[test]
    fn b461_briefing_includes_overdue_purchases_and_open_bank_transactions() {
        let (_d, p, conn) = setup();
        let rel = crate::relaties::create(
            &conn,
            &p,
            &crate::relaties::RelationInput {
                kind: crate::relaties::LEVERANCIER.into(),
                name: "Groothandel Maas".into(),
                payment_days: 14,
                ..Default::default()
            },
        )
        .unwrap();
        let today_d = chrono::Local::now().date_naive();
        crate::inkoop::create(
            &conn,
            &p,
            &crate::inkoop::NewPurchase {
                relation_id: rel.id,
                number: "GM-201".into(),
                invoice_date: (today_d - chrono::Duration::days(30)).format("%Y-%m-%d").to_string(),
                due_date: Some((today_d - chrono::Duration::days(4)).format("%Y-%m-%d").to_string()),
                description: String::new(),
                lines: vec![crate::inkoop::LineInput {
                    description: "Verpakkingen".into(),
                    category: "Inkoop".into(),
                    net_cents: 10_000,
                    vat_code: crate::boekhouding::HOOG.into(),
                    vat_cents: None,
                }],
                attachment: None,
            },
        )
        .unwrap();
        let csv = "\"Datum\";\"Naam / Omschrijving\";\"Rekening\";\"Tegenrekening\";\"Code\";\"Af Bij\";\"Bedrag (EUR)\";\"Mutatiesoort\";\"Mededelingen\";\"Saldo na mutatie\";\"Tag\"\n\
\"20261021\";\"Klant X\";\"NL69INGB0123456789\";\"NL02RABO0123456789\";\"OV\";\"Bij\";\"100,00\";\"Overschrijving\";\"Betaling\";\"1.000,00\";\"\"\n\
\"20261022\";\"KPN\";\"NL69INGB0123456789\";\"NL25ABNA0123456789\";\"IC\";\"Af\";\"45,00\";\"Incasso\";\"Telefoon\";\"955,00\";\"\"\n";
        crate::bank::import(&conn, &p, csv.as_bytes()).unwrap();

        let settings = Settings { ollama_url: "http://127.0.0.1:9".into(), ..Settings::default() };
        let b = refresh_briefing(&conn, &p, &settings, &Endpoints::default()).unwrap();
        assert!(b.text.contains("Te late inkoopfacturen: 1 (totaal €121,00; Groothandel Maas (GM-201))"), "{}", b.text);
        assert!(b.text.contains("Onverwerkte bankmutaties: 2 (1 bij, 1 af)"), "{}", b.text);
    }

    #[test]
    fn b481_briefing_includes_dropshipping_orders_and_margin_warnings() {
        let (_d, p, conn) = setup();
        let (url, h) = crate::ai::tests::serve(vec![
            ("200 OK", crate::shopify::tests::shop_body()),
            ("200 OK", crate::shopify::tests::products_body()),
            ("200 OK", crate::shopify::tests::orders_body()),
        ]);
        crate::shopify::sync(&conn, &url, "tok").unwrap();
        h.join().unwrap();
        crate::finance::set_cost(&conn, &p, "gid://shopify/Product/1", Some(1_900)).unwrap();
        crate::dropshipping::set_supplier(
            &conn,
            &p,
            "gid://shopify/Product/1",
            Some(crate::dropshipping::Supplier {
                supplier: "AliExpress".into(),
                url: "https://aliexpress.com/item/1".into(),
                shipping_cents: 250,
                lead_days: Some(7),
            }),
        )
        .unwrap();

        let settings = Settings { ollama_url: "http://127.0.0.1:9".into(), ..Settings::default() };
        let b = refresh_briefing(&conn, &p, &settings, &Endpoints::default()).unwrap();
        assert!(b.text.contains("Dropshipping-bestellingen: 1 open (1 nog bestellen)"), "{}", b.text);
        assert!(b.text.contains("Dropshipping marge-aandacht: 1 product(en) (Bamboe telefoonhoes)"), "{}", b.text);
    }

    #[test]
    fn b487_briefing_includes_content_calendar_posts() {
        use chrono::Datelike;
        let (_d, p, conn) = setup();
        let today_d = chrono::Local::now().date_naive();
        let monday = (today_d - chrono::Duration::days(today_d.weekday().num_days_from_monday() as i64))
            .format("%Y-%m-%d")
            .to_string();
        let wd = today_d.weekday().number_from_monday() as i64;
        let ts = crate::store::now();
        conn.execute(
            "INSERT INTO content_posts (week, channel, day, topic, text, hashtags, image_idea, status, created_at, updated_at) VALUES (?1, 'instagram', ?2, 'winteractie', 'Tekst voor vandaag', '[\"#winter\"]', 'Foto', 'concept', ?3, ?3)",
            rusqlite::params![monday, wd, ts],
        )
        .unwrap();

        let settings = Settings { ollama_url: "http://127.0.0.1:9".into(), ..Settings::default() };
        let b = refresh_briefing(&conn, &p, &settings, &Endpoints::default()).unwrap();
        assert!(b.text.contains("Contentkalender deze week: 1 voor vandaag (Instagram)"), "{}", b.text);
    }

    #[test]
    fn b490_briefing_includes_upcoming_livestreams() {
        let (_d, p, conn) = setup();
        let start = (chrono::Utc::now() + chrono::Duration::hours(4)).to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
        crate::stream::plan(
            &conn,
            &p,
            &crate::stream::NewStream {
                title: "Wintershow".into(),
                platform: "youtube".into(),
                starts_at: start,
                duration_mins: 45,
                notes: String::new(),
            },
        )
        .unwrap();
        let settings = Settings { ollama_url: "http://127.0.0.1:9".into(), ..Settings::default() };
        let b = refresh_briefing(&conn, &p, &settings, &Endpoints::default()).unwrap();
        assert!(b.text.contains("Geplande livestreams: 1 (Wintershow ("), "{}", b.text);
        assert!(b.text.contains("checklistpunten open"), "{}", b.text);
    }

    #[test]
    fn b491_briefing_includes_due_and_overdue_todos() {
        let (_d, p, conn) = setup();
        let today = chrono::Local::now().date_naive();
        let yesterday = (today - chrono::Duration::days(1)).format("%Y-%m-%d").to_string();
        let today_s = today.format("%Y-%m-%d").to_string();
        let next_week = (today + chrono::Duration::days(7)).format("%Y-%m-%d").to_string();
        crate::todo::add(&conn, &p, "Leverancier bellen", Some(&yesterday)).unwrap();
        crate::todo::add(&conn, &p, "Facturen nalopen", Some(&today_s)).unwrap();
        crate::todo::add(&conn, &p, "Toekomstige klus", Some(&next_week)).unwrap();

        let settings = Settings { ollama_url: "http://127.0.0.1:9".into(), ..Settings::default() };
        let b = refresh_briefing(&conn, &p, &settings, &Endpoints::default()).unwrap();
        assert!(b.text.contains("Eigen taken (Mijn Taken): 1 te laat, 1 voor vandaag (Leverancier bellen, Facturen nalopen)"), "{}", b.text);
        assert!(!b.text.contains("Toekomstige klus"), "toekomstige taak hoort niet in de urgente briefingregel: {}", b.text);
    }

    #[test]
    fn b498_briefing_includes_blocked_and_failed_automations() {
        let (_d, p, conn) = setup();
        let now = chrono::Utc::now();
        let make = |title: &str| {
            crate::planner::create(
                &conn,
                &p,
                &crate::planner::NewAutomation {
                    title: title.into(),
                    instruction: "Controleer de stand".into(),
                    agent_id: "ceo".into(),
                    schedule: crate::planner::Schedule::default(),
                    timezone: "Europe/Amsterdam".into(),
                    catch_up: "een_keer".into(),
                    max_cost_cents: None,
                    concept: crate::planner::ConceptKeuze::default(),
                },
                None,
                now,
            )
            .unwrap()
        };
        let blocked = make("Dagelijkse voorraadcheck");
        let failed = make("Weekoverzicht maken");
        let _ok = make("Gezonde routine");
        conn.execute(
            "UPDATE automations SET status = 'geblokkeerd', blocked_reason = 'Kostenlimiet bereikt' WHERE id = ?1",
            [blocked.id],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO automation_runs (automation_id, scheduled_for, state, result, error, started_at, finished_at) VALUES (?1, '2026-12-13T08:00:00Z', 'mislukt', '', 'AI niet bereikbaar', '2026-12-13T08:00:00Z', '2026-12-13T08:00:05Z')",
            [failed.id],
        )
        .unwrap();

        let settings = Settings { ollama_url: "http://127.0.0.1:9".into(), ..Settings::default() };
        let b = refresh_briefing(&conn, &p, &settings, &Endpoints::default()).unwrap();
        assert!(
            b.text.contains("Automatiseringen met aandachtspunt: 1 geblokkeerd, 1 mislukt/onzeker (Dagelijkse voorraadcheck, Weekoverzicht maken)"),
            "{}",
            b.text
        );
        assert!(!b.text.contains("Gezonde routine"), "gezonde automatisering geeft geen ruis: {}", b.text);
    }
}
