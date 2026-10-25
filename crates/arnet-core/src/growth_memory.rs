//! Groeigeheugen (fase 10.5): wat ARNET en de gebruiker geleerd hebben, zodat volgende plannen daarop
//! voortbouwen.
//!
//! - Lessen: de conclusie van elk afgerond experiment wordt automatisch bewaard (ook als het experiment
//!   later verdwijnt), en de gebruiker kan zelf lessen noteren ("onze klanten reageren op prijs").
//! - Inzichten: berekend uit geplaatste video's met cijfers. Alleen vergelijken als er per soort
//!   minstens 2 video's met cijfers zijn; anders zegt ARNET eerlijk dat het te weinig is.
//! - Het AI-plan krijgt de lessen mee als richting (zie growth::make_plan_with); het model mag er
//!   geen feiten over het product uit afleiden.

use crate::db::err;
use crate::growth_auto::Experiment;
use crate::store::{append_log, now, Paths};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;

/// Minimaal aantal video's met cijfers per soort voordat ARNET soorten vergelijkt.
pub const MIN_PER_GROUP: usize = 2;

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Lesson {
    pub id: i64,
    pub product_id: Option<i64>,
    pub product_name: Option<String>,
    /// experiment | publicaties | gebruiker
    pub source: String,
    pub title: String,
    pub detail: String,
    pub created_at: String,
}

/// Lessen voor een product plus de algemene (zonder product), nieuwste eerst. `None` = alle lessen.
pub fn lessons(conn: &Connection, product_id: Option<i64>) -> Result<Vec<Lesson>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT l.id, l.product_id, p.name, l.source, l.title, l.detail, l.created_at FROM growth_lessons l
             LEFT JOIN growth_products p ON p.id = l.product_id
             WHERE ?1 IS NULL OR l.product_id = ?1 OR l.product_id IS NULL ORDER BY l.id DESC LIMIT 100",
        )
        .map_err(err)?;
    let rows = stmt
        .query_map([product_id], |r| {
            Ok(Lesson { id: r.get(0)?, product_id: r.get(1)?, product_name: r.get(2)?, source: r.get(3)?, title: r.get(4)?, detail: r.get(5)?, created_at: r.get(6)? })
        })
        .map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

fn get(conn: &Connection, id: i64) -> Result<Lesson, String> {
    lessons(conn, None)?.into_iter().find(|l| l.id == id).ok_or_else(|| "Les niet gevonden".to_string())
}

/// Een eigen les noteren (bijv. uit een gesprek met klanten).
pub fn add_note(conn: &Connection, paths: &Paths, product_id: Option<i64>, title: &str, detail: &str) -> Result<Lesson, String> {
    let (title, detail) = (title.trim(), detail.trim());
    if title.is_empty() || title.chars().count() > 120 {
        return Err("Schrijf de les in één korte zin (hooguit 120 tekens)".into());
    }
    if detail.chars().count() > 1_000 {
        return Err("De toelichting is te lang (hooguit 1000 tekens)".into());
    }
    if let Some(id) = product_id {
        crate::growth::get_product(conn, id)?;
    }
    conn.execute(
        "INSERT INTO growth_lessons (product_id, source, title, detail, created_at) VALUES (?1, 'gebruiker', ?2, ?3, ?4)",
        params![product_id, title, detail, now()],
    )
    .map_err(err)?;
    let id = conn.last_insert_rowid();
    append_log(paths, "gebruiker", "Les toegevoegd aan het groeigeheugen", title)?;
    get(conn, id)
}

pub fn delete_lesson(conn: &Connection, paths: &Paths, id: i64) -> Result<(), String> {
    let l = get(conn, id)?;
    conn.execute("DELETE FROM growth_lessons WHERE id = ?1", [id]).map_err(err)?;
    append_log(paths, "gebruiker", "Les verwijderd uit het groeigeheugen", &l.title)
}

