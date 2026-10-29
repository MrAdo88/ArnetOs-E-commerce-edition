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
fn facts(conn: &Connection) -> Result<Vec<String>, String> {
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
        if !shop.low_stock.is_empty() {
            lines.push(format!("Bijna uitverkocht: {}", shop.low_stock.join(", ")));
        }
    }
    if let Some(r) = crate::finance::latest_report(conn)?.filter(|r| r.day == crate::db::today()) {
        lines.push(format!("Finance: {}", r.text));
    }
    for a in all.iter().filter(|a| a.signal.is_some()) {
        lines.push(format!("Waarschuwing: {}", a.signal.as_deref().unwrap_or_default()));
    }
    Ok(lines)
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
    let lines = facts(conn)?;
    let prompt = format!("Feiten van vandaag ({day}):\n{}", lines.join("\n"));
    let (source, text) = match crate::agentconfig::generate(conn, settings, endpoints, "ceo", SYSTEM, &prompt) {
        Ok(text) => (format!("ai:{}", settings.ai_provider), text),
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
    append_log(paths, CEO, "Dagelijkse briefing gemaakt", &format!("Bron: {source}"))?;
    Ok(Some(Briefing { day, source, text, created_at }))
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
}