/// Bewaart de conclusie van een afgerond experiment als les (één keer per experiment).
pub fn record_experiment(conn: &Connection, paths: &Paths, e: &Experiment) -> Result<bool, String> {
    let title = match e.status.as_str() {
        "winnaar" => {
            let w = e.variants.iter().find(|v| Some(v.id) == e.winner_id);
            match w {
                Some(v) => format!("\"{}\": variant {} wint ({})", e.name, v.label, v.description),
                None => return Ok(false),
            }
        }
        "geen_verschil" => format!("\"{}\": geen betrouwbaar verschil tussen de varianten", e.name),
        _ => return Ok(false),
    };
    let detail = format!("Hypothese: {} — {}", e.hypothesis, e.conclusion);
    let n = conn
        .execute(
            "INSERT OR IGNORE INTO growth_lessons (product_id, source, ref, title, detail, created_at) VALUES (?1, 'experiment', ?2, ?3, ?4, ?5)",
            params![e.product_id, format!("experiment:{}", e.id), title, detail, now()],
        )
        .map_err(err)?;
    if n == 1 {
        append_log(paths, crate::growth::AGENT_ID, "Les bewaard in het groeigeheugen", &title)?;
    }
    Ok(n == 1)
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Insight {
    pub text: String,
    /// Waarop het berust (aantal video's, periode).
    pub basis: String,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Memory {
    pub lessons: Vec<Lesson>,
    pub insights: Vec<Insight>,
    /// Waarom er (nog) geen vergelijking is.
    pub note: Option<String>,
}

fn nl0(x: f64) -> String {
    format!("{x:.0}")
}

/// Inzichten uit geplaatste video's met cijfers (alleen YouTube geeft nu weergaven terug).
pub fn insights(conn: &Connection, product_id: Option<i64>) -> Result<(Vec<Insight>, Option<String>), String> {
    let mut stmt = conn
        .prepare(
            "SELECT COALESCE(i.format, 'Zonder plan-idee'), g.views FROM growth_publications g
             LEFT JOIN growth_plan_items i ON i.id = g.plan_item_id
             WHERE g.status = 'geplaatst' AND g.views IS NOT NULL AND (?1 IS NULL OR g.product_id = ?1)",
        )
        .map_err(err)?;
    let rows: Vec<(String, i64)> = stmt.query_map([product_id], |r| Ok((r.get(0)?, r.get(1)?))).map_err(err)?.collect::<Result<_, _>>().map_err(err)?;
    let mut groups: Vec<(String, Vec<i64>)> = Vec::new();
    for (format, views) in rows {
        match groups.iter_mut().find(|g| g.0 == format) {
            Some(g) => g.1.push(views),
            None => groups.push((format, vec![views])),
        }
    }
    let total: usize = groups.iter().map(|g| g.1.len()).sum();
    let mut usable: Vec<(String, usize, f64)> = groups
        .iter()
        .filter(|g| g.1.len() >= MIN_PER_GROUP)
        .map(|g| (g.0.clone(), g.1.len(), g.1.iter().sum::<i64>() as f64 / g.1.len() as f64))
        .collect();
    if usable.len() < 2 {
        let note = format!(
            "Nog te weinig om te vergelijken: {total} geplaatste video('s) met cijfers. ARNET vergelijkt pas soorten video's als er van minstens twee soorten elk {MIN_PER_GROUP} video's met cijfers zijn."
        );
        return Ok((vec![], Some(note)));
    }
    usable.sort_by(|a, b| b.2.total_cmp(&a.2));
    let mut out: Vec<Insight> = usable
        .iter()
        .map(|(f, n, avg)| Insight { text: format!("{f}: gemiddeld {} weergaven", nl0(*avg)), basis: format!("{n} video's op YouTube") })
        .collect();
    let (best, worst) = (&usable[0], &usable[usable.len() - 1]);
    if worst.2 > 0.0 && best.2 >= worst.2 * 1.5 {
        out.insert(
            0,
            Insight {
                text: format!("\"{}\" haalt gemiddeld {}× zoveel weergaven als \"{}\"", best.0, format!("{:.1}", best.2 / worst.2).replace('.', ","), worst.0),
                basis: format!("{} en {} video's; weergaven zeggen nog niets over verkopen", best.1, worst.1),
            },
        );
    }
    Ok((out, None))
}

pub fn memory(conn: &Connection, product_id: Option<i64>) -> Result<Memory, String> {
    let (insights, note) = insights(conn, product_id)?;
    Ok(Memory { lessons: lessons(conn, product_id)?, insights, note })
}

/// Hoeveel lessen er zijn (voor het dashboard).
pub fn count(conn: &Connection) -> Result<i64, String> {
    conn.query_row("SELECT COUNT(*) FROM growth_lessons", [], |r| r.get(0)).optional().map_err(err).map(|n| n.unwrap_or(0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use crate::growth::{make_plan, save_product, ProductInput};
    use crate::growth_auto::{create_experiment, evaluate, set_manual, NewExperiment};
    use crate::store::{read_log, Settings};

    fn setup() -> (tempfile::TempDir, Paths, Connection) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, p, open_in_memory().unwrap())
    }

    #[test]
    fn experiment_wordt_een_les_en_blijft_bewaard() {
        let (_d, p, conn) = setup();
        let id = save_product(&conn, &p, None, ProductInput { name: "Hoes".into(), ..Default::default() }).unwrap().id;
        let e = create_experiment(
            &conn,
            &p,
            NewExperiment { product_id: id, name: "Opening".into(), hypothesis: "Een vraag werkt beter dan een stelling.".into(), variants: vec!["Vraag".into(), "Stelling".into()], min_per_variant: 200 },
        )
        .unwrap();
        set_manual(&conn, &p, e.variants[0].id, Some((1000, 80))).unwrap();
        set_manual(&conn, &p, e.variants[1].id, Some((1000, 50))).unwrap();
        evaluate(&conn, &p, e.id, "gebruiker").unwrap();
        let l = lessons(&conn, Some(id)).unwrap();
        assert_eq!(l.len(), 1);
        assert_eq!(l[0].title, "\"Opening\": variant A wint (Vraag)");
        assert!(l[0].detail.contains("Hypothese: Een vraag") && l[0].detail.contains("p = "));
        // Nog eens beoordelen geeft geen tweede les
        evaluate(&conn, &p, e.id, "gebruiker").unwrap();
        assert!(!record_experiment(&conn, &p, &crate::growth_auto::get_experiment(&conn, e.id).unwrap()).unwrap());
        assert_eq!(count(&conn).unwrap(), 1);
        // De les blijft ook als het experiment verdwijnt
        conn.execute("DELETE FROM growth_experiments", []).unwrap();
        assert_eq!(count(&conn).unwrap(), 1);
        assert!(read_log(&p, 100).unwrap().iter().any(|x| x.action == "Les bewaard in het groeigeheugen"));
    }

    #[test]
    fn oude_experimenten_worden_bij_de_upgrade_een_les() {
        // Experimenten die vóór schema 24 waren afgerond: de upgrade-SQL maakt er alsnog een les van.
        let (_d, p, conn) = setup();
        let id = save_product(&conn, &p, None, ProductInput { name: "Hoes".into(), ..Default::default() }).unwrap().id;
        conn.execute(
            "INSERT INTO growth_experiments (id, product_id, name, hypothesis, min_per_variant, status, winner_id, conclusion, start_day, created_at, ended_at)
             VALUES (4, ?1, 'Opening', 'Vraag werkt beter.', 200, 'winnaar', 9, 'Variant B wint', 'x', 'x', '2026-10-25T10:00:00Z')",
            [id],
        )
        .unwrap();
        conn.execute("INSERT INTO growth_variants (id, experiment_id, label, description, campaign) VALUES (8, 4, 'A', 'Stelling', 'arnet-exp-4-a'), (9, 4, 'B', 'Vraag', 'arnet-exp-4-b')", []).unwrap();
        conn.execute("INSERT INTO growth_experiments (id, product_id, name, hypothesis, min_per_variant, status, start_day, created_at) VALUES (5, ?1, 'Loopt nog', 'h', 200, 'loopt', 'x', 'x')", [id]).unwrap();
        conn.execute_batch(crate::db::SCHEMA_V24_BACKFILL).unwrap();
        conn.execute_batch(crate::db::SCHEMA_V24_BACKFILL).unwrap();
        let l = lessons(&conn, Some(id)).unwrap();
        assert_eq!(l.len(), 1, "geen dubbele les en niets voor een lopend experiment");
        assert_eq!(l[0].title, "\"Opening\": variant B wint (Vraag)");
        assert_eq!((l[0].source.as_str(), l[0].created_at.as_str()), ("experiment", "2026-10-25T10:00:00Z"));
        assert_eq!(l[0].detail, "Hypothese: Vraag werkt beter. — Variant B wint");
    }

    #[test]
    fn eigen_lessen_per_product_en_algemeen() {
        let (_d, p, conn) = setup();
        let a = save_product(&conn, &p, None, ProductInput { name: "A".into(), ..Default::default() }).unwrap().id;
        let b = save_product(&conn, &p, None, ProductInput { name: "B".into(), ..Default::default() }).unwrap().id;
        assert!(add_note(&conn, &p, None, "", "").is_err());
        add_note(&conn, &p, None, "Onze klanten reageren op eerlijke prijzen", "").unwrap();
        let la = add_note(&conn, &p, Some(a), "Video's met handen in beeld doen het goed", "Gezien bij drie video's").unwrap();
        add_note(&conn, &p, Some(b), "Alleen voor B", "").unwrap();
        let for_a = lessons(&conn, Some(a)).unwrap();
        assert_eq!(for_a.len(), 2);
        assert!(for_a.iter().all(|l| l.title != "Alleen voor B"));
        assert_eq!(for_a[0].product_name.as_deref(), Some("A"));
        delete_lesson(&conn, &p, la.id).unwrap();
        assert_eq!(lessons(&conn, None).unwrap().len(), 2);
    }

    fn published(conn: &Connection, product: i64, item: Option<i64>, views: i64, n: i64) {
        conn.execute("INSERT INTO growth_assets (id, product_id, kind, path, created_at) VALUES (?1, ?2, 'video', 'x', 'x')", params![n, product]).unwrap();
        conn.execute(
            "INSERT INTO growth_publications (product_id, asset_id, plan_item_id, platform, title, privacy, status, views, created_at, updated_at) VALUES (?1, ?2, ?3, 'youtube', 't', 'private', 'geplaatst', ?4, 'x', 'x')",
            params![product, n, item, views],
        )
        .unwrap();
    }

    #[test]
    fn inzichten_pas_bij_genoeg_videos() {
        let (_d, p, conn) = setup();
        let id = save_product(&conn, &p, None, ProductInput { name: "Hoes".into(), ..Default::default() }).unwrap().id;
        let items = make_plan(&conn, &p, &Settings::default(), &crate::ai::Endpoints::default(), id, "2026-10-27").unwrap();
        // items[0] = Probleem → oplossing, items[2] = Demonstratie
        published(&conn, id, Some(items[0].id), 300, 1);
        published(&conn, id, Some(items[2].id), 100, 2);
        let (ins, note) = insights(&conn, Some(id)).unwrap();
        assert!(ins.is_empty());
        assert!(note.unwrap().contains("Nog te weinig"));
        published(&conn, id, Some(items[0].id), 500, 3);
        published(&conn, id, Some(items[2].id), 140, 4);
        let (ins, note) = insights(&conn, Some(id)).unwrap();
        assert!(note.is_none());
        assert_eq!(ins[0].text, "\"Probleem → oplossing\" haalt gemiddeld 3,3× zoveel weergaven als \"Demonstratie (laat het werken zien)\"");
        assert!(ins[0].basis.contains("niets over verkopen"));
        assert_eq!(ins[1].text, "Probleem → oplossing: gemiddeld 400 weergaven");
    }
}
